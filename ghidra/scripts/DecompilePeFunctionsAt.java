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

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class DecompilePeFunctionsAt extends GhidraScript {
    private static class FunctionRange {
        Address entry;
        Address end;
        List<String> requested = new ArrayList<>();
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException(
                "Usage: DecompilePeFunctionsAt <output-directory> <code-address> [...]");
        }

        File outputDirectory = new File(args[0]);
        if (!outputDirectory.isDirectory() && !outputDirectory.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + outputDirectory);
        }

        Map<String, FunctionRange> ranges = findFunctionRanges(args);
        createFunctions(ranges);
        decompileFunctions(ranges, outputDirectory);
    }

    private Map<String, FunctionRange> findFunctionRanges(String[] args) throws Exception {
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null) {
            throw new IllegalStateException("Missing .pdata memory block");
        }
        if (pdata.getSize() > Integer.MAX_VALUE) {
            throw new IllegalStateException("Oversized .pdata memory block");
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        long imageBase = currentProgram.getImageBase().getOffset();
        Map<String, FunctionRange> ranges = new LinkedHashMap<>();

        for (int argument = 1; argument < args.length; argument++) {
            Address requested = currentProgram.getAddressFactory().getAddress(args[argument]);
            if (requested == null) {
                throw new IllegalArgumentException("Invalid address: " + args[argument]);
            }
            FunctionRange match = null;
            for (int offset = 0; offset + 12 <= bytes.length; offset += 12) {
                long beginRva = readUnsignedInt(bytes, offset);
                long endRva = readUnsignedInt(bytes, offset + 4);
                if (endRva <= beginRva) {
                    continue;
                }
                long requestedOffset = requested.getOffset() - imageBase;
                if (requestedOffset >= beginRva && requestedOffset < endRva) {
                    match = new FunctionRange();
                    match.entry = currentProgram.getImageBase().add(beginRva);
                    match.end = currentProgram.getImageBase().add(endRva - 1);
                    break;
                }
            }
            if (match == null) {
                println("No .pdata function contains " + requested + "; leaving it for full analysis");
                continue;
            }
            String key = match.entry.toString();
            FunctionRange existing = ranges.get(key);
            if (existing == null) {
                match.requested.add(requested.toString());
                ranges.put(key, match);
            }
            else {
                existing.requested.add(requested.toString());
            }
        }
        return ranges;
    }

    private void createFunctions(Map<String, FunctionRange> ranges) {
        for (FunctionRange range : ranges.values()) {
            println("Creating function " + range.entry + "-" + range.end);
            AddressSet body = new AddressSet(range.entry, range.end);
            DisassembleCommand disassemble = new DisassembleCommand(body, null, true);
            disassemble.applyTo(currentProgram, monitor);
            Function function = currentProgram.getFunctionManager().getFunctionAt(range.entry);
            if (function == null) {
                CreateFunctionCmd create = new CreateFunctionCmd(
                    null, range.entry, body, SourceType.DEFAULT);
                create.applyTo(currentProgram, monitor);
                function = currentProgram.getFunctionManager().getFunctionAt(range.entry);
            }
            if (function == null) {
                throw new IllegalStateException("Could not create function at " + range.entry);
            }
        }
    }

    private void decompileFunctions(Map<String, FunctionRange> ranges, File outputDirectory)
            throws Exception {
        DecompInterface decompiler = new DecompInterface();
        DecompileOptions options = new DecompileOptions();
        options.setMaxPayloadMBytes(100);
        decompiler.setOptions(options);
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(true);
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }

        try (PrintWriter summary = newWriter(new File(outputDirectory, "summary.tsv"))) {
            summary.println("function_entry\tfunction_end\trequested_addresses\tstatus\tfile");
            for (FunctionRange range : ranges.values()) {
                Function function = currentProgram.getFunctionManager().getFunctionAt(range.entry);
                String fileName = range.entry + ".c";
                DecompileResults results = decompiler.decompileFunction(function, 300, monitor);
                String status;
                String body = "";
                if (results.decompileCompleted() && results.getDecompiledFunction() != null) {
                    status = "ok";
                    body = results.getDecompiledFunction().getC();
                }
                else {
                    status = clean(results.getErrorMessage());
                    if (status.isEmpty()) {
                        status = "decompilation_failed";
                    }
                }
                try (PrintWriter writer = newWriter(new File(outputDirectory, fileName))) {
                    writer.println("// Entry: " + range.entry);
                    writer.println("// Requested addresses: " + String.join(", ", range.requested));
                    writer.println("// Status: " + status);
                    writer.println(body);
                }
                summary.println(range.entry + "\t" + range.end + "\t" +
                    clean(String.join(",", range.requested)) + "\t" + status + "\t" + fileName);
            }
        }
        finally {
            decompiler.dispose();
        }
    }

    private long readUnsignedInt(byte[] bytes, int offset) {
        return (long) (bytes[offset] & 0xff) |
            ((long) (bytes[offset + 1] & 0xff) << 8) |
            ((long) (bytes[offset + 2] & 0xff) << 16) |
            ((long) (bytes[offset + 3] & 0xff) << 24);
    }

    private PrintWriter newWriter(File file) throws Exception {
        return new PrintWriter(new OutputStreamWriter(
            new FileOutputStream(file), StandardCharsets.UTF_8), true);
    }

    private String clean(String value) {
        if (value == null) {
            return "";
        }
        return value.replace("\\", "\\\\")
            .replace("\t", "\\t")
            .replace("\r", "\\r")
            .replace("\n", "\\n");
    }
}
