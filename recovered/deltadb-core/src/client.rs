//! The recovered local client boundary between edits, causal IDs and the timeline.
//!
//! This is a deliberately narrow translation.  In the target, `ReplicaContext`
//! calls `stamp_serialized_version_if_needed` before returning *every* new delta
//! ID (`0x1062866b0` -> `0x106287e50`).  `Timeline::record_delta` then advances
//! the recorded schema-version ceiling and causal version (`0x106116e70`).  The
//! asynchronous storage write and network protocol live beyond this boundary.

use crate::causal::TimelineId;
use crate::causal::{Clock, DeltaBatchId, DeltaId, HistoryVersion};
use std::collections::HashSet;

/// Value-level reconstruction of a schema-version payload. Its native variant
/// discriminator is `0x8000_0000_0000_000c` at `0x106287e50`; the payload
/// holds a `u32` version. This type does not claim the original memory or
/// serialization layout.
#[derive(Clone, Debug)]
pub struct SerializedVersionStamp {
    pub id: DeltaId,
    pub authored_parent: HistoryVersion,
    pub version: u32,
}

/// State observed at the local timeline before it is drained to durable storage.
///
/// `target_serialized_version` is the version at Timeline offset `0x4a0`, and
/// `recorded_serialized_version` is the maximum seen at offset `0x290`.  Their
/// relationship, rather than object layout, is recovered here.
pub struct LocalDeltaRecorder {
    pub target_serialized_version: u32,
    pub recorded_serialized_version: u32,
    pub history_version: HistoryVersion,
    pub pending_version_stamps: Vec<SerializedVersionStamp>,
    pub wake_generation: u64,
}

impl LocalDeltaRecorder {
    pub fn new(
        target_serialized_version: u32,
        recorded_serialized_version: u32,
        history_version: HistoryVersion,
    ) -> Self {
        Self {
            target_serialized_version,
            recorded_serialized_version,
            history_version,
            pending_version_stamps: Vec::new(),
            wake_generation: 0,
        }
    }

    /// Return the next edit ID, inserting one schema-version event first when
    /// the current writer's schema exceeds the timeline's recorded ceiling.
    ///
    /// Target: `ReplicaContext::next_delta_id` at `0x1062866b0`, with the
    /// preceding event creation at `0x106287e50`.  The latter gets an ID from
    /// the same clock, copies the current `HistoryVersion` as its parent, calls
    /// `Timeline::record_delta`, then wakes its sync driver.  The clock is
    /// therefore advanced twice on the first edit after a version increase.
    pub fn next_delta_id(&mut self, clock: &Clock) -> DeltaId {
        self.stamp_serialized_version_if_needed(clock);
        clock.next()
    }

    pub fn stamp_serialized_version_if_needed(&mut self, clock: &Clock) {
        if self.target_serialized_version <= self.recorded_serialized_version {
            return;
        }

        let id = clock.next();
        let authored_parent = self.history_version.clone();
        let stamp = SerializedVersionStamp {
            id: id.clone(),
            authored_parent: authored_parent.clone(),
            version: self.target_serialized_version,
        };

        // Timeline::record_delta at 0x106116e70 takes the maximum of observed
        // SetSerializedVersion payloads before it observes the batch's causal
        // parent.  For this one-payload batch, its batch ID is the payload ID.
        self.recorded_serialized_version = self.target_serialized_version;
        self.history_version
            .observe(DeltaBatchId(id), &authored_parent);
        self.pending_version_stamps.push(stamp);
        // ReplicaContext::record_delta (0x106286618) and this stamp path both
        // call Timeline::wake_sync (0x106117ce0) after recording.
        // Assembly 0x106117cfc-0x106117d04 uses ADDS, stores the incremented
        // value, then branches on carry to a trap. Preserve that order even at
        // overflow; Rust panic stands in for the target's trap.
        let previous_generation = self.wake_generation;
        self.wake_generation = previous_generation.wrapping_add(1);
        assert_ne!(
            previous_generation,
            u64::MAX,
            "timeline wake generation overflow"
        );
    }
}

/// `HistoryId` is compared as 16 raw bytes in the reload-state paths at
/// `0x10610fff4` and `0x106110a38`. Its higher-level UUID semantics have not
/// been established here.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct HistoryId(pub [u8; 16]);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct HistoryTimelineId {
    pub history: HistoryId,
    pub timeline: TimelineId,
}

/// A value-level reconstruction of `ReloadState` at the client's ArcSwap
/// boundary. Native insertion is copy-on-write RCU; these methods model the
/// visible membership and first-insertion results without claiming that RCU
/// memory layout or notification transport.
#[derive(Clone, Debug, Default)]
pub struct ReloadFlags {
    full_histories: HashSet<HistoryId>,
    timelines: HashSet<HistoryTimelineId>,
}

impl ReloadFlags {
    /// The boolean is true only for a newly inserted full-reload flag. In
    /// `Client::note_history_requires_reload` (`0x10610fff4`), only that path
    /// sends the reload watch notification and requests sync.
    pub fn note_history_requires_reload(&mut self, history: HistoryId) -> bool {
        self.full_histories.insert(history)
    }

    /// The boolean is true only for a newly inserted timeline flag. In
    /// `Client::note_timeline_requires_reload` (`0x106110a38`), only that path
    /// sends the reload watch notification and requests sync.
    pub fn note_timeline_requires_reload(&mut self, key: HistoryTimelineId) -> bool {
        self.timelines.insert(key)
    }

    /// `0x10610feb0`: exact membership in the full-history flag set.
    pub fn history_requires_full_reload(&self, history: HistoryId) -> bool {
        self.full_histories.contains(&history)
    }

    /// `0x10610cd74`: full-history membership or any timeline flag belonging
    /// to that history.
    pub fn history_requires_reload(&self, history: HistoryId) -> bool {
        self.history_requires_full_reload(history)
            || self.timelines.iter().any(|key| key.history == history)
    }

    /// `0x10610df84`: full-history membership subsumes an individual timeline
    /// flag, otherwise the exact history/timeline pair is queried.
    pub fn timeline_requires_reload(&self, key: HistoryTimelineId) -> bool {
        self.history_requires_full_reload(key.history) || self.timelines.contains(&key)
    }

    /// Clear the full-history flag and every timeline flag under this history.
    /// The RCU closure of `Client::clear_history_sync_state` at `0x105fbfbc8`
    /// removes the history key and scans the timeline map for matching 16-byte
    /// history prefixes. Other histories are left alone.
    pub fn clear_history_reload_state(&mut self, history: HistoryId) {
        self.full_histories.remove(&history);
        self.timelines.retain(|key| key.history != history);
    }

    /// Clear the full-history flag and one exact timeline flag. The RCU
    /// closure of `Client::clear_timeline_sync_state` at `0x105fc00e8`
    /// removes both keys if either is present. Other timelines under the same
    /// history retain their individual flags.
    pub fn clear_timeline_reload_state(&mut self, key: HistoryTimelineId) {
        self.full_histories.remove(&key.history);
        self.timelines.remove(&key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::causal::{ActorId, ActorUuid};

    #[test]
    fn version_upgrade_consumes_an_id_before_the_edit_and_only_once() {
        // Independent contract from 0x1062866b0 -> 0x106287e50: the gate
        // records a schema event before handing an ID to the edit.  A clock
        // sequencing regression or repeated stamp changes observable IDs.
        let actor = ActorId::Uuid(ActorUuid([0x42; 16]));
        let clock = Clock::new(actor, 7);
        let mut timeline = LocalDeltaRecorder::new(5, 4, HistoryVersion::default());

        let first_edit = timeline.next_delta_id(&clock);
        assert_eq!(first_edit.timestamp, 8);
        assert_eq!(timeline.pending_version_stamps.len(), 1);
        assert_eq!(timeline.pending_version_stamps[0].id.timestamp, 7);
        assert_eq!(timeline.pending_version_stamps[0].version, 5);
        assert!(timeline.pending_version_stamps[0]
            .authored_parent
            .is_empty());
        assert_eq!(
            timeline.history_version.ids(),
            &[DeltaBatchId(DeltaId::new(7, actor))]
        );
        assert_eq!(timeline.wake_generation, 1);

        let second_edit = timeline.next_delta_id(&clock);
        assert_eq!(second_edit.timestamp, 9);
        assert_eq!(timeline.pending_version_stamps.len(), 1);
        assert_eq!(timeline.wake_generation, 1);
    }

    #[test]
    fn full_history_reload_subsumes_timelines_and_duplicate_flags_are_quiet() {
        // This enforces the client-visible decision boundary shared by the
        // note/query bodies 0x106110a38, 0x10610fff4, 0x10610df84.
        let history = HistoryId([1; 16]);
        let other_history = HistoryId([2; 16]);
        let actor = ActorId::Uuid(ActorUuid([3; 16]));
        let timeline = TimelineId(DeltaId::new(4, actor));
        let other_timeline = TimelineId(DeltaId::new(5, actor));
        let key = HistoryTimelineId { history, timeline };
        let mut flags = ReloadFlags::default();

        assert!(flags.note_timeline_requires_reload(key));
        assert!(!flags.note_timeline_requires_reload(key));
        assert!(flags.history_requires_reload(history));
        assert!(flags.timeline_requires_reload(key));
        assert!(!flags.timeline_requires_reload(HistoryTimelineId {
            history,
            timeline: other_timeline,
        }));
        assert!(!flags.history_requires_reload(other_history));

        assert!(flags.note_history_requires_reload(history));
        assert!(!flags.note_history_requires_reload(history));
        assert!(flags.timeline_requires_reload(HistoryTimelineId {
            history,
            timeline: other_timeline,
        }));
    }

    #[test]
    fn clearing_reload_state_respects_history_and_timeline_scope() {
        // The RCU clear closures at 0x105fbfbc8 and 0x105fc00e8 have
        // distinct key scopes. In particular, clearing one timeline also
        // removes its history-wide flag but leaves sibling timeline flags.
        let history = HistoryId([1; 16]);
        let other_history = HistoryId([2; 16]);
        let actor = ActorId::Uuid(ActorUuid([3; 16]));
        let first = HistoryTimelineId {
            history,
            timeline: TimelineId(DeltaId::new(1, actor)),
        };
        let sibling = HistoryTimelineId {
            history,
            timeline: TimelineId(DeltaId::new(2, actor)),
        };
        let other = HistoryTimelineId {
            history: other_history,
            timeline: TimelineId(DeltaId::new(3, actor)),
        };
        let mut flags = ReloadFlags::default();
        flags.note_history_requires_reload(history);
        flags.note_timeline_requires_reload(first);
        flags.note_timeline_requires_reload(sibling);
        flags.note_timeline_requires_reload(other);

        flags.clear_timeline_reload_state(first);
        assert!(!flags.history_requires_full_reload(history));
        assert!(!flags.timeline_requires_reload(first));
        assert!(flags.timeline_requires_reload(sibling));
        assert!(flags.timeline_requires_reload(other));

        flags.note_history_requires_reload(history);
        flags.clear_history_reload_state(history);
        assert!(!flags.history_requires_reload(history));
        assert!(flags.timeline_requires_reload(other));
    }
}
