pub const SYNC_DRAFT_STATE_HANDLE: u32 = 21;
pub const ROUND_HANDLER_RPC_HANDLE_MAX: u32 = 27;
pub const DRAFT_STATE_ARRAY_MAX: usize = u16::MAX as usize;
pub const DRAFT_STATE_INFO_NATIVE_SIZE: usize = 0x50;
pub const DRAFT_STATE_PLAYER_SET_INFO_NATIVE_SIZE: usize = 0x10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DraftStatePlayerSetInfo {
    pub players: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DraftStateInfo {
    pub is_set: bool,
    pub current_order: Vec<u32>,
    pub order_set: Vec<DraftStatePlayerSetInfo>,
    pub draft_step: u8,
    pub is_preparing: bool,
    pub start_team: u8,
    pub captured_t1_order: Vec<u32>,
    pub captured_t2_order: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncDraftStateParams {
    pub in_new_draft_state: DraftStateInfo,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncDraftStateContent {
    pub component_net_guid: u32,
    pub params: SyncDraftStateParams,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftRosterEntry {
    pub player_state: u32,
    pub team: u8,
}

pub fn initial_vs_ai_draft_state_from_roster(
    roster: &[DraftRosterEntry],
) -> Result<DraftStateInfo, String> {
    let team1 = roster
        .iter()
        .filter(|entry| entry.team == 1)
        .map(|entry| entry.player_state)
        .collect::<Vec<_>>();
    let team2 = roster
        .iter()
        .filter(|entry| entry.team == 2)
        .map(|entry| entry.player_state)
        .collect::<Vec<_>>();
    initial_vs_ai_draft_state(&team1, &team2)
}

pub fn initial_vs_ai_draft_state(team1: &[u32], team2: &[u32]) -> Result<DraftStateInfo, String> {
    if team1.len() > DRAFT_STATE_ARRAY_MAX || team2.len() > DRAFT_STATE_ARRAY_MAX {
        return Err("VS_AI draft roster exceeds the native array limit".into());
    }
    for &player_state in team1.iter().chain(team2) {
        validate_dynamic_actor_net_guid(player_state, "DraftState PlayerState")?;
    }
    let mut captured_t1 = team1.to_vec();
    let mut captured_t2 = team2.to_vec();
    let mut order_set = Vec::with_capacity(6);
    for (count, team) in [(1_usize, 1_u8), (2, 2), (2, 1), (2, 2), (2, 1), (1, 2)] {
        let captured = if team == 1 {
            &mut captured_t1
        } else {
            &mut captured_t2
        };
        let take = count.min(captured.len());
        let players = captured.drain(..take).collect();
        order_set.push(DraftStatePlayerSetInfo { players });
    }
    Ok(DraftStateInfo {
        is_set: true,
        current_order: Vec::new(),
        order_set,
        draft_step: 0,
        is_preparing: false,
        start_team: 1,
        captured_t1_order: captured_t1,
        captured_t2_order: captured_t2,
    })
}

pub fn encode_draft_state_info(state: &DraftStateInfo) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    write_draft_state_info(&mut writer, state)?;
    Ok(writer.finish())
}

pub fn decode_draft_state_info(
    data: &[u8],
    bit_count: usize,
) -> Result<(DraftStateInfo, usize), String> {
    validate_bitstream(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let state = read_draft_state_info(&mut reader)?;
    require_consumed(&reader, "DraftStateInfo")?;
    let (encoded, encoded_bits) = encode_draft_state_info(&state)?;
    require_exact_reencode(data, bit_count, &encoded, encoded_bits, "DraftStateInfo")?;
    Ok((state, reader.position))
}

pub fn encode_sync_draft_state_params(
    params: &SyncDraftStateParams,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    writer.write_bit(true);
    write_draft_state_info(&mut writer, &params.in_new_draft_state)?;
    Ok(writer.finish())
}

pub fn decode_sync_draft_state_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(SyncDraftStateParams, usize), String> {
    validate_bitstream(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    if !reader.read_bit()? {
        return Err("SyncDraftState InNewDraftState presence bit is absent".into());
    }
    let params = SyncDraftStateParams {
        in_new_draft_state: read_draft_state_info(&mut reader)?,
    };
    require_consumed(&reader, "SyncDraftState parameters")?;
    let (encoded, encoded_bits) = encode_sync_draft_state_params(&params)?;
    require_exact_reencode(
        data,
        bit_count,
        &encoded,
        encoded_bits,
        "SyncDraftState parameters",
    )?;
    Ok((params, reader.position))
}

pub fn encode_sync_draft_state_command(
    params: &SyncDraftStateParams,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_sync_draft_state_params(params)?;
    let payload_bit_count = u32::try_from(payload_bit_count)
        .map_err(|_| "SyncDraftState parameter bit count exceeds u32")?;
    let mut writer = BitWriter::default();
    write_bounded_int(
        &mut writer,
        SYNC_DRAFT_STATE_HANDLE,
        ROUND_HANDLER_RPC_HANDLE_MAX,
    )?;
    writer.write_packed(payload_bit_count);
    writer.write_bitstream(&payload, payload_bit_count as usize);
    Ok(writer.finish())
}

pub fn decode_sync_draft_state_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(SyncDraftStateParams, usize), String> {
    validate_bitstream(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    let handle = read_bounded_int(&mut reader, ROUND_HANDLER_RPC_HANDLE_MAX)?;
    if handle != SYNC_DRAFT_STATE_HANDLE {
        return Err(format!(
            "Round Handler RPC handle {handle} does not match SyncDraftState handle {SYNC_DRAFT_STATE_HANDLE}"
        ));
    }
    let payload_bit_count = reader.read_packed()? as usize;
    let payload = reader.read_bitstream(payload_bit_count)?;
    require_consumed(&reader, "SyncDraftState command")?;
    let (params, consumed) = decode_sync_draft_state_params(&payload, payload_bit_count)?;
    if consumed != payload_bit_count {
        return Err("SyncDraftState command parameters were not fully consumed".into());
    }
    let (encoded, encoded_bits) = encode_sync_draft_state_command(&params)?;
    require_exact_reencode(
        data,
        bit_count,
        &encoded,
        encoded_bits,
        "SyncDraftState command",
    )?;
    Ok((params, reader.position))
}

pub fn encode_sync_draft_state_content(
    content: &SyncDraftStateContent,
) -> Result<(Vec<u8>, usize), String> {
    validate_dynamic_actor_net_guid(content.component_net_guid, "Round Handler component")?;
    let (command, command_bit_count) = encode_sync_draft_state_command(&content.params)?;
    let command_bit_count = u32::try_from(command_bit_count)
        .map_err(|_| "SyncDraftState command bit count exceeds u32")?;
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    writer.write_bit(false);
    writer.write_packed(content.component_net_guid);
    writer.write_bit(true);
    writer.write_packed(command_bit_count);
    writer.write_bitstream(&command, command_bit_count as usize);
    Ok(writer.finish())
}

pub fn decode_sync_draft_state_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(SyncDraftStateContent, usize), String> {
    validate_bitstream(data, bit_count)?;
    let mut reader = BitReader::new(data, bit_count);
    if reader.read_bit()? {
        return Err("SyncDraftState content has a property payload".into());
    }
    if reader.read_bit()? {
        return Err("SyncDraftState content targets an actor instead of Round Handler".into());
    }
    let component_net_guid = reader.read_packed()?;
    validate_dynamic_actor_net_guid(component_net_guid, "Round Handler component")?;
    if !reader.read_bit()? {
        return Err("SyncDraftState content does not use the stable component form".into());
    }
    let command_bit_count = reader.read_packed()? as usize;
    let command = reader.read_bitstream(command_bit_count)?;
    require_consumed(&reader, "SyncDraftState content")?;
    let (params, consumed) = decode_sync_draft_state_command(&command, command_bit_count)?;
    if consumed != command_bit_count {
        return Err("SyncDraftState content command was not fully consumed".into());
    }
    let content = SyncDraftStateContent {
        component_net_guid,
        params,
    };
    let (encoded, encoded_bits) = encode_sync_draft_state_content(&content)?;
    require_exact_reencode(
        data,
        bit_count,
        &encoded,
        encoded_bits,
        "SyncDraftState content",
    )?;
    Ok((content, reader.position))
}

fn write_draft_state_info(writer: &mut BitWriter, state: &DraftStateInfo) -> Result<(), String> {
    writer.write_bit(state.is_set);
    write_player_array(writer, &state.current_order, "Current_Order")?;
    write_array_len(writer, state.order_set.len(), "Order_Set")?;
    for set in &state.order_set {
        write_player_array(writer, &set.players, "Order_Set.Players")?;
    }
    writer.write_u8(state.draft_step);
    writer.write_bit(state.is_preparing);
    writer.write_u8(state.start_team);
    write_player_array(writer, &state.captured_t1_order, "Captured_T1_Order")?;
    write_player_array(writer, &state.captured_t2_order, "Captured_T2_Order")?;
    Ok(())
}

fn read_draft_state_info(reader: &mut BitReader<'_>) -> Result<DraftStateInfo, String> {
    let is_set = reader.read_bit()?;
    let current_order = read_player_array(reader, "Current_Order")?;
    let order_set_len = read_array_len(reader, 16, "Order_Set")?;
    let mut order_set = Vec::with_capacity(order_set_len);
    for _ in 0..order_set_len {
        order_set.push(DraftStatePlayerSetInfo {
            players: read_player_array(reader, "Order_Set.Players")?,
        });
    }
    Ok(DraftStateInfo {
        is_set,
        current_order,
        order_set,
        draft_step: reader.read_u8()?,
        is_preparing: reader.read_bit()?,
        start_team: reader.read_u8()?,
        captured_t1_order: read_player_array(reader, "Captured_T1_Order")?,
        captured_t2_order: read_player_array(reader, "Captured_T2_Order")?,
    })
}

fn write_player_array(writer: &mut BitWriter, values: &[u32], name: &str) -> Result<(), String> {
    write_array_len(writer, values.len(), name)?;
    for &net_guid in values {
        validate_dynamic_actor_net_guid(net_guid, "PlayerState")?;
        writer.write_packed(net_guid);
    }
    Ok(())
}

fn read_player_array(reader: &mut BitReader<'_>, name: &str) -> Result<Vec<u32>, String> {
    let count = read_array_len(reader, 8, name)?;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let net_guid = reader.read_packed()?;
        validate_dynamic_actor_net_guid(net_guid, "PlayerState")?;
        values.push(net_guid);
    }
    Ok(values)
}

fn write_array_len(writer: &mut BitWriter, len: usize, name: &str) -> Result<(), String> {
    let count = u16::try_from(len).map_err(|_| format!("{name} exceeds the native u16 count"))?;
    writer.write_u16(count);
    Ok(())
}

fn read_array_len(
    reader: &mut BitReader<'_>,
    min_element_bits: usize,
    name: &str,
) -> Result<usize, String> {
    let count = reader.read_u16()? as usize;
    if count > reader.remaining() / min_element_bits {
        return Err(format!("{name} count exceeds the remaining bitstream"));
    }
    Ok(count)
}

fn validate_dynamic_actor_net_guid(net_guid: u32, name: &str) -> Result<(), String> {
    if net_guid < 2 || net_guid & 1 != 0 {
        return Err(format!(
            "{name} requires a nonzero even dynamic NetGUID, got {net_guid}"
        ));
    }
    Ok(())
}

fn validate_bitstream(data: &[u8], bit_count: usize) -> Result<(), String> {
    if bit_count > data.len().saturating_mul(8) {
        return Err("bit count exceeds input length".into());
    }
    let expected_bytes = bit_count / 8 + usize::from(bit_count % 8 != 0);
    if data.len() != expected_bytes {
        return Err("bitstream contains trailing bytes beyond its declared bits".into());
    }
    if bit_count % 8 != 0 {
        let padding = u8::MAX << (8 - bit_count % 8);
        if data[data.len() - 1] & padding != 0 {
            return Err("bitstream padding contains nonzero bits".into());
        }
    }
    Ok(())
}

fn require_consumed(reader: &BitReader<'_>, name: &str) -> Result<(), String> {
    if reader.remaining() != 0 {
        return Err(format!("{name} has {} trailing bits", reader.remaining()));
    }
    Ok(())
}

fn require_exact_reencode(
    data: &[u8],
    bit_count: usize,
    encoded: &[u8],
    encoded_bits: usize,
    name: &str,
) -> Result<(), String> {
    if encoded_bits != bit_count || encoded != data {
        return Err(format!(
            "{name} does not reencode to its exact canonical bits"
        ));
    }
    Ok(())
}

fn write_bounded_int(writer: &mut BitWriter, value: u32, max: u32) -> Result<(), String> {
    if max == 0 || value >= max {
        return Err("bounded integer is outside its nonzero maximum".into());
    }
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
    Ok(())
}

fn read_bounded_int(reader: &mut BitReader<'_>, max: u32) -> Result<u32, String> {
    if max == 0 {
        return Err("bounded integer maximum is zero".into());
    }
    let mut value = 0_u32;
    let mut mask = 1_u32;
    while mask != 0 && mask.wrapping_add(value) < max {
        if reader.read_bit()? {
            value |= mask;
        }
        mask = mask.wrapping_shl(1);
    }
    if value >= max {
        return Err("bounded integer exceeds its maximum".into());
    }
    Ok(value)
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

    fn write_u8(&mut self, value: u8) {
        for bit in 0..8 {
            self.write_bit(value & (1 << bit) != 0);
        }
    }

    fn write_u16(&mut self, value: u16) {
        for byte in value.to_le_bytes() {
            self.write_u8(byte);
        }
    }

    fn write_packed(&mut self, mut value: u32) {
        loop {
            let remaining = value >> 7;
            self.write_u8(((value & 0x7f) << 1) as u8 | u8::from(remaining != 0));
            if remaining == 0 {
                break;
            }
            value = remaining;
        }
    }

    fn write_bitstream(&mut self, data: &[u8], bit_count: usize) {
        for position in 0..bit_count {
            self.write_bit(data[position / 8] & (1 << (position % 8)) != 0);
        }
    }

    fn finish(self) -> (Vec<u8>, usize) {
        (self.bytes, self.bit_count)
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

    fn remaining(&self) -> usize {
        self.bit_count - self.position
    }

    fn read_bit(&mut self) -> Result<bool, String> {
        if self.position >= self.bit_count {
            return Err("unexpected end of DraftState bitstream".into());
        }
        let value = self.data[self.position / 8] & (1 << (self.position % 8)) != 0;
        self.position += 1;
        Ok(value)
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        let mut value = 0_u8;
        for bit in 0..8 {
            if self.read_bit()? {
                value |= 1 << bit;
            }
        }
        Ok(value)
    }

    fn read_u16(&mut self) -> Result<u16, String> {
        let low = self.read_u8()?;
        let high = self.read_u8()?;
        Ok(u16::from_le_bytes([low, high]))
    }

    fn read_packed(&mut self) -> Result<u32, String> {
        let start = self.position;
        let mut value = 0_u32;
        for shift in [0, 7, 14, 21, 28] {
            let encoded = self.read_u8()?;
            let payload = u32::from(encoded >> 1);
            if shift == 28 && payload > 0x0f {
                return Err("packed integer overflows u32".into());
            }
            value |= payload << shift;
            if encoded & 1 == 0 {
                let consumed_bytes = (self.position - start) / 8;
                if consumed_bytes != packed_len(value) {
                    return Err("packed integer is not canonically encoded".into());
                }
                return Ok(value);
            }
            if shift == 28 {
                return Err("packed integer exceeds 32 bits".into());
            }
        }
        unreachable!()
    }

    fn read_bitstream(&mut self, bit_count: usize) -> Result<Vec<u8>, String> {
        if bit_count > self.remaining() {
            return Err("nested bitstream exceeds remaining input".into());
        }
        let mut bytes = vec![0; bit_count / 8 + usize::from(bit_count % 8 != 0)];
        for position in 0..bit_count {
            if self.read_bit()? {
                bytes[position / 8] |= 1 << (position % 8);
            }
        }
        Ok(bytes)
    }
}

fn packed_len(mut value: u32) -> usize {
    let mut len = 1;
    while value >= 0x80 {
        value >>= 7;
        len += 1;
    }
    len
}
