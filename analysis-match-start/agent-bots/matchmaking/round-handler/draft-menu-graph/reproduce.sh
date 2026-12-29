#!/usr/bin/env bash
set -euo pipefail

DIR=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$DIR/../../../../.." && pwd)
cd "$DIR"
TMP="$DIR/.reproduce-bin"
mkdir -p "$TMP"
trap 'rm -rf "$TMP"' EXIT

for source in parse_properties bytecode thunk_entries opcode_registrations pe_read validate_graph name_refs; do
    rustc "$DIR/$source.rs" -O -o "$TMP/$source.exe"
done

"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 47 22634 ubergraph-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 25899 139 timer-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 26096 194 round-state-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 25705 194 observer-state-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 24440 143 all-phase-end-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 24583 58 construct-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 26038 58 rejoin-test-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 26493 58 click-properties.tsv
"$TMP/parse_properties.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 22681 58 disable-test-properties.tsv

"$TMP/thunk_entries.exe" ../DraftMenu.uexp ../DraftMenu-exports.tsv 203886 thunk-entrypoints.tsv
"$TMP/bytecode.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv ../DraftMenu-imports.tsv ../DraftMenu-exports.tsv \
    47 7774 14848 11820 ubergraph-instructions.tsv ubergraph-offset-map.tsv
"$TMP/opcode_registrations.exe" "$ROOT/client-patched/ParagonClient-Win64-Shipping.exe" \
    opcode-registrations.tsv 1406b4000 1406b9000 141f87610
"$TMP/validate_graph.exe" ubergraph-instructions.tsv thunk-entrypoints.tsv opcode-registrations.tsv \
    graph-validation.tsv used-opcodes.tsv entrypoint-validation.tsv
"$TMP/name_refs.exe" ../DraftMenu.uexp ../DraftMenu-names.tsv 47 22634 203886 ubergraph-name-references.tsv
"$TMP/pe_read.exe" "$ROOT/client-patched/ParagonClient-Win64-Shipping.exe" serialize-expr-vtable-raw.tsv \
    144f173c8 64 1445067a8 64
"$TMP/pe_read.exe" "$ROOT/client-patched/ParagonClient-Win64-Shipping.exe" round-status-enum-raw.tsv 144c50fa0 256
"$TMP/pe_read.exe" "$ROOT/client-patched/ParagonClient-Win64-Shipping.exe" slate-visibility-raw.tsv 145182090 248
