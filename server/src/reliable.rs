use crate::unreal::DecodedBunch;

pub const RELIABLE_SEQUENCE_MODULUS: u32 = 0x400;
pub const MAX_PENDING_BUNCHES: usize = 0xff;

#[derive(Debug)]
pub struct ReliableChannelReceiver {
    channel_index: u32,
    in_reliable: i32,
    pending: Vec<PendingBunch>,
}

#[derive(Debug)]
struct PendingBunch {
    sequence: i32,
    bunch: DecodedBunch,
}

impl ReliableChannelReceiver {
    pub fn new(channel_index: u32) -> Self {
        Self::with_initial_sequence(channel_index, 0)
    }

    pub fn with_initial_sequence(channel_index: u32, initial_sequence: u32) -> Self {
        Self {
            channel_index,
            in_reliable: (initial_sequence & (RELIABLE_SEQUENCE_MODULUS - 1)) as i32,
            pending: Vec::new(),
        }
    }

    pub fn channel_index(&self) -> u32 {
        self.channel_index
    }

    pub fn in_reliable(&self) -> i32 {
        self.in_reliable
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn offer(&mut self, bunch: DecodedBunch) -> Result<Vec<DecodedBunch>, String> {
        if bunch.channel_index != self.channel_index {
            return Err(format!(
                "bunch channel {} does not match reliable receiver channel {}",
                bunch.channel_index, self.channel_index
            ));
        }
        if !bunch.reliable {
            return Ok(vec![bunch]);
        }

        let wire_sequence = bunch
            .reliable_sequence
            .ok_or_else(|| "reliable bunch is missing its channel sequence".to_string())?;
        if wire_sequence >= RELIABLE_SEQUENCE_MODULUS {
            return Err("reliable channel sequence exceeds ten bits".into());
        }

        let sequence = extend_sequence(wire_sequence, self.in_reliable);
        if sequence <= self.in_reliable {
            return Ok(Vec::new());
        }

        let mut ready = Vec::new();
        if sequence == self.in_reliable.wrapping_add(1) {
            self.dispatch(bunch, sequence, &mut ready);
            return Ok(ready);
        }

        let insertion_index = match self
            .pending
            .binary_search_by_key(&sequence, |pending| pending.sequence)
        {
            Ok(_) => return Ok(ready),
            Err(index) => index,
        };
        if self.pending.len() == MAX_PENDING_BUNCHES {
            return Err(format!(
                "reliable pending queue exceeds {MAX_PENDING_BUNCHES} bunches on channel {}",
                self.channel_index
            ));
        }
        self.pending
            .insert(insertion_index, PendingBunch { sequence, bunch });
        Ok(ready)
    }

    fn dispatch(&mut self, bunch: DecodedBunch, sequence: i32, ready: &mut Vec<DecodedBunch>) {
        self.in_reliable = sequence;
        ready.push(bunch);

        while self
            .pending
            .first()
            .is_some_and(|pending| pending.sequence == self.in_reliable.wrapping_add(1))
        {
            let pending = self.pending.remove(0);
            self.in_reliable = pending.sequence;
            ready.push(pending.bunch);
        }
    }
}

fn extend_sequence(wire_sequence: u32, in_reliable: i32) -> i32 {
    let delta = (wire_sequence as i32)
        .wrapping_sub(in_reliable)
        .wrapping_sub(0x200)
        & 0x3ff;
    in_reliable.wrapping_add(delta.wrapping_sub(0x200))
}
