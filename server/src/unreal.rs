pub fn network_version_crc(text: &str, seed: u32) -> u32 {
    let mut crc = !seed;
    for unit in text.encode_utf16() {
        for byte in unit.to_le_bytes() {
            crc = crc32_byte(crc, byte);
        }
    }
    !crc
}

pub fn crc32(data: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    for &byte in data {
        crc = crc32_byte(crc, byte);
    }
    !crc
}

fn crc32_byte(mut crc: u32, byte: u8) -> u32 {
    crc ^= u32::from(byte);
    for _ in 0..8 {
        let mask = 0_u32.wrapping_sub(crc & 1);
        crc = (crc >> 1) ^ (0xedb8_8320 & mask);
    }
    crc
}

pub fn overprime_network_version() -> u32 {
    network_version_for_game(0)
}

pub fn network_version_for_game(game_net_ver: i32) -> u32 {
    network_version_crc(
        &format!("Overprime 1.0.0, NetCL: 0, EngineNetVer: 17, GameNetVer: {game_net_ver}"),
        0,
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct PacketHeader {
    pub packet_sequence: u16,
    pub ack_sequence: u16,
    pub history: Vec<u32>,
}

pub fn encode_packet_header(
    packet_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
) -> Result<Vec<u8>, String> {
    if packet_sequence > 0x3fff || ack_sequence > 0x3fff {
        return Err("Unreal packet sequence exceeds 14 bits".into());
    }
    if history.is_empty() || history.len() > 8 {
        return Err("Unreal packet history must contain between 1 and 8 entries".into());
    }
    let packed = (((u32::from(packet_sequence) << 14) | u32::from(ack_sequence)) << 4)
        | (history.len() as u32 - 1);
    let mut writer = BitWriter::default();
    writer.write_bytes(&packed.to_le_bytes());
    for entry in history {
        writer.write_bytes(&entry.to_le_bytes());
    }
    Ok(writer.into_bytes())
}

pub fn decode_packet_header(
    data: &[u8],
    bit_count: usize,
) -> Result<(PacketHeader, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let packed = u32::from_le_bytes(reader.read_array()?);
    let history_count = ((packed & 0xf) as usize + 1).min(8);
    let mut history = Vec::with_capacity(history_count);
    for _ in 0..history_count {
        history.push(u32::from_le_bytes(reader.read_array()?));
    }
    Ok((
        PacketHeader {
            packet_sequence: ((packed >> 18) & 0x3fff) as u16,
            ack_sequence: ((packed >> 4) & 0x3fff) as u16,
            history,
        },
        reader.position,
    ))
}

pub fn encode_packed_int(value: u32) -> Vec<u8> {
    let mut writer = BitWriter::default();
    write_packed_int(&mut writer, value);
    writer.into_bytes()
}

pub fn decode_packed_int(data: &[u8], bit_count: usize) -> Result<(u32, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let value = read_packed_int(&mut reader)?;
    Ok((value, reader.position))
}

fn write_packed_int(writer: &mut BitWriter, mut value: u32) {
    loop {
        let remaining = value >> 7;
        let encoded = ((value & 0x7f) << 1) as u8 | u8::from(remaining != 0);
        writer.write_bytes(&[encoded]);
        if remaining == 0 {
            break;
        }
        value = remaining;
    }
}

fn read_packed_int(reader: &mut BitReader<'_>) -> Result<u32, String> {
    let mut value = 0_u32;
    let mut shift = 0_u32;
    loop {
        if shift >= 32 {
            return Err("Unreal packed integer exceeds 32 bits".into());
        }
        let encoded = reader.read_byte()?;
        let payload = u32::from(encoded >> 1);
        if shift == 28 && payload > 0x0f {
            return Err("Unreal packed integer overflows u32".into());
        }
        value |= payload << shift;
        if encoded & 1 == 0 {
            return Ok(value);
        }
        shift += 7;
    }
}

pub fn encode_bounded_int(value: u32, max: u32) -> Result<Vec<u8>, String> {
    if max == 0 || value >= max {
        return Err("Unreal bounded integer must be below its nonzero maximum".into());
    }
    let mut writer = BitWriter::default();
    write_bounded_int(&mut writer, value, max);
    Ok(writer.into_bytes())
}

pub fn decode_bounded_int(data: &[u8], bit_count: usize, max: u32) -> Result<(u32, usize), String> {
    if max == 0 {
        return Err("Unreal bounded integer maximum is zero".into());
    }
    let mut reader = BitReader::new(data, bit_count);
    let value = read_bounded_int_from(&mut reader, max)?;
    Ok((value, reader.position))
}

fn read_bounded_int_from(reader: &mut BitReader<'_>, max: u32) -> Result<u32, String> {
    if max == 0 {
        return Err("Unreal bounded integer maximum is zero".into());
    }
    let mut value = 0_u32;
    let mut accumulated = 0_u32;
    let mut mask = 1_u32;
    while mask != 0 && mask.wrapping_add(accumulated) < max {
        if reader.read_bit()? {
            value |= mask;
            accumulated = accumulated.wrapping_add(mask);
        }
        mask = mask.wrapping_shl(1);
    }
    Ok(value)
}

fn write_bounded_int(writer: &mut BitWriter, value: u32, max: u32) {
    let mut accumulated = 0_u32;
    let mut mask = 1_u32;
    while mask != 0 && mask.wrapping_add(accumulated) < max {
        let set = value & mask != 0;
        writer.write_bit(set);
        if set {
            accumulated = accumulated.wrapping_add(mask);
        }
        mask = mask.wrapping_shl(1);
    }
}

pub fn encode_reliable_control_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    control_name_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_control_bunch(
        payload,
        payload_bit_count,
        Some(control_name_index),
        0,
        reliable_sequence,
        max_packet_bytes,
        false,
    )
}

pub fn encode_reliable_control_open_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    control_name_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_control_bunch(
        payload,
        payload_bit_count,
        Some(control_name_index),
        0,
        reliable_sequence,
        max_packet_bytes,
        true,
    )
}

pub fn encode_unmapped_reliable_control_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    control_name_number: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_control_bunch(
        payload,
        payload_bit_count,
        None,
        control_name_number,
        reliable_sequence,
        max_packet_bytes,
        false,
    )
}

pub fn encode_unmapped_reliable_control_open_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    control_name_number: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_control_bunch(
        payload,
        payload_bit_count,
        None,
        control_name_number,
        reliable_sequence,
        max_packet_bytes,
        true,
    )
}

pub fn encode_unmapped_reliable_actor_open_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_open_bunch(
        payload,
        payload_bit_count,
        1,
        reliable_sequence,
        max_packet_bytes,
        false,
    )
}

pub fn encode_unmapped_reliable_actor_open_bunch_with_exports(
    payload: &[u8],
    payload_bit_count: usize,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_open_bunch(
        payload,
        payload_bit_count,
        1,
        reliable_sequence,
        max_packet_bytes,
        true,
    )
}

pub fn encode_unmapped_reliable_actor_open_bunch_on_channel(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_open_bunch(
        payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        false,
    )
}

pub fn encode_unmapped_reliable_actor_close_bunch_on_channel(
    channel_index: u32,
    close_reason: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_bunch_inner(
        &[],
        0,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        false,
        false,
        true,
        close_reason,
    )
}

pub fn encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_open_bunch(
        payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        true,
    )
}

pub fn encode_unmapped_reliable_actor_bunch_on_channel_with_exports(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_bunch(
        payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        true,
        false,
    )
}

pub fn encode_unmapped_reliable_actor_bunch_on_channel(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_bunch(
        payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        false,
        false,
    )
}

pub fn encode_unreliable_actor_bunch_on_channel(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    if payload_bit_count > payload.len() * 8 {
        return Err("actor payload bit count exceeds its input".into());
    }
    if channel_index == 0 || channel_index >= 1024 {
        return Err("actor channel index must be between 1 and 1023".into());
    }
    if max_packet_bytes == 0 || max_packet_bytes > 0x400 {
        return Err("Unreal maximum packet size must be between 1 and 1024 bytes".into());
    }
    let max_payload_bits = max_packet_bytes as usize * 8;
    if payload_bit_count >= max_payload_bits {
        return Err("actor payload exceeds the packet bit limit".into());
    }
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    writer.write_bit(false);
    writer.write_bit(false);
    write_packed_int(&mut writer, channel_index);
    writer.write_bit(false);
    writer.write_bit(false);
    writer.write_bit(false);
    write_bounded_int(
        &mut writer,
        payload_bit_count as u32,
        max_payload_bits as u32,
    );
    writer.write_bitstream(payload, payload_bit_count);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

fn encode_unmapped_actor_open_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
    has_exports: bool,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_bunch(
        payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        has_exports,
        true,
    )
}

fn encode_unmapped_actor_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
    has_exports: bool,
    open: bool,
) -> Result<(Vec<u8>, usize), String> {
    encode_unmapped_actor_bunch_inner(
        payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
        has_exports,
        open,
        false,
        0,
    )
}

fn encode_unmapped_actor_bunch_inner(
    payload: &[u8],
    payload_bit_count: usize,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
    has_exports: bool,
    open: bool,
    close: bool,
    close_reason: u32,
) -> Result<(Vec<u8>, usize), String> {
    if payload_bit_count > payload.len() * 8 {
        return Err("actor payload bit count exceeds its input".into());
    }
    if channel_index == 0 || channel_index >= 1024 {
        return Err("actor channel index must be between 1 and 1023".into());
    }
    if reliable_sequence >= 0x400 {
        return Err("reliable channel sequence exceeds ten bits".into());
    }
    if close && close_reason >= 0xf {
        return Err("actor close reason exceeds its bounded range".into());
    }
    if max_packet_bytes == 0 || max_packet_bytes > 0x400 {
        return Err("Unreal maximum packet size must be between 1 and 1024 bytes".into());
    }
    let max_payload_bits = max_packet_bytes as usize * 8;
    if payload_bit_count >= max_payload_bits {
        return Err("actor payload exceeds the packet bit limit".into());
    }

    let mut writer = BitWriter::default();
    if open || close {
        writer.write_bit(true);
        writer.write_bit(open);
        writer.write_bit(close);
        if close {
            write_bounded_int(&mut writer, close_reason, 0xf);
        }
    } else {
        writer.write_bit(false);
    }
    writer.write_bit(false);
    writer.write_bit(true);
    write_packed_int(&mut writer, channel_index);
    writer.write_bit(has_exports);
    writer.write_bit(false);
    writer.write_bit(false);
    write_bounded_int(&mut writer, reliable_sequence, 0x400);
    writer.write_bit(false);
    write_net_string(&mut writer, "Actor")?;
    writer.write_bytes(&0_u32.to_le_bytes());
    write_bounded_int(
        &mut writer,
        payload_bit_count as u32,
        max_payload_bits as u32,
    );
    writer.write_bitstream(payload, payload_bit_count);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn encode_actor_spawn_payload_without_transforms(
    actor_net_guid: u32,
    level_net_guid: u32,
    actor_class_net_guid: u32,
) -> (Vec<u8>, usize) {
    let mut writer = BitWriter::default();
    write_packed_int(&mut writer, actor_net_guid);
    write_packed_int(&mut writer, level_net_guid);
    write_packed_int(&mut writer, actor_class_net_guid);
    writer.write_bit(false);
    writer.write_bit(false);
    writer.write_bit(false);
    writer.write_bit(false);
    let bit_count = writer.bit_count;
    (writer.into_bytes(), bit_count)
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetObjectReference {
    pub net_guid: u32,
    pub flags: u8,
    pub outer: Option<Box<NetObjectReference>>,
    pub path: String,
    pub network_checksum: Option<u32>,
}

impl NetObjectReference {
    pub fn mapped(net_guid: u32) -> Self {
        Self {
            net_guid,
            flags: 0,
            outer: None,
            path: String::new(),
            network_checksum: None,
        }
    }
}

pub fn encode_net_object_reference(
    reference: &NetObjectReference,
    exporting: bool,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_net_object_reference(&mut writer, reference, exporting, 0)?;
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_net_object_reference(
    data: &[u8],
    bit_count: usize,
    exporting: bool,
) -> Result<(NetObjectReference, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let reference = read_net_object_reference(&mut reader, exporting, 0)?;
    Ok((reference, reader.position))
}

pub fn encode_net_guid_exports(
    references: &[NetObjectReference],
) -> Result<(Vec<u8>, usize), String> {
    if references.len() > 2048 {
        return Err("NetGUID export count exceeds 2048".into());
    }
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    writer.write_bytes(&(references.len() as u32).to_le_bytes());
    for reference in references {
        write_net_object_reference(&mut writer, reference, true, 0)?;
    }
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_net_guid_exports(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetObjectReference>, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_bit()? {
        return Err("NetField export groups are not supported".into());
    }
    let count = u32::from_le_bytes(reader.read_array()?);
    if count > 2048 {
        return Err("NetGUID export count exceeds 2048".into());
    }
    let mut references = Vec::with_capacity(count as usize);
    for _ in 0..count {
        references.push(read_net_object_reference(&mut reader, true, 0)?);
    }
    Ok((references, reader.position))
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetFieldExportField {
    pub handle: u32,
    pub data: u32,
    pub name: NetworkName,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetFieldExport {
    pub group_net_guid: u32,
    pub group_path: Option<String>,
    pub group_field_count: Option<u32>,
    pub field: Option<NetFieldExportField>,
}

pub fn encode_net_field_exports(exports: &[NetFieldExport]) -> Result<(Vec<u8>, usize), String> {
    let count = u32::try_from(exports.len()).map_err(|_| "too many NetField exports")?;
    let mut writer = BitWriter::default();
    writer.write_bit(true);
    writer.write_bytes(&count.to_le_bytes());
    for export in exports {
        write_net_field_export(&mut writer, export)?;
    }
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_net_field_exports(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetFieldExport>, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if !reader.read_bit()? {
        return Err("NetField export stream marker is missing".into());
    }
    let count = u32::from_le_bytes(reader.read_array()?) as usize;
    if count > (bit_count - reader.position) / 17 {
        return Err("NetField export count exceeds the remaining bitstream".into());
    }
    let mut exports = Vec::with_capacity(count);
    for _ in 0..count {
        let group_net_guid = read_packed_int(&mut reader)?;
        let has_path = reader.read_bit()?;
        let (group_path, group_field_count) = if has_path {
            let path = read_net_string(&mut reader)?;
            let field_count = u32::from_le_bytes(reader.read_array()?);
            (Some(path), Some(field_count))
        } else {
            (None, None)
        };
        let field = match reader.read_byte()? {
            0 => None,
            1 => {
                let handle = read_packed_int(&mut reader)?;
                let data = u32::from_le_bytes(reader.read_array()?);
                let name = read_network_name(&mut reader)?;
                if handle > i32::MAX as u32
                    || group_field_count.is_some_and(|count| handle >= count)
                {
                    return Err("NetField export handle is outside its group".into());
                }
                Some(NetFieldExportField { handle, data, name })
            }
            _ => return Err("NetField export validity flag is invalid".into()),
        };
        exports.push(NetFieldExport {
            group_net_guid,
            group_path,
            group_field_count,
            field,
        });
    }
    Ok((exports, reader.position))
}

fn write_net_field_export(writer: &mut BitWriter, export: &NetFieldExport) -> Result<(), String> {
    if export.group_path.is_some() != export.group_field_count.is_some() {
        return Err("NetField group path and field count must be provided together".into());
    }
    if let Some(field) = &export.field {
        if field.handle > i32::MAX as u32
            || export
                .group_field_count
                .is_some_and(|count| field.handle >= count)
        {
            return Err("NetField export handle is outside its group".into());
        }
    }
    write_packed_int(writer, export.group_net_guid);
    writer.write_bit(export.group_path.is_some());
    if let Some(path) = &export.group_path {
        write_net_string(writer, path)?;
        writer.write_bytes(&export.group_field_count.unwrap().to_le_bytes());
    }
    match &export.field {
        Some(field) => {
            writer.write_bytes(&[1]);
            write_packed_int(writer, field.handle);
            writer.write_bytes(&field.data.to_le_bytes());
            write_network_name(writer, &field.name)?;
        }
        None => writer.write_bytes(&[0]),
    }
    Ok(())
}

fn write_network_name(writer: &mut BitWriter, name: &NetworkName) -> Result<(), String> {
    match name {
        NetworkName::Mapped(index) => {
            if *index > 0x19a {
                return Err("network name is outside the hardcoded range".into());
            }
            writer.write_bit(true);
            write_packed_int(writer, *index);
        }
        NetworkName::Unmapped { name, number } => {
            writer.write_bit(false);
            write_net_string(writer, name)?;
            writer.write_bytes(&number.to_le_bytes());
        }
    }
    Ok(())
}

fn read_network_name(reader: &mut BitReader<'_>) -> Result<NetworkName, String> {
    if reader.read_bit()? {
        Ok(NetworkName::Mapped(read_packed_int(reader)?))
    } else {
        Ok(NetworkName::Unmapped {
            name: read_net_string(reader)?,
            number: u32::from_le_bytes(reader.read_array()?),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ActorContentObject {
    Actor,
    Object {
        object: NetObjectReference,
        class: Option<NetObjectReference>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActorContentBlock {
    pub has_property_payload: bool,
    pub object: ActorContentObject,
    pub payload: Vec<u8>,
    pub payload_bit_count: usize,
}

pub fn encode_actor_content_block(
    block: &ActorContentBlock,
    include_object_class: bool,
    exporting: bool,
) -> Result<(Vec<u8>, usize), String> {
    if block.payload_bit_count > block.payload.len() * 8 {
        return Err("actor content payload exceeds its input".into());
    }
    let payload_bit_count = u32::try_from(block.payload_bit_count)
        .map_err(|_| "actor content payload bit count exceeds u32")?;
    let mut writer = BitWriter::default();
    writer.write_bit(block.has_property_payload);
    match &block.object {
        ActorContentObject::Actor => writer.write_bit(true),
        ActorContentObject::Object { object, class } => {
            writer.write_bit(false);
            write_net_object_reference(&mut writer, object, exporting, 0)?;
            if include_object_class {
                writer.write_bit(class.is_none());
                if let Some(class) = class {
                    write_net_object_reference(&mut writer, class, exporting, 0)?;
                }
            } else if class.is_some() {
                return Err("actor content class requires the server object-class flag".into());
            }
        }
    }
    write_packed_int(&mut writer, payload_bit_count);
    writer.write_bitstream(&block.payload, block.payload_bit_count);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_actor_content_block(
    data: &[u8],
    bit_count: usize,
    include_object_class: bool,
    exporting: bool,
) -> Result<(ActorContentBlock, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let has_property_payload = reader.read_bit()?;
    let object = if reader.read_bit()? {
        ActorContentObject::Actor
    } else {
        let object = read_net_object_reference(&mut reader, exporting, 0)?;
        let class = if include_object_class && !reader.read_bit()? {
            Some(read_net_object_reference(&mut reader, exporting, 0)?)
        } else {
            None
        };
        ActorContentObject::Object { object, class }
    };
    let payload_bit_count = read_packed_int(&mut reader)? as usize;
    let payload = reader.read_bitstream(payload_bit_count)?;
    Ok((
        ActorContentBlock {
            has_property_payload,
            object,
            payload,
            payload_bit_count,
        },
        reader.position,
    ))
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplicationCommand {
    pub handle: u32,
    pub handle_max: u32,
    pub payload: Vec<u8>,
    pub payload_bit_count: usize,
}

pub fn encode_replication_command(
    command: &ReplicationCommand,
) -> Result<(Vec<u8>, usize), String> {
    if command.handle_max == 0 || command.handle >= command.handle_max {
        return Err("replication command handle is outside its nonzero maximum".into());
    }
    if command.payload_bit_count > command.payload.len() * 8 {
        return Err("replication command payload exceeds its input".into());
    }
    let payload_bit_count = u32::try_from(command.payload_bit_count)
        .map_err(|_| "replication command payload bit count exceeds u32")?;
    let mut writer = BitWriter::default();
    write_bounded_int(&mut writer, command.handle, command.handle_max);
    write_packed_int(&mut writer, payload_bit_count);
    writer.write_bitstream(&command.payload, command.payload_bit_count);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_replication_command(
    data: &[u8],
    bit_count: usize,
    handle_max: u32,
) -> Result<(ReplicationCommand, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let handle = read_bounded_int_from(&mut reader, handle_max)?;
    let payload_bit_count = read_packed_int(&mut reader)? as usize;
    let payload = reader.read_bitstream(payload_bit_count)?;
    Ok((
        ReplicationCommand {
            handle,
            handle_max,
            payload,
            payload_bit_count,
        },
        reader.position,
    ))
}

pub fn decode_actor_rpc_content(
    data: &[u8],
    bit_count: usize,
    handle_max: u32,
) -> Result<(ReplicationCommand, usize), String> {
    let (block, consumed) = decode_actor_content_block(data, bit_count, false, false)?;
    if consumed != bit_count {
        return Err("actor RPC content has trailing bits".into());
    }
    if block.has_property_payload {
        return Err("actor RPC content has a property payload".into());
    }
    if block.object != ActorContentObject::Actor {
        return Err("actor RPC content object is not an actor".into());
    }
    let (command, payload_consumed) =
        decode_replication_command(&block.payload, block.payload_bit_count, handle_max)?;
    if command.handle >= handle_max {
        return Err("actor RPC command handle is outside its maximum".into());
    }
    if payload_consumed != block.payload_bit_count {
        return Err("actor RPC command payload has trailing bits".into());
    }
    Ok((command, consumed))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RoundStatus {
    Waiting = 0,
    AllConnected = 10,
    AllConnectedWaiting = 15,
    SelectDesiredPosition = 20,
    SelectDesiredPositionWaiting = 25,
    SelectPosition = 30,
    SelectPositionWaiting = 35,
    Pickbaning = 40,
    PickbaningWaiting = 45,
    Picking = 50,
    Drafting = 60,
    SelectSkin = 70,
    Ready = 80,
    JoinProcess = 85,
    Activated = 90,
    Ending = 100,
}

impl TryFrom<u8> for RoundStatus {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Waiting),
            10 => Ok(Self::AllConnected),
            15 => Ok(Self::AllConnectedWaiting),
            20 => Ok(Self::SelectDesiredPosition),
            25 => Ok(Self::SelectDesiredPositionWaiting),
            30 => Ok(Self::SelectPosition),
            35 => Ok(Self::SelectPositionWaiting),
            40 => Ok(Self::Pickbaning),
            45 => Ok(Self::PickbaningWaiting),
            50 => Ok(Self::Picking),
            60 => Ok(Self::Drafting),
            70 => Ok(Self::SelectSkin),
            80 => Ok(Self::Ready),
            85 => Ok(Self::JoinProcess),
            90 => Ok(Self::Activated),
            100 => Ok(Self::Ending),
            _ => Err(format!("unknown ERoundStatus value {value}")),
        }
    }
}

pub fn encode_round_status(status: RoundStatus) -> (Vec<u8>, usize) {
    let value = status as u8;
    let mut writer = BitWriter::default();
    for bit in 0..7 {
        writer.write_bit(value & (1 << bit) != 0);
    }
    let bit_count = writer.bit_count;
    (writer.into_bytes(), bit_count)
}

pub fn decode_round_status(data: &[u8], bit_count: usize) -> Result<(RoundStatus, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let mut value = 0_u8;
    for bit in 0..7 {
        if reader.read_bit()? {
            value |= 1 << bit;
        }
    }
    Ok((RoundStatus::try_from(value)?, reader.position))
}

pub fn encode_zero_default_int32_parameter(value: i32) -> (Vec<u8>, usize) {
    let mut writer = BitWriter::default();
    writer.write_bit(value != 0);
    if value != 0 {
        writer.write_bytes(&value.to_le_bytes());
    }
    let bit_count = writer.bit_count;
    (writer.into_bytes(), bit_count)
}

pub fn decode_zero_default_int32_parameter(
    data: &[u8],
    bit_count: usize,
) -> Result<(i32, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let value = if reader.read_bit()? {
        i32::from_le_bytes(reader.read_array()?)
    } else {
        0
    };
    Ok((value, reader.position))
}

pub const ROUND_STATUS_REP_LAYOUT_HANDLE: u32 = 3;
pub const BROADCAST_SELECT_POSITION_PHASE_START_HANDLE: u32 = 17;
pub const ROUND_HANDLER_SERIALIZE_INT_MAX: u32 = 27;

pub fn encode_broadcast_select_position_phase_start_params(phase: i32) -> (Vec<u8>, usize) {
    encode_zero_default_int32_parameter(phase)
}

pub fn decode_broadcast_select_position_phase_start_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(i32, usize), String> {
    decode_zero_default_int32_parameter(data, bit_count)
}

pub fn encode_broadcast_select_position_phase_start_command(
    phase: i32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_broadcast_select_position_phase_start_params(phase);
    encode_replication_command(&ReplicationCommand {
        handle: BROADCAST_SELECT_POSITION_PHASE_START_HANDLE,
        handle_max: ROUND_HANDLER_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_broadcast_select_position_phase_start_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(i32, usize), String> {
    let (command, consumed) =
        decode_replication_command(data, bit_count, ROUND_HANDLER_SERIALIZE_INT_MAX)?;
    if command.handle != BROADCAST_SELECT_POSITION_PHASE_START_HANDLE {
        return Err("replication command is not BroadcastSelectPositionPhaseStart".into());
    }
    let (phase, parameter_bits) = decode_broadcast_select_position_phase_start_params(
        &command.payload,
        command.payload_bit_count,
    )?;
    if parameter_bits != command.payload_bit_count {
        return Err("BroadcastSelectPositionPhaseStart parameters have trailing bits".into());
    }
    Ok((phase, consumed))
}

pub fn round_handler_component_export(
    game_state_net_guid: u32,
    component_net_guid: u32,
) -> Result<NetObjectReference, String> {
    if game_state_net_guid < 2
        || game_state_net_guid & 1 != 0
        || component_net_guid < 2
        || component_net_guid & 1 != 0
        || game_state_net_guid == component_net_guid
    {
        return Err(
            "Round Handler and dynamic GameState require distinct nonzero even NetGUIDs".into(),
        );
    }
    let mut outer = NetObjectReference::mapped(game_state_net_guid);
    outer.flags = 2;
    let mut component = NetObjectReference::mapped(component_net_guid);
    component.flags = 3;
    component.outer = Some(Box::new(outer));
    component.path = "Round Handler".into();
    Ok(component)
}

pub fn encode_round_handler_component_exports(
    game_state_net_guid: u32,
    component_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    let reference = round_handler_component_export(game_state_net_guid, component_net_guid)?;
    encode_net_guid_exports(&[reference])
}

pub fn encode_broadcast_select_position_phase_start_content(
    component_net_guid: u32,
    phase: i32,
) -> Result<(Vec<u8>, usize), String> {
    if component_net_guid < 2 || component_net_guid & 1 != 0 {
        return Err("Round Handler requires a nonzero even NetGUID".into());
    }
    let (payload, payload_bit_count) = encode_broadcast_select_position_phase_start_command(phase)?;
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: false,
            object: ActorContentObject::Object {
                object: NetObjectReference::mapped(component_net_guid),
                class: None,
            },
            payload,
            payload_bit_count,
        },
        true,
        false,
    )
}

pub fn encode_broadcast_select_position_phase_start_rpc_bunch(
    game_state_net_guid: u32,
    component_net_guid: u32,
    channel_index: u32,
    reliable_sequence: u32,
    phase: i32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (exports, export_bits) =
        encode_round_handler_component_exports(game_state_net_guid, component_net_guid)?;
    let (content, content_bits) =
        encode_broadcast_select_position_phase_start_content(component_net_guid, phase)?;
    let (payload, payload_bit_count) = concatenate_bitstreams(&[
        (exports.as_slice(), export_bits),
        (content.as_slice(), content_bits),
    ])?;
    encode_unmapped_reliable_actor_bunch_on_channel_with_exports(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub const CONTROLLER_PLAYER_STATE_CACHE_HANDLE: u32 = 10;
pub const CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND: u32 = 18;
pub const OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX: u32 = 212;
pub const OP_PLAYER_STATE_SERIALIZE_INT_MAX: u32 = 97;

pub const CLIENT_HELLO_HANDLE: u32 = 95;
pub const CLIENT_SYNC_ID_HANDLE: u32 = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BuildConfig {
    Debug = 0,
    Development = 1,
    Test = 2,
    Shipping = 3,
    Editor = 4,
    Others = 5,
}

impl TryFrom<u8> for BuildConfig {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Debug),
            1 => Ok(Self::Development),
            2 => Ok(Self::Test),
            3 => Ok(Self::Shipping),
            4 => Ok(Self::Editor),
            5 => Ok(Self::Others),
            _ => Err(format!("unknown EBuildConfig value {value}")),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClientHelloParams {
    pub client_version: Option<String>,
    pub client_name: Option<String>,
    pub login_id: Option<String>,
    pub client_token: Option<i32>,
    pub is_anonymous_mode: Option<bool>,
    pub machine_id: Option<String>,
    pub in_current_build_config: Option<BuildConfig>,
    pub my_mmr: Option<i32>,
    pub my_rank_tier: Option<i32>,
    pub prev_season_tier: Option<i32>,
    pub community_level: Option<i32>,
    pub in_client_revision: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClientSyncIdParams {
    pub login_id: Option<String>,
    pub client_name: Option<String>,
}

fn write_client_rpc_string(writer: &mut BitWriter, value: &Option<String>) -> Result<(), String> {
    writer.write_bit(value.is_some());
    if let Some(value) = value {
        write_net_string(writer, value)?;
    }
    Ok(())
}

fn read_client_rpc_string(reader: &mut BitReader<'_>) -> Result<Option<String>, String> {
    if reader.read_bit()? {
        Ok(Some(read_net_string(reader)?))
    } else {
        Ok(None)
    }
}

fn write_client_rpc_int32(writer: &mut BitWriter, value: Option<i32>) {
    writer.write_bit(value.is_some());
    if let Some(value) = value {
        writer.write_bytes(&value.to_le_bytes());
    }
}

fn read_client_rpc_int32(reader: &mut BitReader<'_>) -> Result<Option<i32>, String> {
    if reader.read_bit()? {
        Ok(Some(i32::from_le_bytes(reader.read_array()?)))
    } else {
        Ok(None)
    }
}

fn write_client_rpc_build_config(writer: &mut BitWriter, value: Option<BuildConfig>) {
    writer.write_bit(value.is_some());
    if let Some(value) = value {
        let value = value as u8;
        for bit in 0..3 {
            writer.write_bit(value & (1 << bit) != 0);
        }
    }
}

fn read_client_rpc_build_config(reader: &mut BitReader<'_>) -> Result<Option<BuildConfig>, String> {
    if !reader.read_bit()? {
        return Ok(None);
    }
    let mut value = 0_u8;
    for bit in 0..3 {
        if reader.read_bit()? {
            value |= 1 << bit;
        }
    }
    Ok(Some(BuildConfig::try_from(value)?))
}

pub fn encode_client_hello_params(params: &ClientHelloParams) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_client_rpc_string(&mut writer, &params.client_version)?;
    write_client_rpc_string(&mut writer, &params.client_name)?;
    write_client_rpc_string(&mut writer, &params.login_id)?;
    write_client_rpc_int32(&mut writer, params.client_token);
    writer.write_bit(params.is_anonymous_mode.is_some());
    if let Some(value) = params.is_anonymous_mode {
        writer.write_bit(value);
    }
    write_client_rpc_string(&mut writer, &params.machine_id)?;
    write_client_rpc_build_config(&mut writer, params.in_current_build_config);
    write_client_rpc_int32(&mut writer, params.my_mmr);
    write_client_rpc_int32(&mut writer, params.my_rank_tier);
    write_client_rpc_int32(&mut writer, params.prev_season_tier);
    write_client_rpc_int32(&mut writer, params.community_level);
    write_client_rpc_string(&mut writer, &params.in_client_revision)?;
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_client_hello_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientHelloParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let client_version = read_client_rpc_string(&mut reader)?;
    let client_name = read_client_rpc_string(&mut reader)?;
    let login_id = read_client_rpc_string(&mut reader)?;
    let client_token = read_client_rpc_int32(&mut reader)?;
    let is_anonymous_mode = if reader.read_bit()? {
        Some(reader.read_bit()?)
    } else {
        None
    };
    let machine_id = read_client_rpc_string(&mut reader)?;
    let in_current_build_config = read_client_rpc_build_config(&mut reader)?;
    let my_mmr = read_client_rpc_int32(&mut reader)?;
    let my_rank_tier = read_client_rpc_int32(&mut reader)?;
    let prev_season_tier = read_client_rpc_int32(&mut reader)?;
    let community_level = read_client_rpc_int32(&mut reader)?;
    let in_client_revision = read_client_rpc_string(&mut reader)?;
    if reader.position != bit_count {
        return Err("ClientHello parameters have trailing bits".into());
    }
    Ok((
        ClientHelloParams {
            client_version,
            client_name,
            login_id,
            client_token,
            is_anonymous_mode,
            machine_id,
            in_current_build_config,
            my_mmr,
            my_rank_tier,
            prev_season_tier,
            community_level,
            in_client_revision,
        },
        reader.position,
    ))
}

pub fn encode_client_sync_id_params(
    params: &ClientSyncIdParams,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_client_rpc_string(&mut writer, &params.login_id)?;
    write_client_rpc_string(&mut writer, &params.client_name)?;
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_client_sync_id_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientSyncIdParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let login_id = read_client_rpc_string(&mut reader)?;
    let client_name = read_client_rpc_string(&mut reader)?;
    if reader.position != bit_count {
        return Err("ClientSyncID parameters have trailing bits".into());
    }
    Ok((
        ClientSyncIdParams {
            login_id,
            client_name,
        },
        reader.position,
    ))
}

fn encode_client_rpc_command<T>(
    params: &T,
    handle: u32,
    encode_params: fn(&T) -> Result<(Vec<u8>, usize), String>,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_params(params)?;
    encode_replication_command(&ReplicationCommand {
        handle,
        handle_max: OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

fn decode_client_rpc_command(
    data: &[u8],
    bit_count: usize,
    expected_handle: u32,
) -> Result<(ReplicationCommand, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_replication_command(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if consumed != bit_count {
        return Err("PlayerController RPC command has trailing bits".into());
    }
    if command.handle != expected_handle {
        return Err(format!(
            "PlayerController RPC handle {} does not match expected handle {expected_handle}",
            command.handle
        ));
    }
    Ok((command, consumed))
}

fn encode_client_rpc_content(
    payload: Vec<u8>,
    payload_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: false,
            object: ActorContentObject::Actor,
            payload,
            payload_bit_count,
        },
        false,
        false,
    )
}

pub fn encode_client_hello_command(params: &ClientHelloParams) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(params, CLIENT_HELLO_HANDLE, encode_client_hello_params)
}

pub fn decode_client_hello_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientHelloParams, usize), String> {
    let (command, consumed) = decode_client_rpc_command(data, bit_count, CLIENT_HELLO_HANDLE)?;
    let (params, parameter_bits) =
        decode_client_hello_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ClientHello command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_client_sync_id_command(
    params: &ClientSyncIdParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(params, CLIENT_SYNC_ID_HANDLE, encode_client_sync_id_params)
}

pub fn decode_client_sync_id_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientSyncIdParams, usize), String> {
    let (command, consumed) = decode_client_rpc_command(data, bit_count, CLIENT_SYNC_ID_HANDLE)?;
    let (params, parameter_bits) =
        decode_client_sync_id_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ClientSyncID command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_client_hello_content(params: &ClientHelloParams) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_client_hello_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_client_hello_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientHelloParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != CLIENT_HELLO_HANDLE {
        return Err("actor RPC content is not ClientHello".into());
    }
    let (params, parameter_bits) =
        decode_client_hello_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ClientHello content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_client_sync_id_content(
    params: &ClientSyncIdParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_client_sync_id_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_client_sync_id_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientSyncIdParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != CLIENT_SYNC_ID_HANDLE {
        return Err("actor RPC content is not ClientSyncID".into());
    }
    let (params, parameter_bits) =
        decode_client_sync_id_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ClientSyncID content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub const JOIN_BATTLE_HANDLE: u32 = 122;
pub const SELECT_HERO_HANDLE: u32 = 157;
pub const SELECT_HERO_SKIN_HANDLE: u32 = 158;
pub const SELECT_PLAYER_SPELL_HANDLE: u32 = 159;
pub const POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE: u32 = 132;
pub const CLIENT_RESTART_HANDLE: u32 = 40;
pub const SERVER_ACKNOWLEDGE_POSSESSION_HANDLE: u32 = 66;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JoinBattleParams {
    pub from_respawn: Option<bool>,
    pub in_reconnected: Option<bool>,
}

fn write_client_rpc_bool(writer: &mut BitWriter, value: Option<bool>) {
    writer.write_bit(value.is_some());
    if let Some(value) = value {
        writer.write_bit(value);
    }
}

fn read_client_rpc_bool(reader: &mut BitReader<'_>) -> Result<Option<bool>, String> {
    if reader.read_bit()? {
        Ok(Some(reader.read_bit()?))
    } else {
        Ok(None)
    }
}

pub fn encode_join_battle_params(params: &JoinBattleParams) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_client_rpc_bool(&mut writer, params.from_respawn);
    write_client_rpc_bool(&mut writer, params.in_reconnected);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_join_battle_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(JoinBattleParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let from_respawn = read_client_rpc_bool(&mut reader)?;
    let in_reconnected = read_client_rpc_bool(&mut reader)?;
    if reader.position != bit_count {
        return Err("JoinBattle parameters have trailing bits".into());
    }
    Ok((
        JoinBattleParams {
            from_respawn,
            in_reconnected,
        },
        reader.position,
    ))
}

pub fn encode_join_battle_command(params: &JoinBattleParams) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(params, JOIN_BATTLE_HANDLE, encode_join_battle_params)
}

pub fn decode_join_battle_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(JoinBattleParams, usize), String> {
    let (command, consumed) = decode_client_rpc_command(data, bit_count, JOIN_BATTLE_HANDLE)?;
    let (params, parameter_bits) =
        decode_join_battle_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("JoinBattle command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_join_battle_content(params: &JoinBattleParams) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_join_battle_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_join_battle_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(JoinBattleParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != JOIN_BATTLE_HANDLE {
        return Err("actor RPC content is not JoinBattle".into());
    }
    let (params, parameter_bits) =
        decode_join_battle_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("JoinBattle content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectPlayerSpellParams {
    pub slot: u8,
    pub spell_id: NetworkName,
    pub is_editor_tool: bool,
}

pub fn encode_select_player_spell_params(
    params: &SelectPlayerSpellParams,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[params.slot]);
    write_network_name(&mut writer, &params.spell_id)?;
    writer.write_bit(params.is_editor_tool);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_select_player_spell_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectPlayerSpellParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let slot = reader.read_byte()?;
    let spell_id = read_network_name(&mut reader)?;
    let is_editor_tool = reader.read_bit()?;
    if reader.position != bit_count {
        return Err("SelectPlayerSpell parameters have trailing bits".into());
    }
    Ok((
        SelectPlayerSpellParams {
            slot,
            spell_id,
            is_editor_tool,
        },
        reader.position,
    ))
}

pub fn encode_select_player_spell_client_command(
    params: &SelectPlayerSpellParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(
        params,
        SELECT_PLAYER_SPELL_HANDLE,
        encode_select_player_spell_params,
    )
}

pub fn decode_select_player_spell_client_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectPlayerSpellParams, usize), String> {
    let (command, consumed) =
        decode_client_rpc_command(data, bit_count, SELECT_PLAYER_SPELL_HANDLE)?;
    let (params, parameter_bits) =
        decode_select_player_spell_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SelectPlayerSpell client command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_select_player_spell_client_content(
    params: &SelectPlayerSpellParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_select_player_spell_client_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_select_player_spell_client_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectPlayerSpellParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != SELECT_PLAYER_SPELL_HANDLE {
        return Err("actor RPC content is not SelectPlayerSpell".into());
    }
    let (params, parameter_bits) =
        decode_select_player_spell_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SelectPlayerSpell client content parameters have trailing bits".into());
    }
    if consumed != bit_count {
        return Err("SelectPlayerSpell client content has trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_possess_to_my_character_internal_params() -> (Vec<u8>, usize) {
    (Vec::new(), 0)
}

pub fn decode_possess_to_my_character_internal_params(
    data: &[u8],
    bit_count: usize,
) -> Result<usize, String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    if bit_count != 0 {
        return Err("PossessToMyCharacter_Internal parameters must be empty".into());
    }
    Ok(0)
}

pub fn encode_possess_to_my_character_internal_command() -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_possess_to_my_character_internal_params();
    encode_replication_command(&ReplicationCommand {
        handle: POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE,
        handle_max: OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_possess_to_my_character_internal_command(
    data: &[u8],
    bit_count: usize,
) -> Result<usize, String> {
    let (command, consumed) =
        decode_client_rpc_command(data, bit_count, POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE)?;
    if command.payload_bit_count != 0 {
        return Err("PossessToMyCharacter_Internal command parameters must be empty".into());
    }
    Ok(consumed)
}

pub fn encode_possess_to_my_character_internal_content() -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_possess_to_my_character_internal_command()?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_possess_to_my_character_internal_content(
    data: &[u8],
    bit_count: usize,
) -> Result<usize, String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE {
        return Err("actor RPC content is not PossessToMyCharacter_Internal".into());
    }
    if command.payload_bit_count != 0 {
        return Err("PossessToMyCharacter_Internal content parameters must be empty".into());
    }
    Ok(consumed)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientRestartParams {
    pub new_pawn: Option<NetObjectReference>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerAcknowledgePossessionParams {
    pub pawn: Option<NetObjectReference>,
}

fn encode_client_rpc_object_params(
    pawn: &Option<NetObjectReference>,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    writer.write_bit(pawn.is_some());
    if let Some(pawn) = pawn {
        write_net_object_reference(&mut writer, pawn, false, 0)?;
    }
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

fn decode_client_rpc_object_params(
    data: &[u8],
    bit_count: usize,
    rpc_name: &str,
) -> Result<(Option<NetObjectReference>, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let pawn = if reader.read_bit()? {
        Some(read_net_object_reference(&mut reader, false, 0)?)
    } else {
        None
    };
    if reader.position != bit_count {
        return Err(format!("{rpc_name} parameters have trailing bits"));
    }
    Ok((pawn, reader.position))
}

pub fn encode_client_restart_params(
    params: &ClientRestartParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_object_params(&params.new_pawn)
}

pub fn decode_client_restart_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientRestartParams, usize), String> {
    let (new_pawn, consumed) = decode_client_rpc_object_params(data, bit_count, "ClientRestart")?;
    Ok((ClientRestartParams { new_pawn }, consumed))
}

pub fn encode_client_restart_command(
    params: &ClientRestartParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(params, CLIENT_RESTART_HANDLE, encode_client_restart_params)
}

pub fn decode_client_restart_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientRestartParams, usize), String> {
    let (command, consumed) = decode_client_rpc_command(data, bit_count, CLIENT_RESTART_HANDLE)?;
    let (params, parameter_bits) =
        decode_client_restart_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ClientRestart command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_client_restart_content(
    params: &ClientRestartParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_client_restart_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_client_restart_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(ClientRestartParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != CLIENT_RESTART_HANDLE {
        return Err("actor RPC content is not ClientRestart".into());
    }
    let (params, parameter_bits) =
        decode_client_restart_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ClientRestart content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_server_acknowledge_possession_params(
    params: &ServerAcknowledgePossessionParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_object_params(&params.pawn)
}

pub fn decode_server_acknowledge_possession_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(ServerAcknowledgePossessionParams, usize), String> {
    let (pawn, consumed) =
        decode_client_rpc_object_params(data, bit_count, "ServerAcknowledgePossession")?;
    Ok((ServerAcknowledgePossessionParams { pawn }, consumed))
}

pub fn encode_server_acknowledge_possession_command(
    params: &ServerAcknowledgePossessionParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(
        params,
        SERVER_ACKNOWLEDGE_POSSESSION_HANDLE,
        encode_server_acknowledge_possession_params,
    )
}

pub fn decode_server_acknowledge_possession_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(ServerAcknowledgePossessionParams, usize), String> {
    let (command, consumed) =
        decode_client_rpc_command(data, bit_count, SERVER_ACKNOWLEDGE_POSSESSION_HANDLE)?;
    let (params, parameter_bits) =
        decode_server_acknowledge_possession_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ServerAcknowledgePossession command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_server_acknowledge_possession_content(
    params: &ServerAcknowledgePossessionParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_server_acknowledge_possession_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_server_acknowledge_possession_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(ServerAcknowledgePossessionParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != SERVER_ACKNOWLEDGE_POSSESSION_HANDLE {
        return Err("actor RPC content is not ServerAcknowledgePossession".into());
    }
    let (params, parameter_bits) =
        decode_server_acknowledge_possession_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("ServerAcknowledgePossession content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub const HAD_SERVER_REVISION_CHECK_HANDLE: u32 = 113;
pub const OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX: u32 = 2;
pub const OP_SERVER_REVISION: &str = "80843";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UserRejoinedType {
    FirstJoined = 0,
    RejoinedButFirstClientHello = 1,
    Rejoined = 2,
}

impl TryFrom<u8> for UserRejoinedType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::FirstJoined),
            1 => Ok(Self::RejoinedButFirstClientHello),
            2 => Ok(Self::Rejoined),
            _ => Err(format!("unknown EUserRejoinedType value {value}")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GamePauseState {
    None = 0,
    Paused = 1,
    ResumeCountDown = 2,
}

impl TryFrom<u8> for GamePauseState {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::Paused),
            2 => Ok(Self::ResumeCountDown),
            _ => Err(format!("unknown EGamePauseState value {value}")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetText {
    Empty,
    FromString(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnitRespawnTimeInfo {
    pub unit_base: NetObjectReference,
    pub respawn_remain_time_second: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerInfoForRejoinedUser {
    pub player_state: NetObjectReference,
    pub hero_id: NetworkName,
    pub hero_skin_id: NetworkName,
    pub player_name: String,
    pub player_bot_name: NetText,
    pub spell_ids: Vec<NetworkName>,
}

impl Default for PlayerInfoForRejoinedUser {
    fn default() -> Self {
        Self {
            player_state: NetObjectReference::mapped(0),
            hero_id: NetworkName::Mapped(0),
            hero_skin_id: NetworkName::Mapped(0),
            player_name: String::new(),
            player_bot_name: NetText::Empty,
            spell_ids: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResponseClientHello {
    pub respawn_timers: Vec<UnitRespawnTimeInfo>,
    pub previous_player_infos: Vec<PlayerInfoForRejoinedUser>,
    pub aram_selectables: Vec<NetworkName>,
    pub rejoin_status: UserRejoinedType,
    pub game_pause_state: GamePauseState,
    pub pauser: NetObjectReference,
    pub paused_since: f32,
}

impl Default for ResponseClientHello {
    fn default() -> Self {
        Self {
            respawn_timers: Vec::new(),
            previous_player_infos: Vec::new(),
            aram_selectables: Vec::new(),
            rejoin_status: UserRejoinedType::FirstJoined,
            game_pause_state: GamePauseState::None,
            pauser: NetObjectReference::mapped(0),
            paused_since: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HadServerRevisionCheckParams {
    pub server_revision: Option<String>,
    pub server_round_status: Option<RoundStatus>,
    pub server_data: Option<ResponseClientHello>,
}

impl HadServerRevisionCheckParams {
    pub fn new_server(previous_player_infos: Vec<PlayerInfoForRejoinedUser>) -> Self {
        Self {
            server_revision: Some(OP_SERVER_REVISION.into()),
            server_round_status: None,
            server_data: Some(ResponseClientHello {
                previous_player_infos,
                ..ResponseClientHello::default()
            }),
        }
    }
}

fn write_response_array_len(writer: &mut BitWriter, length: usize) -> Result<(), String> {
    let count = u16::try_from(length)
        .map_err(|_| "ResponseClientHello array exceeds the native u16 count")?;
    writer.write_bytes(&count.to_le_bytes());
    Ok(())
}

fn read_response_array_len(
    reader: &mut BitReader<'_>,
    min_element_bits: usize,
) -> Result<usize, String> {
    let count = u16::from_le_bytes(reader.read_array()?) as usize;
    if count > (reader.bit_count - reader.position) / min_element_bits {
        return Err("ResponseClientHello array count exceeds the remaining bitstream".into());
    }
    Ok(count)
}

fn write_response_name(writer: &mut BitWriter, name: &NetworkName) -> Result<(), String> {
    write_network_name(writer, name)
}

fn read_response_name(reader: &mut BitReader<'_>) -> Result<NetworkName, String> {
    let name = read_network_name(reader)?;
    if matches!(name, NetworkName::Mapped(index) if index > 0x2be) {
        return Err("response FName is outside the native network-name range".into());
    }
    Ok(name)
}

fn write_net_text(writer: &mut BitWriter, text: &NetText) -> Result<(), String> {
    match text {
        NetText::Empty => {
            writer.write_bytes(&0_u32.to_le_bytes());
            writer.write_bytes(&[0xff]);
        }
        NetText::FromString(value) => {
            if value.is_empty() || value.contains('\0') {
                return Err("FText.FromString requires a nonempty value without NUL".into());
            }
            writer.write_bytes(&0x12_u32.to_le_bytes());
            writer.write_bytes(&[0]);
            write_net_string(writer, "")?;
            write_net_string(writer, "")?;
            write_net_string(writer, value)?;
        }
    }
    Ok(())
}

fn read_net_text(reader: &mut BitReader<'_>) -> Result<NetText, String> {
    let flags = u32::from_le_bytes(reader.read_array()?);
    let history = reader.read_byte()?;
    match (flags, history) {
        (0, 0xff) => Ok(NetText::Empty),
        (0x12, 0) => {
            if !read_net_string(reader)?.is_empty() || !read_net_string(reader)?.is_empty() {
                return Err("FText.FromString requires empty namespace and key".into());
            }
            let value = read_net_string(reader)?;
            if value.is_empty() {
                return Err("FText.FromString source string is empty".into());
            }
            Ok(NetText::FromString(value))
        }
        _ => Err("unsupported FText flags or history".into()),
    }
}

fn write_response_client_hello(
    writer: &mut BitWriter,
    data: &ResponseClientHello,
) -> Result<(), String> {
    write_response_array_len(writer, data.respawn_timers.len())?;
    for respawn in &data.respawn_timers {
        write_net_object_reference(writer, &respawn.unit_base, false, 0)?;
        writer.write_bytes(&respawn.respawn_remain_time_second.to_bits().to_le_bytes());
    }
    write_response_array_len(writer, data.previous_player_infos.len())?;
    for info in &data.previous_player_infos {
        write_net_object_reference(writer, &info.player_state, false, 0)?;
        write_response_name(writer, &info.hero_id)?;
        write_response_name(writer, &info.hero_skin_id)?;
        write_net_string(writer, &info.player_name)?;
        write_net_text(writer, &info.player_bot_name)?;
        write_response_array_len(writer, info.spell_ids.len())?;
        for spell_id in &info.spell_ids {
            write_response_name(writer, spell_id)?;
        }
    }
    write_response_array_len(writer, data.aram_selectables.len())?;
    for selectable in &data.aram_selectables {
        write_response_name(writer, selectable)?;
    }
    for bit in 0..2 {
        writer.write_bit(data.rejoin_status as u8 & (1 << bit) != 0);
    }
    for bit in 0..2 {
        writer.write_bit(data.game_pause_state as u8 & (1 << bit) != 0);
    }
    write_net_object_reference(writer, &data.pauser, false, 0)?;
    writer.write_bytes(&data.paused_since.to_bits().to_le_bytes());
    Ok(())
}

fn read_response_client_hello(reader: &mut BitReader<'_>) -> Result<ResponseClientHello, String> {
    let respawn_count = read_response_array_len(reader, 40)?;
    let mut respawn_timers = Vec::with_capacity(respawn_count);
    for _ in 0..respawn_count {
        respawn_timers.push(UnitRespawnTimeInfo {
            unit_base: read_net_object_reference(reader, false, 0)?,
            respawn_remain_time_second: f32::from_bits(u32::from_le_bytes(reader.read_array()?)),
        });
    }
    let previous_count = read_response_array_len(reader, 114)?;
    let mut previous_player_infos = Vec::with_capacity(previous_count);
    for _ in 0..previous_count {
        let player_state = read_net_object_reference(reader, false, 0)?;
        let hero_id = read_response_name(reader)?;
        let hero_skin_id = read_response_name(reader)?;
        let player_name = read_net_string(reader)?;
        let player_bot_name = read_net_text(reader)?;
        let spell_count = read_response_array_len(reader, 9)?;
        let mut spell_ids = Vec::with_capacity(spell_count);
        for _ in 0..spell_count {
            spell_ids.push(read_response_name(reader)?);
        }
        previous_player_infos.push(PlayerInfoForRejoinedUser {
            player_state,
            hero_id,
            hero_skin_id,
            player_name,
            player_bot_name,
            spell_ids,
        });
    }
    let aram_count = read_response_array_len(reader, 9)?;
    let mut aram_selectables = Vec::with_capacity(aram_count);
    for _ in 0..aram_count {
        aram_selectables.push(read_response_name(reader)?);
    }
    let mut rejoin_status = 0_u8;
    for bit in 0..2 {
        if reader.read_bit()? {
            rejoin_status |= 1 << bit;
        }
    }
    let mut game_pause_state = 0_u8;
    for bit in 0..2 {
        if reader.read_bit()? {
            game_pause_state |= 1 << bit;
        }
    }
    Ok(ResponseClientHello {
        respawn_timers,
        previous_player_infos,
        aram_selectables,
        rejoin_status: UserRejoinedType::try_from(rejoin_status)?,
        game_pause_state: GamePauseState::try_from(game_pause_state)?,
        pauser: read_net_object_reference(reader, false, 0)?,
        paused_since: f32::from_bits(u32::from_le_bytes(reader.read_array()?)),
    })
}

pub fn encode_response_client_hello(
    data: &ResponseClientHello,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_response_client_hello(&mut writer, data)?;
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_response_client_hello(
    data: &[u8],
    bit_count: usize,
) -> Result<(ResponseClientHello, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let response = read_response_client_hello(&mut reader)?;
    if reader.position != bit_count {
        return Err("ResponseClientHello has trailing bits".into());
    }
    Ok((response, reader.position))
}

fn write_optional_round_status(writer: &mut BitWriter, status: Option<RoundStatus>) {
    writer.write_bit(status.is_some());
    if let Some(status) = status {
        let value = status as u8;
        for bit in 0..7 {
            writer.write_bit(value & (1 << bit) != 0);
        }
    }
}

fn read_optional_round_status(reader: &mut BitReader<'_>) -> Result<Option<RoundStatus>, String> {
    if !reader.read_bit()? {
        return Ok(None);
    }
    let mut value = 0_u8;
    for bit in 0..7 {
        if reader.read_bit()? {
            value |= 1 << bit;
        }
    }
    Ok(Some(RoundStatus::try_from(value)?))
}

pub fn encode_had_server_revision_check_params(
    params: &HadServerRevisionCheckParams,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_client_rpc_string(&mut writer, &params.server_revision)?;
    write_optional_round_status(&mut writer, params.server_round_status);
    writer.write_bit(params.server_data.is_some());
    if let Some(data) = &params.server_data {
        write_response_client_hello(&mut writer, data)?;
    }
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_had_server_revision_check_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(HadServerRevisionCheckParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let server_revision = read_client_rpc_string(&mut reader)?;
    let server_round_status = read_optional_round_status(&mut reader)?;
    let server_data = if reader.read_bit()? {
        Some(read_response_client_hello(&mut reader)?)
    } else {
        None
    };
    if reader.position != bit_count {
        return Err("HadServerRevisionCheck parameters have trailing bits".into());
    }
    Ok((
        HadServerRevisionCheckParams {
            server_revision,
            server_round_status,
            server_data,
        },
        reader.position,
    ))
}

pub fn encode_had_server_revision_check_command(
    params: &HadServerRevisionCheckParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_command(
        params,
        HAD_SERVER_REVISION_CHECK_HANDLE,
        encode_had_server_revision_check_params,
    )
}

pub fn decode_had_server_revision_check_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(HadServerRevisionCheckParams, usize), String> {
    let (command, consumed) =
        decode_client_rpc_command(data, bit_count, HAD_SERVER_REVISION_CHECK_HANDLE)?;
    let (params, parameter_bits) =
        decode_had_server_revision_check_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("HadServerRevisionCheck command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_had_server_revision_check_content(
    params: &HadServerRevisionCheckParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_had_server_revision_check_command(params)?;
    encode_client_rpc_content(payload, payload_bit_count)
}

pub fn decode_had_server_revision_check_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(HadServerRevisionCheckParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX)?;
    if command.handle != HAD_SERVER_REVISION_CHECK_HANDLE {
        return Err("actor RPC content is not HadServerRevisionCheck".into());
    }
    let (params, parameter_bits) =
        decode_had_server_revision_check_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("HadServerRevisionCheck content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_had_server_revision_check_bunch(
    params: &HadServerRevisionCheckParams,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_had_server_revision_check_content(params)?;
    encode_unmapped_actor_bunch(
        &payload,
        payload_bit_count,
        OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX,
        reliable_sequence,
        max_packet_bytes,
        false,
        false,
    )
}

pub fn decode_had_server_revision_check_bunch(
    data: &[u8],
    bit_count: usize,
    max_packet_bytes: u32,
) -> Result<(HadServerRevisionCheckParams, u32), String> {
    if max_packet_bytes == 0 || max_packet_bytes > 0x400 {
        return Err("Unreal maximum packet size must be between 1 and 1024 bytes".into());
    }
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let bunch = decode_bunch(&mut reader, max_packet_bytes)?;
    if reader.position != bit_count {
        return Err("HadServerRevisionCheck bunch has trailing bits".into());
    }
    if bunch.channel_index != OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX
        || bunch.open
        || bunch.close
        || bunch.dormant
        || !bunch.reliable
        || bunch.has_exports
        || bunch.has_must_be_mapped_guids
        || bunch.control_name
            != Some(NetworkName::Unmapped {
                name: "Actor".into(),
                number: 0,
            })
    {
        return Err("bunch is not a mapped reliable HadServerRevisionCheck Actor bunch".into());
    }
    let (params, _) =
        decode_had_server_revision_check_content(&bunch.payload, bunch.payload_bit_count)?;
    Ok((params, bunch.reliable_sequence.unwrap()))
}

pub const PLAYER_ID_REP_LAYOUT_COMMAND: u32 = 24;
pub const PLAYER_UNIQUE_ID_REP_LAYOUT_COMMAND: u32 = 27;
pub const PLAYER_STATE_ACTOR_CHANNEL_INDEX: u32 = 5;
pub const SET_SELECTED_HERO_AND_HERO_SKIN_HANDLE: u32 = 90;
pub const SET_SELECTED_HERO_SKIN_HANDLE: u32 = 91;
pub const SET_SELECTED_HERO_HANDLE: u32 = 92;
pub const SELECT_PLAYER_SPELL_PLAYER_STATE_HANDLE: u32 = 79;
pub const SEND_SELECTED_SPELL_INFO_HANDLE: u32 = 80;

#[derive(Clone, Debug, PartialEq)]
pub struct SelectedHeroParams {
    pub hero_id: NetworkName,
    pub is_lock_in: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectedHeroSkinParams {
    pub skin_id: NetworkName,
}

pub fn encode_set_selected_hero_params(
    params: &SelectedHeroParams,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_network_name(&mut writer, &params.hero_id)?;
    writer.write_bit(params.is_lock_in);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_set_selected_hero_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedHeroParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let hero_id = read_network_name(&mut reader)?;
    let is_lock_in = reader.read_bit()?;
    if reader.position != bit_count {
        return Err("SetSelectedHero_S2AC parameters have trailing bits".into());
    }
    Ok((
        SelectedHeroParams {
            hero_id,
            is_lock_in,
        },
        reader.position,
    ))
}

pub fn encode_set_selected_hero_skin_params(
    params: &SelectedHeroSkinParams,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_network_name(&mut writer, &params.skin_id)?;
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_set_selected_hero_skin_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedHeroSkinParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let skin_id = read_network_name(&mut reader)?;
    if reader.position != bit_count {
        return Err("SetSelectedHeroSkin_S2AC parameters have trailing bits".into());
    }
    Ok((SelectedHeroSkinParams { skin_id }, reader.position))
}

fn decode_player_state_rpc_command(
    data: &[u8],
    bit_count: usize,
    expected_handle: u32,
) -> Result<(ReplicationCommand, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_replication_command(data, bit_count, OP_PLAYER_STATE_SERIALIZE_INT_MAX)?;
    if consumed != bit_count {
        return Err("PlayerState RPC command has trailing bits".into());
    }
    if command.handle != expected_handle {
        return Err(format!(
            "PlayerState RPC handle {} does not match expected handle {expected_handle}",
            command.handle
        ));
    }
    Ok((command, consumed))
}

pub fn encode_set_selected_hero_command(
    params: &SelectedHeroParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_set_selected_hero_params(params)?;
    encode_replication_command(&ReplicationCommand {
        handle: SET_SELECTED_HERO_HANDLE,
        handle_max: OP_PLAYER_STATE_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_set_selected_hero_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedHeroParams, usize), String> {
    let (command, consumed) =
        decode_player_state_rpc_command(data, bit_count, SET_SELECTED_HERO_HANDLE)?;
    let (params, parameter_bits) =
        decode_set_selected_hero_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SetSelectedHero_S2AC command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_set_selected_hero_skin_command(
    params: &SelectedHeroSkinParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_set_selected_hero_skin_params(params)?;
    encode_replication_command(&ReplicationCommand {
        handle: SET_SELECTED_HERO_SKIN_HANDLE,
        handle_max: OP_PLAYER_STATE_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_set_selected_hero_skin_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedHeroSkinParams, usize), String> {
    let (command, consumed) =
        decode_player_state_rpc_command(data, bit_count, SET_SELECTED_HERO_SKIN_HANDLE)?;
    let (params, parameter_bits) =
        decode_set_selected_hero_skin_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SetSelectedHeroSkin_S2AC command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

fn encode_player_state_rpc_content(
    payload: Vec<u8>,
    payload_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: false,
            object: ActorContentObject::Actor,
            payload,
            payload_bit_count,
        },
        false,
        false,
    )
}

pub const ON_POSSESS_TO_BATTLE_CHARACTER_HANDLE: u32 = 71;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnPossessToBattleCharacterParams {
    pub in_character: Option<NetObjectReference>,
}

pub fn encode_on_possess_to_battle_character_params(
    params: &OnPossessToBattleCharacterParams,
) -> Result<(Vec<u8>, usize), String> {
    encode_client_rpc_object_params(&params.in_character)
}

pub fn decode_on_possess_to_battle_character_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(OnPossessToBattleCharacterParams, usize), String> {
    let (in_character, consumed) =
        decode_client_rpc_object_params(data, bit_count, "OnPossessToBattleCharacter")?;
    Ok((OnPossessToBattleCharacterParams { in_character }, consumed))
}

pub fn encode_on_possess_to_battle_character_command(
    params: &OnPossessToBattleCharacterParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_on_possess_to_battle_character_params(params)?;
    encode_replication_command(&ReplicationCommand {
        handle: ON_POSSESS_TO_BATTLE_CHARACTER_HANDLE,
        handle_max: OP_PLAYER_STATE_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_on_possess_to_battle_character_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(OnPossessToBattleCharacterParams, usize), String> {
    let (command, consumed) =
        decode_player_state_rpc_command(data, bit_count, ON_POSSESS_TO_BATTLE_CHARACTER_HANDLE)?;
    let (params, parameter_bits) =
        decode_on_possess_to_battle_character_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("OnPossessToBattleCharacter command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_on_possess_to_battle_character_content(
    params: &OnPossessToBattleCharacterParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_on_possess_to_battle_character_command(params)?;
    encode_player_state_rpc_content(payload, payload_bit_count)
}

pub fn decode_on_possess_to_battle_character_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(OnPossessToBattleCharacterParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_STATE_SERIALIZE_INT_MAX)?;
    if command.handle != ON_POSSESS_TO_BATTLE_CHARACTER_HANDLE {
        return Err("actor RPC content is not OnPossessToBattleCharacter".into());
    }
    let (params, parameter_bits) =
        decode_on_possess_to_battle_character_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("OnPossessToBattleCharacter content parameters have trailing bits".into());
    }
    if consumed != bit_count {
        return Err("OnPossessToBattleCharacter content has trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_set_selected_hero_content(
    params: &SelectedHeroParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_set_selected_hero_command(params)?;
    encode_player_state_rpc_content(payload, payload_bit_count)
}

pub fn decode_set_selected_hero_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedHeroParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_STATE_SERIALIZE_INT_MAX)?;
    if command.handle != SET_SELECTED_HERO_HANDLE {
        return Err("actor RPC content is not SetSelectedHero_S2AC".into());
    }
    let (params, parameter_bits) =
        decode_set_selected_hero_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SetSelectedHero_S2AC content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_set_selected_hero_skin_content(
    params: &SelectedHeroSkinParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_set_selected_hero_skin_command(params)?;
    encode_player_state_rpc_content(payload, payload_bit_count)
}

pub fn decode_set_selected_hero_skin_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedHeroSkinParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_STATE_SERIALIZE_INT_MAX)?;
    if command.handle != SET_SELECTED_HERO_SKIN_HANDLE {
        return Err("actor RPC content is not SetSelectedHeroSkin_S2AC".into());
    }
    let (params, parameter_bits) =
        decode_set_selected_hero_skin_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SetSelectedHeroSkin_S2AC content parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_set_selected_hero_bunch(
    params: &SelectedHeroParams,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_set_selected_hero_bunch_on_channel(
        params,
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_set_selected_hero_bunch_on_channel(
    params: &SelectedHeroParams,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_set_selected_hero_content(params)?;
    encode_unmapped_reliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_set_selected_hero_skin_bunch(
    params: &SelectedHeroSkinParams,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_set_selected_hero_skin_bunch_on_channel(
        params,
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_set_selected_hero_skin_bunch_on_channel(
    params: &SelectedHeroSkinParams,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_set_selected_hero_skin_content(params)?;
    encode_unmapped_reliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_select_player_spell_player_state_command(
    params: &SelectPlayerSpellParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_select_player_spell_params(params)?;
    encode_replication_command(&ReplicationCommand {
        handle: SELECT_PLAYER_SPELL_PLAYER_STATE_HANDLE,
        handle_max: OP_PLAYER_STATE_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_select_player_spell_player_state_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectPlayerSpellParams, usize), String> {
    let (command, consumed) =
        decode_player_state_rpc_command(data, bit_count, SELECT_PLAYER_SPELL_PLAYER_STATE_HANDLE)?;
    let (params, parameter_bits) =
        decode_select_player_spell_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SelectPlayerSpell PlayerState command parameters have trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_select_player_spell_player_state_content(
    params: &SelectPlayerSpellParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_select_player_spell_player_state_command(params)?;
    encode_player_state_rpc_content(payload, payload_bit_count)
}

pub fn decode_select_player_spell_player_state_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectPlayerSpellParams, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_STATE_SERIALIZE_INT_MAX)?;
    if command.handle != SELECT_PLAYER_SPELL_PLAYER_STATE_HANDLE {
        return Err("actor RPC content is not PlayerState SelectPlayerSpell".into());
    }
    let (params, parameter_bits) =
        decode_select_player_spell_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SelectPlayerSpell PlayerState content parameters have trailing bits".into());
    }
    if consumed != bit_count {
        return Err("SelectPlayerSpell PlayerState content has trailing bits".into());
    }
    Ok((params, consumed))
}

pub fn encode_send_selected_spell_info_params(
    spell_ids: &[NetworkName],
) -> Result<(Vec<u8>, usize), String> {
    let count = u16::try_from(spell_ids.len())
        .map_err(|_| "SendSelectedSpellInfo array exceeds the native u16 count")?;
    let mut writer = BitWriter::default();
    writer.write_bytes(&count.to_le_bytes());
    for spell_id in spell_ids {
        write_network_name(&mut writer, spell_id)?;
    }
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_send_selected_spell_info_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetworkName>, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let count = u16::from_le_bytes(reader.read_array()?) as usize;
    if count > (bit_count - reader.position) / 9 {
        return Err("SendSelectedSpellInfo array exceeds its remaining bits".into());
    }
    let mut spell_ids = Vec::with_capacity(count);
    for _ in 0..count {
        spell_ids.push(read_network_name(&mut reader)?);
    }
    if reader.position != bit_count {
        return Err("SendSelectedSpellInfo parameters have trailing bits".into());
    }
    Ok((spell_ids, reader.position))
}

pub fn encode_send_selected_spell_info_command(
    spell_ids: &[NetworkName],
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_send_selected_spell_info_params(spell_ids)?;
    encode_replication_command(&ReplicationCommand {
        handle: SEND_SELECTED_SPELL_INFO_HANDLE,
        handle_max: OP_PLAYER_STATE_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_send_selected_spell_info_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetworkName>, usize), String> {
    let (command, consumed) =
        decode_player_state_rpc_command(data, bit_count, SEND_SELECTED_SPELL_INFO_HANDLE)?;
    let (spell_ids, parameter_bits) =
        decode_send_selected_spell_info_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SendSelectedSpellInfo command parameters have trailing bits".into());
    }
    Ok((spell_ids, consumed))
}

pub fn encode_send_selected_spell_info_content(
    spell_ids: &[NetworkName],
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_send_selected_spell_info_command(spell_ids)?;
    encode_player_state_rpc_content(payload, payload_bit_count)
}

pub fn decode_send_selected_spell_info_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetworkName>, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_actor_rpc_content(data, bit_count, OP_PLAYER_STATE_SERIALIZE_INT_MAX)?;
    if command.handle != SEND_SELECTED_SPELL_INFO_HANDLE {
        return Err("actor RPC content is not SendSelectedSpellInfo".into());
    }
    let (spell_ids, parameter_bits) =
        decode_send_selected_spell_info_params(&command.payload, command.payload_bit_count)?;
    if parameter_bits != command.payload_bit_count {
        return Err("SendSelectedSpellInfo content parameters have trailing bits".into());
    }
    if consumed != bit_count {
        return Err("SendSelectedSpellInfo content has trailing bits".into());
    }
    Ok((spell_ids, consumed))
}

pub fn encode_send_selected_spell_info_bunch(
    spell_ids: &[NetworkName],
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_send_selected_spell_info_bunch_on_channel(
        spell_ids,
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_send_selected_spell_info_bunch_on_channel(
    spell_ids: &[NetworkName],
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_send_selected_spell_info_content(spell_ids)?;
    encode_unmapped_reliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_select_player_spell_bunch(
    params: &SelectPlayerSpellParams,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_select_player_spell_bunch_on_channel(
        params,
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        reliable_sequence,
        max_packet_bytes,
    )
}

pub fn encode_select_player_spell_bunch_on_channel(
    params: &SelectPlayerSpellParams,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_select_player_spell_player_state_content(params)?;
    encode_unmapped_reliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerStateReplicationFields {
    pub player_id: Option<u32>,
    pub unique_id: Option<UniqueNetId>,
}

pub fn encode_player_state_fields_replayout(
    fields: &PlayerStateReplicationFields,
) -> Result<(Vec<u8>, usize), String> {
    if fields.player_id.is_none() && fields.unique_id.is_none() {
        return Err("PlayerState RepLayout payload requires at least one field".into());
    }
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    if let Some(player_id) = fields.player_id {
        write_packed_int(&mut writer, PLAYER_ID_REP_LAYOUT_COMMAND);
        writer.write_bytes(&player_id.to_le_bytes());
    }
    if let Some(unique_id) = &fields.unique_id {
        write_packed_int(&mut writer, PLAYER_UNIQUE_ID_REP_LAYOUT_COMMAND);
        write_unique_net_id(&mut writer, unique_id)?;
    }
    write_packed_int(&mut writer, 0);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_player_state_fields_replayout(
    data: &[u8],
    bit_count: usize,
) -> Result<(PlayerStateReplicationFields, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_bit()? {
        return Err("RepLayout debug marks are not supported".into());
    }
    let mut fields = PlayerStateReplicationFields::default();
    let mut previous_command = 0;
    loop {
        let command_start = reader.position;
        let command = read_packed_int(&mut reader)?;
        if reader.position - command_start != 8 {
            return Err("PlayerState RepLayout command is not canonically packed".into());
        }
        if command == 0 {
            break;
        }
        if command <= previous_command {
            return Err("PlayerState RepLayout commands are duplicated or out of order".into());
        }
        match command {
            PLAYER_ID_REP_LAYOUT_COMMAND => {
                fields.player_id = Some(u32::from_le_bytes(reader.read_array()?));
            }
            PLAYER_UNIQUE_ID_REP_LAYOUT_COMMAND => {
                fields.unique_id = Some(read_replicated_unique_net_id(&mut reader)?);
            }
            _ => return Err("unsupported PlayerState RepLayout command".into()),
        }
        previous_command = command;
    }
    if fields.player_id.is_none() && fields.unique_id.is_none() {
        return Err("PlayerState RepLayout payload has no fields".into());
    }
    if reader.position != bit_count {
        return Err("PlayerState RepLayout payload has trailing bits".into());
    }
    Ok((fields, reader.position))
}

pub fn encode_player_state_fields_content(
    fields: &PlayerStateReplicationFields,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_player_state_fields_replayout(fields)?;
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: true,
            object: ActorContentObject::Actor,
            payload,
            payload_bit_count,
        },
        false,
        false,
    )
}

pub fn decode_player_state_fields_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(PlayerStateReplicationFields, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (block, consumed) = decode_actor_content_block(data, bit_count, false, false)?;
    if consumed != bit_count {
        return Err("PlayerState actor content has trailing bits".into());
    }
    if !block.has_property_payload || block.object != ActorContentObject::Actor {
        return Err("content is not a PlayerState actor property payload".into());
    }
    let (fields, payload_consumed) =
        decode_player_state_fields_replayout(&block.payload, block.payload_bit_count)?;
    if payload_consumed != block.payload_bit_count {
        return Err("PlayerState actor content has trailing property bits".into());
    }
    Ok((fields, consumed))
}

pub fn encode_player_state_fields_bunch(
    fields: &PlayerStateReplicationFields,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_player_state_fields_bunch_on_channel(
        fields,
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        max_packet_bytes,
    )
}

pub fn encode_player_state_fields_bunch_on_channel(
    fields: &PlayerStateReplicationFields,
    channel_index: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_player_state_fields_content(fields)?;
    encode_unreliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        max_packet_bytes,
    )
}

fn validate_zero_bitstream_padding(data: &[u8], bit_count: usize) -> Result<(), String> {
    if bit_count > data.len() * 8 {
        return Err("bit count exceeds input length".into());
    }
    if (bit_count..data.len() * 8).any(|position| data[position / 8] & (1 << (position % 8)) != 0) {
        return Err("bitstream padding contains nonzero bits".into());
    }
    Ok(())
}

pub const ACTOR_OWNER_CACHE_HANDLE: u32 = 7;
pub const ACTOR_OWNER_REP_LAYOUT_COMMAND: u32 = 15;
pub const PAWN_PLAYER_STATE_REP_LAYOUT_COMMAND: u32 = 19;
pub const PAWN_CONTROLLER_REP_LAYOUT_COMMAND: u32 = 20;
pub const CONTROLLER_PAWN_REP_LAYOUT_COMMAND: u32 = 19;
pub const PLAYER_STATE_CONTROLLING_CHARACTER_REP_LAYOUT_COMMAND: u32 = 58;

fn encode_single_replayout_object_property(
    command: u32,
    object_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    if object_net_guid < 2 || object_net_guid & 1 != 0 {
        return Err("replicated object requires a nonzero even NetGUID".into());
    }
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    write_packed_int(&mut writer, command);
    write_net_object_reference(
        &mut writer,
        &NetObjectReference::mapped(object_net_guid),
        false,
        0,
    )?;
    write_packed_int(&mut writer, 0);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

fn decode_single_replayout_object_property(
    data: &[u8],
    bit_count: usize,
    command: u32,
) -> Result<(u32, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_bit()? {
        return Err("RepLayout debug marks are not supported".into());
    }
    if read_packed_int(&mut reader)? != command {
        return Err("RepLayout command does not match the expected object property".into());
    }
    let reference = read_net_object_reference(&mut reader, false, 0)?;
    if reference.net_guid < 2
        || reference.net_guid & 1 != 0
        || reference != NetObjectReference::mapped(reference.net_guid)
    {
        return Err("object property is not a mapped dynamic actor".into());
    }
    if read_packed_int(&mut reader)? != 0 {
        return Err("RepLayout object payload has extra commands".into());
    }
    if reader.position != bit_count {
        return Err("RepLayout object payload has trailing bits".into());
    }
    Ok((reference.net_guid, reader.position))
}

pub fn encode_controller_player_state_property(
    player_state_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_replayout_object_property(
        CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND,
        player_state_net_guid,
    )
}

pub fn decode_controller_player_state_property(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, usize), String> {
    decode_single_replayout_object_property(
        data,
        bit_count,
        CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND,
    )
}

pub fn encode_actor_owner_property(owner_net_guid: u32) -> Result<(Vec<u8>, usize), String> {
    encode_single_replayout_object_property(ACTOR_OWNER_REP_LAYOUT_COMMAND, owner_net_guid)
}

pub fn decode_actor_owner_property(data: &[u8], bit_count: usize) -> Result<(u32, usize), String> {
    decode_single_replayout_object_property(data, bit_count, ACTOR_OWNER_REP_LAYOUT_COMMAND)
}

fn encode_single_object_property_content(
    command: u32,
    object_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) =
        encode_single_replayout_object_property(command, object_net_guid)?;
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: true,
            object: ActorContentObject::Actor,
            payload,
            payload_bit_count,
        },
        false,
        false,
    )
}

fn decode_single_object_property_content(
    data: &[u8],
    bit_count: usize,
    command: u32,
) -> Result<(u32, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (block, consumed) = decode_actor_content_block(data, bit_count, false, false)?;
    if !block.has_property_payload || block.object != ActorContentObject::Actor {
        return Err("content is not an actor object-property payload".into());
    }
    let (object_net_guid, property_bits) =
        decode_single_replayout_object_property(&block.payload, block.payload_bit_count, command)?;
    if property_bits != block.payload_bit_count {
        return Err("actor object-property content has trailing bits".into());
    }
    if consumed != bit_count {
        return Err("actor object-property content has trailing bits".into());
    }
    Ok((object_net_guid, consumed))
}

pub fn encode_controller_player_state_content(
    player_state_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_content(
        CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND,
        player_state_net_guid,
    )
}

pub fn decode_controller_player_state_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, usize), String> {
    decode_single_object_property_content(
        data,
        bit_count,
        CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND,
    )
}

pub fn encode_actor_owner_content(owner_net_guid: u32) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_content(ACTOR_OWNER_REP_LAYOUT_COMMAND, owner_net_guid)
}

pub fn decode_actor_owner_content(data: &[u8], bit_count: usize) -> Result<(u32, usize), String> {
    decode_single_object_property_content(data, bit_count, ACTOR_OWNER_REP_LAYOUT_COMMAND)
}

pub fn encode_pawn_player_state_content(
    player_state_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_content(
        PAWN_PLAYER_STATE_REP_LAYOUT_COMMAND,
        player_state_net_guid,
    )
}

pub fn decode_pawn_player_state_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, usize), String> {
    decode_exact_object_property_content(data, bit_count, PAWN_PLAYER_STATE_REP_LAYOUT_COMMAND)
}

pub fn encode_pawn_controller_content(
    controller_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_content(PAWN_CONTROLLER_REP_LAYOUT_COMMAND, controller_net_guid)
}

pub fn decode_pawn_controller_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, usize), String> {
    decode_exact_object_property_content(data, bit_count, PAWN_CONTROLLER_REP_LAYOUT_COMMAND)
}

pub fn encode_controller_pawn_content(pawn_net_guid: u32) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_content(CONTROLLER_PAWN_REP_LAYOUT_COMMAND, pawn_net_guid)
}

pub fn decode_controller_pawn_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, usize), String> {
    decode_exact_object_property_content(data, bit_count, CONTROLLER_PAWN_REP_LAYOUT_COMMAND)
}

pub fn encode_player_state_controlling_character_content(
    pawn_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_content(
        PLAYER_STATE_CONTROLLING_CHARACTER_REP_LAYOUT_COMMAND,
        pawn_net_guid,
    )
}

pub fn decode_player_state_controlling_character_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, usize), String> {
    decode_exact_object_property_content(
        data,
        bit_count,
        PLAYER_STATE_CONTROLLING_CHARACTER_REP_LAYOUT_COMMAND,
    )
}

fn decode_exact_object_property_content(
    data: &[u8],
    bit_count: usize,
    command: u32,
) -> Result<(u32, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (object_net_guid, consumed) =
        decode_single_object_property_content(data, bit_count, command)?;
    if consumed != bit_count {
        return Err("actor object-property content has trailing bits".into());
    }
    Ok((object_net_guid, consumed))
}

fn encode_single_object_property_link_bunch(
    command: u32,
    object_net_guid: u32,
    channel_index: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) =
        encode_single_object_property_content(command, object_net_guid)?;
    encode_unreliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        max_packet_bytes,
    )
}

pub fn encode_controller_player_state_link_bunch(
    player_state_net_guid: u32,
    channel_index: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_link_bunch(
        CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND,
        player_state_net_guid,
        channel_index,
        max_packet_bytes,
    )
}

pub fn encode_actor_owner_link_bunch(
    owner_net_guid: u32,
    channel_index: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_single_object_property_link_bunch(
        ACTOR_OWNER_REP_LAYOUT_COMMAND,
        owner_net_guid,
        channel_index,
        max_packet_bytes,
    )
}

pub fn encode_existing_actor_open_payload(
    mappings: &[NetObjectReference],
    actor_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    if mappings.is_empty() {
        return Err("existing actor export payload requires mappings".into());
    }
    if actor_net_guid < 3 || actor_net_guid & 1 == 0 {
        return Err("existing actor must use an odd NetGUID greater than one".into());
    }
    let (exports, export_bits) = encode_net_guid_exports(mappings)?;
    let (actor, actor_bits) =
        encode_net_object_reference(&NetObjectReference::mapped(actor_net_guid), false)?;
    let mut writer = BitWriter::default();
    writer.write_bitstream(&exports, export_bits);
    writer.write_bitstream(&actor, actor_bits);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_existing_actor_open_payload(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetObjectReference>, NetObjectReference), String> {
    let (mappings, export_bits) = decode_net_guid_exports(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    reader.position = export_bits;
    let actor = read_net_object_reference(&mut reader, false, 0)?;
    if actor.net_guid < 3 || actor.net_guid & 1 == 0 || actor.flags != 0 {
        return Err("existing actor reference is invalid".into());
    }
    if reader.position != bit_count {
        return Err("existing actor payload has trailing bits".into());
    }
    Ok((mappings, actor))
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicActorSpawn {
    pub actor_net_guid: u32,
    pub level_net_guid: u32,
    pub actor_class_net_guid: u32,
}

pub const DYNAMIC_ACTOR_ENGINE_NET_VERSION: u32 = 17;
pub const DYNAMIC_ACTOR_VECTOR_PRECISION: u32 = 17;
pub const DYNAMIC_ACTOR_VECTOR_BIAS: i32 = 262_144;
pub const DYNAMIC_ACTOR_VECTOR_MAX: u32 = 524_288;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActorSpawnVector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl ActorSpawnVector {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActorSpawnRotator {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
}

impl ActorSpawnRotator {
    pub const fn new(pitch: f32, yaw: f32, roll: f32) -> Self {
        Self { pitch, yaw, roll }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorSpawnVectorEncoding {
    Quantized,
    RawFloat,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorSpawnVectorValue {
    pub value: ActorSpawnVector,
    pub encoding: ActorSpawnVectorEncoding,
}

impl ActorSpawnVectorValue {
    pub const fn new(value: ActorSpawnVector, encoding: ActorSpawnVectorEncoding) -> Self {
        Self { value, encoding }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DynamicActorSpawnTransform {
    pub location: Option<ActorSpawnVectorValue>,
    pub rotation: Option<ActorSpawnRotator>,
    pub scale: Option<ActorSpawnVectorValue>,
    pub velocity: Option<ActorSpawnVectorValue>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicActorSpawnWithTransform {
    pub actor_net_guid: u32,
    pub level_net_guid: u32,
    pub actor_class_net_guid: u32,
    pub transform: DynamicActorSpawnTransform,
}

pub fn encode_mapped_dynamic_actor_open_payload(
    actor_net_guid: u32,
    level_net_guid: u32,
    actor_class_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    if actor_net_guid < 2 || actor_net_guid & 1 != 0 {
        return Err("dynamic actor must use a nonzero even NetGUID".into());
    }
    if level_net_guid == 0 || actor_class_net_guid == 0 {
        return Err("dynamic actor level and class NetGUIDs are required".into());
    }
    Ok(encode_actor_spawn_payload_without_transforms(
        actor_net_guid,
        level_net_guid,
        actor_class_net_guid,
    ))
}

pub fn encode_dynamic_actor_open_payload(
    mappings: &[NetObjectReference],
    actor_net_guid: u32,
    level_net_guid: u32,
    actor_class_net_guid: u32,
) -> Result<(Vec<u8>, usize), String> {
    encode_dynamic_actor_open_payload_with_transform(
        mappings,
        actor_net_guid,
        level_net_guid,
        actor_class_net_guid,
        &DynamicActorSpawnTransform::default(),
    )
}

pub fn encode_dynamic_actor_open_payload_with_transform(
    mappings: &[NetObjectReference],
    actor_net_guid: u32,
    level_net_guid: u32,
    actor_class_net_guid: u32,
    transform: &DynamicActorSpawnTransform,
) -> Result<(Vec<u8>, usize), String> {
    if mappings.is_empty() {
        return Err("dynamic actor export payload requires mappings".into());
    }
    if actor_net_guid < 2 || actor_net_guid & 1 != 0 {
        return Err("dynamic actor must use a nonzero even NetGUID".into());
    }
    if level_net_guid == 0 || actor_class_net_guid == 0 {
        return Err("dynamic actor level and class NetGUIDs are required".into());
    }
    let (exports, export_bits) = encode_net_guid_exports(mappings)?;
    let mut writer = BitWriter::default();
    writer.write_bitstream(&exports, export_bits);
    write_packed_int(&mut writer, actor_net_guid);
    write_packed_int(&mut writer, level_net_guid);
    write_packed_int(&mut writer, actor_class_net_guid);
    write_actor_spawn_vector(&mut writer, transform.location)?;
    write_actor_spawn_rotation(&mut writer, transform.rotation)?;
    write_actor_spawn_vector(&mut writer, transform.scale)?;
    write_actor_spawn_vector(&mut writer, transform.velocity)?;
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn decode_dynamic_actor_open_payload(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetObjectReference>, DynamicActorSpawn), String> {
    let (mappings, export_bits) = decode_net_guid_exports(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    reader.position = export_bits;
    let actor = read_net_object_reference(&mut reader, false, 0)?;
    let level = read_net_object_reference(&mut reader, false, 0)?;
    let class = read_net_object_reference(&mut reader, false, 0)?;
    if reader.read_bit()? || reader.read_bit()? || reader.read_bit()? || reader.read_bit()? {
        return Err("dynamic actor transforms are not supported".into());
    }
    if actor.net_guid < 2
        || actor.net_guid & 1 != 0
        || actor.flags != 0
        || level.net_guid == 0
        || level.flags != 0
        || class.net_guid == 0
        || class.flags != 0
    {
        return Err("dynamic actor references are invalid".into());
    }
    if reader.position != bit_count {
        return Err("dynamic actor payload has trailing bits".into());
    }
    Ok((
        mappings,
        DynamicActorSpawn {
            actor_net_guid: actor.net_guid,
            level_net_guid: level.net_guid,
            actor_class_net_guid: class.net_guid,
        },
    ))
}

pub fn decode_dynamic_actor_open_payload_with_transform(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetObjectReference>, DynamicActorSpawnWithTransform), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (mappings, export_bits) = decode_net_guid_exports(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    reader.position = export_bits;
    let actor = read_net_object_reference(&mut reader, false, 0)?;
    let level = read_net_object_reference(&mut reader, false, 0)?;
    let class = read_net_object_reference(&mut reader, false, 0)?;
    if actor.net_guid < 2
        || actor.net_guid & 1 != 0
        || actor.flags != 0
        || level.net_guid == 0
        || level.flags != 0
        || class.net_guid == 0
        || class.flags != 0
    {
        return Err("dynamic actor references are invalid".into());
    }
    let transform = DynamicActorSpawnTransform {
        location: read_actor_spawn_vector(&mut reader)?,
        rotation: read_actor_spawn_rotation(&mut reader)?,
        scale: read_actor_spawn_vector(&mut reader)?,
        velocity: read_actor_spawn_vector(&mut reader)?,
    };
    if reader.position != bit_count {
        return Err("dynamic actor payload has trailing bits".into());
    }
    Ok((
        mappings,
        DynamicActorSpawnWithTransform {
            actor_net_guid: actor.net_guid,
            level_net_guid: level.net_guid,
            actor_class_net_guid: class.net_guid,
            transform,
        },
    ))
}

fn write_actor_spawn_vector(
    writer: &mut BitWriter,
    vector: Option<ActorSpawnVectorValue>,
) -> Result<(), String> {
    let Some(vector) = vector else {
        writer.write_bit(false);
        return Ok(());
    };
    writer.write_bit(true);
    match vector.encoding {
        ActorSpawnVectorEncoding::Quantized => {
            writer.write_bit(true);
            write_bounded_int(writer, DYNAMIC_ACTOR_VECTOR_PRECISION, 24);
            for component in [vector.value.x, vector.value.y, vector.value.z] {
                if !component.is_finite() {
                    return Err("dynamic actor quantized vector requires finite components".into());
                }
                let rounded = round_actor_spawn_float(component * 10.0);
                let shifted = i64::from(rounded) + i64::from(DYNAMIC_ACTOR_VECTOR_BIAS);
                if shifted < 0 || shifted >= i64::from(DYNAMIC_ACTOR_VECTOR_MAX) {
                    return Err(
                        "dynamic actor quantized vector component exceeds precision 17".into(),
                    );
                }
                write_bounded_int(writer, shifted as u32, DYNAMIC_ACTOR_VECTOR_MAX);
            }
        }
        ActorSpawnVectorEncoding::RawFloat => {
            writer.write_bit(false);
            for component in [vector.value.x, vector.value.y, vector.value.z] {
                writer.write_bytes(&component.to_bits().to_le_bytes());
            }
        }
    }
    Ok(())
}

fn read_actor_spawn_vector(
    reader: &mut BitReader<'_>,
) -> Result<Option<ActorSpawnVectorValue>, String> {
    if !reader.read_bit()? {
        return Ok(None);
    }
    let encoding = if reader.read_bit()? {
        ActorSpawnVectorEncoding::Quantized
    } else {
        ActorSpawnVectorEncoding::RawFloat
    };
    let value = match encoding {
        ActorSpawnVectorEncoding::Quantized => {
            let precision = read_bounded_int_from(reader, 24)?;
            if precision != DYNAMIC_ACTOR_VECTOR_PRECISION {
                return Err("dynamic actor vector precision is not 17".into());
            }
            let mut components = [0.0_f32; 3];
            for component in &mut components {
                let encoded = read_bounded_int_from(reader, DYNAMIC_ACTOR_VECTOR_MAX)?;
                *component = (encoded as i32 - DYNAMIC_ACTOR_VECTOR_BIAS) as f32 * 0.1;
            }
            ActorSpawnVector::new(components[0], components[1], components[2])
        }
        ActorSpawnVectorEncoding::RawFloat => ActorSpawnVector::new(
            f32::from_bits(u32::from_le_bytes(reader.read_array()?)),
            f32::from_bits(u32::from_le_bytes(reader.read_array()?)),
            f32::from_bits(u32::from_le_bytes(reader.read_array()?)),
        ),
    };
    Ok(Some(ActorSpawnVectorValue { value, encoding }))
}

fn write_actor_spawn_rotation(
    writer: &mut BitWriter,
    rotation: Option<ActorSpawnRotator>,
) -> Result<(), String> {
    let Some(rotation) = rotation else {
        writer.write_bit(false);
        return Ok(());
    };
    writer.write_bit(true);
    for component in [rotation.pitch, rotation.yaw, rotation.roll] {
        let compressed = compress_actor_spawn_axis(component)?;
        writer.write_bit(compressed != 0);
        if compressed != 0 {
            writer.write_bytes(&compressed.to_le_bytes());
        }
    }
    Ok(())
}

fn read_actor_spawn_rotation(
    reader: &mut BitReader<'_>,
) -> Result<Option<ActorSpawnRotator>, String> {
    if !reader.read_bit()? {
        return Ok(None);
    }
    let mut components = [0.0_f32; 3];
    for component in &mut components {
        if reader.read_bit()? {
            let compressed = u16::from_le_bytes(reader.read_array()?);
            *component = f32::from(compressed) * (360.0 / 65536.0);
        }
    }
    Ok(Some(ActorSpawnRotator::new(
        components[0],
        components[1],
        components[2],
    )))
}

fn compress_actor_spawn_axis(value: f32) -> Result<u16, String> {
    if !value.is_finite() {
        return Err("dynamic actor rotation requires finite components".into());
    }
    let scaled = value * (65536.0 / 360.0);
    if scaled <= i32::MIN as f32 || scaled >= i32::MAX as f32 {
        return Err("dynamic actor rotation component exceeds its compressor".into());
    }
    Ok(round_actor_spawn_float(scaled) as u16)
}

fn round_actor_spawn_float(value: f32) -> i32 {
    ((value + value + 0.5).round_ties_even() as i32) >> 1
}

pub fn concatenate_bitstreams(parts: &[(&[u8], usize)]) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    for &(data, bit_count) in parts {
        if bit_count > data.len() * 8 {
            return Err("bitstream part exceeds its input".into());
        }
        writer.write_bitstream(data, bit_count);
    }
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

fn write_net_object_reference(
    writer: &mut BitWriter,
    reference: &NetObjectReference,
    exporting: bool,
    depth: u8,
) -> Result<(), String> {
    if depth > 16 {
        return Err("NetGUID reference nesting exceeds 16 levels".into());
    }
    if reference.flags & !7 != 0 {
        return Err("NetGUID reference contains unsupported flags".into());
    }
    let has_path = reference.flags & 1 != 0;
    if reference.net_guid == 0 && reference.flags != 0 {
        return Err("null NetGUID reference contains export flags".into());
    }
    if has_path {
        if reference.outer.is_none() {
            return Err("NetGUID path flag requires an outer reference".into());
        }
        if reference.network_checksum.is_some() != (reference.flags & 4 != 0) {
            return Err("NetGUID checksum does not match its flags".into());
        }
    } else if reference.outer.is_some()
        || !reference.path.is_empty()
        || reference.network_checksum.is_some()
    {
        return Err("NetGUID export fields require the path flag".into());
    }
    if reference.net_guid == 1 && !has_path {
        return Err("NetGUID 1 requires an object path".into());
    }
    if !exporting && reference.net_guid != 1 && reference.flags != 0 {
        return Err("mapped NetGUID reference contains export fields".into());
    }

    write_packed_int(writer, reference.net_guid);
    if reference.net_guid == 0 {
        return Ok(());
    }
    if reference.net_guid == 1 || exporting {
        writer.write_bytes(&[reference.flags]);
    }
    if has_path {
        write_net_object_reference(
            writer,
            reference.outer.as_deref().unwrap(),
            exporting,
            depth + 1,
        )?;
        write_net_string(writer, &reference.path)?;
        if let Some(checksum) = reference.network_checksum {
            writer.write_bytes(&checksum.to_le_bytes());
        }
    }
    Ok(())
}

fn read_net_object_reference(
    reader: &mut BitReader<'_>,
    exporting: bool,
    depth: u8,
) -> Result<NetObjectReference, String> {
    if depth > 16 {
        return Err("NetGUID reference nesting exceeds 16 levels".into());
    }
    let net_guid = read_packed_int(reader)?;
    if net_guid == 0 {
        return Ok(NetObjectReference::mapped(0));
    }
    let flags = if net_guid == 1 || exporting {
        reader.read_byte()?
    } else {
        0
    };
    if flags & !7 != 0 {
        return Err("NetGUID reference contains unsupported flags".into());
    }
    let mut reference = NetObjectReference::mapped(net_guid);
    reference.flags = flags;
    if flags & 1 != 0 {
        reference.outer = Some(Box::new(read_net_object_reference(
            reader,
            exporting,
            depth + 1,
        )?));
        reference.path = read_net_string(reader)?;
        if flags & 4 != 0 {
            reference.network_checksum = Some(u32::from_le_bytes(reader.read_array()?));
        }
    }
    Ok(reference)
}

fn encode_control_bunch(
    payload: &[u8],
    payload_bit_count: usize,
    control_name_index: Option<u32>,
    control_name_number: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
    open: bool,
) -> Result<(Vec<u8>, usize), String> {
    if payload_bit_count > payload.len() * 8 {
        return Err("control payload bit count exceeds its input".into());
    }
    if control_name_index.is_some_and(|index| index > 0x19a) {
        return Err("control name is outside the hardcoded network-name range".into());
    }
    if reliable_sequence >= 0x400 {
        return Err("reliable channel sequence exceeds ten bits".into());
    }
    if max_packet_bytes == 0 || max_packet_bytes > 0x400 {
        return Err("Unreal maximum packet size must be between 1 and 1024 bytes".into());
    }
    let max_payload_bits = max_packet_bytes as usize * 8;
    if payload_bit_count >= max_payload_bits {
        return Err("control payload exceeds the packet bit limit".into());
    }

    let mut writer = BitWriter::default();
    if open {
        writer.write_bit(true);
        writer.write_bit(true);
        writer.write_bit(false);
    } else {
        writer.write_bit(false);
    }
    writer.write_bit(false);
    writer.write_bit(true);
    write_packed_int(&mut writer, 0);
    writer.write_bit(false);
    writer.write_bit(false);
    writer.write_bit(false);
    write_bounded_int(&mut writer, reliable_sequence, 0x400);
    if let Some(index) = control_name_index {
        writer.write_bit(true);
        write_packed_int(&mut writer, index);
    } else {
        writer.write_bit(false);
        write_net_string(&mut writer, "Control")?;
        writer.write_bytes(&control_name_number.to_le_bytes());
    }
    write_bounded_int(
        &mut writer,
        payload_bit_count as u32,
        max_payload_bits as u32,
    );
    writer.write_bitstream(payload, payload_bit_count);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn encode_first_identity_packet(
    packet_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
    timestamp: u32,
    bunch: &[u8],
    bunch_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    if bunch_bit_count > bunch.len() * 8 {
        return Err("bunch bit count exceeds its input".into());
    }
    let header = encode_packet_header(packet_sequence, ack_sequence, history)?;
    let mut writer = BitWriter::default();
    writer.write_bitstream(&header, header.len() * 8);
    writer.write_bit(true);
    if timestamp >= 0x400 {
        return Err("first-packet timestamp exceeds ten bits".into());
    }
    write_bounded_int(&mut writer, timestamp, 0x400);
    writer.write_bit(false);
    writer.write_bitstream(bunch, bunch_bit_count);
    writer.write_bit(true);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

pub fn encode_connected_identity_packet(
    packet_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
    bunch: &[u8],
    bunch_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    if bunch_bit_count > bunch.len() * 8 {
        return Err("bunch bit count exceeds its input".into());
    }
    let header = encode_packet_header(packet_sequence, ack_sequence, history)?;
    let mut writer = BitWriter::default();
    writer.write_bitstream(&header, header.len() * 8);
    writer.write_bit(false);
    writer.write_bitstream(bunch, bunch_bit_count);
    writer.write_bit(true);
    let bit_count = writer.bit_count;
    Ok((writer.into_bytes(), bit_count))
}

#[derive(Clone, Debug, PartialEq)]
pub enum NetworkName {
    Mapped(u32),
    Unmapped { name: String, number: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecodedBunch {
    pub channel_index: u32,
    pub open: bool,
    pub close: bool,
    pub close_reason: Option<u32>,
    pub dormant: bool,
    pub reliable: bool,
    pub has_exports: bool,
    pub has_must_be_mapped_guids: bool,
    pub reliable_sequence: Option<u32>,
    pub control_name: Option<NetworkName>,
    pub payload: Vec<u8>,
    pub payload_bit_count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdentityPacket {
    pub header: PacketHeader,
    pub first_packet: bool,
    pub timestamp: Option<u32>,
    pub jitter: bool,
    pub lag: Option<u8>,
    pub bunches: Vec<DecodedBunch>,
}

pub fn decode_identity_packet(
    data: &[u8],
    max_packet_bytes: u32,
) -> Result<IdentityPacket, String> {
    decode_identity_packet_with_lag(data, max_packet_bytes, false)
}

pub fn decode_identity_packet_with_lag(
    data: &[u8],
    max_packet_bytes: u32,
    lag_enabled: bool,
) -> Result<IdentityPacket, String> {
    if max_packet_bytes == 0 || max_packet_bytes > 0x400 {
        return Err("Unreal maximum packet size must be between 1 and 1024 bytes".into());
    }
    let data_bit_count = datagram_bit_count(data)? - 1;
    let (header, header_bits) = decode_packet_header(data, data_bit_count)?;
    let mut reader = BitReader::new(data, data_bit_count);
    reader.position = header_bits;
    let first_packet = reader.read_bit()?;
    let (timestamp, jitter, lag) = if first_packet {
        let timestamp = read_bounded_int_from(&mut reader, 0x400)?;
        let jitter = reader.read_bit()?;
        let lag = if jitter && lag_enabled {
            Some(reader.read_byte()?)
        } else {
            None
        };
        (Some(timestamp), jitter, lag)
    } else {
        (None, false, None)
    };
    let mut bunches = Vec::new();
    while reader.position < data_bit_count {
        bunches.push(decode_bunch(&mut reader, max_packet_bytes)?);
    }
    Ok(IdentityPacket {
        header,
        first_packet,
        timestamp,
        jitter,
        lag,
        bunches,
    })
}

pub fn decode_oodle_identity_packet(
    data: &[u8],
    max_packet_bytes: u32,
) -> Result<IdentityPacket, String> {
    decode_oodle_identity_packet_with_lag(data, max_packet_bytes, false)
}

pub fn decode_oodle_identity_packet_with_lag(
    data: &[u8],
    max_packet_bytes: u32,
    lag_enabled: bool,
) -> Result<IdentityPacket, String> {
    let identity = decode_oodle_uncompressed_packet(data, 0)?;
    decode_identity_packet_with_lag(&identity, max_packet_bytes, lag_enabled)
}

pub fn decode_oodle_uncompressed_packet(
    data: &[u8],
    header_bits: usize,
) -> Result<Vec<u8>, String> {
    let wire_bit_count = datagram_bit_count(data)?;
    if wire_bit_count < header_bits + 3 {
        return Err("Oodle packet has no body after its header".into());
    }
    if data[header_bits / 8] & (1 << (header_bits % 8)) != 0 {
        return Err("compressed Oodle packets are not supported".into());
    }
    let identity_bit_count = wire_bit_count - 2;
    let mut identity = vec![0_u8; identity_bit_count.div_ceil(8)];
    for position in 0..header_bits {
        copy_bit(data, position, &mut identity, position);
    }
    for position in header_bits..identity_bit_count {
        copy_bit(data, position + 1, &mut identity, position);
    }
    Ok(identity)
}

pub fn encode_oodle_uncompressed_packet(
    identity: &[u8],
    header_bits: usize,
) -> Result<Vec<u8>, String> {
    let identity_bit_count = datagram_bit_count(identity)?;
    if header_bits >= identity_bit_count {
        return Err("identity packet has no body after its header".into());
    }
    let wire_bit_count = identity_bit_count + 2;
    let mut wire = vec![0_u8; wire_bit_count.div_ceil(8)];
    for position in 0..header_bits {
        copy_bit(identity, position, &mut wire, position);
    }
    for position in header_bits..identity_bit_count {
        copy_bit(identity, position, &mut wire, position + 1);
    }
    wire[(wire_bit_count - 1) / 8] |= 1 << ((wire_bit_count - 1) % 8);
    Ok(wire)
}

fn copy_bit(
    source: &[u8],
    source_position: usize,
    destination: &mut [u8],
    destination_position: usize,
) {
    if source[source_position / 8] & (1 << (source_position % 8)) != 0 {
        destination[destination_position / 8] |= 1 << (destination_position % 8);
    }
}

fn decode_bunch(reader: &mut BitReader<'_>, max_packet_bytes: u32) -> Result<DecodedBunch, String> {
    let open_close = reader.read_bit()?;
    let mut open = false;
    let mut close = false;
    let mut close_reason = None;
    if open_close {
        open = reader.read_bit()?;
        close = reader.read_bit()?;
        if close {
            close_reason = Some(read_bounded_int_from(reader, 0xf)?);
        }
    }
    let dormant = reader.read_bit()?;
    let reliable = reader.read_bit()?;
    let channel_index = read_packed_int(reader)?;
    let has_exports = reader.read_bit()?;
    let has_must_be_mapped_guids = reader.read_bit()?;
    if has_must_be_mapped_guids {
        return Err("mapped GUID bunch data is not supported".into());
    }
    if reader.read_bit()? {
        return Err("partial bunch decoding is not supported".into());
    }
    let reliable_sequence = if reliable {
        Some(read_bounded_int_from(reader, 0x400)?)
    } else {
        None
    };
    let control_name = if reliable || open {
        Some(if reader.read_bit()? {
            NetworkName::Mapped(read_packed_int(reader)?)
        } else {
            let name = read_net_string(reader)?;
            let number = u32::from_le_bytes(reader.read_array()?);
            NetworkName::Unmapped { name, number }
        })
    } else {
        None
    };
    let payload_bit_count = read_bounded_int_from(reader, max_packet_bytes * 8)? as usize;
    let payload = reader.read_bitstream(payload_bit_count)?;
    Ok(DecodedBunch {
        channel_index,
        open,
        close,
        close_reason,
        dormant,
        reliable,
        has_exports,
        has_must_be_mapped_guids,
        reliable_sequence,
        control_name,
        payload,
        payload_bit_count,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum UniqueNetIdData {
    Invalid,
    Text(String),
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct UniqueNetId {
    pub flags: u8,
    pub custom_type: Option<String>,
    pub data: UniqueNetIdData,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Login {
    pub first: String,
    pub second: String,
    pub unique_id: UniqueNetId,
    pub fourth: String,
}

pub fn encode_login(login: &Login) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[5]);
    write_net_string(&mut writer, &login.first)?;
    write_net_string(&mut writer, &login.second)?;
    write_unique_net_id(&mut writer, &login.unique_id)?;
    write_net_string(&mut writer, &login.fourth)?;
    Ok(writer.into_bytes())
}

pub fn decode_login(data: &[u8], bit_count: usize) -> Result<(Login, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 5 {
        return Err("control message is not Login".into());
    }
    let first = read_net_string(&mut reader)?;
    let second = read_net_string(&mut reader)?;
    let unique_id = read_unique_net_id(&mut reader)?;
    let fourth = read_net_string(&mut reader)?;
    Ok((
        Login {
            first,
            second,
            unique_id,
            fourth,
        },
        reader.position,
    ))
}

pub fn url_option<'a>(url: &'a str, key: &str) -> Option<&'a str> {
    let options = url.strip_prefix('?')?;
    for option in options.split('?') {
        let (name, value) = option.split_once('=').unwrap_or((option, ""));
        if name.eq_ignore_ascii_case(key) {
            return Some(value);
        }
    }
    None
}

fn write_unique_net_id(writer: &mut BitWriter, unique_id: &UniqueNetId) -> Result<(), String> {
    let custom_type = unique_id.flags >> 3 == 31;
    if custom_type != unique_id.custom_type.is_some() {
        return Err("unique network ID custom type does not match its flags".into());
    }
    match &unique_id.data {
        UniqueNetIdData::Invalid if unique_id.flags != 3 || custom_type => {
            return Err("invalid unique network ID must use flags 03".into());
        }
        UniqueNetIdData::Text(_) if unique_id.flags & 3 != 0 => {
            return Err("text unique network ID requires flags with low bits 00".into());
        }
        UniqueNetIdData::Bytes(bytes) if unique_id.flags & 3 != 1 || bytes.len() > 255 => {
            return Err("byte unique network ID requires low bits 01 and at most 255 bytes".into());
        }
        _ => {}
    }
    writer.write_bytes(&[unique_id.flags]);
    if custom_type {
        write_net_string(writer, unique_id.custom_type.as_deref().unwrap())?;
    }
    match &unique_id.data {
        UniqueNetIdData::Invalid => {}
        UniqueNetIdData::Text(value) => write_net_string(writer, value)?,
        UniqueNetIdData::Bytes(bytes) => {
            writer.write_bytes(&[bytes.len() as u8]);
            writer.write_bytes(bytes);
        }
    }
    Ok(())
}

fn read_unique_net_id(reader: &mut BitReader<'_>) -> Result<UniqueNetId, String> {
    let flags = reader.read_byte()?;
    if flags == 3 {
        return Ok(UniqueNetId {
            flags,
            custom_type: None,
            data: UniqueNetIdData::Invalid,
        });
    }
    if flags & 2 != 0 {
        return Err("unsupported unique network ID flag combination".into());
    }
    let custom_type = if flags >> 3 == 31 {
        Some(read_net_string(reader)?)
    } else {
        None
    };
    let data = if flags & 1 == 0 {
        UniqueNetIdData::Text(read_net_string(reader)?)
    } else {
        let length = usize::from(reader.read_byte()?);
        UniqueNetIdData::Bytes(reader.read_vec(length)?)
    };
    Ok(UniqueNetId {
        flags,
        custom_type,
        data,
    })
}

fn read_replicated_unique_net_id(reader: &mut BitReader<'_>) -> Result<UniqueNetId, String> {
    let flags = reader.read_byte()?;
    if flags == 3 {
        return Ok(UniqueNetId {
            flags,
            custom_type: None,
            data: UniqueNetIdData::Invalid,
        });
    }
    if (flags & 3) >= 2 {
        return Err("replicated unique network ID has invalid low flag bits".into());
    }
    let custom_type = if flags >> 3 == 31 {
        Some(read_net_string(reader)?)
    } else {
        None
    };
    let data = if flags & 1 == 0 {
        UniqueNetIdData::Text(read_net_string(reader)?)
    } else {
        let length = usize::from(reader.read_byte()?);
        UniqueNetIdData::Bytes(reader.read_vec(length)?)
    };
    Ok(UniqueNetId {
        flags,
        custom_type,
        data,
    })
}

pub fn encode_join() -> Vec<u8> {
    vec![9]
}

pub fn decode_join(data: &[u8], bit_count: usize) -> Result<usize, String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 9 {
        return Err("control message is not Join".into());
    }
    Ok(reader.position)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Welcome {
    pub map_name: String,
    pub game_name: String,
    pub options: String,
}

pub fn encode_challenge(challenge: &str) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[3]);
    write_net_string(&mut writer, challenge)?;
    Ok(writer.into_bytes())
}

pub fn decode_challenge(data: &[u8], bit_count: usize) -> Result<(String, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 3 {
        return Err("control message is not Challenge".into());
    }
    let challenge = read_net_string(&mut reader)?;
    Ok((challenge, reader.position))
}

pub fn encode_failure(reason: &str) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[6]);
    write_net_string(&mut writer, reason)?;
    Ok(writer.into_bytes())
}

pub fn decode_failure(data: &[u8], bit_count: usize) -> Result<(String, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 6 {
        return Err("control message is not Failure".into());
    }
    let reason = read_net_string(&mut reader)?;
    Ok((reason, reader.position))
}

pub fn encode_welcome(welcome: &Welcome) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[1]);
    write_net_string(&mut writer, &welcome.options)?;
    write_net_string(&mut writer, &welcome.map_name)?;
    write_net_string(&mut writer, &welcome.game_name)?;
    Ok(writer.into_bytes())
}

pub fn decode_welcome(data: &[u8], bit_count: usize) -> Result<(Welcome, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 1 {
        return Err("control message is not Welcome".into());
    }
    let options = read_net_string(&mut reader)?;
    let map_name = read_net_string(&mut reader)?;
    let game_name = read_net_string(&mut reader)?;
    Ok((
        Welcome {
            map_name,
            game_name,
            options,
        },
        reader.position,
    ))
}

pub fn encode_checker_control(message: &str) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[0x1c]);
    write_net_string(&mut writer, message)?;
    Ok(writer.into_bytes())
}

pub fn decode_checker_control(data: &[u8], bit_count: usize) -> Result<(String, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 0x1c {
        return Err("control message is not an Overprime connection-checker message".into());
    }
    let message = read_net_string(&mut reader)?;
    Ok((message, reader.position))
}

pub fn encode_netspeed(netspeed: u32) -> Vec<u8> {
    let mut bytes = vec![4];
    bytes.extend_from_slice(&netspeed.to_le_bytes());
    bytes
}

pub fn decode_netspeed(data: &[u8], bit_count: usize) -> Result<(u32, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 4 {
        return Err("control message is not Netspeed".into());
    }
    let netspeed = u32::from_le_bytes(reader.read_array()?);
    Ok((netspeed, reader.position))
}

pub fn effective_netspeed(received: u32, configured_max: i32) -> u32 {
    let received = received as i32;
    if received < 1800 {
        1800
    } else {
        received.min(configured_max) as u32
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hello {
    pub network_version: u32,
    pub encryption_token: String,
}

pub fn encode_hello(network_version: u32, encryption_token: &str) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    writer.write_bytes(&[0, 1]);
    writer.write_bytes(&network_version.to_le_bytes());
    write_net_string(&mut writer, encryption_token)?;
    Ok(writer.into_bytes())
}

pub fn decode_hello(data: &[u8], bit_count: usize) -> Result<(Hello, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_byte()? != 0 {
        return Err("control message is not Hello".into());
    }
    if reader.read_byte()? != 1 {
        return Err("Hello is not little-endian".into());
    }
    let network_version = u32::from_le_bytes(reader.read_array()?);
    let encryption_token = read_net_string(&mut reader)?;
    Ok((
        Hello {
            network_version,
            encryption_token,
        },
        reader.position,
    ))
}

pub fn encode_net_string(value: &str) -> Result<Vec<u8>, String> {
    let mut writer = BitWriter::default();
    write_net_string(&mut writer, value)?;
    Ok(writer.into_bytes())
}

pub fn decode_net_string(data: &[u8], bit_count: usize) -> Result<(String, usize), String> {
    let mut reader = BitReader::new(data, bit_count);
    let value = read_net_string(&mut reader)?;
    Ok((value, reader.position))
}

fn write_net_string(writer: &mut BitWriter, value: &str) -> Result<(), String> {
    if value.is_empty() {
        writer.write_bytes(&0_i32.to_le_bytes());
        return Ok(());
    }
    let units: Vec<u16> = value.encode_utf16().collect();
    let count = i32::try_from(units.len() + 1)
        .map_err(|_| "Unreal string exceeds the signed 32-bit length limit")?;
    if units.iter().all(|&unit| unit <= 0x7f) {
        writer.write_bytes(&count.to_le_bytes());
        for unit in units {
            writer.write_bytes(&[unit as u8]);
        }
        writer.write_bytes(&[0]);
    } else {
        writer.write_bytes(&(-count).to_le_bytes());
        for unit in units {
            writer.write_bytes(&unit.to_le_bytes());
        }
        writer.write_bytes(&0_u16.to_le_bytes());
    }
    Ok(())
}

fn read_net_string(reader: &mut BitReader<'_>) -> Result<String, String> {
    let count = i32::from_le_bytes(reader.read_array()?);
    if count == 0 {
        return Ok(String::new());
    }
    let wide = count < 0;
    let length = count.unsigned_abs() as usize;
    if wide {
        let mut bytes = reader.read_vec(
            length
                .checked_mul(2)
                .ok_or("Unreal string length overflow")?,
        )?;
        if bytes.len() < 2 {
            return Err("invalid empty wide Unreal string".into());
        }
        let last = bytes.len() - 2;
        bytes[last] = 0;
        bytes[last + 1] = 0;
        let mut units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        if let Some(end) = units.iter().position(|&unit| unit == 0 || unit == 0xffff) {
            units.truncate(end);
        }
        Ok(String::from_utf16_lossy(&units))
    } else {
        let mut bytes = reader.read_vec(length)?;
        if bytes.is_empty() {
            return Err("invalid empty Unreal string".into());
        }
        *bytes.last_mut().unwrap() = 0;
        if let Some(end) = bytes.iter().position(|&byte| byte == 0) {
            bytes.truncate(end);
        }
        String::from_utf8(bytes).map_err(|error| format!("invalid Unreal ASCII string: {error}"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatelessHandshake {
    pub has_restarted_handshake: bool,
    pub challenge_id: bool,
    pub timestamp: f64,
    pub cookie: [u8; 20],
    pub restart_cookie: Option<[u8; 20]>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatelessPacket {
    Handshake(StatelessHandshake),
    Restart(bool),
}

pub fn datagram_bit_count(data: &[u8]) -> Result<usize, String> {
    let Some(&last) = data.last() else {
        return Err("empty Unreal datagram".into());
    };
    if last == 0 {
        return Err("Unreal datagram has no terminator bit".into());
    }
    let final_bit = (u8::BITS - 1 - last.leading_zeros()) as usize;
    Ok((data.len() - 1) * 8 + final_bit + 1)
}

pub fn decode_stateless_datagram(data: &[u8]) -> Result<Option<StatelessPacket>, String> {
    let bit_count = datagram_bit_count(data)?;
    decode_stateless_packet(data, bit_count)
}

pub fn decode_stateless_packet(
    data: &[u8],
    bit_count: usize,
) -> Result<Option<StatelessPacket>, String> {
    if bit_count > data.len() * 8 {
        return Err("stateless bit count exceeds input length".into());
    }
    if bit_count < 2 {
        return Ok(None);
    }
    let mut reader = BitReader::new(data, bit_count);
    if !reader.read_bit()? {
        return Ok(None);
    }
    let terminator_position = bit_count - 1;
    let terminator = data[terminator_position / 8] & (1 << (terminator_position % 8)) != 0;
    if !terminator {
        return Err("stateless packet has no terminator bit".into());
    }
    match bit_count - 2 {
        1 => Ok(Some(StatelessPacket::Restart(reader.read_bit()?))),
        payload_bits @ (226 | 386) => {
            let has_restarted_handshake = reader.read_bit()?;
            let challenge_id = reader.read_bit()?;
            let timestamp = f64::from_le_bytes(reader.read_array()?);
            let cookie = reader.read_array()?;
            let restart_cookie = if payload_bits == 386 {
                Some(reader.read_array()?)
            } else {
                None
            };
            Ok(Some(StatelessPacket::Handshake(StatelessHandshake {
                has_restarted_handshake,
                challenge_id,
                timestamp,
                cookie,
                restart_cookie,
            })))
        }
        _ => Ok(None),
    }
}

pub fn encode_stateless_packet(packet: &StatelessPacket) -> Vec<u8> {
    let mut writer = BitWriter::default();
    writer.write_bit(true);
    match packet {
        StatelessPacket::Restart(value) => writer.write_bit(*value),
        StatelessPacket::Handshake(handshake) => {
            writer.write_bit(handshake.has_restarted_handshake);
            writer.write_bit(handshake.challenge_id);
            writer.write_bytes(&handshake.timestamp.to_le_bytes());
            writer.write_bytes(&handshake.cookie);
            if let Some(cookie) = &handshake.restart_cookie {
                writer.write_bytes(cookie);
            }
        }
    }
    writer.write_bit(true);
    writer.into_bytes()
}

pub fn local_connectionless_reply(data: &[u8]) -> Result<Option<Vec<u8>>, String> {
    match decode_stateless_datagram(data)? {
        Some(StatelessPacket::Handshake(packet))
            if !packet.has_restarted_handshake
                && !packet.challenge_id
                && packet.timestamp == 0.0
                && packet.cookie == [0; 20]
                && packet.restart_cookie.is_none() => {}
        _ => return Ok(None),
    }
    Ok(Some(encode_stateless_packet(&StatelessPacket::Handshake(
        StatelessHandshake {
            has_restarted_handshake: false,
            challenge_id: true,
            timestamp: -1.0,
            cookie: [0; 20],
            restart_cookie: None,
        },
    ))))
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    bit_count: usize,
}

impl BitWriter {
    fn write_bit(&mut self, value: bool) {
        if self.bit_count % 8 == 0 {
            self.bytes.push(0);
        }
        if value {
            self.bytes[self.bit_count / 8] |= 1 << (self.bit_count % 8);
        }
        self.bit_count += 1;
    }

    fn write_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            for bit in 0..8 {
                self.write_bit(byte & (1 << bit) != 0);
            }
        }
    }

    fn write_bitstream(&mut self, data: &[u8], bit_count: usize) {
        for position in 0..bit_count {
            self.write_bit(data[position / 8] & (1 << (position % 8)) != 0);
        }
    }

    fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    bit_count: usize,
    position: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], bit_count: usize) -> Self {
        Self {
            data,
            bit_count,
            position: 0,
        }
    }

    fn read_bit(&mut self) -> Result<bool, String> {
        if self.position >= self.bit_count || self.position >= self.data.len() * 8 {
            return Err("unexpected end of Unreal bitstream".into());
        }
        let value = self.data[self.position / 8] & (1 << (self.position % 8)) != 0;
        self.position += 1;
        Ok(value)
    }

    fn read_byte(&mut self) -> Result<u8, String> {
        let mut value = 0_u8;
        for bit in 0..8 {
            if self.read_bit()? {
                value |= 1 << bit;
            }
        }
        Ok(value)
    }

    fn read_array<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let mut bytes = [0_u8; N];
        for byte in &mut bytes {
            *byte = self.read_byte()?;
        }
        Ok(bytes)
    }

    fn read_bitstream(&mut self, bit_count: usize) -> Result<Vec<u8>, String> {
        if bit_count > self.bit_count - self.position
            || bit_count > self.data.len() * 8 - self.position
        {
            return Err("Unreal bitstream exceeds remaining input".into());
        }
        let mut bytes = vec![0_u8; bit_count / 8 + usize::from(bit_count % 8 != 0)];
        for position in 0..bit_count {
            if self.read_bit()? {
                bytes[position / 8] |= 1 << (position % 8);
            }
        }
        Ok(bytes)
    }

    fn read_vec(&mut self, length: usize) -> Result<Vec<u8>, String> {
        let bits = length.checked_mul(8).ok_or("Unreal byte count overflow")?;
        if bits > self.bit_count - self.position {
            return Err("Unreal string exceeds remaining bitstream".into());
        }
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(self.read_byte()?);
        }
        Ok(bytes)
    }
}
