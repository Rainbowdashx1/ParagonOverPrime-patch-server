import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

public class InspectBotAINative extends GhidraScript {
    private Memory memory;
    private File directory;
    private DecompInterface decompiler;
    private final Map<Long, String> codeNames = new LinkedHashMap<>();

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: InspectBotAINative <output-directory>");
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
            inspectFunctions();
            inspectVtables();
            inspectClass("AAIController", 0x143e002e0L);
            decompileGetters();
        }
        finally {
            decompiler.dispose();
        }
    }

    private void metadata() throws Exception {
        try (PrintWriter out = writer("program-metadata.tsv")) {
            out.println("field\tvalue");
            out.println("program\t" + currentProgram.getName());
            out.println("md5\t" + currentProgram.getExecutableMD5());
            out.println("sha256\t" + currentProgram.getExecutableSHA256());
        }
    }

    private void inspectFunctions() throws Exception {
        String[] names = {"BeginPlay", "OnPossess", "Possess", "UnPossess", "PossessedBy",
            "SpawnDefaultController", "RunBehaviorTree", "UseBlackboard", "StartLogic",
            "RestartLogic", "StopLogic", "GetBrainComponent", "GetBlackboardComponent",
            "ReceivePossess", "ReceiveUnPossess", "PostInitializeComponents", "InitPlayerState",
            "OnRep_Controller", "SetPawn", "GetPawn", "GetCharacter", "SetLane", "GetLane",
            "UpdateRecognitionActors", "UpdateTeamInfos"};
        try (PrintWriter out = writer("named-functions.tsv")) {
            out.println("requested\tname_address\tdescriptor\tcode\tflags\tparms_size\tproperty_count");
            for (String requested : names) {
                for (Address nameAddress : findAscii(requested)) {
                    for (Address pointer : findQwordPointers(nameAddress.getOffset())) {
                        long descriptor = pointer.getOffset() - 0x10;
                        try {
                            if (memory.getLong(address(descriptor + 0x10)) != nameAddress.getOffset()) {
                                continue;
                            }
                            long code = memory.getLong(address(descriptor));
                            if (memory.getBlock(address(code)) == null ||
                                !memory.getBlock(address(code)).isExecute()) {
                                continue;
                            }
                            int flags = memory.getInt(address(descriptor + 0x40));
                            int count = memory.getInt(address(descriptor + 0x38));
                            long size = memory.getLong(address(descriptor + 0x28));
                            if (count < 0 || count > 256 || size < 0 || size > 0x10000) {
                                continue;
                            }
                            out.println(requested + "\t" + hex(nameAddress.getOffset()) + "\t" +
                                hex(descriptor) + "\t" + hex(code) + "\t0x" + Integer.toHexString(flags) +
                                "\t" + hex(size) + "\t" + count);
                            codeNames.putIfAbsent(code, requested + "@" + hex(descriptor));
                        }
                        catch (Exception ignored) {
                        }
                    }
                }
            }
        }
    }

    private void inspectVtables() throws Exception {
        Map<String, Long> tables = new LinkedHashMap<>();
        tables.put("AAIController", 0x14567af30L);
        tables.put("AOPPlayerAIController", 0x144ba2a28L);
        tables.put("AOPMobaAIController", 0x144e057e8L);
        try (PrintWriter all = writer("controller-vtables.tsv");
             PrintWriter differences = writer("controller-vtable-differences.tsv")) {
            all.println("class\tslot\tslot_address\tfunction\tufunction");
            differences.println("slot\tAAIController\tAOPPlayerAIController\tAOPMobaAIController\tai_name\tplayer_name\tmoba_name");
            for (int slot = 0; slot <= 0xc00; slot += 8) {
                long[] values = new long[3];
                int index = 0;
                for (Map.Entry<String, Long> table : tables.entrySet()) {
                    long function = memory.getLong(address(table.getValue() + slot));
                    values[index++] = function;
                    all.println(table.getKey() + "\t0x" + Integer.toHexString(slot) + "\t" +
                        hex(table.getValue() + slot) + "\t" + hex(function) + "\t" +
                        codeNames.getOrDefault(function, ""));
                }
                if (values[0] != values[1] || values[0] != values[2] || values[1] != values[2]) {
                    differences.println("0x" + Integer.toHexString(slot) + "\t" + hex(values[0]) + "\t" +
                        hex(values[1]) + "\t" + hex(values[2]) + "\t" +
                        codeNames.getOrDefault(values[0], "") + "\t" +
                        codeNames.getOrDefault(values[1], "") + "\t" +
                        codeNames.getOrDefault(values[2], ""));
                }
            }
        }
    }

    private void inspectClass(String className, long getter) throws Exception {
        Set<Address> pointers = findQwordPointers(getter);
        List<Long> candidates = new ArrayList<>();
        try (PrintWriter out = writer(className + "-registration-pointers.tsv")) {
            out.println("address\tqword0\tqword8\tqword10\tqword28\tfunctions@3c\tproperties@40");
            for (Address pointer : pointers) {
                long base = pointer.getOffset();
                int functions = safeInt(base + 0x3c);
                int properties = safeInt(base + 0x40);
                long propertyTable = safeQword(base + 0x28);
                out.println(hex(base) + "\t" + hex(safeQword(base)) + "\t" + hex(safeQword(base + 8)) +
                    "\t" + hex(safeQword(base + 0x10)) + "\t" + hex(propertyTable) + "\t" +
                    functions + "\t" + properties);
                if (functions >= 0 && functions < 512 && properties >= 0 && properties < 512 &&
                    propertyTable != 0 && memory.getBlock(address(propertyTable)) != null) {
                    candidates.add(base);
                }
            }
        }
        if (candidates.isEmpty()) {
            Files.writeString(directory.toPath().resolve(className + "-registration-status.tsv"),
                "class\tregistration_found\n" + className + "\tfalse\n", StandardCharsets.UTF_8);
            return;
        }
        long info = candidates.get(0);
        long properties = memory.getLong(address(info + 0x28));
        int count = memory.getInt(address(info + 0x40));
        try (PrintWriter out = writer(className + "-properties.tsv")) {
            out.println("index\tdescriptor\tname\traw_type\ttype\tarray_dim\toffset\tflags\tnet\tauxiliary");
            for (int index = 0; index < count; index++) {
                long descriptor = memory.getLong(address(properties + index * 8L));
                String name = ascii(memory.getLong(address(descriptor)));
                int rawType = memory.getInt(address(descriptor + 0x18));
                long flags = memory.getLong(address(descriptor + 0x10));
                out.println(index + "\t" + hex(descriptor) + "\t" + name + "\t0x" +
                    Integer.toHexString(rawType) + "\t" + (rawType & 0x1f) + "\t" +
                    memory.getInt(address(descriptor + 0x20)) + "\t0x" +
                    Integer.toHexString(memory.getInt(address(descriptor + 0x24))) + "\t0x" +
                    Long.toHexString(flags) + "\t" + ((flags & 0x20L) != 0) + "\t" +
                    hex(memory.getLong(address(descriptor + 0x28))));
            }
        }
    }

    private void decompileGetters() throws Exception {
        long[] entries = {0x143e19e10L, 0x143e191f0L, 0x143e11cf0L, 0x141ba5d50L};
        File output = new File(directory, "decompiled-getters");
        Files.createDirectories(output.toPath());
        try (PrintWriter summary = writer("decompiled-getters/summary.tsv")) {
            summary.println("entry\tstatus\tfile");
            for (long entry : entries) {
                Address address = address(entry);
                new DisassembleCommand(address, null, true).applyTo(currentProgram, monitor);
                Function function = currentProgram.getFunctionManager().getFunctionAt(address);
                if (function == null) {
                    new CreateFunctionCmd(address).applyTo(currentProgram, monitor);
                    function = currentProgram.getFunctionManager().getFunctionAt(address);
                }
                String status = "missing";
                String code = "";
                if (function != null) {
                    DecompileResults result = decompiler.decompileFunction(function, 120, monitor);
                    if (result.decompileCompleted() && result.getDecompiledFunction() != null) {
                        status = "ok";
                        code = result.getDecompiledFunction().getC();
                    }
                    else {
                        status = clean(result.getErrorMessage());
                    }
                }
                String file = Long.toHexString(entry) + ".c";
                Files.writeString(new File(output, file).toPath(), code, StandardCharsets.UTF_8);
                summary.println(hex(entry) + "\t" + status + "\t" + file);
            }
        }
    }

    private Set<Address> findAscii(String value) throws Exception {
        byte[] needle = (value + "\0").getBytes(StandardCharsets.US_ASCII);
        Set<Address> found = new LinkedHashSet<>();
        for (MemoryBlock block : memory.getBlocks()) {
            if (!block.isInitialized()) {
                continue;
            }
            Address cursor = block.getStart();
            while (cursor != null && cursor.compareTo(block.getEnd()) <= 0) {
                Address hit = memory.findBytes(cursor, block.getEnd(), needle, null, true, monitor);
                if (hit == null) {
                    break;
                }
                found.add(hit);
                cursor = hit.add(1);
            }
        }
        return found;
    }

    private Set<Address> findQwordPointers(long target) throws Exception {
        byte[] needle = new byte[8];
        for (int index = 0; index < 8; index++) {
            needle[index] = (byte) (target >>> (index * 8));
        }
        Set<Address> found = new LinkedHashSet<>();
        for (MemoryBlock block : memory.getBlocks()) {
            if (!block.isInitialized()) {
                continue;
            }
            Address cursor = block.getStart();
            while (cursor != null && cursor.compareTo(block.getEnd()) <= 0) {
                Address hit = memory.findBytes(cursor, block.getEnd(), needle, null, true, monitor);
                if (hit == null) {
                    break;
                }
                found.add(hit);
                cursor = hit.add(1);
            }
        }
        return found;
    }

    private long safeQword(long value) {
        try {
            return memory.getLong(address(value));
        }
        catch (Exception error) {
            return 0;
        }
    }

    private int safeInt(long value) {
        try {
            return memory.getInt(address(value));
        }
        catch (Exception error) {
            return -1;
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

    private String clean(String value) {
        return value == null ? "" : value.replace("\t", "\\t").replace("\r", "\\r").replace("\n", "\\n");
    }

    private PrintWriter writer(String name) throws Exception {
        File file = new File(directory, name);
        Files.createDirectories(file.getParentFile().toPath());
        return new PrintWriter(Files.newBufferedWriter(file.toPath(), StandardCharsets.UTF_8), true);
    }
}
