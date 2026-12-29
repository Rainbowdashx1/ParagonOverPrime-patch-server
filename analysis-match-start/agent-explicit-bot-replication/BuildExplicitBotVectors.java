import ghidra.app.script.GhidraScript;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;

public class BuildExplicitBotVectors extends GhidraScript {
    private static class Bits {
        final byte[] bytes;
        final int count;

        Bits(byte[] bytes, int count) {
            this.bytes = bytes;
            this.count = count;
        }
    }

    private static class Writer {
        final List<Byte> bytes = new ArrayList<>();
        int count;

        void bit(boolean value) {
            if (count % 8 == 0) {
                bytes.add((byte) 0);
            }
            if (value) {
                int index = count / 8;
                bytes.set(index, (byte) (bytes.get(index) | (1 << (count % 8))));
            }
            count++;
        }

        void u8(int value) {
            bytes(new byte[] {(byte) value});
        }

        void bytes(byte[] values) {
            for (byte value : values) {
                for (int bit = 0; bit < 8; bit++) {
                    bit((value & (1 << bit)) != 0);
                }
            }
        }

        void i32(int value) {
            bytes(new byte[] {(byte) value, (byte) (value >>> 8), (byte) (value >>> 16), (byte) (value >>> 24)});
        }

        void packed(long value) {
            do {
                long remaining = value >>> 7;
                u8((int) ((value & 0x7f) << 1) | (remaining != 0 ? 1 : 0));
                value = remaining;
            } while (value != 0);
        }

        void bounded(long value, long maximum) {
            long accumulated = 0;
            long mask = 1;
            while (mask != 0 && mask + accumulated < maximum) {
                boolean set = (value & mask) != 0;
                bit(set);
                if (set) {
                    accumulated += mask;
                }
                mask <<= 1;
            }
        }

        void bits(Bits value) {
            for (int index = 0; index < value.count; index++) {
                bit((value.bytes[index / 8] & (1 << (index % 8))) != 0);
            }
        }

        Bits finish() {
            byte[] result = new byte[bytes.size()];
            for (int index = 0; index < result.length; index++) {
                result[index] = bytes.get(index);
            }
            return new Bits(result, count);
        }
    }

    private PrintWriter output;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 1) {
            throw new IllegalArgumentException("Usage: BuildExplicitBotVectors <output.tsv>");
        }
        File file = new File(args[0]);
        Files.createDirectories(file.getParentFile().toPath());
        try (PrintWriter writer = new PrintWriter(Files.newBufferedWriter(file.toPath(), StandardCharsets.UTF_8))) {
            output = writer;
            writer.println("case\tlayer\tbits\thex");
            properties();
            login();
            customNames();
            botName("bot_name_ascii", "BotA");
            botName("bot_name_unicode", "Bot Andrés");
            lane();
        }
        finally {
            output = null;
        }
    }

    private void properties() {
        Writer writer = new Writer();
        writer.bit(false);
        writer.packed(15);
        writer.packed(40);
        writer.packed(19);
        writer.bit(true);
        writer.packed(24);
        writer.i32(7);
        writer.packed(51);
        writer.u8(2);
        writer.packed(0);
        emit("properties", writer.finish(), true, 12, 0);
    }

    private void login() {
        Writer params = new Writer();
        netString(params, "bot.login.A");
        emitRpc("login", 68, params.finish(), 12, 0);
    }

    private void customNames() {
        Writer params = new Writer();
        params.bit(true);
        emitRpc("custom_names", 94, params.finish(), 12, 3);
    }

    private void botName(String name, String value) {
        Writer params = new Writer();
        params.i32(0x12);
        params.u8(0);
        netString(params, "");
        netString(params, "");
        netString(params, value);
        Bits text = params.finish();
        vector(name, "text", text);
        emitRpc(name, 88, text, 12, 4);
    }

    private void lane() {
        Writer params = new Writer();
        params.u8(5);
        emitRpc("lane_jungle", 86, params.finish(), 12, 15);
    }

    private void emit(String name, Bits payload, boolean property, int channel, int sequence) {
        vector(name, property ? "replayout" : "payload", payload);
        Writer content = new Writer();
        content.bit(property);
        content.bit(true);
        content.packed(payload.count);
        content.bits(payload);
        Bits contentBits = content.finish();
        vector(name, "content", contentBits);
        Bits bunch = property ? unreliableBunch(contentBits, channel) : reliableBunch(contentBits, channel, sequence);
        vector(name, "bunch", bunch);
    }

    private void emitRpc(String name, int handle, Bits params, int channel, int sequence) {
        vector(name, "params", params);
        Writer command = new Writer();
        command.bounded(handle, 97);
        command.packed(params.count);
        command.bits(params);
        Bits commandBits = command.finish();
        vector(name, "command", commandBits);
        Writer content = new Writer();
        content.bit(false);
        content.bit(true);
        content.packed(commandBits.count);
        content.bits(commandBits);
        Bits contentBits = content.finish();
        vector(name, "content", contentBits);
        vector(name, "bunch", reliableBunch(contentBits, channel, sequence));
    }

    private Bits unreliableBunch(Bits content, int channel) {
        Writer writer = new Writer();
        writer.bit(false);
        writer.bit(false);
        writer.bit(false);
        writer.packed(channel);
        writer.bit(false);
        writer.bit(false);
        writer.bit(false);
        writer.bounded(content.count, 8192);
        writer.bits(content);
        return writer.finish();
    }

    private Bits reliableBunch(Bits content, int channel, int sequence) {
        Writer writer = new Writer();
        writer.bit(false);
        writer.bit(false);
        writer.bit(true);
        writer.packed(channel);
        writer.bit(false);
        writer.bit(false);
        writer.bit(false);
        writer.bounded(sequence, 1024);
        writer.bit(false);
        netString(writer, "Actor");
        writer.i32(0);
        writer.bounded(content.count, 8192);
        writer.bits(content);
        return writer.finish();
    }

    private void netString(Writer writer, String value) {
        if (value.isEmpty()) {
            writer.i32(0);
            return;
        }
        byte[] utf16 = value.getBytes(StandardCharsets.UTF_16LE);
        int unitCount = utf16.length / 2;
        boolean ascii = true;
        for (int index = 0; index < unitCount; index++) {
            int unit = (utf16[index * 2] & 0xff) | ((utf16[index * 2 + 1] & 0xff) << 8);
            if (unit > 0x7f) {
                ascii = false;
                break;
            }
        }
        if (ascii) {
            writer.i32(unitCount + 1);
            for (int index = 0; index < unitCount; index++) {
                writer.u8(utf16[index * 2] & 0xff);
            }
            writer.u8(0);
        }
        else {
            writer.i32(-(unitCount + 1));
            writer.bytes(utf16);
            writer.u8(0);
            writer.u8(0);
        }
    }

    private void vector(String name, String layer, Bits value) {
        output.println(name + "\t" + layer + "\t" + value.count + "\t" + hex(value.bytes));
    }

    private String hex(byte[] bytes) {
        StringBuilder result = new StringBuilder();
        for (byte value : bytes) {
            result.append(String.format("%02x", value));
        }
        return result.toString();
    }
}
