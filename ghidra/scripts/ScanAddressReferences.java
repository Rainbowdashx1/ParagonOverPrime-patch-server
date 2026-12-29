import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.Set;

public class ScanAddressReferences extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException(
                "Usage: ScanAddressReferences <output-file> <target-address> [...]");
        }

        Set<Long> targets = new HashSet<>();
        for (int index = 1; index < args.length; index++) {
            Address address = currentProgram.getAddressFactory().getAddress(args[index]);
            if (address == null) {
                throw new IllegalArgumentException("Invalid address: " + args[index]);
            }
            targets.add(address.getOffset());
        }

        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("kind\tfrom_address\ttarget_address\tinstruction_or_pointer");
            for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
                if (monitor.isCancelled()) {
                    break;
                }
                if (!block.isInitialized() || block.getSize() > Integer.MAX_VALUE) {
                    continue;
                }
                byte[] bytes = new byte[(int) block.getSize()];
                block.getBytes(block.getStart(), bytes);
                if (block.isExecute()) {
                    scanRipRelative(writer, block, bytes, targets);
                    scanDirectBranches(writer, block, bytes, targets);
                }
                else {
                    scanAbsolutePointers(writer, block, bytes, targets);
                }
            }
        }
    }

    private void scanRipRelative(PrintWriter writer, MemoryBlock block,
            byte[] bytes, Set<Long> targets) {
        long blockAddress = block.getStart().getOffset();
        for (int index = 0; index + 6 < bytes.length; index++) {
            int prefixLength = 0;
            int first = bytes[index] & 0xff;
            if (first >= 0x40 && first <= 0x4f) {
                prefixLength = 1;
            }
            int opcodeIndex = index + prefixLength;
            if (opcodeIndex + 5 >= bytes.length) {
                continue;
            }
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
            int displacement = (bytes[displacementOffset] & 0xff) |
                ((bytes[displacementOffset + 1] & 0xff) << 8) |
                ((bytes[displacementOffset + 2] & 0xff) << 16) |
                ((bytes[displacementOffset + 3] & 0xff) << 24);
            long from = blockAddress + index;
            long target = from + instructionLength + displacement;
            if (!targets.contains(target)) {
                continue;
            }

            StringBuilder instruction = new StringBuilder();
            for (int offset = 0; offset < instructionLength; offset++) {
                if (offset > 0) {
                    instruction.append(' ');
                }
                instruction.append(String.format("%02X", bytes[index + offset] & 0xff));
            }
            writer.println("rip\t" + Long.toHexString(from) + "\t" +
                Long.toHexString(target) + "\t" + instruction);
        }
    }

    private void scanDirectBranches(PrintWriter writer, MemoryBlock block,
            byte[] bytes, Set<Long> targets) {
        long blockAddress = block.getStart().getOffset();
        for (int index = 0; index + 5 <= bytes.length; index++) {
            int opcode = bytes[index] & 0xff;
            if (opcode != 0xe8 && opcode != 0xe9) {
                continue;
            }
            int displacement = (bytes[index + 1] & 0xff) |
                ((bytes[index + 2] & 0xff) << 8) |
                ((bytes[index + 3] & 0xff) << 16) |
                ((bytes[index + 4] & 0xff) << 24);
            long from = blockAddress + index;
            long target = from + 5 + displacement;
            if (!targets.contains(target)) {
                continue;
            }
            String kind = opcode == 0xe8 ? "call" : "jump";
            StringBuilder instruction = new StringBuilder();
            for (int offset = 0; offset < 5; offset++) {
                if (offset > 0) {
                    instruction.append(' ');
                }
                instruction.append(String.format("%02X", bytes[index + offset] & 0xff));
            }
            writer.println(kind + "\t" + Long.toHexString(from) + "\t" +
                Long.toHexString(target) + "\t" + instruction);
        }
    }

    private void scanAbsolutePointers(PrintWriter writer, MemoryBlock block,
            byte[] bytes, Set<Long> targets) {
        long blockAddress = block.getStart().getOffset();
        for (int index = 0; index + 8 <= bytes.length; index++) {
            long value = 0;
            for (int byteIndex = 0; byteIndex < 8; byteIndex++) {
                value |= (long) (bytes[index + byteIndex] & 0xff) << (byteIndex * 8);
            }
            if (!targets.contains(value)) {
                continue;
            }
            StringBuilder pointer = new StringBuilder();
            for (int byteIndex = 0; byteIndex < 8; byteIndex++) {
                if (byteIndex > 0) {
                    pointer.append(' ');
                }
                pointer.append(String.format("%02X", bytes[index + byteIndex] & 0xff));
            }
            writer.println("pointer\t" + Long.toHexString(blockAddress + index) + "\t" +
                Long.toHexString(value) + "\t" + pointer);
        }
    }
}
