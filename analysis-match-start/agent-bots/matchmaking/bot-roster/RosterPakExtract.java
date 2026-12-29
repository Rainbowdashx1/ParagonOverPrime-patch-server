import ghidra.app.script.GhidraScript;

import java.io.BufferedWriter;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.RandomAccessFile;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.MessageDigest;
import java.util.Arrays;
import javax.crypto.Cipher;
import javax.crypto.spec.SecretKeySpec;
import java.util.zip.Inflater;

public class RosterPakExtract extends GhidraScript {
    private static class Cursor {
        final byte[] data;
        int position;

        Cursor(byte[] data, int position) {
            this.data = data;
            this.position = position;
        }

        int i32() {
            int value = (data[position] & 0xff) | ((data[position + 1] & 0xff) << 8) |
                    ((data[position + 2] & 0xff) << 16) | ((data[position + 3] & 0xff) << 24);
            position += 4;
            return value;
        }

        long i64() {
            return (i32() & 0xffffffffL) | ((long) i32() << 32);
        }

        byte[] take(int length) {
            byte[] result = Arrays.copyOfRange(data, position, position + length);
            position += length;
            return result;
        }

        String fstring() {
            int count = i32();
            if (count == 0) {
                return "";
            }
            if (count > 0) {
                byte[] bytes = take(count);
                return new String(bytes, 0, Math.max(0, count - 1), StandardCharsets.UTF_8);
            }
            int characters = -count;
            byte[] bytes = take(characters * 2);
            return new String(bytes, 0, Math.max(0, characters - 1) * 2, StandardCharsets.UTF_16LE);
        }
    }

    private static final byte[] KEY = key();

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 5 || (args.length - 2) % 2 != 0) {
            throw new IllegalArgumentException(
                    "Usage: RosterPakExtract <pak> <metadata.tsv> <encoded-offset> <output> [...]");
        }
        File metadata = new File(args[1]);
        Files.createDirectories(metadata.getParentFile().toPath());
        try (RandomAccessFile input = new RandomAccessFile(args[0], "r");
                BufferedWriter writer = Files.newBufferedWriter(metadata.toPath(), StandardCharsets.UTF_8)) {
            byte[] tail = new byte[4096];
            input.seek(input.length() - tail.length);
            input.readFully(tail);
            int magic = -1;
            for (int i = 0; i + 44 <= tail.length; i++) {
                if (u32(tail, i) == 0x5a6f12e1L) {
                    magic = i;
                    break;
                }
            }
            if (magic < 0) {
                throw new IllegalStateException("Pak footer not found");
            }
            int version = (int) u32(tail, magic + 4);
            long indexOffset = i64(tail, magic + 8);
            long indexSize = i64(tail, magic + 16);
            byte[] expectedHash = Arrays.copyOfRange(tail, magic + 24, magic + 44);
            writer.write("pak_version\t" + version + "\n");
            writer.write("index_offset\t" + indexOffset + "\n");
            writer.write("index_size\t" + indexSize + "\n");
            byte[] encrypted = new byte[checkedSize(indexSize)];
            input.seek(indexOffset);
            input.readFully(encrypted);
            Cipher cipher = Cipher.getInstance("AES/ECB/NoPadding");
            cipher.init(Cipher.DECRYPT_MODE, new SecretKeySpec(KEY, "AES"));
            byte[] primary = cipher.doFinal(encrypted);
            byte[] actualHash = MessageDigest.getInstance("SHA-1").digest(primary);
            if (!MessageDigest.isEqual(expectedHash, actualHash)) {
                throw new IllegalStateException("Pak index SHA-1 mismatch");
            }
            writer.write("index_sha1_match\ttrue\n");
            Cursor cursor = new Cursor(primary, 0);
            writer.write("mount_point\t" + cursor.fstring() + "\n");
            writer.write("declared_file_count\t" + cursor.i32() + "\n");
            cursor.i64();
            if (cursor.i32() == 1) {
                cursor.i64();
                cursor.i64();
                cursor.take(20);
            }
            long directoryOffset = -1;
            long directorySize = -1;
            byte[] directoryHash = null;
            if (cursor.i32() == 1) {
                directoryOffset = cursor.i64();
                directorySize = cursor.i64();
                directoryHash = cursor.take(20);
            }
            int encodedSize = cursor.i32();
            byte[] encoded = cursor.take(encodedSize);
            if (directoryOffset >= 0) {
                input.seek(directoryOffset);
                byte[] directoryEncrypted = new byte[checkedSize(directorySize)];
                input.readFully(directoryEncrypted);
                byte[] directory = cipher.doFinal(directoryEncrypted);
                if (!MessageDigest.isEqual(directoryHash, MessageDigest.getInstance("SHA-1").digest(directory))) {
                    throw new IllegalStateException("Pak directory SHA-1 mismatch");
                }
                writer.write("directory_sha1_match\ttrue\n");
            }
            for (int i = 2; i < args.length; i += 2) {
                int offset = Integer.parseInt(args[i]);
                File output = new File(args[i + 1]);
                extract(input, version, encoded, offset, output, writer);
            }
        }
    }

    private static void extract(RandomAccessFile input, int version, byte[] encoded,
            int encodedOffset, File output, BufferedWriter writer) throws Exception {
        Cursor record = new Cursor(encoded, encodedOffset);
        long flags = record.i32() & 0xffffffffL;
        int blockSizeCode = (int) (flags & 0x3f);
        long blockSize = blockSizeCode == 0x3f ? record.i32() & 0xffffffffL : (long) blockSizeCode << 11;
        int method = (int) ((flags >>> 23) & 0x3f);
        long entryOffset = (flags & 0x80000000L) != 0 ? record.i32() & 0xffffffffL : record.i64();
        long uncompressedSize = ((flags >>> 30) & 1) != 0 ? record.i32() & 0xffffffffL : record.i64();
        long compressedSize = method == 0 ? uncompressedSize :
                (((flags >>> 29) & 1) != 0 ? record.i32() & 0xffffffffL : record.i64());
        boolean encrypted = ((flags >>> 22) & 1) != 0;
        int blockCount = (int) ((flags >>> 6) & 0xffff);
        if (method != 0 && method != 1) {
            throw new IllegalStateException("Unsupported compression method " + method);
        }
        long headerSize = version > 2 ? (method == 0 ? 0x35 : 0x39 + (long) blockCount * 0x10) :
                (method == 0 ? 0x30 : 0x35);
        if (version <= 1) {
            headerSize += 8;
        }
        int[] blockSizes = new int[blockCount];
        if (blockCount == 1 && !encrypted) {
            blockSizes[0] = (int) compressedSize;
        }
        else {
            for (int i = 0; i < blockCount; i++) {
                blockSizes[i] = record.i32();
            }
        }
        Cipher contentCipher = null;
        if (encrypted) {
            contentCipher = Cipher.getInstance("AES/ECB/NoPadding");
            contentCipher.init(Cipher.DECRYPT_MODE, new SecretKeySpec(KEY, "AES"));
        }
        long currentOffset = entryOffset + headerSize;
        ByteArrayOutputStream result = new ByteArrayOutputStream((int) uncompressedSize);
        for (int i = 0; i < Math.max(1, blockCount); i++) {
            int remaining = (int) uncompressedSize - result.size();
            int expected = blockCount == 0 ? remaining : (int) Math.min(blockSize, remaining);
            int stored = blockCount == 0 ? (int) compressedSize : blockSizes[i];
            long storedOnDisk = encrypted ? (stored + 15L) & ~15L : stored;
            byte[] bytes = new byte[(int) storedOnDisk];
            input.seek(currentOffset);
            input.readFully(bytes);
            if (encrypted) {
                bytes = Arrays.copyOf(contentCipher.doFinal(bytes), stored);
            }
            byte[] uncompressed = method == 0 ? bytes : inflate(bytes, expected);
            result.write(uncompressed, 0, uncompressed.length);
            currentOffset += storedOnDisk;
        }
        byte[] bytes = result.toByteArray();
        if (bytes.length != (int) uncompressedSize) {
            throw new IllegalStateException("Extracted size mismatch");
        }
        String name = output.getName().toLowerCase();
        if ((name.endsWith(".uasset") || name.endsWith(".umap")) &&
                (bytes.length < 4 || u32(bytes, 0) != 0x9e2a83c1L)) {
            throw new IllegalStateException("Unreal package magic mismatch");
        }
        Files.createDirectories(output.getParentFile().toPath());
        Files.write(output.toPath(), bytes);
        writer.write("entry\t" + encodedOffset + "\t" + output.getName() + "\t" + bytes.length +
                "\t" + sha256(bytes) + "\n");
    }

    private static byte[] inflate(byte[] compressed, int expected) throws Exception {
        byte[] result = new byte[expected];
        Inflater inflater = new Inflater();
        try {
            inflater.setInput(compressed);
            int position = 0;
            while (position < result.length) {
                int count = inflater.inflate(result, position, result.length - position);
                if (count > 0) {
                    position += count;
                }
                else if (inflater.finished() || inflater.needsInput()) {
                    break;
                }
                else if (inflater.needsDictionary()) {
                    throw new IllegalStateException("Zlib dictionary required");
                }
            }
            if (position != result.length || !inflater.finished()) {
                throw new IllegalStateException("Incomplete zlib stream");
            }
            return result;
        }
        finally {
            inflater.end();
        }
    }

    private static int checkedSize(long size) {
        if (size <= 0 || size > 0x10000000L) {
            throw new IllegalStateException("Invalid allocation size " + size);
        }
        return (int) size;
    }

    private static byte[] key() {
        long[] words = {0x577b658bL, 0x095c9be5L, 0xb917aa0aL, 0x7ec649e7L,
                0x39a88b8dL, 0xe41707f8L, 0xa36215c1L, 0x7f5906a2L};
        ByteBuffer buffer = ByteBuffer.allocate(32).order(ByteOrder.LITTLE_ENDIAN);
        for (long word : words) {
            buffer.putInt((int) word);
        }
        return buffer.array();
    }

    private static long u32(byte[] data, int offset) {
        return (long) (data[offset] & 0xff) | ((long) (data[offset + 1] & 0xff) << 8) |
                ((long) (data[offset + 2] & 0xff) << 16) | ((long) (data[offset + 3] & 0xff) << 24);
    }

    private static long i64(byte[] data, int offset) {
        return u32(data, offset) | (u32(data, offset + 4) << 32);
    }

    private static String sha256(byte[] bytes) throws Exception {
        StringBuilder result = new StringBuilder();
        for (byte value : MessageDigest.getInstance("SHA-256").digest(bytes)) {
            result.append(String.format("%02x", value));
        }
        return result.toString();
    }
}
