import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.Memory;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ResolveChainedUnwind extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 2) {
            throw new IllegalArgumentException("Usage: ResolveChainedUnwind <output-file> <unwind-address>");
        }
        Address current = currentProgram.getAddressFactory().getAddress(args[1]);
        Memory memory = currentProgram.getMemory();
        long base = currentProgram.getImageBase().getOffset();
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }
        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("depth\tunwind_address\tflags\tcode_count\tchained_entry\tchained_end");
            for (int depth = 0; depth < 16 && current != null; depth++) {
                int versionFlags = memory.getByte(current) & 0xff;
                int flags = versionFlags >>> 3;
                int count = memory.getByte(current.add(2)) & 0xff;
                if ((flags & 4) == 0) {
                    writer.println(depth + "\t" + current + "\t" + flags + "\t" + count + "\t\t");
                    break;
                }
                int codeBytes = ((count + 1) & ~1) * 2;
                Address chain = current.add(4 + codeBytes);
                long begin = readUnsignedInt(memory, chain);
                long end = readUnsignedInt(memory, chain.add(4));
                long unwind = readUnsignedInt(memory, chain.add(8));
                writer.println(depth + "\t" + current + "\t" + flags + "\t" + count + "\t" +
                    Long.toHexString(base + begin) + "\t" + Long.toHexString(base + end));
                current = currentProgram.getImageBase().add(unwind);
            }
        }
    }

    private long readUnsignedInt(Memory memory, Address address) throws Exception {
        return (long) (memory.getByte(address) & 0xff) |
            ((long) (memory.getByte(address.add(1)) & 0xff) << 8) |
            ((long) (memory.getByte(address.add(2)) & 0xff) << 16) |
            ((long) (memory.getByte(address.add(3)) & 0xff) << 24);
    }
}
