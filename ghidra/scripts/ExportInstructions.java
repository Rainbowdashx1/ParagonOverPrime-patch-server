import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Instruction;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class ExportInstructions extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException("Usage: ExportInstructions <output-file> <start> <end>");
        }
        Address start = currentProgram.getAddressFactory().getAddress(args[1]);
        Address end = currentProgram.getAddressFactory().getAddress(args[2]);
        if (start == null || end == null || start.compareTo(end) > 0) {
            throw new IllegalArgumentException("Invalid instruction range");
        }
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }

        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("address\tbytes\tinstruction");
            Instruction instruction = currentProgram.getListing().getInstructionAt(start);
            if (instruction == null) {
                instruction = currentProgram.getListing().getInstructionAfter(start);
            }
            while (instruction != null && instruction.getAddress().compareTo(end) <= 0) {
                StringBuilder bytes = new StringBuilder();
                for (byte value : instruction.getBytes()) {
                    if (bytes.length() > 0) {
                        bytes.append(' ');
                    }
                    bytes.append(String.format("%02X", value & 0xff));
                }
                writer.println(instruction.getAddress() + "\t" + bytes + "\t" + instruction);
                instruction = currentProgram.getListing().getInstructionAfter(instruction.getAddress());
            }
        }
    }
}
