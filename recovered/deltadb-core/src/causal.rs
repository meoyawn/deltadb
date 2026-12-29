//! Causal IDs and sorted history version frontier recovered from DeltaDB.
//! Field names and original declarations are unavailable; evidence and limits
//! are recorded in analysis/design/causal/REPORT.md.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::sync::Mutex;

/// UUID actor payload: 16 bytes in the tag-one branch of 0x102fc12c4.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct ActorUuid(pub [u8; 16]);

/// Tag zero is a 20-byte BlobOid; tag one is a 16-byte UUID.
/// The encoder at 0x102fc12c4 and formatter at 0x10629e958 agree.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum ActorId {
    BlobOid([u8; 20]),
    Uuid(ActorUuid),
}

impl ActorId {
    pub const fn tag(self) -> u8 {
        match self {
            Self::BlobOid(_) => 0,
            Self::Uuid(_) => 1,
        }
    }

    pub const fn payload_len(self) -> usize {
        match self {
            Self::BlobOid(_) => 20,
            Self::Uuid(_) => 16,
        }
    }
}

/// Distinct stub name with an encoder folded with ActorId at 0x1008b13d8.
/// Higher-level semantic interchangeability remains unproven.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct ActorIdStub(pub ActorId);

/// First a u64 timestamp, then an ActorId at native offset eight.
/// Encoder 0x106202d88 and comparator path 0x105d57ea4 establish the order.
/// Native stride is 32 bytes; this is a value-level reconstruction, not ABI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct DeltaId {
    pub timestamp: u64,
    pub actor: ActorId,
}

impl DeltaId {
    pub const fn new(timestamp: u64, actor: ActorId) -> Self {
        Self { timestamp, actor }
    }
}

impl Ord for DeltaId {
    fn cmp(&self, other: &Self) -> Ordering {
        // 0x105d57ea4: u64, tag byte, then memcmp 16 or 20 actor bytes.
        self.timestamp
            .cmp(&other.timestamp)
            .then_with(|| self.actor.cmp(&other.actor))
    }
}

impl PartialOrd for DeltaId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A local numeric ID paired with a full DeltaId. Native 0x106204068 stores
/// the DeltaId in bytes 0..32 and this number at byte 32; 0x10616f824 writes
/// them in the reverse order on the wire. The number's higher-level meaning
/// is not established, so its field name is intentionally neutral.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LocalDeltaId {
    pub delta: DeltaId,
    pub local_number: u64,
}

impl LocalDeltaId {
    pub const fn new(delta: DeltaId, local_number: u64) -> Self {
        Self {
            delta,
            local_number,
        }
    }
}

/// 0x1062bf7e8 has the same 32-byte display structure as DeltaId.
/// Its relationship to DeltaId is inferred; retain nominal distinction.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct TimelineId(pub DeltaId);

/// 0x105d89174 and 0x105d57ea4 use the same 32-byte comparison structure.
/// Its relationship to DeltaId is inferred; retain nominal distinction.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct DeltaBatchId(pub DeltaId);

impl From<DeltaId> for TimelineId {
    fn from(id: DeltaId) -> Self {
        Self(id)
    }
}

impl From<DeltaId> for DeltaBatchId {
    fn from(id: DeltaId) -> Self {
        Self(id)
    }
}

/// Sorted, deduplicated batch-ID frontier. Native SmallVec inlines one ID;
/// Vec preserves value behavior without claiming the original memory ABI.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HistoryVersion {
    ids: Vec<DeltaBatchId>,
}

impl HistoryVersion {
    /// 0x105d57c84: one ID in the inline slot.
    pub fn from_id(id: DeltaBatchId) -> Self {
        Self { ids: vec![id] }
    }

    /// 0x105cf91d0: collect, sort, deduplicate.
    pub fn from_ids(ids: impl IntoIterator<Item = DeltaBatchId>) -> Self {
        let mut ids: Vec<_> = ids.into_iter().collect();
        ids.sort_unstable();
        ids.dedup();
        Self { ids }
    }

    /// 0x105d57bb8: return the SmallVec contents.
    pub fn ids(&self) -> &[DeltaBatchId] {
        &self.ids
    }

    /// 0x105d57bd4: extend, sort, deduplicate.
    pub fn union(&mut self, other: &Self) {
        self.ids.extend_from_slice(&other.ids);
        self.ids.sort_unstable();
        self.ids.dedup();
    }

    /// 0x105d7726c: a batch's causal parent borrows its base version when
    /// every event tag has bit 63 set. Otherwise it clones the base and
    /// unions the dependency IDs of the first tag with bit 63 clear.
    /// Event order is the batch's stored order, stride 0x110 in native memory.
    pub fn causal_parent_from_events<'a>(
        base: &'a Self,
        events: impl IntoIterator<Item = (u64, &'a Self)>,
    ) -> Cow<'a, Self> {
        for (tag, dependencies) in events {
            if tag & (1u64 << 63) == 0 {
                let mut parent = base.clone();
                parent.union(dependencies);
                return Cow::Owned(parent);
            }
        }
        Cow::Borrowed(base)
    }

    /// 0x105d57c98 and 0x105be9484: remove IDs also in consumed, then
    /// binary-insert the observed ID if absent. No DAG ancestry is assumed.
    pub fn observe(&mut self, id: DeltaBatchId, consumed: &Self) {
        self.ids
            .retain(|existing| consumed.ids.binary_search(existing).is_err());
        if let Err(at) = self.ids.binary_search(&id) {
            self.ids.insert(at, id);
        }
    }

    /// 0x105d57ea4: exact binary search.
    pub fn contains(&self, id: &DeltaBatchId) -> bool {
        self.ids.binary_search(id).is_ok()
    }

    /// 0x105d57fd4: check length.
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// 0x105d577dc: last sorted ID timestamp, zero for empty.
    pub fn max_timestamp(&self) -> u64 {
        self.ids.last().map_or(0, |id| id.0.timestamp)
    }
}

/// Atomic local counter plus actor. 0x10629d57c, 0x10629d60c and
/// 0x10629d6b0 use a parking_lot mutex; this uses a standard Mutex for the
/// observed value transitions without claiming identical object layout.
#[derive(Debug)]
pub struct Clock {
    state: Mutex<ClockState>,
}

#[derive(Debug)]
struct ClockState {
    next_timestamp: u64,
    actor: ActorId,
}

impl Clock {
    pub fn new(actor: ActorId, next_timestamp: u64) -> Self {
        Self {
            state: Mutex::new(ClockState {
                next_timestamp,
                actor,
            }),
        }
    }

    /// 0x10629d57c returns current ID then increments.
    pub fn next(&self) -> DeltaId {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let id = DeltaId::new(state.next_timestamp, state.actor);
        state.next_timestamp = state.next_timestamp.wrapping_add(1);
        id
    }

    /// 0x10629d60c raises next timestamp to observed + 1 when needed.
    pub fn observe(&self, observed: &DeltaId) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.next_timestamp <= observed.timestamp {
            state.next_timestamp = observed.timestamp.wrapping_add(1);
        }
    }

    /// 0x10629d6b0 rejects zero, advances by count, and returns the last ID.
    /// Its one sret buffer is overwritten by each loop iteration; the loop
    /// does not return a vector (confirmed by arm64 stores at 0x10629d708).
    pub fn reserve(&self, count: usize) -> DeltaId {
        assert!(count != 0, "reserving delta ids requires a count");
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let last = DeltaId::new(
            state.next_timestamp.wrapping_add(count as u64 - 1),
            state.actor,
        );
        state.next_timestamp = state.next_timestamp.wrapping_add(count as u64);
        last
    }

    /// 0x10629d78c returns the actor while holding the lock.
    pub fn actor_id(&self) -> ActorId {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .actor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor() -> ActorId {
        ActorId::Uuid(ActorUuid([7; 16]))
    }
    fn id(timestamp: u64) -> DeltaBatchId {
        DeltaBatchId(DeltaId::new(timestamp, actor()))
    }

    #[test]
    fn clock_counter_matches_original_machine_code_vectors() {
        // Original unpatched 0x10629d6b0: start 41, reserve(3) -> ID 43,
        // next state 44. Original 0x10629d60c: observing 100 -> next 101.
        let clock = Clock::new(actor(), 41);
        assert_eq!(clock.reserve(3), DeltaId::new(43, actor()));
        assert_eq!(clock.next(), DeltaId::new(44, actor()));
        clock.observe(&DeltaId::new(100, ActorId::BlobOid([9; 20])));
        assert_eq!(clock.next(), DeltaId::new(101, actor()));
    }

    #[test]
    fn observed_version_prunes_exact_consumed_ids_then_inserts_in_order() {
        // 0x105be9484 checks exact binary-search membership in consumed,
        // and 0x105d57c98 inserts the new ID at the sorted position.
        let mut version = HistoryVersion::from_ids([id(7), id(3), id(5), id(5)]);
        let consumed = HistoryVersion::from_ids([id(3), id(7)]);
        version.observe(id(6), &consumed);
        assert_eq!(version.ids(), &[id(5), id(6)]);
        assert_eq!(version.max_timestamp(), 6);
    }

    #[test]
    fn batch_causal_parent_selects_first_nonnegative_tag_and_borrows_on_no_match() {
        // Original unpatched 0x105d7726c returned a borrowed base for zero,
        // one, and two events with the sign bit set (oracle receipt).
        let base = HistoryVersion::from_id(id(3));
        let skipped = HistoryVersion::from_id(id(4));
        assert!(matches!(
            HistoryVersion::causal_parent_from_events(
                &base,
                [(u64::MAX, &skipped), (1u64 << 63, &skipped)]
            ),
            Cow::Borrowed(_)
        ));

        // 0x105d772ac..0x105d772b8 walks forward in 0x110-byte strides;
        // the first tag with bit 63 clear contributes its dependency IDs.
        let first = HistoryVersion::from_id(id(5));
        let later = HistoryVersion::from_id(id(7));
        let parent = HistoryVersion::causal_parent_from_events(
            &base,
            [(u64::MAX, &skipped), (0, &first), (1, &later)],
        );
        assert!(matches!(parent, Cow::Owned(_)));
        assert_eq!(parent.ids(), &[id(3), id(5)]);
    }
}
