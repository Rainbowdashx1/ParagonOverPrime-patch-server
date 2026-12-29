import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class NativeSearch extends GhidraScript {
    private static class Hit {
        Address address;
        String encoding;
        String query;

        Hit(Address address, String encoding, String query) {
            this.address = address;
            this.encoding = encoding;
            this.query = query;
        }
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: NativeSearch <output.tsv> <substring> [...]");
        }

        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        List<Hit> hits = new ArrayList<>();
        Map<Long, String> hitKinds = new LinkedHashMap<>();
        try (PrintWriter writer = newWriter(output)) {
            writer.println("kind\tfrom_address\ttarget_address\tencoding\tquery\tbytes_or_text");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (!block.isInitialized() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                for (int queryIndex = 1; queryIndex < args.length; queryIndex++) {
                    scanString(block, bytes, args[queryIndex], false, hits, writer);
                    scanString(block, bytes, args[queryIndex], true, hits, writer);
                }
            }
            for (Hit hit : hits) {
                hitKinds.put(hit.address.getOffset(), hit.encoding + ":" + hit.query);
            }
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (!block.isInitialized() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                if (block.isExecute()) {
                    scanRipReferences(block, bytes, hitKinds, writer);
                    scanBranches(block, bytes, hitKinds, writer);
                }
                else {
                    scanPointers(block, bytes, hitKinds, writer);
                }
            }
        }
    }

    private void scanString(MemoryBlock block, byte[] bytes, String query, boolean utf16,
            List<Hit> hits, PrintWriter writer) {
        byte[] raw = query.getBytes(StandardCharsets.UTF_8);
        byte[] needle = raw;
        if (utf16) {
            needle = new byte[raw.length * 2];
            for (int i = 0; i < raw.length; i++) {
                needle[i * 2] = raw[i];
            }
        }
        for (int i = 0; i + needle.length <= bytes.length; i++) {
            boolean match = true;
            for (int j = 0; j < needle.length; j++) {
                if (bytes[i + j] != needle[j]) {
                    match = false;
                    break;
                }
            }
            if (!match) {
                continue;
            }
            Address address = block.getStart().add(i);
            String encoding = utf16 ? "utf16le-substring" : "ascii-substring";
            hits.add(new Hit(address, encoding, query));
            writer.println("string\t" + address + "\t" + address + "\t" + encoding + "\t" +
                clean(query) + "\t" + clean(block.getName()));
        }
    }

    private void scanRipReferences(MemoryBlock block, byte[] bytes, Map<Long, String> targets,
            PrintWriter writer) {
        long base = block.getStart().getOffset();
        for (int i = 0; i + 6 < bytes.length; i++) {
            int prefixLength = 0;
            int first = bytes[i] & 0xff;
            if (first >= 0x40 && first <= 0x4f) {
                prefixLength = 1;
            }
            int opcodeIndex = i + prefixLength;
            int opcode = bytes[opcodeIndex] & 0xff;
            if (opcode != 0x8d && opcode != 0x8b && opcode != 0x8a && opcode != 0x89 &&
                    opcode != 0x88 && opcode != 0xc7 && opcode != 0xc6) {
                continue;
            }
            int modRm = bytes[opcodeIndex + 1] & 0xff;
            if ((modRm & 0xc7) != 0x05 ||
                    ((opcode == 0xc7 || opcode == 0xc6) && (modRm & 0x38) != 0)) {
                continue;
            }
            int displacementOffset = opcodeIndex + 2;
            int immediateLength = opcode == 0xc7 ? 4 : (opcode == 0xc6 ? 1 : 0);
            int instructionLength = prefixLength + 6 + immediateLength;
            int displacement = readI32(bytes, displacementOffset);
            long from = base + i;
            long target = from + instructionLength + displacement;
            String kind = targets.get(target);
            if (kind == null) {
                continue;
            }
            writer.println("rip\t" + Long.toHexString(from) + "\t" + Long.toHexString(target) +
                "\t" + clean(kind) + "\t\t" + hex(bytes, i, instructionLength));
        }
    }

    private void scanBranches(MemoryBlock block, byte[] bytes, Map<Long, String> targets,
            PrintWriter writer) {
        long base = block.getStart().getOffset();
        for (int i = 0; i + 5 <= bytes.length; i++) {
            int opcode = bytes[i] & 0xff;
            if (opcode != 0xe8 && opcode != 0xe9) {
                continue;
            }
            long from = base + i;
            long target = from + 5 + readI32(bytes, i + 1);
            String kind = targets.get(target);
            if (kind == null) {
                continue;
            }
            writer.println((opcode == 0xe8 ? "call" : "jump") + "\t" +
                Long.toHexString(from) + "\t" + Long.toHexString(target) + "\t" +
                clean(kind) + "\t\t" + hex(bytes, i, 5));
        }
    }

    private void scanPointers(MemoryBlock block, byte[] bytes, Map<Long, String> targets,
            PrintWriter writer) {
        long base = block.getStart().getOffset();
        for (int i = 0; i + 8 <= bytes.length; i++) {
            long value = 0;
            for (int j = 0; j < 8; j++) {
                value |= (long) (bytes[i + j] & 0xff) << (j * 8);
            }
            String kind = targets.get(value);
            if (kind == null) {
                continue;
            }
            writer.println("pointer\t" + Long.toHexString(base + i) + "\t" +
                Long.toHexString(value) + "\t" + clean(kind) + "\t\t" + hex(bytes, i, 8));
        }
    }

    private int readI32(byte[] bytes, int offset) {
        return (bytes[offset] & 0xff) | ((bytes[offset + 1] & 0xff) << 8) |
            ((bytes[offset + 2] & 0xff) << 16) | ((bytes[offset + 3] & 0xff) << 24);
    }

    private String hex(byte[] bytes, int offset, int length) {
        StringBuilder result = new StringBuilder();
        for (int i = 0; i < length; i++) {
            if (i > 0) {
                result.append(' ');
            }
            result.append(String.format("%02X", bytes[offset + i] & 0xff));
        }
        return result.toString();
    }

    private PrintWriter newWriter(File file) throws Exception {
        return new PrintWriter(new OutputStreamWriter(new FileOutputStream(file),
            StandardCharsets.UTF_8), true);
    }

    private String clean(String value) {
        return value.replace("\\", "\\\\").replace("\t", "\\t")
            .replace("\r", "\\r").replace("\n", "\\n");
    }
}
