import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class DecodeStringsAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: DecodeStringsAt <output-file> <address> [...]");
        }
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("address\tencoding\tvalue");
            for (int index = 1; index < args.length; index++) {
                Address address = currentProgram.getAddressFactory().getAddress(args[index]);
                if (address == null) {
                    continue;
                }
                byte[] bytes = new byte[512];
                int count = currentProgram.getMemory().getBytes(address, bytes);
                writer.println(address + "\tascii\t" + decode(bytes, count, false));
                writer.println(address + "\tutf16le\t" + decode(bytes, count, true));
            }
        }
    }

    private String decode(byte[] bytes, int count, boolean utf16) {
        int step = utf16 ? 2 : 1;
        StringBuilder result = new StringBuilder();
        for (int index = 0; index + step <= count; index += step) {
            int value = bytes[index] & 0xff;
            if (utf16) {
                value |= (bytes[index + 1] & 0xff) << 8;
            }
            if (value == 0) {
                break;
            }
            switch (value) {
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
                    if (value < 0x20 || value == 0x7f) {
                        result.append(String.format("\\u%04x", value));
                    }
                    else {
                        result.append((char) value);
                    }
            }
        }
        return result.toString();
    }
}
