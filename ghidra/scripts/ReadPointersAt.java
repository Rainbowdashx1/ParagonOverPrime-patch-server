import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ReadPointersAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 3 || (args.length - 1) % 2 != 0) {
            throw new IllegalArgumentException(
                "Usage: ReadPointersAt <output-file> <address> <count> [address count ...]");
        }
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("address\tvalue");
            for (int argument = 1; argument < args.length; argument += 2) {
                Address start = currentProgram.getAddressFactory().getAddress(args[argument]);
                int count = Integer.parseInt(args[argument + 1]);
                if (start == null || count < 0) {
                    throw new IllegalArgumentException("Invalid address or count");
                }
                byte[] bytes = new byte[count * 8];
                int read = currentProgram.getMemory().getBytes(start, bytes);
                for (int index = 0; index + 8 <= read; index += 8) {
                    long value = 0;
                    for (int byteIndex = 0; byteIndex < 8; byteIndex++) {
                        value |= (long) (bytes[index + byteIndex] & 0xff) << (byteIndex * 8);
                    }
                    writer.println(start.add(index) + "\t" +
                        String.format("%016x", value));
                }
            }
        }
    }
}
