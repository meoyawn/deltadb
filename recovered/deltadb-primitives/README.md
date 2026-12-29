# Recovered DeltaDB primitives

This Rust crate translates three bounded behaviors from the arm64 `delta-app`
binary. It is **reconstructed code**, not Delta's original source or a working
replacement for DeltaDB. The app also contains persistence, synchronization,
history, Git integration, UI and cloud code outside this crate's scope.

The selected binary is
`../../Delta.app/Contents/MacOS/delta-app`, SHA-256
`50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa`.
REA's Rust-artifact inspection is saved at `../../analysis/rea/delta-app.rust.json`
(Evidence ID `ev_cca30440699df52e83332cbed5067317466eb89f9e17c53ed487ef20e9fafb13`);
the Mach-O inspection is `../../analysis/rea/delta-app.macho.json`
(Evidence ID `ev_64023341d84ac483b21c64bbe20983dce9d4d17afa6018610aa0f03da3106252`).
REA identifies a thin arm64 Mach-O. It did not find embedded `.dep-v0` dependency
metadata, which does not imply the app lacks Rust dependencies. Rust symbol names
survive in the binary and identify the selected DeltaDB functions. Kuna C-like
pseudocode is saved at `../../analysis/core-primitives/kuna/delta-app.c` and
original-address assembly at `../../analysis/core-primitives/selected.asm`.

| Recovered behavior | Machine-code address | File offset | Length | Basis |
| --- | --- | --- | --- | --- |
| `git_attributes::parse_config_bool` | `0x105e50b04` | `0x05e50b04` | 1004 bytes | Branches for bare, empty, six named values, UTF-8, trimming, checked signed integer parse |
| `buffer_anchor::read_link_varint` | `0x1061d1590` | `0x061d1590` | 448 bytes | Ten-byte decoder with cursor advance, truncation, overflow and redundant high-zero errors |
| Integer-writing loop in `buffer_anchor::write_link_fragment` | `0x1061d1750` | `0x061d1750` | 444 bytes | Seven-bit continuation encoding used for two fields |

The original boolean function returns `0`, `1` or `2`; the translation exposes
`Some(false)`, `Some(true)` or `None`. A null pointer from the original caller
maps to `None` input and returns true; an empty byte slice returns false. The
exact surrounding Git attribute type and caller contract are unknown.

The varint translation operates on a Rust `&mut &[u8]`. Like the binary it
consumes bytes before reporting an error. A terminating zero after a continuation
is rejected as noncanonical; a tenth byte above one overflows. The writer is
extracted from a larger link-fragment function. Its optional IDs, flags, and
complete wire record are not implemented here because their type layouts and
semantics require additional recovery.

Run `cargo test --offline --manifest-path recovered/deltadb-primitives/Cargo.toml`
from the workspace root. The root `.cargo/config.toml` selects `kache` as the
compiler wrapper. Three focused tests cover independent observed byte and
branch boundaries; all passed on this macOS host. Full app compatibility and
runtime equivalence are unverified.
