import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ScanMemoryStrings extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException(
                "Usage: ScanMemoryStrings <output-file> <start-address> <end-address>");
        }

        Address start = currentProgram.getAddressFactory().getAddress(args[1]);
        Address end = currentProgram.getAddressFactory().getAddress(args[2]);
        if (start == null || end == null || start.compareTo(end) > 0) {
            throw new IllegalArgumentException("Invalid address range");
        }

        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("address\tencoding\tblock\tvalue");
            Memory memory = currentProgram.getMemory();
            for (MemoryBlock block : memory.getBlocks()) {
                if (monitor.isCancelled()) {
                    break;
                }
                if (!block.isInitialized() || end.compareTo(block.getStart()) < 0 ||
                        start.compareTo(block.getEnd()) > 0) {
                    continue;
                }

                Address scanStart = start.compareTo(block.getStart()) > 0 ? start : block.getStart();
                Address scanEnd = end.compareTo(block.getEnd()) < 0 ? end : block.getEnd();
                long length = scanEnd.subtract(scanStart) + 1;
                if (length <= 0 || length > Integer.MAX_VALUE) {
                    continue;
                }

                byte[] bytes = new byte[(int) length];
                block.getBytes(scanStart, bytes);
                scan(writer, block, scanStart, bytes, false);
                scan(writer, block, scanStart, bytes, true);
            }
        }
    }

    private void scan(PrintWriter writer, MemoryBlock block, Address base,
            byte[] bytes, boolean utf16) {
        int step = utf16 ? 2 : 1;
        for (int alignment = 0; alignment < step; alignment++) {
            int index = alignment;
            while (index + step - 1 < bytes.length && !monitor.isCancelled()) {
                if (!isCharacter(bytes, index, utf16)) {
                    index += step;
                    continue;
                }
                int start = index;
                while (index + step - 1 < bytes.length && isCharacter(bytes, index, utf16)) {
                    index += step;
                }
                if ((index - start) / step >= 4) {
                    writeString(writer, block, base, bytes, start, index, utf16);
                }
            }
        }
    }

    private void writeString(PrintWriter writer, MemoryBlock block, Address base,
            byte[] bytes, int start, int end, boolean utf16) {
        int step = utf16 ? 2 : 1;
        StringBuilder text = new StringBuilder((end - start) / step);
        for (int index = start; index < end; index += step) {
            char character = (char) (bytes[index] & 0xff);
            switch (character) {
                case '\\':
                    text.append("\\\\");
                    break;
                case '\t':
                    text.append("\\t");
                    break;
                case '\r':
                    text.append("\\r");
                    break;
                case '\n':
                    text.append("\\n");
                    break;
                default:
                    text.append(character);
            }
        }
        writer.println(base.add(start) + "\t" + (utf16 ? "utf16le" : "ascii") + "\t" +
            block.getName() + "\t" + text);
    }

    private boolean isCharacter(byte[] bytes, int index, boolean utf16) {
        int unsigned = bytes[index] & 0xff;
        return unsigned >= 0x20 && unsigned <= 0x7e && (!utf16 || bytes[index + 1] == 0);
    }
}
