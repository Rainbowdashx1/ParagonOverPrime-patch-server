const SHA256_INITIAL_STATE: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

const SHA256_ROUND_CONSTANTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&(data.len() as u64).wrapping_mul(8).to_be_bytes());

    let mut state = SHA256_INITIAL_STATE;
    for block in padded.chunks_exact(64) {
        let mut words = [0_u32; 64];
        for (index, bytes) in block.chunks_exact(4).enumerate() {
            words[index] = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        for index in 16..64 {
            let sigma0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let sigma1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(sigma0)
                .wrapping_add(words[index - 7])
                .wrapping_add(sigma1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for index in 0..64 {
            let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ ((!e) & g);
            let temporary1 = h
                .wrapping_add(sum1)
                .wrapping_add(choice)
                .wrapping_add(SHA256_ROUND_CONSTANTS[index])
                .wrapping_add(words[index]);
            let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let temporary2 = sum0.wrapping_add(majority);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temporary1);
            d = c;
            c = b;
            b = a;
            a = temporary1.wrapping_add(temporary2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    let mut digest = [0_u8; 32];
    for (index, word) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&(data.len() as u64).wrapping_mul(8).to_be_bytes());

    let mut state = [
        0x67452301_u32,
        0xefcdab89,
        0x98badcfe,
        0x10325476,
        0xc3d2e1f0,
    ];
    for block in padded.chunks_exact(64) {
        let mut words = [0_u32; 80];
        for (index, bytes) in block.chunks_exact(4).enumerate() {
            words[index] = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        for index in 16..80 {
            words[index] =
                (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16])
                    .rotate_left(1);
        }

        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (index, word) in words.iter().enumerate() {
            let (mix, constant) = match index {
                0..=19 => ((b & c) ^ ((!b) & d), 0x5a827999),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1),
                40..=59 => ((b & c) ^ (b & d) ^ (c & d), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let temporary = a
                .rotate_left(5)
                .wrapping_add(mix)
                .wrapping_add(e)
                .wrapping_add(constant)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temporary;
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
    }

    let mut digest = [0_u8; 20];
    for (index, word) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

pub fn hmac_sha1(key: &[u8], data: &[u8]) -> [u8; 20] {
    let mut key_block = [0_u8; 64];
    if key.len() > key_block.len() {
        key_block[..20].copy_from_slice(&sha1(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut inner_pad = [0x36_u8; 64];
    let mut outer_pad = [0x5c_u8; 64];
    for index in 0..64 {
        inner_pad[index] ^= key_block[index];
        outer_pad[index] ^= key_block[index];
    }

    let mut inner = Vec::with_capacity(64 + data.len());
    inner.extend_from_slice(&inner_pad);
    inner.extend_from_slice(data);
    let inner_digest = sha1(&inner);

    let mut outer = Vec::with_capacity(64 + inner_digest.len());
    outer.extend_from_slice(&outer_pad);
    outer.extend_from_slice(&inner_digest);
    sha1(&outer)
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut key_block = [0_u8; 64];
    if key.len() > key_block.len() {
        key_block[..32].copy_from_slice(&sha256(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut inner_pad = [0x36_u8; 64];
    let mut outer_pad = [0x5c_u8; 64];
    for index in 0..64 {
        inner_pad[index] ^= key_block[index];
        outer_pad[index] ^= key_block[index];
    }

    let mut inner = Vec::with_capacity(64 + data.len());
    inner.extend_from_slice(&inner_pad);
    inner.extend_from_slice(data);
    let inner_digest = sha256(&inner);

    let mut outer = Vec::with_capacity(64 + inner_digest.len());
    outer.extend_from_slice(&outer_pad);
    outer.extend_from_slice(&inner_digest);
    sha256(&outer)
}

pub fn pbkdf2_hmac_sha1(
    password: &[u8],
    salt: &[u8],
    iterations: u32,
    output_len: usize,
) -> Vec<u8> {
    assert!(iterations > 0, "PBKDF2 requires at least one iteration");
    let block_count = output_len / 20 + usize::from(output_len % 20 != 0);
    assert!(
        block_count <= u32::MAX as usize,
        "PBKDF2 output is too long"
    );

    let mut output = Vec::with_capacity(output_len);
    for block_index in 1..=block_count {
        let mut initial_input = Vec::with_capacity(salt.len() + 4);
        initial_input.extend_from_slice(salt);
        initial_input.extend_from_slice(&(block_index as u32).to_be_bytes());

        let mut u = hmac_sha1(password, &initial_input);
        let mut accumulator = u;
        for _ in 1..iterations {
            u = hmac_sha1(password, &u);
            for (byte, next) in accumulator.iter_mut().zip(u.iter()) {
                *byte ^= next;
            }
        }

        let remaining = output_len - output.len();
        let take = remaining.min(20);
        output.extend_from_slice(&accumulator[..take]);
    }
    output
}

pub fn pbkdf2_hmac_sha256(
    password: &[u8],
    salt: &[u8],
    iterations: u32,
    output_len: usize,
) -> Vec<u8> {
    assert!(iterations > 0, "PBKDF2 requires at least one iteration");
    let block_count = output_len / 32 + usize::from(output_len % 32 != 0);
    assert!(
        block_count <= u32::MAX as usize,
        "PBKDF2 output is too long"
    );

    let mut output = Vec::with_capacity(output_len);
    for block_index in 1..=block_count {
        let mut initial_input = Vec::with_capacity(salt.len() + 4);
        initial_input.extend_from_slice(salt);
        initial_input.extend_from_slice(&(block_index as u32).to_be_bytes());

        let mut u = hmac_sha256(password, &initial_input);
        let mut accumulator = u;
        for _ in 1..iterations {
            u = hmac_sha256(password, &u);
            for (byte, next) in accumulator.iter_mut().zip(u.iter()) {
                *byte ^= next;
            }
        }

        let remaining = output_len - output.len();
        let take = remaining.min(32);
        output.extend_from_slice(&accumulator[..take]);
    }
    output
}

const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(data: &[u8]) -> String {
    let mut encoded = String::with_capacity(data.len().div_ceil(3) * 4);
    let mut chunks = data.chunks_exact(3);
    for chunk in &mut chunks {
        let value = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | chunk[2] as u32;
        encoded.push(BASE64_ALPHABET[((value >> 18) & 0x3f) as usize] as char);
        encoded.push(BASE64_ALPHABET[((value >> 12) & 0x3f) as usize] as char);
        encoded.push(BASE64_ALPHABET[((value >> 6) & 0x3f) as usize] as char);
        encoded.push(BASE64_ALPHABET[(value & 0x3f) as usize] as char);
    }

    match chunks.remainder() {
        [first] => {
            encoded.push(BASE64_ALPHABET[(first >> 2) as usize] as char);
            encoded.push(BASE64_ALPHABET[((first & 0x03) << 4) as usize] as char);
            encoded.push('=');
            encoded.push('=');
        }
        [first, second] => {
            encoded.push(BASE64_ALPHABET[(first >> 2) as usize] as char);
            encoded.push(BASE64_ALPHABET[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
            encoded.push(BASE64_ALPHABET[((second & 0x0f) << 2) as usize] as char);
            encoded.push('=');
        }
        [] => {}
        _ => unreachable!(),
    }
    encoded
}

pub fn base64_decode(encoded: &str) -> Result<Vec<u8>, String> {
    let input = encoded.as_bytes();
    if input.len() % 4 != 0 {
        return Err("base64 input length must be a multiple of four".into());
    }

    let mut output = Vec::with_capacity(input.len() / 4 * 3);
    for (chunk_index, chunk) in input.chunks_exact(4).enumerate() {
        let position = chunk_index * 4;
        let is_last = position + 4 == input.len();
        let first = decode_base64_value(chunk[0])
            .ok_or_else(|| format!("invalid base64 character at byte {position}"))?;
        let second = decode_base64_value(chunk[1])
            .ok_or_else(|| format!("invalid base64 character at byte {}", position + 1))?;

        if chunk[2] == b'=' {
            if chunk[3] != b'=' || !is_last {
                return Err("invalid base64 padding".into());
            }
            if second & 0x0f != 0 {
                return Err("non-canonical base64 trailing bits".into());
            }
            output.push((first << 2) | (second >> 4));
            continue;
        }

        let third = decode_base64_value(chunk[2])
            .ok_or_else(|| format!("invalid base64 character at byte {}", position + 2))?;
        output.push((first << 2) | (second >> 4));
        output.push((second << 4) | (third >> 2));

        if chunk[3] == b'=' {
            if !is_last {
                return Err("invalid base64 padding".into());
            }
            if third & 0x03 != 0 {
                return Err("non-canonical base64 trailing bits".into());
            }
            continue;
        }

        let fourth = decode_base64_value(chunk[3])
            .ok_or_else(|| format!("invalid base64 character at byte {}", position + 3))?;
        output.push((third << 6) | fourth);
    }
    Ok(output)
}

fn decode_base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

const AES_S_BOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

const AES_INVERSE_S_BOX: [u8; 256] = [
    0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
    0x7c, 0xe3, 0x39, 0x82, 0x9b, 0x2f, 0xff, 0x87, 0x34, 0x8e, 0x43, 0x44, 0xc4, 0xde, 0xe9, 0xcb,
    0x54, 0x7b, 0x94, 0x32, 0xa6, 0xc2, 0x23, 0x3d, 0xee, 0x4c, 0x95, 0x0b, 0x42, 0xfa, 0xc3, 0x4e,
    0x08, 0x2e, 0xa1, 0x66, 0x28, 0xd9, 0x24, 0xb2, 0x76, 0x5b, 0xa2, 0x49, 0x6d, 0x8b, 0xd1, 0x25,
    0x72, 0xf8, 0xf6, 0x64, 0x86, 0x68, 0x98, 0x16, 0xd4, 0xa4, 0x5c, 0xcc, 0x5d, 0x65, 0xb6, 0x92,
    0x6c, 0x70, 0x48, 0x50, 0xfd, 0xed, 0xb9, 0xda, 0x5e, 0x15, 0x46, 0x57, 0xa7, 0x8d, 0x9d, 0x84,
    0x90, 0xd8, 0xab, 0x00, 0x8c, 0xbc, 0xd3, 0x0a, 0xf7, 0xe4, 0x58, 0x05, 0xb8, 0xb3, 0x45, 0x06,
    0xd0, 0x2c, 0x1e, 0x8f, 0xca, 0x3f, 0x0f, 0x02, 0xc1, 0xaf, 0xbd, 0x03, 0x01, 0x13, 0x8a, 0x6b,
    0x3a, 0x91, 0x11, 0x41, 0x4f, 0x67, 0xdc, 0xea, 0x97, 0xf2, 0xcf, 0xce, 0xf0, 0xb4, 0xe6, 0x73,
    0x96, 0xac, 0x74, 0x22, 0xe7, 0xad, 0x35, 0x85, 0xe2, 0xf9, 0x37, 0xe8, 0x1c, 0x75, 0xdf, 0x6e,
    0x47, 0xf1, 0x1a, 0x71, 0x1d, 0x29, 0xc5, 0x89, 0x6f, 0xb7, 0x62, 0x0e, 0xaa, 0x18, 0xbe, 0x1b,
    0xfc, 0x56, 0x3e, 0x4b, 0xc6, 0xd2, 0x79, 0x20, 0x9a, 0xdb, 0xc0, 0xfe, 0x78, 0xcd, 0x5a, 0xf4,
    0x1f, 0xdd, 0xa8, 0x33, 0x88, 0x07, 0xc7, 0x31, 0xb1, 0x12, 0x10, 0x59, 0x27, 0x80, 0xec, 0x5f,
    0x60, 0x51, 0x7f, 0xa9, 0x19, 0xb5, 0x4a, 0x0d, 0x2d, 0xe5, 0x7a, 0x9f, 0x93, 0xc9, 0x9c, 0xef,
    0xa0, 0xe0, 0x3b, 0x4d, 0xae, 0x2a, 0xf5, 0xb0, 0xc8, 0xeb, 0xbb, 0x3c, 0x83, 0x53, 0x99, 0x61,
    0x17, 0x2b, 0x04, 0x7e, 0xba, 0x77, 0xd6, 0x26, 0xe1, 0x69, 0x14, 0x63, 0x55, 0x21, 0x0c, 0x7d,
];

const AES_ROUND_CONSTANTS: [u32; 8] = [
    0x00000000, 0x01000000, 0x02000000, 0x04000000, 0x08000000, 0x10000000, 0x20000000, 0x40000000,
];

struct Aes256 {
    round_keys: [u32; 60],
}

impl Aes256 {
    fn new(key: &[u8; 32]) -> Self {
        let mut round_keys = [0_u32; 60];
        for index in 0..8 {
            round_keys[index] = u32::from_be_bytes([
                key[index * 4],
                key[index * 4 + 1],
                key[index * 4 + 2],
                key[index * 4 + 3],
            ]);
        }
        for index in 8..60 {
            let mut temporary = round_keys[index - 1];
            if index % 8 == 0 {
                temporary = aes_sub_word(temporary.rotate_left(8)) ^ AES_ROUND_CONSTANTS[index / 8];
            } else if index % 8 == 4 {
                temporary = aes_sub_word(temporary);
            }
            round_keys[index] = round_keys[index - 8] ^ temporary;
        }
        Self { round_keys }
    }

    fn encrypt_block(&self, block: &[u8; 16]) -> [u8; 16] {
        let mut state = *block;
        self.add_round_key(&mut state, 0);
        for round in 1..14 {
            aes_substitute_bytes(&mut state);
            aes_shift_rows(&mut state, false);
            aes_mix_columns(&mut state, false);
            self.add_round_key(&mut state, round);
        }
        aes_substitute_bytes(&mut state);
        aes_shift_rows(&mut state, false);
        self.add_round_key(&mut state, 14);
        state
    }

    fn decrypt_block(&self, block: &[u8; 16]) -> [u8; 16] {
        let mut state = *block;
        self.add_round_key(&mut state, 14);
        for round in (1..14).rev() {
            aes_shift_rows(&mut state, true);
            aes_inverse_substitute_bytes(&mut state);
            self.add_round_key(&mut state, round);
            aes_mix_columns(&mut state, true);
        }
        aes_shift_rows(&mut state, true);
        aes_inverse_substitute_bytes(&mut state);
        self.add_round_key(&mut state, 0);
        state
    }

    fn add_round_key(&self, state: &mut [u8; 16], round: usize) {
        for column in 0..4 {
            let key = self.round_keys[round * 4 + column].to_be_bytes();
            for row in 0..4 {
                state[column * 4 + row] ^= key[row];
            }
        }
    }
}

pub fn aes_256_encrypt_block(key: &[u8; 32], block: &[u8; 16]) -> [u8; 16] {
    Aes256::new(key).encrypt_block(block)
}

pub fn aes_256_decrypt_block(key: &[u8; 32], block: &[u8; 16]) -> [u8; 16] {
    Aes256::new(key).decrypt_block(block)
}

pub fn aes_256_cbc_encrypt(key: &[u8; 32], iv: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    let aes = Aes256::new(key);
    let padding_length = 16 - plaintext.len() % 16;
    let mut padded = Vec::with_capacity(plaintext.len() + padding_length);
    padded.extend_from_slice(plaintext);
    padded.resize(plaintext.len() + padding_length, padding_length as u8);

    let mut previous = *iv;
    let mut ciphertext = Vec::with_capacity(padded.len());
    for chunk in padded.chunks_exact(16) {
        let mut block = [0_u8; 16];
        for index in 0..16 {
            block[index] = chunk[index] ^ previous[index];
        }
        let encrypted = aes.encrypt_block(&block);
        ciphertext.extend_from_slice(&encrypted);
        previous = encrypted;
    }
    ciphertext
}

pub fn aes_256_cbc_decrypt(
    key: &[u8; 32],
    iv: &[u8; 16],
    ciphertext: &[u8],
) -> Result<Vec<u8>, String> {
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err("AES-CBC ciphertext must be a non-empty multiple of 16 bytes".into());
    }

    let aes = Aes256::new(key);
    let mut previous = *iv;
    let mut plaintext = Vec::with_capacity(ciphertext.len());
    for chunk in ciphertext.chunks_exact(16) {
        let mut encrypted = [0_u8; 16];
        encrypted.copy_from_slice(chunk);
        let decrypted = aes.decrypt_block(&encrypted);
        for index in 0..16 {
            plaintext.push(decrypted[index] ^ previous[index]);
        }
        previous = encrypted;
    }

    let padding_length = plaintext[plaintext.len() - 1] as usize;
    if padding_length == 0 || padding_length > 16 {
        return Err("invalid PKCS#7 padding".into());
    }
    let mut padding_difference = 0_u8;
    for byte in &plaintext[plaintext.len() - padding_length..] {
        padding_difference |= byte ^ padding_length as u8;
    }
    if padding_difference != 0 {
        return Err("invalid PKCS#7 padding".into());
    }
    plaintext.truncate(plaintext.len() - padding_length);
    Ok(plaintext)
}

fn aes_sub_word(word: u32) -> u32 {
    let bytes = word.to_be_bytes();
    u32::from_be_bytes([
        AES_S_BOX[bytes[0] as usize],
        AES_S_BOX[bytes[1] as usize],
        AES_S_BOX[bytes[2] as usize],
        AES_S_BOX[bytes[3] as usize],
    ])
}

fn aes_substitute_bytes(state: &mut [u8; 16]) {
    for byte in state {
        *byte = AES_S_BOX[*byte as usize];
    }
}

fn aes_inverse_substitute_bytes(state: &mut [u8; 16]) {
    for byte in state {
        *byte = AES_INVERSE_S_BOX[*byte as usize];
    }
}

fn aes_shift_rows(state: &mut [u8; 16], inverse: bool) {
    let original = *state;
    for row in 0..4 {
        for column in 0..4 {
            let source_column = if inverse {
                (column + 4 - row) % 4
            } else {
                (column + row) % 4
            };
            state[column * 4 + row] = original[source_column * 4 + row];
        }
    }
}

fn aes_mix_columns(state: &mut [u8; 16], inverse: bool) {
    for column in 0..4 {
        let offset = column * 4;
        let a = [
            state[offset],
            state[offset + 1],
            state[offset + 2],
            state[offset + 3],
        ];
        if inverse {
            state[offset] = aes_gf_multiply(a[0], 14)
                ^ aes_gf_multiply(a[1], 11)
                ^ aes_gf_multiply(a[2], 13)
                ^ aes_gf_multiply(a[3], 9);
            state[offset + 1] = aes_gf_multiply(a[0], 9)
                ^ aes_gf_multiply(a[1], 14)
                ^ aes_gf_multiply(a[2], 11)
                ^ aes_gf_multiply(a[3], 13);
            state[offset + 2] = aes_gf_multiply(a[0], 13)
                ^ aes_gf_multiply(a[1], 9)
                ^ aes_gf_multiply(a[2], 14)
                ^ aes_gf_multiply(a[3], 11);
            state[offset + 3] = aes_gf_multiply(a[0], 11)
                ^ aes_gf_multiply(a[1], 13)
                ^ aes_gf_multiply(a[2], 9)
                ^ aes_gf_multiply(a[3], 14);
        } else {
            state[offset] = aes_gf_multiply(a[0], 2) ^ aes_gf_multiply(a[1], 3) ^ a[2] ^ a[3];
            state[offset + 1] = a[0] ^ aes_gf_multiply(a[1], 2) ^ aes_gf_multiply(a[2], 3) ^ a[3];
            state[offset + 2] = a[0] ^ a[1] ^ aes_gf_multiply(a[2], 2) ^ aes_gf_multiply(a[3], 3);
            state[offset + 3] = aes_gf_multiply(a[0], 3) ^ a[1] ^ a[2] ^ aes_gf_multiply(a[3], 2);
        }
    }
}

fn aes_gf_multiply(mut a: u8, mut b: u8) -> u8 {
    let mut result = 0_u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            result ^= a;
        }
        let high_bit = a & 0x80;
        a <<= 1;
        if high_bit != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    result
}

pub fn snappy_compress(input: &[u8]) -> Vec<u8> {
    let declared_length =
        u32::try_from(input.len()).expect("Snappy raw input exceeds the u32 length limit");
    let mut output = Vec::new();
    write_snappy_varint(declared_length, &mut output);
    if input.is_empty() {
        return output;
    }

    let length_minus_one = input.len() - 1;
    if input.len() <= 60 {
        output.push(((input.len() - 1) << 2) as u8);
    } else {
        let byte_count = if length_minus_one <= 0xff {
            1
        } else if length_minus_one <= 0xffff {
            2
        } else if length_minus_one <= 0xff_ffff {
            3
        } else {
            4
        };
        output.push(((59 + byte_count) << 2) as u8);
        output.extend_from_slice(&length_minus_one.to_le_bytes()[..byte_count]);
    }
    output.extend_from_slice(input);
    output
}

pub fn snappy_decompress(input: &[u8]) -> Result<Vec<u8>, String> {
    let (expected_length, mut cursor) = read_snappy_varint(input)?;
    let expected_length = expected_length as usize;
    let mut output = Vec::new();

    while cursor < input.len() {
        let tag = input[cursor];
        cursor += 1;
        match tag & 0x03 {
            0 => {
                let length_code = (tag >> 2) as usize;
                let length = if length_code < 60 {
                    length_code + 1
                } else {
                    let byte_count = length_code - 59;
                    let bytes = take_snappy_bytes(input, &mut cursor, byte_count)?;
                    let mut length_minus_one = 0_usize;
                    for (index, byte) in bytes.iter().enumerate() {
                        length_minus_one |= (*byte as usize) << (index * 8);
                    }
                    length_minus_one
                        .checked_add(1)
                        .ok_or_else(|| "Snappy literal length overflow".to_string())?
                };
                ensure_snappy_output_length(&output, expected_length, length)?;
                output.extend_from_slice(take_snappy_bytes(input, &mut cursor, length)?);
            }
            1 => {
                let extra = take_snappy_bytes(input, &mut cursor, 1)?[0];
                let length = 4 + ((tag >> 2) & 0x07) as usize;
                let offset = (((tag as usize) & 0xe0) << 3) | extra as usize;
                append_snappy_copy(&mut output, expected_length, offset, length)?;
            }
            2 => {
                let bytes = take_snappy_bytes(input, &mut cursor, 2)?;
                let length = 1 + (tag >> 2) as usize;
                let offset = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
                append_snappy_copy(&mut output, expected_length, offset, length)?;
            }
            3 => {
                let bytes = take_snappy_bytes(input, &mut cursor, 4)?;
                let length = 1 + (tag >> 2) as usize;
                let offset = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
                append_snappy_copy(&mut output, expected_length, offset, length)?;
            }
            _ => unreachable!(),
        }
    }

    if output.len() != expected_length {
        return Err(format!(
            "Snappy output length mismatch: expected {expected_length}, got {}",
            output.len()
        ));
    }
    Ok(output)
}

fn write_snappy_varint(mut value: u32, output: &mut Vec<u8>) {
    while value >= 0x80 {
        output.push((value as u8 & 0x7f) | 0x80);
        value >>= 7;
    }
    output.push(value as u8);
}

fn read_snappy_varint(input: &[u8]) -> Result<(u32, usize), String> {
    let mut value = 0_u32;
    for index in 0..5 {
        let byte = *input
            .get(index)
            .ok_or_else(|| "truncated Snappy length varint".to_string())?;
        if index == 4 && byte & 0xf0 != 0 {
            return Err("Snappy length varint exceeds 32 bits".into());
        }
        value |= ((byte & 0x7f) as u32) << (index * 7);
        if byte & 0x80 == 0 {
            return Ok((value, index + 1));
        }
    }
    Err("unterminated Snappy length varint".into())
}

fn take_snappy_bytes<'a>(
    input: &'a [u8],
    cursor: &mut usize,
    count: usize,
) -> Result<&'a [u8], String> {
    let end = cursor
        .checked_add(count)
        .ok_or_else(|| "Snappy input position overflow".to_string())?;
    let bytes = input
        .get(*cursor..end)
        .ok_or_else(|| "truncated Snappy tag or literal".to_string())?;
    *cursor = end;
    Ok(bytes)
}

fn ensure_snappy_output_length(
    output: &[u8],
    expected_length: usize,
    additional_length: usize,
) -> Result<(), String> {
    if output.len() > expected_length || additional_length > expected_length - output.len() {
        return Err("Snappy tag exceeds the declared output length".into());
    }
    Ok(())
}

fn append_snappy_copy(
    output: &mut Vec<u8>,
    expected_length: usize,
    offset: usize,
    length: usize,
) -> Result<(), String> {
    if offset == 0 || offset > output.len() {
        return Err("invalid Snappy copy offset".into());
    }
    ensure_snappy_output_length(output, expected_length, length)?;
    for _ in 0..length {
        let byte = output[output.len() - offset];
        output.push(byte);
    }
    Ok(())
}

pub fn derive_static_key_iv() -> ([u8; 32], [u8; 16]) {
    let password = sha256(b"12337014701874018");
    let salt = [1_u8, 2, 3, 4, 5, 6, 7, 8];
    let derived = pbkdf2_hmac_sha1(&password, &salt, 1024, 64);
    let mut key = [0_u8; 32];
    let mut iv = [0_u8; 16];
    key.copy_from_slice(&derived[..32]);
    iv.copy_from_slice(&derived[32..48]);
    (key, iv)
}
