# DeltaDB persistent collection nodes

Target: `Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
The C files are Kuna 1.906 pseudocode, not recovered original source. Raw
responses, exact commands, target/tool hashes and errors live in adjacent
receipt files. Addresses are arm64 virtual addresses of this binary.

The value-level Rust translation is
[`recovered/deltadb-core/src/collections.rs`](../../../recovered/deltadb-core/src/collections.rs).
It implements a persistent hash-trie insert/lookup path and a bounded B-tree
leaf append. It does not claim a complete `delta_collections` port.

## Copy-on-write allocation boundary

| Original function | Observation | Rust translation |
| --- | --- | --- |
| `ArcNode<CowHashMapNode<DeltaId, BTreeNodeId>>::make_mut` `0x1002d193c` | [`node01/1002d193c.c`](node01/1002d193c.c): if strong count exceeds one, allocate and `Clone::clone` payload, decrement old strong and replace pointer; if strong is one but weak count exceeds one, detach allocation by copying payload; otherwise keep allocation. | `Arc::make_mut` at each writable trie node |
| `ArcNode<BTreeNode<CowBTreeMapEntry<DeltaId, BTreeNodeId>>>::make_mut` `0x1002d30a0` | [`node01/1002d30a0.c`](node01/1002d30a0.c) has the same strong/weak branches for a 0xa20-byte B-tree node payload | `Arc::make_mut` on the translated B-tree leaf |
| `CowHashMapNode::clone` `0x10090e700` | [`clone01/10090e700.c`](clone01/10090e700.c): branch-node clone increments each child Arc's strong count; leaf-node clone copies its entries | `Node::clone` recursively clones the shallow branch vector of Arcs or the leaf entries |
| `BTreeNode::clone` `0x1009139a0` | [`clone01/1009139a0.c`](clone01/1009139a0.c): copies the leaf's two 32-element array regions, or an internal node's entries and Arc child array | `PersistentBTreeLeaf` clones its item/summary vectors only when written |

The original arm64 instructions independently anchor the Arc decision:
[`arc_asm01/1002d193c.assembly.json`](arc_asm01/1002d193c.assembly.json)
has `CASA` of strong count 1 to zero at `0x1002d1960`, a weak-count load and
comparison at `0x1002d1970`–`0x1002d1978`, a call to node clone
`0x10090e700` at `0x1002d1a10`, and `LDADDL -1` to release the former
strong reference at `0x1002d1a28`. These instructions support the C's
clone/detach interpretation; they do not imply a custom lock in the Rust
value-level model.

The storage-backed allocator has a different ownership boundary. The storage
team traced `StorageNode<CowHashMapNode<...>>::make_mut` `0x1002e5980` in
[`storage/query09/1002e5980.c`](../storage/query09/1002e5980.c): a shared
node is cloned and assigned a fresh durable ID, with storage reference counts
and dirty-node state updated. `PersistentHashTrie` uses `ArcAllocator`
semantics only; no durable ID is invented here.

## Bitmap hash trie

`CowHashMap<DeltaId, BTreeNodeId, ArcAllocator>::insert` at
[`node01/105a8f36c.c`](node01/105a8f36c.c) first computes a 32-bit hash,
then calls `ArcNode::make_mut` on the root. Its branch node has a 32-bit
bitmap and a densely packed child Arc array. Each level takes five bits of
the hash; the child slot is `popcount(bitmap & (bit - 1))`. A missing bit
inserts a new leaf Arc at that dense index; an existing bit descends and
calls `make_mut` on that child. The node payload has three observed variants:
branch tag 0, four-entry inline `SmallVec` leaf tag 1, and spilled Vec leaf
tag 2. Existing keys overwrite their value in the leaf.

At 32 entries, insertion calls
[`clone01/106f610c0.c`](clone01/106f610c0.c)
`split_leaf_node`. It redistributes entries into bitmap children using the
next five-bit hash chunk. The function checks depth against seven: once all
32 hash bits are exhausted, it grows the collision leaf instead of splitting
again. These transition rules are implemented in `PersistentHashTrie` without
using `std::HashMap` or `std::BTreeMap` as its backing store. Child Arcs remain
shared after a parent clone and split only when a later edit reaches them.

The Rust API accepts the already-computed `u32` hash. That is a deliberate
value-level boundary: the native `DeltaId` insert hashes internally, and
key-specific FxHash encoding is not translated here. `get_hashed` is an
inferred lookup API over the recovered node representation; its exact native
call body is not a witness in this report. Native SmallVec inline allocation
and byte layout are likewise not reproduced by Rust Vec.

## B-tree leaf boundary

[`btree01/1008c8ebc.c`](btree01/1008c8ebc.c)
`BTreeNode::append_leaf_items` checks a 32-entry bound, appends an item to
the first fixed array and advances the second 32-entry array in parallel.
[`btree01/1008f9a94.c`](btree01/1008f9a94.c)
`BTreeCursorMut::insert` calls `ArcNode::make_mut` on reached nodes and has
a full-node branch at count 32 that allocates replacement nodes. The Rust
`PersistentBTreeLeaf` preserves the shared-snapshot append, paired-array
length, and capacity invariant. Full cursor navigation, summary derivation,
parent split/rebalance and storage allocator integration remain outside this
slice; the generic summary value is supplied by the caller. The native
`append_leaf_items` also has an optional parent-tracking argument path that
conditionally inserts into a secondary `CowHashMap<u64, BTreeNodeId>` (for
example near line 138 of its C body). That side effect is absent from this
leaf-only method, so it is not a substitute for the full native call.

## Verification and remaining limits

`cargo test --offline -p deltadb-core-recovered collections::tests` passes
three focused tests: snapshot preservation through a 33rd-item split and
replacement, collision-leaf growth after hash exhaustion, and B-tree leaf
append/capacity with a shared snapshot. The tests enforce observable persistence and
progress properties rather than copying the implementation's branch shape.
The workspace uses kache through `.cargo/config.toml`. After a concurrent
filesystem correction, the full core suite also passed all 50 tests.

The Rust model does not reproduce native allocation sizes, persistence IDs,
weak-reference exposure, item byte layouts, hash encoding, deletion, B-tree
root growth, or rebalancing. It makes no claim that this slice alone can load
or save a DeltaDB tree.
