use std::convert::TryInto;
use std::env;
use std::fs;
use std::io;

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(count).ok_or("offset overflow")?;
        if end > self.data.len() {
            return Err(format!("read {}..{} exceeds {}", self.pos, end, self.data.len()));
        }
        let result = &self.data[self.pos..end];
        self.pos = end;
        Ok(result)
    }
    fn u8(&mut self) -> Result<u8, String> { Ok(self.take(1)?[0]) }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32, String> { Ok(self.u32()? as i32) }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn fname(&mut self) -> Result<(u32, u32), String> {
        Ok((self.u32()?, self.u32()?))
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" ")
}

fn parse_property(cursor: &mut Cursor, names: &[&str], output: &mut String,
        path: String, depth: usize) -> Result<(), String> {
    let name = |index: u32| -> &str { names.get(index as usize).copied().unwrap_or("<invalid>") };
    let property_start = cursor.pos;
    let property_type = cursor.fname()?;
    let property_name = cursor.fname()?;
    let inherited_data = cursor.u32()?;
    let array_dim = cursor.u32()?;
    let element_size = cursor.u32()?;
    let flags = cursor.u64()?;
    let rep_notify_offset = cursor.u16()?;
    let rep_notify = cursor.fname()?;
    let extra = cursor.u8()?;
    let type_name = name(property_type.0);
    let fixed_size = match type_name {
        "ObjectProperty" | "ByteProperty" | "StructProperty" |
        "DelegateProperty" | "MulticastInlineDelegateProperty" | "InterfaceProperty" |
        "EnumProperty" => 4,
        "BoolProperty" => 6,
        "IntProperty" | "Int16Property" | "UInt16Property" | "UInt32Property" |
        "UInt64Property" | "FloatProperty" | "NameProperty" | "StrProperty" |
        "TextProperty" | "ArrayProperty" | "MapProperty" | "SetProperty" => 0,
        _ => return Err(format!("unsupported type {} at relative {} path {}", type_name, property_start, path)),
    };
    let fixed = hex(cursor.take(fixed_size)?);
    output.push_str(&format!("{}\t{}\t{}\t{}\t{}\t0x{:08x}\t{}\t{}\t0x{:016x}\t{}\t{}\t{}\t{}\t{}\n",
        path, depth, property_start, type_name, name(property_name.0), inherited_data, array_dim,
        element_size, flags, rep_notify_offset, name(rep_notify.0), extra, fixed, cursor.pos));
    match type_name {
        "ArrayProperty" | "SetProperty" => {
            parse_property(cursor, names, output, format!("{}.inner", path), depth + 1)?;
        }
        "MapProperty" => {
            parse_property(cursor, names, output, format!("{}.key", path), depth + 1)?;
            parse_property(cursor, names, output, format!("{}.value", path), depth + 1)?;
        }
        "EnumProperty" => {
            parse_property(cursor, names, output, format!("{}.underlying", path), depth + 1)?;
        }
        _ => {}
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 6 {
        eprintln!("Usage: parse_properties <uexp> <names.tsv> <export-start> <export-size> <output.tsv>");
        std::process::exit(2);
    }
    let file = fs::read(&args[1])?;
    let names_text = fs::read_to_string(&args[2])?;
    let names: Vec<&str> = names_text.lines().skip(1)
        .map(|line| line.split_once('\t').unwrap().1).collect();
    let start: usize = args[3].parse().unwrap();
    let size: usize = args[4].parse().unwrap();
    let data = &file[start..start + size];
    let result = (|| -> Result<String, String> {
        let mut cursor = Cursor { data, pos: 0 };
        let name = |index: u32| -> &str { names.get(index as usize).copied().unwrap_or("<invalid>") };
        let terminator = cursor.fname()?;
        if name(terminator.0) != "None" {
            return Err(format!("first FName is {}, not None", name(terminator.0)));
        }
        let inherited = cursor.i32()?;
        let super_index = cursor.i32()?;
        let function_count = cursor.i32()?;
        if !(0..=10000).contains(&function_count) {
            return Err(format!("invalid function count {}", function_count));
        }
        for _ in 0..function_count { cursor.i32()?; }
        let property_count = cursor.i32()?;
        if !(0..=10000).contains(&property_count) {
            return Err(format!("invalid property count {}", property_count));
        }
        let mut output = format!("metadata\tinherited\t{}\nmetadata\tsuper_index\t{}\nmetadata\tfunction_count\t{}\nmetadata\tproperty_count\t{}\n", inherited, super_index, function_count, property_count);
        output.push_str("property_path\tdepth\tstart\ttype\tname\tinherited\tarray_dim\telement_size\tflags\trep_notify_offset\trep_notify\textra\tfixed_type_data\tfixed_end\n");
        for index in 0..property_count {
            parse_property(&mut cursor, &names, &mut output, index.to_string(), 0)?;
        }
        let properties_end = cursor.pos;
        let logical_script_size = cursor.u32()?;
        let stored_script_size = cursor.u32()? as usize;
        let script_start = cursor.pos;
        let script_end = script_start.checked_add(stored_script_size).ok_or("script overflow")?;
        if script_end > data.len() {
            return Err(format!("script {}..{} exceeds export {}", script_start, script_end, data.len()));
        }
        let tail = &data[script_end..];
        output.push_str(&format!("metadata\tproperties_end\t{}\nmetadata\tlogical_script_size\t{}\nmetadata\tstored_script_size\t{}\nmetadata\tscript_start\t{}\nmetadata\tscript_end\t{}\nmetadata\ttail_size\t{}\nmetadata\ttail_hex\t{}\n",
            properties_end, logical_script_size, stored_script_size, script_start, script_end,
            tail.len(), hex(tail)));
        output.push_str(&format!("metadata\tscript_prefix_hex\t{}\nmetadata\tscript_suffix_hex\t{}\n",
            hex(&data[script_start..script_start + stored_script_size.min(32)]),
            hex(&data[script_end - stored_script_size.min(32)..script_end])));
        Ok(output)
    })();
    match result {
        Ok(output) => fs::write(&args[5], output)?,
        Err(error) => fs::write(&args[5], format!("error\t{}\n", error))?,
    }
    Ok(())
}
