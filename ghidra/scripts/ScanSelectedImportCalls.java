import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.MemoryBlock;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

public class ScanSelectedImportCalls extends GhidraScript {
    private Pattern imports;

    private static class Range {
        long begin;
        long end;
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 2) {
            throw new IllegalArgumentException("Usage: ScanSelectedImportCalls <output-file> <name-regex>");
        }
        imports = Pattern.compile(args[1]);
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }
        Map<Long, String> targets = findImportSlots();
        Range[] ranges = readPdata();
        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("from_address\timport\tiat_address\tfunction_entry\tfunction_end\tbytes");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (!block.isInitialized() || !block.isExecute() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                long base = block.getStart().getOffset();
                for (int index = 0; index + 6 < bytes.length && !monitor.isCancelled(); index++) {
                    int prefix = 0;
                    int first = bytes[index] & 0xff;
                    if (first >= 0x40 && first <= 0x4f) {
                        prefix = 1;
                    }
                    int opcodeIndex = index + prefix;
                    if (opcodeIndex + 5 >= bytes.length || (bytes[opcodeIndex] & 0xff) != 0xff) {
                        continue;
                    }
                    int modRm = bytes[opcodeIndex + 1] & 0xff;
                    int reg = modRm & 0x38;
                    if ((modRm & 0xc7) != 0x05 || (reg != 0x10 && reg != 0x20)) {
                        continue;
                    }
                    int displacement = readInt(bytes, opcodeIndex + 2);
                    int length = prefix + 6;
                    long from = base + index;
                    long target = from + length + displacement;
                    String name = targets.get(target);
                    if (name == null) {
                        continue;
                    }
                    Range range = findRange(ranges, from - currentProgram.getImageBase().getOffset());
                    StringBuilder hex = new StringBuilder();
                    for (int offset = 0; offset < length; offset++) {
                        if (offset > 0) {
                            hex.append(' ');
                        }
                        hex.append(String.format("%02X", bytes[index + offset] & 0xff));
                    }
                    writer.println(Long.toHexString(from) + "\t" + name + "\t" +
                        Long.toHexString(target) + "\t" +
                        (range == null ? "" : Long.toHexString(range.begin + currentProgram.getImageBase().getOffset())) +
                        "\t" + (range == null ? "" : Long.toHexString(range.end + currentProgram.getImageBase().getOffset())) +
                        "\t" + hex);
                }
            }
        }
    }

    private Map<Long, String> findImportSlots() {
        Map<Long, String> targets = new HashMap<>();
        Set<String> seen = new HashSet<>();
        SymbolIterator symbols = currentProgram.getSymbolTable().getExternalSymbols();
        while (symbols.hasNext()) {
            Symbol symbol = symbols.next();
            if (!imports.matcher(symbol.getName()).find()) {
                continue;
            }
            ReferenceIterator references = currentProgram.getReferenceManager().getReferencesTo(symbol.getAddress());
            while (references.hasNext()) {
                Reference reference = references.next();
                Address from = reference.getFromAddress();
                if (from.getAddressSpace().isMemorySpace()) {
                    targets.put(from.getOffset(), symbol.getName());
                    seen.add(symbol.getName());
                }
            }
        }
        return targets;
    }

    private Range[] readPdata() throws Exception {
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null || pdata.getSize() > Integer.MAX_VALUE) {
            return new Range[0];
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        Range[] ranges = new Range[bytes.length / 12];
        for (int index = 0; index < ranges.length; index++) {
            Range range = new Range();
            range.begin = readInt(bytes, index * 12) & 0xffffffffL;
            range.end = readInt(bytes, index * 12 + 4) & 0xffffffffL;
            ranges[index] = range;
        }
        return ranges;
    }

    private Range findRange(Range[] ranges, long rva) {
        int low = 0;
        int high = ranges.length - 1;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            Range range = ranges[middle];
            if (rva < range.begin) {
                high = middle - 1;
            }
            else if (rva >= range.end) {
                low = middle + 1;
            }
            else {
                return range;
            }
        }
        return null;
    }

    private int readInt(byte[] bytes, int offset) {
        return (bytes[offset] & 0xff) | ((bytes[offset + 1] & 0xff) << 8) |
            ((bytes[offset + 2] & 0xff) << 16) | ((bytes[offset + 3] & 0xff) << 24);
    }
}
