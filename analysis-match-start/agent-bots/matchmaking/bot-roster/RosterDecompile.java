import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileOptions;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.MemoryBlock;
import ghidra.program.model.symbol.SourceType;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.LinkedHashMap;
import java.util.Map;

public class RosterDecompile extends GhidraScript {
    private static class Range {
        Address start;
        Address end;
        String requested;

        Range(Address start, Address end, String requested) {
            this.start = start;
            this.end = end;
            this.requested = requested;
        }
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: RosterDecompile <output-directory> <address> [...]");
        }
        File directory = new File(args[0]);
        Files.createDirectories(directory.toPath());
        Map<String, Range> ranges = locateRanges(args);
        for (Range range : ranges.values()) {
            println("Preparing " + range.start + "-" + range.end + " requested at " + range.requested);
            AddressSet body = new AddressSet(range.start, range.end);
            new DisassembleCommand(body, null, true).applyTo(currentProgram, monitor);
            if (currentProgram.getFunctionManager().getFunctionAt(range.start) == null) {
                new CreateFunctionCmd(null, range.start, body, SourceType.DEFAULT)
                        .applyTo(currentProgram, monitor);
            }
        }
        DecompInterface decompiler = new DecompInterface();
        DecompileOptions options = new DecompileOptions();
        options.setMaxPayloadMBytes(100);
        decompiler.setOptions(options);
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(true);
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }
        try (BufferedWriter summary = Files.newBufferedWriter(
                directory.toPath().resolve("summary.tsv"), StandardCharsets.UTF_8)) {
            summary.write("requested\tstart\tend\tstatus\tfile\n");
            for (Range range : ranges.values()) {
                Function function = currentProgram.getFunctionManager().getFunctionAt(range.start);
                String status;
                String code = "";
                if (function == null) {
                    status = "function_creation_failed";
                }
                else {
                    println("Decompiling " + range.start + " requested at " + range.requested);
                    DecompileResults result = decompiler.decompileFunction(function, 120, monitor);
                    if (result.decompileCompleted() && result.getDecompiledFunction() != null) {
                        status = "ok";
                        code = result.getDecompiledFunction().getC();
                    }
                    else {
                        status = clean(result.getErrorMessage());
                        if (status.isEmpty()) {
                            status = "decompilation_failed";
                        }
                    }
                }
                String name = range.start.toString() + ".c";
                try (BufferedWriter output = Files.newBufferedWriter(
                        directory.toPath().resolve(name), StandardCharsets.UTF_8)) {
                    output.write("// Requested: " + range.requested + "\n");
                    output.write("// Entry: " + range.start + "\n");
                    output.write("// End: " + range.end + "\n");
                    output.write("// Status: " + status + "\n");
                    output.write(code);
                }
                summary.write(range.requested + "\t" + range.start + "\t" + range.end + "\t" +
                        status + "\t" + name + "\n");
            }
        }
        finally {
            decompiler.dispose();
        }
    }

    private Map<String, Range> locateRanges(String[] args) throws Exception {
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null || pdata.getSize() > Integer.MAX_VALUE) {
            throw new IllegalStateException("Missing or oversized .pdata");
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        long base = currentProgram.getImageBase().getOffset();
        Map<String, Range> result = new LinkedHashMap<>();
        for (int i = 1; i < args.length; i++) {
            Address requested = currentProgram.getAddressFactory().getAddress(args[i]);
            if (requested == null) {
                throw new IllegalArgumentException("Invalid address: " + args[i]);
            }
            long address = requested.getOffset();
            for (int offset = 0; offset + 12 <= bytes.length; offset += 12) {
                long start = base + u32(bytes, offset);
                long end = base + u32(bytes, offset + 4);
                if (address >= start && address < end) {
                    String key = Long.toHexString(start);
                    if (!result.containsKey(key)) {
                        result.put(key, new Range(currentProgram.getAddressFactory().getAddress(key),
                                currentProgram.getAddressFactory().getAddress(Long.toHexString(end - 1)),
                                requested.toString()));
                    }
                    break;
                }
            }
        }
        return result;
    }

    private static long u32(byte[] bytes, int offset) {
        return (long) (bytes[offset] & 0xff) | ((long) (bytes[offset + 1] & 0xff) << 8) |
                ((long) (bytes[offset + 2] & 0xff) << 16) | ((long) (bytes[offset + 3] & 0xff) << 24);
    }

    private static String clean(String value) {
        return value == null ? "" : value.replace("\t", "\\t").replace("\r", "\\r")
                .replace("\n", "\\n");
    }
}
