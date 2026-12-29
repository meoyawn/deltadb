//! The link-location unsigned integer format in DeltaDB's buffer anchors.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarintError {
    Truncated,
    Overflow,
    NonCanonical,
}

/// Translate `deltadb::buffer_anchor::read_link_varint` at `0x1061d1590`.
/// The input is advanced one byte at a time even if the decoder fails.
pub fn read_link_varint(input: &mut &[u8]) -> Result<u64, VarintError> {
    let mut value = 0_u64;
    for index in 0..10 {
        let (&byte, rest) = input.split_first().ok_or(VarintError::Truncated)?;
        *input = rest;

        if index == 9 {
            return match byte {
                0 => Err(VarintError::NonCanonical),
                1 => Ok(value | (1_u64 << 63)),
                _ => Err(VarintError::Overflow),
            };
        }

        value |= u64::from(byte & 0x7f) << (index * 7);
        if byte & 0x80 == 0 {
            if index > 0 && byte == 0 {
                return Err(VarintError::NonCanonical);
            }
            return Ok(value);
        }
    }
    unreachable!("the tenth byte always returns")
}

/// Extracted encoding loop in `write_link_fragment` at `0x1061d1750`.
/// This helper writes just one integer; the containing link record has
/// additional flags, IDs and optional fields not represented here.
pub fn write_link_varint(mut value: u64, output: &mut Vec<u8>) {
    while value >= 0x80 {
        output.push((value as u8) | 0x80);
        value >>= 7;
    }
    output.push(value as u8);
}

#[cfg(test)]
mod tests {
    use super::{read_link_varint, write_link_varint, VarintError};

    #[test]
    fn decoder_rejects_truncated_overflow_and_redundant_high_zero() {
        let cases: &[(&[u8], Result<u64, VarintError>, &[u8])] = &[
            (&[], Err(VarintError::Truncated), &[]),
            (&[0], Ok(0), &[]),
            (&[0x80], Err(VarintError::Truncated), &[]),
            (&[0x80, 0], Err(VarintError::NonCanonical), &[]),
            (&[0x80, 1, 9], Ok(128), &[9]),
            (
                &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1],
                Ok(u64::MAX),
                &[],
            ),
            (
                &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 2],
                Err(VarintError::Overflow),
                &[],
            ),
        ];
        for &(encoded, expected, remaining) in cases {
            let mut input = encoded;
            assert_eq!(read_link_varint(&mut input), expected, "{encoded:?}");
            assert_eq!(input, remaining);
        }
    }

    #[test]
    fn encoder_matches_compact_link_byte_format_boundaries() {
        let cases: &[(u64, &[u8])] = &[
            (0, &[0]),
            (127, &[0x7f]),
            (128, &[0x80, 0x01]),
            (16_384, &[0x80, 0x80, 0x01]),
            (
                u64::MAX,
                &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1],
            ),
        ];
        for &(number, expected) in cases {
            let mut encoded = Vec::new();
            write_link_varint(number, &mut encoded);
            assert_eq!(encoded, expected);
        }
    }
}
