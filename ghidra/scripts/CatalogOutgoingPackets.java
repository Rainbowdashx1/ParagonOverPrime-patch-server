import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class CatalogOutgoingPackets extends GhidraScript {
    private static final Pattern UNKNOWN_ADDRESS = Pattern.compile("&(?:UNK|DAT)_([0-9a-fA-F]+)");
    private static final Pattern PROTOCOL_LITERAL = Pattern.compile(
        "FUN_141d7(?:df70|e0a0)\\([^\"]*\"([^\"]+)\"");
    private static final Pattern FIELD_LITERAL = Pattern.compile(
        "FUN_1408b88b0\\([^\"]*\"([^\"]+)\"");
    private static final Map<String, String> SETTER_TYPES = createSetterTypes();

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 2) {
            throw new IllegalArgumentException(
                "Usage: CatalogOutgoingPackets <decompiled-directory> <output-file>");
        }
        File directory = new File(args[0]);
        File[] files = directory.listFiles((dir, name) -> name.endsWith(".c"));
        if (files == null) {
            throw new IllegalStateException("Cannot read decompiled directory: " + directory);
        }
        Arrays.sort(files, Comparator.comparing(File::getName));

        File output = new File(args[1]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("function\tprotocol_address\tprotocol\tfield_address\tfield\tvalue_type\tsetter");
            for (File file : files) {
                catalogFile(writer, file);
            }
        }
    }

    private void catalogFile(PrintWriter writer, File file) throws Exception {
        String text = Files.readString(file.toPath(), StandardCharsets.UTF_8);
        String[] lines = text.split("\\R", -1);
        String function = file.getName().substring(0, file.getName().length() - 2);
        for (int index = 0; index < lines.length; index++) {
            if (!lines[index].contains("FUN_141a48be0")) {
                continue;
            }
            String protocolAddress = findProtocolAddress(lines, index);
            String protocol;
            if (protocolAddress != null && protocolAddress.startsWith("literal:")) {
                protocol = protocolAddress.substring("literal:".length());
                protocolAddress = null;
            }
            else {
                protocol = protocolAddress == null ? "" : decodeAscii(protocolAddress);
            }
            int end = index + 1;
            while (end < lines.length && !lines[end].contains("FUN_141a48be0")) {
                end++;
            }
            List<String> fields = extractFields(lines, index + 1, end);
            if (fields.isEmpty()) {
                writer.println(function + "\t" + clean(protocolAddress) + "\t" + clean(protocol) +
                    "\t\t\t\t");
            }
            else {
                for (String field : fields) {
                    writer.println(function + "\t" + clean(protocolAddress) + "\t" + clean(protocol) +
                        "\t" + field);
                }
            }
            index = end - 1;
        }
    }

    private String findProtocolAddress(String[] lines, int callIndex) {
        for (int index = callIndex; index >= 0 && index >= callIndex - 8; index--) {
            Matcher literal = PROTOCOL_LITERAL.matcher(lines[index]);
            if (literal.find()) {
                return "literal:" + literal.group(1);
            }
            Matcher matcher = UNKNOWN_ADDRESS.matcher(lines[index]);
            if (matcher.find()) {
                return matcher.group(1);
            }
        }
        return null;
    }

    private List<String> extractFields(String[] lines, int start, int end) {
        Map<String, String> fields = new LinkedHashMap<>();
        for (int index = start; index < end; index++) {
            if (!lines[index].contains("FUN_1408b88b0")) {
                continue;
            }
            Matcher matcher = UNKNOWN_ADDRESS.matcher(lines[index]);
            String fieldAddress = "";
            String field;
            if (matcher.find()) {
                fieldAddress = matcher.group(1);
                field = decodeAscii(fieldAddress);
            }
            else {
                Matcher literal = FIELD_LITERAL.matcher(lines[index]);
                if (!literal.find()) {
                    continue;
                }
                field = literal.group(1);
            }
            for (int lookahead = index + 1; lookahead < end && lookahead <= index + 5; lookahead++) {
                String setter = findSetter(lines[lookahead]);
                if (setter == null) {
                    continue;
                }
                String row = clean(fieldAddress) + "\t" + clean(field) + "\t" +
                    SETTER_TYPES.get(setter) + "\t" + setter;
                fields.putIfAbsent(row, row);
                break;
            }
        }
        return new ArrayList<>(fields.keySet());
    }

    private String findSetter(String line) {
        for (String setter : SETTER_TYPES.keySet()) {
            if (line.contains(setter)) {
                return setter;
            }
        }
        return null;
    }

    private String decodeAscii(String addressText) {
        try {
            Address address = currentProgram.getAddressFactory().getAddress(addressText);
            if (address == null) {
                return "";
            }
            byte[] bytes = new byte[256];
            int count = currentProgram.getMemory().getBytes(address, bytes);
            StringBuilder result = new StringBuilder();
            boolean utf16 = count >= 4 && bytes[1] == 0 && bytes[2] != 0 && bytes[3] == 0;
            int step = utf16 ? 2 : 1;
            for (int index = 0; index + step <= count; index += step) {
                int value = bytes[index] & 0xff;
                if (utf16) {
                    value |= (bytes[index + 1] & 0xff) << 8;
                }
                if (value == 0) {
                    break;
                }
                if (value < 0x20 || value > 0x7e) {
                    return "";
                }
                result.append((char) value);
            }
            return result.toString();
        }
        catch (Exception exception) {
            return "";
        }
    }

    private static Map<String, String> createSetterTypes() {
        Map<String, String> types = new LinkedHashMap<>();
        types.put("FUN_141d9d930", "string");
        types.put("FUN_141d9d5e0", "number");
        types.put("FUN_141d9d6f0", "object");
        types.put("FUN_141d9d4c0", "boolean");
        return types;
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
