// Generated literal metadata from register_all_types at 0x1062e52c8.
// These are registration attempts, not the populated runtime registry.
// Reproduce with tools/recover_registry.py; field/store witnesses are in
// analysis/design/schema/registration-candidates.json.
use super::NodeTypeDescriptor;

pub const REGISTRATION_ATTEMPTS: &[NodeTypeDescriptor] = &[
    // Native append store 1062e53ac.
    NodeTypeDescriptor {
        persisted_name: "BTreeNodeParents.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x86567930e772c765, 0x183cf5b366d3a754],
        decoded_bytes: 1312,
    },
    // Native append store 1062e54b0.
    NodeTypeDescriptor {
        persisted_name: "Rope.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::chunk::RopeChunk, deltadb::storage::StorageAllocator>",
        native_type_key: [0x24192e9db97bbd70, 0xd9b07c72aa255fd2],
        decoded_bytes: 6048,
    },
    // Native append store 1062e55b4.
    NodeTypeDescriptor {
        persisted_name: "Rope.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e56b8.
    NodeTypeDescriptor {
        persisted_name: "Rope.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e57cc.
    NodeTypeDescriptor {
        persisted_name: "Rope.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e58e0.
    NodeTypeDescriptor {
        persisted_name: "Blob",
        rust_name: "bytes::bytes::Bytes",
        native_type_key: [0xc0e86a1d441e1834, 0x6f0b3cf9eb1cca6c],
        decoded_bytes: 32,
    },
    // Native append store 1062e59f4.
    NodeTypeDescriptor {
        persisted_name: "Fragment.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::fragment_index::Fragment<deltadb::delta::LocalDeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xd0809b4ae54edbc4, 0x9fac3f42f9d2372d],
        decoded_bytes: 4128,
    },
    // Native append store 1062e5ae8.
    NodeTypeDescriptor {
        persisted_name: "Fragment.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e5bfc.
    NodeTypeDescriptor {
        persisted_name: "Fragment.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x5d7d64ff9678b395, 0x7161e2373a95702c],
        decoded_bytes: 304,
    },
    // Native append store 1062e5d10.
    NodeTypeDescriptor {
        persisted_name: "Fragment.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xbb5087793da0a09e, 0xd8198bb796af2714],
        decoded_bytes: 4128,
    },
    // Native append store 1062e5e24.
    NodeTypeDescriptor {
        persisted_name: "FragmentId.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::fragment_index::FragmentId<deltadb::delta::LocalDeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xcf1e43866da0b305, 0xc84e6bbdf1d12d4e],
        decoded_bytes: 3616,
    },
    // Native append store 1062e5f28.
    NodeTypeDescriptor {
        persisted_name: "FragmentId.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e601c.
    NodeTypeDescriptor {
        persisted_name: "FragmentId.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e6120.
    NodeTypeDescriptor {
        persisted_name: "FragmentId.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e6234.
    NodeTypeDescriptor {
        persisted_name: "FragmentAlias.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::fragment_index::FragmentAlias<deltadb::delta::LocalDeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xb08bb94bf0a194af, 0xc58b785a10a168d8],
        decoded_bytes: 9760,
    },
    // Native append store 1062e6338.
    NodeTypeDescriptor {
        persisted_name: "FragmentAlias.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e642c.
    NodeTypeDescriptor {
        persisted_name: "FragmentAlias.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e6530.
    NodeTypeDescriptor {
        persisted_name: "FragmentAlias.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e6644.
    NodeTypeDescriptor {
        persisted_name: "DistinctMergeInsertionId.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::text::InsertionId<deltadb::delta::LocalDeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x890151aae0fcbafd, 0x3e0032e8ea291304],
        decoded_bytes: 3104,
    },
    // Native append store 1062e6738.
    NodeTypeDescriptor {
        persisted_name: "DistinctMergeInsertionId.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e684c.
    NodeTypeDescriptor {
        persisted_name: "DistinctMergeInsertionId.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::text::InsertionId<deltadb::delta::LocalDeltaId>, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x4c91ca0c35c5f72c, 0x1921310f7e153147],
        decoded_bytes: 280,
    },
    // Native append store 1062e6960.
    NodeTypeDescriptor {
        persisted_name: "DistinctMergeInsertionId.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::text::InsertionId<deltadb::delta::LocalDeltaId>, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xf1eab5a06496842b, 0x8361978a2deefa5d],
        decoded_bytes: 3616,
    },
    // Native append store 1062e6a74.
    NodeTypeDescriptor {
        persisted_name: "BufferFragment.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::fragment_index::Fragment<deltadb::delta::DeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x9cc3650950a3db2a, 0x553a73a35dc500cd],
        decoded_bytes: 3872,
    },
    // Native append store 1062e6b68.
    NodeTypeDescriptor {
        persisted_name: "BufferFragment.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e6c7c.
    NodeTypeDescriptor {
        persisted_name: "BufferFragment.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0xdf63f85a936be31c, 0x74015a942608e975],
        decoded_bytes: 280,
    },
    // Native append store 1062e6d90.
    NodeTypeDescriptor {
        persisted_name: "BufferFragment.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x312d8a1e889125b4, 0xfbecf55a316f2320],
        decoded_bytes: 3616,
    },
    // Native append store 1062e6ea4.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentId.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::fragment_index::FragmentId<deltadb::delta::DeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3b6582229b59e53f, 0x4bcef9b637665a89],
        decoded_bytes: 3104,
    },
    // Native append store 1062e6fa8.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentId.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e709c.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentId.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e71a0.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentId.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e72b4.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentAlias.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::fragment_index::FragmentAlias<deltadb::delta::DeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x1545f1ea52327eea, 0x45ad03c076280f22],
        decoded_bytes: 8480,
    },
    // Native append store 1062e73b8.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentAlias.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e74ac.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentAlias.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e75b0.
    NodeTypeDescriptor {
        persisted_name: "BufferFragmentAlias.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e76c4.
    NodeTypeDescriptor {
        persisted_name: "BufferDistinctMergeInsertionId.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::text::InsertionId<deltadb::delta::DeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3780227f222c4032, 0xe65650dfd7a2ef14],
        decoded_bytes: 2592,
    },
    // Native append store 1062e77b8.
    NodeTypeDescriptor {
        persisted_name: "BufferDistinctMergeInsertionId.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e78cc.
    NodeTypeDescriptor {
        persisted_name: "BufferDistinctMergeInsertionId.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::text::InsertionId<deltadb::delta::DeltaId>, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0xe830d69687090ee1, 0xdfd9a1dc817bbe35],
        decoded_bytes: 280,
    },
    // Native append store 1062e79e0.
    NodeTypeDescriptor {
        persisted_name: "BufferDistinctMergeInsertionId.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::text::InsertionId<deltadb::delta::DeltaId>, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc59ce989be8e0bd6, 0x8e3ce30065c3cc9e],
        decoded_bytes: 3104,
    },
    // Native append store 1062e7af4.
    NodeTypeDescriptor {
        persisted_name: "FrozenInterval.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::seal::IndexedSealedInterval<deltadb::delta::LocalDeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xea1e38a2bfbd44e1, 0xdec5f2b9d87b0365],
        decoded_bytes: 10784,
    },
    // Native append store 1062e7be8.
    NodeTypeDescriptor {
        persisted_name: "FrozenInterval.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e7cfc.
    NodeTypeDescriptor {
        persisted_name: "FrozenInterval.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::seal::SealedIntervalKey<deltadb::delta::LocalDeltaId>, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fc13fa846c3741e, 0x7ebe8fa8947363c0],
        decoded_bytes: 496,
    },
    // Native append store 1062e7e10.
    NodeTypeDescriptor {
        persisted_name: "FrozenInterval.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::seal::SealedIntervalKey<deltadb::delta::LocalDeltaId>, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x9d379faec23812f3, 0x1c1367fd1ae28e73],
        decoded_bytes: 7200,
    },
    // Native append store 1062e7f24.
    NodeTypeDescriptor {
        persisted_name: "BufferFrozenInterval.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::seal::IndexedSealedInterval<deltadb::delta::DeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x5ec842a80fe87a47, 0xd557644109135e9c],
        decoded_bytes: 9760,
    },
    // Native append store 1062e8018.
    NodeTypeDescriptor {
        persisted_name: "BufferFrozenInterval.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e812c.
    NodeTypeDescriptor {
        persisted_name: "BufferFrozenInterval.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::seal::SealedIntervalKey<deltadb::delta::DeltaId>, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0xbd5af7a6af215595, 0xcf9a7fd2d21b8a2d],
        decoded_bytes: 464,
    },
    // Native append store 1062e8240.
    NodeTypeDescriptor {
        persisted_name: "BufferFrozenInterval.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::seal::SealedIntervalKey<deltadb::delta::DeltaId>, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x9d639ad21be49572, 0xbc7d97db79f79bdd],
        decoded_bytes: 6688,
    },
    // Native append store 1062e8354.
    NodeTypeDescriptor {
        persisted_name: "HistoryDeltas.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::history::HistoryDeltaBatch, deltadb::storage::StorageAllocator>",
        native_type_key: [0xa6d4e85492f40437, 0xe7427d7f43bb485f],
        decoded_bytes: 4128,
    },
    // Native append store 1062e8458.
    NodeTypeDescriptor {
        persisted_name: "HistoryDeltas.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e854c.
    NodeTypeDescriptor {
        persisted_name: "HistoryDeltas.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e8650.
    NodeTypeDescriptor {
        persisted_name: "HistoryDeltas.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e8764.
    NodeTypeDescriptor {
        persisted_name: "HistoryDagNodes.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::history::dag::HistoryDagNode, deltadb::storage::StorageAllocator>",
        native_type_key: [0x9a5473ea1d361d54, 0xf0e5351e521b1043],
        decoded_bytes: 4640,
    },
    // Native append store 1062e8868.
    NodeTypeDescriptor {
        persisted_name: "HistoryDagNodes.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e895c.
    NodeTypeDescriptor {
        persisted_name: "HistoryDagNodes.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e8a60.
    NodeTypeDescriptor {
        persisted_name: "HistoryDagNodes.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e8b74.
    NodeTypeDescriptor {
        persisted_name: "HistoryEpochVersions.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::history::dag::EpochVersion, deltadb::storage::StorageAllocator>",
        native_type_key: [0xd55348f2c66caced, 0x776aaf95931420af],
        decoded_bytes: 2080,
    },
    // Native append store 1062e8c78.
    NodeTypeDescriptor {
        persisted_name: "HistoryEpochVersions.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e8d6c.
    NodeTypeDescriptor {
        persisted_name: "HistoryEpochVersions.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e8e70.
    NodeTypeDescriptor {
        persisted_name: "HistoryEpochVersions.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e8f84.
    NodeTypeDescriptor {
        persisted_name: "HistoryUnsettledDominators.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::history::UnsettledDominator, deltadb::storage::StorageAllocator>",
        native_type_key: [0x75c1b79be2adc935, 0x550591cfa9ec078b],
        decoded_bytes: 2080,
    },
    // Native append store 1062e9088.
    NodeTypeDescriptor {
        persisted_name: "HistoryUnsettledDominators.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e917c.
    NodeTypeDescriptor {
        persisted_name: "HistoryUnsettledDominators.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062e9280.
    NodeTypeDescriptor {
        persisted_name: "HistoryUnsettledDominators.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062e9384.
    NodeTypeDescriptor {
        persisted_name: "Timelines.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::delta::TimelineId, core::option::Option<deltadb::history::dag::StoredTimeline>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8ab34e85debaf76, 0x65f84d303ba18254],
        decoded_bytes: 592,
    },
    // Native append store 1062e9488.
    NodeTypeDescriptor {
        persisted_name: "HistoryCheckpointBoundaries.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::delta::TimelineId, deltadb::history::HistoryVersion, deltadb::storage::StorageAllocator>",
        native_type_key: [0x149c777baa112345, 0x303a48f9b7500ed6],
        decoded_bytes: 336,
    },
    // Native append store 1062e958c.
    NodeTypeDescriptor {
        persisted_name: "HistorySnapshots.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::HistoryVersion, deltadb::history::HistorySnapshot<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x390c8e33cf9ccb83, 0x7b7a6f49b76f82d6],
        decoded_bytes: 528,
    },
    // Native append store 1062e9690.
    NodeTypeDescriptor {
        persisted_name: "CheckpointHistorySnapshots.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::HistoryVersion, deltadb::history::HistorySnapshot<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile, deltadb::history_checkpoint::CheckpointScratchBuffer>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xe172f9cb590ea19, 0xc80eb884d9b91228],
        decoded_bytes: 528,
    },
    // Native append store 1062e9794.
    NodeTypeDescriptor {
        persisted_name: "CheckpointParentSnapshots.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<u64, deltadb::history::HistorySnapshot<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile, deltadb::history_checkpoint::CheckpointScratchBuffer>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc8217722ba2a2be3, 0x5d53fead8964452c],
        decoded_bytes: 400,
    },
    // Native append store 1062e9898.
    NodeTypeDescriptor {
        persisted_name: "Registers.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::RegisterId, deltadb::history::RegisterEntry, deltadb::storage::StorageAllocator>",
        native_type_key: [0xbf4fd92d8b950748, 0x7216fa406d0b31e4],
        decoded_bytes: 432,
    },
    // Native append store 1062e999c.
    NodeTypeDescriptor {
        persisted_name: "ScratchBuffers.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::ScratchBufferId, deltadb::text::Text<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xbcfdce6129840254, 0x65704043bf438613],
        decoded_bytes: 1456,
    },
    // Native append store 1062e9aa0.
    NodeTypeDescriptor {
        persisted_name: "CheckpointScratchBuffers.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::ScratchBufferId, deltadb::history_checkpoint::CheckpointScratchBuffer, deltadb::storage::StorageAllocator>",
        native_type_key: [0x1b48fbf25843153c, 0x7f10edd3b9e9edf6],
        decoded_bytes: 3504,
    },
    // Native append store 1062e9ba4.
    NodeTypeDescriptor {
        persisted_name: "Worktrees.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::WorktreeId, deltadb::history::WorktreeSnapshot<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x713304d3d491a998, 0x9c0230c579b99b17],
        decoded_bytes: 2128,
    },
    // Native append store 1062e9ca8.
    NodeTypeDescriptor {
        persisted_name: "CheckpointWorktrees.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::WorktreeId, deltadb::history::WorktreeSnapshot<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x85de21f27b6ceaaa, 0xa8983a8fc91f5940],
        decoded_bytes: 2128,
    },
    // Native append store 1062e9dac.
    NodeTypeDescriptor {
        persisted_name: "WorktreeEntries.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::file_tree_state::FileTreeEntry<deltadb::delta::DeltaId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x628c021fe3cfd245, 0x44d0b942c99db565],
        decoded_bytes: 4640,
    },
    // Native append store 1062e9e90.
    NodeTypeDescriptor {
        persisted_name: "WorktreeEntries.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062e9f94.
    NodeTypeDescriptor {
        persisted_name: "WorktreeEntries.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x88576ddbccef2d7f, 0xbe3fe9904d72a608],
        decoded_bytes: 280,
    },
    // Native append store 1062ea0a4.
    NodeTypeDescriptor {
        persisted_name: "WorktreeEntries.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x398df8004eb7836c, 0xb45bc6a4925d88f],
        decoded_bytes: 3104,
    },
    // Native append store 1062ea1bc.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodes.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::file_tree_state::Inode<deltadb::history::DurableWorktreeFile>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xe8b1596f192628fb, 0x54e63e2dc844651a],
        decoded_bytes: 36384,
    },
    // Native append store 1062ea2b4.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodes.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ea3ac.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodes.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x88576ddbccef2d7f, 0xbe3fe9904d72a608],
        decoded_bytes: 280,
    },
    // Native append store 1062ea4a4.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodes.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x398df8004eb7836c, 0xb45bc6a4925d88f],
        decoded_bytes: 3104,
    },
    // Native append store 1062ea5bc.
    NodeTypeDescriptor {
        persisted_name: "CheckpointWorktreeInodes.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::file_tree_state::Inode<deltadb::history_checkpoint::CheckpointWorktreeFile>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xd17e4f639acade32, 0xc9ceed0c34d5520f],
        decoded_bytes: 37152,
    },
    // Native append store 1062ea6b4.
    NodeTypeDescriptor {
        persisted_name: "CheckpointWorktreeInodes.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ea7ac.
    NodeTypeDescriptor {
        persisted_name: "CheckpointWorktreeInodes.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x88576ddbccef2d7f, 0xbe3fe9904d72a608],
        decoded_bytes: 280,
    },
    // Native append store 1062ea8a4.
    NodeTypeDescriptor {
        persisted_name: "CheckpointWorktreeInodes.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x398df8004eb7836c, 0xb45bc6a4925d88f],
        decoded_bytes: 3104,
    },
    // Native append store 1062ea9bc.
    NodeTypeDescriptor {
        persisted_name: "WorktreeChildren.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::file_tree_state::ChildEdge, deltadb::storage::StorageAllocator>",
        native_type_key: [0xd2453ed27ba159aa, 0xa2e6d73952e68ace],
        decoded_bytes: 5152,
    },
    // Native append store 1062eaab4.
    NodeTypeDescriptor {
        persisted_name: "WorktreeChildren.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062eabcc.
    NodeTypeDescriptor {
        persisted_name: "WorktreeChildren.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(deltadb::file_tree_state::InodeId, deltadb::file_tree_state::InodeId), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0xb01799da220ec5bc, 0xfa8bf9a48b9c5c0a],
        decoded_bytes: 400,
    },
    // Native append store 1062eace4.
    NodeTypeDescriptor {
        persisted_name: "WorktreeChildren.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(deltadb::file_tree_state::InodeId, deltadb::file_tree_state::InodeId), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x80cbcfa8ee726c2a, 0x48f534f19028f105],
        decoded_bytes: 5664,
    },
    // Native append store 1062eadfc.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodesWithPendingCycleBreaks.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::file_tree_state::InodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x9c5a08ee62307ab0, 0xc0b1588e29e8c616],
        decoded_bytes: 2592,
    },
    // Native append store 1062eaef4.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodesWithPendingCycleBreaks.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062eb00c.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodesWithPendingCycleBreaks.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x88576ddbccef2d7f, 0xbe3fe9904d72a608],
        decoded_bytes: 280,
    },
    // Native append store 1062eb108.
    NodeTypeDescriptor {
        persisted_name: "WorktreeInodesWithPendingCycleBreaks.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::file_tree_state::InodeId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x398df8004eb7836c, 0xb45bc6a4925d88f],
        decoded_bytes: 3104,
    },
    // Native append store 1062eb22c.
    NodeTypeDescriptor {
        persisted_name: "WorktreeFiles.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::file_tree_state::InodeId, deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3d6995149f95d889, 0x6f546235eb082f3c],
        decoded_bytes: 1328,
    },
    // Native append store 1062eb340.
    NodeTypeDescriptor {
        persisted_name: "InsertionExtentEntries.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::worktree_text::InsertionExtentEntry, deltadb::storage::StorageAllocator>",
        native_type_key: [0xccb34cdc9ecbcc3b, 0x7ea46e8cf5a86bda],
        decoded_bytes: 2592,
    },
    // Native append store 1062eb454.
    NodeTypeDescriptor {
        persisted_name: "InsertionExtentEntries.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062eb548.
    NodeTypeDescriptor {
        persisted_name: "InsertionExtentEntries.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062eb63c.
    NodeTypeDescriptor {
        persisted_name: "InsertionExtentEntries.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062eb750.
    NodeTypeDescriptor {
        persisted_name: "MergeInsertionEntries.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::worktree_text::MergeInsertionEntry, deltadb::storage::StorageAllocator>",
        native_type_key: [0xab693c9d574a66c6, 0x21912c96c1d6a846],
        decoded_bytes: 3872,
    },
    // Native append store 1062eb864.
    NodeTypeDescriptor {
        persisted_name: "MergeInsertionEntries.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062eb958.
    NodeTypeDescriptor {
        persisted_name: "MergeInsertionEntries.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062eba4c.
    NodeTypeDescriptor {
        persisted_name: "MergeInsertionEntries.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062ebb60.
    NodeTypeDescriptor {
        persisted_name: "RetainedInsertionRuns.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::worktree_text::RetainedInsertionRunsEntry, deltadb::storage::StorageAllocator>",
        native_type_key: [0xb4a2e648399a4906, 0xc61bf87af466c187],
        decoded_bytes: 2592,
    },
    // Native append store 1062ebc54.
    NodeTypeDescriptor {
        persisted_name: "RetainedInsertionRuns.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ebd68.
    NodeTypeDescriptor {
        persisted_name: "RetainedInsertionRuns.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::delta::DeltaId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0xee9814e61bd1b79, 0x47c5be3256e4014c],
        decoded_bytes: 280,
    },
    // Native append store 1062ebe7c.
    NodeTypeDescriptor {
        persisted_name: "RetainedInsertionRuns.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::delta::DeltaId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc52a9faef6deb4e, 0x803b877d16315b48],
        decoded_bytes: 2592,
    },
    // Native append store 1062ebf90.
    NodeTypeDescriptor {
        persisted_name: "Maps.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::MapId, delta_collections::cow_hash_map::CowHashMap<bytes::bytes::Bytes, deltadb::history::MapValues, deltadb::storage::StorageAllocator>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x94c967b29716627d, 0xb75119f7b6147a8a],
        decoded_bytes: 280,
    },
    // Native append store 1062ec0a4.
    NodeTypeDescriptor {
        persisted_name: "MapInner.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<bytes::bytes::Bytes, deltadb::history::MapValues, deltadb::storage::StorageAllocator>",
        native_type_key: [0x800b95e58ce6dde6, 0xb7a5efd3272c0840],
        decoded_bytes: 464,
    },
    // Native append store 1062ec1b8.
    NodeTypeDescriptor {
        persisted_name: "CheckpointRegisterObjects.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::RegisterId, core::option::Option<deltadb::git::BlobOid>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xbd3434fa6c798826, 0x704f62276977dc20],
        decoded_bytes: 280,
    },
    // Native append store 1062ec2cc.
    NodeTypeDescriptor {
        persisted_name: "CheckpointMapObjects.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::MapId, core::option::Option<deltadb::git::BlobOid>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x55782d1f197cdac7, 0xd04f34fbb3b5f1e9],
        decoded_bytes: 280,
    },
    // Native append store 1062ec3e0.
    NodeTypeDescriptor {
        persisted_name: "CheckpointIndexedScratchBuffers.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::ScratchBufferId, (), deltadb::storage::StorageAllocator>",
        native_type_key: [0x4912d125350ecac2, 0x48aa223f420d6ae6],
        decoded_bytes: 280,
    },
    // Native append store 1062ec4f4.
    NodeTypeDescriptor {
        persisted_name: "CheckpointScratchBufferObjects.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::ScratchBufferId, core::option::Option<deltadb::history_checkpoint::CheckpointScratchBufferObjectRef>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xf72256a837aae54f, 0x9fe335e77593490c],
        decoded_bytes: 280,
    },
    // Native append store 1062ec608.
    NodeTypeDescriptor {
        persisted_name: "CheckpointIndexedWorktrees.CowHashMapNode",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::history::WorktreeId, (), deltadb::storage::StorageAllocator>",
        native_type_key: [0x69f0724bae62e744, 0x982529df3fd78b3c],
        decoded_bytes: 280,
    },
    // Native append store 1062ec71c.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDagEntry.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::repository::dag::RepositoryDagEntry, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc976c2dd1b3da1bf, 0xa3af3d4e84134e4d],
        decoded_bytes: 9760,
    },
    // Native append store 1062ec830.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDagEntry.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ec924.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDagEntry.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062eca18.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDagEntry.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062ecb2c.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDeltas.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_vec::CowVecItem<deltadb::repository::dag::RepositoryDelta>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x43053c9f60c73c0, 0x7ead848fe81ed9e9],
        decoded_bytes: 8480,
    },
    // Native append store 1062ecc40.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDeltas.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ecd34.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDeltas.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062ece28.
    NodeTypeDescriptor {
        persisted_name: "RepositoryDeltas.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062ecf3c.
    NodeTypeDescriptor {
        persisted_name: "HistoryOutgoingDeltas.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_vec::CowVecItem<deltadb::history::HistoryDeltaBatch>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x7a572e428ba96912, 0x7f286750a32dbd01],
        decoded_bytes: 3104,
    },
    // Native append store 1062ed050.
    NodeTypeDescriptor {
        persisted_name: "HistoryOutgoingDeltas.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ed144.
    NodeTypeDescriptor {
        persisted_name: "HistoryOutgoingDeltas.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062ed238.
    NodeTypeDescriptor {
        persisted_name: "HistoryOutgoingDeltas.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062ed34c.
    NodeTypeDescriptor {
        persisted_name: "HistoryCheckpoints.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_vec::CowVecItem<deltadb::history::StoredHistoryCheckpoint>, deltadb::storage::StorageAllocator>",
        native_type_key: [0x7c0d846a3ff03bca, 0x5d869487e8606d5b],
        decoded_bytes: 3616,
    },
    // Native append store 1062ed460.
    NodeTypeDescriptor {
        persisted_name: "HistoryCheckpoints.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062ed554.
    NodeTypeDescriptor {
        persisted_name: "HistoryCheckpoints.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<(), delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x3fa651190dacea53, 0xffb3cebdb06f2519],
        decoded_bytes: 280,
    },
    // Native append store 1062ed648.
    NodeTypeDescriptor {
        persisted_name: "HistoryCheckpoints.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<(), delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc11e757a992648c6, 0x3b67b038508f7f56],
        decoded_bytes: 800,
    },
    // Native append store 1062ed74c.
    NodeTypeDescriptor {
        persisted_name: "RepositorySyncStore",
        rust_name: "deltadb::repository::sync_server::RepositorySyncStore",
        native_type_key: [0x28e089d9e71b10f8, 0x3571529b763dd945],
        decoded_bytes: 152,
    },
    // Native append store 1062ed850.
    NodeTypeDescriptor {
        persisted_name: "History",
        rust_name: "deltadb::history::StoredHistory",
        native_type_key: [0x3f6220f7558ab0eb, 0x16851fe77c6cd43e],
        decoded_bytes: 1184,
    },
    // Native append store 1062ed95c.
    NodeTypeDescriptor {
        persisted_name: "CheckpointReplayHistory",
        rust_name: "deltadb::history_checkpoint::CheckpointReplayHistory",
        native_type_key: [0x948fd1287e6150c4, 0xbbbb9e949ed7daba],
        decoded_bytes: 616,
    },
    // Native append store 1062eda68.
    NodeTypeDescriptor {
        persisted_name: "HistoryDag",
        rust_name: "deltadb::history::dag::HistoryDag",
        native_type_key: [0x7916f12640f72f7, 0x643263b32e41894d],
        decoded_bytes: 240,
    },
    // Native append store 1062edb74.
    NodeTypeDescriptor {
        persisted_name: "HistorySnapshot",
        rust_name: "deltadb::history::HistorySnapshot<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>",
        native_type_key: [0xe82fba4b73e2747b, 0x5bcf3fae6687c324],
        decoded_bytes: 80,
    },
    // Native append store 1062edc78.
    NodeTypeDescriptor {
        persisted_name: "CheckpointHistorySnapshot",
        rust_name: "deltadb::history::HistorySnapshot<deltadb::storage::StorageAllocator, deltadb::history_checkpoint::CheckpointWorktreeFile, deltadb::history_checkpoint::CheckpointScratchBuffer>",
        native_type_key: [0xda4e33a7b393b302, 0x91b51f5daab287fd],
        decoded_bytes: 80,
    },
    // Native append store 1062edd7c.
    NodeTypeDescriptor {
        persisted_name: "ObservedSealId.BTreeNode",
        rust_name: "delta_collections::btree::BTreeNode<deltadb::seal::ObservedSealId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x5090e9333f152f53, 0xc67f3d9385e7153b],
        decoded_bytes: 2080,
    },
    // Native append store 1062ede70.
    NodeTypeDescriptor {
        persisted_name: "ObservedSealId.ParentMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<delta_collections::btree::BTreeNodeId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0x8c7479785b544dc8, 0xc75c007d6cc8179b],
        decoded_bytes: 280,
    },
    // Native append store 1062edf54.
    NodeTypeDescriptor {
        persisted_name: "ObservedSealId.IdMap",
        rust_name: "delta_collections::cow_hash_map::CowHashMapNode<deltadb::delta::DeltaId, delta_collections::btree::BTreeNodeId, deltadb::storage::StorageAllocator>",
        native_type_key: [0xee9814e61bd1b79, 0x47c5be3256e4014c],
        decoded_bytes: 280,
    },
    // Native append store 1062ee040.
    NodeTypeDescriptor {
        persisted_name: "ObservedSealId.ItemParents",
        rust_name: "delta_collections::btree::BTreeNode<delta_collections::cow_btree_map::CowBTreeMapEntry<deltadb::delta::DeltaId, delta_collections::btree::BTreeNodeId>, deltadb::storage::StorageAllocator>",
        native_type_key: [0xc52a9faef6deb4e, 0x803b877d16315b48],
        decoded_bytes: 2592,
    },
];
