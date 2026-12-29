import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.symbol.Reference;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class LinearDisassembleAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 3 || (args.length - 1) % 2 != 0) {
            throw new IllegalArgumentException(
                "Usage: LinearDisassembleAt <output-file> <start> <instruction-count> [...]");
        }
        File output = new File(args[0]);
        File parent = output.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + parent);
        }
        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(output), StandardCharsets.UTF_8), true)) {
            writer.println("address\tbytes\tinstruction\treferences");
            for (int argument = 1; argument < args.length; argument += 2) {
                Address address = currentProgram.getAddressFactory().getAddress(args[argument]);
                int count = Integer.parseInt(args[argument + 1]);
                if (address == null || count < 0 || count > 256) {
                    throw new IllegalArgumentException("Invalid address or count");
                }
                for (int index = 0; index < count; index++) {
                    Instruction instruction = currentProgram.getListing().getInstructionAt(address);
                    if (instruction == null) {
                        DisassembleCommand command = new DisassembleCommand(address, null, false);
                        if (!command.applyTo(currentProgram, monitor)) {
                            writer.println(address + "\t\tDISASSEMBLY_FAILED\t" + command.getStatusMsg());
                            break;
                        }
                        instruction = currentProgram.getListing().getInstructionAt(address);
                    }
                    if (instruction == null) {
                        writer.println(address + "\t\tNO_INSTRUCTION\t");
                        break;
                    }
                    StringBuilder bytes = new StringBuilder();
                    for (byte value : instruction.getBytes()) {
                        if (bytes.length() > 0) {
                            bytes.append(' ');
                        }
                        bytes.append(String.format("%02X", value & 0xff));
                    }
                    StringBuilder references = new StringBuilder();
                    for (Reference reference : instruction.getReferencesFrom()) {
                        if (references.length() > 0) {
                            references.append(',');
                        }
                        references.append(reference.getReferenceType()).append(':')
                            .append(reference.getToAddress());
                    }
                    writer.println(address + "\t" + bytes + "\t" + instruction + "\t" + references);
                    address = instruction.getMaxAddress().next();
                    if (address == null) {
                        break;
                    }
                }
            }
        }
    }
}
