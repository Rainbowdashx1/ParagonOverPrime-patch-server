import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.MemoryBlock;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

public class RosterReferences extends GhidraScript {
    private static class Range {
        long start;
        long end;

        Range(long start, long end) {
            this.start = start;
            this.end = end;
        }
    }

    private final List<Range> ranges = new ArrayList<>();

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: RosterReferences <output.tsv> <address> [...]");
        }
        Set<Long> targets = new HashSet<>();
        for (int i = 1; i < args.length; i++) {
            Address address = currentProgram.getAddressFactory().getAddress(args[i]);
            if (address == null) {
                throw new IllegalArgumentException("Invalid address: " + args[i]);
            }
            targets.add(address.getOffset());
        }
        loadRanges();
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            Files.createDirectories(parent.toPath());
        }
        try (BufferedWriter writer = Files.newBufferedWriter(output.toPath(), StandardCharsets.UTF_8)) {
            writer.write("kind\tfrom\ttarget\tfunction_start\tfunction_end\tbytes\n");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (monitor.isCancelled()) {
                    break;
                }
                if (!block.isInitialized() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                if (block.isExecute()) {
                    scanCode(writer, block, bytes, targets);
                }
                else {
                    scanPointers(writer, block, bytes, targets);
                }
            }
        }
    }

    private void loadRanges() throws Exception {
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null || pdata.getSize() > Integer.MAX_VALUE) {
            throw new IllegalStateException("Missing or oversized .pdata");
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        long base = currentProgram.getImageBase().getOffset();
        for (int i = 0; i + 12 <= bytes.length; i += 12) {
            long start = base + u32(bytes, i);
            long end = base + u32(bytes, i + 4);
            if (end > start) {
                ranges.add(new Range(start, end));
            }
        }
        ranges.sort(Comparator.comparingLong(range -> range.start));
    }

    private Range containing(long address) {
        int low = 0;
        int high = ranges.size() - 1;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            Range range = ranges.get(middle);
            if (address < range.start) {
                high = middle - 1;
            }
            else if (address >= range.end) {
                low = middle + 1;
            }
            else {
                return range;
            }
        }
        return null;
    }

    private void scanCode(BufferedWriter writer, MemoryBlock block, byte[] bytes,
            Set<Long> targets) throws Exception {
        long base = block.getStart().getOffset();
        for (int i = 0; i + 5 <= bytes.length; i++) {
            int first = bytes[i] & 0xff;
            if (first == 0xe8 || first == 0xe9) {
                long from = base + i;
                long target = from + 5 + i32(bytes, i + 1);
                if (targets.contains(target)) {
                    emit(writer, first == 0xe8 ? "call" : "jump", from, target, bytes, i, 5);
                }
            }
            int prefix = first >= 0x40 && first <= 0x4f ? 1 : 0;
            if (i + prefix + 6 > bytes.length) {
                continue;
            }
            int opcode = bytes[i + prefix] & 0xff;
            if (opcode != 0x8d && opcode != 0x8b && opcode != 0x8a && opcode != 0x89 &&
                    opcode != 0x88 && opcode != 0xc7 && opcode != 0xc6) {
                continue;
            }
            int modrm = bytes[i + prefix + 1] & 0xff;
            if ((modrm & 0xc7) != 0x05 ||
                    ((opcode == 0xc7 || opcode == 0xc6) && (modrm & 0x38) != 0)) {
                continue;
            }
            int immediate = opcode == 0xc7 ? 4 : opcode == 0xc6 ? 1 : 0;
            int length = prefix + 6 + immediate;
            long from = base + i;
            long target = from + length + i32(bytes, i + prefix + 2);
            if (targets.contains(target)) {
                emit(writer, "rip", from, target, bytes, i, length);
            }
        }
    }

    private void scanPointers(BufferedWriter writer, MemoryBlock block, byte[] bytes,
            Set<Long> targets) throws Exception {
        long base = block.getStart().getOffset();
        for (int i = 0; i + 8 <= bytes.length; i++) {
            long value = 0;
            for (int j = 0; j < 8; j++) {
                value |= (long) (bytes[i + j] & 0xff) << (j * 8);
            }
            if (targets.contains(value)) {
                emit(writer, "pointer", base + i, value, bytes, i, 8);
            }
        }
    }

    private void emit(BufferedWriter writer, String kind, long from, long target,
            byte[] bytes, int offset, int length) throws Exception {
        Range range = containing(from);
        StringBuilder hex = new StringBuilder();
        for (int i = 0; i < length; i++) {
            if (i != 0) {
                hex.append(' ');
            }
            hex.append(String.format("%02X", bytes[offset + i] & 0xff));
        }
        writer.write(kind + "\t" + Long.toHexString(from) + "\t" + Long.toHexString(target) +
                "\t" + (range == null ? "" : Long.toHexString(range.start)) +
                "\t" + (range == null ? "" : Long.toHexString(range.end)) +
                "\t" + hex + "\n");
    }

    private static int i32(byte[] bytes, int offset) {
        return (bytes[offset] & 0xff) | ((bytes[offset + 1] & 0xff) << 8) |
                ((bytes[offset + 2] & 0xff) << 16) | ((bytes[offset + 3] & 0xff) << 24);
    }

    private static long u32(byte[] bytes, int offset) {
        return i32(bytes, offset) & 0xffffffffL;
    }
}
