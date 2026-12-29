# Selected native-function evidence

Kuna 1.906 decompiled eight selected `deltadb` functions from the original
arm64 executable with zero reported function failures. Its C-like pseudocode
and header are in `kuna/delta-app.c` and `kuna/delta-app.h`. `selected.asm`
contains the exact-address machine-code listing for those eight functions.
The generated whole-image assembly was 1.8 GB even with only eight functions
selected for decompilation, so it was reduced to the eight linker-bounded
instruction spans. Selection arguments and Kuna output are in
`decompile.stdout.log` and `decompile.stderr.log`; the selected addresses are
also listed in the C file's `// Function:` headers.

Pseudocode is a decompiler interpretation. Rust types, lifetimes, method
boundaries, inlining, and source-level control flow cannot be recovered exactly
from these functions. The `tracked_content_has_crlf` pseudocode contains
vectorized byte scanning and binary-content checks; it has not been translated
because a simple `contains(b"\r\n")` would misstate its behavior. The compact
link-location encode/decode functions include larger structures and validation
not yet reconstructed. They remain available as evidence, not claimed code.
