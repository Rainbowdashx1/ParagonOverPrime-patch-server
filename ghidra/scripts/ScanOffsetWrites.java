import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ScanOffsetWrites extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 2) {
            throw new IllegalArgumentException("Usage: ScanOffsetWrites <output-file> <offset-hex>");
        }
        int wantedOffset = Integer.parseUnsignedInt(args[1], 16);
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("from_address\tkind\tbytes");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (!block.isInitialized() || !block.isExecute() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                long base = block.getStart().getOffset();
                for (int index = 0; index + 4 < bytes.length; index++) {
                    int cursor = index;
                    int first = bytes[cursor] & 0xff;
                    if (first >= 0x40 && first <= 0x4f) {
                        cursor++;
                    }
                    int opcode = bytes[cursor] & 0xff;
                    if (opcode != 0xc6 && opcode != 0x88) {
                        continue;
                    }
                    int modRm = bytes[cursor + 1] & 0xff;
                    int mode = (modRm >> 6) & 3;
                    int baseRegister = modRm & 7;
                    if (mode == 3 || (opcode == 0xc6 && ((modRm >> 3) & 7) != 0)) {
                        continue;
                    }
                    int displacementIndex = cursor + 2;
                    if (baseRegister == 4) {
                        int sib = bytes[displacementIndex] & 0xff;
                        if (mode == 0 && (sib & 7) == 5) {
                            continue;
                        }
                        displacementIndex++;
                    } else if (mode == 0 && baseRegister == 5) {
                        continue;
                    }
                    int displacementSize = mode == 1 ? 1 : 4;
                    if (displacementIndex + displacementSize >= bytes.length) {
                        continue;
                    }
                    int displacement = 0;
                    for (int byteIndex = 0; byteIndex < displacementSize; byteIndex++) {
                        displacement |= (bytes[displacementIndex + byteIndex] & 0xff) << (byteIndex * 8);
                    }
                    if (mode == 1) {
                        displacement = (byte) displacement;
                    }
                    if (displacement != wantedOffset) {
                        continue;
                    }
                    int length = displacementIndex + displacementSize + (opcode == 0xc6 ? 1 : 0) - index;
                    StringBuilder instruction = new StringBuilder();
                    for (int offset = 0; offset < length; offset++) {
                        if (offset > 0) {
                            instruction.append(' ');
                        }
                        instruction.append(String.format("%02X", bytes[index + offset] & 0xff));
                    }
                    writer.println(Long.toHexString(base + index) + "\t" +
                        (opcode == 0xc6 ? "immediate" : "register") + "\t" + instruction);
                }
            }
        }
    }
}
