import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

public class RosterPeRanges extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException("Usage: RosterPeRanges <output.tsv> <start> <end-exclusive>");
        }
        long start = currentProgram.getAddressFactory().getAddress(args[1]).getOffset();
        long end = currentProgram.getAddressFactory().getAddress(args[2]).getOffset();
        long base = currentProgram.getImageBase().getOffset();
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null || pdata.getSize() > Integer.MAX_VALUE) {
            throw new IllegalStateException("Missing or oversized .pdata");
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            Files.createDirectories(parent.toPath());
        }
        try (BufferedWriter writer = Files.newBufferedWriter(output.toPath(), StandardCharsets.UTF_8)) {
            writer.write("start\tend\tunwind_info\n");
            for (int i = 0; i + 12 <= bytes.length; i += 12) {
                long entry = base + u32(bytes, i);
                long functionEnd = base + u32(bytes, i + 4);
                if (entry >= start && entry < end) {
                    writer.write(Long.toHexString(entry) + "\t" + Long.toHexString(functionEnd) +
                            "\t" + Long.toHexString(base + u32(bytes, i + 8)) + "\n");
                }
            }
        }
    }

    private static long u32(byte[] bytes, int offset) {
        return (long) (bytes[offset] & 0xff) | ((long) (bytes[offset + 1] & 0xff) << 8) |
                ((long) (bytes[offset + 2] & 0xff) << 16) | ((long) (bytes[offset + 3] & 0xff) << 24);
    }
}
