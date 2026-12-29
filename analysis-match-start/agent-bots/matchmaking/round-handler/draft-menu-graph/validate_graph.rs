use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io;

#[derive(Clone)]
struct Row {
    logical: usize,
    opcode: u8,
    mnemonic: String,
    depth: usize,
    detail: String,
}

fn numbers_after(detail: &str, key: &str) -> Vec<usize> {
    let mut result = Vec::new();
    let mut rest = detail;
    while let Some(position) = rest.find(key) {
        let after = &rest[position + key.len()..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() { result.push(digits.parse().unwrap()); }
        rest = after;
    }
    result
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 7 {
        eprintln!("Usage: validate_graph <instructions> <thunks> <opcode-registrations> <validation-out> <used-opcodes-out> <entrypoints-out>");
        std::process::exit(2);
    }
    let instructions = fs::read_to_string(&args[1])?;
    let mut rows = Vec::new();
    for line in instructions.lines().skip(1) {
        if line.starts_with("summary\t") { continue; }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 9 { continue; }
        rows.push(Row { logical: c[2].parse().unwrap(), opcode: u8::from_str_radix(&c[5][2..], 16).unwrap(),
            mnemonic: c[6].to_string(), depth: c[7].parse().unwrap(), detail: c[8].to_string() });
    }
    let logical: BTreeSet<usize> = rows.iter().map(|row| row.logical).collect();
    let mut checks: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut check = |name: &str, target: usize| {
        let entry = checks.entry(name.to_string()).or_insert((0, 0));
        entry.0 += 1;
        if logical.contains(&target) { entry.1 += 1; }
    };
    for row in &rows {
        match row.opcode {
            0x06 | 0x4c => for target in numbers_after(&row.detail, "target_logical=") { check("jump_or_push_targets", target); },
            0x07 => for target in numbers_after(&row.detail, "offset_logical=") { check("jump_if_not_targets", target); },
            0x69 => {
                for target in numbers_after(&row.detail, "end_logical=") { check("switch_end_targets", target); }
                for target in numbers_after(&row.detail, "next_logical=") { check("switch_case_targets", target); }
            }
            _ => {}
        }
    }
    for (index, row) in rows.iter().enumerate() {
        if row.opcode == 0x2f && row.detail.contains("LatentActionInfo") {
            if let Some(first) = rows.get(index + 1) {
                if first.depth == row.depth + 1 && first.opcode == 0x5b {
                    for target in numbers_after(&first.detail, "value=") { check("latent_linkage_targets", target); }
                }
            }
        }
    }
    let thunks = fs::read_to_string(&args[2])?;
    let mut entry_output = String::from("export_index\tobject_name\tentry_point\ttarget_is_instruction\n");
    for line in thunks.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 7 || c[6] != "true" { continue; }
        let entry: usize = c[4].parse().unwrap();
        let valid = logical.contains(&entry);
        check("thunk_entrypoints", entry);
        entry_output.push_str(&format!("{}\t{}\t{}\t{}\n", c[0], c[1], entry, valid));
    }
    let mut validation = String::from("check\ttotal\tvalid\tpass\n");
    for (name, (total, valid)) in checks {
        validation.push_str(&format!("{}\t{}\t{}\t{}\n", name, total, valid, total == valid));
    }
    let registrations = fs::read_to_string(&args[3])?;
    let mut handlers = BTreeMap::new();
    for line in registrations.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() >= 6 && c[5] == "true" {
            let token = u8::from_str_radix(&c[1][2..], 16).unwrap();
            handlers.insert(token, c[3].to_string());
        }
    }
    let mut used = BTreeMap::new();
    for row in &rows { used.insert(row.opcode, row.mnemonic.clone()); }
    let mut used_output = String::from("opcode\tmnemonic\tnative_handler\tregistration_extracted\n");
    for (opcode, mnemonic) in used {
        let handler = handlers.get(&opcode).cloned().unwrap_or_default();
        used_output.push_str(&format!("0x{:02x}\t{}\t{}\t{}\n", opcode, mnemonic, handler, !handler.is_empty()));
    }
    fs::write(&args[4], validation)?;
    fs::write(&args[5], used_output)?;
    fs::write(&args[6], entry_output)
}
