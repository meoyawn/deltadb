//! Hand-reconstructed subset of Delta's CLI, based on its ARM64 binary.
//!
//! This is not original Delta source. The original implementation's Rust types,
//! error context, and precise buffering behavior are not available from the
//! recovered machine code. See README.md and the saved REA/Kuna evidence.

use std::io::{self, BufRead};

const MAX_BATCH_RECORDS: usize = 256;
const MAX_RECORD_BYTES: usize = 16 * 1024 * 1024;
const MAX_ESTIMATED_BATCH_BYTES: usize = 16 * 1024 * 1024;

/// Read the thread ID that the caller supplied through Delta's CLI environment.
///
/// Reconstructed from `delta::current_thread_id` at `0x100017e0c`. The binary
/// calls `std::env::var("DELTA_CURRENT_THREAD_ID")` and discards errors.
pub fn current_thread_id() -> Option<String> {
    std::env::var("DELTA_CURRENT_THREAD_ID").ok()
}

/// Read one bounded batch of newline-delimited UTF-8 records.
///
/// Reconstructed from `delta::read_record_batch::<StdinLock>` at
/// `0x100014af4`. Each record includes its terminating newline, if present.
/// Its batch estimate is `sum(2 * record.len() + 3)`, inferred from the
/// accumulation in the decompiled machine code. A record can finish at EOF.
pub fn read_record_batch<R: BufRead>(input: &mut R) -> io::Result<Vec<String>> {
    let mut records = Vec::new();
    let mut estimated_bytes = 0usize;

    loop {
        if !records.is_empty() {
            let pending = input.fill_buf()?;
            if pending.is_empty() || records.len() == MAX_BATCH_RECORDS {
                return Ok(records);
            }
            if let Some(newline) = pending.iter().position(|&byte| byte == b'\n') {
                let next_cost = 2 * (newline + 1) + 3;
                if estimated_bytes.saturating_add(next_cost) > MAX_ESTIMATED_BATCH_BYTES {
                    return Ok(records);
                }
            }
        }

        let mut line = Vec::new();
        loop {
            let pending = input.fill_buf()?;
            if pending.is_empty() {
                break;
            }
            let count = pending
                .iter()
                .position(|&byte| byte == b'\n')
                .map_or(pending.len(), |index| index + 1);
            if line.len().saturating_add(count) > MAX_RECORD_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "record exceeds 16 MiB",
                ));
            }
            let complete = pending[count - 1] == b'\n';
            line.extend_from_slice(&pending[..count]);
            input.consume(count);
            if complete {
                break;
            }
        }
        if line.is_empty() {
            return Ok(records);
        }
        if line
            .iter()
            .any(|&byte| byte < 0x20 && !matches!(byte, b'\t' | b'\n' | b'\r') || byte == 0x7f)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "record contains a raw control character; escape it in the record's JSON string",
            ));
        }
        let record = String::from_utf8(line)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "record must be UTF-8"))?;
        estimated_bytes = estimated_bytes.saturating_add(record.len().saturating_mul(2) + 3);
        records.push(record);
    }
}
