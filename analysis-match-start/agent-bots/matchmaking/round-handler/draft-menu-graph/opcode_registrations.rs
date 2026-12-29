use std::convert::TryInto;
use std::env;
use std::fs;
use std::io;

fn u16_at(data: &[u8], offset: usize) -> u16 { u16::from_le_bytes(data[offset..offset + 2].try_into().unwrap()) }
fn u32_at(data: &[u8], offset: usize) -> u32 { u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()) }
fn u64_at(data: &[u8], offset: usize) -> u64 { u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap()) }
fn i32_at(data: &[u8], offset: usize) -> i32 { u32_at(data, offset) as i32 }

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 6 {
        eprintln!("Usage: opcode_registrations <exe> <output.tsv> <start-va-hex> <end-va-hex> <unknown-handler-hex>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1])?;
    let start_va = u64::from_str_radix(&args[3], 16).unwrap();
    let end_va = u64::from_str_radix(&args[4], 16).unwrap();
    let expected_unknown = u64::from_str_radix(&args[5], 16).unwrap();
    let pe = u32_at(&data, 0x3c) as usize;
    let section_count = u16_at(&data, pe + 6) as usize;
    let optional_size = u16_at(&data, pe + 20) as usize;
    let optional = pe + 24;
    let image_base = u64_at(&data, optional + 24);
    let sections = optional + optional_size;
    let mut ranges = Vec::new();
    for i in 0..section_count {
        let section = sections + i * 40;
        let virtual_size = u32_at(&data, section + 8) as u64;
        let virtual_address = u32_at(&data, section + 12) as u64;
        let raw_size = u32_at(&data, section + 16) as u64;
        let raw_offset = u32_at(&data, section + 20) as u64;
        let section_start = image_base + virtual_address;
        let section_end = section_start + virtual_size.min(raw_size);
        let scan_start = start_va.max(section_start);
        let scan_end = end_va.min(section_end);
        if scan_start < scan_end {
            ranges.push((scan_start, raw_offset as usize + (scan_start - section_start) as usize,
                (scan_end - scan_start) as usize));
        }
    }
    let mut output = String::from("initializer\ttoken\tunknown_handler\tactual_handler\tassignment_offset\tpattern_complete\n");
    let mut count = 0;
    for (va_start, file_start, length) in ranges {
        let bytes = &data[file_start..file_start + length];
        for i in 0..bytes.len().saturating_sub(160) {
            if bytes[i] != 0x80 || bytes[i + 1] != 0x3d || bytes[i + 6] != 0x00 ||
                    bytes[i + 7] != 0x48 || bytes[i + 8] != 0x8d || bytes[i + 9] != 0x15 ||
                    bytes[i + 14] != 0x75 || bytes[i + 15] != 0x49 {
                continue;
            }
            let initializer = va_start + i as u64;
            let unknown = (initializer + 14) as i64 + i32_at(bytes, i + 10) as i64;
            if unknown as u64 != expected_unknown {
                continue;
            }
            let mut found = None;
            for j in i + 16..(i + 160).min(bytes.len() - 24) {
                let (token, search_start) = if bytes[j] == 0xb9 && bytes[j + 5] == 0x48 &&
                        bytes[j + 6] == 0x39 && bytes[j + 7] == 0x15 {
                    (u32_at(bytes, j + 1), j + 12)
                } else if bytes[j] == 0x33 && bytes[j + 1] == 0xc9 && bytes[j + 2] == 0x48 &&
                        bytes[j + 3] == 0x39 && bytes[j + 4] == 0x15 {
                    (0, j + 8)
                } else {
                    continue;
                };
                if token > 255 { continue; }
                for k in search_start..(j + 48).min(bytes.len() - 14) {
                    if bytes[k] == 0x48 && bytes[k + 1] == 0x8d && bytes[k + 2] == 0x05 &&
                            bytes[k + 7] == 0x48 && bytes[k + 8] == 0x89 && bytes[k + 9] == 0x05 {
                        let instruction_va = va_start + k as u64;
                        let handler = (instruction_va + 7) as i64 + i32_at(bytes, k + 3) as i64;
                        found = Some((token, handler as u64, instruction_va));
                        break;
                    }
                }
                if found.is_some() { break; }
            }
            if let Some((token, handler, assignment)) = found {
                output.push_str(&format!("{:x}\t0x{:02x}\t{:x}\t{:x}\t{:x}\ttrue\n",
                    initializer, token, unknown as u64, handler, assignment));
                count += 1;
            } else {
                output.push_str(&format!("{:x}\t\t{:x}\t\t\tfalse\n", initializer, unknown as u64));
            }
        }
    }
    output.push_str(&format!("summary\tregistrations\t{}\n", count));
    fs::write(&args[2], output)
}
