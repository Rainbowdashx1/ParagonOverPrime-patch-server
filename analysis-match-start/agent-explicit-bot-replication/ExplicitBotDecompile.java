import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

public class ExplicitBotDecompile extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: ExplicitBotDecompile <output-directory> <address> [...]");
        }
        File directory = new File(args[0]);
        Files.createDirectories(directory.toPath());
        DecompInterface decompiler = new DecompInterface();
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }
        try (PrintWriter summary = new PrintWriter(Files.newBufferedWriter(directory.toPath().resolve("summary.tsv"), StandardCharsets.UTF_8))) {
            summary.println("requested\tentry\tend\tstatus");
            for (int index = 1; index < args.length; index++) {
                Address address = currentProgram.getAddressFactory().getAddress(args[index]);
                Function function = currentProgram.getFunctionManager().getFunctionAt(address);
                if (function == null) {
                    disassemble(address);
                    function = createFunction(address, null);
                }
                if (function == null) {
                    summary.println(args[index] + "\t\t\tmissing");
                    continue;
                }
                DecompileResults result = decompiler.decompileFunction(function, 120, monitor);
                String status = result.decompileCompleted() && result.getDecompiledFunction() != null ? "ok" : "failed";
                summary.println(args[index] + "\t" + function.getEntryPoint() + "\t" + function.getBody().getMaxAddress() + "\t" + status);
                if (status.equals("ok")) {
                    Files.writeString(new File(directory, args[index] + ".c").toPath(),
                        result.getDecompiledFunction().getC(), StandardCharsets.UTF_8);
                }
            }
        }
        finally {
            decompiler.dispose();
        }
    }
}
