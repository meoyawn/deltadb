//! MessagePack payloads used by DeltaDB's versioned causal IDs.
//! This covers the proven ID payloads, not the outer persistence registry or
//! stable schema/type identifiers. See analysis/design/causal/REPORT.md.

use crate::causal::{
    ActorId, ActorIdStub, ActorUuid, DeltaBatchId, DeltaId, HistoryVersion, LocalDeltaId,
    TimelineId,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodecError {
    Truncated,
    UnexpectedMarker(u8),
    InvalidLength,
    InvalidActorTag(u64),
    NestingLimit,
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> Result<&'a [u8], CodecError> {
    if input.len() < n {
        return Err(CodecError::Truncated);
    }
    let (front, rest) = input.split_at(n);
    *input = rest;
    Ok(front)
}

fn byte(input: &mut &[u8]) -> Result<u8, CodecError> {
    Ok(take(input, 1)?[0])
}

fn be_u16(input: &mut &[u8]) -> Result<u16, CodecError> {
    Ok(u16::from_be_bytes(take(input, 2)?.try_into().unwrap()))
}

fn be_u32(input: &mut &[u8]) -> Result<u32, CodecError> {
    Ok(u32::from_be_bytes(take(input, 4)?.try_into().unwrap()))
}

/// MessagePack array length writer called by HistoryVersion at 0x102f5de30.
pub fn encode_array_len(len: u32, out: &mut Vec<u8>) {
    if len <= 15 {
        out.push(0x90 | len as u8);
    } else if len <= u16::MAX as u32 {
        out.push(0xdc);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0xdd);
        out.extend_from_slice(&len.to_be_bytes());
    }
}

/// rmp write_uint call at 0x106202d88 emits the shortest unsigned form.
pub fn encode_uint(value: u64, out: &mut Vec<u8>) {
    if value <= 0x7f {
        out.push(value as u8);
    } else if value <= u8::MAX as u64 {
        out.extend_from_slice(&[0xcc, value as u8]);
    } else if value <= u16::MAX as u64 {
        out.push(0xcd);
        out.extend_from_slice(&(value as u16).to_be_bytes());
    } else if value <= u32::MAX as u64 {
        out.push(0xce);
        out.extend_from_slice(&(value as u32).to_be_bytes());
    } else {
        out.push(0xcf);
        out.extend_from_slice(&value.to_be_bytes());
    }
}

/// Binary payload writer: 0x102fc12c4 emits bin8 0xc4 + 0x10/0x14 for actors.
pub fn encode_bin(bytes: &[u8], out: &mut Vec<u8>) {
    let len = u32::try_from(bytes.len()).expect("MessagePack binary length exceeds u32");
    if len <= u8::MAX as u32 {
        out.extend_from_slice(&[0xc4, len as u8]);
    } else if len <= u16::MAX as u32 {
        out.push(0xc5);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0xc6);
        out.extend_from_slice(&len.to_be_bytes());
    }
    out.extend_from_slice(bytes);
}

/// ActorId::encode_versioned at 0x102fc12c4: [tag, bin16/bin20].
pub fn encode_actor_id(id: &ActorId, out: &mut Vec<u8>) {
    out.push(0x92);
    match id {
        ActorId::BlobOid(bytes) => {
            out.push(0);
            encode_bin(bytes, out);
        }
        ActorId::Uuid(uuid) => {
            out.push(1);
            encode_bin(&uuid.0, out);
        }
    }
}

/// ActorIdStub shares the observed ActorId encoder at 0x1008b13d8.
pub fn encode_actor_id_stub(id: &ActorIdStub, out: &mut Vec<u8>) {
    encode_actor_id(&id.0, out);
}

/// DeltaId::encode_versioned at 0x106202d88: [timestamp, ActorId].
pub fn encode_delta_id(id: &DeltaId, out: &mut Vec<u8>) {
    out.push(0x92);
    encode_uint(id.timestamp, out);
    encode_actor_id(&id.actor, out);
}

/// The inline LocalDeltaId encoder inside 0x10616f824 writes
/// [local_number, DeltaId], despite the native in-memory field order.
pub fn encode_local_delta_id(id: &LocalDeltaId, out: &mut Vec<u8>) {
    out.push(0x92);
    encode_uint(id.local_number, out);
    encode_delta_id(&id.delta, out);
}

/// TimelineId decode at 0x104fc1538 reads the same timestamp/actor structure.
/// The exact encoder was inlined in this image; this writes that structure.
pub fn encode_timeline_id(id: &TimelineId, out: &mut Vec<u8>) {
    encode_delta_id(&id.0, out);
}

/// HistoryVersion::encode_versioned at 0x102f5de30 writes an array of
/// 32-byte DeltaBatchIds, each encoded as [timestamp, ActorId].
pub fn encode_history_version(version: &HistoryVersion, out: &mut Vec<u8>) {
    let n = u32::try_from(version.ids().len()).expect("history version length exceeds u32");
    encode_array_len(n, out);
    for id in version.ids() {
        encode_delta_id(&id.0, out);
    }
}

pub fn decode_array_len(input: &mut &[u8]) -> Result<u32, CodecError> {
    let marker = byte(input)?;
    match marker {
        0x90..=0x9f => Ok((marker & 0x0f) as u32),
        0xdc => Ok(be_u16(input)? as u32),
        0xdd => be_u32(input),
        _ => Err(CodecError::UnexpectedMarker(marker)),
    }
}

pub fn decode_uint(input: &mut &[u8]) -> Result<u64, CodecError> {
    let marker = byte(input)?;
    match marker {
        0x00..=0x7f => Ok(marker as u64),
        0xcc => Ok(byte(input)? as u64),
        0xcd => Ok(be_u16(input)? as u64),
        0xce => Ok(be_u32(input)? as u64),
        0xcf => Ok(u64::from_be_bytes(take(input, 8)?.try_into().unwrap())),
        _ => Err(CodecError::UnexpectedMarker(marker)),
    }
}

/// `rmp::decode::read_int::<u64>` at 0x105d9faa8 accepts signed integer
/// markers only for nonnegative values. DeltaId/LocalDeltaId use this reader
/// at 0x106202940/0x106204068; `decode_uint` stays marker-strict for other
/// consumers until their native read path is established.
pub fn decode_nonnegative_int(input: &mut &[u8]) -> Result<u64, CodecError> {
    match input.first().copied().ok_or(CodecError::Truncated)? {
        0xd0 => {
            byte(input)?;
            let value = byte(input)? as i8;
            u64::try_from(value).map_err(|_| CodecError::InvalidLength)
        }
        0xd1 => {
            byte(input)?;
            let value = i16::from_be_bytes(take(input, 2)?.try_into().unwrap());
            u64::try_from(value).map_err(|_| CodecError::InvalidLength)
        }
        0xd2 => {
            byte(input)?;
            let value = i32::from_be_bytes(take(input, 4)?.try_into().unwrap());
            u64::try_from(value).map_err(|_| CodecError::InvalidLength)
        }
        0xd3 => {
            byte(input)?;
            let value = i64::from_be_bytes(take(input, 8)?.try_into().unwrap());
            u64::try_from(value).map_err(|_| CodecError::InvalidLength)
        }
        _ => decode_uint(input),
    }
}

pub fn decode_bin<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], CodecError> {
    let marker = byte(input)?;
    let len = match marker {
        0xc4 => byte(input)? as usize,
        0xc5 => be_u16(input)? as usize,
        0xc6 => be_u32(input)? as usize,
        _ => return Err(CodecError::UnexpectedMarker(marker)),
    };
    take(input, len)
}

/// ActorId::decode_versioned at 0x102fc102c accepts tags zero/one and
/// delegates their payloads to BlobOid/UUID binary readers.
pub fn decode_actor_id(input: &mut &[u8]) -> Result<ActorId, CodecError> {
    if decode_array_len(input)? != 2 {
        return Err(CodecError::InvalidLength);
    }
    let tag = decode_uint(input)?;
    let bytes = decode_bin(input)?;
    match tag {
        0 if bytes.len() == 20 => Ok(ActorId::BlobOid(bytes.try_into().unwrap())),
        1 if bytes.len() == 16 => Ok(ActorId::Uuid(ActorUuid(bytes.try_into().unwrap()))),
        0 | 1 => Err(CodecError::InvalidLength),
        _ => Err(CodecError::InvalidActorTag(tag)),
    }
}

pub fn decode_actor_id_stub(input: &mut &[u8]) -> Result<ActorIdStub, CodecError> {
    decode_actor_id(input).map(ActorIdStub)
}

/// DeltaId::decode_versioned at 0x106202940 reads [timestamp, ActorId] and
/// calls consume_raw_value for extra array members. The valid value path is
/// recovered here; error text/context from anyhow is not reproduced.
pub fn decode_delta_id(input: &mut &[u8]) -> Result<DeltaId, CodecError> {
    let n = decode_array_len(input)?;
    if n < 2 {
        return Err(CodecError::InvalidLength);
    }
    let timestamp = decode_nonnegative_int(input)?;
    let actor = decode_actor_id(input)?;
    for _ in 2..n {
        skip_value(input, 0)?;
    }
    Ok(DeltaId::new(timestamp, actor))
}

/// LocalDeltaId::decode_versioned at 0x106204068 reads an unsigned local
/// number and then a DeltaId, skipping surplus array fields.
pub fn decode_local_delta_id(input: &mut &[u8]) -> Result<LocalDeltaId, CodecError> {
    let n = decode_array_len(input)?;
    if n < 2 {
        return Err(CodecError::InvalidLength);
    }
    let local_number = decode_nonnegative_int(input)?;
    let delta = decode_delta_id(input)?;
    for _ in 2..n {
        skip_value(input, 0)?;
    }
    Ok(LocalDeltaId::new(delta, local_number))
}

pub fn decode_timeline_id(input: &mut &[u8]) -> Result<TimelineId, CodecError> {
    decode_delta_id(input).map(TimelineId)
}

/// 0x105d3bf64 decodes a SmallVec of DeltaBatchIds then calls from_ids,
/// so duplicates are sorted away during HistoryVersion construction.
pub fn decode_history_version(input: &mut &[u8]) -> Result<HistoryVersion, CodecError> {
    let n = decode_array_len(input)?;
    let mut ids = Vec::new();
    for _ in 0..n {
        ids.push(DeltaBatchId(decode_delta_id(input)?));
    }
    Ok(HistoryVersion::from_ids(ids))
}

// The original 0x106202940 decoder calls versioned::consume_raw_value for
// forward-compatible surplus fields. This bounded MessagePack skipper covers
// the standard marker families without retaining the discarded value.
pub(crate) fn skip_value(input: &mut &[u8], depth: u8) -> Result<(), CodecError> {
    if depth >= 64 {
        return Err(CodecError::NestingLimit);
    }
    let marker = byte(input)?;
    let next = depth + 1;
    match marker {
        0x00..=0x7f | 0xe0..=0xff | 0xc0 | 0xc2 | 0xc3 => {}
        0xa0..=0xbf => {
            take(input, (marker & 0x1f) as usize)?;
        }
        0x90..=0x9f => {
            for _ in 0..(marker & 0x0f) {
                skip_value(input, next)?;
            }
        }
        0x80..=0x8f => {
            for _ in 0..(marker & 0x0f) {
                skip_value(input, next)?;
                skip_value(input, next)?;
            }
        }
        0xc4 | 0xd9 => {
            let n = byte(input)? as usize;
            take(input, n)?;
        }
        0xc5 | 0xda => {
            let n = be_u16(input)? as usize;
            take(input, n)?;
        }
        0xc6 | 0xdb => {
            let n = be_u32(input)? as usize;
            take(input, n)?;
        }
        0xc7 => {
            let n = byte(input)? as usize;
            take(input, n + 1)?;
        }
        0xc8 => {
            let n = be_u16(input)? as usize;
            take(input, n + 1)?;
        }
        0xc9 => {
            let n = be_u32(input)? as usize;
            take(input, n.checked_add(1).ok_or(CodecError::InvalidLength)?)?;
        }
        0xca | 0xce | 0xd2 => {
            take(input, 4)?;
        }
        0xcb | 0xcf | 0xd3 => {
            take(input, 8)?;
        }
        0xcc | 0xd0 => {
            take(input, 1)?;
        }
        0xcd | 0xd1 => {
            take(input, 2)?;
        }
        0xd4 => {
            take(input, 2)?;
        }
        0xd5 => {
            take(input, 3)?;
        }
        0xd6 => {
            take(input, 5)?;
        }
        0xd7 => {
            take(input, 9)?;
        }
        0xd8 => {
            take(input, 17)?;
        }
        0xdc => {
            for _ in 0..be_u16(input)? {
                skip_value(input, next)?;
            }
        }
        0xdd => {
            for _ in 0..be_u32(input)? {
                skip_value(input, next)?;
            }
        }
        0xde => {
            for _ in 0..be_u16(input)? {
                skip_value(input, next)?;
                skip_value(input, next)?;
            }
        }
        0xdf => {
            for _ in 0..be_u32(input)? {
                skip_value(input, next)?;
                skip_value(input, next)?;
            }
        }
        _ => return Err(CodecError::UnexpectedMarker(marker)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actor_variants_match_original_fixed_markers_and_payload_lengths() {
        // 0x102fc12c4 writes these exact constants before copying payload.
        let oid: [u8; 20] = std::array::from_fn(|i| i as u8);
        let uuid: [u8; 16] = std::array::from_fn(|i| i as u8);
        let mut wire = Vec::new();
        encode_actor_id(&ActorId::BlobOid(oid), &mut wire);
        assert_eq!(&wire[..4], &[0x92, 0x00, 0xc4, 0x14]);
        assert_eq!(&wire[4..], &oid);
        let mut input = wire.as_slice();
        assert_eq!(decode_actor_id(&mut input), Ok(ActorId::BlobOid(oid)));
        assert!(input.is_empty());

        wire.clear();
        encode_actor_id(&ActorId::Uuid(ActorUuid(uuid)), &mut wire);
        assert_eq!(&wire[..4], &[0x92, 0x01, 0xc4, 0x10]);
        assert_eq!(&wire[4..], &uuid);
    }

    #[test]
    fn delta_and_history_wire_nesting_matches_original_encoder() {
        // 0x106202d88 writes outer 0x92 + shortest uint + ActorId;
        // 0x102f5de30 writes one array length around those ID records.
        let actor = ActorId::Uuid(ActorUuid([0xab; 16]));
        let id = DeltaId::new(0x1234, actor);
        let mut wire = Vec::new();
        encode_delta_id(&id, &mut wire);
        assert_eq!(&wire[..7], &[0x92, 0xcd, 0x12, 0x34, 0x92, 0x01, 0xc4]);
        assert_eq!(wire[7], 0x10);
        assert_eq!(&wire[8..], &[0xab; 16]);

        let mut input = wire.as_slice();
        assert_eq!(decode_delta_id(&mut input), Ok(id));
        assert!(input.is_empty());
        let version = HistoryVersion::from_ids([DeltaBatchId(id), DeltaBatchId(id)]);
        let mut history_wire = Vec::new();
        encode_history_version(&version, &mut history_wire);
        assert_eq!(history_wire[0], 0x91);
        assert_eq!(&history_wire[1..], wire.as_slice());
    }

    #[test]
    fn delta_decoder_skips_future_array_fields() {
        // 0x106202940 calls consume_raw_value for array members after two.
        let id = DeltaId::new(1, ActorId::Uuid(ActorUuid([0; 16])));
        let mut wire = Vec::new();
        encode_delta_id(&id, &mut wire);
        wire[0] = 0x93;
        wire.extend_from_slice(&[0x91, 0xc0]); // a future nested value
        let mut input = wire.as_slice();
        assert_eq!(decode_delta_id(&mut input), Ok(id));
        assert!(input.is_empty());
    }

    #[test]
    fn local_delta_id_wire_places_local_number_before_full_id() {
        // 0x10616f824 writes this order even though the native local number
        // is at memory offset +32 after the 32-byte DeltaId.
        let id = LocalDeltaId::new(DeltaId::new(1, ActorId::Uuid(ActorUuid([0; 16]))), 0x1234);
        let mut wire = Vec::new();
        encode_local_delta_id(&id, &mut wire);
        assert_eq!(
            &wire[..10],
            &[0x92, 0xcd, 0x12, 0x34, 0x92, 0x01, 0x92, 0x01, 0xc4, 0x10]
        );
        assert_eq!(&wire[10..], &[0; 16]);
        let mut input = wire.as_slice();
        assert_eq!(decode_local_delta_id(&mut input), Ok(id));
        assert!(input.is_empty());
    }

    #[test]
    fn id_integer_decoder_accepts_signed_positive_markers_but_rejects_negative() {
        // DeltaId and LocalDeltaId call rmp::read_int::<u64> in native
        // 0x106202940 / 0x106204068; that reader accepts d0..d3 when >=0.
        let mut wire = vec![0x92, 0xd1, 0, 1, 0x92, 1, 0xc4, 16];
        wire.extend_from_slice(&[0; 16]);
        let mut input = wire.as_slice();
        let id = decode_delta_id(&mut input).unwrap();
        assert_eq!(id.timestamp, 1);
        assert!(input.is_empty());

        let mut negative = wire.clone();
        negative[1..4].copy_from_slice(&[0xd1, 0xff, 0xff]);
        let mut input = negative.as_slice();
        assert_eq!(decode_delta_id(&mut input), Err(CodecError::InvalidLength));
        let mut direct = &[0xd0, 1][..];
        assert_eq!(
            decode_uint(&mut direct),
            Err(CodecError::UnexpectedMarker(0xd0))
        );
    }
}
