import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileOptions;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class DecompileDiscoveredFunctionsAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException(
                "Usage: DecompileDiscoveredFunctionsAt <output-directory> <entry> [...]");
        }
        File directory = new File(args[0]);
        if (!directory.isDirectory() && !directory.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + directory);
        }
        DecompInterface decompiler = new DecompInterface();
        DecompileOptions options = new DecompileOptions();
        options.setMaxPayloadMBytes(100);
        decompiler.setOptions(options);
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }
        try {
            for (int index = 1; index < args.length; index++) {
                Address entry = currentProgram.getAddressFactory().getAddress(args[index]);
                if (entry == null) {
                    throw new IllegalArgumentException("Invalid address: " + args[index]);
                }
                new DisassembleCommand(entry, null, true).applyTo(currentProgram, monitor);
                Function function = currentProgram.getFunctionManager().getFunctionAt(entry);
                if (function == null) {
                    new CreateFunctionCmd(entry).applyTo(currentProgram, monitor);
                    function = currentProgram.getFunctionManager().getFunctionAt(entry);
                }
                String status = "function_not_found";
                String body = "";
                if (function != null) {
                    DecompileResults result = decompiler.decompileFunction(function, 180, monitor);
                    if (result.decompileCompleted() && result.getDecompiledFunction() != null) {
                        status = "ok";
                        body = result.getDecompiledFunction().getC();
                    }
                    else {
                        status = result.getErrorMessage().replace('\t', ' ').replace('\n', ' ');
                    }
                }
                try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                        new FileOutputStream(new File(directory, args[index] + ".c")),
                        StandardCharsets.UTF_8), true)) {
                    writer.println("// Entry: " + args[index]);
                    writer.println("// Status: " + status);
                    writer.println(body);
                }
            }
        }
        finally {
            decompiler.dispose();
        }
    }
}
