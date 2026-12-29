import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.mem.MemoryBlock;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

public class DisassembleAndExportReferences extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException(
                "Usage: DisassembleAndExportReferences <output-directory> <target-address> [...]");
        }

        File outputDirectory = new File(args[0]);
        if (!outputDirectory.isDirectory() && !outputDirectory.mkdirs()) {
            throw new IllegalStateException("Cannot create output directory: " + outputDirectory);
        }

        for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
            if (monitor.isCancelled()) {
                break;
            }
            if (!block.isInitialized() || !block.isExecute()) {
                continue;
            }
            println("Disassembling " + block.getName() + " " + block.getStart() + "-" + block.getEnd());
            AddressSet set = new AddressSet(block.getStart(), block.getEnd());
            DisassembleCommand command = new DisassembleCommand(set, null, true);
            command.applyTo(currentProgram, monitor);
            println("Disassembly status for " + block.getName() + ": " + command.getStatusMsg());
        }

        try (PrintWriter referencesWriter = newWriter(new File(outputDirectory, "references.tsv"));
             PrintWriter contextWriter = newWriter(new File(outputDirectory, "contexts.txt"))) {
            referencesWriter.println("target_address\tfrom_address\treference_type\tinstruction");
            for (int index = 1; index < args.length; index++) {
                Address target = currentProgram.getAddressFactory().getAddress(args[index]);
                if (target == null) {
                    continue;
                }
                ReferenceIterator references = currentProgram.getReferenceManager().getReferencesTo(target);
                while (references.hasNext()) {
                    Reference reference = references.next();
                    Address from = reference.getFromAddress();
                    Instruction instruction = currentProgram.getListing().getInstructionAt(from);
                    referencesWriter.println(target + "\t" + from + "\t" +
                        reference.getReferenceType() + "\t" +
                        (instruction == null ? "" : clean(instruction.toString())));
                    writeContext(contextWriter, target, from);
                }
            }
        }
    }

    private void writeContext(PrintWriter writer, Address target, Address from) {
        writer.println("===== target " + target + " referenced from " + from + " =====");
        Instruction current = currentProgram.getListing().getInstructionAt(from);
        if (current == null) {
            current = currentProgram.getListing().getInstructionAfter(from);
        }
        Instruction first = current;
        for (int index = 0; index < 20 && first != null; index++) {
            Instruction previous = currentProgram.getListing().getInstructionBefore(first.getAddress());
            if (previous == null) {
                break;
            }
            first = previous;
        }
        Instruction instruction = first;
        for (int index = 0; index < 50 && instruction != null; index++) {
            writer.println(instruction.getAddress() + "  " + instruction.toString());
            instruction = currentProgram.getListing().getInstructionAfter(instruction.getAddress());
        }
        writer.println();
    }

    private PrintWriter newWriter(File file) throws Exception {
        return new PrintWriter(new OutputStreamWriter(
            new FileOutputStream(file), StandardCharsets.UTF_8), true);
    }

    private String clean(String value) {
        return value.replace("\\", "\\\\")
            .replace("\t", "\\t")
            .replace("\r", "\\r")
            .replace("\n", "\\n");
    }
}
