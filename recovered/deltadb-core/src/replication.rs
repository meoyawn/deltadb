//! Evidence-backed fragments of DeltaDB history replication.
//!
//! The persistent replica cursor and pack envelope are recovered from native
//! code. This module does not implement the WebSocket connection, server, or
//! the still-unresolved contents of delta batches and timeline updates.

use std::collections::{BTreeMap, BTreeSet};

use crate::causal::{ActorId, ActorUuid, DeltaBatchId, DeltaId, TimelineId};
use crate::codec::{
    decode_array_len, decode_bin, decode_delta_id, decode_uint, encode_array_len, encode_bin,
    encode_delta_id, encode_uint, skip_value, CodecError,
};

/// SQLite `history_replica_states` cursor. The nullable last sequence means
/// the first accepted pack has sequence zero. Schema and native readers:
/// 0x105e76824, 0x105e862f8, 0x105e8ddb8, 0x105ea340c.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReplicaState {
    pub generation: u64,
    pub last_applied_sequence: Option<u64>,
    pub highest_announced_sequence: u64,
}

/// Failures in the native cursor transitions at 0x105e8ddb8 and 0x105ea340c.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplicaError {
    SqliteIntegerRange,
    GenerationMismatch { stored: u64, received: u64 },
    SequenceMismatch { expected: u64, received: u64 },
    BeyondAnnouncement { announced: u64, received: u64 },
    SequenceExhausted,
}

impl ReplicaState {
    /// Reset SQL clears `last_applied_sequence` even when a prior generation
    /// had applied packs. 0x105e862f8.
    pub fn reset(generation: u64, highest_announced_sequence: u64) -> Result<Self, ReplicaError> {
        sqlite_u64(generation)?;
        sqlite_u64(highest_announced_sequence)?;
        Ok(Self {
            generation,
            last_applied_sequence: None,
            highest_announced_sequence,
        })
    }

    /// An announcement in the current generation only raises the high-water
    /// mark; lower repeats leave it unchanged. 0x105ea340c.
    pub fn record_announcement(
        &mut self,
        generation: u64,
        sequence: u64,
    ) -> Result<bool, ReplicaError> {
        if generation != self.generation {
            return Err(ReplicaError::GenerationMismatch {
                stored: self.generation,
                received: generation,
            });
        }
        sqlite_u64(sequence)?;
        let changed = sequence > self.highest_announced_sequence;
        self.highest_announced_sequence = self.highest_announced_sequence.max(sequence);
        Ok(changed)
    }

    /// A pack must be the immediately next sequence in the same generation,
    /// and cannot exceed the previously announced high-water mark.
    /// 0x105e8ddb8; UPDATE SQL at 0x1091f6e89.
    pub fn advance(&mut self, generation: u64, sequence: u64) -> Result<(), ReplicaError> {
        if generation != self.generation {
            return Err(ReplicaError::GenerationMismatch {
                stored: self.generation,
                received: generation,
            });
        }
        let expected = match self.last_applied_sequence {
            None => 0,
            Some(last) => last.checked_add(1).ok_or(ReplicaError::SequenceExhausted)?,
        };
        if sequence != expected {
            return Err(ReplicaError::SequenceMismatch {
                expected,
                received: sequence,
            });
        }
        if sequence > self.highest_announced_sequence {
            return Err(ReplicaError::BeyondAnnouncement {
                announced: self.highest_announced_sequence,
                received: sequence,
            });
        }
        sqlite_u64(sequence)?;
        self.last_applied_sequence = Some(sequence);
        Ok(())
    }
}

fn sqlite_u64(value: u64) -> Result<i64, ReplicaError> {
    i64::try_from(value).map_err(|_| ReplicaError::SqliteIntegerRange)
}

/// Arguments consumed by `encode_history_replication_pack_prefix` at
/// 0x106f55bb8. The UUID occupies the first 16 native input bytes, then the
/// generation and sequence u64s and the delta-batch count. The seal path at
/// 0x105e8eb84 supplies `open_delta_batch_count` at input offset 0x20; its
/// separate `open_timeline_update_count` is encoded after the batches.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistoryReplicationPackPrefix {
    pub history_uuid: [u8; 16],
    pub generation: u64,
    pub sequence: u64,
    pub delta_batch_count: u32,
}

impl HistoryReplicationPackPrefix {
    /// Encodes only the prefix. The last array header announces delta
    /// batches, and the caller must append their bodies and the timeline
    /// update array. The Option<u64> shape is from 0x1062115a8.
    pub fn encode(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(32);
        encode_array_len(6, &mut out);
        encode_bin(&self.history_uuid, &mut out);
        encode_uint(self.generation, &mut out);
        encode_uint(self.sequence, &mut out);
        match self.sequence.checked_sub(1) {
            None => encode_array_len(0, &mut out),
            Some(previous) => {
                encode_array_len(1, &mut out);
                encode_uint(previous, &mut out);
            }
        }
        encode_array_len(self.delta_batch_count, &mut out);
        out
    }
}

/// Positional frame produced by the pack prefix and streaming chunk reader
/// at 0x106f55bb8 and 0x105ea1778. `delta_batches` and `timeline_updates`
/// retain their encoded MessagePack values: this module has not recovered
/// their complete schema or native application path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryReplicationPackFrame<'a> {
    pub history_uuid: [u8; 16],
    pub generation: u64,
    pub sequence: u64,
    pub previous_sequence: Option<u64>,
    pub delta_batches: Vec<&'a [u8]>,
    pub timeline_updates: Vec<&'a [u8]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackFrameDecodeError {
    Codec(CodecError),
    InvalidPreviousSequence,
    TrailingBytes,
}

impl From<CodecError> for PackFrameDecodeError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

impl<'a> HistoryReplicationPackFrame<'a> {
    /// Parse the exact six-field envelope emitted by the local pack writer.
    /// The fifth field is the delta-batch array: seal at 0x105e8eb84 places
    /// `open_delta_batch_count` at prefix offset 0x20; decoder missing-field
    /// closures at 0x106f3cc10 and 0x106f3cc74 name the two arrays.
    /// Payloads remain opaque MessagePack values.
    pub fn decode_emitted(bytes: &'a [u8]) -> Result<Self, PackFrameDecodeError> {
        let mut input = bytes;
        if decode_array_len(&mut input)? != 6 {
            return Err(CodecError::InvalidLength.into());
        }
        let history_uuid = decode_bin(&mut input)?
            .try_into()
            .map_err(|_| CodecError::InvalidLength)?;
        let generation = decode_versioned_uint(&mut input)?;
        let sequence = decode_versioned_uint(&mut input)?;
        let previous_sequence = match decode_array_len(&mut input)? {
            0 => None,
            1 => Some(decode_versioned_uint(&mut input)?),
            _ => return Err(CodecError::InvalidLength.into()),
        };
        if previous_sequence != sequence.checked_sub(1) {
            return Err(PackFrameDecodeError::InvalidPreviousSequence);
        }
        let delta_batches = decode_raw_values(&mut input)?;
        let timeline_updates = decode_raw_values(&mut input)?;
        if !input.is_empty() {
            return Err(PackFrameDecodeError::TrailingBytes);
        }
        Ok(Self {
            history_uuid,
            generation,
            sequence,
            previous_sequence,
            delta_batches,
            timeline_updates,
        })
    }
}

fn decode_raw_values<'a>(input: &mut &'a [u8]) -> Result<Vec<&'a [u8]>, CodecError> {
    let len = decode_array_len(input)?;
    let mut values = Vec::new();
    for _ in 0..len {
        let before = *input;
        skip_value(input, 0)?;
        values.push(&before[..before.len() - input.len()]);
    }
    Ok(values)
}

/// Three-field legacy form accepted by the timeline-update encoder at
/// 0x105e51fc4. That encoder also accepts arity four and five, adding a
/// versioned optional HistoryTimelineUpdate and TimelineForkMetadata. The
/// roles of these two ID arrays are not assigned here from layout alone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplicatedTimelineUpdateV3 {
    pub timeline_id: DeltaId,
    pub first_ids: Vec<DeltaId>,
    pub second_ids: Vec<DeltaId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimelineUpdateEncodeError {
    TooManyIds,
}

impl ReplicatedTimelineUpdateV3 {
    pub fn encode(&self) -> Result<Vec<u8>, TimelineUpdateEncodeError> {
        let first_len = u32::try_from(self.first_ids.len())
            .map_err(|_| TimelineUpdateEncodeError::TooManyIds)?;
        let second_len = u32::try_from(self.second_ids.len())
            .map_err(|_| TimelineUpdateEncodeError::TooManyIds)?;
        let mut out = Vec::new();
        encode_array_len(3, &mut out);
        encode_delta_id(&self.timeline_id, &mut out);
        encode_array_len(first_len, &mut out);
        for id in &self.first_ids {
            encode_delta_id(id, &mut out);
        }
        encode_array_len(second_len, &mut out);
        for id in &self.second_ids {
            encode_delta_id(id, &mut out);
        }
        Ok(out)
    }
}

/// Value-level reconstruction of `HashMap<ActorUuid, Bytes>` remote presence.
/// The native code publishes a watch snapshot only after a real change.
/// 0x1060d0398, 0x1060d0698. Publication remains the caller's job.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HistoryWideRemoteStates {
    states: BTreeMap<ActorUuid, Vec<u8>>,
}

impl HistoryWideRemoteStates {
    pub fn states(&self) -> &BTreeMap<ActorUuid, Vec<u8>> {
        &self.states
    }

    /// `None` removes an actor; an update from our own actor is ignored.
    /// Returns whether callers need to publish a fresh snapshot.
    pub fn update(
        &mut self,
        local_actor: ActorUuid,
        actor: ActorUuid,
        value: Option<Vec<u8>>,
    ) -> bool {
        if actor == local_actor {
            return false;
        }
        match value {
            None => self.states.remove(&actor).is_some(),
            Some(value) => {
                if self.states.get(&actor) == Some(&value) {
                    return false;
                }
                self.states.insert(actor, value);
                true
            }
        }
    }

    /// Replaces the full remote map after excluding our own actor.
    pub fn replace(
        &mut self,
        local_actor: ActorUuid,
        mut incoming: BTreeMap<ActorUuid, Vec<u8>>,
    ) -> bool {
        incoming.remove(&local_actor);
        if incoming == self.states {
            return false;
        }
        self.states = incoming;
        true
    }
}

/// Column names in `history_replication_outbox_states` and
/// `history_replication_sealed_packs`; table creation is embedded near
/// 0x1091e8e3c and sealing is at 0x105e8eb84. This is metadata, not a
/// replacement for the transactional SQLite outbox.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct OutboxState {
    pub next_entry_index: u64,
    pub active_pack_sequence: u64,
    pub total_entry_count: u64,
    pub total_delta_batch_count: u64,
    pub total_delta_byte_len: u64,
    pub open_delta_batch_count: u64,
    pub open_timeline_update_count: u64,
    pub open_delta_byte_len: u64,
    pub sealed_pack_count: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutboxCounterError {
    Overflow,
    Underflow,
    SqliteIntegerRange,
}

/// Counts validated by `acknowledge_history_replication_pack` at 0x105ea38e0
/// before its final SQL update. The pack identity, archive, and entry range
/// must already have passed that method's checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatedAckRelease {
    pub entry_count: u64,
    pub delta_batch_count: u64,
    pub delta_byte_len: u64,
}

impl OutboxState {
    /// Project the final `seal_history_replication_pack` SQL transition after
    /// the native method's nonempty/count/encoding validations succeed.
    /// 0x105e8eb84; SQL at 0x1091f72d5.
    pub fn apply_validated_seal(&mut self) -> Result<(), OutboxCounterError> {
        let next_sequence = self
            .active_pack_sequence
            .checked_add(1)
            .ok_or(OutboxCounterError::Overflow)?;
        let sealed_count = self
            .sealed_pack_count
            .checked_add(1)
            .ok_or(OutboxCounterError::Overflow)?;
        if next_sequence > i64::MAX as u64 || sealed_count > i64::MAX as u64 {
            return Err(OutboxCounterError::SqliteIntegerRange);
        }
        self.active_pack_sequence = next_sequence;
        self.open_delta_batch_count = 0;
        self.open_timeline_update_count = 0;
        self.open_delta_byte_len = 0;
        self.sealed_pack_count = sealed_count;
        Ok(())
    }

    /// Project the final SQL counter update only *after* a prepared pack was
    /// validated, its archive nodes checked, and its matching entry-range
    /// and sealed-pack rows deleted. 0x105ea38e0; final SQL at 0x1091f9585.
    pub fn apply_validated_ack(
        &mut self,
        released: ValidatedAckRelease,
    ) -> Result<(), OutboxCounterError> {
        let entry_count = self
            .total_entry_count
            .checked_sub(released.entry_count)
            .ok_or(OutboxCounterError::Underflow)?;
        let batch_count = self
            .total_delta_batch_count
            .checked_sub(released.delta_batch_count)
            .ok_or(OutboxCounterError::Underflow)?;
        let byte_len = self
            .total_delta_byte_len
            .checked_sub(released.delta_byte_len)
            .ok_or(OutboxCounterError::Underflow)?;
        let sealed_count = self
            .sealed_pack_count
            .checked_sub(1)
            .ok_or(OutboxCounterError::Underflow)?;
        self.total_entry_count = entry_count;
        self.total_delta_batch_count = batch_count;
        self.total_delta_byte_len = byte_len;
        self.sealed_pack_count = sealed_count;
        Ok(())
    }
}

/// SQLite UNIQUE(history_key, delta_actor, delta_timestamp) makes outbox
/// append idempotent per delta ID. 0x105e97764. Indexes are separate from
/// pack sequence and cannot be inferred from a DeltaId timestamp alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SealedPackMetadata {
    pub sequence: u64,
    pub generation: u64,
    pub delta_batch_count: u64,
    pub timeline_update_count: u64,
    pub first_entry_index: Option<u64>,
    pub last_entry_index: Option<u64>,
    pub delta_byte_len: Option<u64>,
}

/// Each item queued by `Client::queue_outgoing_history_deltas` occupies 64
/// native bytes: a 32-byte ActorId followed by a 32-byte TimelineId.
/// 0x106110b98. The queue is grouped by the 16-byte HistoryId key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutgoingHistoryDeltaId {
    pub actor: ActorId,
    pub timeline: TimelineId,
}

/// Value-level projection of the client's in-memory outgoing queue. It
/// preserves insertion order and duplicates, just as the native Vec does.
/// It does not send requests or infer that a server has accepted a delta.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PendingOutgoingHistoryDeltas {
    by_history: BTreeMap<[u8; 16], Vec<OutgoingHistoryDeltaId>>,
}

impl PendingOutgoingHistoryDeltas {
    pub fn for_history(&self, history: &[u8; 16]) -> Option<&[OutgoingHistoryDeltaId]> {
        self.by_history.get(history).map(Vec::as_slice)
    }

    /// Append all timeline IDs under one `(history, actor)` pair. Native
    /// `queue_outgoing_history_deltas` returns immediately for an empty input
    /// and otherwise appends without deduplication. 0x106110b98.
    pub fn queue(&mut self, history: [u8; 16], actor: ActorId, timelines: &[TimelineId]) {
        if timelines.is_empty() {
            return;
        }
        self.by_history.entry(history).or_default().extend(
            timelines
                .iter()
                .copied()
                .map(|timeline| OutgoingHistoryDeltaId { actor, timeline }),
        );
    }

    /// Remove only entries for this actor whose timeline is in the confirmed
    /// set; entries for another actor survive even if their IDs match. The
    /// native method also deletes the history map entry once its Vec is empty.
    /// 0x106114b30 and its Vec::retain specialization 0x105b703e4.
    pub fn drain_confirmed(
        &mut self,
        history: &[u8; 16],
        actor: ActorId,
        confirmed_timelines: &[TimelineId],
    ) {
        if confirmed_timelines.is_empty() {
            return;
        }
        let confirmed: BTreeSet<_> = confirmed_timelines.iter().copied().collect();
        if let Some(pending) = self.by_history.get_mut(history) {
            pending.retain(|item| item.actor != actor || !confirmed.contains(&item.timeline));
            if pending.is_empty() {
                self.by_history.remove(history);
            }
        }
    }
}

/// A fetch response can name an archive pack for the client to download.
/// The exact field order comes from its versioned decoder 0x1055ec14c;
/// embedded field names at 0x109118a55 identify the positional values.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryReplicationPackDownload {
    pub history_id: [u8; 16],
    pub generation: u64,
    pub sequence: u64,
    pub encoded_byte_len: u64,
    pub format_version: u32,
    pub delta_batch_count: u64,
    pub delta_batch_ids: Vec<DeltaBatchId>,
    pub url: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackDownloadDecodeError {
    Codec(CodecError),
    InvalidUtf8,
    FormatVersionRange,
}

impl From<CodecError> for PackDownloadDecodeError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

impl HistoryReplicationPackDownload {
    /// Decode the eight required MessagePack fields, then consume surplus
    /// fields for versioned forward compatibility. This describes a download;
    /// fetching the URL, authenticating bytes, and applying a pack are outside
    /// this value decoder. 0x1055ec14c, UUID reader 0x1056600f0.
    pub fn decode(input: &mut &[u8]) -> Result<Self, PackDownloadDecodeError> {
        let arity = decode_array_len(input)?;
        if arity < 8 {
            return Err(CodecError::InvalidLength.into());
        }
        let history_bytes = decode_bin(input)?;
        let history_id: [u8; 16] = history_bytes
            .try_into()
            .map_err(|_| CodecError::InvalidLength)?;
        let generation = decode_versioned_uint(input)?;
        let sequence = decode_versioned_uint(input)?;
        let encoded_byte_len = decode_versioned_uint(input)?;
        let format_version = u32::try_from(decode_versioned_uint(input)?)
            .map_err(|_| PackDownloadDecodeError::FormatVersionRange)?;
        let delta_batch_count = decode_versioned_uint(input)?;
        let id_count = decode_array_len(input)?;
        let mut delta_batch_ids = Vec::new();
        for _ in 0..id_count {
            delta_batch_ids.push(DeltaBatchId(decode_delta_id(input)?));
        }
        let url = decode_messagepack_string(input)?;
        for _ in 8..arity {
            skip_value(input, 0)?;
        }
        Ok(Self {
            history_id,
            generation,
            sequence,
            encoded_byte_len,
            format_version,
            delta_batch_count,
            delta_batch_ids,
            url,
        })
    }
}

fn decode_messagepack_string(input: &mut &[u8]) -> Result<String, PackDownloadDecodeError> {
    let (&marker, rest) = input.split_first().ok_or(CodecError::Truncated)?;
    *input = rest;
    let len = match marker {
        0xa0..=0xbf => (marker & 0x1f) as usize,
        0xd9 => take_uint_be(input, 1)? as usize,
        0xda => take_uint_be(input, 2)? as usize,
        0xdb => take_uint_be(input, 4)? as usize,
        _ => return Err(CodecError::UnexpectedMarker(marker).into()),
    };
    if input.len() < len {
        return Err(CodecError::Truncated.into());
    }
    let (bytes, rest) = input.split_at(len);
    *input = rest;
    String::from_utf8(bytes.to_vec()).map_err(|_| PackDownloadDecodeError::InvalidUtf8)
}

/// `read_int::<u64>` at 0x105657b6c also accepts nonnegative values encoded
/// with signed MessagePack integer markers. The u32 decoder at 0x10565b724
/// applies the same rule and checks the target width.
fn decode_versioned_uint(input: &mut &[u8]) -> Result<u64, CodecError> {
    let marker = *input.first().ok_or(CodecError::Truncated)?;
    let len = match marker {
        0xd0 => 1,
        0xd1 => 2,
        0xd2 => 4,
        0xd3 => 8,
        _ => return decode_uint(input),
    };
    *input = &input[1..];
    let value = take_uint_be(input, len)?;
    if value & (1u64 << (len * 8 - 1)) != 0 {
        return Err(CodecError::UnexpectedMarker(marker));
    }
    Ok(value)
}

fn take_uint_be(input: &mut &[u8], len: usize) -> Result<u64, CodecError> {
    if input.len() < len {
        return Err(CodecError::Truncated);
    }
    let (bytes, rest) = input.split_at(len);
    *input = rest;
    Ok(bytes
        .iter()
        .fold(0u64, |value, byte| value << 8 | u64::from(*byte)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server can announce a later pack before the missing earlier pack
    /// arrives. The persisted cursor must never skip that gap or reapply a
    /// duplicate. This guards the observed 0x105e8ddb8 storage contract.
    #[test]
    fn replica_cursor_rejects_gaps_duplicates_and_wrong_generations() {
        let mut state = ReplicaState::reset(4, 0).unwrap();
        assert_eq!(
            state.advance(4, 1),
            Err(ReplicaError::SequenceMismatch {
                expected: 0,
                received: 1,
            })
        );
        state.advance(4, 0).unwrap();
        assert_eq!(
            state.advance(4, 0),
            Err(ReplicaError::SequenceMismatch {
                expected: 1,
                received: 0,
            })
        );
        assert_eq!(
            state.advance(4, 1),
            Err(ReplicaError::BeyondAnnouncement {
                announced: 0,
                received: 1,
            })
        );
        assert_eq!(
            state.record_announcement(5, 2),
            Err(ReplicaError::GenerationMismatch {
                stored: 4,
                received: 5,
            })
        );
        assert!(state.record_announcement(4, 2).unwrap());
        assert!(!state.record_announcement(4, 1).unwrap());
        state.advance(4, 1).unwrap();
        assert_eq!(state.last_applied_sequence, Some(1));

        state = ReplicaState::reset(5, 0).unwrap();
        assert_eq!(state.last_applied_sequence, None);
        state.advance(5, 0).unwrap();
    }

    /// Fixed MessagePack bytes for the native prefix's zero-sequence and
    /// successor paths. The unfinished outer array reserves a sixth item.
    #[test]
    fn pack_prefix_matches_observed_messagepack_fields() {
        let first = HistoryReplicationPackPrefix {
            history_uuid: [0x42; 16],
            generation: 3,
            sequence: 0,
            delta_batch_count: 2,
        };
        let mut expected = vec![0x96, 0xc4, 0x10];
        expected.extend([0x42; 16]);
        expected.extend([3, 0, 0x90, 0x92]);
        assert_eq!(first.encode(), expected);

        let later = HistoryReplicationPackPrefix {
            sequence: 2,
            ..first
        };
        let mut expected_later = vec![0x96, 0xc4, 0x10];
        expected_later.extend([0x42; 16]);
        expected_later.extend([3, 2, 0x91, 1, 0x92]);
        assert_eq!(later.encode(), expected_later);
    }

    /// The original seal writer puts the batch count in the prefix, while
    /// the separate timeline-update array follows the streamed batch values.
    /// This fixture protects that boundary without inventing payload fields.
    #[test]
    fn emitted_pack_frame_preserves_distinct_batch_and_update_arrays() {
        let prefix = HistoryReplicationPackPrefix {
            history_uuid: [0x42; 16],
            generation: 3,
            sequence: 2,
            delta_batch_count: 2,
        };
        let mut bytes = prefix.encode();
        bytes.extend([0x91, 0x01, 0xc4, 0x02, 0xaa, 0xbb]);
        bytes.extend([0x91, 0x92, 0x01, 0x02]);
        let frame = HistoryReplicationPackFrame::decode_emitted(&bytes).unwrap();
        assert_eq!(frame.history_uuid, [0x42; 16]);
        assert_eq!(
            (frame.generation, frame.sequence, frame.previous_sequence),
            (3, 2, Some(1))
        );
        assert_eq!(
            frame.delta_batches,
            vec![&[0x91, 0x01][..], &[0xc4, 0x02, 0xaa, 0xbb][..]]
        );
        assert_eq!(frame.timeline_updates, vec![&[0x92, 0x01, 0x02][..]]);

        let mut wrong_previous = bytes.clone();
        wrong_previous[22] = 0;
        assert_eq!(
            HistoryReplicationPackFrame::decode_emitted(&wrong_previous),
            Err(PackFrameDecodeError::InvalidPreviousSequence)
        );
    }

    /// A failed release must leave the whole counter set untouched, as the
    /// native transaction and nonnegative SQLite checks require.
    #[test]
    fn acknowledged_pack_releases_only_validated_counts() {
        let mut outbox = OutboxState {
            total_entry_count: 3,
            total_delta_batch_count: 2,
            total_delta_byte_len: 100,
            open_delta_batch_count: 1,
            open_timeline_update_count: 1,
            open_delta_byte_len: 40,
            sealed_pack_count: 1,
            ..OutboxState::default()
        };
        let before = outbox;
        assert_eq!(
            outbox.apply_validated_ack(ValidatedAckRelease {
                entry_count: 4,
                delta_batch_count: 1,
                delta_byte_len: 30,
            }),
            Err(OutboxCounterError::Underflow)
        );
        assert_eq!(outbox, before);
        outbox
            .apply_validated_ack(ValidatedAckRelease {
                entry_count: 2,
                delta_batch_count: 1,
                delta_byte_len: 60,
            })
            .unwrap();
        assert_eq!(
            (
                outbox.total_entry_count,
                outbox.total_delta_batch_count,
                outbox.total_delta_byte_len,
                outbox.sealed_pack_count
            ),
            (1, 1, 40, 0)
        );
        assert_eq!(outbox.open_delta_batch_count, 1);
    }

    /// A confirmation acknowledges a particular actor's timeline IDs. A
    /// second actor can have the same timeline ID queued without losing it.
    #[test]
    fn confirmation_filters_only_matching_actor_and_timeline() {
        let history = [8; 16];
        let actor_a = ActorId::Uuid(ActorUuid([1; 16]));
        let actor_b = ActorId::Uuid(ActorUuid([2; 16]));
        let first = TimelineId(DeltaId::new(10, actor_a));
        let second = TimelineId(DeltaId::new(11, actor_a));
        let mut pending = PendingOutgoingHistoryDeltas::default();
        pending.queue(history, actor_a, &[first, second, first]);
        pending.queue(history, actor_b, &[first]);
        pending.drain_confirmed(&history, actor_a, &[first, first]);
        assert_eq!(
            pending.for_history(&history).unwrap(),
            &[
                OutgoingHistoryDeltaId {
                    actor: actor_a,
                    timeline: second
                },
                OutgoingHistoryDeltaId {
                    actor: actor_b,
                    timeline: first
                },
            ]
        );
        pending.drain_confirmed(&history, actor_a, &[second]);
        pending.drain_confirmed(&history, actor_b, &[first]);
        assert_eq!(pending.for_history(&history), None);
    }

    /// The observed decoder requires all eight descriptor fields and skips
    /// later fields, allowing a newer sender to extend the array.
    #[test]
    fn pack_download_descriptor_decodes_required_and_future_fields() {
        let actor = ActorId::Uuid(ActorUuid([7; 16]));
        let id = DeltaId::new(12, actor);
        let mut bytes = vec![0x99, 0xc4, 0x10];
        bytes.extend([3; 16]);
        bytes.extend([0xd0, 4, 0xd1, 0, 2, 0x2a, 0xd0, 1, 1, 0x91]);
        encode_delta_id(&id, &mut bytes);
        bytes.extend([0xa3, b'u', b'r', b'l', 0x92, 0xc3, 0x04]);
        let mut input = bytes.as_slice();
        let decoded = HistoryReplicationPackDownload::decode(&mut input).unwrap();
        assert!(input.is_empty());
        assert_eq!(
            decoded,
            HistoryReplicationPackDownload {
                history_id: [3; 16],
                generation: 4,
                sequence: 2,
                encoded_byte_len: 42,
                format_version: 1,
                delta_batch_count: 1,
                delta_batch_ids: vec![DeltaBatchId(id)],
                url: "url".to_string(),
            }
        );
        let mut negative = bytes.clone();
        negative[20] = 0xff;
        assert_eq!(
            HistoryReplicationPackDownload::decode(&mut negative.as_slice()),
            Err(PackDownloadDecodeError::Codec(
                CodecError::UnexpectedMarker(0xd0)
            ))
        );
        let mut missing = [0x97_u8].as_slice();
        assert_eq!(
            HistoryReplicationPackDownload::decode(&mut missing),
            Err(PackDownloadDecodeError::Codec(CodecError::InvalidLength))
        );
    }
}
