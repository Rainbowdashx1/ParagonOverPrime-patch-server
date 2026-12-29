use std::convert::TryInto;
use std::env;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Usage: thunk_entries <uexp> <exports.tsv> <header-size> <output.tsv>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1])?;
    let exports = fs::read_to_string(&args[2])?;
    let header: usize = args[3].parse().unwrap();
    let mut output = String::from("export_index\tobject_name\tserial_offset\tserial_size\tentry_point\tpattern_offset\tmatched\n");
    for line in exports.lines().skip(1) {
        let columns: Vec<&str> = line.split('\t').collect();
        if columns.len() < 8 { continue; }
        let index: usize = columns[0].parse().unwrap();
        if index > 33 { break; }
        let size: usize = columns[6].parse().unwrap();
        let serial: usize = columns[7].parse().unwrap();
        let start = serial - header;
        let bytes = &data[start..start + size];
        let mut found = None;
        if size >= 14 {
            for i in 0..=size - 14 {
                if bytes[i..i + 6] == [0x46, 0x02, 0, 0, 0, 0x1d] && bytes[i + 10] == 0x16 &&
                        bytes[i + 11..i + 14] == [0x04, 0x0b, 0x53] {
                    found = Some((u32::from_le_bytes(bytes[i + 6..i + 10].try_into().unwrap()), i));
                }
            }
        }
        if let Some((entry, offset)) = found {
            output.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\ttrue\n", index, columns[5], serial, size, entry, offset));
        } else {
            output.push_str(&format!("{}\t{}\t{}\t{}\t\t\tfalse\n", index, columns[5], serial, size));
        }
    }
    fs::write(&args[4], output)
}
