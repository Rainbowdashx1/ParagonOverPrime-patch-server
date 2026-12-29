#![forbid(unsafe_code)]

use crate::movement_rpc::{
    ClientMoveResponsePacked, DecodeError, EncodeError, SERVER_MOVE_PACKED_HANDLE,
    ServerMovePacked, decode_server_move_packed_content_with_max,
    encode_client_move_response_packed_content_with_max,
};
use crate::unreal::{
    DecodedBunch, decode_actor_content_block, encode_connected_identity_packet,
    encode_oodle_uncompressed_packet, encode_unreliable_actor_bunch_on_channel,
};
use std::fmt;

pub const HERO_TWINBLAST_SERIALIZE_INT_MAX: u32 = 50;
pub const MOVEMENT_MAX_PACKET_BYTES: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementDispatcher {
    pawn_channel: u32,
    handle_max: u32,
}

impl MovementDispatcher {
    pub fn new(pawn_channel: u32, handle_max: u32) -> Result<Self, MovementDispatchError> {
        if pawn_channel == 0 || pawn_channel >= 1024 {
            return Err(MovementDispatchError::InvalidPawnChannel { pawn_channel });
        }
        if handle_max <= SERVER_MOVE_PACKED_HANDLE {
            return Err(MovementDispatchError::InvalidHandleMax { handle_max });
        }
        Ok(Self {
            pawn_channel,
            handle_max,
        })
    }

    pub fn pawn_channel(&self) -> u32 {
        self.pawn_channel
    }

    pub fn handle_max(&self) -> u32 {
        self.handle_max
    }

    pub fn decode_server_move_packed_bunch(
        &self,
        bunch: &DecodedBunch,
    ) -> Result<Vec<ServerMovePackedEvent>, MovementDispatchError> {
        self.validate_incoming_bunch(bunch)?;
        let mut events = Vec::new();
        let mut offset = 0;
        while offset < bunch.payload_bit_count {
            let content_index = events.len();
            let remaining_bits = bunch.payload_bit_count - offset;
            let remaining = copy_bitstream(&bunch.payload, offset, remaining_bits);
            let (_, consumed) =
                decode_actor_content_block(&remaining, remaining_bits, false, false).map_err(
                    |message| MovementDispatchError::MalformedContent {
                        content_index,
                        message,
                    },
                )?;
            if consumed == 0 || consumed > remaining_bits {
                return Err(MovementDispatchError::InvalidContentLength {
                    content_index,
                    consumed,
                    available: remaining_bits,
                });
            }
            let content = copy_bitstream(&remaining, 0, consumed);
            let movement =
                decode_server_move_packed_content_with_max(&content, consumed, self.handle_max)
                    .map_err(|error| MovementDispatchError::Rpc {
                        content_index,
                        error,
                    })?;
            events.push(ServerMovePackedEvent {
                channel_index: self.pawn_channel,
                content_index,
                movement,
            });
            offset += consumed;
        }
        Ok(events)
    }

    pub fn encode_client_move_response_packed_bunch(
        &self,
        validated_response: &ClientMoveResponsePacked,
    ) -> Result<EncodedClientMoveResponse, MovementDispatchError> {
        let (content, content_bit_count) = encode_client_move_response_packed_content_with_max(
            validated_response,
            self.handle_max,
        )?;
        let (bunch, bunch_bit_count) = encode_unreliable_actor_bunch_on_channel(
            &content,
            content_bit_count,
            self.pawn_channel,
            MOVEMENT_MAX_PACKET_BYTES,
        )?;
        if bunch.len() > MOVEMENT_MAX_PACKET_BYTES as usize {
            return Err(MovementDispatchError::PacketTooLarge {
                byte_len: bunch.len(),
            });
        }
        Ok(EncodedClientMoveResponse {
            channel_index: self.pawn_channel,
            content,
            content_bit_count,
            bunch,
            bunch_bit_count,
        })
    }

    pub fn encode_client_move_response_packed_oodle_datagram(
        &self,
        validated_response: &ClientMoveResponsePacked,
        packet_sequence: u16,
        ack_sequence: u16,
        history: &[u32],
    ) -> Result<EncodedClientMoveResponseDatagram, MovementDispatchError> {
        let response = self.encode_client_move_response_packed_bunch(validated_response)?;
        let (identity, identity_bit_count) = encode_connected_identity_packet(
            packet_sequence,
            ack_sequence,
            history,
            &response.bunch,
            response.bunch_bit_count,
        )?;
        let oodle_datagram = encode_oodle_uncompressed_packet(&identity, 0)?;
        if oodle_datagram.len() > MOVEMENT_MAX_PACKET_BYTES as usize {
            return Err(MovementDispatchError::PacketTooLarge {
                byte_len: oodle_datagram.len(),
            });
        }
        Ok(EncodedClientMoveResponseDatagram {
            response,
            identity,
            identity_bit_count,
            oodle_datagram,
        })
    }

    fn validate_incoming_bunch(&self, bunch: &DecodedBunch) -> Result<(), MovementDispatchError> {
        if bunch.channel_index != self.pawn_channel {
            return Err(MovementDispatchError::UnexpectedChannel {
                expected: self.pawn_channel,
                actual: bunch.channel_index,
            });
        }
        if bunch.open {
            return Err(MovementDispatchError::OpenBunch);
        }
        if bunch.close {
            return Err(MovementDispatchError::CloseBunch);
        }
        if bunch.dormant {
            return Err(MovementDispatchError::DormantBunch);
        }
        if bunch.reliable {
            return Err(MovementDispatchError::ReliableBunch);
        }
        if bunch.has_exports {
            return Err(MovementDispatchError::ExportsBunch);
        }
        if bunch.has_must_be_mapped_guids {
            return Err(MovementDispatchError::MappedGuidsBunch);
        }
        if bunch.reliable_sequence.is_some() {
            return Err(MovementDispatchError::UnexpectedReliableSequence);
        }
        if bunch.control_name.is_some() {
            return Err(MovementDispatchError::UnexpectedControlName);
        }
        if bunch.close_reason.is_some() {
            return Err(MovementDispatchError::UnexpectedCloseReason);
        }
        if bunch.payload_bit_count == 0 {
            return Err(MovementDispatchError::EmptyPayload);
        }
        if bunch.payload_bit_count >= MOVEMENT_MAX_PACKET_BYTES as usize * 8 {
            return Err(MovementDispatchError::PayloadTooLarge {
                bit_len: bunch.payload_bit_count,
            });
        }
        if bunch.payload_bit_count > bunch.payload.len() * 8
            || bunch.payload.len() != bunch.payload_bit_count.div_ceil(8)
        {
            return Err(MovementDispatchError::InvalidPayloadLength {
                byte_len: bunch.payload.len(),
                bit_len: bunch.payload_bit_count,
            });
        }
        if bunch.payload_bit_count % 8 != 0
            && bunch
                .payload
                .last()
                .is_some_and(|last| last >> (bunch.payload_bit_count % 8) != 0)
        {
            return Err(MovementDispatchError::NonZeroPayloadPadding);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ServerMovePackedEvent {
    pub channel_index: u32,
    pub content_index: usize,
    pub movement: ServerMovePacked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedClientMoveResponse {
    pub channel_index: u32,
    pub content: Vec<u8>,
    pub content_bit_count: usize,
    pub bunch: Vec<u8>,
    pub bunch_bit_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedClientMoveResponseDatagram {
    pub response: EncodedClientMoveResponse,
    pub identity: Vec<u8>,
    pub identity_bit_count: usize,
    pub oodle_datagram: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MovementDispatchError {
    InvalidPawnChannel {
        pawn_channel: u32,
    },
    InvalidHandleMax {
        handle_max: u32,
    },
    UnexpectedChannel {
        expected: u32,
        actual: u32,
    },
    OpenBunch,
    CloseBunch,
    DormantBunch,
    ReliableBunch,
    ExportsBunch,
    MappedGuidsBunch,
    UnexpectedReliableSequence,
    UnexpectedControlName,
    UnexpectedCloseReason,
    EmptyPayload,
    PayloadTooLarge {
        bit_len: usize,
    },
    InvalidPayloadLength {
        byte_len: usize,
        bit_len: usize,
    },
    NonZeroPayloadPadding,
    MalformedContent {
        content_index: usize,
        message: String,
    },
    InvalidContentLength {
        content_index: usize,
        consumed: usize,
        available: usize,
    },
    Rpc {
        content_index: usize,
        error: DecodeError,
    },
    EncodeRpc(EncodeError),
    EncodeWire(String),
    PacketTooLarge {
        byte_len: usize,
    },
}

impl From<EncodeError> for MovementDispatchError {
    fn from(error: EncodeError) -> Self {
        Self::EncodeRpc(error)
    }
}

impl From<String> for MovementDispatchError {
    fn from(error: String) -> Self {
        Self::EncodeWire(error)
    }
}

impl fmt::Display for MovementDispatchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPawnChannel { pawn_channel } => write!(
                formatter,
                "movement pawn channel {pawn_channel} is outside 1..=1023"
            ),
            Self::InvalidHandleMax { handle_max } => write!(
                formatter,
                "movement handle maximum {handle_max} does not include ServerMovePacked handle {SERVER_MOVE_PACKED_HANDLE}"
            ),
            Self::UnexpectedChannel { expected, actual } => write!(
                formatter,
                "movement bunch arrived on channel {actual}, expected pawn channel {expected}"
            ),
            Self::OpenBunch => formatter.write_str("movement bunch is open"),
            Self::CloseBunch => formatter.write_str("movement bunch is close"),
            Self::DormantBunch => formatter.write_str("movement bunch is dormant"),
            Self::ReliableBunch => formatter.write_str("movement bunch is reliable"),
            Self::ExportsBunch => formatter.write_str("movement bunch contains exports"),
            Self::MappedGuidsBunch => {
                formatter.write_str("movement bunch contains must-be-mapped GUIDs")
            }
            Self::UnexpectedReliableSequence => {
                formatter.write_str("unreliable movement bunch has a reliable sequence")
            }
            Self::UnexpectedControlName => {
                formatter.write_str("mapped movement bunch has a control name")
            }
            Self::UnexpectedCloseReason => {
                formatter.write_str("movement bunch has a close reason without the close flag")
            }
            Self::EmptyPayload => formatter.write_str("movement bunch payload is empty"),
            Self::PayloadTooLarge { bit_len } => write!(
                formatter,
                "movement payload contains {bit_len} bits and exceeds the 1024-byte bunch limit"
            ),
            Self::InvalidPayloadLength { byte_len, bit_len } => write!(
                formatter,
                "movement payload bit length {bit_len} does not match {byte_len} bytes"
            ),
            Self::NonZeroPayloadPadding => {
                formatter.write_str("movement bunch payload padding is nonzero")
            }
            Self::MalformedContent {
                content_index,
                message,
            } => write!(
                formatter,
                "movement ActorContent {content_index} is malformed: {message}"
            ),
            Self::InvalidContentLength {
                content_index,
                consumed,
                available,
            } => write!(
                formatter,
                "movement ActorContent {content_index} consumed {consumed} of {available} available bits"
            ),
            Self::Rpc {
                content_index,
                error,
            } => write!(
                formatter,
                "movement ActorContent {content_index} RPC decoding failed: {error}"
            ),
            Self::EncodeRpc(error) => write!(formatter, "movement RPC encoding failed: {error}"),
            Self::EncodeWire(message) => {
                write!(formatter, "movement wire encoding failed: {message}")
            }
            Self::PacketTooLarge { byte_len } => write!(
                formatter,
                "encoded movement packet contains {byte_len} bytes, maximum is {MOVEMENT_MAX_PACKET_BYTES}"
            ),
        }
    }
}

impl std::error::Error for MovementDispatchError {}

fn copy_bitstream(data: &[u8], offset: usize, bit_len: usize) -> Vec<u8> {
    let mut output = vec![0_u8; bit_len.div_ceil(8)];
    for position in 0..bit_len {
        let source = offset + position;
        if data[source / 8] & (1 << (source % 8)) != 0 {
            output[position / 8] |= 1 << (position % 8);
        }
    }
    output
}
