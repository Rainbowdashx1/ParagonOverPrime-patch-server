import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import ghidra.app.script.GhidraScript;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.List;

public class ValidateArtifacts extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 2) {
            throw new IllegalArgumentException("Usage: ValidateArtifacts <output-file> <artifact-directory>");
        }
        File root = new File(args[1]);
        JsonObject document = JsonParser.parseString(Files.readString(
            new File(root, "secuencia-dos-clientes.json").toPath(), StandardCharsets.UTF_8)).getAsJsonObject();
        require(document.getAsJsonArray("common_steps").size() == 2, "common_steps size");
        JsonObject variants = document.getAsJsonObject("variants");
        require(variants.has("combined_force_join"), "combined variant missing");
        require(variants.has("deferred_force_join"), "deferred variant missing");
        require(variants.has("non_dedicated_map_load"), "non-dedicated variant missing");
        JsonArray common = document.getAsJsonArray("common_steps");
        JsonObject request = common.get(0).getAsJsonObject().getAsJsonObject("message");
        require(request.get("Protocol").getAsString().equals("custom_ls_gamestart"), "request protocol");
        require(request.has("pid") && request.size() == 2, "request fields");
        JsonObject ack = common.get(1).getAsJsonObject().getAsJsonObject("message");
        require(ack.get("ack").getAsInt() == request.get("pid").getAsInt(), "pid/ack mismatch");
        validateCombined(variants.getAsJsonObject("combined_force_join").getAsJsonArray("steps"));
        validateDeferred(variants.getAsJsonObject("deferred_force_join").getAsJsonArray("steps"));
        validateNonDedicated(variants.getAsJsonObject("non_dedicated_map_load").getAsJsonArray("steps"));
        String[] tables = {
            "message-schema.tsv", "address-map.tsv", "decoded-mm-strings.tsv",
            "decoded-force-join-strings.tsv", "fname-neighborhood-strings.tsv",
            "force-join-string-references.tsv", "linear-disassembly.tsv", "travel-thunks.tsv",
            "client-travel-arguments.tsv"
        };
        try (PrintWriter writer = new PrintWriter(new OutputStreamWriter(
                new FileOutputStream(args[0]), StandardCharsets.UTF_8), true)) {
            writer.println("check\tstatus\tdetail");
            writer.println("json_schema\tok\tcommon_steps=2; variants=3; required fields and pid/ack validated");
            for (String name : tables) {
                List<String> lines = Files.readAllLines(new File(root, name).toPath(), StandardCharsets.UTF_8);
                require(!lines.isEmpty(), name + " empty");
                int columns = lines.get(0).split("\\t", -1).length;
                for (int index = 1; index < lines.size(); index++) {
                    require(lines.get(index).split("\\t", -1).length == columns,
                        name + " inconsistent columns at line " + (index + 1));
                }
                writer.println(name + "\tok\trows=" + (lines.size() - 1) + "; columns=" + columns);
            }
            String[] summaries = {"decompiled-core", "decompiled-travel", "decompiled-json-followup"};
            for (String directory : summaries) {
                List<String> lines = Files.readAllLines(new File(root,
                    directory + "/summary.tsv").toPath(), StandardCharsets.UTF_8);
                for (int index = 1; index < lines.size(); index++) {
                    String[] columns = lines.get(index).split("\\t", -1);
                    require(columns.length == 5 && columns[3].equals("ok"),
                        directory + " decompilation status at line " + (index + 1));
                }
                writer.println(directory + "/summary.tsv\tok\tfunctions=" + (lines.size() - 1));
            }
        }
    }

    private void validateCombined(JsonArray steps) {
        require(steps.size() == 2, "combined steps size");
        for (var element : steps) {
            JsonObject message = element.getAsJsonObject().getAsJsonObject("message");
            require(message.get("UseDediServer").getAsBoolean(), "combined UseDediServer");
            validateForceJoin(message.getAsJsonObject("force_join"));
        }
    }

    private void validateDeferred(JsonArray steps) {
        require(steps.size() == 4, "deferred steps size");
        for (int index = 0; index < 2; index++) {
            JsonObject message = steps.get(index).getAsJsonObject().getAsJsonObject("message");
            require(message.get("UseDediServer").getAsBoolean() && !message.has("force_join"),
                "deferred initial notification");
        }
        for (int index = 2; index < 4; index++) {
            JsonObject message = steps.get(index).getAsJsonObject().getAsJsonObject("message");
            require(!message.has("Protocol") && !message.has("ack") && message.size() == 1,
                "deferred bare force_join");
            validateForceJoin(message.getAsJsonObject("force_join"));
        }
    }

    private void validateNonDedicated(JsonArray steps) {
        require(steps.size() == 2, "non-dedicated steps size");
        for (var element : steps) {
            JsonObject message = element.getAsJsonObject().getAsJsonObject("message");
            require(!message.get("UseDediServer").getAsBoolean() && !message.has("force_join"),
                "non-dedicated notification");
        }
    }

    private void validateForceJoin(JsonObject forceJoin) {
        require(forceJoin.get("ip").getAsJsonPrimitive().isString(), "force_join.ip type");
        require(forceJoin.get("port").getAsJsonPrimitive().isNumber(), "force_join.port type");
        require(forceJoin.get("match_type").getAsJsonPrimitive().isNumber(), "force_join.match_type type");
    }

    private void require(boolean condition, String message) {
        if (!condition) {
            throw new IllegalStateException(message);
        }
    }
}
