#![forbid(unsafe_code)]

pub const SCALED_CLAMP_MIN: f32 = -1_073_741_824.0;
pub const SCALED_CLAMP_MAX: f32 = f32::from_bits(0x4e7f_ffff);

const MAX_PACKED_BYTES: usize = 13;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedVector {
    pub quantization: Quantization,
    bytes: [u8; MAX_PACKED_BYTES],
    bit_len: u8,
}

impl PackedVector {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.bit_len).div_ceil(8)]
    }

    pub fn bit_len(&self) -> usize {
        usize::from(self.bit_len)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecodedVector {
    pub scaled: [i32; 3],
    pub vector: [f32; 3],
    pub header: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    InvalidBitLength,
    NonZeroPadding,
    Truncated,
    InvalidBoundedValue,
    TrailingBits,
}

#[derive(Clone, Copy)]
struct Codec {
    scale: f32,
    inverse_scale: f32,
    max_bits: u32,
}

const NET_QUANTIZE_10: Codec = Codec {
    scale: 10.0,
    inverse_scale: 0.1,
    max_bits: 24,
};

const NET_QUANTIZE_100: Codec = Codec {
    scale: 100.0,
    inverse_scale: 0.01,
    max_bits: 30,
};

pub struct VectorNetQuantize10;

impl VectorNetQuantize10 {
    pub const SCALE: f32 = 10.0;
    pub const INVERSE_SCALE: f32 = 0.1;
    pub const MAX_BITS: u32 = 24;
    pub const MIN_SCALED: i32 = -(1 << 24);
    pub const MAX_SCALED: i32 = (1 << 24) - 1;

    pub fn quantize(vector: [f32; 3]) -> Quantization {
        quantize_float(vector, NET_QUANTIZE_10)
    }

    pub fn quantize_scaled(scaled: [i32; 3]) -> Quantization {
        quantize_scaled(scaled, NET_QUANTIZE_10, None)
    }

    pub fn dequantize(scaled: [i32; 3]) -> [f32; 3] {
        dequantize_scaled(scaled, NET_QUANTIZE_10)
    }

    pub fn encode(vector: [f32; 3]) -> PackedVector {
        encode_quantization(Self::quantize(vector), NET_QUANTIZE_10)
    }

    pub fn encode_scaled(scaled: [i32; 3]) -> PackedVector {
        encode_quantization(Self::quantize_scaled(scaled), NET_QUANTIZE_10)
    }

    pub fn decode(bytes: &[u8], bit_len: usize) -> Result<DecodedVector, DecodeError> {
        decode_vector(bytes, bit_len, NET_QUANTIZE_10)
    }
}

pub struct VectorNetQuantize100;

impl VectorNetQuantize100 {
    pub const SCALE: f32 = 100.0;
    pub const INVERSE_SCALE: f32 = 0.01;
    pub const MAX_BITS: u32 = 30;
    pub const MIN_SCALED: i32 = -(1 << 30);
    pub const MAX_SCALED: i32 = (1 << 30) - 1;

    pub fn quantize(vector: [f32; 3]) -> Quantization {
        quantize_float(vector, NET_QUANTIZE_100)
    }

    pub fn quantize_scaled(scaled: [i32; 3]) -> Quantization {
        quantize_scaled(scaled, NET_QUANTIZE_100, None)
    }

    pub fn dequantize(scaled: [i32; 3]) -> [f32; 3] {
        dequantize_scaled(scaled, NET_QUANTIZE_100)
    }

    pub fn encode(vector: [f32; 3]) -> PackedVector {
        encode_quantization(Self::quantize(vector), NET_QUANTIZE_100)
    }

    pub fn encode_scaled(scaled: [i32; 3]) -> PackedVector {
        encode_quantization(Self::quantize_scaled(scaled), NET_QUANTIZE_100)
    }

    pub fn decode(bytes: &[u8], bit_len: usize) -> Result<DecodedVector, DecodeError> {
        decode_vector(bytes, bit_len, NET_QUANTIZE_100)
    }
}

fn quantize_float(vector: [f32; 3], codec: Codec) -> Quantization {
    let mut scaled = [0.0_f32; 3];
    for (output, input) in scaled.iter_mut().zip(vector) {
        *output = input * codec.scale;
        if !output.is_finite() {
            return quantize_scaled([0; 3], codec, Some(QuantizationError::NonFinite));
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
    quantize_scaled(requested, codec, error)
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
    codec: Codec,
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
    let size = bits_required.clamp(1, codec.max_bits);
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

fn dequantize_scaled(scaled: [i32; 3], codec: Codec) -> [f32; 3] {
    scaled.map(|value| value as f32 * codec.inverse_scale)
}

fn encode_quantization(quantization: Quantization, codec: Codec) -> PackedVector {
    let component_maximum = 1_u64 << (u32::from(quantization.header) + 2);
    let mut writer = BitWriter::default();
    writer.bounded(u64::from(quantization.header), codec.max_bits.into());
    for value in quantization.raw {
        writer.bounded(u64::from(value), component_maximum);
    }
    PackedVector {
        quantization,
        bytes: writer.bytes,
        bit_len: writer.position as u8,
    }
}

fn decode_vector(bytes: &[u8], bit_len: usize, codec: Codec) -> Result<DecodedVector, DecodeError> {
    if bit_len > bytes.len() * 8 || bytes.len() != bit_len.div_ceil(8) {
        return Err(DecodeError::InvalidBitLength);
    }
    if bit_len % 8 != 0 && bytes.last().is_some_and(|last| last >> (bit_len % 8) != 0) {
        return Err(DecodeError::NonZeroPadding);
    }

    let mut reader = BitReader {
        bytes,
        bit_len,
        position: 0,
    };
    let header = reader.bounded(codec.max_bits.into())? as u8;
    let bias = 1_i64 << (u32::from(header) + 1);
    let component_maximum = 1_u64 << (u32::from(header) + 2);
    let mut scaled = [0_i32; 3];
    for value in &mut scaled {
        *value = (reader.bounded(component_maximum)? as i64 - bias) as i32;
    }
    if reader.position != bit_len {
        return Err(DecodeError::TrailingBits);
    }

    Ok(DecodedVector {
        scaled,
        vector: dequantize_scaled(scaled, codec),
        header,
    })
}

#[derive(Clone)]
struct BitWriter {
    bytes: [u8; MAX_PACKED_BYTES],
    position: usize,
}

impl Default for BitWriter {
    fn default() -> Self {
        Self {
            bytes: [0; MAX_PACKED_BYTES],
            position: 0,
        }
    }
}

impl BitWriter {
    fn bit(&mut self, value: bool) {
        assert!(self.position < MAX_PACKED_BYTES * 8);
        if value {
            self.bytes[self.position / 8] |= 1 << (self.position % 8);
        }
        self.position += 1;
    }

    fn bounded(&mut self, value: u64, maximum: u64) {
        assert!(value < maximum);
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
}

struct BitReader<'a> {
    bytes: &'a [u8],
    bit_len: usize,
    position: usize,
}

impl BitReader<'_> {
    fn bit(&mut self) -> Result<u8, DecodeError> {
        if self.position >= self.bit_len {
            return Err(DecodeError::Truncated);
        }
        let value = (self.bytes[self.position / 8] >> (self.position % 8)) & 1;
        self.position += 1;
        Ok(value)
    }

    fn bounded(&mut self, maximum: u64) -> Result<u64, DecodeError> {
        let mut value = 0_u64;
        let mut accumulated = 0_u64;
        let mut mask = 1_u64;
        while mask != 0 && mask + accumulated < maximum {
            if self.bit()? != 0 {
                value |= mask;
                accumulated += mask;
            }
            mask <<= 1;
        }
        if value >= maximum {
            return Err(DecodeError::InvalidBoundedValue);
        }
        Ok(value)
    }
}
