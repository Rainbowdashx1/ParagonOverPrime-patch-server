import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ScanPacketHeaderCandidates extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException(
                "Usage: ScanPacketHeaderCandidates <output-file> <start-address> <end-address>");
        }
        long start = currentProgram.getAddressFactory().getAddress(args[1]).getOffset();
        long end = currentProgram.getAddressFactory().getAddress(args[2]).getOffset();
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }
        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("address\tfollowing_bytes");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (!block.isInitialized() || !block.isExecute() ||
                    block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                long base = block.getStart().getOffset();
                if (base >= end || base + block.getSize() <= start) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                for (int index = 0; index + 48 < bytes.length; index++) {
                    long address = base + index;
                    if (address < start || address >= end ||
                        (bytes[index] & 0xff) != 0xc1 ||
                        (bytes[index + 1] & 0xf8) != 0xe0 ||
                        bytes[index + 2] != 0x12) {
                        continue;
                    }
                    StringBuilder context = new StringBuilder();
                    for (int offset = 0; offset < 48; offset++) {
                        if (offset > 0) {
                            context.append(' ');
                        }
                        context.append(String.format("%02X", bytes[index + offset] & 0xff));
                    }
                    writer.println(Long.toHexString(address) + "\t" + context);
                }
            }
        }
    }
}
