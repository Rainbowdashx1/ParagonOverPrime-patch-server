import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;

public class ExplicitBotNative extends GhidraScript {
    private Memory memory;
    private File directory;
    private DecompInterface decompiler;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: ExplicitBotNative <output-directory>");
        }
        directory = new File(args[0]);
        Files.createDirectories(directory.toPath());
        memory = currentProgram.getMemory();
        decompiler = new DecompInterface();
        if (!decompiler.openProgram(currentProgram)) {
            throw new IllegalStateException(decompiler.getLastMessage());
        }
        try {
            metadata();
            classInfo("AOP_PlayerState", 0x144cd68d0L);
            rpcParameters();
            decompileFunctions();
            scanFunctions("AOPPlayerAIController", 0x141baed60L);
            try {
                long aiInfo = locateClassInfo(0x141baed60L);
                classInfo("AOPPlayerAIController", aiInfo);
                classProperties("AOPPlayerAIController", aiInfo);
            }
            catch (IllegalStateException error) {
                Files.writeString(directory.toPath().resolve("AOPPlayerAIController-registration-status.tsv"),
                    "field\tvalue\nregistration_found\tfalse\ndetail\t" + error.getMessage() + "\n",
                    StandardCharsets.UTF_8);
            }
        }
        finally {
            decompiler.dispose();
        }
    }

    private void metadata() throws Exception {
        try (PrintWriter writer = newWriter(new File(directory, "program-metadata.tsv"))) {
            writer.println("field\tvalue");
            writer.println("program\t" + currentProgram.getName());
            writer.println("md5\t" + currentProgram.getExecutableMD5());
            writer.println("sha256\t" + currentProgram.getExecutableSHA256());
            writer.println("moba_class_name\t" + wideString(0x144e2334aL));
            writer.println("creator\t0x1416162f0");
            writer.println("ai_class_getter\t0x141baed60");
        }
    }

    private long locateClassInfo(long getter) throws Exception {
        Set<Address> pointers = findQwordPointers(getter);
        try (PrintWriter writer = newWriter(new File(directory, "ai-getter-pointers.tsv"))) {
            writer.println("address\tqword0\tqword8\tqword10\tqword28\tfunctions@3c\tproperties@40");
            for (Address pointer : pointers) {
                writer.println(pointer + "\t" + hex(qword(pointer.getOffset())) + "\t" +
                    hex(qword(pointer.getOffset() + 8)) + "\t" + hex(qword(pointer.getOffset() + 0x10)) +
                    "\t" + hex(qword(pointer.getOffset() + 0x28)) + "\t" +
                    memory.getInt(pointer.add(0x3c)) + "\t" + memory.getInt(pointer.add(0x40)));
            }
        }
        for (Address pointer : pointers) {
            long candidate = pointer.getOffset();
            int functions = memory.getInt(pointer.add(0x3c));
            int properties = memory.getInt(pointer.add(0x40));
            if (functions >= 0 && functions < 512 && properties >= 0 && properties < 512 &&
                memory.getBlock(address(memory.getLong(pointer.add(0x28)))) != null) {
                return candidate;
            }
        }
        throw new IllegalStateException("Cannot locate class registration for " + hex(getter));
    }

    private void classInfo(String name, long info) throws Exception {
        try (PrintWriter writer = newWriter(new File(directory, name + "-registration.tsv"))) {
            writer.println("offset\tvalue");
            for (int offset = 0; offset <= 0x48; offset += 8) {
                writer.println("0x" + Integer.toHexString(offset) + "\t" + hex(qword(info + offset)));
            }
            writer.println("property_count@40\t" + memory.getInt(address(info + 0x40)));
            writer.println("function_count@3c\t" + memory.getInt(address(info + 0x3c)));
        }
    }

    private void classProperties(String className, long info) throws Exception {
        long properties = memory.getLong(address(info + 0x28));
        int count = memory.getInt(address(info + 0x40));
        require(count >= 0 && count < 512, className + " property count");
        try (PrintWriter writer = newWriter(new File(directory, className + "-properties.tsv"))) {
            writer.println("index\tdescriptor\tname\ttype\traw_type\tarray_dim\toffset\tflags\tauxiliary");
            for (int index = 0; index < count; index++) {
                long descriptor = memory.getLong(address(properties + index * 8L));
                int rawType = memory.getInt(address(descriptor + 0x18));
                writer.println(index + "\t" + hex(descriptor) + "\t" + string(memory.getLong(address(descriptor))) +
                    "\t" + (rawType & 0x1f) + "\t0x" + Integer.toHexString(rawType) + "\t" +
                    memory.getInt(address(descriptor + 0x20)) + "\t0x" +
                    Integer.toHexString(memory.getInt(address(descriptor + 0x24))) + "\t0x" +
                    Long.toHexString(memory.getLong(address(descriptor + 0x10))) + "\t" +
                    hex(memory.getLong(address(descriptor + 0x28))));
            }
        }
    }

    private void scanFunctions(String className, long getter) throws Exception {
        Set<Address> pointers = findQwordPointers(getter);
        List<Long> descriptors = new ArrayList<>();
        for (Address pointer : pointers) {
            if (isFunctionDescriptor(pointer, getter)) {
                descriptors.add(pointer.getOffset());
            }
        }
        descriptors.sort(Comparator.naturalOrder());
        try (PrintWriter writer = newWriter(new File(directory, className + "-functions.tsv"))) {
            writer.println("descriptor\tname\tflags\tparms_size\tproperty_count\tproperties\tnet\treliable");
            for (long descriptor : descriptors) {
                writer.println(hex(descriptor) + "\t" + string(memory.getLong(address(descriptor + 0x10))) +
                    "\t0x" + Integer.toHexString(memory.getInt(address(descriptor + 0x40))) + "\t" +
                    hex(memory.getLong(address(descriptor + 0x28))) + "\t" +
                    memory.getInt(address(descriptor + 0x38)) + "\t" +
                    hex(memory.getLong(address(descriptor + 0x30))) + "\t" +
                    ((memory.getInt(address(descriptor + 0x40)) & 0x40) != 0) + "\t" +
                    ((memory.getInt(address(descriptor + 0x40)) & 0x80) != 0));
            }
        }
    }

    private void rpcParameters() throws Exception {
        long[][] functions = {
            {68, 0x145d94320L}, {69, 0x145d94370L}, {70, 0x145d943c0L},
            {86, 0x145d94be0L}, {88, 0x145d94c80L}, {90, 0x145d94d70L},
            {91, 0x145d94dc0L}, {92, 0x145d94d20L}, {94, 0x145d94e60L}
        };
        try (PrintWriter writer = newWriter(new File(directory, "player-state-rpc-parameters.tsv"))) {
            writer.println("handle\tfunction\tdescriptor\tflags\tparms_size\tparameter_index\tparameter\tparameter_descriptor\ttype\traw_type\tarray_dim\toffset\tproperty_flags\tauxiliary");
            for (long[] function : functions) {
                long descriptor = function[1];
                String name = string(memory.getLong(address(descriptor + 0x10)));
                int flags = memory.getInt(address(descriptor + 0x40));
                int count = memory.getInt(address(descriptor + 0x38));
                long properties = memory.getLong(address(descriptor + 0x30));
                require(count >= 0 && count < 32, name + " parameter count");
                for (int index = 0; index < count; index++) {
                    long parameter = memory.getLong(address(properties + index * 8L));
                    int rawType = memory.getInt(address(parameter + 0x18));
                    writer.println(function[0] + "\t" + name + "\t" + hex(descriptor) + "\t0x" +
                        Integer.toHexString(flags) + "\t" + hex(memory.getLong(address(descriptor + 0x28))) +
                        "\t" + index + "\t" + string(memory.getLong(address(parameter))) + "\t" +
                        hex(parameter) + "\t" + (rawType & 0x1f) + "\t0x" + Integer.toHexString(rawType) +
                        "\t" + memory.getInt(address(parameter + 0x20)) + "\t0x" +
                        Integer.toHexString(memory.getInt(address(parameter + 0x24))) + "\t0x" +
                        Long.toHexString(memory.getLong(address(parameter + 0x10))) + "\t" +
                        hex(memory.getLong(address(parameter + 0x28))));
                }
            }
        }
    }

    private void decompileFunctions() throws Exception {
        long[] functions = {0x141af11c0L, 0x141af1ab0L, 0x141af1db0L, 0x1438b2a10L,
            0x1417aa470L, 0x1417aa070L, 0x1417aa2b0L, 0x141baed60L, 0x143e002e0L};
        File output = new File(directory, "decompiled");
        Files.createDirectories(output.toPath());
        try (PrintWriter summary = newWriter(new File(output, "summary.tsv"))) {
            summary.println("requested\tentry\tend\tstatus");
            for (long requested : functions) {
                Function function = currentProgram.getFunctionManager().getFunctionAt(address(requested));
                if (function == null) {
                    summary.println(hex(requested) + "\t\t\tmissing");
                    continue;
                }
                DecompileResults result = decompiler.decompileFunction(function, 120, monitor);
                String status = result.decompileCompleted() && result.getDecompiledFunction() != null ? "ok" : "failed";
                summary.println(hex(requested) + "\t" + function.getEntryPoint() + "\t" + function.getBody().getMaxAddress() + "\t" + status);
                if (status.equals("ok")) {
                    Files.writeString(new File(output, Long.toHexString(requested) + ".c").toPath(),
                        result.getDecompiledFunction().getC(), StandardCharsets.UTF_8);
                }
            }
        }
    }

    private boolean isFunctionDescriptor(Address candidate, long getter) {
        try {
            if (memory.getLong(candidate) != getter) {
                return false;
            }
            String name = string(memory.getLong(candidate.add(0x10)));
            int count = memory.getInt(candidate.add(0x38));
            int flags = memory.getInt(candidate.add(0x40));
            long size = memory.getLong(candidate.add(0x28));
            return !name.isEmpty() && name.length() < 240 && count >= 0 && count < 256 && flags != 0 &&
                size >= 0 && size < 0x10000;
        }
        catch (Exception error) {
            return false;
        }
    }

    private Set<Address> findQwordPointers(long target) throws Exception {
        Set<Address> result = new LinkedHashSet<>();
        byte[] needle = new byte[8];
        for (int index = 0; index < 8; index++) {
            needle[index] = (byte) (target >>> (index * 8));
        }
        for (MemoryBlock block : memory.getBlocks()) {
            if (!block.isInitialized()) {
                continue;
            }
            Address cursor = block.getStart();
            while (cursor != null && cursor.compareTo(block.getEnd()) <= 0) {
                Address found = memory.findBytes(cursor, block.getEnd(), needle, null, true, monitor);
                if (found == null) {
                    break;
                }
                result.add(found);
                cursor = found.add(1);
            }
        }
        return result;
    }

    private long qword(long value) {
        try {
            return memory.getLong(address(value));
        }
        catch (Exception error) {
            return 0;
        }
    }

    private String string(long value) throws Exception {
        if (value == 0) {
            return "";
        }
        Address address = address(value);
        StringBuilder result = new StringBuilder();
        for (int index = 0; index < 256; index++) {
            int next = memory.getByte(address.add(index)) & 0xff;
            if (next == 0) {
                return result.toString();
            }
            if (next < 0x20 || next > 0x7e) {
                throw new IllegalStateException("Non-printable string at " + address);
            }
            result.append((char) next);
        }
        throw new IllegalStateException("Unterminated string at " + address);
    }

    private String wideString(long value) throws Exception {
        Address address = address(value);
        StringBuilder result = new StringBuilder();
        for (int index = 0; index < 256; index++) {
            int next = memory.getShort(address.add(index * 2L)) & 0xffff;
            if (next == 0) {
                return result.toString();
            }
            if (next < 0x20 || next > 0x7e) {
                throw new IllegalStateException("Non-printable wide string at " + address);
            }
            result.append((char) next);
        }
        throw new IllegalStateException("Unterminated wide string at " + address);
    }

    private Address address(long value) {
        return currentProgram.getAddressFactory().getAddress(Long.toUnsignedString(value, 16));
    }

    private String hex(long value) {
        return "0x" + Long.toUnsignedString(value, 16);
    }

    private PrintWriter newWriter(File file) throws Exception {
        return new PrintWriter(new OutputStreamWriter(new FileOutputStream(file), StandardCharsets.UTF_8), true);
    }

    private void require(boolean condition, String message) {
        if (!condition) {
            throw new IllegalStateException(message);
        }
    }
}
