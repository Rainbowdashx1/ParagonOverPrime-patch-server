import ghidra.app.script.GhidraScript;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

public class RosterAssetInspect extends GhidraScript {
    private static class Cursor {
        final byte[] data;
        int position;
        final int end;

        Cursor(byte[] data, int position, int end) {
            this.data = data;
            this.position = position;
            this.end = end;
        }

        int i32() {
            require(4);
            int value = (data[position] & 0xff) | ((data[position + 1] & 0xff) << 8) |
                    ((data[position + 2] & 0xff) << 16) | ((data[position + 3] & 0xff) << 24);
            position += 4;
            return value;
        }

        long i64() {
            return (i32() & 0xffffffffL) | ((long) i32() << 32);
        }

        byte[] take(int length) {
            require(length);
            byte[] result = Arrays.copyOfRange(data, position, position + length);
            position += length;
            return result;
        }

        void skip(int length) {
            require(length);
            position += length;
        }

        String fstring() {
            int count = i32();
            if (count == 0) {
                return "";
            }
            if (count > 0 && count <= 0x100000) {
                byte[] bytes = take(count);
                int length = count > 0 && bytes[count - 1] == 0 ? count - 1 : count;
                return new String(bytes, 0, length, StandardCharsets.UTF_8);
            }
            if (count < 0 && count >= -0x100000) {
                int chars = -count;
                byte[] bytes = take(chars * 2);
                int length = chars > 0 && bytes[(chars - 1) * 2] == 0 &&
                        bytes[(chars - 1) * 2 + 1] == 0 ? chars - 1 : chars;
                return new String(bytes, 0, length * 2, StandardCharsets.UTF_16LE);
            }
            throw new IllegalStateException("Invalid FString length " + count);
        }

        void require(int length) {
            if (length < 0 || position < 0 || position + length > end) {
                throw new IllegalStateException("Read outside object at " + position);
            }
        }
    }

    private static class Import {
        String classPackage;
        String className;
        int outer;
        String objectName;
    }

    private static class Export {
        int classIndex;
        int superIndex;
        int templateIndex;
        int outer;
        String objectName;
        long serialSize;
        long serialOffset;
    }

    private List<String> names;
    private List<Import> imports;
    private List<Export> exports;

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 3) {
            throw new IllegalArgumentException("Usage: RosterAssetInspect <uasset> <uexp> <output-directory>");
        }
        File directory = new File(args[2]);
        Files.createDirectories(directory.toPath());
        byte[] packageBytes = Files.readAllBytes(new File(args[0]).toPath());
        byte[] exportBytes = Files.readAllBytes(new File(args[1]).toPath());
        Cursor summary = new Cursor(packageBytes, 0, packageBytes.length);
        if ((summary.i32() & 0xffffffffL) != 0x9e2a83c1L) {
            throw new IllegalStateException("Invalid Unreal package magic");
        }
        int legacy = summary.i32();
        summary.i32();
        summary.i32();
        summary.i32();
        if (legacy != -2) {
            int customCount = summary.i32();
            summary.skip(customCount * 20);
        }
        int headerSize = summary.i32();
        summary.fstring();
        summary.i32();
        int nameCount = summary.i32();
        int nameOffset = summary.i32();
        summary.i32();
        summary.i32();
        int exportCount = summary.i32();
        int exportOffset = summary.i32();
        int importCount = summary.i32();
        int importOffset = summary.i32();
        println("Roster asset summary: legacy=" + legacy + " header=" + headerSize +
                " names=" + nameCount + "@" + nameOffset + " exports=" + exportCount + "@" +
                exportOffset + " imports=" + importCount + "@" + importOffset);
        names = new ArrayList<>(nameCount);
        Cursor nameReader = new Cursor(packageBytes, nameOffset, packageBytes.length);
        for (int i = 0; i < nameCount; i++) {
            names.add(nameReader.fstring());
            nameReader.skip(4);
        }
        imports = new ArrayList<>(importCount);
        Cursor importReader = new Cursor(packageBytes, importOffset, packageBytes.length);
        for (int i = 0; i < importCount; i++) {
            Import entry = new Import();
            entry.classPackage = name(importReader.i32());
            importReader.i32();
            entry.className = name(importReader.i32());
            importReader.i32();
            entry.outer = importReader.i32();
            entry.objectName = name(importReader.i32());
            importReader.i32();
            imports.add(entry);
        }
        int stride = findStride(packageBytes, exportCount, exportOffset, importCount, nameCount);
        exports = new ArrayList<>(exportCount);
        for (int i = 0; i < exportCount; i++) {
            Cursor reader = new Cursor(packageBytes, exportOffset + i * stride, packageBytes.length);
            Export entry = new Export();
            entry.classIndex = reader.i32();
            entry.superIndex = reader.i32();
            entry.templateIndex = reader.i32();
            entry.outer = reader.i32();
            entry.objectName = name(reader.i32());
            reader.i32();
            reader.skip(4);
            entry.serialSize = reader.i64();
            entry.serialOffset = reader.i64();
            exports.add(entry);
        }
        writeTables(directory);
        for (int i = 0; i < exports.size(); i++) {
            Export entry = exports.get(i);
            if (entry.objectName.startsWith("Default__") && entry.serialSize > 0) {
                int start = Math.toIntExact(entry.serialOffset - headerSize);
                int end = Math.toIntExact(start + entry.serialSize);
                Cursor object = new Cursor(exportBytes, start, end);
                File output = new File(directory, entry.objectName + "-properties.tsv");
                inspectProperties(object, output);
            }
        }
        try (BufferedWriter writer = Files.newBufferedWriter(directory.toPath().resolve("metadata.tsv"),
                StandardCharsets.UTF_8)) {
            writer.write("field\tvalue\n");
            writer.write("package_bytes\t" + packageBytes.length + "\n");
            writer.write("exports_bytes\t" + exportBytes.length + "\n");
            writer.write("header_size\t" + headerSize + "\n");
            writer.write("name_count\t" + nameCount + "\n");
            writer.write("import_count\t" + importCount + "\n");
            writer.write("export_count\t" + exportCount + "\n");
            writer.write("export_stride\t" + stride + "\n");
        }
    }

    private int findStride(byte[] data, int count, int offset, int importCount, int nameCount) {
        List<Integer> validStrides = new ArrayList<>();
        for (int stride = 48; stride <= 256; stride++) {
            boolean valid = count > 0;
            int nonEmpty = 0;
            for (int i = 0; i < count && valid; i++) {
                try {
                    Cursor reader = new Cursor(data, offset + i * stride, data.length);
                    int classIndex = reader.i32();
                    int superIndex = reader.i32();
                    int templateIndex = reader.i32();
                    int outer = reader.i32();
                    int objectName = reader.i32();
                    reader.i32();
                    reader.skip(4);
                    long size = reader.i64();
                    long serial = reader.i64();
                    valid = validIndex(classIndex, importCount, count) &&
                            validIndex(superIndex, importCount, count) &&
                            validIndex(templateIndex, importCount, count) &&
                            validIndex(outer, importCount, count) && objectName >= 0 &&
                            objectName < nameCount && size >= 0 && serial >= 0 &&
                            size <= 0xffffffffL && serial <= 0xffffffffL;
                    if (size > 0) {
                        nonEmpty++;
                    }
                }
                catch (Exception error) {
                    valid = false;
                }
            }
            if (valid && nonEmpty > 0) {
                validStrides.add(stride);
            }
        }
        if (validStrides.contains(104)) {
            return 104;
        }
        if (validStrides.size() == 1) {
            return validStrides.get(0);
        }
        throw new IllegalStateException("Cannot select export stride from " + validStrides);
    }

    private void inspectProperties(Cursor cursor, File output) throws Exception {
        int count = 0;
        try (BufferedWriter writer = Files.newBufferedWriter(output.toPath(), StandardCharsets.UTF_8)) {
            writer.write("offset\tname\ttype\tsize\tvalue\tobject_index\textra\n");
            while (cursor.position < cursor.end) {
                int offset = cursor.position;
                String propertyName = fname(cursor);
                if (propertyName.equals("None")) {
                    break;
                }
                String type = fname(cursor);
                int size = cursor.i32();
                cursor.i32();
                String extra = "";
                if (type.equals("BoolProperty")) {
                    extra = "tag_value=" + (cursor.take(1)[0] & 0xff);
                }
                else if (type.equals("ByteProperty") || type.equals("EnumProperty")) {
                    extra = "enum=" + fname(cursor);
                }
                else if (type.equals("StructProperty")) {
                    extra = "struct=" + fname(cursor) + ",guid=" + hex(cursor.take(16));
                }
                else if (type.equals("ArrayProperty") || type.equals("SetProperty")) {
                    extra = "inner=" + fname(cursor);
                }
                else if (type.equals("MapProperty")) {
                    extra = "key=" + fname(cursor) + ",value=" + fname(cursor);
                }
                int valueStart = cursor.position;
                int prefixed = prefixedValueStart(cursor, size);
                boolean direct = validPropertyStart(cursor.data, valueStart + size, cursor.end);
                if (prefixed >= 0) {
                    valueStart = prefixed;
                }
                else if (!direct) {
                    throw new IllegalStateException("Cannot locate value for " + propertyName);
                }
                cursor.position = valueStart;
                byte[] value = cursor.take(size);
                String rendered = "";
                String objectIndex = "";
                if (type.equals("NameProperty") && size >= 8) {
                    rendered = fname(new Cursor(value, 0, value.length));
                }
                else if (type.equals("ObjectProperty") && size == 4) {
                    int index = new Cursor(value, 0, value.length).i32();
                    objectIndex = Integer.toString(index);
                    rendered = resolve(index);
                }
                else if (type.equals("StrProperty")) {
                    rendered = new Cursor(value, 0, value.length).fstring();
                }
                else if (size <= 16) {
                    rendered = hex(value);
                }
                writer.write(offset + "\t" + propertyName + "\t" + type + "\t" + size + "\t" +
                        clean(rendered) + "\t" + objectIndex + "\t" + clean(extra) + "\n");
                count++;
            }
            writer.write("metadata\tproperty_count\t" + count + "\tremaining_bytes\t" +
                    (cursor.end - cursor.position) + "\n");
        }
    }

    private int prefixedValueStart(Cursor cursor, int size) {
        int start = cursor.position;
        if (start >= cursor.end) {
            return -1;
        }
        int flag = cursor.data[start] & 0xff;
        if (flag != 0 && flag != 1) {
            return -1;
        }
        int candidate = start + 1 + (flag == 1 ? 16 : 0);
        return validPropertyStart(cursor.data, candidate + size, cursor.end) ? candidate : -1;
    }

    private boolean validPropertyStart(byte[] data, int position, int end) {
        if (position == end) {
            return true;
        }
        if (position < 0 || position > end) {
            return false;
        }
        try {
            Cursor cursor = new Cursor(data, position, end);
            String next = fname(cursor);
            if (next.equals("None")) {
                return true;
            }
            fname(cursor);
            int size = cursor.i32();
            cursor.i32();
            return size >= 0 && size <= end;
        }
        catch (Exception error) {
            return false;
        }
    }

    private void writeTables(File directory) throws Exception {
        try (BufferedWriter writer = Files.newBufferedWriter(directory.toPath().resolve("names.tsv"),
                StandardCharsets.UTF_8)) {
            writer.write("index\tname\n");
            for (int i = 0; i < names.size(); i++) {
                writer.write(i + "\t" + names.get(i) + "\n");
            }
        }
        try (BufferedWriter writer = Files.newBufferedWriter(directory.toPath().resolve("imports.tsv"),
                StandardCharsets.UTF_8)) {
            writer.write("index\tclass_package\tclass_name\touter\tobject_name\n");
            for (int i = 0; i < imports.size(); i++) {
                Import entry = imports.get(i);
                writer.write(i + "\t" + entry.classPackage + "\t" + entry.className + "\t" +
                        entry.outer + "\t" + entry.objectName + "\n");
            }
        }
        try (BufferedWriter writer = Files.newBufferedWriter(directory.toPath().resolve("exports.tsv"),
                StandardCharsets.UTF_8)) {
            writer.write("index\tclass\tsuper\ttemplate\touter\tname\tserial_size\tserial_offset\n");
            for (int i = 0; i < exports.size(); i++) {
                Export entry = exports.get(i);
                writer.write(i + "\t" + entry.classIndex + "\t" + entry.superIndex + "\t" +
                        entry.templateIndex + "\t" + entry.outer + "\t" + entry.objectName + "\t" +
                        entry.serialSize + "\t" + entry.serialOffset + "\n");
            }
        }
    }

    private String fname(Cursor cursor) {
        int index = cursor.i32();
        int number = cursor.i32();
        return name(index) + (number == 0 ? "" : "_" + number);
    }

    private String name(int index) {
        return index >= 0 && index < names.size() ? names.get(index) : "<invalid:" + index + ">";
    }

    private String resolve(int index) {
        if (index < 0 && -index <= imports.size()) {
            Import entry = imports.get(-index - 1);
            return entry.objectName + " (" + entry.className + ")";
        }
        if (index > 0 && index <= exports.size()) {
            return exports.get(index - 1).objectName;
        }
        return index == 0 ? "null" : "<invalid:" + index + ">";
    }

    private static boolean validIndex(int value, int imports, int exports) {
        return value >= -imports && value <= exports;
    }

    private static String hex(byte[] bytes) {
        StringBuilder result = new StringBuilder();
        for (byte value : bytes) {
            result.append(String.format("%02x", value));
        }
        return result.toString();
    }

    private static String clean(String value) {
        return value.replace("\t", "\\t").replace("\r", "\\r").replace("\n", "\\n");
    }
}
