//! Recovered file-tree identity and path ownership mechanics.
//!
//! The target is the `delta-app` image with SHA-256
//! `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
//! These functions recover bounded in-memory path ownership rules, not the
//! whole `FileTree`. Callers must not use this module as a complete checkout.

use crate::causal::DeltaId;
use crate::codec::{
    decode_array_len, decode_delta_id, decode_uint, encode_array_len, encode_delta_id, encode_uint,
    skip_value, CodecError,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use unicode_normalization::UnicodeNormalization;

/// The stable file-tree identity is a delta ID followed by a 32-bit ordinal.
///
/// Evidence: `InodeId::encode_versioned` at `0x10062e8d4` writes a two-element
/// MessagePack array, then the delta counter, actor ID, and a 32-bit integer.
/// `InodeId::cmp` at `0x105c63f78` compares those fields in that order.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct InodeId {
    pub creation: DeltaId,
    pub ordinal: u32,
}

impl InodeId {
    pub fn new(creation: DeltaId, ordinal: u32) -> Self {
        Self { creation, ordinal }
    }

    /// `InodeId::encode_versioned` at `0x10062e8d4` writes
    /// `[[timestamp, actor], ordinal]` using MessagePack's shortest uint form.
    pub fn encode_versioned(&self, out: &mut Vec<u8>) {
        encode_array_len(2, out);
        encode_delta_id(&self.creation, out);
        encode_uint(self.ordinal.into(), out);
    }

    /// Valid two-field path from `InodeId::decode_versioned` (`0x10062e674`).
    /// The native decoder consumes extra future fields. Its one-field branch
    /// calls the error-producing closure at `0x106d420b8`, so this decoder
    /// rejects a missing ordinal as well.
    pub fn decode_versioned(input: &mut &[u8]) -> Result<Self, CodecError> {
        let n = decode_array_len(input)?;
        if n < 2 {
            return Err(CodecError::InvalidLength);
        }
        let creation = decode_delta_id(input)?;
        let ordinal = u32::try_from(decode_uint(input)?).map_err(|_| CodecError::InvalidLength)?;
        for _ in 2..n {
            skip_value(input, 0)?;
        }
        Ok(Self { creation, ordinal })
    }
}

impl Ord for InodeId {
    fn cmp(&self, other: &Self) -> Ordering {
        // 0x105c63f78: u64 counter, actor tag/payload, then u32 at offset 0x20.
        self.creation
            .cmp(&other.creation)
            .then_with(|| self.ordinal.cmp(&other.ordinal))
    }
}

impl PartialOrd for InodeId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// One entry of the path-owner vector in `FileTreeEntry<DeltaId>`.
///
/// `FileTreeEntry::insert_owner` at `0x105c60f24` writes 0x58-byte records:
/// a u64 order key, a 40-byte optional inode ID, a 32-byte delta ID and an
/// active byte. The optional inode's tag 2 is a deletion marker in
/// `owner_entry` (`0x1006a28f8`). The native comparison still reads the
/// eight bytes at offset 8 for that marker, so they are retained below.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PathClaim {
    Inode(InodeId),
    DeletionMarker { comparison_counter: u64 },
}

impl PathClaim {
    fn comparison_counter(&self) -> u64 {
        match self {
            Self::Inode(inode) => inode.creation.timestamp,
            Self::DeletionMarker { comparison_counter } => *comparison_counter,
        }
    }

    fn cmp_for_owner(&self, other: &Self) -> Ordering {
        self.comparison_counter()
            .cmp(&other.comparison_counter())
            .then_with(|| match (self, other) {
                (Self::Inode(left), Self::Inode(right)) => left.cmp(right),
                (Self::DeletionMarker { .. }, Self::Inode(_)) => Ordering::Greater,
                (Self::Inode(_), Self::DeletionMarker { .. }) => Ordering::Less,
                // A tie between deletion markers cannot affect presence.
                (Self::DeletionMarker { .. }, Self::DeletionMarker { .. }) => Ordering::Equal,
            })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PathOwner {
    pub order_key: u64,
    pub claim: PathClaim,
    pub delta: DeltaId,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OwnerInsert {
    Appended,
    Replaced,
    IgnoredOlder,
}

/// The native path index can hold live owners and deletion markers together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathResolution<'a> {
    Absent,
    Owned(&'a InodeId),
    Deleted,
}

/// The competing owner records for one path. Vector order is retained because
/// the original appends previously unseen inode IDs (`0x105c60f24`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PathOwners {
    records: Vec<PathOwner>,
}

impl PathOwners {
    /// Model owner records read from the native path index. Native creation
    /// and ordering of deletion-marker records are outside `insert_owner`.
    pub fn from_records(records: Vec<PathOwner>) -> Self {
        Self { records }
    }

    pub fn records(&self) -> &[PathOwner] {
        &self.records
    }

    /// Recover `FileTreeEntry::insert_owner` (`0x105c60f24`).
    ///
    /// The matching record is updated and reactivated if the supplied key is
    /// greater than or equal to the stored key. A smaller key changes nothing.
    /// A new inode gets an appended active record.
    pub fn insert(&mut self, inode: InodeId, delta: DeltaId, order_key: u64) -> OwnerInsert {
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|r| matches!(&r.claim, PathClaim::Inode(id) if id == &inode))
        {
            if order_key < record.order_key {
                return OwnerInsert::IgnoredOlder;
            }
            record.order_key = order_key;
            record.delta = delta;
            record.active = true;
            return OwnerInsert::Replaced;
        }
        self.records.push(PathOwner {
            order_key,
            claim: PathClaim::Inode(inode),
            delta,
            active: true,
        });
        OwnerInsert::Appended
    }

    /// Deactivate a matching record. `remove_path_owner` at `0x105c5d6fc`
    /// clears byte 0x50 in an 0x58-byte record, then checks whether any active
    /// owner remains before restoring the path entry in the tree.
    pub fn deactivate(&mut self, inode: &InodeId) -> bool {
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|r| matches!(&r.claim, PathClaim::Inode(id) if id == inode))
        {
            if record.active {
                record.active = false;
                return true;
            }
        }
        false
    }

    /// Recover the owner selection in `FileTreeEntry::owner_entry`
    /// (`0x1006a28f8`) and `inode_id_for_path` (`0x105c5d614`). The first
    /// active deletion marker causes an immediate absence result, even with
    /// later live records. When the first active record is live, later active
    /// records compete by order key first and then the optional inode's
    /// counter, tag, actor payload, and ordinal. A deletion marker has tag 2,
    /// so it defeats a live inode with the same order key and counter. The
    /// remaining bytes of a marker do not affect path presence.
    pub fn resolve_path(&self) -> PathResolution<'_> {
        let mut active = self.records.iter().filter(|r| r.active);
        let Some(first) = active.next() else {
            return PathResolution::Absent;
        };
        if matches!(first.claim, PathClaim::DeletionMarker { .. }) {
            return PathResolution::Deleted;
        }
        let mut winner = first;
        for record in active {
            let order = record
                .order_key
                .cmp(&winner.order_key)
                .then_with(|| record.claim.cmp_for_owner(&winner.claim));
            if order != Ordering::Less {
                winner = record;
            }
        }
        match &winner.claim {
            PathClaim::Inode(inode) => PathResolution::Owned(inode),
            PathClaim::DeletionMarker { .. } => PathResolution::Deleted,
        }
    }

    /// Convenience projection for ordinary paths. Use `resolve_path` when a
    /// deletion marker may exist so the deleted state is explicit.
    pub fn winning_inode(&self) -> Option<&InodeId> {
        match self.resolve_path() {
            PathResolution::Owned(inode) => Some(inode),
            _ => None,
        }
    }

    pub fn has_active_owner(&self) -> bool {
        matches!(self.resolve_path(), PathResolution::Owned(_))
    }
}

/// Ordering fields read by native `CycleEdge::cmp` (`0x105c64bf8`). A full
/// `CycleEdge` has 200 bytes and also stores locations and shared string
/// handles; this only reconstructs the four fields used to rank heap entries.
/// `first_inode` and `second_inode` name their byte offsets, not yet-proven
/// source/target roles in the repair operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CycleEdgePriority {
    /// Native offset 0xc0, copied from the candidate `InodeLocation` rank at
    /// offset 0x58 in `resolve_cycle` (`0x105c5b3f0`).
    pub rank: u64,
    /// Native offset 0x00.
    pub first_inode: InodeId,
    /// Native pointer/length at offsets 0xb0/0xb8.
    pub name: String,
    /// Native offset 0x28.
    pub second_inode: InodeId,
}

impl Ord for CycleEdgePriority {
    fn cmp(&self, other: &Self) -> Ordering {
        // 0x105c64bf8 compares rank normally, then reverses all three tie
        // breakers. BinaryHeap therefore pops the highest rank, and for a
        // tie the smallest (first inode, name, second inode) tuple.
        self.rank
            .cmp(&other.rank)
            .then_with(|| other.first_inode.cmp(&self.first_inode))
            .then_with(|| other.name.cmp(&self.name))
            .then_with(|| other.second_inode.cmp(&self.second_inode))
    }
}

impl PartialOrd for CycleEdgePriority {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The 0x60-byte location compared by `InodeLocation::{cmp,eq}` at
/// `0x105c63ca8` and `0x105c64308`. A tag-2 parent is an absent location;
/// native equality treats any two absent locations as equal.
#[derive(Clone, Debug)]
pub struct InodeLocation {
    /// Optional parent inode at offset 0; actor tag 2 at offset 8 is `None`.
    pub parent: Option<InodeId>,
    /// Location delta at offset 0x28.
    pub delta: DeltaId,
    /// Native UTF-8 name pointer/length at offsets 0x48/0x50.
    pub name: String,
    /// Native u64 at offset 0x58; ignored for a tag-2 location.
    pub rank: u64,
}

impl PartialEq for InodeLocation {
    fn eq(&self, other: &Self) -> bool {
        match (&self.parent, &other.parent) {
            (None, None) => true,
            (Some(left), Some(right)) => {
                left == right
                    && self.delta == other.delta
                    && self.name == other.name
                    && self.rank == other.rank
            }
            _ => false,
        }
    }
}

impl Eq for InodeLocation {}

impl InodeLocation {
    pub fn compare_priority(&self, other: &Self) -> Ordering {
        // 0x105c63ca8 compares effective rank, then parent presence, then
        // location DeltaId and name if both locations have a parent.
        let self_rank = self.parent.as_ref().map_or(0, |_| self.rank);
        let other_rank = other.parent.as_ref().map_or(0, |_| other.rank);
        self_rank
            .cmp(&other_rank)
            .then_with(|| self.parent.is_some().cmp(&other.parent.is_some()))
            .then_with(|| match (&self.parent, &other.parent) {
                (Some(_), Some(_)) => self
                    .delta
                    .cmp(&other.delta)
                    .then_with(|| self.name.cmp(&other.name)),
                _ => Ordering::Equal,
            })
    }
}

/// The fields consulted by `Inode::has_pending_cycle_break` (`0x105c3d0c4`).
/// The original `Inode` contains additional contents and path-owner state.
#[derive(Clone, Debug)]
pub struct InodeLocations {
    pub deleted: bool,
    pub locations: Vec<InodeLocation>,
    pub selected_index: usize,
}

impl InodeLocations {
    fn maximal_index(&self) -> Option<usize> {
        self.locations
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| left.compare_priority(right))
            .map(|(index, _)| index)
    }

    /// `relocate_inode`'s B-tree update callback at `0x105953860` searches
    /// for an equal location, appends it if absent, then selects the last
    /// highest-priority location. Earlier locations remain in the vector.
    pub fn record_relocation(&mut self, location: InodeLocation) {
        if !self.locations.iter().any(|existing| existing == &location) {
            self.locations.push(location);
        }
        self.selected_index = self.maximal_index().expect("locations must be non-empty");
    }

    /// `resolve_cycle`'s B-tree update callback at `0x10595329c` finds or
    /// appends the chosen location and points the selected index to *that*
    /// location. It may differ from the maximal location until reconciliation.
    pub fn select_cycle_location(&mut self, location: InodeLocation) {
        let index = self
            .locations
            .iter()
            .position(|existing| existing == &location)
            .unwrap_or_else(|| {
                self.locations.push(location);
                self.locations.len() - 1
            });
        self.selected_index = index;
    }

    /// `revert_pending_cycle_breaks`'s B-tree callback at `0x1059544b0`
    /// restores the maximal location for a live inode, leaving the vector
    /// intact. Empty or deleted inodes are skipped by the native callback.
    pub fn revert_cycle_break(&mut self) {
        if !self.deleted {
            if let Some(index) = self.maximal_index() {
                self.selected_index = index;
            }
        }
    }

    /// `child_edge_for_inode` (`0x105c5e734`) projects the selected parent
    /// into the child-edge index. Deleted, empty, parentless, and self-parent
    /// locations produce no edge.
    pub fn projected_parent<'a>(&'a self, inode: &InodeId) -> Option<&'a InodeId> {
        if self.deleted || self.locations.is_empty() {
            return None;
        }
        match self.locations[self.selected_index].parent.as_ref() {
            Some(parent) if parent != inode => Some(parent),
            _ => None,
        }
    }

    /// The selected location is pending a cycle break when it differs from
    /// the maximum location. The native function skips deleted/empty inodes,
    /// chooses the *last* maximum on ties, and indexes the selected location
    /// with a panic if it is out of bounds. A pair of absent locations compares
    /// equal even if their unused fields differ (`0x105c64308`).
    pub fn has_pending_cycle_break(&self) -> bool {
        if self.deleted || self.locations.is_empty() {
            return false;
        }
        self.locations[self.maximal_index().unwrap()] != self.locations[self.selected_index]
    }
}

/// Local actions on the separate child-edge B-tree. The native
/// `update_child_edge` (`0x105c5da20`) compares optional old/new parents,
/// removes the old `(parent, child)` key, and upserts the new one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChildEdgeMutation {
    Remove { parent: InodeId, child: InodeId },
    Upsert { parent: InodeId, child: InodeId },
}

pub fn child_edge_mutations(
    child: &InodeId,
    before: Option<&InodeId>,
    after: Option<&InodeId>,
) -> Vec<ChildEdgeMutation> {
    if before == after {
        return Vec::new();
    }
    let mut actions = Vec::with_capacity(2);
    if let Some(parent) = before {
        actions.push(ChildEdgeMutation::Remove {
            parent: parent.clone(),
            child: child.clone(),
        });
    }
    if let Some(parent) = after {
        actions.push(ChildEdgeMutation::Upsert {
            parent: parent.clone(),
            child: child.clone(),
        });
    }
    actions
}

/// Recover `FileTree::cycle_members` (`0x105c5ada4`) over already-decoded
/// inode records. The native walk follows each inode's *maximal* location,
/// regardless of the selected index used by the child-edge projection. It
/// stops at the visible root, a missing/deleted/empty inode, or a parentless
/// location. When a node repeats, it returns the cycle suffix only if the
/// queried inode itself belongs to that suffix.
pub fn preferred_cycle_members(
    start: &InodeId,
    visible_root: Option<&InodeId>,
    inodes: &BTreeMap<InodeId, InodeLocations>,
) -> Vec<InodeId> {
    let mut seen = HashMap::<InodeId, usize>::new();
    let mut path = Vec::<InodeId>::new();
    let mut current = start.clone();
    loop {
        if visible_root == Some(&current) {
            return Vec::new();
        }
        let Some(inode) = inodes.get(&current) else {
            return Vec::new();
        };
        if inode.deleted || inode.locations.is_empty() {
            return Vec::new();
        }
        if let Some(&first_index) = seen.get(&current) {
            let cycle = &path[first_index..];
            return if cycle.contains(start) {
                cycle.to_vec()
            } else {
                Vec::new()
            };
        }
        seen.insert(current.clone(), path.len());
        path.push(current);
        let preferred = &inode.locations[inode.maximal_index().unwrap()];
        let Some(parent) = &preferred.parent else {
            return Vec::new();
        };
        current = parent.clone();
    }
}

/// DeltaDB's case-folded filesystem name is lowercase text then NFC.
///
/// `ensure_no_case_fold_conflict` at `0x105cdf228` first takes a relative path's
/// file name, invokes Rust `str::to_lowercase`, then
/// `unicode_normalization::recompose::Recompositions` before comparing sibling
/// names. The collector at `0x105dac944` reads its compatibility discriminator
/// at iterator offset 0x58; caller assembly stores zero there at `0x105cdf308`.
/// Zero selects canonical decomposition, confirming NFC. The binary references
/// `unicode-normalization-0.1.25`.
pub fn folded_file_name(name: &str) -> String {
    name.to_lowercase().nfc().collect()
}

/// Pure sibling comparison from `ensure_no_case_fold_conflict` (`0x105cdf228`).
///
/// The original obtains siblings from a worktree snapshot and reports a path
/// error when a *different* spelling folds to the requested name. An optional
/// allowed existing *full path* is exempt during rename/reconciliation. The
/// original compares only final components for a collision but full relative
/// paths for that exemption. This helper takes already-isolated
/// `(full_relative_path, file_name)` pairs; native `RelPath` parsing and
/// snapshot access are separate original operations not reconstructed here.
pub fn conflicting_sibling_path<'a>(
    requested: &str,
    siblings: impl IntoIterator<Item = (&'a str, &'a str)>,
    allowed_existing_path: Option<&str>,
) -> Option<&'a str> {
    let requested_folded = folded_file_name(requested);
    siblings
        .into_iter()
        .find(|(path, name)| {
            *name != requested
                && Some(*path) != allowed_existing_path
                && folded_file_name(name) == requested_folded
        })
        .map(|(path, _)| path)
}

/// The three scalar results of `FileContents::clean_text_endings`
/// (`0x106057380`). The target uses SIMD to find NUL, CR, and LF bytes; this
/// reconstruction expresses its branch behavior directly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CleanTextEndings {
    Lf,
    CrLf,
    Binary,
}

/// Classify clean text before it enters the file tree.
///
/// UTF-8 errors, NUL, lone CR, or a mixture of bare LF and CRLF force the
/// binary branch. Valid UTF-8 with no CR is LF text; CRLF-only text uses the
/// other text branch. The native routine returns discriminants 0, 1, and 2
/// respectively (`0x106057380`).
pub fn classify_clean_text_endings(bytes: &[u8]) -> CleanTextEndings {
    if std::str::from_utf8(bytes).is_err() || bytes.contains(&0) {
        return CleanTextEndings::Binary;
    }
    let mut saw_crlf = false;
    let mut saw_bare_lf = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' if bytes.get(i + 1) == Some(&b'\n') => {
                if saw_bare_lf {
                    return CleanTextEndings::Binary;
                }
                saw_crlf = true;
                i += 2;
            }
            b'\r' => return CleanTextEndings::Binary,
            b'\n' => {
                if saw_crlf {
                    return CleanTextEndings::Binary;
                }
                saw_bare_lf = true;
                i += 1;
            }
            _ => i += 1,
        }
    }
    if saw_crlf {
        CleanTextEndings::CrLf
    } else {
        CleanTextEndings::Lf
    }
}

#[cfg(test)]
mod tests {
    use super::{
        child_edge_mutations, classify_clean_text_endings, conflicting_sibling_path,
        folded_file_name, preferred_cycle_members, ChildEdgeMutation, CleanTextEndings, InodeId,
        InodeLocation, InodeLocations, OwnerInsert, PathClaim, PathOwner, PathOwners,
        PathResolution,
    };
    use crate::causal::{ActorId, ActorUuid, DeltaId};
    use std::collections::BTreeMap;

    // The native owner loop at 0x1006a28f8 compares record order key before
    // inode identity; 0x105c60f24 controls >= replacement and reactivation.
    #[test]
    fn competing_path_claims_use_record_order_and_stale_claims_do_not_reactivate() {
        let actor_a = ActorId::Uuid(ActorUuid([1; 16]));
        let actor_b = ActorId::Uuid(ActorUuid([2; 16]));
        let older_inode = InodeId::new(DeltaId::new(7, actor_b), 4);
        let newer_inode = InodeId::new(DeltaId::new(8, actor_a), 0);
        assert!(newer_inode > older_inode);

        let mut owners = PathOwners::default();
        assert_eq!(
            owners.insert(newer_inode.clone(), DeltaId::new(8, actor_a), 30),
            OwnerInsert::Appended
        );
        assert_eq!(
            owners.insert(older_inode.clone(), DeltaId::new(7, actor_b), 20),
            OwnerInsert::Appended
        );
        assert_eq!(owners.winning_inode(), Some(&newer_inode));
        assert!(owners.deactivate(&newer_inode));
        assert_eq!(owners.winning_inode(), Some(&older_inode));

        assert_eq!(
            owners.insert(newer_inode.clone(), DeltaId::new(6, actor_a), 29),
            OwnerInsert::IgnoredOlder
        );
        assert_eq!(owners.winning_inode(), Some(&older_inode));
        assert_eq!(
            owners.insert(newer_inode.clone(), DeltaId::new(9, actor_a), 30),
            OwnerInsert::Replaced
        );
        assert_eq!(owners.winning_inode(), Some(&newer_inode));
        assert_eq!(owners.records().len(), 2);

        // A higher record key defeats a higher inode identity.
        assert_eq!(
            owners.insert(older_inode.clone(), DeltaId::new(10, actor_b), 31),
            OwnerInsert::Replaced
        );
        assert_eq!(owners.winning_inode(), Some(&older_inode));
    }

    // Original-code vectors in analysis/design/oracle/owner-entry-receipt.json
    // cover the first-active marker and unequal-key later-marker branches.
    #[test]
    fn native_owner_marker_branches_keep_deletion_distinct() {
        let actor = ActorId::Uuid(ActorUuid([1; 16]));
        let delta = DeltaId::new(1, actor);
        let inode = InodeId::new(delta.clone(), 0);
        let record = |key, claim, active| PathOwner {
            order_key: key,
            claim,
            delta: delta.clone(),
            active,
        };
        let live = || PathClaim::Inode(inode.clone());
        let marker = || PathClaim::DeletionMarker {
            comparison_counter: 0,
        };
        assert_eq!(
            PathOwners::from_records(vec![record(10, marker(), true), record(20, live(), true)])
                .resolve_path(),
            PathResolution::Deleted
        );
        assert_eq!(
            PathOwners::from_records(vec![record(10, marker(), false), record(20, live(), true)])
                .resolve_path(),
            PathResolution::Owned(&inode)
        );
        assert_eq!(
            PathOwners::from_records(vec![record(100, live(), true), record(50, marker(), true)])
                .resolve_path(),
            PathResolution::Owned(&inode)
        );
        assert_eq!(
            PathOwners::from_records(vec![record(100, live(), true), record(200, marker(), true)])
                .resolve_path(),
            PathResolution::Deleted
        );
        assert_eq!(
            PathOwners::from_records(vec![
                record(100, live(), true),
                record(
                    100,
                    PathClaim::DeletionMarker {
                        comparison_counter: 1
                    },
                    true
                ),
            ])
            .resolve_path(),
            PathResolution::Deleted
        );
    }

    // Native 0x105c3d0c4 chooses the last maximal location using Ord, then
    // compares it with the selected location via the stricter PartialEq at
    // 0x105c64308. Distinct parents can tie in priority but differ in state.
    #[test]
    fn pending_cycle_break_compares_selected_location_after_priority_tie() {
        let actor = ActorId::Uuid(ActorUuid([3; 16]));
        let delta = DeltaId::new(5, actor);
        let location = |ordinal| InodeLocation {
            parent: Some(InodeId::new(delta.clone(), ordinal)),
            delta: delta.clone(),
            name: "child".to_owned(),
            rank: 10,
        };
        let locations = vec![location(0), location(1)];
        assert_eq!(
            locations[0].compare_priority(&locations[1]),
            std::cmp::Ordering::Equal
        );
        assert_ne!(locations[0], locations[1]);
        assert!(InodeLocations {
            deleted: false,
            locations: locations.clone(),
            selected_index: 0,
        }
        .has_pending_cycle_break());
        assert!(!InodeLocations {
            deleted: false,
            locations: locations.clone(),
            selected_index: 1,
        }
        .has_pending_cycle_break());
        assert!(!InodeLocations {
            deleted: true,
            locations,
            selected_index: 0,
        }
        .has_pending_cycle_break());
    }

    // The three native B-tree callbacks respectively choose max, choose a
    // specific cycle edge, and restore max without discarding old locations.
    #[test]
    fn relocation_cycle_selection_and_revert_keep_location_history() {
        let actor = ActorId::Uuid(ActorUuid([4; 16]));
        let delta = DeltaId::new(6, actor);
        let parent = InodeId::new(delta.clone(), 0);
        let location = |rank, name: &str| InodeLocation {
            parent: Some(parent.clone()),
            delta: delta.clone(),
            name: name.to_owned(),
            rank,
        };
        let preferred = location(20, "old");
        let mut cycle_alternative = location(10, "new");
        let alternate_parent = InodeId::new(delta.clone(), 1);
        cycle_alternative.parent = Some(alternate_parent.clone());
        let child = InodeId::new(delta, 99);
        let mut inode = InodeLocations {
            deleted: false,
            locations: Vec::new(),
            selected_index: 0,
        };
        inode.record_relocation(preferred.clone());
        inode.record_relocation(cycle_alternative.clone());
        inode.record_relocation(preferred);
        assert_eq!(inode.locations.len(), 2);
        assert_eq!(inode.selected_index, 0);
        assert_eq!(inode.projected_parent(&child), Some(&parent));
        inode.select_cycle_location(cycle_alternative);
        assert_eq!(inode.selected_index, 1);
        assert!(inode.has_pending_cycle_break());
        assert_eq!(inode.projected_parent(&child), Some(&alternate_parent));
        assert_eq!(
            child_edge_mutations(&child, Some(&parent), inode.projected_parent(&child)),
            vec![
                ChildEdgeMutation::Remove {
                    parent: parent.clone(),
                    child: child.clone(),
                },
                ChildEdgeMutation::Upsert {
                    parent: alternate_parent,
                    child: child.clone(),
                }
            ]
        );
        inode.revert_cycle_break();
        assert_eq!(inode.selected_index, 0);
        assert!(!inode.has_pending_cycle_break());
        assert_eq!(inode.locations.len(), 2);
        inode.deleted = true;
        assert_eq!(inode.projected_parent(&child), None);
        inode.deleted = false;
        let self_location = InodeLocation {
            parent: Some(child.clone()),
            delta: child.creation.clone(),
            name: "self".to_owned(),
            rank: 30,
        };
        inode.select_cycle_location(self_location);
        assert_eq!(inode.projected_parent(&child), None);
    }

    // The native cycle walk follows maximal locations, then returns its
    // repeated suffix only if the starting inode belongs to that suffix.
    #[test]
    fn cycle_members_excludes_a_prefix_and_ignores_selected_repair_edge() {
        let delta = DeltaId::new(9, ActorId::Uuid(ActorUuid([9; 16])));
        let a = InodeId::new(delta.clone(), 0);
        let b = InodeId::new(delta.clone(), 1);
        let prefix = InodeId::new(delta.clone(), 2);
        let root = InodeId::new(delta.clone(), 3);
        let location = |parent, rank| InodeLocation {
            parent: Some(parent),
            delta: delta.clone(),
            name: "entry".to_owned(),
            rank,
        };
        let node = |locations, selected_index| InodeLocations {
            deleted: false,
            locations,
            selected_index,
        };
        let mut inodes = BTreeMap::new();
        inodes.insert(
            a.clone(),
            node(vec![location(b.clone(), 20), location(root.clone(), 10)], 1),
        );
        inodes.insert(b.clone(), node(vec![location(a.clone(), 20)], 0));
        inodes.insert(prefix.clone(), node(vec![location(a.clone(), 20)], 0));

        assert_eq!(
            preferred_cycle_members(&a, Some(&root), &inodes),
            vec![a.clone(), b]
        );
        assert!(preferred_cycle_members(&prefix, Some(&root), &inodes).is_empty());
        assert!(preferred_cycle_members(&a, Some(&a), &inodes).is_empty());
    }

    // The original encoder writes two array markers, DeltaId then a u32.
    // The decoder consumes surplus fields for versioning at 0x10062e674.
    #[test]
    fn inode_id_wire_has_nested_identity_and_ordinal() {
        let inode = InodeId::new(DeltaId::new(7, ActorId::Uuid(ActorUuid([0xab; 16]))), 4);
        let mut bytes = Vec::new();
        inode.encode_versioned(&mut bytes);
        assert_eq!(&bytes[..7], &[0x92, 0x92, 7, 0x92, 1, 0xc4, 16]);
        assert_eq!(&bytes[7..23], &[0xab; 16]);
        assert_eq!(bytes[23], 4);
        let mut input = bytes.as_slice();
        assert_eq!(InodeId::decode_versioned(&mut input), Ok(inode.clone()));
        assert!(input.is_empty());

        bytes[0] = 0x93;
        bytes.extend_from_slice(&[0x91, 0xc0]);
        let mut input = bytes.as_slice();
        assert_eq!(InodeId::decode_versioned(&mut input), Ok(inode));
        assert!(input.is_empty());

        let mut one_field = bytes[..23].to_vec();
        one_field[0] = 0x91;
        let mut input = one_field.as_slice();
        assert!(InodeId::decode_versioned(&mut input).is_err());
    }

    // Contract from the lower+recomposition call sequence in 0x105cdf228.
    // A change to ASCII-only folding would miss this filesystem collision.
    #[test]
    fn unicode_equivalent_sibling_conflicts_but_rename_source_is_exempt() {
        assert_eq!(folded_file_name("Å"), folded_file_name("A\u{30a}"));
        // Compatibility decomposition is disabled in 0x105dac944, so the
        // fullwidth spelling must remain distinct from ASCII after lowercase.
        assert_ne!(folded_file_name("Ａ"), folded_file_name("a"));
        assert_eq!(
            conflicting_sibling_path("Å", [("dir/A\u{30a}", "A\u{30a}")], None),
            Some("dir/A\u{30a}")
        );
        assert_eq!(
            conflicting_sibling_path("Å", [("dir/A\u{30a}", "A\u{30a}")], Some("dir/A\u{30a}")),
            None
        );
        assert_eq!(
            conflicting_sibling_path("Å", [("other/A\u{30a}", "A\u{30a}")], Some("dir/A\u{30a}")),
            Some("other/A\u{30a}")
        );
        assert_eq!(conflicting_sibling_path("Å", [("dir/Å", "Å")], None), None);
    }

    #[test]
    fn clean_endings_reject_mixed_or_binary_content() {
        use CleanTextEndings::{Binary, CrLf, Lf};
        assert_eq!(classify_clean_text_endings(b""), Lf);
        assert_eq!(classify_clean_text_endings(b"a\nb\n"), Lf);
        assert_eq!(classify_clean_text_endings(b"a\r\nb\r\n"), CrLf);
        assert_eq!(classify_clean_text_endings(b"a\nb\r\n"), Binary);
        assert_eq!(classify_clean_text_endings(b"a\r\nb\n"), Binary);
        assert_eq!(classify_clean_text_endings(b"a\r"), Binary);
        assert_eq!(classify_clean_text_endings(b"a\0b"), Binary);
        assert_eq!(classify_clean_text_endings(b"\xff"), Binary);
    }
}
