import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Instruction;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

public class RosterInstructions extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException("Usage: RosterInstructions <output.tsv> <start> <end-exclusive>");
        }
        Address start = currentProgram.getAddressFactory().getAddress(args[1]);
        Address end = currentProgram.getAddressFactory().getAddress(args[2]);
        if (start == null || end == null || end.compareTo(start) <= 0) {
            throw new IllegalArgumentException("Invalid instruction range");
        }
        AddressSet body = new AddressSet(start, end.subtract(1));
        new DisassembleCommand(body, null, true).applyTo(currentProgram, monitor);
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null) {
            Files.createDirectories(parent.toPath());
        }
        try (BufferedWriter writer = Files.newBufferedWriter(output.toPath(), StandardCharsets.UTF_8)) {
            writer.write("address\tbytes\tinstruction\n");
            Instruction instruction = currentProgram.getListing().getInstructionAt(start);
            if (instruction == null) {
                instruction = currentProgram.getListing().getInstructionAfter(start.subtract(1));
            }
            while (instruction != null && instruction.getAddress().compareTo(end) < 0) {
                writer.write(instruction.getAddress() + "\t" + hex(instruction.getBytes()) + "\t" +
                        instruction.toString() + "\n");
                instruction = currentProgram.getListing().getInstructionAfter(instruction.getAddress());
            }
        }
    }

    private static String hex(byte[] bytes) {
        StringBuilder result = new StringBuilder();
        for (int i = 0; i < bytes.length; i++) {
            if (i != 0) {
                result.append(' ');
            }
            result.append(String.format("%02X", bytes[i] & 0xff));
        }
        return result.toString();
    }
}
