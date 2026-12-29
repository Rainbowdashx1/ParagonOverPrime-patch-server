import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.regex.Pattern;

public class ExportNetworkEvidence extends GhidraScript {
    private static final Pattern NETWORK_PATTERN = Pattern.compile(
        "(?i)(https?://|wss?://|api|auth|login|lobby|match|session|server|netmarble|" +
        "overprime|paragon|epicgames|\\beos\\b|socket|gateway|oauth|token|redis|" +
        "mysql|postgres|grpc|certificate|tls|ssl|region|matchmaking|friend|party|chat)"
    );

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: ExportNetworkEvidence <output-directory>");
        }

        File outputDirectory = new File(args[0]);
        if (!outputDirectory.isDirectory() && !outputDirectory.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + outputDirectory);
        }

        exportMetadata(outputDirectory);
        exportStrings(outputDirectory);
        exportExternalSymbols(outputDirectory);
    }

    private void exportMetadata(File outputDirectory) throws Exception {
        File output = new File(outputDirectory, "program-metadata.tsv");
        try (PrintWriter writer = newWriter(output)) {
            writer.println("key\tvalue");
            writer.println("name\t" + clean(currentProgram.getName()));
            writer.println("format\t" + clean(currentProgram.getExecutableFormat()));
            writer.println("path\t" + clean(currentProgram.getExecutablePath()));
            writer.println("sha256\t" + clean(currentProgram.getExecutableSHA256()));
            writer.println("image_base\t" + currentProgram.getImageBase());
            writer.println("language\t" + currentProgram.getLanguageID());
            writer.println("compiler_spec\t" + currentProgram.getCompilerSpec().getCompilerSpecID());
            writer.println("memory_bytes\t" + currentProgram.getMemory().getSize());
        }
    }

    private void exportStrings(File outputDirectory) throws Exception {
        File stringsOutput = new File(outputDirectory, "strings.tsv");
        File networkOutput = new File(outputDirectory, "network-strings.tsv");
        File referencesOutput = new File(outputDirectory, "network-string-references.tsv");

        try (PrintWriter strings = newWriter(stringsOutput);
             PrintWriter network = newWriter(networkOutput);
             PrintWriter references = newWriter(referencesOutput)) {
            strings.println("address\tlength\ttype\tvalue");
            network.println("address\tlength\ttype\tvalue");
            references.println("string_address\tstring\tfrom_address\treference_type\tfunction_address\tfunction_name");

            DataIterator iterator = currentProgram.getListing().getDefinedData(true);
            while (iterator.hasNext()) {
                if (monitor.isCancelled()) {
                    break;
                }

                Data data = iterator.next();
                Object value = data.getValue();
                if (!(value instanceof String)) {
                    continue;
                }

                String text = (String) value;
                if (text.isEmpty()) {
                    continue;
                }

                String address = data.getAddress().toString();
                String row = address + "\t" + data.getLength() + "\t" +
                    clean(data.getDataType().getName()) + "\t" + clean(text);
                strings.println(row);

                if (!NETWORK_PATTERN.matcher(text).find()) {
                    continue;
                }

                network.println(row);
                ReferenceIterator referencesToString = currentProgram.getReferenceManager()
                    .getReferencesTo(data.getAddress());
                while (referencesToString.hasNext()) {
                    Reference reference = referencesToString.next();
                    Address from = reference.getFromAddress();
                    Function function = currentProgram.getFunctionManager().getFunctionContaining(from);
                    references.println(address + "\t" + clean(text) + "\t" + from + "\t" +
                        reference.getReferenceType() + "\t" +
                        (function == null ? "" : function.getEntryPoint().toString()) + "\t" +
                        (function == null ? "" : clean(function.getName(true))));
                }
            }
        }
    }

    private void exportExternalSymbols(File outputDirectory) throws Exception {
        File output = new File(outputDirectory, "external-symbols.tsv");
        try (PrintWriter writer = newWriter(output)) {
            writer.println("address\tlibrary\tname");
            SymbolIterator symbols = currentProgram.getSymbolTable().getExternalSymbols();
            while (symbols.hasNext()) {
                if (monitor.isCancelled()) {
                    break;
                }
                Symbol symbol = symbols.next();
                writer.println(symbol.getAddress() + "\t" +
                    clean(symbol.getParentNamespace().getName(true)) + "\t" +
                    clean(symbol.getName()));
            }
        }
    }

    private PrintWriter newWriter(File file) throws Exception {
        return new PrintWriter(new OutputStreamWriter(
            new FileOutputStream(file), StandardCharsets.UTF_8), true);
    }

    private String clean(String value) {
        if (value == null) {
            return "";
        }
        StringBuilder result = new StringBuilder(value.length());
        for (int index = 0; index < value.length(); index++) {
            char character = value.charAt(index);
            switch (character) {
                case '\\':
                    result.append("\\\\");
                    break;
                case '\t':
                    result.append("\\t");
                    break;
                case '\r':
                    result.append("\\r");
                    break;
                case '\n':
                    result.append("\\n");
                    break;
                default:
                    if (character < 0x20 || character == 0x7f) {
                        result.append(String.format("\\u%04x", (int) character));
                    }
                    else {
                        result.append(character);
                    }
            }
        }
        return result.toString();
    }
}
