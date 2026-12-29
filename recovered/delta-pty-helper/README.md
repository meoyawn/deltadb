# Delta PTY helper, reconstructed in Rust

This crate is a hand translation of the packaged arm64 helper, not recovered
original source. It covers the helper at
`../../Delta.app/Contents/Helpers/delta-pty-helper`; it does not implement the
224 MB Delta application or its separate command-line executable. The source
binary's SHA-256 is
`5bb450163205fec616d3a7c22f43b795b7756fd748892d5148345903eb40bd7c`.
Its small named C-style functions and C library imports make a C origin more
likely than Rust for this particular helper. Source language cannot be proven
from those symbols alone.

## Observed interface

The helper expects an already-open Unix socket at descriptor 3 and at least
five arguments after `argv[0]`: PTY rows, columns, pixel width, pixel height,
then a command and optional command arguments. It marks descriptor 3
close-on-exec, parses the four dimensions with `strtoul` as complete decimal
strings in the range `0..=65535`, opens a PTY, becomes a session leader, and
sets the slave as its controlling terminal. The dimensions are passed to
`openpty` as `winsize { ws_row, ws_col, ws_xpixel, ws_ypixel }`.

It sends a 16-byte little-endian `YTPD` frame over descriptor 3. Version is
`1`. Frame kind `1` means a PTY was created; this frame carries the master
descriptor in a `SCM_RIGHTS` control message. Frame kind `2` reports an error:
the last eight bytes are a stage number and `errno`. It exits `127` on failure.
After sending the master, it duplicates the slave to standard input, output,
and error, then calls `execvp` on the supplied command. On a successful exec,
the command determines the process exit status.

| Failure stage | Operation |
| --- | --- |
| 1 | Missing or invalid arguments (`EINVAL`) |
| 2 | `fcntl` on descriptor 3 |
| 3 | `openpty` |
| 4 | `setsid` |
| 5 | `ioctl(TIOCSCTTY)` |
| 6, 7, 8 | `dup2` to standard input, output, error respectively |
| 9 | `execvp` |

The following observations anchor the translation in the original assembly
saved under `../../analysis/raw/`. REA's Kuna decompilation in
`../../analysis/decompiled/delta-pty-helper/delta-pty-helper.c` independently
corroborates the four function paths, but it is generated C-like pseudocode,
not the application's original source:

| Original address | Recovered behavior |
| --- | --- |
| `0x100003a0c` | `main`: descriptor handling, argument count, PTY setup, error stages, `dup2`, `execvp` |
| `0x100003cd4` | `parse_size`: `strtoul`, errno, full-consumption and 16-bit checks |
| `0x100003d60` | `send_master`: 16-byte success frame, one `SCM_RIGHTS` descriptor, short-send completion |
| `0x100003e54` | `send_bytes`: complete a socket send, retrying `EINTR` |
| file offsets `0x3f60..0x3f8f` | Argument-error, ancillary-message, and success-frame constants |

The package uses Darwin libc ABI and socket constants. The reconstruction is
therefore macOS-specific. Rust startup, allocation and signal handling may
differ from the original helper in unusual environments; this is a functional
translation of observed calls and messages rather than binary equivalence.

## Build and check

From this directory on macOS:

```sh
env RUSTC_WRAPPER=/Users/meoyawn/.cargo/bin/kache cargo build --offline
python3 verify.py
```

`verify.py` exercises the packaged helper and the Rust translation through
separate local socketpairs. It checks five independent boundary cases:
argument-count and range errors, successful descriptor and PTY-size transfer,
`strtoul`'s leading plus/space behavior, and an `execvp` error frame. It uses
`/usr/bin/true` as the successful child and does not launch the Delta GUI.
Other error stages and partial socket writes are translated from assembly but
were not triggered by these checks.
