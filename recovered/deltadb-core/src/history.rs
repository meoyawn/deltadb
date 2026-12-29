//! Recovered history-frontier reachability and timeline dependency rules.
//!
//! This is a reconstruction of selected independently traced mechanisms in
//! Delta.app. It is not the entire HistoryDag; see the accompanying report.

use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::causal::{DeltaBatchId, HistoryVersion, TimelineId};

/// Follows batch parent frontiers in the in-memory history backend.
///
/// Original InMemoryHistory::reachable at 0x105e4f8b0 seeds a work vector
/// with the input frontier, visits each ID once, and appends its parent
/// frontier when a corresponding batch is known. Unknown batches terminate
/// that branch but remain in the returned set.
pub fn reachable_batch_ids(
    parent_versions: &HashMap<DeltaBatchId, HistoryVersion>,
    version: &HistoryVersion,
) -> HashSet<DeltaBatchId> {
    let mut pending = version.ids().to_vec();
    let mut reached = HashSet::new();
    while let Some(id) = pending.pop() {
        if reached.insert(id) {
            if let Some(parents) = parent_versions.get(&id) {
                pending.extend_from_slice(parents.ids());
            }
        }
    }
    reached
}

/// Whether every head in ancestor is reachable from version.
///
/// Original InMemoryStorageBackend::history_version_reaches at 0x105ebd3b8
/// first checks exact-ID containment, then consults the transitive reachable
/// set from 0x105e4f8b0. It does not compare frontier arrays lexicographically.
pub fn version_reaches(
    parent_versions: &HashMap<DeltaBatchId, HistoryVersion>,
    version: &HistoryVersion,
    ancestor: &HistoryVersion,
) -> bool {
    if ancestor.ids().iter().all(|id| version.contains(id)) {
        return true;
    }
    let reached = reachable_batch_ids(parent_versions, version);
    ancestor.ids().iter().all(|id| reached.contains(id))
}

/// Return causal parent IDs unavailable from the incoming batch set, storage,
/// or the pending version for this timeline.
///
/// `HistoryDag::insert_on_timeline` at 0x10628fe18 creates a
/// `HistoryDeltaHeader` per batch and checks each header with
/// `missing_parent_error` at 0x106293ac8 before changing DAG state. The
/// header's parent frontier at native +0x20 is the *computed causal parent*
/// from `HistoryDeltaHeader::from_delta` (0x1062859e0), which can include IDs
/// beyond the batch's authored/base parent. Filter closure 0x1062a1af0
/// rejects an ID only if it is absent from all three availability sources.
/// A missing native header parent remains in the returned list in input
/// frontier order, which is sorted by DeltaBatchId.
pub fn missing_causal_parent_ids(
    causal_parent: &HistoryVersion,
    incoming_batch_ids: &HashSet<DeltaBatchId>,
    pending_timeline_version: Option<&HistoryVersion>,
    mut stored_contains: impl FnMut(&DeltaBatchId) -> bool,
) -> Vec<DeltaBatchId> {
    causal_parent
        .ids()
        .iter()
        .copied()
        .filter(|id| {
            !incoming_batch_ids.contains(id)
                && !stored_contains(id)
                && !pending_timeline_version.is_some_and(|version| version.contains(id))
        })
        .collect()
}

/// Result of advancing a timeline head for one admitted delta header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineHeadAdvance {
    /// The causal parent is contained in the pre-filter head; an ancestor
    /// version was appended (and the list may have been pruned).
    Direct,
    /// The causal parent was not contained, or an earlier header in this
    /// insertion pass had already advanced this timeline non-directly.
    NonDirect,
}

/// Advance the projected head and ancestor samples for one new header.
///
/// In `HistoryDag::insert_on_timeline` at 0x10628fe18, the old head is
/// cloned. At 0x1062910a8–0x1062910ec its IDs are iterated through filter
/// closure #11 (0x1062a096c), which checks staged delta coverage and
/// storage. The surviving *old-head* IDs are sorted and deduplicated into a
/// working head, then `HistoryVersion::observe` runs at 0x10629115c.
/// A header already in the native per-call `v55` map skips this entire head
/// update block. For a header entering the unmarked branch, the exact
/// survivors are supplied here as `retained_head_ids`; this
/// separates the frontier mutation from the still-fallible storage choice.
///
/// The direct branch at 0x106291168–0x106291378 requires every causal
/// parent ID in the *pre-filter* head and that this timeline had no earlier
/// non-direct header in this insertion pass. If the entire causal parent
/// differs from that old head, the last ancestor sample is replaced;
/// otherwise the new sample is appended. A non-direct branch records the
/// timeline in the per-pass set and leaves ancestor samples untouched.
/// The native path also mutates the enclosing cache and later rebuilds
/// epoch entries; this function projects only the fields named here.
pub fn advance_timeline_head(
    timeline: TimelineId,
    head: &mut HistoryVersion,
    ancestor_versions: &mut Vec<HistoryVersion>,
    non_direct_timelines: &mut HashSet<TimelineId>,
    batch_id: DeltaBatchId,
    causal_parent: &HistoryVersion,
    retained_head_ids: impl IntoIterator<Item = DeltaBatchId>,
) -> TimelineHeadAdvance {
    let old_head = head.clone();
    let retained = HistoryVersion::from_ids(retained_head_ids);
    assert!(
        retained.ids().iter().all(|id| old_head.contains(id)),
        "native retention candidates come from the old-head frontier"
    );
    let direct = !non_direct_timelines.contains(&timeline)
        && causal_parent.ids().iter().all(|id| old_head.contains(id));
    let mut next_head = retained;
    next_head.observe(batch_id, causal_parent);
    *head = next_head.clone();

    if direct {
        if old_head != *causal_parent {
            ancestor_versions
                .pop()
                .expect("native direct replacement requires an ancestor sample");
        }
        ancestor_versions.push(next_head);
        prune_ancestor_versions(ancestor_versions);
        TimelineHeadAdvance::Direct
    } else {
        non_direct_timelines.insert(timeline);
        TimelineHeadAdvance::NonDirect
    }
}

/// Retain recent ancestor samples and exponentially spaced older samples.
///
/// `prune_ancestors` at 0x10629e488 is a no-op below nine samples. It
/// always retains the oldest sample and newest eight. For each intervening
/// sample, newest to oldest, it compares twice the last retained timestamp
/// gap with the gap one sample older. Native subtraction clamps at zero;
/// the doubling is a wrapping left shift (0x10629e614).
pub fn prune_ancestor_versions(versions: &mut Vec<HistoryVersion>) -> bool {
    let n = versions.len();
    if n < 9 {
        return false;
    }
    let newest = versions[n - 1].max_timestamp();
    let mut kept_gap = newest.saturating_sub(versions[n - 8].max_timestamp());
    let mut retain = vec![true; n];
    for i in (1..=n - 9).rev() {
        let older_gap = newest.saturating_sub(versions[i - 1].max_timestamp());
        if kept_gap.max(1).wrapping_mul(2) <= older_gap {
            kept_gap = newest.saturating_sub(versions[i].max_timestamp());
        } else {
            retain[i] = false;
        }
    }
    let mut index = 0;
    versions.retain(|_| {
        let keep = retain[index];
        index += 1;
        keep
    });
    true
}

/// The resolved boundary returned by `HistoryDag::epoch_version`.
///
/// The native `EpochVersion` also contains an epoch number and other state.
/// Its frontier and maximum timestamp are the fields consumed by
/// `common_ancestor_since_epoch` at 0x106297e4c.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommonAncestorEpoch {
    pub version: HistoryVersion,
    pub max_timestamp: u64,
}

/// Recover the common frontier of at most 64 input versions after an epoch.
///
/// Original HistoryDag::common_ancestor_since_epoch at 0x106297e4c uses a
/// 64-bit reachability mask per batch ID and a max-heap of IDs. Each input
/// frontier gets one mask bit. It pops IDs from newest to oldest, reads each
/// delta header's parent frontier, and propagates the ID's mask to those
/// parents. IDs reached from every input are recorded; once no incomplete
/// masks remain, the remaining heap entries are all common and need no more
/// parent traversal. The recorded IDs are replayed oldest to newest using
/// HistoryVersion::observe, starting from the epoch frontier if present.
///
/// This pure projection receives already-resolved header parents and epoch
/// data. A missing parent map entry has the same terminal behavior as a
/// missing native header. Native I/O errors from header/epoch lookup remain
/// the caller's responsibility. The native caller chunks inputs to <= 64.
pub fn common_ancestor_since_epoch(
    parent_versions: &HashMap<DeltaBatchId, HistoryVersion>,
    versions: &[HistoryVersion],
    epoch: Option<&CommonAncestorEpoch>,
) -> HistoryVersion {
    assert!(
        versions.len() <= 64,
        "native common-ancestor mask has 64 bits"
    );
    let full_mask = if versions.len() == 64 {
        u64::MAX
    } else {
        (1_u64 << versions.len()) - 1
    };
    // Native 0x106297f08 enables the timestamp cut only when the resolved
    // epoch maximum is not the sentinel u64::MAX.
    let cut = epoch
        .map(|e| e.max_timestamp)
        .filter(|&timestamp| timestamp != u64::MAX);
    let mut masks = HashMap::<DeltaBatchId, u64>::new();
    let mut heap = BinaryHeap::<DeltaBatchId>::new();
    let mut incomplete = 0_usize;

    fn add_reachability(
        masks: &mut HashMap<DeltaBatchId, u64>,
        heap: &mut BinaryHeap<DeltaBatchId>,
        incomplete: &mut usize,
        full_mask: u64,
        id: DeltaBatchId,
        bit: u64,
    ) {
        use std::collections::hash_map::Entry;
        match masks.entry(id) {
            Entry::Occupied(mut entry) => {
                let old = *entry.get();
                let new = old | bit;
                if old != full_mask && new == full_mask {
                    *incomplete -= 1;
                }
                *entry.get_mut() = new;
            }
            Entry::Vacant(entry) => {
                entry.insert(bit);
                heap.push(id);
                if bit != full_mask {
                    *incomplete += 1;
                }
            }
        }
    }

    for (index, version) in versions.iter().enumerate() {
        let bit = 1_u64 << index;
        for &id in version.ids() {
            if cut.is_some_and(|boundary| id.0.timestamp <= boundary) {
                continue;
            }
            add_reachability(&mut masks, &mut heap, &mut incomplete, full_mask, id, bit);
        }
    }

    let mut common = Vec::<(DeltaBatchId, HistoryVersion)>::new();
    while let Some(id) = heap.pop() {
        let mask = masks[&id];
        let parents = parent_versions.get(&id);
        if mask == full_mask {
            common.push((id, parents.cloned().unwrap_or_default()));
        } else {
            incomplete -= 1;
        }
        if incomplete == 0 {
            // Native 0x106298bfc drains the heap without visiting parents:
            // every queued ID now has the full mask.
            while let Some(queued) = heap.pop() {
                common.push((
                    queued,
                    parent_versions.get(&queued).cloned().unwrap_or_default(),
                ));
            }
            break;
        }
        if let Some(parents) = parents {
            for &parent in parents.ids() {
                if cut.is_some_and(|boundary| parent.0.timestamp <= boundary) {
                    continue;
                }
                add_reachability(
                    &mut masks,
                    &mut heap,
                    &mut incomplete,
                    full_mask,
                    parent,
                    mask,
                );
            }
        }
    }

    let mut result = epoch.map_or_else(HistoryVersion::default, |e| e.version.clone());
    for (id, parents) in common.into_iter().rev() {
        if !result.contains(&id) {
            result.observe(id, &parents);
        }
    }
    result
}

/// Projection of the parent and version fields of native TimelineOrigin.
/// The original record contains additional state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineOriginLink {
    pub parent: TimelineId,
    pub version: HistoryVersion,
}

/// Projection of the fields inspected by the fork relationship validator.
/// The original fork metadata has additional fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineForkBasis {
    pub parent: TimelineId,
    pub version: HistoryVersion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineRelationshipError {
    SelfParent,
    ExistingForkMismatch,
    ParentChainCycle,
    ParentChainReachesChild,
}

/// Validate a proposed timeline origin by following known origin links.
///
/// Original HistoryDag::ensure_acyclic_timeline_origin at 0x1062997b4
/// rejects an immediate self-parent, a repeated parent, or a path reaching
/// child. A missing or root origin ends the walk successfully.
pub fn validate_timeline_origin(
    child: TimelineId,
    proposed_parent: TimelineId,
    origins: &HashMap<TimelineId, TimelineOriginLink>,
) -> Result<(), TimelineRelationshipError> {
    validate_parent_chain(child, proposed_parent, |id| {
        origins.get(&id).map(|o| o.parent)
    })
}

/// Validate the parent/frontier basis of fork metadata.
///
/// Original HistoryDag::validate_timeline_fork_metadata_relationship at
/// 0x10629b8d8 rejects self-parenting and disagreement with the existing
/// parent/frontier pair, then follows tracked fork parents for cycles.
pub fn validate_timeline_fork_basis(
    child: TimelineId,
    proposed: &TimelineForkBasis,
    existing: Option<&TimelineForkBasis>,
    forks: &HashMap<TimelineId, TimelineForkBasis>,
) -> Result<(), TimelineRelationshipError> {
    if proposed.parent == child {
        return Err(TimelineRelationshipError::SelfParent);
    }
    if existing.is_some_and(|old| old != proposed) {
        return Err(TimelineRelationshipError::ExistingForkMismatch);
    }
    validate_parent_chain(child, proposed.parent, |id| {
        forks.get(&id).map(|f| f.parent)
    })
}

fn validate_parent_chain(
    child: TimelineId,
    proposed_parent: TimelineId,
    mut parent_of: impl FnMut(TimelineId) -> Option<TimelineId>,
) -> Result<(), TimelineRelationshipError> {
    if child == proposed_parent {
        return Err(TimelineRelationshipError::SelfParent);
    }
    let mut seen = HashSet::new();
    let mut cursor = proposed_parent;
    loop {
        let Some(parent) = parent_of(cursor) else {
            return Ok(());
        };
        if !seen.insert(cursor) {
            return Err(TimelineRelationshipError::ParentChainCycle);
        }
        if parent == child {
            return Err(TimelineRelationshipError::ParentChainReachesChild);
        }
        cursor = parent;
    }
}

/// Count parent links until a root, missing record, or repeated timeline.
/// An origin parent takes precedence over fork metadata.
///
/// Original HistoryDag::timeline_dependency_depth at 0x1062979c8.
pub fn timeline_dependency_depth(
    timeline: TimelineId,
    origins: &HashMap<TimelineId, TimelineOriginLink>,
    forks: &HashMap<TimelineId, TimelineForkBasis>,
) -> usize {
    let mut seen = HashSet::from([timeline]);
    let mut cursor = timeline;
    let mut depth = 0;
    loop {
        let parent = origins
            .get(&cursor)
            .map(|o| o.parent)
            .or_else(|| forks.get(&cursor).map(|f| f.parent));
        let Some(parent) = parent else {
            return depth;
        };
        depth += 1;
        if !seen.insert(parent) {
            return depth;
        }
        cursor = parent;
    }
}

/// The parent timelines referenced by an origin and by a tracked timeline's
/// fork metadata must already be tracked.
///
/// Original HistoryDag::timeline_record_dependencies_available at 0x10629acc4.
pub fn timeline_record_dependencies_available(
    timeline: TimelineId,
    origins: &HashMap<TimelineId, TimelineOriginLink>,
    forks: &HashMap<TimelineId, TimelineForkBasis>,
    tracked: &HashSet<TimelineId>,
) -> bool {
    if let Some(origin) = origins.get(&timeline) {
        if !tracked.contains(&origin.parent) {
            return false;
        }
    }
    if tracked.contains(&timeline) {
        if let Some(fork) = forks.get(&timeline) {
            return tracked.contains(&fork.parent);
        }
    }
    true
}

/// The state fields changed by a successful HistoryDag timeline reset.
///
/// This is a value-level projection: native TrackedTimeline includes other
/// fields and its cached epoch entries have a separate layout. The generic
/// epoch entry keeps their payload opaque while preserving the observed
/// invalidation behavior. The head at native offset +0x60 is also returned
/// by timeline_version (0x10628f890); timeline_ancestors_mut (0x106296634)
/// returns the containing ancestor state at +0x30.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineResetState<EpochEntry> {
    pub head: HistoryVersion,
    pub ancestor_versions: Vec<HistoryVersion>,
    pub cached_epochs: Vec<EpochEntry>,
    pub cached_epoch_marker: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineResetError {
    RequestedVersionUnknown,
    TimelineNotTracked,
}

/// Reset a tracked timeline to a known version. Returns whether it changed.
///
/// HistoryDag::reset_timeline at 0x10628c3c0 first calls contains_version,
/// then compares the tracked timeline's current frontier with requested.
/// Equality returns Ok(false) without mutation. A changed reset advances
/// max_timestamp to at least the requested frontier's last ID timestamp,
/// replaces the ancestor frontier, makes its ancestor-version vector a
/// singleton, discards cached epoch entries, zeroes a cache marker, and
/// marks the timeline dirty (0x10629302c). The dirty-map write and
/// copy-on-write runtime cache are outside this value projection; Ok(true)
/// signals that effect to its caller.
pub fn reset_timeline_state<EpochEntry>(
    state: Option<&mut TimelineResetState<EpochEntry>>,
    requested: &HistoryVersion,
    requested_is_known: bool,
    max_timestamp: &mut u64,
) -> Result<bool, TimelineResetError> {
    if !requested_is_known {
        return Err(TimelineResetError::RequestedVersionUnknown);
    }
    let state = state.ok_or(TimelineResetError::TimelineNotTracked)?;
    if state.head == *requested {
        return Ok(false);
    }
    *max_timestamp = (*max_timestamp).max(requested.max_timestamp());
    state.head = requested.clone();
    state.ancestor_versions.clear();
    state.ancestor_versions.push(requested.clone());
    state.cached_epochs.clear();
    state.cached_epoch_marker = 0;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::causal::{ActorId, ActorUuid, DeltaId};

    fn batch(timestamp: u64) -> DeltaBatchId {
        DeltaBatchId(DeltaId::new(timestamp, ActorId::Uuid(ActorUuid([7; 16]))))
    }

    fn timeline(timestamp: u64) -> TimelineId {
        TimelineId(DeltaId::new(timestamp, ActorId::Uuid(ActorUuid([7; 16]))))
    }

    #[test]
    fn merged_frontier_reaches_both_branches_but_one_branch_does_not_reach_its_sibling() {
        let root = batch(1);
        let left = batch(2);
        let right = batch(3);
        let merge = batch(4);
        let parents = HashMap::from([
            (root, HistoryVersion::default()),
            (left, HistoryVersion::from_id(root)),
            (right, HistoryVersion::from_id(root)),
            (merge, HistoryVersion::from_ids([left, right])),
        ]);

        assert!(version_reaches(
            &parents,
            &HistoryVersion::from_id(merge),
            &HistoryVersion::from_ids([left, right]),
        ));
        assert!(!version_reaches(
            &parents,
            &HistoryVersion::from_id(left),
            &HistoryVersion::from_id(right),
        ));
    }

    #[test]
    fn origin_validation_rejects_a_parent_chain_that_returns_to_the_child() {
        let child = timeline(1);
        let parent = timeline(2);
        let origins = HashMap::from([(
            parent,
            TimelineOriginLink {
                parent: child,
                version: HistoryVersion::default(),
            },
        )]);
        assert_eq!(
            validate_timeline_origin(child, parent, &origins),
            Err(TimelineRelationshipError::ParentChainReachesChild),
        );
        assert_eq!(
            validate_timeline_origin(child, child, &origins),
            Err(TimelineRelationshipError::SelfParent),
        );
    }

    #[test]
    fn reset_is_a_noop_at_the_current_head_and_clears_epoch_state_on_change() {
        let initial = HistoryVersion::from_id(batch(3));
        let requested = HistoryVersion::from_id(batch(7));
        let mut state = TimelineResetState {
            head: initial.clone(),
            ancestor_versions: vec![initial.clone()],
            cached_epochs: vec![41_u32, 42],
            cached_epoch_marker: 9,
        };
        let mut max_timestamp = 5;

        assert_eq!(
            reset_timeline_state(Some(&mut state), &requested, false, &mut max_timestamp),
            Err(TimelineResetError::RequestedVersionUnknown),
        );
        assert_eq!(state.head, initial);
        assert_eq!(
            reset_timeline_state(Some(&mut state), &initial, true, &mut max_timestamp),
            Ok(false),
        );
        assert_eq!(state.cached_epochs, [41, 42]);
        assert_eq!(state.cached_epoch_marker, 9);
        assert_eq!(max_timestamp, 5);

        assert_eq!(
            reset_timeline_state(Some(&mut state), &requested, true, &mut max_timestamp),
            Ok(true),
        );
        assert_eq!(state.head, requested);
        assert_eq!(state.ancestor_versions, [requested]);
        assert!(state.cached_epochs.is_empty());
        assert_eq!(state.cached_epoch_marker, 0);
        assert_eq!(max_timestamp, 7);
    }

    #[test]
    fn common_ancestor_finds_shared_branch_and_uses_epoch_floor() {
        let root = batch(1);
        let left = batch(2);
        let right = batch(3);
        let merge = batch(4);
        let peer_merge = batch(5);
        let parents = HashMap::from([
            (root, HistoryVersion::default()),
            (left, HistoryVersion::from_id(root)),
            (right, HistoryVersion::from_id(root)),
            (merge, HistoryVersion::from_ids([left, right])),
            (peer_merge, HistoryVersion::from_ids([left, right])),
        ]);
        assert_eq!(
            common_ancestor_since_epoch(
                &parents,
                &[
                    HistoryVersion::from_id(merge),
                    HistoryVersion::from_id(left)
                ],
                None,
            ),
            HistoryVersion::from_id(left),
        );
        assert_eq!(
            common_ancestor_since_epoch(
                &parents,
                &[
                    HistoryVersion::from_id(merge),
                    HistoryVersion::from_id(peer_merge)
                ],
                None,
            ),
            HistoryVersion::from_ids([left, right]),
        );
        assert_eq!(
            common_ancestor_since_epoch(
                &parents,
                &[
                    HistoryVersion::from_id(left),
                    HistoryVersion::from_id(right)
                ],
                Some(&CommonAncestorEpoch {
                    version: HistoryVersion::from_id(root),
                    max_timestamp: 1,
                }),
            ),
            HistoryVersion::from_id(root),
        );
    }

    #[test]
    fn common_ancestor_replays_queued_chain_in_heap_pop_order() {
        let ids: Vec<_> = (1..=7).map(batch).collect();
        let mut parents = HashMap::new();
        for pair in ids.windows(2) {
            parents.insert(pair[1], HistoryVersion::from_id(pair[0]));
        }
        parents.insert(ids[0], HistoryVersion::default());
        // All IDs are initially common. The first pop triggers the native
        // early exit, which must still pop the remaining heap in ID order.
        let nonminimal_frontier = HistoryVersion::from_ids(ids.iter().copied());
        assert_eq!(
            common_ancestor_since_epoch(
                &parents,
                &[nonminimal_frontier.clone(), nonminimal_frontier],
                None,
            ),
            HistoryVersion::from_id(ids[6]),
        );
    }

    #[test]
    fn insertion_checks_computed_causal_parent_against_three_availability_sources() {
        let authored_parent = batch(1);
        let selected_event_parent = batch(2);
        let incoming_parent = batch(3);
        let pending_parent = batch(4);
        let absent_parent = batch(5);
        let base = HistoryVersion::from_ids([
            authored_parent,
            incoming_parent,
            pending_parent,
            absent_parent,
        ]);
        let selected = HistoryVersion::from_id(selected_event_parent);
        let ignored = HistoryVersion::from_id(batch(9));
        let causal = HistoryVersion::causal_parent_from_events(
            &base,
            [(1_u64 << 63, &ignored), (0, &selected)],
        );
        let mut stored_queries = Vec::new();
        let missing = missing_causal_parent_ids(
            &causal,
            &HashSet::from([incoming_parent]),
            Some(&HistoryVersion::from_id(pending_parent)),
            |id| {
                stored_queries.push(*id);
                *id == authored_parent
            },
        );
        assert_eq!(missing, [selected_event_parent, absent_parent]);
        assert!(!stored_queries.contains(&incoming_parent));
        assert!(!causal.contains(&batch(9)));
    }

    #[test]
    fn insertion_filters_old_head_then_advances_head_and_samples() {
        let filtered_branch = timeline(100);
        let branch = timeline(101);
        let root = batch(1);
        let peer = batch(2);
        let first = batch(3);
        let second = batch(4);
        let third = batch(5);
        let fourth = batch(6);
        let parent = HistoryVersion::from_ids([root, peer]);
        let mut head = HistoryVersion::from_ids([root, peer]);
        let mut samples = vec![head.clone()];
        let mut non_direct = HashSet::new();

        // The filter drops an old-head ID before observe. Directness and
        // ancestor replacement still compare against the pre-filter head.
        assert_eq!(
            advance_timeline_head(
                filtered_branch,
                &mut head,
                &mut samples,
                &mut non_direct,
                first,
                &HistoryVersion::from_id(root),
                [root],
            ),
            TimelineHeadAdvance::Direct,
        );
        assert_eq!(head, HistoryVersion::from_id(first));
        assert_eq!(samples, [HistoryVersion::from_id(first)]);
        assert!(!non_direct.contains(&filtered_branch));

        // The extra causal parent is absent from the old head. Retaining
        // every old ID cannot make that header direct.
        head = HistoryVersion::from_id(root);
        samples = vec![head.clone()];
        assert_eq!(
            advance_timeline_head(
                filtered_branch,
                &mut head,
                &mut samples,
                &mut non_direct,
                first,
                &parent,
                [root],
            ),
            TimelineHeadAdvance::NonDirect,
        );
        assert_eq!(samples, [HistoryVersion::from_id(root)]);
        assert!(non_direct.contains(&filtered_branch));

        head = HistoryVersion::from_id(root);
        samples = vec![head.clone()];
        assert_eq!(
            advance_timeline_head(
                branch,
                &mut head,
                &mut samples,
                &mut non_direct,
                first,
                &HistoryVersion::from_id(root),
                [root],
            ),
            TimelineHeadAdvance::Direct,
        );
        assert_eq!(samples, [HistoryVersion::from_id(root), head.clone()]);

        // An empty parent is a proper subset of the old head. Native
        // direct insertion replaces the latest sample in this case.
        assert_eq!(
            advance_timeline_head(
                branch,
                &mut head,
                &mut samples,
                &mut non_direct,
                second,
                &HistoryVersion::default(),
                [first],
            ),
            TimelineHeadAdvance::Direct,
        );
        assert_eq!(head, HistoryVersion::from_ids([first, second]));
        assert_eq!(samples.len(), 2);

        assert_eq!(
            advance_timeline_head(
                branch,
                &mut head,
                &mut samples,
                &mut non_direct,
                third,
                &HistoryVersion::from_id(root),
                [first, second],
            ),
            TimelineHeadAdvance::NonDirect,
        );
        assert!(non_direct.contains(&branch));
        let samples_before = samples.clone();
        assert_eq!(
            advance_timeline_head(
                branch,
                &mut head,
                &mut samples,
                &mut non_direct,
                fourth,
                &HistoryVersion::from_ids([first, second]),
                [first, second, third],
            ),
            TimelineHeadAdvance::NonDirect,
        );
        assert_eq!(samples, samples_before);
    }

    #[test]
    fn ancestor_pruning_retains_oldest_and_recent_eight() {
        let mut versions: Vec<_> = (1000..1011)
            .map(|timestamp| HistoryVersion::from_id(batch(timestamp)))
            .collect();
        assert!(prune_ancestor_versions(&mut versions));
        assert_eq!(
            versions
                .iter()
                .map(HistoryVersion::max_timestamp)
                .collect::<Vec<_>>(),
            [1000, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010]
        );
    }
}
