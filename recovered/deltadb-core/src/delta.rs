//! Versioned HistoryDelta operation stream recovered from the native image.
//! Native source declarations and ABI are not claimed. See DELTA.md.

use std::borrow::Cow;

use crate::causal::{DeltaBatchId, DeltaId, HistoryVersion};
use crate::codec::{
    decode_array_len, decode_bin, decode_delta_id, decode_history_version, decode_nonnegative_int,
    decode_uint, encode_array_len, encode_bin, encode_delta_id, encode_history_version,
    encode_uint, skip_value, CodecError,
};

/// 0x105dc89f8 and 0x105dc87c8: one length byte plus at most 15 native bytes,
/// encoded as MessagePack bin.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct FieldId(Vec<u8>);

impl FieldId {
    pub fn new(bytes: impl Into<Vec<u8>>) -> Result<Self, CodecError> {
        let bytes = bytes.into();
        if bytes.len() > 15 {
            return Err(CodecError::InvalidLength);
        }
        Ok(Self(bytes))
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

enum ObjectId {
    Delta(DeltaId),
    Field(FieldId),
}

fn encode_object_id(delta: Option<&DeltaId>, field: Option<&FieldId>, out: &mut Vec<u8>) {
    // 0x105d3c24c: three nominal ID encoders fold to this same native body.
    out.push(0x92);
    if let Some(id) = delta {
        out.push(0);
        encode_delta_id(id, out);
    } else {
        out.push(1);
        encode_bin(field.expect("field ID").as_bytes(), out);
    }
}

fn decode_object_id(input: &mut &[u8]) -> Result<ObjectId, CodecError> {
    if decode_array_len(input)? != 2 {
        return Err(CodecError::InvalidLength);
    }
    match decode_uint(input)? {
        0 => Ok(ObjectId::Delta(decode_delta_id(input)?)),
        1 => Ok(ObjectId::Field(FieldId::new(decode_bin(input)?)?)),
        _ => Err(CodecError::InvalidLength),
    }
}

macro_rules! object_id {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, PartialEq, Hash)]
        pub enum $name {
            Delta(DeltaId),
            Field(FieldId),
        }
        impl $name {
            pub fn encode_versioned(&self, out: &mut Vec<u8>) {
                match self {
                    Self::Delta(id) => encode_object_id(Some(id), None, out),
                    Self::Field(id) => encode_object_id(None, Some(id), out),
                }
            }
            pub fn decode_versioned(input: &mut &[u8]) -> Result<Self, CodecError> {
                match decode_object_id(input)? {
                    ObjectId::Delta(id) => Ok(Self::Delta(id)),
                    ObjectId::Field(id) => Ok(Self::Field(id)),
                }
            }
        }
    };
}

// 0x105d3cab8, 0x105d3d3b4, 0x105d3c000 have matching two-case decoders.
object_id!(ScratchBufferId);
object_id!(RegisterId);
object_id!(MapId);

/// A single checked MessagePack value for nested codecs not yet reconstructed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EncodedValue(Vec<u8>);
impl EncodedValue {
    pub fn new(bytes: Vec<u8>) -> Result<Self, CodecError> {
        let mut remaining = bytes.as_slice();
        skip_value(&mut remaining, 0)?;
        if !remaining.is_empty() {
            return Err(CodecError::InvalidLength);
        }
        Ok(Self(bytes))
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
    fn read(input: &mut &[u8]) -> Result<Self, CodecError> {
        let before = *input;
        skip_value(input, 0)?;
        Ok(Self(before[..before.len() - input.len()].to_vec()))
    }
}

/// Wire tag 19; native enum has this as its sole non-sign-bit tag. Native
/// event+0x50 is the second payload field and supplies causal dependencies.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MergeWorktreeDelta {
    pub worktree_id: DeltaId,
    pub target_parent: HistoryVersion,
    pub remaining_fields: [EncodedValue; 6],
}

/// Tags from 0x105d3ee3c/0x105d3e06c and names from 0x1055ee7e8.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HistoryDelta {
    CreateTimelineV0,
    CreateScratchBuffer {
        text: String,
    },
    ScratchBufferEdit {
        buffer: ScratchBufferId,
        edit: EncodedValue,
    },
    CreateRegister {
        value: Vec<u8>,
    },
    RegisterSet {
        register: RegisterId,
        value: Vec<u8>,
    },
    CreateMap,
    MapInsert {
        map: MapId,
        key: Vec<u8>,
        value: Vec<u8>,
    },
    MapRemove {
        map: MapId,
        key: Vec<u8>,
    },
    CreateWorktree(EncodedValue),
    WorktreeUpdate {
        worktree: DeltaId,
        tree_delta: EncodedValue,
    },
    WorktreeReset(EncodedValue),
    /// 0x105d3ef70 / 0x105d42238: ID and two optional strings. Semantic
    /// roles of the two string fields remain unresolved.
    WorktreeSetHead {
        worktree: DeltaId,
        first_name: Option<String>,
        second_name: Option<String>,
    },
    SetSerializedVersion {
        version: u32,
    },
    CreateTimeline(EncodedValue),
    WorktreeSetMergeBase(EncodedValue),
    WorktreeSetRemoteBranch(EncodedValue),
    WorktreeSetMergeBaseV2(EncodedValue),
    BufferSeal {
        buffer: ScratchBufferId,
        ranges: EncodedValue,
    },
    MergeWorktree(MergeWorktreeDelta),
    /// 0x105d3fb70 / 0x105d42638: ID and one 20-byte OID.
    WorktreeCommit {
        worktree: DeltaId,
        commit_oid: [u8; 20],
    },
    /// 0x105d3f51c / 0x105d42928: ID and a list of 20-byte OIDs.
    WorktreeSetGitVersion {
        worktree: DeltaId,
        commit_oids: Vec<[u8; 20]>,
    },
    WorktreeRefreshMergeBase(EncodedValue),
    Unknown(EncodedValue),
}

impl HistoryDelta {
    pub fn wire_tag(&self) -> Option<u8> {
        Some(match self {
            Self::CreateTimelineV0 => 0,
            Self::CreateScratchBuffer { .. } => 1,
            Self::ScratchBufferEdit { .. } => 2,
            Self::CreateRegister { .. } => 3,
            Self::RegisterSet { .. } => 4,
            Self::CreateMap => 5,
            Self::MapInsert { .. } => 6,
            Self::MapRemove { .. } => 7,
            Self::CreateWorktree(_) => 8,
            Self::WorktreeUpdate { .. } => 9,
            Self::WorktreeReset(_) => 10,
            Self::WorktreeSetHead { .. } => 11,
            Self::SetSerializedVersion { .. } => 12,
            Self::CreateTimeline(_) => 13,
            Self::WorktreeSetMergeBase(_) => 15,
            Self::WorktreeSetRemoteBranch(_) => 16,
            Self::WorktreeSetMergeBaseV2(_) => 17,
            Self::BufferSeal { .. } => 18,
            Self::MergeWorktree(_) => 19,
            Self::WorktreeCommit { .. } => 20,
            Self::WorktreeSetGitVersion { .. } => 21,
            Self::WorktreeRefreshMergeBase(_) => 22,
            Self::Unknown(_) => return None,
        })
    }

    /// 0x105d3ee3c: unit zero is bare; other known variants use [tag,payload].
    pub fn encode_versioned(&self, out: &mut Vec<u8>) {
        if matches!(self, Self::CreateTimelineV0) {
            out.push(0);
            return;
        }
        if let Self::Unknown(raw) = self {
            out.extend_from_slice(raw.as_bytes());
            return;
        }
        out.push(0x92);
        out.push(self.wire_tag().expect("known tag"));
        match self {
            Self::CreateScratchBuffer { text } => {
                out.push(0x91);
                encode_str(text, out);
            }
            Self::ScratchBufferEdit { buffer, edit } => {
                out.push(0x92);
                buffer.encode_versioned(out);
                out.extend_from_slice(edit.as_bytes());
            }
            Self::CreateRegister { value } => {
                out.push(0x91);
                encode_bin(value, out);
            }
            Self::RegisterSet { register, value } => {
                out.push(0x92);
                register.encode_versioned(out);
                encode_bin(value, out);
            }
            Self::CreateMap => out.push(0x90),
            Self::MapInsert { map, key, value } => {
                out.push(0x93);
                map.encode_versioned(out);
                encode_bin(key, out);
                encode_bin(value, out);
            }
            Self::MapRemove { map, key } => {
                out.push(0x92);
                map.encode_versioned(out);
                encode_bin(key, out);
            }
            Self::WorktreeUpdate {
                worktree,
                tree_delta,
            } => {
                out.push(0x92);
                encode_delta_id(worktree, out);
                out.extend_from_slice(tree_delta.as_bytes());
            }
            Self::WorktreeSetHead {
                worktree,
                first_name,
                second_name,
            } => {
                out.push(0x93);
                encode_delta_id(worktree, out);
                encode_optional_string(first_name.as_deref(), out);
                encode_optional_string(second_name.as_deref(), out);
            }
            Self::SetSerializedVersion { version } => {
                out.push(0x91);
                encode_uint(*version as u64, out);
            }
            Self::BufferSeal { buffer, ranges } => {
                out.push(0x92);
                buffer.encode_versioned(out);
                out.extend_from_slice(ranges.as_bytes());
            }
            Self::MergeWorktree(merge) => {
                out.push(0x98);
                encode_delta_id(&merge.worktree_id, out);
                encode_history_version(&merge.target_parent, out);
                for field in &merge.remaining_fields {
                    out.extend_from_slice(field.as_bytes());
                }
            }
            Self::WorktreeCommit {
                worktree,
                commit_oid,
            } => {
                out.push(0x92);
                encode_delta_id(worktree, out);
                encode_bin(commit_oid, out);
            }
            Self::WorktreeSetGitVersion {
                worktree,
                commit_oids,
            } => {
                out.push(0x92);
                encode_delta_id(worktree, out);
                encode_array_len(
                    commit_oids.len().try_into().expect("OID list too long"),
                    out,
                );
                for oid in commit_oids {
                    encode_bin(oid, out);
                }
            }
            Self::CreateWorktree(raw)
            | Self::WorktreeReset(raw)
            | Self::CreateTimeline(raw)
            | Self::WorktreeSetMergeBase(raw)
            | Self::WorktreeSetRemoteBranch(raw)
            | Self::WorktreeSetMergeBaseV2(raw)
            | Self::WorktreeRefreshMergeBase(raw) => out.extend_from_slice(raw.as_bytes()),
            Self::CreateTimelineV0 | Self::Unknown(_) => unreachable!(),
        }
    }

    /// 0x105d3e06c and its typed helper decoders. Surplus payload members are
    /// skipped as in the native versioned helpers; unknown tags retain bytes.
    pub fn decode_versioned(input: &mut &[u8]) -> Result<Self, CodecError> {
        let whole = EncodedValue::read(input)?;
        let mut inner = whole.as_bytes();
        // Native read_enum_variant accepts any positive integer marker for
        // unit tag zero, including noncanonical `cc 00` (0x105d8d314).
        let mut scalar = inner;
        if matches!(decode_uint(&mut scalar), Ok(0)) && scalar.is_empty() {
            return Ok(Self::CreateTimelineV0);
        }
        if !matches!(decode_array_len(&mut inner), Ok(2)) {
            return Ok(Self::Unknown(whole));
        }
        let tag = match decode_uint(&mut inner) {
            Ok(tag) => tag,
            Err(_) => return Ok(Self::Unknown(whole)),
        };
        let delta = match tag {
            1 => {
                let n = payload_arity(&mut inner, 1)?;
                let text = decode_str(&mut inner)?.to_owned();
                skip_extra(&mut inner, n - 1)?;
                Self::CreateScratchBuffer { text }
            }
            2 => {
                let n = payload_arity(&mut inner, 2)?;
                let buffer = ScratchBufferId::decode_versioned(&mut inner)?;
                let edit = EncodedValue::read(&mut inner)?;
                skip_extra(&mut inner, n - 2)?;
                Self::ScratchBufferEdit { buffer, edit }
            }
            3 => {
                let n = payload_arity(&mut inner, 1)?;
                let value = decode_bin(&mut inner)?.to_vec();
                skip_extra(&mut inner, n - 1)?;
                Self::CreateRegister { value }
            }
            4 => {
                let n = payload_arity(&mut inner, 2)?;
                let register = RegisterId::decode_versioned(&mut inner)?;
                let value = decode_bin(&mut inner)?.to_vec();
                skip_extra(&mut inner, n - 2)?;
                Self::RegisterSet { register, value }
            }
            5 => {
                let n = payload_arity(&mut inner, 0)?;
                skip_extra(&mut inner, n)?;
                Self::CreateMap
            }
            6 => {
                let n = payload_arity(&mut inner, 3)?;
                let map = MapId::decode_versioned(&mut inner)?;
                let key = decode_bin(&mut inner)?.to_vec();
                let value = decode_bin(&mut inner)?.to_vec();
                skip_extra(&mut inner, n - 3)?;
                Self::MapInsert { map, key, value }
            }
            7 => {
                let n = payload_arity(&mut inner, 2)?;
                let map = MapId::decode_versioned(&mut inner)?;
                let key = decode_bin(&mut inner)?.to_vec();
                skip_extra(&mut inner, n - 2)?;
                Self::MapRemove { map, key }
            }
            9 => {
                let n = payload_arity(&mut inner, 2)?;
                let worktree = decode_delta_id(&mut inner)?;
                let tree_delta = EncodedValue::read(&mut inner)?;
                skip_extra(&mut inner, n - 2)?;
                Self::WorktreeUpdate {
                    worktree,
                    tree_delta,
                }
            }
            11 => {
                let n = payload_arity(&mut inner, 3)?;
                let worktree = decode_delta_id(&mut inner)?;
                let first_name = decode_optional_string(&mut inner)?;
                let second_name = decode_optional_string(&mut inner)?;
                skip_extra(&mut inner, n - 3)?;
                Self::WorktreeSetHead {
                    worktree,
                    first_name,
                    second_name,
                }
            }
            12 => {
                let n = payload_arity(&mut inner, 1)?;
                let version = u32::try_from(decode_nonnegative_int(&mut inner)?)
                    .map_err(|_| CodecError::InvalidLength)?;
                skip_extra(&mut inner, n - 1)?;
                Self::SetSerializedVersion { version }
            }
            18 => {
                let n = payload_arity(&mut inner, 2)?;
                let buffer = ScratchBufferId::decode_versioned(&mut inner)?;
                let ranges = EncodedValue::read(&mut inner)?;
                skip_extra(&mut inner, n - 2)?;
                Self::BufferSeal { buffer, ranges }
            }
            19 => {
                let n = payload_arity(&mut inner, 8)?;
                let worktree_id = decode_delta_id(&mut inner)?;
                let target_parent = decode_history_version(&mut inner)?;
                let mut remaining = Vec::with_capacity(6);
                for _ in 0..6 {
                    remaining.push(EncodedValue::read(&mut inner)?);
                }
                let remaining_fields: [EncodedValue; 6] = remaining
                    .try_into()
                    .map_err(|_| CodecError::InvalidLength)?;
                skip_extra(&mut inner, n - 8)?;
                Self::MergeWorktree(MergeWorktreeDelta {
                    worktree_id,
                    target_parent,
                    remaining_fields,
                })
            }
            20 => {
                let n = payload_arity(&mut inner, 2)?;
                let worktree = decode_delta_id(&mut inner)?;
                let commit_oid = decode_bin(&mut inner)?
                    .try_into()
                    .map_err(|_| CodecError::InvalidLength)?;
                skip_extra(&mut inner, n - 2)?;
                Self::WorktreeCommit {
                    worktree,
                    commit_oid,
                }
            }
            21 => {
                let n = payload_arity(&mut inner, 2)?;
                let worktree = decode_delta_id(&mut inner)?;
                let count = decode_array_len(&mut inner)?;
                let mut commit_oids = Vec::new();
                for _ in 0..count {
                    commit_oids.push(
                        decode_bin(&mut inner)?
                            .try_into()
                            .map_err(|_| CodecError::InvalidLength)?,
                    );
                }
                skip_extra(&mut inner, n - 2)?;
                Self::WorktreeSetGitVersion {
                    worktree,
                    commit_oids,
                }
            }
            8 | 10 | 13 | 15 | 16 | 17 | 22 => {
                let raw = EncodedValue::read(&mut inner)?;
                match tag {
                    8 => Self::CreateWorktree(raw),
                    10 => Self::WorktreeReset(raw),
                    13 => Self::CreateTimeline(raw),
                    15 => Self::WorktreeSetMergeBase(raw),
                    16 => Self::WorktreeSetRemoteBranch(raw),
                    17 => Self::WorktreeSetMergeBaseV2(raw),
                    22 => Self::WorktreeRefreshMergeBase(raw),
                    _ => unreachable!(),
                }
            }
            _ => return Ok(Self::Unknown(whole)),
        };
        if !inner.is_empty() {
            return Err(CodecError::InvalidLength);
        }
        Ok(delta)
    }
}

fn payload_arity(input: &mut &[u8], min: u32) -> Result<u32, CodecError> {
    let n = decode_array_len(input)?;
    if n < min {
        Err(CodecError::InvalidLength)
    } else {
        Ok(n)
    }
}
fn skip_extra(input: &mut &[u8], count: u32) -> Result<(), CodecError> {
    for _ in 0..count {
        skip_value(input, 0)?;
    }
    Ok(())
}

/// 0x105d3dec0 writes `[id, nil, authored_parent, deltas]`. Decoder
/// 0x105d3db08 discards the second field and skips future fields.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryDeltaBatch {
    pub id: DeltaBatchId,
    pub authored_parent: HistoryVersion,
    pub deltas: Vec<HistoryDelta>,
}

impl HistoryDeltaBatch {
    /// 0x105d7726c: first MergeWorktree event extends the authored parent
    /// with its target parent; absent one, native returns a borrowed parent.
    pub fn causal_parent(&self) -> Cow<'_, HistoryVersion> {
        for delta in &self.deltas {
            if let HistoryDelta::MergeWorktree(merge) = delta {
                let mut parent = self.authored_parent.clone();
                parent.union(&merge.target_parent);
                return Cow::Owned(parent);
            }
        }
        Cow::Borrowed(&self.authored_parent)
    }

    pub fn encode_versioned(&self, out: &mut Vec<u8>) {
        out.push(0x94);
        encode_delta_id(&self.id.0, out);
        out.push(0xc0);
        encode_history_version(&self.authored_parent, out);
        encode_array_len(self.deltas.len().try_into().expect("batch too long"), out);
        for delta in &self.deltas {
            delta.encode_versioned(out);
        }
    }

    pub fn decode_versioned(input: &mut &[u8]) -> Result<Self, CodecError> {
        let n = payload_arity(input, 4)?;
        let id = DeltaBatchId(decode_delta_id(input)?);
        skip_value(input, 0)?;
        let authored_parent = decode_history_version(input)?;
        let count = decode_array_len(input)?;
        let mut deltas = Vec::new();
        for _ in 0..count {
            deltas.push(HistoryDelta::decode_versioned(input)?);
        }
        skip_extra(input, n - 4)?;
        Ok(Self {
            id,
            authored_parent,
            deltas,
        })
    }
}

// 0x105d3f3f4 calls rmp::write_str at 0x1062db338 for the sole
// CreateScratchBuffer payload field.
fn encode_str(value: &str, out: &mut Vec<u8>) {
    let n: u32 = value.len().try_into().expect("string too long");
    if n <= 31 {
        out.push(0xa0 | n as u8);
    } else if n <= u8::MAX as u32 {
        out.extend_from_slice(&[0xd9, n as u8]);
    } else if n <= u16::MAX as u32 {
        out.push(0xda);
        out.extend_from_slice(&(n as u16).to_be_bytes());
    } else {
        out.push(0xdb);
        out.extend_from_slice(&n.to_be_bytes());
    }
    out.extend_from_slice(value.as_bytes());
}

/// Option<String> at 0x10620f514 writes [] or [str].
fn encode_optional_string(value: Option<&str>, out: &mut Vec<u8>) {
    if let Some(text) = value {
        out.push(0x91);
        encode_str(text, out);
    } else {
        out.push(0x90);
    }
}

fn decode_optional_string(input: &mut &[u8]) -> Result<Option<String>, CodecError> {
    match decode_array_len(input)? {
        0 => Ok(None),
        1 => Ok(Some(decode_str(input)?.to_owned())),
        _ => Err(CodecError::InvalidLength),
    }
}

fn decode_str<'a>(input: &mut &'a [u8]) -> Result<&'a str, CodecError> {
    let Some((&marker, tail)) = input.split_first() else {
        return Err(CodecError::Truncated);
    };
    *input = tail;
    let n = match marker {
        0xa0..=0xbf => (marker & 31) as usize,
        0xd9 => read_be::<1>(input)? as usize,
        0xda => read_be::<2>(input)? as usize,
        0xdb => read_be::<4>(input)? as usize,
        _ => return Err(CodecError::UnexpectedMarker(marker)),
    };
    if input.len() < n {
        return Err(CodecError::Truncated);
    }
    let (head, rest) = input.split_at(n);
    *input = rest;
    std::str::from_utf8(head).map_err(|_| CodecError::InvalidLength)
}

fn read_be<const N: usize>(input: &mut &[u8]) -> Result<u32, CodecError> {
    if input.len() < N {
        return Err(CodecError::Truncated);
    }
    let (head, tail) = input.split_at(N);
    *input = tail;
    let mut n = 0u32;
    for &b in head {
        n = (n << 8) | b as u32;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::causal::{ActorId, ActorUuid};

    #[test]
    fn operation_wire_matches_native_outer_tags_and_object_fields() {
        // Encoder 0x105d3ee3c case 4 writes [4,[RegisterId,bin]], while
        // 0x105d3c24c and 0x105dc89f8 write [1,bin] for a FieldId.
        let set = HistoryDelta::RegisterSet {
            register: RegisterId::Field(FieldId::new(vec![1, 2, 3]).unwrap()),
            value: vec![7],
        };
        let mut wire = Vec::new();
        set.encode_versioned(&mut wire);
        assert_eq!(wire, [0x92, 4, 0x92, 0x92, 1, 0xc4, 3, 1, 2, 3, 0xc4, 1, 7]);
        let mut input = wire.as_slice();
        assert_eq!(HistoryDelta::decode_versioned(&mut input), Ok(set));
        assert!(input.is_empty());

        // 0x105d3f04c writes [12,[u32]] with rmp's shortest uint form.
        wire.clear();
        HistoryDelta::SetSerializedVersion { version: 0x1234 }.encode_versioned(&mut wire);
        assert_eq!(wire, [0x92, 12, 0x91, 0xcd, 0x12, 0x34]);

        // Its native u32 reader admits a positive signed integer marker, but
        // the recovered u32 field cannot hold a larger unsigned wire value.
        let mut signed = &[0x92, 12, 0x91, 0xd0, 1][..];
        assert_eq!(
            HistoryDelta::decode_versioned(&mut signed),
            Ok(HistoryDelta::SetSerializedVersion { version: 1 })
        );
        let mut overflow = &[0x92, 12, 0x91, 0xcf, 0, 0, 0, 1, 0, 0, 0, 0][..];
        assert_eq!(
            HistoryDelta::decode_versioned(&mut overflow),
            Err(CodecError::InvalidLength)
        );
    }

    #[test]
    fn merge_event_extends_authored_parent_and_unknown_wire_survives() {
        // 0x105d7726c selects the first non-sign-bit event; native encoder
        // 0x105d3ee3c maps that event to MergeWorktree's 8-field wire tag19.
        let actor = ActorId::Uuid(ActorUuid([9; 16]));
        let id1 = DeltaBatchId(DeltaId::new(1, actor));
        let id2 = DeltaBatchId(DeltaId::new(2, actor));
        let nil = EncodedValue::new(vec![0xc0]).unwrap();
        let merge = HistoryDelta::MergeWorktree(MergeWorktreeDelta {
            worktree_id: DeltaId::new(3, actor),
            target_parent: HistoryVersion::from_id(id2),
            remaining_fields: std::array::from_fn(|_| nil.clone()),
        });
        let batch = HistoryDeltaBatch {
            id: DeltaBatchId(DeltaId::new(4, actor)),
            authored_parent: HistoryVersion::from_id(id1),
            deltas: vec![HistoryDelta::CreateMap, merge],
        };
        assert_eq!(
            batch.causal_parent().as_ref(),
            &HistoryVersion::from_ids([id1, id2])
        );
        let mut wire = Vec::new();
        batch.encode_versioned(&mut wire);
        assert_eq!(wire[0], 0x94);
        let mut input = wire.as_slice();
        let decoded = HistoryDeltaBatch::decode_versioned(&mut input).unwrap();
        assert_eq!(
            decoded.causal_parent().as_ref(),
            batch.causal_parent().as_ref()
        );
        assert!(input.is_empty());

        // Tag 14 is absent from native dispatch; read_unknown_enum_variant
        // retains its complete versioned value rather than inventing a case.
        let unknown_bytes = [0x92, 14, 0x90];
        let mut input = unknown_bytes.as_slice();
        let unknown = HistoryDelta::decode_versioned(&mut input).unwrap();
        assert!(matches!(unknown, HistoryDelta::Unknown(_)));
        let mut encoded = Vec::new();
        unknown.encode_versioned(&mut encoded);
        assert_eq!(encoded, unknown_bytes);
    }
}
