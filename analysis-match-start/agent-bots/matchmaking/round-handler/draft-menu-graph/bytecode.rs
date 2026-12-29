use std::convert::TryInto;
use std::env;
use std::fs;
use std::io;

#[derive(Clone)]
struct Node {
    stored: usize,
    logical: usize,
    end_stored: usize,
    end_logical: usize,
    opcode: u8,
    mnemonic: &'static str,
    detail: String,
    children: Vec<Node>,
}

struct Parser<'a> {
    data: &'a [u8],
    stored: usize,
    logical: usize,
    names: &'a [&'a str],
    imports: &'a [String],
    exports: &'a [String],
}

impl<'a> Parser<'a> {
    fn name(&self, index: u32) -> String {
        self.names.get(index as usize).copied().unwrap_or("<invalid-name>").to_string()
    }
    fn object(&self, index: i32) -> String {
        if index > 0 {
            match self.exports.get(index as usize - 1) {
                Some(value) => format!("{}:export{}:{}", index, index - 1, value),
                None => format!("{}:<invalid-export>", index),
            }
        } else if index < 0 {
            let import = (-index) as usize - 1;
            match self.imports.get(import) {
                Some(value) => format!("{}:import{}:{}", index, import, value),
                None => format!("{}:<invalid-import>", index),
            }
        } else { "0:null".to_string() }
    }
    fn peek(&self) -> Result<u8, String> {
        self.data.get(self.stored).copied().ok_or_else(|| format!("peek beyond script at {}", self.stored))
    }
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let end = self.stored.checked_add(count).ok_or("stored overflow")?;
        if end > self.data.len() {
            return Err(format!("stored read {}..{} exceeds {}", self.stored, end, self.data.len()));
        }
        let value = &self.data[self.stored..end];
        self.stored = end;
        Ok(value)
    }
    fn logical_advance(&mut self, count: usize) { self.logical += count; }
    fn fixed(&mut self, count: usize) -> Result<Vec<u8>, String> {
        let value = self.take(count)?.to_vec();
        self.logical_advance(count);
        Ok(value)
    }
    fn u8_fixed(&mut self) -> Result<u8, String> { Ok(self.fixed(1)?[0]) }
    fn u16_fixed(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.fixed(2)?.try_into().unwrap()))
    }
    fn u32_fixed(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.fixed(4)?.try_into().unwrap()))
    }
    fn field_path(&mut self) -> Result<String, String> {
        let count = u32::from_le_bytes(self.take(4)?.try_into().unwrap());
        if count > 32 { return Err(format!("invalid field path count {} at {}", count, self.stored - 4)); }
        let mut parts = Vec::new();
        for _ in 0..count {
            let raw = self.take(8)?;
            let index = u32::from_le_bytes(raw[0..4].try_into().unwrap());
            let number = u32::from_le_bytes(raw[4..8].try_into().unwrap());
            let mut part = self.name(index);
            if number != 0 { part.push_str(&format!("_{}", number)); }
            parts.push(part);
        }
        let owner = i32::from_le_bytes(self.take(4)?.try_into().unwrap());
        self.logical_advance(8);
        Ok(format!("path=[{}] owner={}", parts.join("::"), self.object(owner)))
    }
    fn fname(&mut self) -> Result<String, String> {
        let raw = self.take(8)?;
        let index = u32::from_le_bytes(raw[0..4].try_into().unwrap());
        let number = u32::from_le_bytes(raw[4..8].try_into().unwrap());
        self.logical_advance(12);
        let mut value = self.name(index);
        if number != 0 { value.push_str(&format!("_{}", number)); }
        Ok(value)
    }
    fn object_ref(&mut self) -> Result<String, String> {
        let index = i32::from_le_bytes(self.take(4)?.try_into().unwrap());
        self.logical_advance(8);
        Ok(self.object(index))
    }
    fn node(&mut self, opcode: u8, mnemonic: &'static str, stored: usize, logical: usize,
            detail: String, children: Vec<Node>) -> Node {
        Node { stored, logical, end_stored: self.stored, end_logical: self.logical,
            opcode, mnemonic, detail, children }
    }
    fn args_until(&mut self, terminator: u8) -> Result<Vec<Node>, String> {
        let mut children = Vec::new();
        for count in 0..10000 {
            if self.peek()? == terminator {
                children.push(self.expr()?);
                return Ok(children);
            }
            children.push(self.expr()?);
            if count == 9999 { return Err("unterminated argument list".to_string()); }
        }
        unreachable!()
    }
    fn expr(&mut self) -> Result<Node, String> {
        let stored = self.stored;
        let logical = self.logical;
        let opcode = self.u8_fixed()?;
        let mnemonic = mnemonic(opcode);
        let mut detail = String::new();
        let mut children = Vec::new();
        match opcode {
            0x00 | 0x01 | 0x02 | 0x33 | 0x48 | 0x6c => { detail = self.field_path()?; }
            0x03 | 0x05 | 0x08 | 0x0a | 0x0b | 0x0c | 0x0d | 0x0e | 0x10 | 0x11 |
            0x15 | 0x16 | 0x17 | 0x25 | 0x26 | 0x27 | 0x28 | 0x2a | 0x2d | 0x30 |
            0x32 | 0x37 | 0x3a | 0x3c | 0x3e | 0x40 | 0x41 | 0x47 | 0x49 | 0x4a |
            0x4d | 0x53 | 0x56 | 0x57 | 0x58 | 0x59 | 0x5a | 0x5e | 0x66 | 0x50 => {}
            0x04 | 0x4e | 0x4f | 0x51 | 0x5d | 0x67 | 0x6d => { children.push(self.expr()?); }
            0x06 | 0x1d | 0x4c | 0x5b => {
                let value = self.u32_fixed()?;
                detail = if opcode == 0x06 || opcode == 0x4c {
                    format!("target_logical={}", value)
                } else { format!("value={} (0x{:08x})", value as i32, value) };
            }
            0x07 | 0x18 => {
                let value = self.u32_fixed()?;
                detail = format!("offset_logical={}", value);
                children.push(self.expr()?);
            }
            0x09 => {
                let line = self.u16_fixed()?;
                let kind = self.u8_fixed()?;
                detail = format!("line={} kind={}", line, kind);
                children.push(self.expr()?);
            }
            0x0f => {
                detail = self.field_path()?;
                children.push(self.expr()?);
                children.push(self.expr()?);
            }
            0x12 | 0x19 | 0x1a => {
                children.push(self.expr()?);
                let skip = self.u32_fixed()?;
                let result = self.field_path()?;
                detail = format!("skip_stored={} result={}", skip, result);
                children.push(self.expr()?);
            }
            0x13 | 0x2e | 0x52 | 0x54 | 0x55 => {
                detail = self.object_ref()?;
                children.push(self.expr()?);
            }
            0x14 | 0x43 | 0x44 | 0x5c | 0x5f | 0x60 | 0x62 => {
                children.push(self.expr()?);
                children.push(self.expr()?);
            }
            0x1b | 0x45 => {
                detail = format!("function={}", self.fname()?);
                children = self.args_until(0x16)?;
            }
            0x1c | 0x46 | 0x68 => {
                detail = format!("function={}", self.object_ref()?);
                children = self.args_until(0x16)?;
            }
            0x1e => {
                let raw = self.fixed(4)?;
                let value = f32::from_le_bytes(raw.try_into().unwrap());
                detail = format!("float={:?}", value);
            }
            0x1f => {
                let mut raw = Vec::new();
                loop {
                    let byte = self.u8_fixed()?;
                    if byte == 0 { break; }
                    raw.push(byte);
                    if raw.len() > 100000 { return Err("unterminated string".to_string()); }
                }
                detail = format!("string={}", String::from_utf8_lossy(&raw));
            }
            0x20 => { detail = format!("object={}", self.object_ref()?); }
            0x21 | 0x4b => { detail = format!("name={}", self.fname()?); }
            0x22 => { detail = format!("rotation12={}", hex(&self.fixed(12)?)); }
            0x23 => { detail = format!("vector12={}", hex(&self.fixed(12)?)); }
            0x24 | 0x2c => { detail = format!("byte={}", self.u8_fixed()?); }
            0x29 => {
                let kind = self.u8_fixed()?;
                detail = format!("text_kind={}", kind);
                match kind {
                    0 => {}
                    1 => { children.push(self.expr()?); children.push(self.expr()?); }
                    2 | 3 => { children.push(self.expr()?); }
                    4 => {
                        detail.push_str(&format!(" object={}", self.object_ref()?));
                        children.push(self.expr()?);
                        children.push(self.expr()?);
                    }
                    _ => return Err(format!("invalid text kind {} at {}", kind, stored)),
                }
            }
            0x2b => { detail = format!("transform40={}", hex(&self.fixed(40)?)); }
            0x2f => {
                let structure = self.object_ref()?;
                let size = self.u32_fixed()?;
                detail = format!("struct={} size={}", structure, size);
                children = self.args_until(0x30)?;
            }
            0x31 => {
                children.push(self.expr()?);
                children.extend(self.args_until(0x32)?);
            }
            0x34 => {
                let mut raw = Vec::new();
                loop {
                    let pair = self.fixed(2)?;
                    if pair == [0, 0] { break; }
                    raw.extend_from_slice(&pair);
                    if raw.len() > 200000 { return Err("unterminated unicode string".to_string()); }
                }
                let units: Vec<u16> = raw.chunks(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
                detail = format!("unicode={}", String::from_utf16_lossy(&units));
            }
            0x35 | 0x36 => { detail = format!("integer64={}", hex(&self.fixed(8)?)); }
            0x38 => {
                let kind = self.u8_fixed()?;
                detail = format!("cast_kind=0x{:02x}", kind);
                children.push(self.expr()?);
            }
            0x39 | 0x3b => {
                children.push(self.expr()?);
                let count = self.u32_fixed()?;
                detail = format!("count={}", count);
                children.extend(self.args_until(if opcode == 0x39 { 0x3a } else { 0x3c })?);
            }
            0x3d => {
                detail = self.field_path()?;
                let count = self.u32_fixed()?;
                detail.push_str(&format!(" count={}", count));
                children = self.args_until(0x3e)?;
            }
            0x3f => {
                let key = self.field_path()?;
                let value = self.field_path()?;
                let count = self.u32_fixed()?;
                detail = format!("key={} value={} count={}", key, value, count);
                children = self.args_until(0x40)?;
            }
            0x42 | 0x64 => {
                detail = self.field_path()?;
                children.push(self.expr()?);
            }
            0x61 => {
                detail = format!("name={}", self.fname()?);
                children.push(self.expr()?);
                children.push(self.expr()?);
            }
            0x63 => {
                detail = format!("function={}", self.object_ref()?);
                children = self.args_until(0x16)?;
            }
            0x65 => {
                detail = self.field_path()?;
                let count = self.u32_fixed()?;
                detail.push_str(&format!(" count={}", count));
                children = self.args_until(0x66)?;
            }
            0x69 => {
                let case_count = self.u16_fixed()?;
                let end = self.u32_fixed()?;
                detail = format!("cases={} end_logical={}", case_count, end);
                children.push(self.expr()?);
                for _ in 0..case_count {
                    children.push(self.expr()?);
                    let next = self.u32_fixed()?;
                    detail.push_str(&format!(" next_logical={}", next));
                    children.push(self.expr()?);
                }
                children.push(self.expr()?);
            }
            0x6a => {
                let kind = self.fixed(1)?[0];
                detail = format!("instrumentation_kind={}", kind);
                if kind == 4 { detail.push_str(&format!(" data={}", hex(&self.fixed(12)?))); }
            }
            0x6b => { children.push(self.expr()?); children.push(self.expr()?); }
            _ => return Err(format!("unknown opcode 0x{:02x} at stored {} logical {}", opcode, stored, logical)),
        }
        Ok(self.node(opcode, mnemonic, stored, logical, detail, children))
    }
}

fn mnemonic(opcode: u8) -> &'static str {
    match opcode {
        0x00 => "LocalVariable", 0x01 => "InstanceVariable", 0x02 => "DefaultVariable",
        0x03 => "StateVariable", 0x04 => "Return", 0x05 => "SwitchInteger_legacy",
        0x06 => "Jump", 0x07 => "JumpIfNot", 0x08 => "Stop", 0x09 => "Assert",
        0x0a => "Case_legacy", 0x0b => "Nothing", 0x0c => "LabelTable_legacy",
        0x0d => "GotoLabel_legacy", 0x0e => "EatReturnValue", 0x0f => "Let",
        0x10 => "DynCast_legacy", 0x11 => "MetaCast_legacy", 0x12 => "ClassContext",
        0x13 => "ClassContextCast", 0x14 => "LetBool", 0x15 => "EndParmValue",
        0x16 => "EndFunctionParms", 0x17 => "Self", 0x18 => "Skip",
        0x19 => "Context", 0x1a => "ContextFailSilent", 0x1b => "VirtualFunction",
        0x1c => "FinalFunction", 0x1d => "IntConst", 0x1e => "FloatConst",
        0x1f => "StringConst", 0x20 => "ObjectConst", 0x21 => "NameConst",
        0x22 => "RotationConst", 0x23 => "VectorConst", 0x24 => "ByteConst",
        0x25 => "IntZero", 0x26 => "IntOne", 0x27 => "True", 0x28 => "False",
        0x29 => "TextConst", 0x2a => "NoObject", 0x2b => "TransformConst",
        0x2c => "IntConstByte", 0x2d => "NoInterface", 0x2e => "DynamicCast",
        0x2f => "StructConst", 0x30 => "EndStructConst", 0x31 => "SetArray",
        0x32 => "EndArray", 0x33 => "PropertyConst", 0x34 => "UnicodeStringConst",
        0x35 => "Int64Const", 0x36 => "UInt64Const", 0x37 => "DoubleConst_legacy",
        0x38 => "Cast", 0x39 => "SetSet", 0x3a => "EndSet", 0x3b => "SetMap",
        0x3c => "EndMap", 0x3d => "SetConst", 0x3e => "EndSetConst",
        0x3f => "MapConst", 0x40 => "EndMapConst", 0x41 => "ObjToInterfaceCast_legacy",
        0x42 => "StructMemberContext", 0x43 => "LetDelegate", 0x44 => "LetMulticastDelegate",
        0x45 => "CallDelegateByName", 0x46 => "LocalFinalFunction", 0x47 => "Deprecated4A",
        0x48 => "LocalOutVariable", 0x49 => "Deprecated49", 0x4a => "Deprecated4A_2",
        0x4b => "InstanceDelegate", 0x4c => "PushExecutionFlow", 0x4d => "PopExecutionFlow",
        0x4e => "ComputedJump", 0x4f => "PopExecutionFlowIfNot", 0x50 => "Breakpoint",
        0x51 => "InterfaceContext", 0x52 => "ObjToInterfaceCast", 0x53 => "EndOfScript",
        0x54 => "CrossInterfaceCast", 0x55 => "InterfaceToObjCast", 0x56 => "Deprecated56",
        0x57 => "Deprecated57", 0x58 => "Deprecated58", 0x59 => "Deprecated59",
        0x5a => "WireTracepoint", 0x5b => "SkipOffsetConst", 0x5c => "AddMulticastDelegate",
        0x5d => "ClearMulticastDelegate", 0x5e => "Tracepoint", 0x5f => "LetObj",
        0x60 => "LetWeakObjPtr", 0x61 => "BindDelegate", 0x62 => "RemoveMulticastDelegate",
        0x63 => "CallDelegate", 0x64 => "LetValueOnPersistentFrame", 0x65 => "ArrayConst",
        0x66 => "EndArrayConst", 0x67 => "SoftObjectConst", 0x68 => "CallMath",
        0x69 => "SwitchValue", 0x6a => "InstrumentationEvent", 0x6b => "ArrayGetByRef",
        0x6c => "ClassSparseDataVariable", 0x6d => "FieldPathConst",
        _ => "Unknown",
    }
}

fn hex(data: &[u8]) -> String { data.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" ") }
fn clean(value: &str) -> String { value.replace('\t', "\\t").replace('\r', "\\r").replace('\n', "\\n") }

fn flatten(node: &Node, depth: usize, index: &mut usize, output: &mut String, map: &mut String) {
    output.push_str(&format!("{}\t{}\t{}\t{}\t{}\t0x{:02x}\t{}\t{}\t{}\n", *index, node.stored,
        node.logical, node.end_stored, node.end_logical, node.opcode, node.mnemonic, depth, clean(&node.detail)));
    map.push_str(&format!("{}\t{}\t{}\n", node.logical, node.stored, node.opcode));
    *index += 1;
    for child in &node.children { flatten(child, depth + 1, index, output, map); }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 11 {
        eprintln!("Usage: bytecode <uexp> <names> <imports> <exports> <export-start> <script-relative-start> <stored-size> <expected-logical-size> <instructions-out> <map-out>");
        std::process::exit(2);
    }
    let file = fs::read(&args[1])?;
    let names_text = fs::read_to_string(&args[2])?;
    let names: Vec<&str> = names_text.lines().skip(1).map(|line| line.split_once('\t').unwrap().1).collect();
    let imports_text = fs::read_to_string(&args[3])?;
    let imports: Vec<String> = imports_text.lines().skip(1).map(|line| line.split('\t').nth(4).unwrap_or("").to_string()).collect();
    let exports_text = fs::read_to_string(&args[4])?;
    let exports: Vec<String> = exports_text.lines().skip(1).map(|line| line.split('\t').nth(5).unwrap_or("").to_string()).collect();
    let export_start: usize = args[5].parse().unwrap();
    let relative_start: usize = args[6].parse().unwrap();
    let stored_size: usize = args[7].parse().unwrap();
    let expected_logical: usize = args[8].parse().unwrap();
    let script_start = export_start + relative_start;
    let data = &file[script_start..script_start + stored_size];
    let mut parser = Parser { data, stored: 0, logical: 0, names: &names, imports: &imports, exports: &exports };
    let mut roots = Vec::new();
    let mut result = Ok(());
    while parser.stored < stored_size {
        match parser.expr() {
            Ok(node) => roots.push(node),
            Err(error) => { result = Err(error); break; }
        }
    }
    let mut output = String::from("index\tstored_offset\tlogical_offset\tend_stored\tend_logical\topcode\tmnemonic\tdepth\tdetail\n");
    let mut map = String::from("logical_offset\tstored_offset\topcode\n");
    let mut index = 0;
    for node in &roots { flatten(node, 0, &mut index, &mut output, &mut map); }
    output.push_str(&format!("summary\tstored_consumed\t{}\n", parser.stored));
    output.push_str(&format!("summary\tlogical_consumed\t{}\n", parser.logical));
    output.push_str(&format!("summary\texpected_stored\t{}\n", stored_size));
    output.push_str(&format!("summary\texpected_logical\t{}\n", expected_logical));
    output.push_str(&format!("summary\troot_count\t{}\n", roots.len()));
    if let Err(error) = result { output.push_str(&format!("summary\terror\t{}\n", clean(&error))); }
    fs::write(&args[9], output)?;
    fs::write(&args[10], map)
}
