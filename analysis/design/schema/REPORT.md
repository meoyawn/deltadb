# Persistence registry and stored object envelope

Target: supplied `delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
Recovered Rust: `recovered/deltadb-core/src/schema.rs` and its generated
`schema/registrations.rs`. These implement observed registration/lookup rules
and concrete ClientState/Blob storage envelopes. They do not decode the object graph.

## Observed registry mechanism

`PersistenceRegistry::type_id::<ClientState>` at `0x1062c4b08` acquires a shared
registry lock and scans 0x60-byte records. It compares the words at offsets
0x40/0x48 with `136809d435e9d531` / `6731e8c055586c05`, returning the first
matching ordinal. Absence panics. The 128-bit key is the original build's Rust
type identity, not a stable serialized ID and not this reconstruction's TypeId.

`node_type_by_name` at `0x1062f1858` scans the same records, comparing the first
string's length and bytes. `decoded_bytes` at `0x1062f1784` bounds-checks a u16
ordinal and returns record+0x50. This value is registry metadata, distinct from
the decompressed payload length stored in LZ4's prefix.

`deserialize` at `0x1062f1604` copies the selected record under the shared lock,
releases that lock, then calls the decoder at record+0x28. It adds both stored
and Rust type names to the error context. The Rust module deliberately does not
replace that decoder with an arbitrary injected function or a generic object.
Its actual typed object decoders remain a recovery obligation.

The registration closure at `0x1062e52c8` has repeated compare/skip/append blocks.
For example, `0x1062e5350..5368` compares the two type-key words and skips the
append on a match. The append at `0x1062e53ac..53f8` populates a record and
increments the vector length. Thus registration keeps the first record for a
native type key, including its persisted name. `register_node_type` expresses
this mutation in Rust, with caller-owned records instead of native globals.

| Native record offset | Observation |
| --- | --- |
| 0x00 / 0x08 | Persisted name string pointer/length |
| 0x10 / 0x18 | Full Rust type name pointer/length |
| 0x20 | Serializer function |
| 0x28 | Deserializer function |
| 0x30 | Destructor function |
| 0x38 | Schema-collector function |
| 0x40 / 0x48 | Native Rust type key |
| 0x50 | `decoded_bytes` metadata |
| 0x58 | Optional prepare-commit function; nonzero for History, HistoryDag and CheckpointReplayHistory |

The destructor/schema labels additionally use their callback symbols, not just
offset guesses. C wrappers for ClientState are retained in `query02/`.

## Literal type metadata recovered from assembly

`tools/recover_registry.py` performs bounded constant propagation over the
retained instructions, reads strings through the Mach-O section map, and saves
all field stores and supporting instruction addresses in
`registration-candidates.json`. It recovers 138 append alternatives containing
75 distinct type keys, with no unresolved field constants. The Rust literal
table preserves all alternatives; it is **not** the populated live registry.
Duplicate-type guards skip some alternatives, and prior registration outside
this closure may change the selected name and runtime ordinal. ClientState is
registered outside this closure.

Concrete families include Rope; Fragment/FragmentId/FragmentAlias with
LocalDeltaId; their Buffer-prefixed counterparts with DeltaId; merge insertion,
insertion extent and retained insertion-run trees; worktree path/inode/child
indexes; history delta/checkpoint trees; history snapshots; registers and maps;
sealed intervals; and repository DAG/delta structures. Full monomorphized type
constructors and callback addresses are in the JSON, so these associations are
backed by stored record construction rather than matching string proximity.

The shared parent/id maps have equal type keys across multiple named families.
For example Rope.ParentMap and Fragment.ParentMap describe the same concrete
Rust node type. It would be incorrect to infer a different persisted Rust type
for every human-readable registration name.

Constant propagation is analysis tooling, not a CPU emulator: it handles
immediate/register arithmetic and static loads needed by these append blocks,
invalidates unknown register writes and call-clobbered registers, and does not
execute branch conditions. Every result retains the actual store and constant
construction witnesses. The repeat registration guards and first-match rule
were checked separately in assembly.

## Concrete ClientState storage envelope

The registered serializer at `0x106343a80` appends MessagePack fixarray(1),
encodes its `HashMap<LocalRepositoryId, PersistedGitCommonDir>`, and tail-calls
the LZ4 compressor at `0x1062dbdfc`. Original instructions
`0x1062dbe6c..dbe70` write the uncompressed u32 length and move the output cursor
past four bytes. ARM64 is little endian. The decoder at `0x106343950` calls
`decompress_size_prepended`, then `ClientState::deserialize_versioned` at
`0x1061360a4`. That decoder has a zero-field/default path, accepts nil for the
map field, decodes the first field when present, and skips surplus array fields.
Only the compression envelope and one-field encoder boundary are implemented
here; map fields, default behavior and full decoder error policy are not.

The Rust envelope uses upstream `lz4_flex = 0.13.1`, the exact version observed
in the target's dependency path strings. Cargo.lock authenticates the fetched
crate. This is a reused dependency, not recovered DeltaDB source; the path hint
alone does not prove every target feature or compression heuristic. Source
references: <https://crates.io/crates/lz4_flex/0.13.1> and
<https://github.com/PSeitz/lz4_flex>.

An independent literal-block fixture checks the compound format: empty map
`80`, wrapped as `91 80`, becomes `02 00 00 00 20 91 80`. This detects wrong
MessagePack arity, missing LZ4 size prefix and wrong prefix byte order. It does
not establish compression-byte equivalence for arbitrary data or equivalence
of malformed MessagePack handling. No original-code compression oracle has
been claimed.

## Reproduce and remaining work

The registered `Blob` (`bytes::bytes::Bytes`) now has a complete value-level
stored payload codec in `schema.rs`: `encode_blob_node` / `decode_blob_node`.
The actual serializer `0x106343df4` writes a MessagePack binary length, copies
the byte payload, then calls the same size-prefixed LZ4 compressor. The decoder
`0x106343ca8` decompresses and calls `0x106136394`, which reads one binary
value and its declared bytes without checking end-of-input. Focused native
bodies are retained in `query04/` and `query05/` with pinned receipts.

Constructed literal-block fixtures test the compound format, trailing-value
acceptance, and a truncated declared binary value. These fixtures are not
claimed to be original compressor outputs. The Rust value is `Vec<u8>` rather
than the native `bytes::Bytes` allocation/Arc ABI. Error categories are exposed
without reproducing original anyhow context. Slice lengths above u32 are an
explicit unsupported native-behavior boundary.

```sh
python3 tools/recover_registry.py
cargo test --offline -p deltadb-core-recovered schema::tests
python3 tools/build_design_map.py
```

Cargo uses the workspace kache wrapper. Full C and original assembly inputs are
under `query01/`, `query02/`, `query03/`, `assembly01/`, and `assembly02/`, with
commands, binary/engine hashes and native errors retained. The 46,004-byte
registration closure exceeded a 30-second C decompilation budget; its complete
instruction list was recovered and is the basis of the literal table.

Unresolved: complete registry population across startup registrations; native
typed allocation/destruction and serializer callbacks for every object;
MessagePack schemas for persistent collections and History/Worktree snapshots;
which historical names require migration aliases; compression/error equivalence
outside the checked envelope; and original initialization/concurrency behavior
beyond the observed lock and once guards. The SQLite storage report covers how
the first registry string is persisted into node/root rows.
