import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.Memory;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.LinkedHashMap;
import java.util.Map;

public class InspectBotAIRegistrations extends GhidraScript {
    private Memory memory;
    private File directory;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: InspectBotAIRegistrations <output-directory>");
        }
        directory = new File(args[0]);
        Files.createDirectories(directory.toPath());
        memory = currentProgram.getMemory();
        Map<String, Long> classes = new LinkedHashMap<>();
        classes.put("AAIController", 0x14569fe20L);
        classes.put("UBrainComponent", 0x1456aa380L);
        classes.put("APawn", 0x1455a3f70L);
        classes.put("AController", 0x1454bf5d0L);
        for (Map.Entry<String, Long> entry : classes.entrySet()) {
            inspect(entry.getKey(), entry.getValue());
        }
    }

    private void inspect(String name, long info) throws Exception {
        int functionCount = memory.getInt(address(info + 0x3c));
        int propertyCount = memory.getInt(address(info + 0x40));
        long functions = memory.getLong(address(info + 0x20));
        long properties = memory.getLong(address(info + 0x28));
        try (PrintWriter out = writer(name + "-functions.tsv")) {
            out.println("index\tthunk\tname\tclass_info\tfunction_table\tdeclared_count");
            for (int index = 0; index < functionCount; index++) {
                long thunk = memory.getLong(address(functions + index * 16L));
                String functionName = ascii(memory.getLong(address(functions + index * 16L + 8)));
                out.println(index + "\t" + hex(thunk) + "\t" + functionName + "\t" + hex(info) +
                    "\t" + hex(functions) + "\t" + functionCount);
            }
        }
        try (PrintWriter out = writer(name + "-properties.tsv")) {
            out.println("index\tdescriptor\tname\traw_type\ttype\tarray_dim\toffset\tflags\tnet\tauxiliary\tclass_info\tproperty_table\tdeclared_count");
            for (int index = 0; index < propertyCount; index++) {
                long descriptor = memory.getLong(address(properties + index * 8L));
                String propertyName = ascii(memory.getLong(address(descriptor)));
                int rawType = memory.getInt(address(descriptor + 0x18));
                long flags = memory.getLong(address(descriptor + 0x10));
                out.println(index + "\t" + hex(descriptor) + "\t" + propertyName + "\t0x" +
                    Integer.toHexString(rawType) + "\t" + (rawType & 0x1f) + "\t" +
                    memory.getInt(address(descriptor + 0x20)) + "\t0x" +
                    Integer.toHexString(memory.getInt(address(descriptor + 0x24))) + "\t0x" +
                    Long.toHexString(flags) + "\t" + ((flags & 0x20L) != 0) + "\t" +
                    hex(memory.getLong(address(descriptor + 0x28))) + "\t" + hex(info) + "\t" +
                    hex(properties) + "\t" + propertyCount);
            }
        }
    }

    private String ascii(long value) throws Exception {
        StringBuilder result = new StringBuilder();
        for (int index = 0; index < 256; index++) {
            int next = memory.getByte(address(value + index)) & 0xff;
            if (next == 0) {
                return result.toString();
            }
            if (next < 0x20 || next > 0x7e) {
                throw new IllegalStateException("Invalid ASCII at " + hex(value));
            }
            result.append((char) next);
        }
        throw new IllegalStateException("Unterminated ASCII at " + hex(value));
    }

    private Address address(long value) {
        return currentProgram.getAddressFactory().getAddress(Long.toUnsignedString(value, 16));
    }

    private String hex(long value) {
        return "0x" + Long.toUnsignedString(value, 16);
    }

    private PrintWriter writer(String name) throws Exception {
        return new PrintWriter(Files.newBufferedWriter(new File(directory, name).toPath(), StandardCharsets.UTF_8), true);
    }
}
