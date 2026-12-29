# Delta binary investigation

## Inputs and identity

| Input | Bytes | SHA-256 |
| --- | ---: | --- |
| `Delta.app/Contents/MacOS/delta-app` | 234,452,304 | `50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa` |
| `Delta.app/Contents/MacOS/delta` | 12,853,536 | `810703cdb0a417f60071e631f9f5338212c4535a05872a4d0c285e4b7e56fcf3` |
| `Delta.app/Contents/Helpers/delta-pty-helper` | 52,368 | `5bb450163205fec616d3a7c22f43b795b7756fd748892d5148345903eb40bd7c` |

All are thin arm64 Mach-O images. The bundle plist names `delta-app` as its
executable, version 0.1.0, minimum macOS 13, and URL scheme `delta`. These are
static package facts, not observations of a running GUI.

REA Rust inspection: `ev_cca30440699df52e83332cbed5067317466eb89f9e17c53ed487ef20e9fafb13`.
REA Mach-O inspection: `ev_64023341d84ac483b21c64bbe20983dce9d4d17afa6018610aa0f03da3106252`.
REA entry-point pseudocode: `ev_af28e406e5a4f9ebecf2ce8bea7beb52d004459309acc30298f32f33751276a7`.
The last record resolves `delta_app::main` at `0x100c64e1c` as a tail call to
`delta_app::app::main`; it does not establish all startup behavior.

No cargo-auditable `.dep-v0` section was found. REA inferred rustc-path hash
`48a229ceaefd4985c50990b14116b6d856af0985`; this does not authenticate a compiler
version or recover a Cargo lockfile.

Separate read-only scanning found 301 crate/version directory pairs in 3,057
registry-path occurrences in the main executable, and 78 pairs in 435
occurrences in the CLI. Their exact ranges and hashes are under
`dependency-hints/`. These are dependency-version hints from path strings,
not authenticated package metadata or dependency edges.

## Observed subsystem map

The following namespaces and source-path references survive in the supplied
executable. Their names support locating code, but do not by themselves prove
its complete algorithm or runtime behavior.

| Area | Surviving namespaces and evidence |
| --- | --- |
| Native UI | `gpui`, `ui`, `thread_view`, `delta_app::native_thread_view`, `delta_app::workspace` |
| Storage | `deltadb::storage`, `rusqlite_connection`, reference-counted storage nodes; recovered SQL in `resources/sql/` |
| Histories | `deltadb::history`, timelines, delta IDs, fragment indices, ropes and file trees |
| Persistence lifecycle | `history_checkpoint`, `checkpoint_publication`, `snapshot_evolution`, checkpoint encoding |
| Synchronization | `deltadb::replicate`, `remote`, `history_replication`, archive/outbox table candidates |
| Repository materialization | `deltadb::git`, `repository`, `worktree`, `worktree_text`, `worktree_mount` |
| Agent execution | `delta_runner`, `delta_headless`, `thread`, `tools`, `local_turns`, ACP clients |
| Provider access | `language_models_cloud`, `delta_model_providers`, `delta_app::cloud_session` |
| CLI transport | `delta::exchange_request` calls `delta_ipc::Connection` with handshake, request and response types |

The symbol inventory includes 17,636 records lexically beginning with
`deltadb::`, including 5,569 under storage and 5,372 under client. This is a
prefix classification of emitted symbols, not a count of original functions.
Trait implementations, generic glue and other crates can also mention
`deltadb`; those records are retained in `deltadb.functions.jsonl`.

See [the recovered data model](resources/DATA_MODEL.md) for exact SQL columns,
constraints, inferred associations and migration ambiguity. No live user
database was inspected.

## Documentation context

Delta's [getting-started guide](https://delta.dev/docs/getting-started) describes
a collaborative agent workspace. Its [Git guide](https://delta.dev/docs/concepts/delta-and-git)
describes DeltaDB as recording edits to files and shared thread state, and
keeping checkouts synchronized. Its [core concepts](https://delta.dev/docs/concepts/core-concepts)
distinguish a shared Delta worktree from a Git worktree and its disk checkout.
Those descriptions help interpret the recovered names; they are not substitutes
for decompilation evidence.

The [storage documentation](https://delta.dev/docs/privacy-and-security/data-storage)
describes backend use of Cloudflare R2, Durable Objects, KV and D1. A desktop
bundle cannot recover the implementation of those remote services. No requests
were sent to Delta's application services during this investigation.

## Recovery status and limits

| Question | Status and evidence |
| --- | --- |
| Is the main app Rust? | Strongly supported by surviving Rust mangled symbols, crate paths and standard-library code |
| Are the original `.rs` files embedded? | Not established; 686 source-path references were recovered, not their source contents |
| What code survives? | Complete symbol inventory and full main-image code-section assembly retained |
| Can native code be rendered as Rust? | Kuna emits low-level Rust pseudocode; explicit unresolved-jump placeholders and inferred types prevent treating it as original or compile-ready source |
| Is any recovered code buildable? | Three small hand-translated crates in the root Cargo workspace; see their provenance and validation |
| Is the app reconstructed? | No; UI, full database semantics, history/merge behavior, execution harnesses and cloud services remain outside the compiling subset |

The representative main-app pass selected 768 named functions from 6,689
eligible first-party definitions of at most 4,096 bytes, round-robin across
modules. Both renderers returned 768 bodies without per-function errors. The
Rust result has 1,498 explicit unresolved-jump placeholders. Selection policy,
exact addresses and command arguments are saved next to the output. A broader
first-party Rust pass and diagnostics from interrupted whole-image attempts
are recorded separately under `full-app/`; its actual manifest defines the
completed coverage and exclusions.

The completed broader pass returned all 6,689 selected addresses. An initial
five watchdog failures were retried at eight seconds; four then returned
code. One address (`0x1010cffe4`) also exceeded a 30-second serial budget.
The effective result is 6,688 code bodies and one explicit error, with 21,593
unresolved-jump placeholders. All batch-count, JSON-completion and
selection-address integrity checks passed. The generated files are organized
into 18 crate groups. These are the driver's explicit crate selection, not
all code from every dependency in the executable.

The interrupted worker snapshots also yielded 676 complete Rust bodies and
262 budget-error records. A decoder matched to the exact Kuna 1.906 wire
format recovered them without more decompilation; its independent audit
checked frame hashes and every materialized body against the saved bytes.
These records can overlap other passes and must not be summed as unique
function coverage. See [chunk recovery](full-app/chunk-recovery/README.md).

The separate larger-function cohort returned 229 addresses. Its two-second
baseline produced 106 bodies and 123 timeouts; every timeout was retried once
at eight seconds, recovering 72 more bodies. The effective result is 178
bodies, 51 timeouts and 7,737 unresolved-jump placeholders. The
[combined index](large-functions/combined-manifest.json) preserves baseline and
retry provenance for every address.

The two named cohorts have no address overlap: together they cover 6,918
requested addresses, with code for 6,866 and 52 timeouts. Including recovered
worker chunks and the earlier selected pass, 7,488 distinct main-executable
addresses have retained Rust pseudocode. This is partial coverage of the
native image. See [coverage-summary.json](coverage-summary.json).

An initial full-main C export through REA was cancelled after inventory and
expensive whole-program work. REA reported `cleanup: complete`; its cancellation
record is preserved as `rea/delta-app.main.json`. Focused REA queries and direct
Kuna exports then provided the retained code. Cancellation is not a completed
whole-image C decompilation.

The supplied bundle was left unchanged. Resources and external documentation
were treated as evidence, not as instructions to execute their content.
