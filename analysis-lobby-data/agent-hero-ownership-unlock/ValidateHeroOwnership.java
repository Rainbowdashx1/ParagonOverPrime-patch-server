import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.mem.MemoryBlock;

public class ValidateHeroOwnership extends GhidraScript {
    @Override
    public void run() throws Exception {
        File out = new File(getScriptArgs()[0]);
        List<String> listing = new ArrayList<>();
        listing.add("address\tbytes\tinstruction");

        Instruction call = instruction(0x1414ec79dL);
        require(call.getLength() == 5 && hasFlow(call, toAddr(0x14153f010L)), "IsHeroDisabled call changed");
        record(listing, call);
        Instruction test = instruction(0x1414ec7a2L);
        require(Arrays.equals(test.getBytes(), new byte[] {(byte) 0x84, (byte) 0xc0}), "TEST AL,AL changed");
        record(listing, test);
        Instruction branch = instruction(0x1414ec7a4L);
        require(Arrays.equals(branch.getBytes(), new byte[] {(byte) 0xeb, 0x0f}), "branch is not EB 0F");
        require(branch.getFallThrough() == null, "branch still falls through to false return");
        require(hasFlow(branch, toAddr(0x1414ec7b5L)), "branch target changed");
        record(listing, branch);
        Instruction oldReturn = instruction(0x1414ec7a6L);
        require(Arrays.equals(oldReturn.getBytes(), new byte[] {0x32, (byte) 0xc0}), "old false return bytes changed");
        record(listing, oldReturn);
        Instruction continuation = instruction(0x1414ec7b5L);
        require(Arrays.equals(continuation.getBytes(), new byte[] {0x48, (byte) 0x8d, 0x54, 0x24, 0x20}), "inventory continuation changed");
        record(listing, continuation);

        Instruction compare = instruction(0x1414ec803L);
        require(Arrays.equals(compare.getBytes(), new byte[] {0x39, 0x19}), "inventory ID comparison changed");
        record(listing, compare);
        Instruction found = instruction(0x1414ec805L);
        require(Arrays.equals(found.getBytes(), new byte[] {0x74, 0x0b}) && hasFlow(found, toAddr(0x1414ec812L)), "inventory found branch changed");
        record(listing, found);
        Instruction membership = instruction(0x1414ec815L);
        require(Arrays.equals(membership.getBytes(), new byte[] {0x41, 0x0f, (byte) 0x95, (byte) 0xc0}), "membership result changed");
        record(listing, membership);
        Instruction rotation = instruction(0x1414ec819L);
        require(Arrays.equals(rotation.getBytes(), new byte[] {0x40, (byte) 0x84, (byte) 0xed}), "rotation guard changed");
        record(listing, rotation);

        byte[] collectionNop = new byte[6];
        currentProgram.getMemory().getBytes(toAddr(0x14197fb9bL), collectionNop);
        for (byte value : collectionNop) require(value == (byte) 0x90, "collection-unlock NOP changed");
        boolean oplist = false;
        boolean oplog = false;
        boolean oprev = false;
        for (MemoryBlock block : currentProgram.getMemory().getBlocks()) {
            oplist |= block.getName().equals(".oplist");
            oplog |= block.getName().equals(".oplog");
            oprev |= block.getName().equals(".oprev");
        }
        require(!oplist && oplog && oprev, "section set changed");

        List<String> summary = new ArrayList<>();
        summary.add("check\tresult");
        summary.add("hashero_va\t0x1414ec750");
        summary.add("is_disabled_call_preserved\t0x1414ec79d -> 0x14153f010");
        summary.add("test_al_al_preserved\ttrue");
        summary.add("branch_va\t0x1414ec7a4");
        summary.add("branch_bytes\tEB 0F");
        summary.add("branch_target\t0x1414ec7b5");
        summary.add("fallthrough_to_false_return\tfalse");
        summary.add("inventory_id_comparison_preserved\ttrue");
        summary.add("inventory_membership_result_preserved\ttrue");
        summary.add("rotation_guard_preserved\ttrue");
        summary.add("collection_unlock_nop_preserved\ttrue");
        summary.add("oplist_present\tfalse");
        summary.add("oplog_preserved\ttrue");
        summary.add("oprev_preserved\ttrue");
        summary.add("status\tok");
        Files.write(out.toPath().resolve("ghidra-ownership-disassembly.tsv"), (String.join("\n", listing) + "\n").getBytes(StandardCharsets.UTF_8));
        Files.write(out.toPath().resolve("ghidra-ownership-summary.tsv"), (String.join("\n", summary) + "\n").getBytes(StandardCharsets.UTF_8));
        println("Hero ownership validation: OK");
    }

    private Instruction instruction(long address) {
        Address target = toAddr(address);
        Instruction instruction = getInstructionAt(target);
        if (instruction == null) {
            require(disassemble(target), "cannot disassemble 0x" + Long.toHexString(address));
            instruction = getInstructionAt(target);
        }
        require(instruction != null && instruction.getAddress().getOffset() == address, "instruction address mismatch");
        return instruction;
    }

    private static boolean hasFlow(Instruction instruction, Address target) {
        for (Address flow : instruction.getFlows()) if (flow.equals(target)) return true;
        return false;
    }

    private static void record(List<String> listing, Instruction instruction) throws Exception {
        listing.add(instruction.getAddress() + "\t" + hex(instruction.getBytes()) + "\t" + instruction);
    }

    private static String hex(byte[] bytes) {
        StringBuilder text = new StringBuilder();
        for (byte value : bytes) {
            if (text.length() > 0) text.append(' ');
            text.append(String.format("%02X", value));
        }
        return text.toString();
    }

    private static void require(boolean condition, String message) {
        if (!condition) throw new IllegalStateException(message);
    }
}
