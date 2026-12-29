# DeltaDB design reconstruction

Objective: recover DeltaDB's actual design in evidence-backed Rust code, through
full recovery or a complete mechanistic reconstruction of the core. Function
counts, compiling peripheral helpers, and architectural prose do not establish
that objective. The goal remains active.

The previous investigation turn made progress: it produced native inventories,
SQL, original-address assembly and pseudocode. It did not prove the core design.
This phase follows algorithms and state transitions rather than collecting more
uninterpreted function bodies.

## Completion requirements

Each row needs a mechanistic account, original-address evidence for its material
claims, and explicit treatment of failure and concurrency boundaries. A name,
table column, plausible diagram, or successful decompiler exit is insufficient.

| ID | Required understanding | Evidence that could establish it | Current state |
| --- | --- | --- | --- |
| D1 | IDs, clocks, versions, causal order and binary schemas | Decoder/encoder and comparison bodies; byte-level examples; caller contracts | IDs, clocks/frontiers and several codecs recovered; operation schema incomplete |
| D2 | Replicated object model and text edit/merge semantics | Edit application, fragment ordering, visibility, aliases, anchor resolution and merge paths | Fragment/tombstone/projection slices recovered; full merge and object operations incomplete |
| D3 | Persistent data structures, transactions and reclamation | Allocation/COW/reference-count paths, commit/rollback ordering, SQLite pragmas and recovery | SQL transitions, registry and COW trie recovered; complete persistent collections/durability incomplete |
| D4 | Histories, DAGs, timelines, fork/rewind and replay | Parent validation, ancestry, versions, timeline selection and reconstruction paths | Reachability, reset and epoch common ancestor recovered; insertion/epoch mutation incomplete |
| D5 | Checkpoints, snapshot evolution, archive and retention | State transitions, publication and pin rules, replay and pruning conditions | Frame/CAS/scheduling guards recovered; full snapshot application and archive deletion incomplete |
| D6 | Replication protocol and convergence behavior | Message schemas, send/receive transitions, generations, sequence/ack/reset handling and duplicate/missing cases | Cursor, outgoing queue and partial codecs recovered; full pack/ack transaction incomplete |
| D7 | File-tree and filesystem integration | Stable identities, rename/delete/symlink conflicts, checkout scanner/apply paths and EOL/Git conversion | Identity/ownership/NFC/EOL slices recovered; move/cycle repair and disk integration incomplete |
| D8 | Concurrency and end-to-end data flow | Local edit through durable commit/send/remote apply, load/restart/fork/rewind traces and ownership boundaries | Local schema stamp and queued commit traced; complete async/restart flows incomplete |
| D9 | Verification and design invariants | Independent executable/byte-level checks appropriate to each claim; unresolved cases recorded | Original-code leaf oracles and independent SQL/format checks; larger protocols incomplete |
| D10 | Reproducible recovered specification | Coherent design document, source map, evidence ledger, resolved contradictions and remaining-unknown audit | Address/byte source map and subsystem audits exist; synthesis and unknown audit ongoing |

Rust is a required deliverable for the core mechanisms. Modules must implement
observed behavior with original-address provenance, preserve unknowns instead of
inventing semantics, and be checked against independent original-code/byte-level
evidence. Passing tests of a merely compatible alternative does not satisfy this.

Subsystem analyses live under `analysis/design/`. Their reports must distinguish
observed code/bytes, derived algorithms, architectural inference, and unknowns.
The original target SHA-256 is
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.

## Working method

1. Reuse the existing symbol and pseudocode indexes; select semantic entry points.
2. Read C pseudocode and original assembly when Rust's unresolved-jump placeholders
   hide control flow. Trace important writers and consumers, not just getters.
3. Record a claim with an exact address/path, its derivation, and its verification
   boundary. Turn missing evidence into concrete next queries.
4. Reconstruct code only when its behavior is established. A toy compatible
   design is not a substitute for DeltaDB's actual design.
5. Use `kache` for Rust builds. Any new tests must enforce a meaningful independent
   contract; generated pseudocode is not a test oracle for itself.

Focused native evidence can be obtained with `tools/design_decompile.py`. It
serializes native analysis across workers to bound memory and retains raw output,
commands, hashes, errors and C/assembly renderings. Existing analysis outputs must
not be overwritten.

## Current code and evidence

Start with [the Rust module index](../recovered/deltadb-core/README.md), then
follow each module's report under [analysis/design](../analysis/design/).
[source-map.json](source-map.json) binds original address annotations to exact
function-byte hashes or bounded data-address witnesses, plus retained native
assembly and generated pseudocode. It does not certify semantic equivalence.

[The original-code oracle report](../analysis/design/oracle/REPORT.md) records
which unmodified native instructions were actually executed, their ABI and
path restrictions, input/output receipts and Rust comparisons.
[The independent audit](../analysis/design/audit/REPORT.md) records concrete
errors found, corrections and remaining proof obligations. Passing Rust tests
do not close an unresolved native caller, I/O or transaction boundary.

The data-systems skill's strict seven-row trade-off diagnostic currently scores
0/10 for **documented author intent**: the executable does not establish why
these choices were made, the original requirements, hot-partition handling,
intentional isolation/replication guarantees, retry tuning or production failover
testing. This is not a quality score for DeltaDB. Reaching 10/10 on that rubric
would require author decision records and operational evidence; the recovery
requirements above instead assess demonstrable mechanisms and behavior.
