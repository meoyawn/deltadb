//! Hand translation of Delta's arm64 PTY helper into Rust.
//! Source evidence: analysis/raw/delta-pty-helper.asm, not original source.

#[cfg(not(target_os = "macos"))]
compile_error!("The reconstructed helper requires Darwin's PTY and socket ABI");

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::ptr;

const CONTROL_FD: c_int = 3;
const FAILURE_EXIT: i32 = 127;
const MAGIC: &[u8; 4] = b"YTPD";
const HEADER_LEN: usize = 16;

const INVALID_ARGUMENTS: u32 = 1;
const CONTROL_FD_ERROR: u32 = 2;
const OPENPTY_ERROR: u32 = 3;
const SETSID_ERROR: u32 = 4;
const SET_CONTROLLING_TTY_ERROR: u32 = 5;
const DUP_STDIN_ERROR: u32 = 6;
const DUP_STDOUT_ERROR: u32 = 7;
const DUP_STDERR_ERROR: u32 = 8;
const EXEC_ERROR: u32 = 9;

#[repr(C)]
struct RightsControl {
    cmsg_len: libc::socklen_t,
    cmsg_level: c_int,
    cmsg_type: c_int,
    fd: c_int,
}

fn header(kind: u16, stage: u32, error: c_int) -> [u8; HEADER_LEN] {
    let mut bytes = [0; HEADER_LEN];
    bytes[..4].copy_from_slice(MAGIC);
    bytes[4..6].copy_from_slice(&1_u16.to_le_bytes());
    bytes[6..8].copy_from_slice(&kind.to_le_bytes());
    bytes[8..12].copy_from_slice(&stage.to_le_bytes());
    bytes[12..16].copy_from_slice(&(error as u32).to_le_bytes());
    bytes
}

/// `_send_bytes` at 0x100003e54: retry EINTR and incomplete socket writes.
unsafe fn send_bytes(mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        let written =
            unsafe { libc::send(CONTROL_FD, bytes.as_ptr().cast::<c_void>(), bytes.len(), 0) };
        if written > 0 {
            bytes = &bytes[written as usize..];
        } else if written < 0 && unsafe { *libc::__error() } == libc::EINTR {
            continue;
        } else {
            return false;
        }
    }
    true
}

/// `_send_master` at 0x100003d60: send the 16-byte success message with one
/// SCM_RIGHTS descriptor. A partial send is completed without a second cmsg.
unsafe fn send_master(master: c_int) -> bool {
    let mut status = header(1, 0, 0);
    let mut iov = libc::iovec {
        iov_base: status.as_mut_ptr().cast::<c_void>(),
        iov_len: HEADER_LEN,
    };
    let mut rights = RightsControl {
        cmsg_len: 16,
        cmsg_level: libc::SOL_SOCKET,
        cmsg_type: libc::SCM_RIGHTS,
        fd: master,
    };
    let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
    message.msg_iov = &mut iov;
    message.msg_iovlen = 1;
    message.msg_control = (&mut rights as *mut RightsControl).cast::<c_void>();
    message.msg_controllen = 16;

    let sent = loop {
        let sent = unsafe { libc::sendmsg(CONTROL_FD, &message, 0) };
        if sent >= 0 || unsafe { *libc::__error() } != libc::EINTR {
            break sent;
        }
    };
    if !(1..=HEADER_LEN as isize).contains(&sent) {
        return false;
    }
    unsafe { send_bytes(&status[sent as usize..]) }
}

/// `_parse_size` at 0x100003cd4: libc's strtoul permits leading whitespace
/// and a leading plus sign, but the whole string must parse to a 16-bit value.
unsafe fn parse_size(argument: &CString) -> Option<u16> {
    let mut end: *mut c_char = ptr::null_mut();
    unsafe { *libc::__error() = 0 };
    let value = unsafe { libc::strtoul(argument.as_ptr(), &mut end, 10) };
    if unsafe { *libc::__error() } != 0
        || end == argument.as_ptr().cast_mut()
        || unsafe { *end } != 0
        || value > u16::MAX as libc::c_ulong
    {
        None
    } else {
        Some(value as u16)
    }
}

/// `main` at 0x100003a0c. The packaged helper uses fd 3 as a preexisting
/// Unix socket and expects four PTY dimensions followed by command arguments.
unsafe fn run() -> i32 {
    let flags = unsafe { libc::fcntl(CONTROL_FD, libc::F_GETFD) };
    if flags == -1 {
        return unsafe { fail(CONTROL_FD_ERROR, *libc::__error()) };
    }
    if unsafe { libc::fcntl(CONTROL_FD, libc::F_SETFD, flags | libc::FD_CLOEXEC) } == -1 {
        return unsafe { fail(CONTROL_FD_ERROR, *libc::__error()) };
    }

    let arguments: Vec<CString> = std::env::args_os()
        .map(|arg| CString::new(arg.as_bytes()).expect("argv cannot contain NUL"))
        .collect();
    if arguments.len() <= 5 {
        return unsafe { fail(INVALID_ARGUMENTS, libc::EINVAL) };
    }

    let mut dimensions = [0_u16; 4];
    for (slot, argument) in dimensions.iter_mut().zip(&arguments[1..5]) {
        let Some(value) = (unsafe { parse_size(argument) }) else {
            return unsafe { fail(INVALID_ARGUMENTS, libc::EINVAL) };
        };
        *slot = value;
    }
    let winsize = libc::winsize {
        ws_row: dimensions[0],
        ws_col: dimensions[1],
        ws_xpixel: dimensions[2],
        ws_ypixel: dimensions[3],
    };
    let mut master: c_int = -1;
    let mut slave: c_int = -1;
    if unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            ptr::null_mut(),
            ptr::null_mut(),
            &winsize as *const libc::winsize as *mut libc::winsize,
        )
    } == -1
    {
        return unsafe { fail(OPENPTY_ERROR, *libc::__error()) };
    }
    if unsafe { libc::setsid() } == -1 {
        return unsafe { fail(SETSID_ERROR, *libc::__error()) };
    }
    if unsafe { libc::ioctl(slave, libc::TIOCSCTTY as libc::c_ulong, 0) } == -1 {
        return unsafe { fail(SET_CONTROLLING_TTY_ERROR, *libc::__error()) };
    }
    if !unsafe { send_master(master) } {
        return FAILURE_EXIT;
    }
    unsafe { libc::close(master) };

    for (target, stage) in [
        (0, DUP_STDIN_ERROR),
        (1, DUP_STDOUT_ERROR),
        (2, DUP_STDERR_ERROR),
    ] {
        if unsafe { libc::dup2(slave, target) } == -1 {
            return unsafe { fail(stage, *libc::__error()) };
        }
    }
    if slave >= 3 {
        unsafe { libc::close(slave) };
    }

    let mut command_argv: Vec<*const c_char> = arguments[5..].iter().map(|x| x.as_ptr()).collect();
    command_argv.push(ptr::null());
    unsafe { libc::execvp(command_argv[0], command_argv.as_ptr()) };
    unsafe { fail(EXEC_ERROR, *libc::__error()) }
}

unsafe fn fail(stage: u32, error: c_int) -> i32 {
    let status = header(2, stage, error);
    unsafe { send_bytes(&status) };
    FAILURE_EXIT
}

fn main() {
    std::process::exit(unsafe { run() });
}
