use crate::replicated_movement::{
    DecodedPayload, EncodeError, EncodedPayload, QuantizedMovement, ReplicatedMovement,
    ReplicatedMovementCodec,
};
use crate::unreal::{DecodedBunch, encode_unreliable_actor_bunch_on_channel};

#[derive(Clone, Debug)]
pub struct EncodedMovementBunch {
    pub payload: EncodedPayload,
    pub bytes: Vec<u8>,
    pub bit_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwinblastMovementReplication {
    pub channel_index: u32,
    pub max_packet_bytes: u32,
}

impl TwinblastMovementReplication {
    pub fn new(channel_index: u32, max_packet_bytes: u32) -> Result<Self, String> {
        if channel_index == 0 || channel_index >= 1024 {
            return Err("movement replication channel must be between 1 and 1023".into());
        }
        if max_packet_bytes == 0 || max_packet_bytes > 1024 {
            return Err("movement replication packet limit must be between 1 and 1024".into());
        }
        Ok(Self {
            channel_index,
            max_packet_bytes,
        })
    }

    pub fn encode(
        &self,
        codec: &ReplicatedMovementCodec,
        movement: &ReplicatedMovement,
    ) -> Result<EncodedMovementBunch, String> {
        let payload = codec
            .encode_hero_replayout_actor_content(movement)
            .map_err(|error: EncodeError| error.to_string())?;
        self.encode_payload(payload)
    }

    pub fn encode_scaled(
        &self,
        codec: &ReplicatedMovementCodec,
        movement: &QuantizedMovement,
    ) -> Result<EncodedMovementBunch, String> {
        let payload = codec
            .encode_scaled_hero_replayout_actor_content(movement)
            .map_err(|error: EncodeError| error.to_string())?;
        self.encode_payload(payload)
    }

    pub fn decode(
        &self,
        codec: &ReplicatedMovementCodec,
        bunch: &DecodedBunch,
    ) -> Result<DecodedPayload, String> {
        if bunch.channel_index != self.channel_index {
            return Err("ReplicatedMovement arrived on the wrong ActorChannel".into());
        }
        if bunch.open
            || bunch.close
            || bunch.dormant
            || bunch.reliable
            || bunch.has_exports
            || bunch.has_must_be_mapped_guids
        {
            return Err("ReplicatedMovement bunch has invalid transport flags".into());
        }
        codec
            .decode_hero_replayout_actor_content(&bunch.payload, bunch.payload_bit_count)
            .map_err(|error| error.to_string())
    }

    fn encode_payload(&self, payload: EncodedPayload) -> Result<EncodedMovementBunch, String> {
        let (bytes, bit_count) = encode_unreliable_actor_bunch_on_channel(
            payload.bytes(),
            payload.bit_len(),
            self.channel_index,
            self.max_packet_bytes,
        )?;
        Ok(EncodedMovementBunch {
            payload,
            bytes,
            bit_count,
        })
    }
}
