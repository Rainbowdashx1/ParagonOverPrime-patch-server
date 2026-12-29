#![forbid(unsafe_code)]

use std::fmt;

pub const SCALED_CLAMP_MIN: f32 = f32::from_bits(0xce80_0000);
pub const SCALED_CLAMP_MAX: f32 = f32::from_bits(0x4e7f_ffff);

pub const HERO_TWINBLAST_REP_MOVEMENT_FIELD_CACHE_HANDLE: u32 = 5;
pub const HERO_TWINBLAST_REP_MOVEMENT_ZERO_BASED_COMMAND: u32 = 5;
pub const HERO_TWINBLAST_REP_MOVEMENT_WIRE_HANDLE: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorLevel {
    Level0,
    Level1,
    Level2,
}

impl VectorLevel {
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            1 => Self::Level1,
            2 => Self::Level2,
            _ => Self::Level0,
        }
    }

    pub const fn raw(self) -> u8 {
        match self {
            Self::Level0 => 0,
            Self::Level1 => 1,
            Self::Level2 => 2,
        }
    }

    pub const fn max_bits(self) -> u32 {
        match self {
            Self::Level0 => 24,
            Self::Level1 => 27,
            Self::Level2 => 30,
        }
    }

    pub const fn scale(self) -> f32 {
        match self {
            Self::Level0 => 1.0,
            Self::Level1 => f32::from_bits(0x4120_0000),
            Self::Level2 => f32::from_bits(0x42c8_0000),
        }
    }

    pub const fn inverse_scale(self) -> f32 {
        match self {
            Self::Level0 => 1.0,
            Self::Level1 => f32::from_bits(0x3dcc_cccd),
            Self::Level2 => f32::from_bits(0x3c23_d70a),
        }
    }

    pub fn quantize(self, vector: [f32; 3]) -> Quantization {
        quantize_float(vector, self)
    }

    pub fn quantize_scaled(self, scaled: [i32; 3]) -> Quantization {
        quantize_scaled(scaled, self, None)
    }

    pub fn dequantize(self, scaled: [i32; 3]) -> [f32; 3] {
        dequantize_scaled(scaled, self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RotationLevel(u8);

impl RotationLevel {
    pub const BYTE: Self = Self(0);
    pub const SHORT: Self = Self(1);
    pub const NONE: Self = Self(2);

    pub const fn from_raw(raw: u8) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawRotation {
    Bytes([u8; 3]),
    Shorts([u16; 3]),
    None,
}

impl RawRotation {
    pub fn degrees(self) -> Option<[f32; 3]> {
        match self {
            Self::Bytes(raw) => Some(raw.map(|value| f32::from(value) * 1.40625)),
            Self::Shorts(raw) => {
                Some(raw.map(|value| f32::from(value) * f32::from_bits(0x3bb4_0000)))
            }
            Self::None => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantizationError {
    NonFinite,
    Saturated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantization {
    pub requested: [i32; 3],
    pub raw: [u32; 3],
    pub header: u8,
    pub error: Option<QuantizationError>,
}

impl Quantization {
    pub fn is_valid(&self) -> bool {
        self.error.is_none()
    }

    pub fn scaled(&self) -> [i32; 3] {
        let bias = 1_i64 << (u32::from(self.header) + 1);
        self.raw.map(|value| (i64::from(value) - bias) as i32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecodedVector {
    pub scaled: [i32; 3],
    pub vector: [f32; 3],
    pub header: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReplicatedMovement {
    pub flags: u8,
    pub location: [f32; 3],
    pub rotation: RawRotation,
    pub linear_velocity: [f32; 3],
    pub angular_velocity: Option<[f32; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuantizedMovement {
    pub flags: u8,
    pub location: [i32; 3],
    pub rotation: RawRotation,
    pub linear_velocity: [i32; 3],
    pub angular_velocity: Option<[i32; 3]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedPayload {
    pub location: Quantization,
    pub linear_velocity: Quantization,
    pub angular_velocity: Option<Quantization>,
    bytes: Vec<u8>,
    bit_len: usize,
}

impl EncodedPayload {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn bit_len(&self) -> usize {
        self.bit_len
    }

    pub fn is_valid(&self) -> bool {
        self.location.is_valid()
            && self.linear_velocity.is_valid()
            && self
                .angular_velocity
                .as_ref()
                .is_none_or(Quantization::is_valid)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecodedPayload {
    pub flags: u8,
    pub location: DecodedVector,
    pub rotation: RawRotation,
    pub linear_velocity: DecodedVector,
    pub angular_velocity: Option<DecodedVector>,
}

impl DecodedPayload {
    pub fn to_quantized(&self) -> QuantizedMovement {
        QuantizedMovement {
            flags: self.flags,
            location: self.location.scaled,
            rotation: self.rotation,
            linear_velocity: self.linear_velocity.scaled,
            angular_velocity: self.angular_velocity.map(|value| value.scaled),
        }
    }

    pub fn to_movement(&self) -> ReplicatedMovement {
        ReplicatedMovement {
            flags: self.flags,
            location: self.location.vector,
            rotation: self.rotation,
            linear_velocity: self.linear_velocity.vector,
            angular_velocity: self.angular_velocity.map(|value| value.vector),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    MissingAngularVelocity,
    UnexpectedAngularVelocity,
    RotationLevelMismatch,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingAngularVelocity => {
                formatter.write_str("flag bit 1 requires an angular velocity payload")
            }
            Self::UnexpectedAngularVelocity => {
                formatter.write_str("angular velocity payload requires flag bit 1")
            }
            Self::RotationLevelMismatch => {
                formatter.write_str("raw rotation does not match the rotation level")
            }
        }
    }
}

impl std::error::Error for EncodeError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    InvalidBitLength { byte_len: usize, bit_len: usize },
    NonZeroPadding,
    Truncated { position: usize },
    InvalidBoundedValue { value: u64, maximum: u64 },
    TrailingBits { consumed: usize, bit_len: usize },
    MissingPropertyPayload,
    NonActorContent,
    PackedIntegerOverflow,
    NonCanonicalPackedInteger,
    UnsupportedRepLayoutDebugMarkers,
    UnexpectedRepLayoutCommand { expected: u32, actual: u32 },
    UnexpectedRepLayoutTerminator { actual: u32 },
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
            Self::TrailingBits { consumed, bit_len } => write!(
                formatter,
                "bitstream has trailing bits: consumed {consumed} of {bit_len}"
            ),
            Self::MissingPropertyPayload => {
                formatter.write_str("actor content has no property payload")
            }
            Self::NonActorContent => {
                formatter.write_str("actor content target is not the channel actor")
            }
            Self::PackedIntegerOverflow => formatter.write_str("packed integer overflows u32"),
            Self::NonCanonicalPackedInteger => {
                formatter.write_str("packed integer is not canonically encoded")
            }
            Self::UnsupportedRepLayoutDebugMarkers => {
                formatter.write_str("RepLayout debug markers are not supported")
            }
            Self::UnexpectedRepLayoutCommand { expected, actual } => write!(
                formatter,
                "RepLayout command {actual} does not match expected command {expected}"
            ),
            Self::UnexpectedRepLayoutTerminator { actual } => write!(
                formatter,
                "single-property RepLayout payload has terminator {actual} instead of zero"
            ),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplicatedMovementCodec {
    pub location_level: VectorLevel,
    pub velocity_level: VectorLevel,
    pub rotation_level: RotationLevel,
}

impl ReplicatedMovementCodec {
    pub const fn new(
        location_level: VectorLevel,
        velocity_level: VectorLevel,
        rotation_level: RotationLevel,
    ) -> Self {
        Self {
            location_level,
            velocity_level,
            rotation_level,
        }
    }

    pub const fn from_raw_levels(
        location_level: u8,
        velocity_level: u8,
        rotation_level: u8,
    ) -> Self {
        Self::new(
            VectorLevel::from_raw(location_level),
            VectorLevel::from_raw(velocity_level),
            RotationLevel::from_raw(rotation_level),
        )
    }

    pub fn encode(&self, movement: &ReplicatedMovement) -> Result<EncodedPayload, EncodeError> {
        self.validate_presence(
            movement.flags,
            movement.rotation,
            movement.angular_velocity.is_some(),
        )?;
        let location = self.location_level.quantize(movement.location);
        let linear_velocity = self.velocity_level.quantize(movement.linear_velocity);
        let angular_velocity = movement
            .angular_velocity
            .map(|value| self.velocity_level.quantize(value));
        Ok(self.encode_quantized(
            movement.flags,
            movement.rotation,
            location,
            linear_velocity,
            angular_velocity,
        ))
    }

    pub fn encode_scaled(
        &self,
        movement: &QuantizedMovement,
    ) -> Result<EncodedPayload, EncodeError> {
        self.validate_presence(
            movement.flags,
            movement.rotation,
            movement.angular_velocity.is_some(),
        )?;
        let location = self.location_level.quantize_scaled(movement.location);
        let linear_velocity = self
            .velocity_level
            .quantize_scaled(movement.linear_velocity);
        let angular_velocity = movement
            .angular_velocity
            .map(|value| self.velocity_level.quantize_scaled(value));
        Ok(self.encode_quantized(
            movement.flags,
            movement.rotation,
            location,
            linear_velocity,
            angular_velocity,
        ))
    }

    pub fn encode_hero_replayout_actor_content(
        &self,
        movement: &ReplicatedMovement,
    ) -> Result<EncodedPayload, EncodeError> {
        self.encode(movement).map(Self::wrap_hero_replayout)
    }

    pub fn encode_scaled_hero_replayout_actor_content(
        &self,
        movement: &QuantizedMovement,
    ) -> Result<EncodedPayload, EncodeError> {
        self.encode_scaled(movement).map(Self::wrap_hero_replayout)
    }

    pub fn decode(&self, data: &[u8], bit_len: usize) -> Result<DecodedPayload, DecodeError> {
        let mut reader = BitReader::new(data, bit_len)?;
        let decoded = self.read_payload(&mut reader)?;
        reader.finish()?;
        Ok(decoded)
    }

    pub fn decode_hero_replayout_actor_content(
        &self,
        data: &[u8],
        bit_len: usize,
    ) -> Result<DecodedPayload, DecodeError> {
        let mut content = BitReader::new(data, bit_len)?;
        if !content.bit()? {
            return Err(DecodeError::MissingPropertyPayload);
        }
        if !content.bit()? {
            return Err(DecodeError::NonActorContent);
        }
        let layout_bit_len = content.packed()? as usize;
        let layout_data = content.bitstream(layout_bit_len)?;
        content.finish()?;

        let mut layout = BitReader::new(&layout_data, layout_bit_len)?;
        if layout.bit()? {
            return Err(DecodeError::UnsupportedRepLayoutDebugMarkers);
        }
        let actual = layout.packed()?;
        if actual != HERO_TWINBLAST_REP_MOVEMENT_WIRE_HANDLE {
            return Err(DecodeError::UnexpectedRepLayoutCommand {
                expected: HERO_TWINBLAST_REP_MOVEMENT_WIRE_HANDLE,
                actual,
            });
        }
        let decoded = self.read_payload(&mut layout)?;
        let terminator = layout.packed()?;
        if terminator != 0 {
            return Err(DecodeError::UnexpectedRepLayoutTerminator { actual: terminator });
        }
        layout.finish()?;
        Ok(decoded)
    }

    fn read_payload(&self, reader: &mut BitReader<'_>) -> Result<DecodedPayload, DecodeError> {
        let flags = reader.bits(2)? as u8;
        let location = read_vector(reader, self.location_level)?;
        let rotation = read_rotation(reader, self.rotation_level)?;
        let linear_velocity = read_vector(reader, self.velocity_level)?;
        let angular_velocity = if flags & 2 != 0 {
            Some(read_vector(reader, self.velocity_level)?)
        } else {
            None
        };
        Ok(DecodedPayload {
            flags,
            location,
            rotation,
            linear_velocity,
            angular_velocity,
        })
    }

    fn wrap_hero_replayout(inner: EncodedPayload) -> EncodedPayload {
        let inner_bit_len = inner.bit_len();
        let mut layout = BitWriter::default();
        layout.bit(false);
        layout.packed(HERO_TWINBLAST_REP_MOVEMENT_WIRE_HANDLE);
        layout.append(inner.bytes(), inner_bit_len);
        layout.packed(0);

        let mut content = BitWriter::default();
        content.bit(true);
        content.bit(true);
        content.packed(layout.position as u32);
        content.append(&layout.bytes, layout.position);
        EncodedPayload {
            location: inner.location,
            linear_velocity: inner.linear_velocity,
            angular_velocity: inner.angular_velocity,
            bytes: content.bytes,
            bit_len: content.position,
        }
    }

    fn validate_presence(
        &self,
        flags: u8,
        rotation: RawRotation,
        has_angular_velocity: bool,
    ) -> Result<(), EncodeError> {
        match (flags & 2 != 0, has_angular_velocity) {
            (true, false) => return Err(EncodeError::MissingAngularVelocity),
            (false, true) => return Err(EncodeError::UnexpectedAngularVelocity),
            _ => {}
        }
        let rotation_matches = match self.rotation_level.raw() {
            0 => matches!(rotation, RawRotation::Bytes(_)),
            1 => matches!(rotation, RawRotation::Shorts(_)),
            _ => matches!(rotation, RawRotation::None),
        };
        if !rotation_matches {
            return Err(EncodeError::RotationLevelMismatch);
        }
        Ok(())
    }

    fn encode_quantized(
        &self,
        flags: u8,
        rotation: RawRotation,
        location: Quantization,
        linear_velocity: Quantization,
        angular_velocity: Option<Quantization>,
    ) -> EncodedPayload {
        let mut writer = BitWriter::default();
        writer.bits(u64::from(flags & 3), 2);
        write_vector(&mut writer, location, self.location_level);
        write_rotation(&mut writer, rotation);
        write_vector(&mut writer, linear_velocity, self.velocity_level);
        if let Some(value) = angular_velocity.as_ref() {
            write_vector(&mut writer, *value, self.velocity_level);
        }
        EncodedPayload {
            location,
            linear_velocity,
            angular_velocity,
            bytes: writer.bytes,
            bit_len: writer.position,
        }
    }
}

fn quantize_float(vector: [f32; 3], level: VectorLevel) -> Quantization {
    let scale = level.scale();
    let mut scaled = [0.0_f32; 3];
    for (output, input) in scaled.iter_mut().zip(vector) {
        *output = input * scale;
        if !output.is_finite() {
            return quantize_scaled([0; 3], level, Some(QuantizationError::NonFinite));
        }
    }

    let mut requested = [0_i32; 3];
    let mut error = None;
    for (output, input) in requested.iter_mut().zip(scaled) {
        let clamped = input.clamp(SCALED_CLAMP_MIN, SCALED_CLAMP_MAX);
        if clamped != input {
            error = Some(QuantizationError::Saturated);
        }
        *output = cvtss2si(clamped + clamped + 0.5) >> 1;
    }
    quantize_scaled(requested, level, error)
}

fn cvtss2si(value: f32) -> i32 {
    if !value.is_finite() || value >= 2_147_483_648.0 || value < -2_147_483_648.0 {
        i32::MIN
    } else {
        value.round_ties_even() as i32
    }
}

fn quantize_scaled(
    requested: [i32; 3],
    level: VectorLevel,
    mut error: Option<QuantizationError>,
) -> Quantization {
    let maximum = requested.iter().fold(0_u64, |current, value| {
        current.max((i64::from(*value)).unsigned_abs())
    });
    let bits_required = if maximum == 0 {
        0
    } else {
        63 - (maximum * 2 + 1).leading_zeros()
    };
    let size = bits_required.clamp(1, level.max_bits());
    let header = (size - 1) as u8;
    let bias = 1_i64 << (u32::from(header) + 1);
    let component_maximum = 1_u64 << (u32::from(header) + 2);
    let mut raw = [0_u32; 3];

    for (output, value) in raw.iter_mut().zip(requested) {
        let mut encoded = i64::from(value) + bias;
        if encoded < 0 || encoded >= component_maximum as i64 {
            error = Some(QuantizationError::Saturated);
            encoded = encoded.clamp(0, component_maximum as i64 - 1);
        }
        *output = encoded as u32;
    }

    Quantization {
        requested,
        raw,
        header,
        error,
    }
}

fn dequantize_scaled(scaled: [i32; 3], level: VectorLevel) -> [f32; 3] {
    match level {
        VectorLevel::Level0 => scaled.map(|value| value as f32),
        _ => scaled.map(|value| value as f32 * level.inverse_scale()),
    }
}

fn write_vector(writer: &mut BitWriter, value: Quantization, level: VectorLevel) {
    writer.bounded(u64::from(value.header), u64::from(level.max_bits()));
    let component_maximum = 1_u64 << (u32::from(value.header) + 2);
    for raw in value.raw {
        writer.bounded(u64::from(raw), component_maximum);
    }
}

fn read_vector(
    reader: &mut BitReader<'_>,
    level: VectorLevel,
) -> Result<DecodedVector, DecodeError> {
    let header = reader.bounded(u64::from(level.max_bits()))? as u8;
    let bias = 1_i64 << (u32::from(header) + 1);
    let component_maximum = 1_u64 << (u32::from(header) + 2);
    let mut scaled = [0_i32; 3];
    for value in &mut scaled {
        *value = (reader.bounded(component_maximum)? as i64 - bias) as i32;
    }
    Ok(DecodedVector {
        scaled,
        vector: dequantize_scaled(scaled, level),
        header,
    })
}

fn write_rotation(writer: &mut BitWriter, rotation: RawRotation) {
    match rotation {
        RawRotation::Bytes(raw) => {
            for value in raw {
                writer.bit(value != 0);
                if value != 0 {
                    writer.bits(u64::from(value), 8);
                }
            }
        }
        RawRotation::Shorts(raw) => {
            for value in raw {
                writer.bit(value != 0);
                if value != 0 {
                    writer.bits(u64::from(value), 16);
                }
            }
        }
        RawRotation::None => {}
    }
}

fn read_rotation(
    reader: &mut BitReader<'_>,
    level: RotationLevel,
) -> Result<RawRotation, DecodeError> {
    match level.raw() {
        0 => {
            let mut raw = [0_u8; 3];
            for value in &mut raw {
                if reader.bit()? {
                    *value = reader.bits(8)? as u8;
                }
            }
            Ok(RawRotation::Bytes(raw))
        }
        1 => {
            let mut raw = [0_u16; 3];
            for value in &mut raw {
                if reader.bit()? {
                    *value = reader.bits(16)? as u16;
                }
            }
            Ok(RawRotation::Shorts(raw))
        }
        _ => Ok(RawRotation::None),
    }
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    position: usize,
}

impl BitWriter {
    fn bit(&mut self, value: bool) {
        if self.position % 8 == 0 {
            self.bytes.push(0);
        }
        if value {
            self.bytes[self.position / 8] |= 1 << (self.position % 8);
        }
        self.position += 1;
    }

    fn bits(&mut self, value: u64, count: u32) {
        for bit in 0..count {
            self.bit(value & (1_u64 << bit) != 0);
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
            self.bits(u64::from(encoded), 8);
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
}

struct BitReader<'a> {
    data: &'a [u8],
    bit_len: usize,
    position: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], bit_len: usize) -> Result<Self, DecodeError> {
        if bit_len > data.len().saturating_mul(8) || data.len() != bit_len.div_ceil(8) {
            return Err(DecodeError::InvalidBitLength {
                byte_len: data.len(),
                bit_len,
            });
        }
        if bit_len % 8 != 0 && data.last().is_some_and(|last| last >> (bit_len % 8) != 0) {
            return Err(DecodeError::NonZeroPadding);
        }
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
            let encoded = self.bits(8)? as u8;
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

    fn bitstream(&mut self, bit_len: usize) -> Result<Vec<u8>, DecodeError> {
        if bit_len > self.bit_len - self.position {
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
        Ok(bytes)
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
