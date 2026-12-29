#![forbid(unsafe_code)]

use crate::movement::{QuantizationError, VectorNetQuantize10, VectorNetQuantize100};
use crate::unreal::{NetObjectReference, NetworkName};
use std::fmt;

pub const OP_CHARACTER_NATIVE_HANDLE_MAX: u32 = 50;
pub const MAX_PACKED_MOVEMENT_BITS: usize = 2048;

pub const CLIENT_ACK_GOOD_MOVE_HANDLE: u32 = 23;
pub const CLIENT_ADJUST_POSITION_HANDLE: u32 = 24;
pub const CLIENT_MOVE_RESPONSE_PACKED_HANDLE: u32 = 30;
pub const CLIENT_VERY_SHORT_ADJUST_POSITION_HANDLE: u32 = 31;
pub const SERVER_MOVE_PACKED_HANDLE: u32 = 39;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedBits {
    bytes: Vec<u8>,
    bit_len: usize,
}

impl PackedBits {
    pub fn new(bytes: Vec<u8>, bit_len: usize) -> Result<Self, DecodeError> {
        validate_bitstream(&bytes, bit_len)?;
        Ok(Self { bytes, bit_len })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn bit_len(&self) -> usize {
        self.bit_len
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedRotation {
    pub raw: [u16; 3],
}

impl PackedRotation {
    pub fn degrees(&self) -> [f32; 3] {
        self.raw.map(|value| f32::from(value) * 0.005_493_164_062_5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedRootMotionRotation {
    pub raw: [u16; 3],
}

impl PackedRootMotionRotation {
    pub fn degrees(&self) -> [f32; 3] {
        self.raw
            .map(|value| (i32::from(value) - 0x8000) as f32 * (1.0 / 32768.0))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MovementCommon {
    pub timestamp: f32,
    pub acceleration: [f32; 3],
    pub location: [f32; 3],
    pub rotation: PackedRotation,
    pub compressed_flags: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurrentMovement {
    pub common: MovementCommon,
    pub base: Option<NetObjectReference>,
    pub bone: Option<NetworkName>,
    pub movement_mode: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PendingMovement {
    pub extra_flag: bool,
    pub movement: MovementCommon,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ServerMovePacked {
    pub current: CurrentMovement,
    pub pending: Option<PendingMovement>,
    pub old: Option<MovementCommon>,
    pub has_root_motion: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClientMoveCorrection {
    pub timestamp: f32,
    pub has_base: bool,
    pub location: [f32; 3],
    pub velocity: [f32; 3],
    pub rotation: Option<PackedRotation>,
    pub base: Option<NetObjectReference>,
    pub bone: Option<NetworkName>,
    pub movement_mode: u8,
    pub base_relative_position: bool,
    pub montage_position: Option<f32>,
    pub root_motion: Option<PackedBits>,
    pub root_motion_rotation: Option<PackedRootMotionRotation>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClientMoveResponsePacked {
    Ack { timestamp: f32 },
    Correction(ClientMoveCorrection),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EncodeError {
    Quantization {
        field: &'static str,
        error: QuantizationError,
    },
    InvalidHandleMax {
        handle: u32,
        handle_max: u32,
    },
    PackedMovementTooLong {
        bit_len: usize,
    },
    InvalidRootMotionBits,
    MissingRootMotionRotation,
    UnexpectedRootMotionRotation,
    InvalidObjectReference(&'static str),
    InvalidNetworkName(&'static str),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Quantization { field, error } => {
                write!(formatter, "{field} quantization failed: {error:?}")
            }
            Self::InvalidHandleMax { handle, handle_max } => write!(
                formatter,
                "RPC handle {handle} is outside maximum {handle_max}"
            ),
            Self::PackedMovementTooLong { bit_len } => write!(
                formatter,
                "packed movement contains {bit_len} bits, maximum is {MAX_PACKED_MOVEMENT_BITS}"
            ),
            Self::InvalidRootMotionBits => {
                formatter.write_str("root motion has an invalid bitstream")
            }
            Self::MissingRootMotionRotation => {
                formatter.write_str("montage or root motion requires packed root motion rotation")
            }
            Self::UnexpectedRootMotionRotation => {
                formatter.write_str("root motion rotation requires montage or root motion")
            }
            Self::InvalidObjectReference(message) => formatter.write_str(message),
            Self::InvalidNetworkName(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for EncodeError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    InvalidBitLength { byte_len: usize, bit_len: usize },
    NonZeroPadding,
    Truncated { position: usize },
    InvalidBoundedValue { value: u64, maximum: u64 },
    PackedIntegerOverflow,
    NonCanonicalPackedInteger,
    PackedMovementTooLong { bit_len: usize },
    MissingPackedProperty,
    UnexpectedActorPropertyPayload,
    NonActorContent,
    InvalidHandleMax { handle_max: u32 },
    UnexpectedHandle { expected: u32, actual: u32 },
    TrailingBits { consumed: usize, bit_len: usize },
    RootMotionCodecRequired,
    InvalidRootMotionLength { consumed: usize, available: usize },
    InvalidObjectReference(&'static str),
    InvalidNetworkName(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBitLength { byte_len, bit_len } => write!(
                formatter,
                "bit length {bit_len} does not match {byte_len} input bytes"
            ),
            Self::NonZeroPadding => formatter.write_str("bitstream padding is nonzero"),
            Self::Truncated { position } => {
                write!(formatter, "bitstream is truncated at bit {position}")
            }
            Self::InvalidBoundedValue { value, maximum } => write!(
                formatter,
                "bounded integer {value} is outside maximum {maximum}"
            ),
            Self::PackedIntegerOverflow => formatter.write_str("packed integer overflows u32"),
            Self::NonCanonicalPackedInteger => {
                formatter.write_str("packed integer is not canonically encoded")
            }
            Self::PackedMovementTooLong { bit_len } => write!(
                formatter,
                "packed movement contains {bit_len} bits, maximum is {MAX_PACKED_MOVEMENT_BITS}"
            ),
            Self::MissingPackedProperty => {
                formatter.write_str("packed RPC property is not present")
            }
            Self::UnexpectedActorPropertyPayload => {
                formatter.write_str("actor RPC content has a property payload")
            }
            Self::NonActorContent => {
                formatter.write_str("actor RPC content target is not the channel actor")
            }
            Self::InvalidHandleMax { handle_max } => {
                write!(formatter, "RPC handle maximum {handle_max} is zero")
            }
            Self::UnexpectedHandle { expected, actual } => write!(
                formatter,
                "RPC handle {actual} does not match expected handle {expected}"
            ),
            Self::TrailingBits { consumed, bit_len } => write!(
                formatter,
                "bitstream has trailing bits: consumed {consumed} of {bit_len}"
            ),
            Self::RootMotionCodecRequired => {
                formatter.write_str("root motion group requires a length decoder")
            }
            Self::InvalidRootMotionLength {
                consumed,
                available,
            } => write!(
                formatter,
                "root motion decoder consumed {consumed} of {available} available bits"
            ),
            Self::InvalidObjectReference(message) => formatter.write_str(message),
            Self::InvalidNetworkName(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode_server_move_packed_bits(
    movement: &ServerMovePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let mut writer = BitWriter::default();
    write_current_movement(&mut writer, &movement.current)?;
    writer.bit(movement.pending.is_some());
    if let Some(pending) = &movement.pending {
        writer.bit(pending.extra_flag);
        write_common_movement(&mut writer, &pending.movement)?;
    }
    writer.bit(movement.old.is_some());
    if let Some(old) = &movement.old {
        write_common_movement(&mut writer, old)?;
    }
    writer.bit(movement.has_root_motion);
    if writer.bit_len > MAX_PACKED_MOVEMENT_BITS {
        return Err(EncodeError::PackedMovementTooLong {
            bit_len: writer.bit_len,
        });
    }
    Ok(writer.finish())
}

pub fn decode_server_move_packed_bits(
    data: &[u8],
    bit_len: usize,
) -> Result<ServerMovePacked, DecodeError> {
    if bit_len > MAX_PACKED_MOVEMENT_BITS {
        return Err(DecodeError::PackedMovementTooLong { bit_len });
    }
    let mut reader = BitReader::new(data, bit_len)?;
    let current = read_current_movement(&mut reader)?;
    let pending = if reader.bit()? {
        let extra_flag = reader.bit()?;
        Some(PendingMovement {
            extra_flag,
            movement: read_common_movement(&mut reader)?,
        })
    } else {
        None
    };
    let old = if reader.bit()? {
        Some(read_common_movement(&mut reader)?)
    } else {
        None
    };
    let has_root_motion = reader.bit()?;
    reader.finish()?;
    Ok(ServerMovePacked {
        current,
        pending,
        old,
        has_root_motion,
    })
}

pub fn encode_client_move_response_packed_bits(
    response: &ClientMoveResponsePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let mut writer = BitWriter::default();
    match response {
        ClientMoveResponsePacked::Ack { timestamp } => {
            writer.bit(true);
            writer.f32(*timestamp);
        }
        ClientMoveResponsePacked::Correction(correction) => {
            writer.bit(false);
            writer.f32(correction.timestamp);
            writer.bit(correction.has_base);
            writer.bit(correction.rotation.is_some());
            writer.bit(correction.montage_position.is_some());
            writer.bit(correction.root_motion.is_some());
            writer.vector(correction.location);
            writer.vector(correction.velocity);
            if let Some(rotation) = correction.rotation {
                write_rotation(&mut writer, rotation);
            }
            write_optional_object(&mut writer, correction.base.as_ref())?;
            write_optional_name(&mut writer, correction.bone.as_ref())?;
            write_defaulted_byte(&mut writer, correction.movement_mode, 1);
            writer.bit(correction.base_relative_position);
            if let Some(position) = correction.montage_position {
                writer.f32(position);
            }
            if let Some(root_motion) = &correction.root_motion {
                validate_bitstream(root_motion.bytes(), root_motion.bit_len())
                    .map_err(|_| EncodeError::InvalidRootMotionBits)?;
                writer.append(root_motion.bytes(), root_motion.bit_len());
            }
            let needs_root_rotation =
                correction.montage_position.is_some() || correction.root_motion.is_some();
            match (needs_root_rotation, correction.root_motion_rotation) {
                (true, Some(rotation)) => {
                    for value in rotation.raw {
                        writer.u16(value);
                    }
                }
                (true, None) => return Err(EncodeError::MissingRootMotionRotation),
                (false, Some(_)) => return Err(EncodeError::UnexpectedRootMotionRotation),
                (false, None) => {}
            }
        }
    }
    if writer.bit_len > MAX_PACKED_MOVEMENT_BITS {
        return Err(EncodeError::PackedMovementTooLong {
            bit_len: writer.bit_len,
        });
    }
    Ok(writer.finish())
}

pub fn decode_client_move_response_packed_bits(
    data: &[u8],
    bit_len: usize,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    decode_client_response_bits_impl(data, bit_len, None)
}

pub fn decode_client_move_response_packed_bits_with_root_motion<F>(
    data: &[u8],
    bit_len: usize,
    mut decode_root_motion: F,
) -> Result<ClientMoveResponsePacked, DecodeError>
where
    F: FnMut(&[u8], usize) -> Result<usize, DecodeError>,
{
    decode_client_response_bits_impl(data, bit_len, Some(&mut decode_root_motion))
}

pub fn encode_server_move_packed_params(
    movement: &ServerMovePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let (bytes, bit_len) = encode_server_move_packed_bits(movement)?;
    encode_packed_property(&bytes, bit_len)
}

pub fn decode_server_move_packed_params(
    data: &[u8],
    bit_len: usize,
) -> Result<ServerMovePacked, DecodeError> {
    let packed = decode_packed_property(data, bit_len)?;
    decode_server_move_packed_bits(packed.bytes(), packed.bit_len())
}

pub fn encode_client_move_response_packed_params(
    response: &ClientMoveResponsePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let (bytes, bit_len) = encode_client_move_response_packed_bits(response)?;
    encode_packed_property(&bytes, bit_len)
}

pub fn decode_client_move_response_packed_params(
    data: &[u8],
    bit_len: usize,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    decode_client_response_params_impl(data, bit_len, None)
}

pub fn decode_client_move_response_packed_params_with_root_motion<F>(
    data: &[u8],
    bit_len: usize,
    mut decode_root_motion: F,
) -> Result<ClientMoveResponsePacked, DecodeError>
where
    F: FnMut(&[u8], usize) -> Result<usize, DecodeError>,
{
    decode_client_response_params_impl(data, bit_len, Some(&mut decode_root_motion))
}

pub fn encode_server_move_packed_command(
    movement: &ServerMovePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    encode_server_move_packed_command_with_max(movement, OP_CHARACTER_NATIVE_HANDLE_MAX)
}

pub fn encode_server_move_packed_command_with_max(
    movement: &ServerMovePacked,
    handle_max: u32,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let (bytes, bit_len) = encode_server_move_packed_params(movement)?;
    encode_rpc_command(SERVER_MOVE_PACKED_HANDLE, handle_max, &bytes, bit_len)
}

pub fn decode_server_move_packed_command(
    data: &[u8],
    bit_len: usize,
) -> Result<ServerMovePacked, DecodeError> {
    decode_server_move_packed_command_with_max(data, bit_len, OP_CHARACTER_NATIVE_HANDLE_MAX)
}

pub fn decode_server_move_packed_command_with_max(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
) -> Result<ServerMovePacked, DecodeError> {
    let params = decode_rpc_command(data, bit_len, SERVER_MOVE_PACKED_HANDLE, handle_max)?;
    decode_server_move_packed_params(params.bytes(), params.bit_len())
}

pub fn encode_client_move_response_packed_command(
    response: &ClientMoveResponsePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    encode_client_move_response_packed_command_with_max(response, OP_CHARACTER_NATIVE_HANDLE_MAX)
}

pub fn encode_client_move_response_packed_command_with_max(
    response: &ClientMoveResponsePacked,
    handle_max: u32,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let (bytes, bit_len) = encode_client_move_response_packed_params(response)?;
    encode_rpc_command(
        CLIENT_MOVE_RESPONSE_PACKED_HANDLE,
        handle_max,
        &bytes,
        bit_len,
    )
}

pub fn decode_client_move_response_packed_command(
    data: &[u8],
    bit_len: usize,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    decode_client_response_command_impl(data, bit_len, OP_CHARACTER_NATIVE_HANDLE_MAX, None)
}

pub fn decode_client_move_response_packed_command_with_max(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    decode_client_response_command_impl(data, bit_len, handle_max, None)
}

pub fn decode_client_move_response_packed_command_with_root_motion<F>(
    data: &[u8],
    bit_len: usize,
    decode_root_motion: F,
) -> Result<ClientMoveResponsePacked, DecodeError>
where
    F: FnMut(&[u8], usize) -> Result<usize, DecodeError>,
{
    decode_client_move_response_packed_command_with_max_and_root_motion(
        data,
        bit_len,
        OP_CHARACTER_NATIVE_HANDLE_MAX,
        decode_root_motion,
    )
}

pub fn decode_client_move_response_packed_command_with_max_and_root_motion<F>(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
    mut decode_root_motion: F,
) -> Result<ClientMoveResponsePacked, DecodeError>
where
    F: FnMut(&[u8], usize) -> Result<usize, DecodeError>,
{
    decode_client_response_command_impl(data, bit_len, handle_max, Some(&mut decode_root_motion))
}

pub fn encode_server_move_packed_content(
    movement: &ServerMovePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    encode_server_move_packed_content_with_max(movement, OP_CHARACTER_NATIVE_HANDLE_MAX)
}

pub fn encode_server_move_packed_content_with_max(
    movement: &ServerMovePacked,
    handle_max: u32,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let (bytes, bit_len) = encode_server_move_packed_command_with_max(movement, handle_max)?;
    encode_actor_rpc_content(&bytes, bit_len)
}

pub fn decode_server_move_packed_content(
    data: &[u8],
    bit_len: usize,
) -> Result<ServerMovePacked, DecodeError> {
    decode_server_move_packed_content_with_max(data, bit_len, OP_CHARACTER_NATIVE_HANDLE_MAX)
}

pub fn decode_server_move_packed_content_with_max(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
) -> Result<ServerMovePacked, DecodeError> {
    let command = decode_actor_rpc_content(data, bit_len)?;
    decode_server_move_packed_command_with_max(command.bytes(), command.bit_len(), handle_max)
}

pub fn encode_client_move_response_packed_content(
    response: &ClientMoveResponsePacked,
) -> Result<(Vec<u8>, usize), EncodeError> {
    encode_client_move_response_packed_content_with_max(response, OP_CHARACTER_NATIVE_HANDLE_MAX)
}

pub fn encode_client_move_response_packed_content_with_max(
    response: &ClientMoveResponsePacked,
    handle_max: u32,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let (bytes, bit_len) =
        encode_client_move_response_packed_command_with_max(response, handle_max)?;
    encode_actor_rpc_content(&bytes, bit_len)
}

pub fn decode_client_move_response_packed_content(
    data: &[u8],
    bit_len: usize,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    decode_client_response_content_impl(data, bit_len, OP_CHARACTER_NATIVE_HANDLE_MAX, None)
}

pub fn decode_client_move_response_packed_content_with_max(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    decode_client_response_content_impl(data, bit_len, handle_max, None)
}

pub fn decode_client_move_response_packed_content_with_root_motion<F>(
    data: &[u8],
    bit_len: usize,
    decode_root_motion: F,
) -> Result<ClientMoveResponsePacked, DecodeError>
where
    F: FnMut(&[u8], usize) -> Result<usize, DecodeError>,
{
    decode_client_move_response_packed_content_with_max_and_root_motion(
        data,
        bit_len,
        OP_CHARACTER_NATIVE_HANDLE_MAX,
        decode_root_motion,
    )
}

pub fn decode_client_move_response_packed_content_with_max_and_root_motion<F>(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
    mut decode_root_motion: F,
) -> Result<ClientMoveResponsePacked, DecodeError>
where
    F: FnMut(&[u8], usize) -> Result<usize, DecodeError>,
{
    decode_client_response_content_impl(data, bit_len, handle_max, Some(&mut decode_root_motion))
}

fn write_current_movement(
    writer: &mut BitWriter,
    movement: &CurrentMovement,
) -> Result<(), EncodeError> {
    write_common_movement(writer, &movement.common)?;
    write_optional_object(writer, movement.base.as_ref())?;
    write_optional_name(writer, movement.bone.as_ref())?;
    write_defaulted_byte(writer, movement.movement_mode, 1);
    Ok(())
}

fn read_current_movement(reader: &mut BitReader<'_>) -> Result<CurrentMovement, DecodeError> {
    Ok(CurrentMovement {
        common: read_common_movement(reader)?,
        base: read_optional_object(reader)?,
        bone: read_optional_name(reader)?,
        movement_mode: read_defaulted_byte(reader, 1)?,
    })
}

fn write_common_movement(
    writer: &mut BitWriter,
    movement: &MovementCommon,
) -> Result<(), EncodeError> {
    writer.f32(movement.timestamp);
    write_quantized_10(writer, movement.acceleration, "acceleration")?;
    write_quantized_100(writer, movement.location, "location")?;
    write_rotation(writer, movement.rotation);
    write_defaulted_byte(writer, movement.compressed_flags, 0);
    Ok(())
}

fn read_common_movement(reader: &mut BitReader<'_>) -> Result<MovementCommon, DecodeError> {
    Ok(MovementCommon {
        timestamp: reader.f32()?,
        acceleration: read_quantized_10(reader)?,
        location: read_quantized_100(reader)?,
        rotation: read_rotation(reader)?,
        compressed_flags: read_defaulted_byte(reader, 0)?,
    })
}

fn write_quantized_10(
    writer: &mut BitWriter,
    vector: [f32; 3],
    field: &'static str,
) -> Result<(), EncodeError> {
    let packed = VectorNetQuantize10::encode(vector);
    writer.append(packed.bytes(), packed.bit_len());
    if let Some(error) = packed.quantization.error {
        return Err(EncodeError::Quantization { field, error });
    }
    Ok(())
}

fn write_quantized_100(
    writer: &mut BitWriter,
    vector: [f32; 3],
    field: &'static str,
) -> Result<(), EncodeError> {
    let packed = VectorNetQuantize100::encode(vector);
    writer.append(packed.bytes(), packed.bit_len());
    if let Some(error) = packed.quantization.error {
        return Err(EncodeError::Quantization { field, error });
    }
    Ok(())
}

fn read_quantized_10(reader: &mut BitReader<'_>) -> Result<[f32; 3], DecodeError> {
    let scaled = read_quantized(reader, VectorNetQuantize10::MAX_BITS)?;
    Ok(VectorNetQuantize10::dequantize(scaled))
}

fn read_quantized_100(reader: &mut BitReader<'_>) -> Result<[f32; 3], DecodeError> {
    let scaled = read_quantized(reader, VectorNetQuantize100::MAX_BITS)?;
    Ok(VectorNetQuantize100::dequantize(scaled))
}

fn read_quantized(reader: &mut BitReader<'_>, max_bits: u32) -> Result<[i32; 3], DecodeError> {
    let header = reader.bounded(u64::from(max_bits))? as u32;
    let bias = 1_i64 << (header + 1);
    let component_maximum = 1_u64 << (header + 2);
    let mut scaled = [0_i32; 3];
    for value in &mut scaled {
        *value = (reader.bounded(component_maximum)? as i64 - bias) as i32;
    }
    Ok(scaled)
}

fn write_rotation(writer: &mut BitWriter, rotation: PackedRotation) {
    for value in rotation.raw {
        writer.bit(value != 0);
        if value != 0 {
            writer.u16(value);
        }
    }
}

fn read_rotation(reader: &mut BitReader<'_>) -> Result<PackedRotation, DecodeError> {
    let mut raw = [0_u16; 3];
    for value in &mut raw {
        if reader.bit()? {
            *value = reader.u16()?;
        }
    }
    Ok(PackedRotation { raw })
}

fn write_defaulted_byte(writer: &mut BitWriter, value: u8, default: u8) {
    writer.bit(value != default);
    if value != default {
        writer.u8(value);
    }
}

fn read_defaulted_byte(reader: &mut BitReader<'_>, default: u8) -> Result<u8, DecodeError> {
    if reader.bit()? {
        reader.u8()
    } else {
        Ok(default)
    }
}

fn decode_client_response_params_impl(
    data: &[u8],
    bit_len: usize,
    root_motion_decoder: Option<&mut dyn FnMut(&[u8], usize) -> Result<usize, DecodeError>>,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    let packed = decode_packed_property(data, bit_len)?;
    decode_client_response_bits_impl(packed.bytes(), packed.bit_len(), root_motion_decoder)
}

fn decode_client_response_bits_impl(
    data: &[u8],
    bit_len: usize,
    mut root_motion_decoder: Option<&mut dyn FnMut(&[u8], usize) -> Result<usize, DecodeError>>,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    if bit_len > MAX_PACKED_MOVEMENT_BITS {
        return Err(DecodeError::PackedMovementTooLong { bit_len });
    }
    let mut reader = BitReader::new(data, bit_len)?;
    let timestamp = {
        let is_ack = reader.bit()?;
        let timestamp = reader.f32()?;
        if is_ack {
            reader.finish()?;
            return Ok(ClientMoveResponsePacked::Ack { timestamp });
        }
        timestamp
    };
    let has_base = reader.bit()?;
    let has_rotation = reader.bit()?;
    let has_montage = reader.bit()?;
    let has_root_motion = reader.bit()?;
    let location = reader.vector()?;
    let velocity = reader.vector()?;
    let rotation = if has_rotation {
        Some(read_rotation(&mut reader)?)
    } else {
        None
    };
    let base = read_optional_object(&mut reader)?;
    let bone = read_optional_name(&mut reader)?;
    let movement_mode = read_defaulted_byte(&mut reader, 1)?;
    let base_relative_position = reader.bit()?;
    let montage_position = if has_montage {
        Some(reader.f32()?)
    } else {
        None
    };
    let root_motion = if has_root_motion {
        let remaining = reader.remaining_bits();
        let available = remaining.bit_len();
        let Some(decoder) = root_motion_decoder.as_deref_mut() else {
            return Err(DecodeError::RootMotionCodecRequired);
        };
        let consumed = decoder(remaining.bytes(), available)?;
        if consumed > available {
            return Err(DecodeError::InvalidRootMotionLength {
                consumed,
                available,
            });
        }
        let root_motion = reader.bitstream(consumed)?;
        Some(root_motion)
    } else {
        None
    };
    let root_motion_rotation = if has_montage || has_root_motion {
        let mut raw = [0_u16; 3];
        for value in &mut raw {
            *value = reader.bounded(0x10000)? as u16;
        }
        Some(PackedRootMotionRotation { raw })
    } else {
        None
    };
    reader.finish()?;
    Ok(ClientMoveResponsePacked::Correction(ClientMoveCorrection {
        timestamp,
        has_base,
        location,
        velocity,
        rotation,
        base,
        bone,
        movement_mode,
        base_relative_position,
        montage_position,
        root_motion,
        root_motion_rotation,
    }))
}

fn decode_client_response_command_impl(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
    root_motion_decoder: Option<&mut dyn FnMut(&[u8], usize) -> Result<usize, DecodeError>>,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    let params = decode_rpc_command(
        data,
        bit_len,
        CLIENT_MOVE_RESPONSE_PACKED_HANDLE,
        handle_max,
    )?;
    decode_client_response_params_impl(params.bytes(), params.bit_len(), root_motion_decoder)
}

fn decode_client_response_content_impl(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
    root_motion_decoder: Option<&mut dyn FnMut(&[u8], usize) -> Result<usize, DecodeError>>,
) -> Result<ClientMoveResponsePacked, DecodeError> {
    let command = decode_actor_rpc_content(data, bit_len)?;
    decode_client_response_command_impl(
        command.bytes(),
        command.bit_len(),
        handle_max,
        root_motion_decoder,
    )
}

fn encode_packed_property(data: &[u8], bit_len: usize) -> Result<(Vec<u8>, usize), EncodeError> {
    if bit_len > MAX_PACKED_MOVEMENT_BITS {
        return Err(EncodeError::PackedMovementTooLong { bit_len });
    }
    let mut writer = BitWriter::default();
    writer.bit(true);
    writer.packed(bit_len as u32);
    writer.append(data, bit_len);
    Ok(writer.finish())
}

fn decode_packed_property(data: &[u8], bit_len: usize) -> Result<PackedBits, DecodeError> {
    let mut reader = BitReader::new(data, bit_len)?;
    if !reader.bit()? {
        return Err(DecodeError::MissingPackedProperty);
    }
    let packed_bit_len = reader.packed()? as usize;
    if packed_bit_len > MAX_PACKED_MOVEMENT_BITS {
        return Err(DecodeError::PackedMovementTooLong {
            bit_len: packed_bit_len,
        });
    }
    let packed = reader.bitstream(packed_bit_len)?;
    reader.finish()?;
    Ok(packed)
}

fn encode_rpc_command(
    handle: u32,
    handle_max: u32,
    params: &[u8],
    params_bit_len: usize,
) -> Result<(Vec<u8>, usize), EncodeError> {
    if handle_max == 0 || handle >= handle_max {
        return Err(EncodeError::InvalidHandleMax { handle, handle_max });
    }
    let mut writer = BitWriter::default();
    writer.bounded(u64::from(handle), u64::from(handle_max));
    writer.packed(params_bit_len as u32);
    writer.append(params, params_bit_len);
    Ok(writer.finish())
}

fn decode_rpc_command(
    data: &[u8],
    bit_len: usize,
    expected_handle: u32,
    handle_max: u32,
) -> Result<PackedBits, DecodeError> {
    if handle_max == 0 {
        return Err(DecodeError::InvalidHandleMax { handle_max });
    }
    let mut reader = BitReader::new(data, bit_len)?;
    let actual_handle = reader.bounded(u64::from(handle_max))? as u32;
    if actual_handle != expected_handle {
        return Err(DecodeError::UnexpectedHandle {
            expected: expected_handle,
            actual: actual_handle,
        });
    }
    let params_bit_len = reader.packed()? as usize;
    let params = reader.bitstream(params_bit_len)?;
    reader.finish()?;
    Ok(params)
}

fn encode_actor_rpc_content(
    command: &[u8],
    command_bit_len: usize,
) -> Result<(Vec<u8>, usize), EncodeError> {
    let mut writer = BitWriter::default();
    writer.bit(false);
    writer.bit(true);
    writer.packed(command_bit_len as u32);
    writer.append(command, command_bit_len);
    Ok(writer.finish())
}

fn decode_actor_rpc_content(data: &[u8], bit_len: usize) -> Result<PackedBits, DecodeError> {
    let mut reader = BitReader::new(data, bit_len)?;
    if reader.bit()? {
        return Err(DecodeError::UnexpectedActorPropertyPayload);
    }
    if !reader.bit()? {
        return Err(DecodeError::NonActorContent);
    }
    let command_bit_len = reader.packed()? as usize;
    let command = reader.bitstream(command_bit_len)?;
    reader.finish()?;
    Ok(command)
}

fn write_optional_object(
    writer: &mut BitWriter,
    object: Option<&NetObjectReference>,
) -> Result<(), EncodeError> {
    writer.bit(object.is_some());
    if let Some(object) = object {
        write_object_reference(writer, object, 0)?;
    }
    Ok(())
}

fn read_optional_object(
    reader: &mut BitReader<'_>,
) -> Result<Option<NetObjectReference>, DecodeError> {
    if reader.bit()? {
        Ok(Some(read_object_reference(reader, 0)?))
    } else {
        Ok(None)
    }
}

fn write_object_reference(
    writer: &mut BitWriter,
    reference: &NetObjectReference,
    depth: u8,
) -> Result<(), EncodeError> {
    if depth > 16 {
        return Err(EncodeError::InvalidObjectReference(
            "NetGUID reference nesting exceeds 16 levels",
        ));
    }
    if reference.flags & !7 != 0 {
        return Err(EncodeError::InvalidObjectReference(
            "NetGUID reference contains unsupported flags",
        ));
    }
    let has_path = reference.flags & 1 != 0;
    if reference.net_guid == 0 && reference.flags != 0 {
        return Err(EncodeError::InvalidObjectReference(
            "null NetGUID reference contains export flags",
        ));
    }
    if has_path {
        if reference.outer.is_none() {
            return Err(EncodeError::InvalidObjectReference(
                "NetGUID path flag requires an outer reference",
            ));
        }
        if reference.network_checksum.is_some() != (reference.flags & 4 != 0) {
            return Err(EncodeError::InvalidObjectReference(
                "NetGUID checksum does not match its flags",
            ));
        }
    } else if reference.outer.is_some()
        || !reference.path.is_empty()
        || reference.network_checksum.is_some()
    {
        return Err(EncodeError::InvalidObjectReference(
            "NetGUID export fields require the path flag",
        ));
    }
    if reference.net_guid == 1 && !has_path {
        return Err(EncodeError::InvalidObjectReference(
            "NetGUID 1 requires an object path",
        ));
    }
    if reference.net_guid != 1 && reference.flags != 0 {
        return Err(EncodeError::InvalidObjectReference(
            "mapped NetGUID reference contains export fields",
        ));
    }

    writer.packed(reference.net_guid);
    if reference.net_guid == 0 {
        return Ok(());
    }
    if reference.net_guid == 1 {
        writer.u8(reference.flags);
    }
    if has_path {
        write_object_reference(writer, reference.outer.as_deref().unwrap(), depth + 1)?;
        write_net_string(writer, &reference.path)?;
        if let Some(checksum) = reference.network_checksum {
            writer.u32(checksum);
        }
    }
    Ok(())
}

fn read_object_reference(
    reader: &mut BitReader<'_>,
    depth: u8,
) -> Result<NetObjectReference, DecodeError> {
    if depth > 16 {
        return Err(DecodeError::InvalidObjectReference(
            "NetGUID reference nesting exceeds 16 levels",
        ));
    }
    let net_guid = reader.packed()?;
    if net_guid == 0 {
        return Ok(NetObjectReference::mapped(0));
    }
    let flags = if net_guid == 1 { reader.u8()? } else { 0 };
    if flags & !7 != 0 {
        return Err(DecodeError::InvalidObjectReference(
            "NetGUID reference contains unsupported flags",
        ));
    }
    if net_guid == 1 && flags & 1 == 0 {
        return Err(DecodeError::InvalidObjectReference(
            "NetGUID 1 requires an object path",
        ));
    }
    let mut reference = NetObjectReference::mapped(net_guid);
    reference.flags = flags;
    if flags & 1 != 0 {
        reference.outer = Some(Box::new(read_object_reference(reader, depth + 1)?));
        reference.path = read_net_string(reader)?;
        if flags & 4 != 0 {
            reference.network_checksum = Some(reader.u32()?);
        }
    }
    Ok(reference)
}

fn write_optional_name(
    writer: &mut BitWriter,
    name: Option<&NetworkName>,
) -> Result<(), EncodeError> {
    writer.bit(name.is_some());
    if let Some(name) = name {
        write_network_name(writer, name)?;
    }
    Ok(())
}

fn read_optional_name(reader: &mut BitReader<'_>) -> Result<Option<NetworkName>, DecodeError> {
    if reader.bit()? {
        Ok(Some(read_network_name(reader)?))
    } else {
        Ok(None)
    }
}

fn write_network_name(writer: &mut BitWriter, name: &NetworkName) -> Result<(), EncodeError> {
    match name {
        NetworkName::Mapped(index) => {
            writer.bit(true);
            writer.packed(*index);
        }
        NetworkName::Unmapped { name, number } => {
            writer.bit(false);
            write_net_string(writer, name)?;
            writer.u32(*number);
        }
    }
    Ok(())
}

fn read_network_name(reader: &mut BitReader<'_>) -> Result<NetworkName, DecodeError> {
    if reader.bit()? {
        Ok(NetworkName::Mapped(reader.packed()?))
    } else {
        Ok(NetworkName::Unmapped {
            name: read_net_string(reader)?,
            number: reader.u32()?,
        })
    }
}

fn write_net_string(writer: &mut BitWriter, value: &str) -> Result<(), EncodeError> {
    if value.is_empty() {
        writer.u32(0);
        return Ok(());
    }
    let units: Vec<u16> = value.encode_utf16().collect();
    let count = i32::try_from(units.len() + 1)
        .map_err(|_| EncodeError::InvalidNetworkName("network name string is too long"))?;
    if units.iter().all(|&unit| unit <= 0x7f) {
        writer.u32(count as u32);
        for unit in units {
            writer.u8(unit as u8);
        }
        writer.u8(0);
    } else {
        writer.u32((-count) as u32);
        for unit in units {
            writer.u16(unit);
        }
        writer.u16(0);
    }
    Ok(())
}

fn read_net_string(reader: &mut BitReader<'_>) -> Result<String, DecodeError> {
    let count = reader.u32()? as i32;
    if count == 0 {
        return Ok(String::new());
    }
    let length = count.checked_abs().ok_or(DecodeError::InvalidNetworkName(
        "network name string length overflows i32",
    ))? as usize;
    if count < 0 {
        let bits = length
            .checked_mul(16)
            .ok_or(DecodeError::InvalidNetworkName(
                "network name string length overflows usize",
            ))?;
        if bits > reader.remaining() {
            return Err(DecodeError::Truncated {
                position: reader.position,
            });
        }
        let mut units = Vec::with_capacity(length);
        for _ in 0..length {
            units.push(reader.u16()?);
        }
        if units.pop() != Some(0) {
            return Err(DecodeError::InvalidNetworkName(
                "wide network name string has no null terminator",
            ));
        }
        String::from_utf16(&units).map_err(|_| {
            DecodeError::InvalidNetworkName("wide network name string is invalid UTF-16")
        })
    } else {
        if length > reader.remaining() / 8 {
            return Err(DecodeError::Truncated {
                position: reader.position,
            });
        }
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(reader.u8()?);
        }
        if bytes.pop() != Some(0) {
            return Err(DecodeError::InvalidNetworkName(
                "network name string has no null terminator",
            ));
        }
        String::from_utf8(bytes)
            .map_err(|_| DecodeError::InvalidNetworkName("network name string is not valid UTF-8"))
    }
}

fn validate_bitstream(data: &[u8], bit_len: usize) -> Result<(), DecodeError> {
    if bit_len > data.len() * 8 || data.len() != bit_len.div_ceil(8) {
        return Err(DecodeError::InvalidBitLength {
            byte_len: data.len(),
            bit_len,
        });
    }
    if bit_len % 8 != 0 && data.last().is_some_and(|last| last >> (bit_len % 8) != 0) {
        return Err(DecodeError::NonZeroPadding);
    }
    Ok(())
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    bit_len: usize,
}

impl BitWriter {
    fn bit(&mut self, value: bool) {
        if self.bit_len % 8 == 0 {
            self.bytes.push(0);
        }
        if value {
            self.bytes[self.bit_len / 8] |= 1 << (self.bit_len % 8);
        }
        self.bit_len += 1;
    }

    fn bits(&mut self, value: u64, count: u32) {
        for bit in 0..count {
            self.bit(value & (1_u64 << bit) != 0);
        }
    }

    fn u8(&mut self, value: u8) {
        self.bits(u64::from(value), 8);
    }

    fn u16(&mut self, value: u16) {
        self.bits(u64::from(value), 16);
    }

    fn u32(&mut self, value: u32) {
        self.bits(u64::from(value), 32);
    }

    fn f32(&mut self, value: f32) {
        self.u32(value.to_bits());
    }

    fn vector(&mut self, value: [f32; 3]) {
        for component in value {
            self.f32(component);
        }
    }

    fn bounded(&mut self, value: u64, maximum: u64) {
        debug_assert!(value < maximum);
        let mut accumulated = 0_u64;
        let mut mask = 1_u64;
        while mask != 0 && mask + accumulated < maximum {
            let set = value & mask != 0;
            self.bit(set);
            if set {
                accumulated += mask;
            }
            mask <<= 1;
        }
    }

    fn packed(&mut self, mut value: u32) {
        loop {
            let remaining = value >> 7;
            let encoded = ((value & 0x7f) << 1) as u8 | u8::from(remaining != 0);
            self.u8(encoded);
            if remaining == 0 {
                break;
            }
            value = remaining;
        }
    }

    fn append(&mut self, data: &[u8], bit_len: usize) {
        for position in 0..bit_len {
            self.bit(data[position / 8] & (1 << (position % 8)) != 0);
        }
    }

    fn finish(self) -> (Vec<u8>, usize) {
        (self.bytes, self.bit_len)
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    bit_len: usize,
    position: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], bit_len: usize) -> Result<Self, DecodeError> {
        validate_bitstream(data, bit_len)?;
        Ok(Self {
            data,
            bit_len,
            position: 0,
        })
    }

    fn bit(&mut self) -> Result<bool, DecodeError> {
        if self.position >= self.bit_len {
            return Err(DecodeError::Truncated {
                position: self.position,
            });
        }
        let value = self.data[self.position / 8] & (1 << (self.position % 8)) != 0;
        self.position += 1;
        Ok(value)
    }

    fn bits(&mut self, count: u32) -> Result<u64, DecodeError> {
        let mut value = 0_u64;
        for bit in 0..count {
            if self.bit()? {
                value |= 1_u64 << bit;
            }
        }
        Ok(value)
    }

    fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.bits(8)? as u8)
    }

    fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(self.bits(16)? as u16)
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(self.bits(32)? as u32)
    }

    fn f32(&mut self) -> Result<f32, DecodeError> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn vector(&mut self) -> Result<[f32; 3], DecodeError> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }

    fn bounded(&mut self, maximum: u64) -> Result<u64, DecodeError> {
        let mut value = 0_u64;
        let mut accumulated = 0_u64;
        let mut mask = 1_u64;
        while mask != 0 && mask + accumulated < maximum {
            if self.bit()? {
                value |= mask;
                accumulated += mask;
            }
            mask <<= 1;
        }
        if value >= maximum {
            return Err(DecodeError::InvalidBoundedValue { value, maximum });
        }
        Ok(value)
    }

    fn packed(&mut self) -> Result<u32, DecodeError> {
        let mut value = 0_u32;
        for group in 0..5 {
            let encoded = self.u8()?;
            let payload = u32::from(encoded >> 1);
            let shift = group * 7;
            if shift == 28 && payload > 0x0f {
                return Err(DecodeError::PackedIntegerOverflow);
            }
            value |= payload << shift;
            if encoded & 1 == 0 {
                if group > 0 && payload == 0 {
                    return Err(DecodeError::NonCanonicalPackedInteger);
                }
                return Ok(value);
            }
        }
        Err(DecodeError::PackedIntegerOverflow)
    }

    fn remaining(&self) -> usize {
        self.bit_len - self.position
    }

    fn bitstream(&mut self, bit_len: usize) -> Result<PackedBits, DecodeError> {
        if bit_len > self.remaining() {
            return Err(DecodeError::Truncated {
                position: self.position,
            });
        }
        let mut bytes = vec![0_u8; bit_len.div_ceil(8)];
        for position in 0..bit_len {
            if self.bit()? {
                bytes[position / 8] |= 1 << (position % 8);
            }
        }
        Ok(PackedBits { bytes, bit_len })
    }

    fn remaining_bits(&self) -> PackedBits {
        let mut bytes = vec![0_u8; self.remaining().div_ceil(8)];
        for position in 0..self.remaining() {
            let source = self.position + position;
            if self.data[source / 8] & (1 << (source % 8)) != 0 {
                bytes[position / 8] |= 1 << (position % 8);
            }
        }
        PackedBits {
            bytes,
            bit_len: self.remaining(),
        }
    }

    fn finish(&self) -> Result<(), DecodeError> {
        if self.position != self.bit_len {
            return Err(DecodeError::TrailingBits {
                consumed: self.position,
                bit_len: self.bit_len,
            });
        }
        Ok(())
    }
}
