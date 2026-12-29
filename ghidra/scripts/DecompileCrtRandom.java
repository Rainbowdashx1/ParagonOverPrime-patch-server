import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileOptions;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

public class DecompileCrtRandom extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: DecompileCrtRandom <output-directory> <symbol> [...]");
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
        Set<Address> seen = new HashSet<>();
        try (PrintWriter summary = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(new File(directory, "summary.tsv")), StandardCharsets.UTF_8), true)) {
            summary.println("symbol\taddress\tfunction\tstatus");
            for (int index = 1; index < args.length; index++) {
                SymbolIterator symbols = currentProgram.getSymbolTable().getSymbols(args[index]);
                while (symbols.hasNext()) {
                    Symbol symbol = symbols.next();
                    Address address = symbol.getAddress();
                    if (address.isExternalAddress() || !seen.add(address)) {
                        continue;
                    }
                    Function function = currentProgram.getFunctionManager().getFunctionAt(address);
                    if (function == null) {
                        new DisassembleCommand(address, null, true).applyTo(currentProgram, monitor);
                        new CreateFunctionCmd(address).applyTo(currentProgram, monitor);
                        function = currentProgram.getFunctionManager().getFunctionAt(address);
                    }
                    String status = "function_not_found";
                    String body = "";
                    if (function != null) {
                        DecompileResults result = decompiler.decompileFunction(function, 180, monitor);
                        if (result.decompileCompleted() && result.getDecompiledFunction() != null) {
                            status = "ok";
                            body = result.getDecompiledFunction().getC();
                        } else {
                            status = result.getErrorMessage().replace('\t', ' ').replace('\n', ' ');
                        }
                    }
                    String entry = function == null ? "" : function.getEntryPoint().toString();
                    summary.println(args[index] + "\t" + address + "\t" + entry + "\t" + status);
                    try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                            new FileOutputStream(new File(directory, args[index] + "-" + address + ".c")),
                            StandardCharsets.UTF_8), true)) {
                        writer.println("// Symbol: " + args[index]);
                        writer.println("// Address: " + address);
                        writer.println("// Status: " + status);
                        writer.println(body);
                    }
                }
            }
        } finally {
            decompiler.dispose();
        }
    }
}
