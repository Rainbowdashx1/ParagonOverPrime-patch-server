import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ReadPeFunctionRanges extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException(
                "Usage: ReadPeFunctionRanges <output-file> <start-address> <end-address>");
        }
        long start = currentProgram.getAddressFactory().getAddress(args[1]).getOffset();
        long end = currentProgram.getAddressFactory().getAddress(args[2]).getOffset();
        long base = currentProgram.getImageBase().getOffset();
        MemoryBlock pdata = currentProgram.getMemory().getBlock(".pdata");
        if (pdata == null || pdata.getSize() > Integer.MAX_VALUE) {
            throw new IllegalStateException("Missing or oversized .pdata block");
        }
        byte[] bytes = new byte[(int) pdata.getSize()];
        pdata.getBytes(pdata.getStart(), bytes);
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }
        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("function_entry\tfunction_end\tunwind_info");
            for (int offset = 0; offset + 12 <= bytes.length; offset += 12) {
                long entry = base + readUnsignedInt(bytes, offset);
                if (entry < start || entry >= end) {
                    continue;
                }
                writer.println(Long.toHexString(entry) + "\t" +
                    Long.toHexString(base + readUnsignedInt(bytes, offset + 4)) + "\t" +
                    Long.toHexString(base + readUnsignedInt(bytes, offset + 8)));
            }
        }
    }

    private long readUnsignedInt(byte[] bytes, int offset) {
        return (long) (bytes[offset] & 0xff) |
            ((long) (bytes[offset + 1] & 0xff) << 8) |
            ((long) (bytes[offset + 2] & 0xff) << 16) |
            ((long) (bytes[offset + 3] & 0xff) << 24);
    }
}
