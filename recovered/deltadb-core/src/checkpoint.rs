//! Recovered checkpoint framing and durable scheduling transitions.
//!
//! Numeric publication phase meanings and full checkpoint contents remain
//! unproved. Exact source addresses and SQL are in analysis/design/checkpoint.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::causal::{DeltaId, HistoryVersion, TimelineId};
use crate::codec::{self, CodecError};
use crate::delta::{MapId, RegisterId, ScratchBufferId};

/// `HistoryCheckpoint::deserialize_versioned`, 0x10617ccc0.
pub const CHECKPOINT_MAGIC: &[u8; 8] = b"DLTACKPT";
pub const CHECKPOINT_HEADER_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointFrame<'a> {
    LegacyMessagePack(&'a [u8]),
    Version1MessagePack(&'a [u8]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointFrameError {
    Empty,
    TruncatedHeader,
    WrongMagic,
    UnsupportedVersion(u32),
}

/// 0x10617ccc0: a first byte other than `D` takes the legacy MessagePack path;
/// `D` commits to an eight-byte magic and four-byte big-endian version.
pub fn parse_checkpoint_frame(bytes: &[u8]) -> Result<CheckpointFrame<'_>, CheckpointFrameError> {
    let Some(&first) = bytes.first() else {
        return Err(CheckpointFrameError::Empty);
    };
    if first != CHECKPOINT_MAGIC[0] {
        return Ok(CheckpointFrame::LegacyMessagePack(bytes));
    }
    if bytes.len() < 8 {
        return Err(CheckpointFrameError::TruncatedHeader);
    }
    if &bytes[..8] != CHECKPOINT_MAGIC {
        return Err(CheckpointFrameError::WrongMagic);
    }
    if bytes.len() < 12 {
        return Err(CheckpointFrameError::TruncatedHeader);
    }
    let version = u32::from_be_bytes(bytes[8..12].try_into().expect("checked header length"));
    if version != CHECKPOINT_HEADER_VERSION {
        return Err(CheckpointFrameError::UnsupportedVersion(version));
    }
    Ok(CheckpointFrame::Version1MessagePack(&bytes[12..]))
}

/// `CachedCheckpointBase` at 0x10616b5f4 / 0x10616b1dc. The first two
/// members form its build identity in the decoder; the third is normalized
/// through `HistoryVersion::from_ids` on decode. Field use beyond this codec
/// has not been established, so these names stay structural.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedCheckpointBase {
    pub identity_uuid: [u8; 16],
    pub identity_delta_id: DeltaId,
    pub version: HistoryVersion,
}

/// 0x10616b5f4: `[UUID, DeltaId, Vec<DeltaBatchId>]` as a MessagePack
/// three-element array. UUID encoding is byte-exact at 0x105e0367c; the
/// canonical causal codec handles the nested DeltaId and version array.
pub fn encode_cached_checkpoint_base(value: &CachedCheckpointBase, out: &mut Vec<u8>) {
    out.push(0x93);
    codec::encode_bin(&value.identity_uuid, out);
    codec::encode_delta_id(&value.identity_delta_id, out);
    codec::encode_history_version(&value.version, out);
}

/// 0x10616b1dc: three fields are required; later fields are consumed and
/// ignored for forward compatibility. A decoded ID list is sorted/deduplicated.
pub fn decode_cached_checkpoint_base(
    input: &mut &[u8],
) -> Result<CachedCheckpointBase, CodecError> {
    let len = codec::decode_array_len(input)?;
    if len < 3 {
        return Err(CodecError::InvalidLength);
    }
    let raw_uuid = codec::decode_bin(input)?;
    let identity_uuid: [u8; 16] = raw_uuid.try_into().map_err(|_| CodecError::InvalidLength)?;
    let identity_delta_id = codec::decode_delta_id(input)?;
    let version = codec::decode_history_version(input)?;
    for _ in 3..len {
        codec::skip_value(input, 0)?;
    }
    Ok(CachedCheckpointBase {
        identity_uuid,
        identity_delta_id,
        version,
    })
}

/// Top-level fields read by `HistoryCheckpoint::deserialize_versioned` at
/// 0x10617ccc0. Each collection is retained as its exact MessagePack value;
/// this view does not claim to validate the nested register/map/worktree
/// records or the checkpoint's object hashes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryCheckpointManifestView<'a> {
    pub registers: &'a [u8],
    pub map_entries: &'a [u8],
    pub scratch_buffer_refs: &'a [u8],
    pub worktrees: &'a [u8],
    pub field_5_u32: u32,
    pub map_ids: Option<&'a [u8]>,
    pub register_object_refs: Option<&'a [u8]>,
    pub map_object_refs: Option<&'a [u8]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointManifestLayoutError {
    Frame(CheckpointFrameError),
    Wire(CodecError),
    MissingRequiredField,
}

fn take_raw_array<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], CodecError> {
    let start = *input;
    let mut header = start;
    codec::decode_array_len(&mut header)?;
    codec::skip_value(input, 0)?;
    Ok(&start[..start.len() - input.len()])
}

fn take_raw_value<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], CodecError> {
    let start = *input;
    codec::skip_value(input, 0)?;
    Ok(&start[..start.len() - input.len()])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointRegisterView<'a> {
    pub id: RegisterId,
    pub value: &'a [u8],
    pub last_delta_id: DeltaId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointMapEntryView<'a> {
    pub id: MapId,
    pub first_bytes: &'a [u8],
    pub second_bytes: &'a [u8],
    pub last_delta_id: DeltaId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointObjectRefView<Id> {
    pub id: Id,
    pub oid: [u8; 20],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointScratchBufferRefView<'a> {
    pub id: ScratchBufferId,
    pub oid: [u8; 20],
    pub fragment_index_raw: &'a [u8],
    pub field_4_bool: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointWorktreeView<'a> {
    pub id: DeltaId,
    pub local_repository_id_raw: &'a [u8],
    pub head_raw: &'a [u8],
    pub file_tree_entries: Option<&'a [u8]>,
    pub inodes: Option<&'a [u8]>,
    pub repository_version_raw: Option<&'a [u8]>,
}

/// 0x106158ae0: each register is a versioned array of at least three
/// members: RegisterId, `Bytes`, and DeltaId. Later members are skipped.
pub fn inspect_checkpoint_registers(
    collection: &[u8],
) -> Result<Vec<CheckpointRegisterView<'_>>, CodecError> {
    let mut input = collection;
    let count = codec::decode_array_len(&mut input)?;
    let mut records = Vec::new();
    for _ in 0..count {
        let len = codec::decode_array_len(&mut input)?;
        if len < 3 {
            return Err(CodecError::InvalidLength);
        }
        let id = RegisterId::decode_versioned(&mut input)?;
        let value = codec::decode_bin(&mut input)?;
        let last_delta_id = codec::decode_delta_id(&mut input)?;
        for _ in 3..len {
            codec::skip_value(&mut input, 0)?;
        }
        records.push(CheckpointRegisterView {
            id,
            value,
            last_delta_id,
        });
    }
    if !input.is_empty() {
        return Err(CodecError::InvalidLength);
    }
    Ok(records)
}

/// 0x1061597d8: each map entry is a versioned array of at least four
/// members: MapId, two binary values, and DeltaId. Later members are skipped.
pub fn inspect_checkpoint_map_entries(
    collection: &[u8],
) -> Result<Vec<CheckpointMapEntryView<'_>>, CodecError> {
    let mut input = collection;
    let count = codec::decode_array_len(&mut input)?;
    let mut records = Vec::new();
    for _ in 0..count {
        let len = codec::decode_array_len(&mut input)?;
        if len < 4 {
            return Err(CodecError::InvalidLength);
        }
        let id = MapId::decode_versioned(&mut input)?;
        let first_bytes = codec::decode_bin(&mut input)?;
        let second_bytes = codec::decode_bin(&mut input)?;
        let last_delta_id = codec::decode_delta_id(&mut input)?;
        for _ in 4..len {
            codec::skip_value(&mut input, 0)?;
        }
        records.push(CheckpointMapEntryView {
            id,
            first_bytes,
            second_bytes,
            last_delta_id,
        });
    }
    if !input.is_empty() {
        return Err(CodecError::InvalidLength);
    }
    Ok(records)
}

/// 0x106159d20 / 0x106159fdc: both object-reference variants have a
/// two-member envelope, their typed ID followed by a binary OID. The exact
/// 20-byte requirement comes from the called array decoder at 0x105dcd4ac.
fn inspect_checkpoint_object_refs<Id>(
    collection: &[u8],
    decode_id: fn(&mut &[u8]) -> Result<Id, CodecError>,
) -> Result<Vec<CheckpointObjectRefView<Id>>, CodecError> {
    let mut input = collection;
    let count = codec::decode_array_len(&mut input)?;
    let mut records = Vec::new();
    for _ in 0..count {
        let len = codec::decode_array_len(&mut input)?;
        if len < 2 {
            return Err(CodecError::InvalidLength);
        }
        let id = decode_id(&mut input)?;
        let oid = codec::decode_bin(&mut input)?
            .try_into()
            .map_err(|_| CodecError::InvalidLength)?;
        for _ in 2..len {
            codec::skip_value(&mut input, 0)?;
        }
        records.push(CheckpointObjectRefView { id, oid });
    }
    if !input.is_empty() {
        return Err(CodecError::InvalidLength);
    }
    Ok(records)
}

pub fn inspect_checkpoint_register_object_refs(
    collection: &[u8],
) -> Result<Vec<CheckpointObjectRefView<RegisterId>>, CodecError> {
    inspect_checkpoint_object_refs(collection, RegisterId::decode_versioned)
}

pub fn inspect_checkpoint_map_object_refs(
    collection: &[u8],
) -> Result<Vec<CheckpointObjectRefView<MapId>>, CodecError> {
    inspect_checkpoint_object_refs(collection, MapId::decode_versioned)
}

/// 0x106159304: ScratchBufferId, bin20 OID, FragmentIndexSnapshot<DeltaId>,
/// then an optional boolean. A missing fourth field or nil decodes as false.
/// The fragment index retains its raw bytes pending its full codec.
pub fn inspect_checkpoint_scratch_buffer_refs(
    collection: &[u8],
) -> Result<Vec<CheckpointScratchBufferRefView<'_>>, CodecError> {
    let mut input = collection;
    let count = codec::decode_array_len(&mut input)?;
    let mut records = Vec::new();
    for _ in 0..count {
        let len = codec::decode_array_len(&mut input)?;
        if len < 3 {
            return Err(CodecError::InvalidLength);
        }
        let id = ScratchBufferId::decode_versioned(&mut input)?;
        let oid = codec::decode_bin(&mut input)?
            .try_into()
            .map_err(|_| CodecError::InvalidLength)?;
        let fragment_index_raw = take_raw_value(&mut input)?;
        let field_4_bool = if len >= 4 {
            let marker = *input.first().ok_or(CodecError::Truncated)?;
            input = &input[1..];
            match marker {
                0xc0 | 0xc2 => false,
                0xc3 => true,
                _ => return Err(CodecError::UnexpectedMarker(marker)),
            }
        } else {
            false
        };
        for _ in 4..len {
            codec::skip_value(&mut input, 0)?;
        }
        records.push(CheckpointScratchBufferRefView {
            id,
            oid,
            fragment_index_raw,
            field_4_bool,
        });
    }
    if !input.is_empty() {
        return Err(CodecError::InvalidLength);
    }
    Ok(records)
}

/// 0x10615d8ec: a worktree begins with DeltaId, LocalRepositoryId and
/// WorktreeHead. Fields 4–6 hold file-tree entries, checkpoint inodes and
/// RepositoryVersion when present. Later fields include retired slots and
/// optional merge/version data; they are consumed but not interpreted here.
pub fn inspect_checkpoint_worktrees(
    collection: &[u8],
) -> Result<Vec<CheckpointWorktreeView<'_>>, CodecError> {
    let mut input = collection;
    let count = codec::decode_array_len(&mut input)?;
    let mut records = Vec::new();
    for _ in 0..count {
        let len = codec::decode_array_len(&mut input)?;
        if len < 3 {
            return Err(CodecError::InvalidLength);
        }
        let id = codec::decode_delta_id(&mut input)?;
        let local_repository_id_raw = take_raw_value(&mut input)?;
        let head_raw = take_raw_value(&mut input)?;
        let file_tree_entries = if len >= 4 {
            Some(take_raw_array(&mut input)?)
        } else {
            None
        };
        let inodes = if len >= 5 {
            Some(take_raw_array(&mut input)?)
        } else {
            None
        };
        let repository_version_raw = if len >= 6 {
            Some(take_raw_value(&mut input)?)
        } else {
            None
        };
        for _ in 6..len {
            codec::skip_value(&mut input, 0)?;
        }
        records.push(CheckpointWorktreeView {
            id,
            local_repository_id_raw,
            head_raw,
            file_tree_entries,
            inodes,
            repository_version_raw,
        });
    }
    if !input.is_empty() {
        return Err(CodecError::InvalidLength);
    }
    Ok(records)
}

/// Direct OIDs from the scratch-buffer, register-object, and map-object
/// reference collections. `HistoryCheckpoint::object_oids` at 0x106185010
/// reads these three collections, then also visits selected worktree file
/// variants before sorting and deduplicating. That worktree variant predicate
/// is not reconstructed here, so this function is deliberately named for
/// the direct references only.
pub fn direct_checkpoint_object_oids(
    manifest: &HistoryCheckpointManifestView<'_>,
) -> Result<Vec<[u8; 20]>, CodecError> {
    let mut oids: Vec<_> = inspect_checkpoint_scratch_buffer_refs(manifest.scratch_buffer_refs)?
        .into_iter()
        .map(|reference| reference.oid)
        .collect();
    if let Some(collection) = manifest.register_object_refs {
        oids.extend(
            inspect_checkpoint_register_object_refs(collection)?
                .into_iter()
                .map(|reference| reference.oid),
        );
    }
    if let Some(collection) = manifest.map_object_refs {
        oids.extend(
            inspect_checkpoint_map_object_refs(collection)?
                .into_iter()
                .map(|reference| reference.oid),
        );
    }
    oids.sort_unstable();
    oids.dedup();
    Ok(oids)
}

/// Worktree-file branch in `HistoryCheckpoint::object_oids`, 0x106185010.
/// The first native u64 word is tested against
/// the two high-bit variants before the 20-byte OID at native +0x160 is read.
/// This is a native-memory discriminant rule, not a MessagePack tag decoder.
pub fn worktree_file_native_variant_references_oid(discriminant: u64) -> bool {
    matches!(discriminant, 0x8000_0000_0000_0000 | 0x8000_0000_0000_0001)
}

fn take_optional_raw_array<'a>(input: &mut &'a [u8]) -> Result<Option<&'a [u8]>, CodecError> {
    if input.first() == Some(&0xc0) {
        *input = &input[1..];
        Ok(None)
    } else {
        take_raw_array(input).map(Some)
    }
}

/// The primitive `u32` decoder at 0x105dad830 also accepts nonnegative
/// signed MessagePack integer markers d0–d3, unlike the causal uint decoder.
fn decode_checkpoint_u32(input: &mut &[u8]) -> Result<u32, CodecError> {
    let marker = *input.first().ok_or(CodecError::Truncated)?;
    let signed_width = match marker {
        0xd0 => 1,
        0xd1 => 2,
        0xd2 => 4,
        0xd3 => 8,
        _ => {
            return u32::try_from(codec::decode_uint(input)?)
                .map_err(|_| CodecError::InvalidLength);
        }
    };
    if input.len() < 1 + signed_width {
        return Err(CodecError::Truncated);
    }
    let bytes = &input[1..1 + signed_width];
    let value = match marker {
        0xd0 => i8::from_be_bytes([bytes[0]]) as i64,
        0xd1 => i16::from_be_bytes(bytes.try_into().expect("checked length")) as i64,
        0xd2 => i32::from_be_bytes(bytes.try_into().expect("checked length")) as i64,
        _ => i64::from_be_bytes(bytes.try_into().expect("checked length")),
    };
    *input = &input[1 + signed_width..];
    u32::try_from(value).map_err(|_| CodecError::InvalidLength)
}

/// 0x10617ccc0: inspect the eight-field checkpoint manifest envelope. The
/// original decoder defaults field 5 to zero and fields 6–8 to absent when
/// reading older four-field arrays, and skips any later array members.
pub fn inspect_history_checkpoint_manifest(
    checkpoint_bytes: &[u8],
) -> Result<HistoryCheckpointManifestView<'_>, CheckpointManifestLayoutError> {
    let frame =
        parse_checkpoint_frame(checkpoint_bytes).map_err(CheckpointManifestLayoutError::Frame)?;
    let mut input = match frame {
        CheckpointFrame::LegacyMessagePack(bytes) | CheckpointFrame::Version1MessagePack(bytes) => {
            bytes
        }
    };
    let len = codec::decode_array_len(&mut input).map_err(CheckpointManifestLayoutError::Wire)?;
    if len < 4 {
        return Err(CheckpointManifestLayoutError::MissingRequiredField);
    }
    let registers = take_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?;
    let map_entries = take_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?;
    let scratch_buffer_refs =
        take_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?;
    let worktrees = take_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?;
    let field_5_u32 = if len >= 5 {
        decode_checkpoint_u32(&mut input).map_err(CheckpointManifestLayoutError::Wire)?
    } else {
        0
    };
    let map_ids = if len >= 6 {
        take_optional_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?
    } else {
        None
    };
    let register_object_refs = if len >= 7 {
        take_optional_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?
    } else {
        None
    };
    let map_object_refs = if len >= 8 {
        take_optional_raw_array(&mut input).map_err(CheckpointManifestLayoutError::Wire)?
    } else {
        None
    };
    for _ in 8..len {
        codec::skip_value(&mut input, 0).map_err(CheckpointManifestLayoutError::Wire)?;
    }
    Ok(HistoryCheckpointManifestView {
        registers,
        map_entries,
        scratch_buffer_refs,
        worktrees,
        field_5_u32,
        map_ids,
        register_object_refs,
        map_object_refs,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointInstallError {
    SnapshotVersionMismatch,
    ExistingMaterializationNeedsBackendDecision,
}

/// First guard in `StoredHistory::install_checkpoint_snapshot`, 0x105d6844c.
/// The native function compares each 32-byte batch ID and rejects unequal
/// frontiers before `initialize_recent_snapshot_versions` or any insertion.
pub fn validate_checkpoint_snapshot_version(
    requested: &HistoryVersion,
    snapshot: &HistoryVersion,
) -> Result<(), CheckpointInstallError> {
    if requested == snapshot {
        Ok(())
    } else {
        Err(CheckpointInstallError::SnapshotVersionMismatch)
    }
}

/// The two outcomes of the existing-materialization backend query inside
/// `HistoryDag::install_checkpoint` at 0x1062929ec. `None` is required when
/// there is no prior materialization; `Some` supplies the original backend
/// result whose implementation is not reconstructed here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExistingMaterializationDecision {
    Retain,
    ReplaceWithCheckpoint,
}

/// Exact in-memory fields touched by the successful DAG checkpoint branch.
/// This is a projection of `HistoryDag`, not its storage backend or the
/// surrounding `StoredHistory` snapshot and pin manager.
#[derive(Debug, Default, Clone)]
pub struct DagCheckpointProjection {
    pub latest_frontiers: HashMap<TimelineId, HistoryVersion>,
    pub materialized_frontiers: HashMap<TimelineId, HistoryVersion>,
    pub staged_epochs: Vec<(TimelineId, HistoryVersion)>,
    pub dirty_timelines: HashSet<TimelineId>,
    pub max_timestamp: u64,
}

impl DagCheckpointProjection {
    /// `HistoryDag::install_checkpoint`, 0x1062929ec. Prior latest-frontier
    /// equality determines the boolean result and epoch staging. The maximum
    /// timestamp is updated even when equal. Missing materialization takes
    /// the initial-set branch; existing materialization needs the backend
    /// decision before this projection can proceed. Both branches mark the
    /// timeline dirty and cache the incoming frontier.
    pub fn install_frontier(
        &mut self,
        timeline: TimelineId,
        incoming: &HistoryVersion,
        existing_materialization_decision: Option<ExistingMaterializationDecision>,
    ) -> Result<bool, CheckpointInstallError> {
        let materialization_exists = self.materialized_frontiers.contains_key(&timeline);
        if materialization_exists && existing_materialization_decision.is_none() {
            return Err(CheckpointInstallError::ExistingMaterializationNeedsBackendDecision);
        }
        let changed = self.latest_frontiers.get(&timeline) != Some(incoming);
        self.max_timestamp = self.max_timestamp.max(incoming.max_timestamp());
        if !materialization_exists
            || existing_materialization_decision
                == Some(ExistingMaterializationDecision::ReplaceWithCheckpoint)
        {
            self.materialized_frontiers
                .insert(timeline, incoming.clone());
        }
        if changed {
            self.staged_epochs.push((timeline, incoming.clone()));
        }
        self.dirty_timelines.insert(timeline);
        self.latest_frontiers.insert(timeline, incoming.clone());
        Ok(changed)
    }
}

/// `CheckpointPublicationPhase::from_sql`, 0x1062f694c. No named states are
/// recovered from this discriminant decoder, so names remain numeric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CheckpointPublicationPhase {
    Phase0 = 0,
    Phase1 = 1,
    Phase2 = 2,
    Phase3 = 3,
    Phase4 = 4,
    Phase5 = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownPublicationPhase(pub i64);

impl CheckpointPublicationPhase {
    pub fn from_sql(value: i64) -> Result<Self, UnknownPublicationPhase> {
        match value {
            0 => Ok(Self::Phase0),
            1 => Ok(Self::Phase1),
            2 => Ok(Self::Phase2),
            3 => Ok(Self::Phase3),
            4 => Ok(Self::Phase4),
            5 => Ok(Self::Phase5),
            other => Err(UnknownPublicationPhase(other)),
        }
    }

    pub fn sql_value(self) -> i64 {
        self as i64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckpointPublicationId(pub [u8; 16]);

/// Durable fields involved in the recovered phase query. The table has more
/// columns for generation, timeline, version and replication state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckpointPublicationState {
    pub id: CheckpointPublicationId,
    pub history_key: i64,
    pub phase: CheckpointPublicationPhase,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicationTransitionError {
    NegativeUpdateTime,
    UpdateBeforeCreation,
}

/// Byte-exact SQL from 0x1091fa0a3, referenced by 0x105eaa858.
pub const TRANSITION_PUBLICATION_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/transition_publication_phase.sql");

/// 0x105eaa858: compare expected phase and UUID, then update phase and time.
/// The original SQL has no adjacency check between the six phase values.
pub fn transition_publication_phase(
    rows: &mut [CheckpointPublicationState],
    id: CheckpointPublicationId,
    expected: CheckpointPublicationPhase,
    next: CheckpointPublicationPhase,
    now_ms: i64,
) -> Result<bool, PublicationTransitionError> {
    if now_ms < 0 {
        return Err(PublicationTransitionError::NegativeUpdateTime);
    }
    let Some(row) = rows
        .iter_mut()
        .find(|row| row.id == id && row.phase == expected)
    else {
        return Ok(false);
    };
    if now_ms < row.created_at_ms {
        return Err(PublicationTransitionError::UpdateBeforeCreation);
    }
    row.phase = next;
    row.updated_at_ms = now_ms;
    Ok(true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SnapshotEvolutionId(pub [u8; 16]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimelineEvolutionKey {
    pub history_key: i64,
    pub timeline_actor: i64,
    pub timeline_timestamp: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimelineEvolutionState {
    pub target_version_key: i64,
    pub active_evolution: Option<SnapshotEvolutionId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotEvolutionWork {
    pub work_order: i64,
    pub evolution: SnapshotEvolutionId,
}

/// Byte-exact SQL statements referenced at 0x105eac378, 0x105e9e548,
/// 0x105e9f09c and 0x105e96d54, respectively.
pub const RECORD_TIMELINE_TARGET_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/record_timeline_target.sql");
pub const ATTACH_TIMELINE_EVOLUTION_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/attach_timeline_evolution.sql");
pub const FINISH_TIMELINE_EVOLUTION_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/finish_timeline_evolution.sql");
pub const NEXT_TIMELINE_EVOLUTION_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/next_timeline_evolution.sql");

/// Local projection of `history_timeline_snapshot_evolution_states`.
#[derive(Debug, Default, Clone)]
pub struct TimelineEvolutionStates {
    rows: BTreeMap<TimelineEvolutionKey, TimelineEvolutionState>,
}

impl TimelineEvolutionStates {
    pub fn get(&self, key: TimelineEvolutionKey) -> Option<&TimelineEvolutionState> {
        self.rows.get(&key)
    }

    /// 0x105eac378: upsert only target_version_key, retaining any active UUID.
    pub fn record_target(&mut self, key: TimelineEvolutionKey, target_version_key: i64) {
        self.rows
            .entry(key)
            .and_modify(|state| state.target_version_key = target_version_key)
            .or_insert(TimelineEvolutionState {
                target_version_key,
                active_evolution: None,
            });
    }

    /// 0x105e9e548: an existing row is attached only when the target matches
    /// and active UUID is null or already this evolution.
    pub fn attach(
        &mut self,
        key: TimelineEvolutionKey,
        target_version_key: i64,
        evolution: SnapshotEvolutionId,
    ) -> bool {
        let Some(state) = self.rows.get_mut(&key) else {
            return false;
        };
        if state.target_version_key != target_version_key
            || state
                .active_evolution
                .is_some_and(|active| active != evolution)
        {
            return false;
        }
        state.active_evolution = Some(evolution);
        true
    }

    /// 0x105e9f09c: clear all rows in this history attached to this UUID.
    pub fn finish(&mut self, history_key: i64, evolution: SnapshotEvolutionId) -> usize {
        let mut cleared = 0;
        for (key, state) in &mut self.rows {
            if key.history_key == history_key && state.active_evolution == Some(evolution) {
                state.active_evolution = None;
                cleared += 1;
            }
        }
        cleared
    }

    /// 0x105e96d54: join active UUIDs to work rows and select the least unique
    /// work_order for the requested history. Missing work rows are excluded.
    pub fn next_active(
        &self,
        history_key: i64,
        work: &[SnapshotEvolutionWork],
    ) -> Option<SnapshotEvolutionId> {
        work.iter()
            .filter(|candidate| {
                self.rows.iter().any(|(key, state)| {
                    key.history_key == history_key
                        && state.active_evolution == Some(candidate.evolution)
                })
            })
            .min_by_key(|candidate| candidate.work_order)
            .map(|candidate| candidate.evolution)
    }
}

/// Exact SQL for the checkpoint builder's monotone dirty queue. Native callers:
/// 0x105eb3644 (record), 0x105eb09e4 (next), 0x105eb3e88 (finish evaluation),
/// 0x105eb1574 (requeue).
pub const RECORD_BUILDER_STATE_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/record_builder_state.sql");
pub const RECORD_BUILDER_WORK_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/record_builder_work.sql");
pub const NEXT_BUILDER_WORK_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/next_builder_work.sql");
pub const FINISH_BUILDER_DELETE_WORK_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/finish_builder_delete_work.sql");
pub const FINISH_BUILDER_SETTLE_STATE_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/finish_builder_settle_state.sql");
pub const FINISH_BUILDER_WORK_REQUEUE_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/finish_builder_work_requeue.sql");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckpointBuilderTimelineState {
    pub observed_through_sequence: i64,
    pub desired_settled_through_sequence: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckpointBuilderWork {
    pub work_order: i64,
    pub key: TimelineEvolutionKey,
    pub last_dirtied_by_sequence: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointBuilderError {
    NegativeSequence,
    WorkOrderOverflow,
    DuplicateWork,
}

/// Projection of the two builder tables. Each method below represents one
/// observed SQL statement or its explicit two-statement caller. The owner of
/// transaction commit/rollback is outside this module and remains under study.
#[derive(Debug, Clone)]
pub struct CheckpointBuilderQueue {
    states: BTreeMap<TimelineEvolutionKey, CheckpointBuilderTimelineState>,
    work: BTreeMap<TimelineEvolutionKey, CheckpointBuilderWork>,
    next_work_order: i64,
}

impl Default for CheckpointBuilderQueue {
    fn default() -> Self {
        Self {
            states: BTreeMap::new(),
            work: BTreeMap::new(),
            next_work_order: 1,
        }
    }
}

impl CheckpointBuilderQueue {
    pub fn state(&self, key: TimelineEvolutionKey) -> Option<&CheckpointBuilderTimelineState> {
        self.states.get(&key)
    }

    pub fn work(&self, key: TimelineEvolutionKey) -> Option<&CheckpointBuilderWork> {
        self.work.get(&key)
    }

    /// 0x105eb3644: both observed and dirty sequences use SQL `MAX` on
    /// conflict, so an older update cannot move either counter backward.
    pub fn record_update(
        &mut self,
        key: TimelineEvolutionKey,
        observed_through_sequence: i64,
        last_dirtied_by_sequence: i64,
    ) -> Result<(), CheckpointBuilderError> {
        if observed_through_sequence < 0 || last_dirtied_by_sequence < 0 {
            return Err(CheckpointBuilderError::NegativeSequence);
        }
        let next = if self.work.contains_key(&key) {
            self.next_work_order
        } else {
            self.next_work_order
                .checked_add(1)
                .ok_or(CheckpointBuilderError::WorkOrderOverflow)?
        };
        self.states
            .entry(key)
            .and_modify(|state| {
                state.observed_through_sequence = state
                    .observed_through_sequence
                    .max(observed_through_sequence)
            })
            .or_insert(CheckpointBuilderTimelineState {
                observed_through_sequence,
                desired_settled_through_sequence: None,
            });
        self.work
            .entry(key)
            .and_modify(|row| {
                row.last_dirtied_by_sequence =
                    row.last_dirtied_by_sequence.max(last_dirtied_by_sequence)
            })
            .or_insert_with(|| {
                self.next_work_order = next;
                CheckpointBuilderWork {
                    work_order: next - 1,
                    key,
                    last_dirtied_by_sequence,
                }
            });
        Ok(())
    }

    /// 0x105eb09e4: pick the least work_order in this history.
    pub fn next_work(&self, history_key: i64) -> Option<CheckpointBuilderWork> {
        self.work
            .values()
            .filter(|row| row.key.history_key == history_key)
            .min_by_key(|row| row.work_order)
            .copied()
    }

    /// First SQL statement in 0x105eb3e88: delete only if the queued item's
    /// work order, timeline and dirty sequence still match the evaluation.
    pub fn delete_work_if_unchanged(&mut self, expected: CheckpointBuilderWork) -> bool {
        if self.work.get(&expected.key) != Some(&expected) {
            return false;
        }
        self.work.remove(&expected.key);
        true
    }

    /// Second SQL statement in 0x105eb3e88: settle only if the observed
    /// sequence is still the one that was evaluated.
    pub fn settle_if_observed(
        &mut self,
        key: TimelineEvolutionKey,
        expected_observed: i64,
        desired_settled: i64,
    ) -> Result<bool, CheckpointBuilderError> {
        if desired_settled < 0 {
            return Err(CheckpointBuilderError::NegativeSequence);
        }
        let Some(state) = self.states.get_mut(&key) else {
            return Ok(false);
        };
        if state.observed_through_sequence != expected_observed {
            return Ok(false);
        }
        state.desired_settled_through_sequence = Some(desired_settled);
        Ok(true)
    }

    /// 0x105eb1574: insert work again from the current observed sequence.
    /// The caller's guarded DELETE occurs separately before this statement.
    pub fn requeue_from_observed(
        &mut self,
        key: TimelineEvolutionKey,
    ) -> Result<bool, CheckpointBuilderError> {
        let Some(state) = self.states.get(&key) else {
            return Ok(false);
        };
        if self.work.contains_key(&key) {
            // The original INSERT lacks ON CONFLICT and raises a SQL error.
            return Err(CheckpointBuilderError::DuplicateWork);
        }
        let next = self
            .next_work_order
            .checked_add(1)
            .ok_or(CheckpointBuilderError::WorkOrderOverflow)?;
        self.work.insert(
            key,
            CheckpointBuilderWork {
                work_order: self.next_work_order,
                key,
                last_dirtied_by_sequence: state.observed_through_sequence,
            },
        );
        self.next_work_order = next;
        Ok(true)
    }
}

/// Byte-exact archive selection and cursor SQL from
/// `prune_next_archived_history_replication_pack`, 0x105eae194.
pub const NEXT_ARCHIVED_PACK_TO_PRUNE_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/next_archived_pack_to_prune.sql");
pub const PRUNE_PACK_CURSOR_CAS_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/prune_pack_cursor_cas.sql");
pub const PRUNE_PACK_METADATA_DELETE_SQL: &str =
    include_str!("../../../analysis/design/checkpoint/sql/prune_pack_metadata_delete.sql");

/// Columns of `history_replication_archive_packs` used by the prune queries.
/// The encoded pack contents and delta range parser are outside this slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedReplicationPack {
    pub history_key: i64,
    pub generation: i64,
    pub sequence: i64,
    pub delta_batch_count: i64,
    pub delta_ranges: Option<String>,
    pub next_delta_index_to_prune: Option<i64>,
}

/// SQL projection of the archived-pack pruning cursor. Mutation represents
/// individual SQL statements, not the surrounding multi-statement transaction.
#[derive(Debug, Default, Clone)]
pub struct ArchivedPackPruneQueue {
    rows: Vec<ArchivedReplicationPack>,
}

impl ArchivedPackPruneQueue {
    /// Construct a projection from table rows, whose primary key is unique.
    pub fn from_rows(rows: Vec<ArchivedReplicationPack>) -> Self {
        Self { rows }
    }

    pub fn get(
        &self,
        history_key: i64,
        generation: i64,
        sequence: i64,
    ) -> Option<&ArchivedReplicationPack> {
        self.rows.iter().find(|pack| {
            pack.history_key == history_key
                && pack.generation == generation
                && pack.sequence == sequence
        })
    }

    /// 0x105eae194 / 0x1091fa8c8. The subquery takes the sequence at
    /// `OFFSET retained_newest` in descending order over *all* packs, then
    /// returns the oldest cursor-bearing pack no newer than that boundary.
    pub fn next_eligible(
        &self,
        history_key: i64,
        generation: i64,
        retained_newest: usize,
    ) -> Option<&ArchivedReplicationPack> {
        let mut sequences: Vec<_> = self
            .rows
            .iter()
            .filter(|pack| pack.history_key == history_key && pack.generation == generation)
            .map(|pack| pack.sequence)
            .collect();
        sequences.sort_unstable_by(|left, right| right.cmp(left));
        let cutoff = *sequences.get(retained_newest)?;
        self.rows
            .iter()
            .filter(|pack| {
                pack.history_key == history_key
                    && pack.generation == generation
                    && pack.delta_batch_count > 0
                    && pack.next_delta_index_to_prune.is_some()
                    && pack.sequence <= cutoff
            })
            .min_by_key(|pack| pack.sequence)
    }

    /// 0x105eae194 / 0x1091fadf3. SQL `delta_ranges = ?` does not match a
    /// NULL column, even if the bound parameter is also NULL.
    pub fn compare_and_set_cursor(
        &mut self,
        history_key: i64,
        generation: i64,
        sequence: i64,
        expected_ranges: Option<&str>,
        expected_cursor: i64,
        next_cursor: Option<i64>,
    ) -> bool {
        if next_cursor.is_some_and(|next| next < 0) {
            return false;
        }
        let Some(pack) = self.rows.iter_mut().find(|pack| {
            pack.history_key == history_key
                && pack.generation == generation
                && pack.sequence == sequence
        }) else {
            return false;
        };
        if pack
            .delta_ranges
            .as_deref()
            .zip(expected_ranges)
            .is_none_or(|(actual, expected)| actual != expected)
            || pack.next_delta_index_to_prune != Some(expected_cursor)
        {
            return false;
        }
        pack.next_delta_index_to_prune = next_cursor;
        true
    }

    /// 0x105eae194 / 0x1091fb186. Completion clears the cursor by pack key.
    pub fn mark_fully_pruned(&mut self, history_key: i64, generation: i64, sequence: i64) -> bool {
        let Some(pack) = self.rows.iter_mut().find(|pack| {
            pack.history_key == history_key
                && pack.generation == generation
                && pack.sequence == sequence
        }) else {
            return false;
        };
        pack.next_delta_index_to_prune = None;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::causal::{ActorId, ActorUuid, DeltaBatchId};

    // Byte contract from 0x10617ccc0. A little-endian interpretation would
    // accept the third fixture and reject the first.
    #[test]
    fn checkpoint_header_has_big_endian_version_and_reserves_d_prefix() {
        assert_eq!(
            parse_checkpoint_frame(b"DLTACKPT\0\0\0\x01\x90"),
            Ok(CheckpointFrame::Version1MessagePack(&[0x90]))
        );
        assert_eq!(
            parse_checkpoint_frame(b"\x90"),
            Ok(CheckpointFrame::LegacyMessagePack(&[0x90]))
        );
        assert_eq!(
            parse_checkpoint_frame(b"DLTACKPT\x01\0\0\0\x90"),
            Err(CheckpointFrameError::UnsupportedVersion(0x0100_0000))
        );
        assert_eq!(
            parse_checkpoint_frame(b"D"),
            Err(CheckpointFrameError::TruncatedHeader)
        );
    }

    // The original 0x10616b5f4 emits array3, UUID bin16, nested DeltaId,
    // then a version ID array. The fixture is written as wire bytes, not
    // generated by the recovered encoder; 0x10616b1dc skips surplus fields.
    #[test]
    fn cached_checkpoint_base_has_original_nested_messagepack_shape() {
        let actor = ActorId::Uuid(ActorUuid([2; 16]));
        let identity_delta_id = DeltaId::new(7, actor);
        let value = CachedCheckpointBase {
            identity_uuid: [1; 16],
            identity_delta_id,
            version: HistoryVersion::from_id(DeltaBatchId(DeltaId::new(9, actor))),
        };
        let mut expected = vec![0x93, 0xc4, 0x10];
        expected.extend_from_slice(&[1; 16]);
        expected.extend_from_slice(&[0x92, 7, 0x92, 1, 0xc4, 0x10]);
        expected.extend_from_slice(&[2; 16]);
        expected.extend_from_slice(&[0x91, 0x92, 9, 0x92, 1, 0xc4, 0x10]);
        expected.extend_from_slice(&[2; 16]);
        let mut encoded = Vec::new();
        encode_cached_checkpoint_base(&value, &mut encoded);
        assert_eq!(encoded, expected);
        let mut input = encoded.as_slice();
        assert_eq!(decode_cached_checkpoint_base(&mut input), Ok(value.clone()));
        assert!(input.is_empty());
        let mut extended = encoded;
        extended[0] = 0x94;
        extended.push(0xc0);
        let mut input = extended.as_slice();
        assert_eq!(decode_cached_checkpoint_base(&mut input), Ok(value));
        assert!(input.is_empty());
    }

    // Original 0x10617ccc0 reads four required vectors, defaults the u32 and
    // three option fields for an older array, and consumes members after eight.
    #[test]
    fn checkpoint_manifest_envelope_preserves_old_and_extended_arrays() {
        let legacy = [0x94, 0x90, 0x90, 0x90, 0x90];
        let view = inspect_history_checkpoint_manifest(&legacy).unwrap();
        assert_eq!(view.registers, &[0x90]);
        assert_eq!(view.worktrees, &[0x90]);
        assert_eq!(view.field_5_u32, 0);
        assert_eq!(view.map_ids, None);
        let mut framed = b"DLTACKPT\0\0\0\x01".to_vec();
        framed.extend_from_slice(&[0x99, 0x90, 0x90, 0x90, 0x90, 2, 0x90, 0xc0, 0x90, 0xc0]);
        let view = inspect_history_checkpoint_manifest(&framed).unwrap();
        assert_eq!(view.field_5_u32, 2);
        assert_eq!(view.map_ids, Some(&[0x90][..]));
        assert_eq!(view.register_object_refs, None);
        assert_eq!(view.map_object_refs, Some(&[0x90][..]));
        let signed_scalar = [0x95, 0x90, 0x90, 0x90, 0x90, 0xd0, 0x7f];
        assert_eq!(
            inspect_history_checkpoint_manifest(&signed_scalar)
                .unwrap()
                .field_5_u32,
            127
        );
        let negative_scalar = [0x95, 0x90, 0x90, 0x90, 0x90, 0xd0, 0xff];
        assert_eq!(
            inspect_history_checkpoint_manifest(&negative_scalar),
            Err(CheckpointManifestLayoutError::Wire(
                CodecError::InvalidLength
            ))
        );
        assert_eq!(
            inspect_history_checkpoint_manifest(&[0x93, 0x90, 0x90, 0x90]),
            Err(CheckpointManifestLayoutError::MissingRequiredField)
        );
    }

    // 0x106158ae0, 0x1061597d8, 0x106159d20 and 0x105dcd4ac
    // establish record arities, bin fields, and the exactly-20-byte OID.
    // This fixture is handwritten MessagePack; ID payloads remain opaque.
    #[test]
    fn checkpoint_nested_records_expose_binary_fields_and_oid_width() {
        let mut id = vec![0x92, 0];
        id.extend_from_slice(&[0x92, 7, 0x92, 1, 0xc4, 0x10]);
        id.extend_from_slice(&[2; 16]);
        let mut register = vec![0x91, 0x94];
        register.extend_from_slice(&id);
        register.extend_from_slice(&[0xc4, 2, 0xaa, 0xbb]);
        register.extend_from_slice(&[0x92, 9, 0x92, 1, 0xc4, 0x10]);
        register.extend_from_slice(&[2; 16]);
        register.push(0xc0);
        let records = inspect_checkpoint_registers(&register).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0].id,
            RegisterId::Delta(DeltaId::new(7, ActorId::Uuid(ActorUuid([2; 16]))))
        );
        assert_eq!(records[0].value, &[0xaa, 0xbb]);
        assert_eq!(records[0].last_delta_id.timestamp, 9);

        let mut map = vec![0x91, 0x94];
        map.extend_from_slice(&id);
        map.extend_from_slice(&[0xc4, 1, 0x41, 0xc4, 1, 0x42]);
        map.extend_from_slice(&[0x92, 9, 0x92, 1, 0xc4, 0x10]);
        map.extend_from_slice(&[2; 16]);
        let records = inspect_checkpoint_map_entries(&map).unwrap();
        assert_eq!(records[0].first_bytes, b"A");
        assert_eq!(records[0].second_bytes, b"B");

        let mut refs = vec![0x91, 0x93];
        refs.extend_from_slice(&id);
        refs.extend_from_slice(&[0xc4, 0x14]);
        refs.extend_from_slice(&[3; 20]);
        refs.push(0xc0);
        let refs_view = inspect_checkpoint_register_object_refs(&refs).unwrap();
        assert_eq!(
            refs_view[0].id,
            RegisterId::Delta(DeltaId::new(7, ActorId::Uuid(ActorUuid([2; 16]))))
        );
        assert_eq!(refs_view[0].oid, [3; 20]);
        let oid_len_offset = 2 + id.len() + 1;
        refs[oid_len_offset] = 19;
        assert_eq!(
            inspect_checkpoint_register_object_refs(&refs),
            Err(CodecError::InvalidLength)
        );
        let mut map_ref = vec![0x91, 0x92, 0x92, 1, 0xc4, 1, 0x46, 0xc4, 0x14];
        map_ref.extend_from_slice(&[4; 20]);
        let map_refs_view = inspect_checkpoint_map_object_refs(&map_ref).unwrap();
        assert_eq!(
            map_refs_view[0].id,
            MapId::Field(crate::delta::FieldId::new([0x46]).unwrap())
        );
        assert_eq!(map_refs_view[0].oid, [4; 20]);
    }

    // 0x106159304 defaults the absent/nil fourth field to false;
    // 0x10615d8ec accepts a three-field worktree and later file-tree,
    // inode and repository-version slots in that order.
    #[test]
    fn checkpoint_scratch_and_worktree_envelopes_keep_versioned_fields() {
        let mut scratch = vec![0x91, 0x94, 0x92, 1, 0xc4, 1, 0x55, 0xc4, 0x14];
        scratch.extend_from_slice(&[8; 20]);
        scratch.extend_from_slice(&[0x90, 0xc3]);
        let refs = inspect_checkpoint_scratch_buffer_refs(&scratch).unwrap();
        assert_eq!(
            refs[0].id,
            ScratchBufferId::Field(crate::delta::FieldId::new([0x55]).unwrap())
        );
        assert_eq!(refs[0].oid, [8; 20]);
        assert_eq!(refs[0].fragment_index_raw, &[0x90]);
        assert!(refs[0].field_4_bool);
        *scratch.last_mut().unwrap() = 0xc0;
        assert!(!inspect_checkpoint_scratch_buffer_refs(&scratch).unwrap()[0].field_4_bool);
        scratch[1] = 0x93;
        scratch.pop();
        assert!(!inspect_checkpoint_scratch_buffer_refs(&scratch).unwrap()[0].field_4_bool);

        let mut worktree = vec![0x91, 0x97, 0x92, 12, 0x92, 1, 0xc4, 0x10];
        worktree.extend_from_slice(&[6; 16]);
        worktree.extend_from_slice(&[0xc0, 0x90, 0x90, 0x90, 0xc0, 0xc0]);
        let views = inspect_checkpoint_worktrees(&worktree).unwrap();
        assert_eq!(views[0].id.timestamp, 12);
        assert_eq!(views[0].local_repository_id_raw, &[0xc0]);
        assert_eq!(views[0].head_raw, &[0x90]);
        assert_eq!(views[0].file_tree_entries, Some(&[0x90][..]));
        assert_eq!(views[0].inodes, Some(&[0x90][..]));
        assert_eq!(views[0].repository_version_raw, Some(&[0xc0][..]));
        let mut older = worktree;
        older[1] = 0x93;
        older.truncate(older.len() - 4);
        let older_view = inspect_checkpoint_worktrees(&older).unwrap();
        assert_eq!(older_view[0].file_tree_entries, None);

        let mut map_ref = vec![0x91, 0x92, 0x92, 1, 0xc4, 1, 0x46, 0xc4, 0x14];
        map_ref.extend_from_slice(&[4; 20]);
        let manifest = HistoryCheckpointManifestView {
            registers: &[0x90],
            map_entries: &[0x90],
            scratch_buffer_refs: &scratch,
            worktrees: &[0x90],
            field_5_u32: 0,
            map_ids: None,
            register_object_refs: None,
            map_object_refs: Some(&map_ref),
        };
        assert_eq!(
            direct_checkpoint_object_oids(&manifest).unwrap(),
            vec![[4; 20], [8; 20]]
        );
        assert!(!worktree_file_native_variant_references_oid(0));
        assert!(worktree_file_native_variant_references_oid(
            0x8000_0000_0000_0000
        ));
        assert!(worktree_file_native_variant_references_oid(
            0x8000_0000_0000_0001
        ));
        assert!(!worktree_file_native_variant_references_oid(
            0x8000_0000_0000_0002
        ));
    }

    // 0x105d6844c compares the complete frontier before any mutation;
    // 0x1062929ec stages only a changed frontier and always updates the
    // timestamp, dirty marker and cache after materialization resolution.
    #[test]
    fn checkpoint_install_validates_snapshot_and_stages_only_new_frontier() {
        let actor = ActorId::Uuid(ActorUuid([4; 16]));
        let timeline = TimelineId(DeltaId::new(1, actor));
        let first = HistoryVersion::from_id(DeltaBatchId(DeltaId::new(10, actor)));
        let next = HistoryVersion::from_id(DeltaBatchId(DeltaId::new(20, actor)));
        assert_eq!(
            validate_checkpoint_snapshot_version(&first, &next),
            Err(CheckpointInstallError::SnapshotVersionMismatch)
        );
        let mut state = DagCheckpointProjection::default();
        assert_eq!(state.install_frontier(timeline, &first, None), Ok(true));
        assert_eq!(state.max_timestamp, 10);
        assert_eq!(state.staged_epochs.len(), 1);
        assert_eq!(state.materialized_frontiers.get(&timeline), Some(&first));
        assert_eq!(
            state.install_frontier(timeline, &first, None),
            Err(CheckpointInstallError::ExistingMaterializationNeedsBackendDecision)
        );
        assert_eq!(
            state.install_frontier(
                timeline,
                &first,
                Some(ExistingMaterializationDecision::Retain)
            ),
            Ok(false)
        );
        assert_eq!(state.staged_epochs.len(), 1);
        assert_eq!(
            state.install_frontier(
                timeline,
                &next,
                Some(ExistingMaterializationDecision::Retain)
            ),
            Ok(true)
        );
        assert_eq!(state.latest_frontiers.get(&timeline), Some(&next));
        assert_eq!(state.materialized_frontiers.get(&timeline), Some(&first));
        assert_eq!(state.max_timestamp, 20);
        assert_eq!(state.staged_epochs.len(), 2);
        assert!(state.dirty_timelines.contains(&timeline));
        assert_eq!(
            state.install_frontier(
                timeline,
                &next,
                Some(ExistingMaterializationDecision::ReplaceWithCheckpoint)
            ),
            Ok(false)
        );
        assert_eq!(state.materialized_frontiers.get(&timeline), Some(&next));
    }

    // Independent contract is the original WHERE phase=? and table time
    // constraint, preserved as exact SQL in analysis/design/checkpoint/sql.
    #[test]
    fn publication_phase_transition_is_guarded_by_old_phase() {
        let id = CheckpointPublicationId([1; 16]);
        let mut rows = [CheckpointPublicationState {
            id,
            history_key: 8,
            phase: CheckpointPublicationPhase::Phase0,
            created_at_ms: 100,
            updated_at_ms: 100,
        }];
        assert_eq!(
            transition_publication_phase(
                &mut rows,
                id,
                CheckpointPublicationPhase::Phase1,
                CheckpointPublicationPhase::Phase5,
                101,
            ),
            Ok(false)
        );
        assert_eq!(rows[0].phase, CheckpointPublicationPhase::Phase0);
        assert_eq!(
            transition_publication_phase(
                &mut rows,
                id,
                CheckpointPublicationPhase::Phase0,
                CheckpointPublicationPhase::Phase5,
                99,
            ),
            Err(PublicationTransitionError::UpdateBeforeCreation)
        );
        assert_eq!(
            transition_publication_phase(
                &mut rows,
                id,
                CheckpointPublicationPhase::Phase0,
                CheckpointPublicationPhase::Phase5,
                101,
            ),
            Ok(true)
        );
        assert_eq!(rows[0].phase, CheckpointPublicationPhase::Phase5);
    }

    // Original attach SQL guards both target key and active UUID. This test
    // fails if an obsolete target or competing evolution steals a timeline.
    #[test]
    fn timeline_evolution_guards_attachment_and_preserves_active_on_retarget() {
        let key = TimelineEvolutionKey {
            history_key: 3,
            timeline_actor: 4,
            timeline_timestamp: 5,
        };
        let a = SnapshotEvolutionId([1; 16]);
        let b = SnapshotEvolutionId([2; 16]);
        let mut states = TimelineEvolutionStates::default();
        states.record_target(key, 10);
        assert!(!states.attach(key, 9, a));
        assert!(states.attach(key, 10, a));
        assert!(!states.attach(key, 10, b));
        assert!(states.attach(key, 10, a));
        states.record_target(key, 11);
        assert_eq!(states.get(key).unwrap().active_evolution, Some(a));
        assert!(!states.attach(key, 11, b));
        assert_eq!(states.finish(3, a), 1);
        assert!(states.attach(key, 11, b));
        assert_eq!(
            states.next_active(
                3,
                &[SnapshotEvolutionWork {
                    work_order: 7,
                    evolution: b,
                }]
            ),
            Some(b)
        );
    }

    // The extracted SQL uses MAX on both counters and guards completion with
    // the dirty and observed values. This catches stale evaluations clearing
    // work that a newer replication sequence has dirtied.
    #[test]
    fn builder_keeps_newer_work_when_old_evaluation_finishes() {
        let key = TimelineEvolutionKey {
            history_key: 3,
            timeline_actor: 4,
            timeline_timestamp: 5,
        };
        let mut queue = CheckpointBuilderQueue::default();
        queue.record_update(key, 8, 8).unwrap();
        let old = queue.next_work(3).unwrap();
        queue.record_update(key, 7, 9).unwrap();
        assert_eq!(queue.state(key).unwrap().observed_through_sequence, 8);
        assert!(!queue.delete_work_if_unchanged(old));
        assert_eq!(queue.work(key).unwrap().last_dirtied_by_sequence, 9);
        let current = queue.next_work(3).unwrap();
        assert!(queue.delete_work_if_unchanged(current));
        queue.record_update(key, 10, 10).unwrap();
        assert_eq!(queue.settle_if_observed(key, 8, 8), Ok(false));
        assert_eq!(queue.settle_if_observed(key, 10, 10), Ok(true));
        assert_eq!(
            queue.state(key).unwrap().desired_settled_through_sequence,
            Some(10)
        );
    }

    // The binary's SELECT takes a retention cutoff from all pack sequences,
    // then applies cursor eligibility. Its UPDATE compares both serialized
    // delta_ranges and the prior cursor; SQL equality cannot match NULL.
    #[test]
    fn archive_prune_cursor_respects_retention_and_old_value_guard() {
        let mut packs = ArchivedPackPruneQueue::from_rows(
            [
                (10, 2, Some("0:2")),
                (11, 0, Some("")),
                (12, 2, None),
                (13, 2, Some("0:2")),
            ]
            .into_iter()
            .map(
                |(sequence, delta_batch_count, delta_ranges)| ArchivedReplicationPack {
                    history_key: 3,
                    generation: 4,
                    sequence,
                    delta_batch_count,
                    delta_ranges: delta_ranges.map(str::to_owned),
                    next_delta_index_to_prune: Some(0),
                },
            )
            .collect(),
        );
        assert_eq!(packs.next_eligible(3, 4, 1).unwrap().sequence, 10);
        assert!(!packs.compare_and_set_cursor(3, 4, 10, Some("wrong"), 0, Some(1)));
        assert!(!packs.compare_and_set_cursor(3, 4, 10, Some("0:2"), 1, Some(1)));
        assert!(packs.compare_and_set_cursor(3, 4, 10, Some("0:2"), 0, Some(1)));
        assert!(!packs.compare_and_set_cursor(3, 4, 12, None, 0, Some(1)));
        assert!(packs.mark_fully_pruned(3, 4, 10));
        assert_eq!(packs.next_eligible(3, 4, 1).unwrap().sequence, 12);
        assert!(packs.next_eligible(3, 4, 3).is_none());
    }
}
