use std::env;
use std::fs;
use std::io;

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
    end: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let next = self.pos.checked_add(count).ok_or("offset overflow")?;
        if next > self.end {
            return Err(format!("read {}..{} exceeds {}", self.pos, next, self.end));
        }
        let value = &self.data[self.pos..next];
        self.pos = next;
        Ok(value)
    }
    fn u8(&mut self) -> Result<u8, String> { Ok(self.take(1)?[0]) }
    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> { Ok(self.i32()? as u32) }
    fn skip(&mut self, count: usize) -> Result<(), String> {
        self.take(count).map(|_| ())
    }
}

struct Property {
    name: String,
    kind: String,
    value: Vec<u8>,
}

fn fname(cursor: &mut Cursor, names: &[String]) -> Result<String, String> {
    let index = cursor.i32()?;
    let number = cursor.u32()?;
    let base = if index < 0 {
        return Err(format!("negative name index {}", index));
    } else {
        names.get(index as usize).ok_or_else(|| format!("invalid name index {}", index))?
    };
    Ok(if number == 0 { base.clone() } else { format!("{}_{}", base, number) })
}

fn property(cursor: &mut Cursor, names: &[String]) -> Result<Option<Property>, String> {
    let start = cursor.pos;
    let name = fname(cursor, names)?;
    if name == "None" {
        return Ok(None);
    }
    let kind = fname(cursor, names)?;
    let size = cursor.i32()?;
    if size < 0 {
        return Err(format!("negative property size at {}", start));
    }
    cursor.i32()?;
    let mut bool_tag = None;
    match kind.as_str() {
        "BoolProperty" => bool_tag = Some(cursor.u8()?),
        "ByteProperty" | "EnumProperty" | "ArrayProperty" | "SetProperty" => {
            fname(cursor, names)?;
        }
        "StructProperty" => {
            fname(cursor, names)?;
            cursor.skip(16)?;
        }
        "MapProperty" => {
            fname(cursor, names)?;
            fname(cursor, names)?;
        }
        _ => {}
    }
    let guid = cursor.u8()?;
    if guid > 1 {
        return Err(format!("invalid property GUID flag {} at {}", guid, start));
    }
    if guid == 1 {
        cursor.skip(16)?;
    }
    let value = cursor.take(size as usize)?.to_vec();
    if kind == "BoolProperty" && !value.is_empty() {
        return Err(format!("bool payload is not empty at {}", start));
    }
    let _ = bool_tag;
    Ok(Some(Property { name, kind, value }))
}

fn object_name(index: i32, imports: &[String]) -> String {
    if index >= 0 {
        return format!("{}:<not-import>", index);
    }
    imports.get((-index - 1) as usize).cloned()
        .map(|value| format!("{}:{}", index, value))
        .unwrap_or_else(|| format!("{}:<invalid-import>", index))
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 6 {
        eprintln!("Usage: parse_ai_datatable <uexp> <names.tsv> <imports.tsv> <serial-size> <output.tsv>");
        std::process::exit(2);
    }
    let data = fs::read(&args[1])?;
    let names = fs::read_to_string(&args[2])?.lines().skip(1)
        .map(|line| line.splitn(3, '\t').nth(1).unwrap_or("").to_string()).collect::<Vec<_>>();
    let imports = fs::read_to_string(&args[3])?.lines().skip(1)
        .map(|line| line.split('\t').nth(4).unwrap_or("").to_string()).collect::<Vec<_>>();
    let serial_size: usize = args[4].parse().unwrap();
    let mut cursor = Cursor { data: &data, pos: 0, end: serial_size };
    let root = property(&mut cursor, &names).map_err(io::Error::other)?
        .ok_or_else(|| io::Error::other("missing RowStruct"))?;
    assert_eq!(root.name, "RowStruct");
    if property(&mut cursor, &names).map_err(io::Error::other)?.is_some() {
        return Err(io::Error::other("root DataTable properties do not end"));
    }
    let table_prefix = cursor.i32().map_err(io::Error::other)?;
    if table_prefix != 0 {
        return Err(io::Error::other(format!("unexpected DataTable prefix {}", table_prefix)));
    }
    let count = cursor.i32().map_err(io::Error::other)?;
    if count < 0 || count > 10000 {
        return Err(io::Error::other(format!("invalid row count {}", count)));
    }
    let mut output = String::from("row_index\trow_name\tindex_name\tindex_value\tskill_property\tskill_tree\n");
    for row_index in 0..count {
        let row_name = fname(&mut cursor, &names).map_err(io::Error::other)?;
        let mut index_name = String::new();
        let mut index_value = String::new();
        let mut skill_name = String::new();
        let mut skill_tree = String::new();
        while let Some(property) = property(&mut cursor, &names).map_err(io::Error::other)? {
            if property.kind == "NameProperty" {
                let mut value = Cursor { data: &property.value, pos: 0, end: property.value.len() };
                let resolved = fname(&mut value, &names).map_err(io::Error::other)?;
                if property.name == "Index_3_D4BCB6224D360CB9DF9A36A5CC005A0E" {
                    index_name = property.name;
                    index_value = resolved;
                }
            } else if property.kind == "ObjectProperty" {
                let raw: [u8; 4] = property.value.as_slice().try_into()
                    .map_err(|_| io::Error::other("invalid object property size"))?;
                let object = i32::from_le_bytes(raw);
                if property.name == "skillBT_14_7097152B487C6D3408662384FA27633F" {
                    skill_name = property.name;
                    skill_tree = object_name(object, &imports);
                }
            }
        }
        if index_value.is_empty() || skill_tree.is_empty() {
            return Err(io::Error::other(format!("row {} misses Index or skillBT", row_name)));
        }
        output.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", row_index, row_name,
            index_name, index_value, skill_name, skill_tree));
    }
    output.push_str(&format!("summary\trow_count\t{}\n", count));
    output.push_str(&format!("summary\tserial_consumed\t{}\n", cursor.pos));
    output.push_str(&format!("summary\tserial_size\t{}\n", serial_size));
    output.push_str(&format!("summary\tuexp_size\t{}\n", data.len()));
    output.push_str(&format!("summary\ttrailing_hex\t{}\n", data[serial_size..].iter()
        .map(|byte| format!("{:02x}", byte)).collect::<Vec<_>>().join(" ")));
    if cursor.pos != serial_size {
        fs::write(&args[5], output)?;
        return Err(io::Error::other(format!("{} unconsumed serial bytes", serial_size - cursor.pos)));
    }
    fs::write(&args[5], output)
}
