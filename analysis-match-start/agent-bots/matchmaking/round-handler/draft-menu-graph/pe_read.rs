use std::convert::TryInto;
use std::env;
use std::fs;
use std::io;

fn u16_at(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(data[offset..offset + 2].try_into().unwrap())
}
fn u32_at(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
}
fn u64_at(data: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 5 || (args.len() - 3) % 2 != 0 {
        eprintln!("Usage: pe_read <exe> <output.tsv> <va-hex> <byte-count-dec> [...]");
        std::process::exit(2);
    }
    let data = fs::read(&args[1])?;
    let pe = u32_at(&data, 0x3c) as usize;
    assert_eq!(u32_at(&data, pe), 0x00004550, "missing PE signature");
    let section_count = u16_at(&data, pe + 6) as usize;
    let optional_size = u16_at(&data, pe + 20) as usize;
    let optional = pe + 24;
    assert_eq!(u16_at(&data, optional), 0x20b, "expected PE32+");
    let image_base = u64_at(&data, optional + 24);
    let sections = optional + optional_size;
    let mut output = String::from("va\tfile_offset\tbyte_count\thex\tqwords\n");
    let mut index = 3;
    while index < args.len() {
        let va = u64::from_str_radix(&args[index], 16).unwrap();
        let count: usize = args[index + 1].parse().unwrap();
        let rva = va.checked_sub(image_base).unwrap();
        let mut found = None;
        for section_index in 0..section_count {
            let section = sections + section_index * 40;
            let virtual_size = u32_at(&data, section + 8) as u64;
            let virtual_address = u32_at(&data, section + 12) as u64;
            let raw_size = u32_at(&data, section + 16) as u64;
            let raw_offset = u32_at(&data, section + 20) as u64;
            if rva >= virtual_address && rva + count as u64 <= virtual_address + virtual_size &&
                    rva + count as u64 <= virtual_address + raw_size {
                let file_offset = raw_offset + (rva - virtual_address);
                found = Some(file_offset as usize);
                break;
            }
        }
        let file_offset = found.unwrap_or_else(|| panic!("VA {:x} not backed by a section", va));
        let bytes = &data[file_offset..file_offset + count];
        let hex = bytes.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" ");
        let qwords = if count % 8 == 0 {
            bytes.chunks(8).map(|chunk| format!("0x{:016x}", u64::from_le_bytes(chunk.try_into().unwrap())))
                .collect::<Vec<_>>().join(" ")
        } else { String::new() };
        output.push_str(&format!("{:x}\t{:x}\t{}\t{}\t{}\n", va, file_offset, count, hex, qwords));
        index += 2;
    }
    fs::write(&args[2], output)
}
