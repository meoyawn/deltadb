"""Compare the packaged helper and Rust reconstruction at their socket protocol boundary.

Run after ``cargo build --offline``. This uses a local socketpair and /usr/bin/true;
it never launches the Delta GUI or connects to a network service.
"""

from array import array
import errno
import fcntl
import json
import os
from pathlib import Path
import socket
import struct
import subprocess
import termios


ROOT = Path(__file__).resolve().parents[2]
ORIGINAL = ROOT / "Delta.app/Contents/Helpers/delta-pty-helper"
MANIFEST = Path(__file__).resolve().parent / "Cargo.toml"
METADATA = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1",
         "--manifest-path", str(MANIFEST)],
        cwd=ROOT,
        text=True,
    )
)
REBUILT = Path(METADATA["target_directory"]) / "debug/delta-pty-helper-reconstruction"


def run_helper(executable, arguments):
    parent, child = socket.socketpair()
    receiver = socket.socket(fileno=os.dup(parent.fileno()))
    parent.close()
    os.dup2(child.fileno(), 3, inheritable=True)
    receiver.settimeout(2)
    process = subprocess.Popen(
        [str(executable), *arguments],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        pass_fds=(3,),
    )
    if child.fileno() != 3:
        os.close(3)
    child.close()
    frames = []
    held_descriptors = []
    try:
        while True:
            try:
                data, controls, _, _ = receiver.recvmsg(16, socket.CMSG_SPACE(4))
            except socket.timeout:
                raise AssertionError(f"{executable}: timed out waiting for status")
            if not data:
                break
            assert len(data) == 16, (executable, data)
            magic, version, kind, stage, error = struct.unpack("<4sHHII", data)
            assert magic == b"YTPD" and version == 1, data
            rights = []
            sizes = []
            for level, control_type, payload in controls:
                assert level == socket.SOL_SOCKET and control_type == socket.SCM_RIGHTS
                received = array("i")
                received.frombytes(payload[: len(payload) - len(payload) % 4])
                for descriptor in received:
                    held_descriptors.append(descriptor)
                    rights.append(descriptor)
                    size = fcntl.ioctl(descriptor, termios.TIOCGWINSZ, b"\0" * 8)
                    sizes.append(struct.unpack("HHHH", size))
            frames.append((kind, stage, error, len(rights), tuple(sizes)))
        code = process.wait(timeout=2)
        return code, tuple(frames)
    finally:
        for descriptor in held_descriptors:
            os.close(descriptor)
        receiver.close()
        if process.poll() is None:
            process.kill()
            process.wait()


def main():
    scenarios = (
        ("missing arguments", [], (127, ((2, 1, errno.EINVAL, 0, ()),))),
        (
            "out-of-range dimension",
            ["65536", "80", "0", "0", "/usr/bin/true"],
            (127, ((2, 1, errno.EINVAL, 0, ()),)),
        ),
        (
            "successful launch",
            ["40", "80", "2", "3", "/usr/bin/true"],
            (0, ((1, 0, 0, 1, ((40, 80, 2, 3),)),)),
        ),
        (
            "libc numeric parsing",
            ["+40", " 80", "2", "3", "/usr/bin/true"],
            (0, ((1, 0, 0, 1, ((40, 80, 2, 3),)),)),
        ),
        (
            "failed exec",
            ["40", "80", "2", "3", "/nonexistent/delta-pty-helper-child"],
            (
                127,
                (
                    (1, 0, 0, 1, ((40, 80, 2, 3),)),
                    (2, 9, errno.ENOENT, 0, ()),
                ),
            ),
        ),
    )
    for label, arguments, expected in scenarios:
        original = run_helper(ORIGINAL, arguments)
        rebuilt = run_helper(REBUILT, arguments)
        assert original == expected, (label, "original", original, expected)
        assert rebuilt == expected, (label, "rebuilt", rebuilt, expected)
        print(f"{label}: original and reconstructed match")


if __name__ == "__main__":
    main()
