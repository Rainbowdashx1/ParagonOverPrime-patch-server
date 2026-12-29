import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;
import ghidra.program.model.symbol.Reference;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.LinkedHashSet;
import java.util.Set;

public class ExplicitBotText extends GhidraScript {
    private Memory memory;
    private File directory;
    private DecompInterface decompiler;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: ExplicitBotText <output-directory>");
        }
        directory = new File(args[0]);
        Files.createDirectories(directory.toPath());
        memory = currentProgram.getMemory();
        decompiler = new DecompInterface();
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }
        try {
            Set<Function> functions = new LinkedHashSet<>();
            try (PrintWriter writer = new PrintWriter(Files.newBufferedWriter(directory.toPath().resolve("string-references.tsv"), StandardCharsets.UTF_8))) {
                writer.println("value\taddress\treference\tfunction");
                for (String value : new String[] {"TextProperty", "OPMobaAIController", "OPPingSystemComponent"}) {
                    for (Address address : findWideString(value)) {
                        Set<Address> references = new LinkedHashSet<>();
                        for (Reference reference : currentProgram.getReferenceManager().getReferencesTo(address)) {
                            references.add(reference.getFromAddress());
                        }
                        if (references.isEmpty()) {
                            writer.println(value + "\t" + address + "\t\t");
                        }
                        for (Address reference : references) {
                            Function function = currentProgram.getFunctionManager().getFunctionContaining(reference);
                            writer.println(value + "\t" + address + "\t" + reference + "\t" +
                                (function == null ? "" : function.getEntryPoint()));
                            if (function != null) {
                                functions.add(function);
                            }
                        }
                    }
                }
            }
            functions.add(currentProgram.getFunctionManager().getFunctionAt(address(0x141ca4b90L)));
            File output = new File(directory, "decompiled");
            Files.createDirectories(output.toPath());
            try (PrintWriter summary = new PrintWriter(Files.newBufferedWriter(output.toPath().resolve("summary.tsv"), StandardCharsets.UTF_8))) {
                summary.println("entry\tend\tstatus");
                for (Function function : functions) {
                    if (function == null) {
                        continue;
                    }
                    DecompileResults result = decompiler.decompileFunction(function, 120, monitor);
                    String status = result.decompileCompleted() && result.getDecompiledFunction() != null ? "ok" : "failed";
                    summary.println(function.getEntryPoint() + "\t" + function.getBody().getMaxAddress() + "\t" + status);
                    if (status.equals("ok")) {
                        Files.writeString(new File(output, function.getEntryPoint().toString() + ".c").toPath(),
                            result.getDecompiledFunction().getC(), StandardCharsets.UTF_8);
                    }
                }
            }
        }
        finally {
            decompiler.dispose();
        }
    }

    private Set<Address> findWideString(String value) throws Exception {
        byte[] needle = value.getBytes(StandardCharsets.UTF_16LE);
        byte[] withNull = new byte[needle.length + 2];
        System.arraycopy(needle, 0, withNull, 0, needle.length);
        Set<Address> result = new LinkedHashSet<>();
        for (MemoryBlock block : memory.getBlocks()) {
            if (!block.isInitialized()) {
                continue;
            }
            Address cursor = block.getStart();
            while (cursor != null && cursor.compareTo(block.getEnd()) <= 0) {
                Address found = memory.findBytes(cursor, block.getEnd(), withNull, null, true, monitor);
                if (found == null) {
                    break;
                }
                result.add(found);
                cursor = found.add(2);
            }
        }
        return result;
    }

    private Address address(long value) {
        return currentProgram.getAddressFactory().getAddress(Long.toUnsignedString(value, 16));
    }
}
