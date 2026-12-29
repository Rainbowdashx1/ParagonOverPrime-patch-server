import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

public class RosterMemory extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: RosterMemory <output.tsv> <address> [...]");
        }
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            Files.createDirectories(parent.toPath());
        }
        Memory memory = currentProgram.getMemory();
        try (BufferedWriter writer = Files.newBufferedWriter(output.toPath(), StandardCharsets.UTF_8)) {
            writer.write("requested\taddress\tvalue\tkind\tpreview\n");
            for (int i = 1; i < args.length; i++) {
                Address requested = currentProgram.getAddressFactory().getAddress(args[i]);
                if (requested == null) {
                    throw new IllegalArgumentException("Invalid address: " + args[i]);
                }
                Address start = requested.subtract(0x40);
                for (int offset = 0; offset < 0x140; offset += 8) {
                    Address at = start.add(offset);
                    long value = memory.getLong(at);
                    String kind = "";
                    String preview = "";
                    if (value != 0) {
                        Address pointer = currentProgram.getAddressFactory().getAddress(
                                Long.toHexString(value));
                        MemoryBlock block = memory.getBlock(pointer);
                        if (block != null && block.isInitialized()) {
                            preview = ascii(memory, pointer);
                            if (!preview.isEmpty()) {
                                kind = "ascii";
                            }
                            else {
                                preview = utf16(memory, pointer);
                                if (!preview.isEmpty()) {
                                    kind = "utf16le";
                                }
                                else {
                                    kind = block.getName();
                                }
                            }
                        }
                    }
                    writer.write(requested + "\t" + at + "\t0x" + Long.toHexString(value) +
                            "\t" + kind + "\t" + clean(preview) + "\n");
                }
            }
        }
    }

    private static String ascii(Memory memory, Address address) {
        StringBuilder result = new StringBuilder();
        try {
            for (int i = 0; i < 160; i++) {
                int value = memory.getByte(address.add(i)) & 0xff;
                if (value == 0) {
                    break;
                }
                if (value < 0x20 || value > 0x7e) {
                    return "";
                }
                result.append((char) value);
            }
        }
        catch (Exception ignored) {
            return "";
        }
        return result.length() >= 3 ? result.toString() : "";
    }

    private static String utf16(Memory memory, Address address) {
        StringBuilder result = new StringBuilder();
        try {
            for (int i = 0; i < 80; i++) {
                int value = memory.getShort(address.add(i * 2L)) & 0xffff;
                if (value == 0) {
                    break;
                }
                if (value < 0x20 || value > 0x7e) {
                    return "";
                }
                result.append((char) value);
            }
        }
        catch (Exception ignored) {
            return "";
        }
        return result.length() >= 3 ? result.toString() : "";
    }

    private static String clean(String value) {
        return value.replace("\t", "\\t").replace("\r", "\\r").replace("\n", "\\n");
    }
}
