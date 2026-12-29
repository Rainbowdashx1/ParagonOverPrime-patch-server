use crate::draft_state::{
    DraftStateInfo, SyncDraftStateContent, SyncDraftStateParams, encode_sync_draft_state_content,
};
use crate::round_handler::{
    GAME_STATE_ACTOR_CHANNEL_INDEX, RoundHandlerOutput, RoundHandlerReplicationFields,
    encode_round_handler_fields_bunch_on_channel, encode_round_handler_rpc_bunch_on_channel,
    round_handler_component_export,
};
use crate::round_match::RoundMatchOutput;
use crate::unreal::encode_unmapped_reliable_actor_bunch_on_channel;

pub const ROUND_REPLICATION_MAX_PACKET_BYTES: u32 = 1024;

#[derive(Clone, Debug)]
pub struct RoundReplication {
    component_net_guid: u32,
    next_reliable_sequence: u32,
}

impl RoundReplication {
    pub fn new(component_net_guid: u32, game_state_open_sequence: u32) -> Result<Self, String> {
        if game_state_open_sequence >= 0x400 {
            return Err("Round replication GameState sequence exceeds ten bits".into());
        }
        round_handler_component_export(2, component_net_guid)?;
        Ok(Self {
            component_net_guid,
            next_reliable_sequence: (game_state_open_sequence + 1) & 0x3ff,
        })
    }

    pub const fn component_net_guid(&self) -> u32 {
        self.component_net_guid
    }

    pub const fn next_reliable_sequence(&self) -> u32 {
        self.next_reliable_sequence
    }

    pub fn encode_snapshot(
        &self,
        fields: &RoundHandlerReplicationFields,
    ) -> Result<(Vec<u8>, usize), String> {
        encode_round_handler_fields_bunch_on_channel(
            self.component_net_guid,
            fields,
            GAME_STATE_ACTOR_CHANNEL_INDEX,
            ROUND_REPLICATION_MAX_PACKET_BYTES,
        )
    }

    pub fn encode_outputs(
        &mut self,
        outputs: &[RoundHandlerOutput],
    ) -> Result<Vec<(Vec<u8>, usize)>, String> {
        let mut candidate = self.clone();
        let mut bunches = Vec::with_capacity(outputs.len());
        for output in outputs {
            let bunch = match output {
                RoundHandlerOutput::Properties(fields) => candidate.encode_snapshot(fields)?,
                RoundHandlerOutput::Rpc(rpc) => {
                    let sequence = candidate.next_reliable_sequence;
                    let bunch = encode_round_handler_rpc_bunch_on_channel(
                        candidate.component_net_guid,
                        rpc,
                        GAME_STATE_ACTOR_CHANNEL_INDEX,
                        sequence,
                        ROUND_REPLICATION_MAX_PACKET_BYTES,
                    )?;
                    candidate.next_reliable_sequence = (sequence + 1) & 0x3ff;
                    bunch
                }
            };
            bunches.push(bunch);
        }
        *self = candidate;
        Ok(bunches)
    }

    pub fn encode_match_outputs(
        &mut self,
        outputs: &[RoundMatchOutput],
    ) -> Result<Vec<(Vec<u8>, usize)>, String> {
        let mut candidate = self.clone();
        let mut bunches = Vec::new();
        for output in outputs {
            match output {
                RoundMatchOutput::Round(output) => {
                    bunches.extend(candidate.encode_outputs(std::slice::from_ref(output))?);
                }
                RoundMatchOutput::SyncDraftState(state) => {
                    bunches.push(candidate.encode_sync_draft_state(state)?);
                }
            }
        }
        *self = candidate;
        Ok(bunches)
    }

    pub fn encode_sync_draft_state(
        &mut self,
        state: &DraftStateInfo,
    ) -> Result<(Vec<u8>, usize), String> {
        let (payload, payload_bit_count) =
            encode_sync_draft_state_content(&SyncDraftStateContent {
                component_net_guid: self.component_net_guid,
                params: SyncDraftStateParams {
                    in_new_draft_state: state.clone(),
                },
            })?;
        let sequence = self.next_reliable_sequence;
        let bunch = encode_unmapped_reliable_actor_bunch_on_channel(
            &payload,
            payload_bit_count,
            GAME_STATE_ACTOR_CHANNEL_INDEX,
            sequence,
            ROUND_REPLICATION_MAX_PACKET_BYTES,
        )?;
        self.next_reliable_sequence = (sequence + 1) & 0x3ff;
        Ok(bunch)
    }
}
