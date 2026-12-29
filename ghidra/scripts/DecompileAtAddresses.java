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

public class DecompileAtAddresses extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException(
                "Usage: DecompileAtAddresses <output-directory> <address> [address ...]");
        }

        File outputDirectory = new File(args[0]);
        if (!outputDirectory.isDirectory() && !outputDirectory.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + outputDirectory);
        }

        DecompInterface decompiler = new DecompInterface();
        decompiler.setOptions(new DecompileOptions());
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(true);
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }

        try (PrintWriter summary = newWriter(new File(outputDirectory, "summary.tsv"))) {
            summary.println("requested_address\tfunction_address\tfunction_name\tstatus\tfile");
            for (int index = 1; index < args.length; index++) {
                if (monitor.isCancelled()) {
                    break;
                }
                decompileAddress(decompiler, summary, outputDirectory, args[index]);
            }
        }
        finally {
            decompiler.dispose();
        }
    }

    private void decompileAddress(DecompInterface decompiler, PrintWriter summary,
            File outputDirectory, String requestedAddress) throws Exception {
        Address address = currentProgram.getAddressFactory().getAddress(requestedAddress);
        if (address == null) {
            summary.println(requestedAddress + "\t\t\tinvalid_address\t");
            return;
        }

        Function function = currentProgram.getFunctionManager().getFunctionAt(address);
        if (function == null) {
            function = currentProgram.getFunctionManager().getFunctionContaining(address);
        }
        if (function == null) {
            summary.println(requestedAddress + "\t\t\tfunction_not_found\t");
            return;
        }

        String functionAddress = function.getEntryPoint().toString();
        String fileName = functionAddress + ".c";
        DecompileResults results = decompiler.decompileFunction(function, 180, monitor);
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

        File output = new File(outputDirectory, fileName);
        try (PrintWriter writer = newWriter(output)) {
            writer.println("// Function: " + clean(function.getName(true)));
            writer.println("// Entry: " + functionAddress);
            writer.println("// Status: " + status);
            writer.println(body);
        }
        summary.println(requestedAddress + "\t" + functionAddress + "\t" +
            clean(function.getName(true)) + "\t" + status + "\t" + fileName);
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
