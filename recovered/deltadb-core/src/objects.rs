//! Value-level register and map application recovered from `HistorySnapshot`.
//!
//! Native dictionaries use persistent `CowHashMap` nodes. `collections` models
//! those nodes; this module models the observed operation semantics.

use crate::causal::DeltaId;
use crate::delta::{HistoryDelta, MapId, RegisterId};
use std::collections::HashMap;
use std::hash::Hash;

/// Native `RegisterEntry`: an operation ID followed by a byte value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisterEntry {
    pub written_at: DeltaId,
    pub value: Vec<u8>,
}

/// Native `MapValue`: a 32-byte DeltaId and 32-byte Bytes object.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapValue {
    pub written_at: DeltaId,
    pub value: Vec<u8>,
}

/// The native representation is `SmallVec<[MapValue; 1]>`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MapValues(Vec<MapValue>);

impl MapValues {
    pub fn all(&self) -> &[MapValue] {
        &self.0
    }

    /// `MapValues::get` at 0x105d51e9c selects the greatest DeltaId.
    pub fn winner(&self) -> Option<&MapValue> {
        self.0.iter().max_by_key(|value| value.written_at)
    }

    fn retain_unseen_by(&mut self, parent: &Self) {
        // 0x100866660 removes values whose IDs occur in the authored parent.
        self.0.retain(|value| {
            !parent
                .0
                .iter()
                .any(|prior| prior.written_at == value.written_at)
        });
    }
}

/// RegisterId and MapId are supplied by the delta decoder. Both native ID
/// types are discriminated DeltaId/FieldId values, so plain DeltaId keys would
/// discard a supported case. HashMap is an index for this value-level model.
#[derive(Clone, Debug)]
pub struct ObjectState<RegisterId, MapId> {
    registers: HashMap<RegisterId, RegisterEntry>,
    maps: HashMap<MapId, HashMap<Vec<u8>, MapValues>>,
}

impl<RegisterId, MapId> Default for ObjectState<RegisterId, MapId> {
    fn default() -> Self {
        Self {
            registers: HashMap::new(),
            maps: HashMap::new(),
        }
    }
}

impl<RegisterId: Eq + Hash, MapId: Eq + Hash> ObjectState<RegisterId, MapId> {
    pub fn register(&self, id: &RegisterId) -> Option<&RegisterEntry> {
        self.registers.get(id)
    }

    pub fn map_values(&self, map: &MapId, key: &[u8]) -> Option<&MapValues> {
        self.maps.get(map)?.get(key)
    }

    pub fn map_winner(&self, map: &MapId, key: &[u8]) -> Option<&MapValue> {
        self.map_values(map, key)?.winner()
    }

    /// `apply_create_register` at 0x105d52480 inserts an entry carrying the
    /// creation delta ID and initial bytes. The caller derives the register
    /// ID from that creation operation. A duplicate key replaces the entry.
    pub fn apply_create_register(&mut self, id: RegisterId, at: DeltaId, value: Vec<u8>) {
        self.registers.insert(
            id,
            RegisterEntry {
                written_at: at,
                value,
            },
        );
    }

    /// `apply_create_map` at 0x1009df97c allocates an empty inner map and
    /// asserts that inserting the ID did not replace an existing map.
    pub fn apply_create_map(&mut self, map: MapId) {
        let existing = self.maps.insert(map, HashMap::new());
        assert!(existing.is_none(), "map already exists");
    }

    /// Native 0x105d52000 inserts into a missing register, replacing a
    /// present entry only when the incoming DeltaId sorts later. Its missing
    /// entry placeholder has invalid actor tag 2; we insert directly.
    pub fn apply_register_set(&mut self, id: RegisterId, at: DeltaId, value: Vec<u8>) {
        match self.registers.entry(id) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(RegisterEntry {
                    written_at: at,
                    value,
                });
            }
            std::collections::hash_map::Entry::Occupied(mut slot) => {
                if at > slot.get().written_at {
                    slot.insert(RegisterEntry {
                        written_at: at,
                        value,
                    });
                }
            }
        }
    }

    /// Native 0x105cec288 drops values visible in the authored parent, keeps
    /// concurrent values, then appends the new assignment. Without a parent
    /// snapshot it clears the previous values before appending.
    pub fn apply_map_insert(
        &mut self,
        map: MapId,
        key: Vec<u8>,
        at: DeltaId,
        value: Vec<u8>,
        authored_parent: Option<&Self>,
    ) {
        let observed = authored_parent.and_then(|parent| parent.map_values(&map, &key));
        let values = self.maps.entry(map).or_default().entry(key).or_default();
        if let Some(observed) = observed {
            values.retain_unseen_by(observed);
        } else if authored_parent.is_none() {
            values.0.clear();
        }
        values.0.push(MapValue {
            written_at: at,
            value,
        });
    }

    /// Native 0x105cec76c drops parent-visible values and removes the key
    /// once empty. Without a parent it removes the whole key. No tombstone is
    /// stored at this snapshot layer.
    pub fn apply_map_remove(&mut self, map: MapId, key: &[u8], authored_parent: Option<&Self>) {
        let observed = authored_parent.and_then(|parent| parent.map_values(&map, key));
        let entries = self.maps.entry(map).or_default();
        if authored_parent.is_none() {
            entries.remove(key);
            return;
        }
        if let Some(values) = entries.get_mut(key) {
            if let Some(observed) = observed {
                values.retain_unseen_by(observed);
            }
            if values.0.is_empty() {
                entries.remove(key);
            }
        }
    }
}

/// Object IDs supplied by the independently recovered HistoryDelta decoder.
pub type HistoryObjectState = ObjectState<RegisterId, MapId>;

impl ObjectState<RegisterId, MapId> {
    /// Apply the five object operation variants from a decoded history event.
    /// `at` is the enclosing event's DeltaId, while `authored_parent` is the
    /// snapshot selected by `HistorySnapshot::apply_delta_batch` at
    /// 0x105d56c60. Returns false for a non-object delta.
    pub fn apply_object_delta(
        &mut self,
        at: DeltaId,
        delta: &HistoryDelta,
        authored_parent: Option<&Self>,
    ) -> bool {
        match delta {
            HistoryDelta::CreateRegister { value } => {
                self.apply_create_register(RegisterId::Delta(at), at, value.clone());
            }
            HistoryDelta::RegisterSet { register, value } => {
                self.apply_register_set(register.clone(), at, value.clone());
            }
            HistoryDelta::CreateMap => {
                self.apply_create_map(MapId::Delta(at));
            }
            HistoryDelta::MapInsert { map, key, value } => {
                self.apply_map_insert(map.clone(), key.clone(), at, value.clone(), authored_parent);
            }
            HistoryDelta::MapRemove { map, key } => {
                self.apply_map_remove(map.clone(), key, authored_parent);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{HistoryObjectState, ObjectState};
    use crate::causal::{ActorId, ActorUuid, DeltaId};
    use crate::delta::{HistoryDelta, MapId, RegisterId};

    fn id(time: u64) -> DeltaId {
        DeltaId::new(time, ActorId::Uuid(ActorUuid([1; 16])))
    }

    #[test]
    fn register_rejects_older_and_equal_writes() {
        let mut state = ObjectState::<u8, u8>::default();
        state.apply_register_set(1, id(3), b"first".to_vec());
        state.apply_register_set(1, id(2), b"older".to_vec());
        state.apply_register_set(1, id(3), b"equal".to_vec());
        assert_eq!(state.register(&1).unwrap().value, b"first");
        state.apply_register_set(1, id(4), b"later".to_vec());
        assert_eq!(state.register(&1).unwrap().value, b"later");

        state.apply_register_set(
            2,
            DeltaId::new(5, ActorId::BlobOid([9; 20])),
            b"blob actor".to_vec(),
        );
        state.apply_register_set(2, id(5), b"uuid actor".to_vec());
        assert_eq!(state.register(&2).unwrap().value, b"uuid actor");
    }

    #[test]
    fn parent_relative_insert_and_remove_preserve_concurrent_values() {
        let mut base = ObjectState::<u8, u8>::default();
        base.apply_map_insert(2, b"key".to_vec(), id(1), b"base".to_vec(), None);
        let empty_parent = ObjectState::<u8, u8>::default();
        let mut current = base.clone();
        current.apply_map_insert(
            2,
            b"key".to_vec(),
            id(3),
            b"concurrent".to_vec(),
            Some(&empty_parent),
        );
        current.apply_map_insert(2, b"key".to_vec(), id(2), b"new".to_vec(), Some(&base));
        assert_eq!(current.map_values(&2, b"key").unwrap().all().len(), 2);
        assert_eq!(current.map_winner(&2, b"key").unwrap().value, b"concurrent");

        let parent_with_new = current.clone();
        current.apply_map_remove(2, b"key", Some(&base));
        assert_eq!(current.map_values(&2, b"key").unwrap().all().len(), 2);
        current.apply_map_remove(2, b"key", Some(&parent_with_new));
        assert!(current.map_values(&2, b"key").is_none());
    }

    #[test]
    fn creation_variants_bind_the_enclosing_operation_id() {
        let mut state = HistoryObjectState::default();
        assert!(state.apply_object_delta(
            id(7),
            &HistoryDelta::CreateRegister {
                value: b"initial".to_vec(),
            },
            None,
        ));
        assert_eq!(
            state.register(&RegisterId::Delta(id(7))).unwrap().value,
            b"initial"
        );
        assert!(state.apply_object_delta(id(8), &HistoryDelta::CreateMap, None));
        assert!(!state.apply_object_delta(id(9), &HistoryDelta::CreateTimelineV0, None));
        assert!(state.map_values(&MapId::Delta(id(8)), b"absent").is_none());
    }
}
