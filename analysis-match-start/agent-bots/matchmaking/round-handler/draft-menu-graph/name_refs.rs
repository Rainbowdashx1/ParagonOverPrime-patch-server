use std::env;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 7 {
        eprintln!("Usage: name_refs <uexp> <names.tsv> <export-start> <export-size> <header-size> <output.tsv>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1])?;
    let names = fs::read_to_string(&args[2])?;
    let start: usize = args[3].parse().unwrap();
    let size: usize = args[4].parse().unwrap();
    let header_size: usize = args[5].parse().unwrap();
    let targets = [
        "Bind_Button_JoinBattle",
        "button_joinbattlehandle",
        "JoinBattle",
        "RoundStatus",
        "RoundState",
        "RoundTime",
        "SetIsEnabled",
        "SetVisibility",
        "Visibility",
        "K2Node_Event_RoundState",
        "K2Node_Event_RoundTime",
        "K2Node_ComponentBoundEvent_Text",
        "NotEqual_ByteByte",
        "EqualEqual_ByteByte",
        "LessEqual_IntInt",
        "NotEqual_IntInt",
        "BooleanAND",
    ];
    let end = start.checked_add(size).unwrap();
    assert!(end <= data.len(), "export exceeds uexp");
    let mut output = String::from("name\tname_index\texport_relative_offset\tuexp_offset\tpackage_serial_offset\tcontext_start\tcontext_hex\n");
    for line in names.lines().skip(1) {
        let mut columns = line.splitn(3, '\t');
        let index: u32 = columns.next().unwrap().parse().unwrap();
        let name = columns.next().unwrap();
        if !targets.contains(&name) {
            continue;
        }
        let mut needle = Vec::with_capacity(8);
        needle.extend_from_slice(&index.to_le_bytes());
        needle.extend_from_slice(&0u32.to_le_bytes());
        for (relative, window) in data[start..end].windows(8).enumerate() {
            if window != needle.as_slice() {
                continue;
            }
            let context_start = relative.saturating_sub(16);
            let context_end = (relative + 8 + 32).min(size);
            let context = data[start + context_start..start + context_end]
                .iter().map(|byte| format!("{:02x}", byte)).collect::<Vec<_>>().join(" ");
            output.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                name, index, relative, start + relative, header_size + start + relative,
                context_start, context
            ));
        }
    }
    fs::write(&args[6], output)
}
