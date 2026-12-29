//! Persistent node mechanics recovered from `delta_collections`.
//!
//! This module models the observed 32-way bitmap hash trie. The target's
//! `CowHashMap::insert` for `DeltaId -> BTreeNodeId` is at `0x105a8f36c`;
//! `split_leaf_node` is at `0x106f610c0`. The target computes a 32-bit FxHash
//! before it reaches the trie. Accepting that hash explicitly isolates the
//! verified node transition from the key-specific hash encoding.

use std::sync::Arc;

const INLINE_LEAF_CAPACITY: usize = 4;
const LEAF_SPLIT_CAPACITY: usize = 32;
const HASH_BITS_PER_LEVEL: u32 = 5;
const LAST_SPLIT_DEPTH: u32 = 7;

#[derive(Clone, Debug)]
struct Entry<K, V> {
    hash: u32,
    key: K,
    value: V,
}

/// `CowHashMapNode` has three discriminants in `0x105a8f36c`: branch (0),
/// inline `SmallVec<[HashMapEntry; 4]>` leaf (1), and spilled leaf (2). The
/// Vec used for inline entries here preserves the observed capacity decision,
/// though it does not reproduce SmallVec's native allocation layout.
#[derive(Clone, Debug)]
enum Node<K, V> {
    Branch {
        bitmap: u32,
        children: Vec<Arc<Node<K, V>>>,
    },
    InlineLeaf(Vec<Entry<K, V>>),
    SpilledLeaf(Vec<Entry<K, V>>),
}

/// An immutable-snapshot-friendly reconstruction of `CowHashMap`'s node
/// transitions. Cloning shares the root; insertion copies only nodes on its
/// branch path, as `ArcNode::make_mut` does at `0x1002d193c`. The target's
/// storage allocator has a separate node-handle implementation.
#[derive(Debug)]
pub struct PersistentHashTrie<K, V> {
    root: Arc<Node<K, V>>,
    len: usize,
}

impl<K, V> Clone for PersistentHashTrie<K, V> {
    fn clone(&self) -> Self {
        Self {
            root: Arc::clone(&self.root),
            len: self.len,
        }
    }
}

impl<K, V> Default for PersistentHashTrie<K, V> {
    fn default() -> Self {
        Self {
            root: Arc::new(Node::InlineLeaf(Vec::new())),
            len: 0,
        }
    }
}

impl<K: Eq + Clone, V: Clone> PersistentHashTrie<K, V> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn get_hashed(&self, key: &K, hash: u32) -> Option<&V> {
        let mut node = self.root.as_ref();
        let mut depth = 0;
        loop {
            match node {
                Node::Branch { bitmap, children } => {
                    let bit = branch_bit(hash, depth);
                    if bitmap & bit == 0 {
                        return None;
                    }
                    let index = (bitmap & (bit - 1)).count_ones() as usize;
                    node = children[index].as_ref();
                    depth += 1;
                }
                Node::InlineLeaf(entries) | Node::SpilledLeaf(entries) => {
                    return entries
                        .iter()
                        .find(|entry| entry.hash == hash && &entry.key == key)
                        .map(|entry| &entry.value);
                }
            }
        }
    }

    /// Insert or replace a value with the 32-bit hash already computed by the
    /// caller. The native `DeltaId` implementation at `0x105a8f36c` hashes its
    /// ID before `make_mut`; `split_leaf_node` redistributes a full 32-entry
    /// leaf using successive five-bit chunks. Once depth reaches seven it
    /// grows the collision leaf rather than splitting again.
    pub fn insert_hashed(&mut self, key: K, value: V, hash: u32) {
        let entry = Entry { hash, key, value };
        if insert_node(&mut self.root, entry, 0) {
            self.len += 1;
        }
    }
}

fn branch_bit(hash: u32, depth: u32) -> u32 {
    let shift = (depth * HASH_BITS_PER_LEVEL) & 31;
    1u32 << ((hash >> shift) & 31)
}

fn insert_node<K: Eq + Clone, V: Clone>(
    node: &mut Arc<Node<K, V>>,
    entry: Entry<K, V>,
    depth: u32,
) -> bool {
    // `ArcNode::make_mut` at 0x1002d193c clones when strong refs exceed one,
    // and also detaches a unique strong ref with outstanding weak refs. Rust's
    // `Arc::make_mut` implements the same branch semantics for this model.
    let writable = Arc::make_mut(node);
    let was_inline = matches!(writable, Node::InlineLeaf(_));
    match writable {
        Node::Branch { bitmap, children } => {
            let bit = branch_bit(entry.hash, depth);
            let index = (*bitmap & (bit - 1)).count_ones() as usize;
            if *bitmap & bit == 0 {
                *bitmap |= bit;
                children.insert(index, Arc::new(Node::InlineLeaf(vec![entry])));
                true
            } else {
                insert_node(&mut children[index], entry, depth + 1)
            }
        }
        Node::InlineLeaf(entries) | Node::SpilledLeaf(entries) => {
            if let Some(existing) = entries
                .iter_mut()
                .find(|existing| existing.key == entry.key)
            {
                existing.value = entry.value;
                return false;
            }

            if entries.len() == LEAF_SPLIT_CAPACITY && depth < LAST_SPLIT_DEPTH {
                let previous = std::mem::replace(writable, Node::InlineLeaf(Vec::new()));
                let old_entries = match previous {
                    Node::InlineLeaf(entries) | Node::SpilledLeaf(entries) => entries,
                    Node::Branch { .. } => unreachable!(),
                };
                *writable = Node::Branch {
                    bitmap: 0,
                    children: Vec::new(),
                };
                for old in old_entries {
                    insert_node(node, old, depth);
                }
                insert_node(node, entry, depth)
            } else {
                if was_inline && entries.len() == INLINE_LEAF_CAPACITY {
                    let old = std::mem::take(entries);
                    *writable = Node::SpilledLeaf(old);
                }
                match writable {
                    Node::InlineLeaf(entries) | Node::SpilledLeaf(entries) => entries.push(entry),
                    Node::Branch { .. } => unreachable!(),
                }
                true
            }
        }
    }
}

/// The leaf portion of a persistent `BTreeNode`. The observed DeltaId-keyed
/// node has parallel, fixed-capacity 32-element item and summary arrays:
/// `BTreeNode::clone` at `0x1009139a0` copies both, and
/// `append_leaf_items` at `0x1008c8ebc` advances their lengths together.
/// This is a node-level boundary; tree search and parent splitting are not
/// implied by it.
#[derive(Clone, Debug)]
struct BTreeLeafData<T, S> {
    items: Vec<T>,
    summaries: Vec<S>,
}

#[derive(Debug)]
pub struct PersistentBTreeLeaf<T, S> {
    data: Arc<BTreeLeafData<T, S>>,
}

impl<T, S> Clone for PersistentBTreeLeaf<T, S> {
    fn clone(&self) -> Self {
        Self {
            data: Arc::clone(&self.data),
        }
    }
}

impl<T, S> Default for PersistentBTreeLeaf<T, S> {
    fn default() -> Self {
        Self {
            data: Arc::new(BTreeLeafData {
                items: Vec::new(),
                summaries: Vec::new(),
            }),
        }
    }
}

impl<T: Clone, S: Clone> PersistentBTreeLeaf<T, S> {
    pub const CAPACITY: usize = 32;

    pub fn len(&self) -> usize {
        self.data.items.len()
    }

    pub fn item(&self, index: usize) -> Option<(&T, &S)> {
        Some((self.data.items.get(index)?, self.data.summaries.get(index)?))
    }

    /// Append one already-summarized item at the leaf node boundary. The
    /// original `append_leaf_items` is called by a higher-level cursor after
    /// it has arranged splitting; it rejects an overfull 32-slot ArrayVec.
    pub fn append(&mut self, item: T, summary: S) {
        let data = Arc::make_mut(&mut self.data);
        assert!(data.items.len() < Self::CAPACITY, "BTree leaf is full");
        data.items.push(item);
        data.summaries.push(summary);
    }
}

#[cfg(test)]
mod tests {
    use super::{PersistentBTreeLeaf, PersistentHashTrie};

    #[test]
    fn split_and_replace_copy_only_the_writable_snapshot_path() {
        // A 33rd item forces the native 32-entry leaf threshold; the old
        // snapshot must keep its leaf while the writer splits and replaces.
        let mut current = PersistentHashTrie::default();
        for key in 0..32u32 {
            current.insert_hashed(key, key + 100, key << 5);
        }
        let old = current.clone();
        current.insert_hashed(32, 132, 32 << 5);
        current.insert_hashed(0, 900, 0);

        assert_eq!(old.len(), 32);
        assert_eq!(old.get_hashed(&0, 0), Some(&100));
        assert_eq!(old.get_hashed(&32, 32 << 5), None);
        assert_eq!(current.len(), 33);
        assert_eq!(current.get_hashed(&0, 0), Some(&900));
        assert_eq!(current.get_hashed(&32, 32 << 5), Some(&132));
        for key in 1..32u32 {
            assert_eq!(current.get_hashed(&key, key << 5), Some(&(key + 100)));
        }
    }

    #[test]
    fn exhausted_hash_chunks_keep_collisions_in_a_growing_leaf() {
        // All keys share the same 32-bit hash. Splitting at depth seven would
        // loop forever; the native split_leaf_node instead grows that leaf.
        let mut map = PersistentHashTrie::default();
        for key in 0..40u32 {
            map.insert_hashed(key, key * 2, 0x7eb6_4451);
        }
        assert_eq!(map.len(), 40);
        for key in 0..40u32 {
            assert_eq!(map.get_hashed(&key, 0x7eb6_4451), Some(&(key * 2)));
        }
    }

    #[test]
    fn btree_leaf_append_preserves_snapshot_and_stops_at_native_capacity() {
        let mut leaf = PersistentBTreeLeaf::default();
        leaf.append(10u32, 1usize);
        let old = leaf.clone();
        leaf.append(20, 2);

        assert_eq!(old.len(), 1);
        assert_eq!(old.item(0), Some((&10, &1)));
        assert_eq!(leaf.len(), 2);
        assert_eq!(leaf.item(0), Some((&10, &1)));
        assert_eq!(leaf.item(1), Some((&20, &2)));

        for value in 2..PersistentBTreeLeaf::<u32, usize>::CAPACITY {
            leaf.append(value as u32, value);
        }
        assert_eq!(leaf.len(), 32);
        let overflow = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            leaf.append(99, 99);
        }));
        assert!(overflow.is_err());
        assert_eq!(leaf.len(), 32);
        assert_eq!(old.item(0), Some((&10, &1)));
    }
}
