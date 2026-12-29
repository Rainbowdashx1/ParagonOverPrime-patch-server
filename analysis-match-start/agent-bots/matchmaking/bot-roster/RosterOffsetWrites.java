import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

public class RosterOffsetWrites extends GhidraScript {
    private static class Range {
        long start;
        long end;

        Range(long start, long end) {
            this.start = start;
            this.end = end;
        }
    }

    private final List<Range> ranges = new ArrayList<>();

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("Usage: RosterOffsetWrites <output.tsv> <offset-hex> [...]");
        }
        List<Integer> wanted = new ArrayList<>();
        for (int i = 1; i < args.length; i++) {
            wanted.add(Integer.parseUnsignedInt(args[i], 16));
        }
        loadRanges();
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            Files.createDirectories(parent.toPath());
        }
        try (BufferedWriter writer = Files.newBufferedWriter(output.toPath(), StandardCharsets.UTF_8)) {
            writer.write("address\toffset\tkind\tfunction_start\tfunction_end\tbytes\n");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (!block.isInitialized() || !block.isExecute() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                scan(writer, block, bytes, wanted);
            }
        }
    }

    private void scan(BufferedWriter writer, MemoryBlock block, byte[] bytes,
            List<Integer> wanted) throws Exception {
        long base = block.getStart().getOffset();
        for (int i = 0; i + 7 <= bytes.length; i++) {
            int cursor = i;
            int first = bytes[cursor] & 0xff;
            if (first == 0x66 || first == 0x67 || first == 0xf0) {
                cursor++;
                first = bytes[cursor] & 0xff;
            }
            if (first >= 0x40 && first <= 0x4f) {
                cursor++;
            }
            if (cursor + 6 >= bytes.length) {
                continue;
            }
            int opcode = bytes[cursor] & 0xff;
            String kind;
            int immediate;
            if (opcode == 0x88) {
                kind = "write-byte-register";
                immediate = 0;
            }
            else if (opcode == 0x89) {
                kind = "write-register";
                immediate = 0;
            }
            else if (opcode == 0xc6) {
                kind = "write-byte-immediate";
                immediate = 1;
            }
            else if (opcode == 0xc7) {
                kind = "write-immediate";
                immediate = 4;
            }
            else if (opcode == 0x80) {
                kind = "modify-byte-immediate";
                immediate = 1;
            }
            else if (opcode == 0x81) {
                kind = "modify-immediate";
                immediate = 4;
            }
            else if (opcode == 0x83) {
                kind = "modify-immediate8";
                immediate = 1;
            }
            else {
                continue;
            }
            int modrm = bytes[cursor + 1] & 0xff;
            if ((modrm >> 6) != 2) {
                continue;
            }
            int reg = (modrm >> 3) & 7;
            if ((opcode == 0xc6 || opcode == 0xc7) && reg != 0) {
                continue;
            }
            int displacement = cursor + 2;
            if ((modrm & 7) == 4) {
                int sib = bytes[displacement] & 0xff;
                if ((sib & 7) == 4) {
                    continue;
                }
                displacement++;
            }
            if (displacement + 4 > bytes.length) {
                continue;
            }
            int value = i32(bytes, displacement);
            if (!wanted.contains(value)) {
                continue;
            }
            int length = displacement + 4 + immediate - i;
            if (length <= 0 || i + length > bytes.length) {
                continue;
            }
            long address = base + i;
            Range range = containing(address);
            writer.write(Long.toHexString(address) + "\t" + Integer.toHexString(value) + "\t" +
                    kind + (opcode == 0x80 || opcode == 0x81 || opcode == 0x83 ? "-group" + reg : "") +
                    "\t" + (range == null ? "" : Long.toHexString(range.start)) +
                    "\t" + (range == null ? "" : Long.toHexString(range.end)) +
                    "\t" + hex(bytes, i, length) + "\n");
        }
    }

    private void loadRanges() throws Exception {
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null || pdata.getSize() > Integer.MAX_VALUE) {
            throw new IllegalStateException("Missing or oversized .pdata");
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        long base = currentProgram.getImageBase().getOffset();
        for (int i = 0; i + 12 <= bytes.length; i += 12) {
            long start = base + u32(bytes, i);
            long end = base + u32(bytes, i + 4);
            if (end > start) {
                ranges.add(new Range(start, end));
            }
        }
        ranges.sort(Comparator.comparingLong(range -> range.start));
    }

    private Range containing(long address) {
        int low = 0;
        int high = ranges.size() - 1;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            Range range = ranges.get(middle);
            if (address < range.start) {
                high = middle - 1;
            }
            else if (address >= range.end) {
                low = middle + 1;
            }
            else {
                return range;
            }
        }
        return null;
    }

    private static int i32(byte[] bytes, int offset) {
        return (bytes[offset] & 0xff) | ((bytes[offset + 1] & 0xff) << 8) |
                ((bytes[offset + 2] & 0xff) << 16) | ((bytes[offset + 3] & 0xff) << 24);
    }

    private static long u32(byte[] bytes, int offset) {
        return i32(bytes, offset) & 0xffffffffL;
    }

    private static String hex(byte[] bytes, int offset, int length) {
        StringBuilder result = new StringBuilder();
        for (int i = 0; i < length; i++) {
            if (i != 0) {
                result.append(' ');
            }
            result.append(String.format("%02X", bytes[offset + i] & 0xff));
        }
        return result.toString();
    }
}
