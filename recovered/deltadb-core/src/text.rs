//! Evidence-backed mechanisms of DeltaDB's fragment-based text model.
//!
//! The native implementation stores fragments in a summarized B-tree and
//! resolves aliases across divergent lineages. This module recovers semantic
//! operations for which the binary provides enough evidence. It does not
//! claim to implement the complete indexed three-way merge.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::ops::Range;

use crate::causal::DeltaId;
use crate::codec::{self, CodecError};

/// 0x10616fc5c: a native 40-byte ID comprises a 32-byte `delta_id` and
/// `is_base` at offset 32. The versioned encoder writes [DeltaId, bool].
/// Debug metadata at 0x1009a6230 supplies both original field names.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InsertionId<D> {
    pub delta_id: D,
    pub is_base: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeInsertionCursor {
    ResultFirst,
    IncomingFirst,
    AlignSameInsertion,
}

/// 0x10097fc30-0x10097fcec, inside WorktreeFragmentJoin::merge: compare
/// insertion delta IDs by timestamp, actor variant and payload, then compare
/// the `is_base` boolean. The larger ID is dispatched first; equal
/// insertion IDs enter a source-offset alignment branch. For DeltaId, the
/// nested ordering is independently recovered at 0x105d57ea4.
pub fn select_merge_insertion_cursor<D: Ord>(
    result: &InsertionId<D>,
    incoming: &InsertionId<D>,
) -> MergeInsertionCursor {
    match incoming.cmp(result) {
        Ordering::Greater => MergeInsertionCursor::IncomingFirst,
        Ordering::Less => MergeInsertionCursor::ResultFirst,
        Ordering::Equal => MergeInsertionCursor::AlignSameInsertion,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedInsertionStep {
    AdvanceIncomingPrefix(u64),
    JoinResultPrefix(u64),
    JoinAlignedSpan,
}

/// 0x10097fb60-0x10097fdb4: after equal insertion IDs, the merge loop
/// aligns source offsets before reconciling the same lineage. When incoming
/// starts earlier, it consumes at most its remaining extent; when result
/// starts earlier, it requests that result prefix from join_result_fragment.
/// The caller is responsible for advancing cursors and handling deletion
/// state; this is exactly the branch's offset decision.
pub fn select_shared_insertion_step(
    result_source_offset: u64,
    incoming_source_offset: u64,
    incoming_remaining: Extent,
) -> Result<SharedInsertionStep, TextRecoveryError> {
    if incoming_source_offset < result_source_offset {
        let gap = result_source_offset - incoming_source_offset;
        let length = match incoming_remaining {
            Extent::Finite(0) => return Err(TextRecoveryError::InvalidRange),
            Extent::Finite(remaining) => gap.min(remaining),
            Extent::Unbounded => gap,
        };
        return Ok(SharedInsertionStep::AdvanceIncomingPrefix(length));
    }
    if result_source_offset < incoming_source_offset {
        return Ok(SharedInsertionStep::JoinResultPrefix(
            incoming_source_offset - result_source_offset,
        ));
    }
    Ok(SharedInsertionStep::JoinAlignedSpan)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FragmentMergeStep {
    JoinIncoming,
    JoinResult,
    AdvanceIncomingPrefix(u64),
    JoinResultPrefix(u64),
    JoinSharedSpan,
}

/// 0x10097f5f8: projected core of the WorktreeFragmentJoin cursor loop.
/// Given two current fragments and their consumed source bytes, it chooses
/// which fragment helper runs next. Distinct insertion IDs dispatch in
/// descending order; equal IDs align source positions before a shared join.
/// The native implementation then mutates indexed fragments, aliases, and
/// length summaries; those effects are outside this pure decision function.
pub fn plan_fragment_merge_step<D: Ord>(
    result: &Fragment<D>,
    result_consumed: u64,
    incoming: &Fragment<D>,
    incoming_consumed: u64,
) -> Result<FragmentMergeStep, TextRecoveryError> {
    let remaining = |extent, consumed| match extent {
        Extent::Finite(len) if consumed < len => Ok(Extent::Finite(len - consumed)),
        Extent::Finite(_) => Err(TextRecoveryError::InvalidRange),
        Extent::Unbounded => Ok(Extent::Unbounded),
    };
    remaining(result.extent, result_consumed)?;
    let incoming_remaining = remaining(incoming.extent, incoming_consumed)?;
    match select_merge_insertion_cursor(&result.id.insertion, &incoming.id.insertion) {
        MergeInsertionCursor::ResultFirst => Ok(FragmentMergeStep::JoinResult),
        MergeInsertionCursor::IncomingFirst => Ok(FragmentMergeStep::JoinIncoming),
        MergeInsertionCursor::AlignSameInsertion => {
            let result_position = result
                .id
                .source_offset
                .checked_add(result_consumed)
                .ok_or(TextRecoveryError::RangeOverflow)?;
            let incoming_position = incoming
                .id
                .source_offset
                .checked_add(incoming_consumed)
                .ok_or(TextRecoveryError::RangeOverflow)?;
            match select_shared_insertion_step(
                result_position,
                incoming_position,
                incoming_remaining,
            )? {
                SharedInsertionStep::AdvanceIncomingPrefix(len) => {
                    Ok(FragmentMergeStep::AdvanceIncomingPrefix(len))
                }
                SharedInsertionStep::JoinResultPrefix(len) => {
                    Ok(FragmentMergeStep::JoinResultPrefix(len))
                }
                SharedInsertionStep::JoinAlignedSpan => Ok(FragmentMergeStep::JoinSharedSpan),
            }
        }
    }
}

impl<D> InsertionId<D> {
    pub fn new(delta_id: D, is_base: bool) -> Self {
        Self { delta_id, is_base }
    }

    fn supports_unbounded_content(&self) -> bool {
        self.is_base
    }
}

/// 0x100924ea4 (`FragmentIndex::join_distinct_merge_insertions`) walks the
/// incoming insertion-ID index and inserts only IDs absent from the receiver.
/// Its generated C has a branch for tag 2, but the ID codec at 0x10616fc5c
/// establishes that valid InsertionIds contain only a bool at this offset.
/// The native implementation uses B-trees; this function preserves its
/// set-join semantics without claiming its indexed storage layout.
pub fn join_distinct_merge_insertions<D: Clone + Eq>(
    receiver: &mut Vec<InsertionId<D>>,
    incoming: impl IntoIterator<Item = InsertionId<D>>,
) {
    for id in incoming {
        if !receiver.contains(&id) {
            receiver.push(id);
        }
    }
}

/// 0x10097a604, 0x100979f48: source offset followed by insertion ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FragmentId<D> {
    pub source_offset: u64,
    pub insertion: InsertionId<D>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extent {
    Finite(u64),
    Unbounded,
}

/// 0x100998128: deletion IDs form an ordered, deduplicated set, retained on
/// the fragment. 0x10097a164 and 0x100941d5c skip fragments with deletions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment<D: Ord> {
    pub id: FragmentId<D>,
    pub extent: Extent,
    pub deleted_by: BTreeSet<D>,
}

/// 0x105c4ad20 and 0x105c43cf4: FragmentIndex::new pushes one initial
/// Fragment. Its insertion ID carries the supplied delta_id and is_base=true;
/// its source offset is zero, its Length is Unbounded, and deletion IDs are
/// empty. FragmentIndex::empty (0x105c4af24) does not push this root.
pub fn initial_base_fragment<D: Ord>(delta_id: D) -> Fragment<D> {
    Fragment {
        id: FragmentId {
            source_offset: 0,
            insertion: InsertionId::new(delta_id, true),
        },
        extent: Extent::Unbounded,
        deleted_by: BTreeSet::new(),
    }
}

impl<D: Ord> Fragment<D> {
    pub fn delete(&mut self, delta: D) -> bool {
        self.deleted_by.insert(delta)
    }

    pub fn is_visible(&self) -> bool {
        self.deleted_by.is_empty()
    }

    /// 0x100850684: `apply_deferred_undeletes` clears the deletion count on
    /// the selected fragment after `join_result_fragment` has established its
    /// indexed target (0x10097e29c). The B-tree update then recomputes its
    /// visible-length summary. Target matching is the caller's precondition.
    pub fn apply_deferred_undelete(&mut self) {
        self.deleted_by.clear();
    }
}

/// 0x10097f478: after locating both B-tree cursor items, the merge helper
/// selects a target fragment only if the insertion IDs match and the target
/// source interval contains the result fragment's starting source offset.
/// This is the predicate after cursor validity has been established; it does
/// not perform the native index lookup or later alias/deletion mutations.
pub fn target_fragment_covers_result_source<D: Ord>(
    target: &Fragment<D>,
    result: &Fragment<D>,
) -> bool {
    if target.id.insertion != result.id.insertion
        || result.id.source_offset < target.id.source_offset
    {
        return false;
    }
    match target.extent {
        Extent::Unbounded => true,
        Extent::Finite(length) => {
            result.id.source_offset < target.id.source_offset.wrapping_add(length)
        }
    }
}

/// 0x10616fc5c: InsertionId<DeltaId> is persisted as [DeltaId, bool].
/// The bool is the native `is_base` field at offset 32 (0x1009a6230).
/// The nested DeltaId writer is recovered in `codec`.
pub fn encode_insertion_id(id: &InsertionId<DeltaId>, out: &mut Vec<u8>) {
    out.push(0x92);
    codec::encode_delta_id(&id.delta_id, out);
    out.push(if id.is_base { 0xc3 } else { 0xc2 });
}

/// 0x10616f97c: the decoder requires a MessagePack bool and skips surplus
/// array members. This reconstructs the canonical valid-payload path.
pub fn decode_insertion_id(input: &mut &[u8]) -> Result<InsertionId<DeltaId>, CodecError> {
    let n = codec::decode_array_len(input)?;
    if n < 2 {
        return Err(CodecError::InvalidLength);
    }
    let delta_id = codec::decode_delta_id(input)?;
    let (&marker, rest) = input.split_first().ok_or(CodecError::Truncated)?;
    *input = rest;
    let is_base = match marker {
        0xc2 => false,
        0xc3 => true,
        other => return Err(CodecError::UnexpectedMarker(other)),
    };
    for _ in 2..n {
        codec::skip_value(input, 0)?;
    }
    Ok(InsertionId::new(delta_id, is_base))
}

/// 0x101925dc0 and 0x105c1b7b0: FragmentId<DeltaId> writes
/// [InsertionId, source_offset]. The Fragment encoder in delta-app emits
/// these same two fields inline.
pub fn encode_fragment_id(id: &FragmentId<DeltaId>, out: &mut Vec<u8>) {
    out.push(0x92);
    encode_insertion_id(&id.insertion, out);
    codec::encode_uint(id.source_offset, out);
}

/// 0x10096135c: reads the insertion ID and source offset, then skips
/// surplus array members.
pub fn decode_fragment_id(input: &mut &[u8]) -> Result<FragmentId<DeltaId>, CodecError> {
    let n = codec::decode_array_len(input)?;
    if n < 2 {
        return Err(CodecError::InvalidLength);
    }
    let insertion = decode_insertion_id(input)?;
    let source_offset = codec::decode_nonnegative_int(input)?;
    for _ in 2..n {
        codec::skip_value(input, 0)?;
    }
    Ok(FragmentId {
        source_offset,
        insertion,
    })
}

/// 0x105c1ec58: native Length encodes Unbounded as scalar variant 1 and
/// Finite(n) as enum tuple [0, n].
pub fn encode_extent(extent: Extent, out: &mut Vec<u8>) {
    match extent {
        Extent::Unbounded => out.push(1),
        Extent::Finite(n) => {
            out.extend_from_slice(&[0x92, 0]);
            codec::encode_uint(n, out);
        }
    }
}

/// 0x105c1ea9c: native Length payloads. Its enum parser also accepts wider
/// MessagePack unsigned spellings of scalar variant 1 (0x105d8d314).
pub fn decode_extent(input: &mut &[u8]) -> Result<Extent, CodecError> {
    if !matches!(input.first(), Some(0x90..=0x9f | 0xdc | 0xdd)) {
        return if codec::decode_uint(input)? == 1 {
            Ok(Extent::Unbounded)
        } else {
            Err(CodecError::InvalidLength)
        };
    }
    if codec::decode_array_len(input)? != 2 || codec::decode_uint(input)? != 0 {
        return Err(CodecError::InvalidLength);
    }
    Ok(Extent::Finite(codec::decode_nonnegative_int(input)?))
}

/// 0x105c1b7b0: Fragment<DeltaId> persists as
/// [FragmentId, Length, [deleting DeltaId...]]. The native SmallVec encoder
/// retains its deletion IDs, including on invisible fragments.
pub fn encode_fragment(fragment: &Fragment<DeltaId>, out: &mut Vec<u8>) {
    out.push(0x93);
    encode_fragment_id(&fragment.id, out);
    encode_extent(fragment.extent, out);
    codec::encode_array_len(
        u32::try_from(fragment.deleted_by.len()).expect("fragment deletion count exceeds u32"),
        out,
    );
    for id in &fragment.deleted_by {
        codec::encode_delta_id(id, out);
    }
}

/// 0x105c1b48c: reads all three Fragment fields and skips surplus members.
/// A BTreeSet represents deletion IDs in the canonical sorted, unique form
/// established by Fragment::delete at 0x100998128.
pub fn decode_fragment(input: &mut &[u8]) -> Result<Fragment<DeltaId>, CodecError> {
    let n = codec::decode_array_len(input)?;
    if n < 3 {
        return Err(CodecError::InvalidLength);
    }
    let id = decode_fragment_id(input)?;
    let extent = decode_extent(input)?;
    let deletion_count = codec::decode_array_len(input)?;
    let mut deleted_by = BTreeSet::new();
    for _ in 0..deletion_count {
        deleted_by.insert(codec::decode_delta_id(input)?);
    }
    for _ in 3..n {
        codec::skip_value(input, 0)?;
    }
    Ok(Fragment {
        id,
        extent,
        deleted_by,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisibleSpan<D> {
    pub len: u64,
    pub id: FragmentId<D>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextRecoveryError {
    InvalidRange,
    RangeOverflow,
    RangeOutsideVisibleText,
    FragmentNotFound,
    MismatchedSharedFragment,
    UnboundedFragmentNotLast,
    UnboundedContentRequiresMarkedInsertion,
    RetainedRunsOverlap,
}

/// 0x1014fa678 (`validate_edit_ranges`) accepts ordered, disjoint half-open
/// edit ranges. Empty ranges at a shared boundary are valid. Each end must
/// fit a finite source length; an unbounded source omits that final check.
/// Native invalid ranges include the failing edit index in a structured
/// `InvalidFragmentLineage`; this semantic projection returns one error kind.
pub fn validate_edit_ranges(
    ranges: impl IntoIterator<Item = Range<u64>>,
    source_extent: Extent,
) -> Result<(), TextRecoveryError> {
    let mut previous_end = 0u64;
    for range in ranges {
        let within_source = match source_extent {
            Extent::Finite(len) => range.end <= len,
            Extent::Unbounded => true,
        };
        if !(previous_end <= range.start && range.start <= range.end && within_source) {
            return Err(TextRecoveryError::InvalidRange);
        }
        previous_end = range.end;
    }
    Ok(())
}

/// 0x10618d620 (`alias_span::clip_at_range`): clip the candidate length at
/// the next range boundary. The return value says whether `offset` lies
/// within the range whose start is `range_start`; a finite end is exclusive.
/// Original unchanged machine code matched this on ten boundary vectors.
/// The surrounding alias traversal remains unrecovered.
pub fn clip_alias_span_at_range(
    offset: u64,
    range_start: u64,
    range_end: Extent,
    length: &mut u64,
) -> bool {
    if range_start > offset {
        *length = (*length).min(range_start - offset);
        return false;
    }
    match range_end {
        Extent::Unbounded => true,
        Extent::Finite(end) if end <= offset => false,
        Extent::Finite(end) => {
            *length = (*length).min(end - offset);
            true
        }
    }
}

/// 0x100941d5c: clip live fragments to a half-open visible range, advance
/// each source offset, and require the emitted lengths to cover the range
/// exactly. This slice model replaces only the native B-tree cursor.
pub fn visible_spans<D: Clone + Ord>(
    fragments: &[Fragment<D>],
    start: u64,
    end: u64,
) -> Result<Vec<VisibleSpan<D>>, TextRecoveryError> {
    if start > end {
        return Err(TextRecoveryError::InvalidRange);
    }
    if start == end {
        return Ok(Vec::new());
    }
    let mut visible_offset = 0u64;
    let mut spans = Vec::new();
    let mut covered = 0u64;
    for (index, fragment) in fragments.iter().enumerate() {
        if !fragment.is_visible() {
            continue;
        }
        let fragment_end = match fragment.extent {
            Extent::Finite(len) => visible_offset
                .checked_add(len)
                .ok_or(TextRecoveryError::RangeOverflow)?,
            Extent::Unbounded => {
                if fragments[index + 1..].iter().any(Fragment::is_visible) {
                    return Err(TextRecoveryError::UnboundedFragmentNotLast);
                }
                u64::MAX
            }
        };
        let overlap_start = start.max(visible_offset);
        let overlap_end = end.min(fragment_end);
        if overlap_start < overlap_end {
            let source_offset = fragment
                .id
                .source_offset
                .checked_add(overlap_start - visible_offset)
                .ok_or(TextRecoveryError::RangeOverflow)?;
            let len = overlap_end - overlap_start;
            covered = covered
                .checked_add(len)
                .ok_or(TextRecoveryError::RangeOverflow)?;
            spans.push(VisibleSpan {
                len,
                id: FragmentId {
                    source_offset,
                    insertion: fragment.id.insertion.clone(),
                },
            });
        }
        visible_offset = fragment_end;
        if visible_offset >= end {
            break;
        }
    }
    if covered != end - start {
        return Err(TextRecoveryError::RangeOutsideVisibleText);
    }
    Ok(spans)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitOutcome<D> {
    AlreadyBoundary,
    Split { right_id: FragmentId<D> },
}

/// 0x100979f48: split an insertion lineage at its source offset. Both sides
/// retain deletion provenance. The right ID starts at the requested offset.
pub fn split_at_fragment_id<D: Clone + Ord>(
    fragments: &mut Vec<Fragment<D>>,
    at: &FragmentId<D>,
) -> Result<SplitOutcome<D>, TextRecoveryError> {
    let Some(index) = fragments.iter().position(|fragment| {
        fragment.id.insertion == at.insertion
            && fragment.id.source_offset <= at.source_offset
            && match fragment.extent {
                Extent::Finite(len) => fragment
                    .id
                    .source_offset
                    .checked_add(len)
                    .is_some_and(|end| at.source_offset < end),
                Extent::Unbounded => true,
            }
    }) else {
        return Err(TextRecoveryError::FragmentNotFound);
    };
    let left = &mut fragments[index];
    if at.source_offset == left.id.source_offset {
        return Ok(SplitOutcome::AlreadyBoundary);
    }
    let left_len = at.source_offset - left.id.source_offset;
    let right_extent = match left.extent {
        Extent::Finite(len) => Extent::Finite(len - left_len),
        Extent::Unbounded => Extent::Unbounded,
    };
    let right = Fragment {
        id: at.clone(),
        extent: right_extent,
        deleted_by: left.deleted_by.clone(),
    };
    left.extent = Extent::Finite(left_len);
    fragments.insert(index + 1, right);
    Ok(SplitOutcome::Split {
        right_id: at.clone(),
    })
}

/// 0x10097f5f8 (shared-fragment branches) and 0x1008503b8 (the indexed
/// update closure): once the merge cursor has aligned identical fragment
/// spans, it selects one side's deletion-ID set. If the merge hunk requests
/// suppression and that selected span is visible, it records the merge ID as
/// a deletion. It then replaces the result set, skipping an identical set.
/// The native caller decides which side wins and splits before this step;
/// this function requires those decisions as explicit inputs.
pub fn join_aligned_shared_fragment<D: Clone + Ord>(
    result: &mut Fragment<D>,
    selected: &Fragment<D>,
    merge_deletion_if_visible: Option<D>,
) -> Result<bool, TextRecoveryError> {
    if result.id != selected.id || result.extent != selected.extent {
        return Err(TextRecoveryError::MismatchedSharedFragment);
    }
    let mut selected_deletions = selected.deleted_by.clone();
    if selected_deletions.is_empty() {
        if let Some(merge_id) = merge_deletion_if_visible {
            selected_deletions.insert(merge_id);
        }
    }
    if result.deleted_by == selected_deletions {
        return Ok(false);
    }
    result.deleted_by = selected_deletions;
    Ok(true)
}

/// 0x10097f5f8 (new incoming-fragment branch): for the full-span case, the
/// selected incoming fragment is cloned into the result. Native code can
/// also construct a bounded prefix, which this function does not model. The
/// merge ID tombstones the clone only when the suppression flag is set and
/// its deletion set was empty.
pub fn materialize_incoming_merge_fragment<D: Clone + Ord>(
    incoming: &Fragment<D>,
    merge_deletion_if_visible: Option<D>,
) -> Fragment<D> {
    let mut merged = incoming.clone();
    if merged.deleted_by.is_empty() {
        if let Some(merge_id) = merge_deletion_if_visible {
            merged.delete(merge_id);
        }
    }
    merged
}

/// Native 64-byte content reference: source offset (8), insertion ID (40),
/// bound tag (8), and bound value (8). Evidence: 0x100941bbc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentRef<D> {
    pub source_offset: u64,
    pub insertion: InsertionId<D>,
    pub extent: Extent,
}

/// 0x100941bbc: coalesce only same-insertion, source-adjacent references.
/// Incoming unbounded references can extend a finite reference to infinity.
pub fn coalesce_content_refs<D: Clone + Eq>(
    refs: impl IntoIterator<Item = ContentRef<D>>,
) -> Result<Vec<ContentRef<D>>, TextRecoveryError> {
    let mut result: Vec<ContentRef<D>> = Vec::new();
    for reference in refs {
        if let Some(last) = result.last_mut() {
            if last.insertion == reference.insertion {
                if let Extent::Finite(last_len) = last.extent {
                    // 0x100941bbc: source-end overflow prevents a merge; it
                    // does not reject the pair. A length-sum overflow after
                    // a genuine adjacency remains an error.
                    if last
                        .source_offset
                        .checked_add(last_len)
                        .is_some_and(|end| end == reference.source_offset)
                    {
                        last.extent = match reference.extent {
                            Extent::Finite(next_len) => Extent::Finite(
                                last_len
                                    .checked_add(next_len)
                                    .ok_or(TextRecoveryError::RangeOverflow)?,
                            ),
                            Extent::Unbounded => Extent::Unbounded,
                        };
                        continue;
                    }
                }
            }
        }
        result.push(reference);
    }
    Ok(result)
}

/// 0x105ddb53c: omit empty finite spans, reject finite source-end overflow
/// and unbounded spans unless their insertion `is_base` field is true, then coalesce.
pub fn append_content_span<D: Clone + Eq>(
    output: &mut Vec<ContentRef<D>>,
    reference: ContentRef<D>,
) -> Result<(), TextRecoveryError> {
    match reference.extent {
        Extent::Finite(0) => return Ok(()),
        Extent::Finite(len) => {
            reference
                .source_offset
                .checked_add(len)
                .ok_or(TextRecoveryError::RangeOverflow)?;
        }
        Extent::Unbounded if !reference.insertion.supports_unbounded_content() => {
            return Err(TextRecoveryError::UnboundedContentRequiresMarkedInsertion);
        }
        Extent::Unbounded => {}
    }
    if let Some(last) = output.last_mut() {
        if last.insertion == reference.insertion {
            if let Extent::Finite(last_len) = last.extent {
                if last
                    .source_offset
                    .checked_add(last_len)
                    .is_some_and(|end| end == reference.source_offset)
                {
                    last.extent = match reference.extent {
                        Extent::Finite(next_len) => Extent::Finite(
                            last_len
                                .checked_add(next_len)
                                .ok_or(TextRecoveryError::RangeOverflow)?,
                        ),
                        Extent::Unbounded => Extent::Unbounded,
                    };
                    return Ok(());
                }
            }
        }
    }
    output.push(reference);
    Ok(())
}

/// 0x105ddacf4: 24-byte record mapping logical insertion bytes to retained
/// stored bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetainedInsertionRun {
    pub source_start: u64,
    pub stored_start: u64,
    pub len: u64,
}

/// 0x105ddacf4: reject overlapping source runs and coalesce runs adjacent
/// in both source and stored coordinates. All additions are checked.
pub fn coalesce_insertion_runs(
    runs: impl IntoIterator<Item = RetainedInsertionRun>,
) -> Result<Vec<RetainedInsertionRun>, TextRecoveryError> {
    let mut result: Vec<RetainedInsertionRun> = Vec::new();
    for run in runs {
        if let Some(last) = result.last_mut() {
            let source_end = last
                .source_start
                .checked_add(last.len)
                .ok_or(TextRecoveryError::RangeOverflow)?;
            if run.source_start < source_end {
                return Err(TextRecoveryError::RetainedRunsOverlap);
            }
            let stored_end = last
                .stored_start
                .checked_add(last.len)
                .ok_or(TextRecoveryError::RangeOverflow)?;
            if run.source_start == source_end && run.stored_start == stored_end {
                last.len = last
                    .len
                    .checked_add(run.len)
                    .ok_or(TextRecoveryError::RangeOverflow)?;
                continue;
            }
        }
        result.push(run);
    }
    Ok(result)
}

/// 0x10618cd8c: bare CR and CRLF become LF. No-CR input is borrowed.
pub fn normalize_inserted_text(input: &str) -> Cow<'_, str> {
    if !input.as_bytes().contains(&b'\r') {
        return Cow::Borrowed(input);
    }
    let mut normalized = String::with_capacity(input.len());
    let mut source = 0;
    for (offset, ch) in input.char_indices() {
        if ch == '\r' {
            normalized.push_str(&input[source..offset]);
            normalized.push('\n');
            source = offset + 1;
            if input.as_bytes().get(source) == Some(&b'\n') {
                source += 1;
            }
        } else if offset < source {
            continue;
        }
    }
    normalized.push_str(&input[source..]);
    Cow::Owned(normalized)
}

/// 0x10618cb04: subtract the number of complete CRLF pairs within
/// min(input.len(), offset). Unlike clipping, past-end offset excess remains.
/// The original-machine-code oracle confirmed this over 14 vectors.
pub fn normalized_offset(input: &str, offset: usize) -> usize {
    let prefix_end = input.len().min(offset);
    let removed = input.as_bytes()[..prefix_end]
        .windows(2)
        .filter(|pair| pair[0] == b'\r' && pair[1] == b'\n')
        .count();
    offset - removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_fragment_index_starts_with_unbounded_base_lineage() {
        let root = initial_base_fragment(7u64);
        assert_eq!(root.id.source_offset, 0);
        assert_eq!(root.id.insertion, InsertionId::new(7, true));
        assert_eq!(root.extent, Extent::Unbounded);
        assert!(root.is_visible());
    }

    #[test]
    fn split_preserves_tombstone_lineage_and_visible_source_offsets() {
        let insertion = InsertionId::new(7u64, false);
        let mut fragments = vec![Fragment {
            id: FragmentId {
                source_offset: 10,
                insertion: insertion.clone(),
            },
            extent: Extent::Finite(6),
            deleted_by: BTreeSet::new(),
        }];
        assert_eq!(
            visible_spans(&fragments, 2, 5).unwrap(),
            vec![VisibleSpan {
                len: 3,
                id: FragmentId {
                    source_offset: 12,
                    insertion: insertion.clone()
                }
            }]
        );
        fragments[0].delete(9u64);
        let split = FragmentId {
            source_offset: 13,
            insertion,
        };
        assert_eq!(
            split_at_fragment_id(&mut fragments, &split),
            Ok(SplitOutcome::Split { right_id: split })
        );
        assert_eq!(fragments[0].deleted_by, fragments[1].deleted_by);
        assert!(fragments[0].deleted_by.contains(&9u64));
        assert_eq!(
            visible_spans(&fragments, 0, 1),
            Err(TextRecoveryError::RangeOutsideVisibleText)
        );
    }

    #[test]
    fn content_projection_respects_source_identity_and_unbounded_tag() {
        let insertion = InsertionId::new(3u64, true);
        let mut spans = Vec::new();
        append_content_span(
            &mut spans,
            ContentRef {
                source_offset: 2,
                insertion: insertion.clone(),
                extent: Extent::Finite(3),
            },
        )
        .unwrap();
        append_content_span(
            &mut spans,
            ContentRef {
                source_offset: 5,
                insertion: insertion.clone(),
                extent: Extent::Unbounded,
            },
        )
        .unwrap();
        assert_eq!(
            spans,
            vec![ContentRef {
                source_offset: 2,
                insertion,
                extent: Extent::Unbounded,
            }]
        );
        assert_eq!(
            append_content_span(
                &mut spans,
                ContentRef {
                    source_offset: 8,
                    insertion: InsertionId::new(3u64, false),
                    extent: Extent::Unbounded,
                }
            ),
            Err(TextRecoveryError::UnboundedContentRequiresMarkedInsertion)
        );
        let overflowing_source_end = coalesce_content_refs([
            ContentRef {
                source_offset: u64::MAX,
                insertion: InsertionId::new(4u64, false),
                extent: Extent::Finite(2),
            },
            ContentRef {
                source_offset: 1,
                insertion: InsertionId::new(4u64, false),
                extent: Extent::Finite(1),
            },
        ])
        .unwrap();
        assert_eq!(overflowing_source_end.len(), 2);
    }

    #[test]
    fn merge_insertion_index_distinguishes_base_status() {
        let mut receiver = vec![InsertionId::new(4u64, false)];
        join_distinct_merge_insertions(
            &mut receiver,
            [
                InsertionId::new(4u64, false),
                InsertionId::new(4u64, true),
                InsertionId::new(4u64, true),
            ],
        );
        assert_eq!(
            receiver,
            vec![InsertionId::new(4u64, false), InsertionId::new(4u64, true),]
        );
    }

    #[test]
    fn concurrent_insertions_dispatch_larger_delta_actor_and_base_status_first() {
        use crate::causal::{ActorId, ActorUuid, DeltaId};

        let blob = ActorId::BlobOid([0; 20]);
        let uuid = ActorId::Uuid(ActorUuid([0; 16]));
        let result = InsertionId::new(DeltaId::new(8, blob), false);
        let incoming = InsertionId::new(DeltaId::new(9, blob), false);
        assert_eq!(
            select_merge_insertion_cursor(&result, &incoming),
            MergeInsertionCursor::IncomingFirst
        );
        assert_eq!(
            select_merge_insertion_cursor(&incoming, &result),
            MergeInsertionCursor::ResultFirst
        );
        let later_actor = InsertionId::new(DeltaId::new(8, uuid), false);
        assert_eq!(
            select_merge_insertion_cursor(&result, &later_actor),
            MergeInsertionCursor::IncomingFirst
        );
        let marked = InsertionId::new(result.delta_id, true);
        assert_eq!(
            select_merge_insertion_cursor(&result, &marked),
            MergeInsertionCursor::IncomingFirst
        );
        assert_eq!(
            select_merge_insertion_cursor(&result, &result),
            MergeInsertionCursor::AlignSameInsertion
        );
    }

    #[test]
    fn equal_insertion_lineage_aligns_earlier_source_prefix_first() {
        assert_eq!(
            select_shared_insertion_step(14, 10, Extent::Finite(3)),
            Ok(SharedInsertionStep::AdvanceIncomingPrefix(3))
        );
        assert_eq!(
            select_shared_insertion_step(14, 10, Extent::Finite(8)),
            Ok(SharedInsertionStep::AdvanceIncomingPrefix(4))
        );
        assert_eq!(
            select_shared_insertion_step(10, 14, Extent::Finite(8)),
            Ok(SharedInsertionStep::JoinResultPrefix(4))
        );
        assert_eq!(
            select_shared_insertion_step(10, 10, Extent::Unbounded),
            Ok(SharedInsertionStep::JoinAlignedSpan)
        );
    }

    #[test]
    fn merge_step_dispatches_distinct_lineages_then_aligns_shared_source() {
        let insertion = InsertionId::new(7u64, false);
        let result = Fragment {
            id: FragmentId {
                source_offset: 12,
                insertion: insertion.clone(),
            },
            extent: Extent::Finite(4),
            deleted_by: BTreeSet::new(),
        };
        let incoming = Fragment {
            id: FragmentId {
                source_offset: 10,
                insertion: insertion.clone(),
            },
            extent: Extent::Finite(5),
            deleted_by: BTreeSet::new(),
        };
        assert_eq!(
            plan_fragment_merge_step(&result, 0, &incoming, 0),
            Ok(FragmentMergeStep::AdvanceIncomingPrefix(2))
        );
        assert_eq!(
            plan_fragment_merge_step(&result, 0, &incoming, 2),
            Ok(FragmentMergeStep::JoinSharedSpan)
        );
        assert!(target_fragment_covers_result_source(&incoming, &result));
        let short_target = Fragment {
            extent: Extent::Finite(2),
            ..incoming.clone()
        };
        assert!(!target_fragment_covers_result_source(
            &short_target,
            &result
        ));
        let later_incoming = Fragment {
            id: FragmentId {
                source_offset: 0,
                insertion: InsertionId::new(8u64, false),
            },
            ..incoming
        };
        assert!(!target_fragment_covers_result_source(
            &later_incoming,
            &result
        ));
        assert_eq!(
            plan_fragment_merge_step(&result, 0, &later_incoming, 0),
            Ok(FragmentMergeStep::JoinIncoming)
        );
    }

    #[test]
    fn edit_ranges_allow_shared_boundaries_but_reject_overlap_and_past_end() {
        assert_eq!(
            validate_edit_ranges([2..4, 4..4, 4..6], Extent::Finite(6)),
            Ok(())
        );
        assert_eq!(
            validate_edit_ranges([2..4, 3..5], Extent::Finite(6)),
            Err(TextRecoveryError::InvalidRange)
        );
        assert_eq!(
            validate_edit_ranges([2..7], Extent::Finite(6)),
            Err(TextRecoveryError::InvalidRange)
        );
    }

    #[test]
    fn alias_clip_stops_at_the_next_boundary_and_reports_membership() {
        let mut length = 10;
        assert!(!clip_alias_span_at_range(
            3,
            5,
            Extent::Finite(11),
            &mut length
        ));
        assert_eq!(length, 2);
        length = 10;
        assert!(clip_alias_span_at_range(
            5,
            5,
            Extent::Finite(11),
            &mut length
        ));
        assert_eq!(length, 6);
        length = 10;
        assert!(!clip_alias_span_at_range(
            11,
            5,
            Extent::Finite(11),
            &mut length
        ));
        assert_eq!(length, 10);
        assert!(clip_alias_span_at_range(
            11,
            5,
            Extent::Unbounded,
            &mut length
        ));
        assert_eq!(length, 10);
    }

    #[test]
    fn aligned_merge_selects_deletions_and_tombstones_only_live_spans() {
        let id = FragmentId {
            source_offset: 4,
            insertion: InsertionId::new(7u64, false),
        };
        let mut result = Fragment {
            id: id.clone(),
            extent: Extent::Finite(3),
            deleted_by: BTreeSet::from([2u64]),
        };
        let selected = Fragment {
            id,
            extent: Extent::Finite(3),
            deleted_by: BTreeSet::new(),
        };
        assert_eq!(
            join_aligned_shared_fragment(&mut result, &selected, Some(9)),
            Ok(true)
        );
        assert_eq!(result.deleted_by, BTreeSet::from([9u64]));
        assert_eq!(
            join_aligned_shared_fragment(&mut result, &selected, Some(9)),
            Ok(false)
        );
        let previously_deleted = Fragment {
            deleted_by: BTreeSet::from([6u64]),
            ..selected
        };
        assert_eq!(
            join_aligned_shared_fragment(&mut result, &previously_deleted, Some(9)),
            Ok(true)
        );
        assert_eq!(result.deleted_by, BTreeSet::from([6u64]));
        assert_eq!(
            materialize_incoming_merge_fragment(&previously_deleted, Some(9)).deleted_by,
            BTreeSet::from([6u64])
        );
        result.apply_deferred_undelete();
        assert!(result.is_visible());
        assert!(result.deleted_by.is_empty());
    }

    #[test]
    fn retained_runs_require_disjoint_source_and_dual_adjacency_to_merge() {
        let runs = coalesce_insertion_runs([
            RetainedInsertionRun {
                source_start: 2,
                stored_start: 10,
                len: 3,
            },
            RetainedInsertionRun {
                source_start: 5,
                stored_start: 13,
                len: 2,
            },
            RetainedInsertionRun {
                source_start: 9,
                stored_start: 15,
                len: 1,
            },
        ])
        .unwrap();
        assert_eq!(
            runs,
            vec![
                RetainedInsertionRun {
                    source_start: 2,
                    stored_start: 10,
                    len: 5
                },
                RetainedInsertionRun {
                    source_start: 9,
                    stored_start: 15,
                    len: 1
                },
            ]
        );
        assert_eq!(
            coalesce_insertion_runs([
                RetainedInsertionRun {
                    source_start: 2,
                    stored_start: 10,
                    len: 3
                },
                RetainedInsertionRun {
                    source_start: 4,
                    stored_start: 13,
                    len: 2
                },
            ]),
            Err(TextRecoveryError::RetainedRunsOverlap)
        );
    }

    #[test]
    fn crlf_offsets_follow_original_byte_contract() {
        let input = "a\r\nb\rc\r\n";
        assert_eq!(normalize_inserted_text(input), "a\nb\nc\n");
        assert_eq!(normalized_offset(input, 2), 2);
        assert_eq!(normalized_offset(input, 3), 2);
        assert_eq!(normalized_offset(input, input.len() + 3), input.len() + 1);
    }

    #[test]
    fn fragment_wire_format_retains_lineage_extent_and_deletion_ids() {
        use crate::causal::{ActorId, ActorUuid, DeltaId};

        let fragment = Fragment {
            id: FragmentId {
                source_offset: 5,
                insertion: InsertionId::new(DeltaId::new(1, ActorId::BlobOid([0; 20])), true),
            },
            extent: Extent::Finite(3),
            deleted_by: BTreeSet::from([DeltaId::new(2, ActorId::Uuid(ActorUuid([0; 16])))]),
        };
        // Independent bytes from native encoders 0x105c1b7b0, 0x101925dc0,
        // 0x10616fc5c, and 0x105c1ec58, including their nested ID payloads.
        let mut expected = vec![0x93, 0x92, 0x92, 0x92, 1, 0x92, 0, 0xc4, 20];
        expected.extend([0; 20]);
        expected.extend([0xc3, 5, 0x92, 0, 3, 0x91, 0x92, 2, 0x92, 1, 0xc4, 16]);
        expected.extend([0; 16]);
        let mut encoded = Vec::new();
        encode_fragment(&fragment, &mut encoded);
        assert_eq!(encoded, expected);
        assert_eq!(
            decode_fragment(&mut encoded.as_slice()),
            Ok(fragment.clone())
        );

        let mut invalid_bool = expected.clone();
        invalid_bool[29] = 0;
        assert_eq!(
            decode_fragment(&mut invalid_bool.as_slice()),
            Err(CodecError::UnexpectedMarker(0))
        );

        let mut signed_source = encoded.clone();
        signed_source.insert(30, 0xd0);
        assert_eq!(
            decode_fragment(&mut signed_source.as_slice()),
            Ok(fragment.clone())
        );

        expected[0] = 0x94;
        expected.push(0xc0);
        assert_eq!(decode_fragment(&mut expected.as_slice()), Ok(fragment));

        let mut unbounded = Vec::new();
        encode_extent(Extent::Unbounded, &mut unbounded);
        assert_eq!(unbounded, [1]);
        assert_eq!(
            decode_extent(&mut [0xcc, 1].as_slice()),
            Ok(Extent::Unbounded)
        );
        assert_eq!(
            decode_extent(&mut [0x92, 0, 0xd0, 3].as_slice()),
            Ok(Extent::Finite(3))
        );
    }
}
