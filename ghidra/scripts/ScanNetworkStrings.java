import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.regex.Pattern;

public class ScanNetworkStrings extends GhidraScript {
    private static final Pattern NETWORK_PATTERN = Pattern.compile(
        "(?i)(https?://|wss?://|www\\.|[a-z0-9-]+\\.(com|net|org|io|kr)(/|\\b)|" +
        "netmarble|overprime|paragon|epicgames|matchmaking|lobby|oauth|gateway|" +
        "login|auth|api|/v[0-9]+/|server.?url|server.?address|eos)"
    );

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: ScanNetworkStrings <output-file>");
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
                if (!block.isInitialized() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                scanAscii(writer, block, bytes);
                scanUtf16Le(writer, block, bytes);
            }
        }
    }

    private void scanAscii(PrintWriter writer, MemoryBlock block, byte[] bytes) {
        int index = 0;
        while (index < bytes.length && !monitor.isCancelled()) {
            if (!isPrintable(bytes[index])) {
                index++;
                continue;
            }
            int start = index;
            while (index < bytes.length && isPrintable(bytes[index])) {
                index++;
            }
            if (index - start >= 4) {
                writeIfNetwork(writer, block, bytes, start, index, "ascii");
            }
        }
    }

    private void scanUtf16Le(PrintWriter writer, MemoryBlock block, byte[] bytes) {
        for (int alignment = 0; alignment < 2; alignment++) {
            int index = alignment;
            while (index + 1 < bytes.length && !monitor.isCancelled()) {
                if (!isPrintable(bytes[index]) || bytes[index + 1] != 0) {
                    index += 2;
                    continue;
                }
                int start = index;
                while (index + 1 < bytes.length && isPrintable(bytes[index]) &&
                        bytes[index + 1] == 0) {
                    index += 2;
                }
                if ((index - start) / 2 >= 4) {
                    writeIfNetwork(writer, block, bytes, start, index, "utf16le");
                }
            }
        }
    }

    private void writeIfNetwork(PrintWriter writer, MemoryBlock block, byte[] bytes,
            int start, int end, String encoding) {
        int step = encoding.equals("utf16le") ? 2 : 1;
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
        String value = text.toString();
        if (NETWORK_PATTERN.matcher(value).find()) {
            writer.println(block.getStart().add(start) + "\t" + encoding + "\t" +
                block.getName() + "\t" + value);
        }
    }

    private boolean isPrintable(byte value) {
        int unsigned = value & 0xff;
        return unsigned >= 0x20 && unsigned <= 0x7e;
    }
}
