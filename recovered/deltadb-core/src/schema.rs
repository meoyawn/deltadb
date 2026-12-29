//! Persistence type dispatch and the observed ClientState storage envelope.
//!
//! These are value-level translations. Registry construction, erased pointer
//! ownership and individual object-field decoders remain outside this module.
//! See `analysis/design/schema/REPORT.md` for the original-address evidence.

/// The two words compared by native `PersistenceRegistry::type_id::<ClientState>`
/// at 0x1062c4b08. This is a key from this executable, not a stable on-disk ID or
/// the TypeId produced by compiling the recovered crate.
pub const CLIENT_STATE_NATIVE_TYPE_KEY: [u64; 2] = [0x1368_09d4_35e9_d531, 0x6731_e8c0_5558_6c05];

/// Relevant fields of a native 0x60-byte registry record. Field names here are
/// explanatory. The strings and function pointers are not laid out as in Rust.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NodeTypeDescriptor {
    /// First string at native record offsets 0x00/0x08. The storage writer
    /// persists this string as SQLite `nodes.type` or `roots.type`.
    pub persisted_name: &'static str,
    /// Second string at offsets 0x10/0x18; used in decoding error context.
    pub rust_name: &'static str,
    /// Rust type-identity words at offsets 0x40/0x48, local to this executable.
    pub native_type_key: [u64; 2],
    /// Value returned by `PersistenceRegistry::decoded_bytes` at 0x1062f1784.
    /// This is record metadata at offset 0x50, not the LZ4 length prefix.
    pub decoded_bytes: usize,
}

mod registrations;
pub use registrations::REGISTRATION_ATTEMPTS;

/// Type registration preserves the first entry with a matching native key.
/// The compare/skip/append branches at 0x1062e52c8 repeat this rule for each
/// registration attempt. Registry ordinals depend on earlier registrations.
/// This models the mutation with caller-owned descriptors; native decoder,
/// destructor, schema and prepare-commit function pointers remain in the
/// evidence JSON rather than being replaced with arbitrary callbacks.
pub fn register_node_type(types: &mut Vec<NodeTypeDescriptor>, entry: NodeTypeDescriptor) {
    if !types
        .iter()
        .any(|existing| existing.native_type_key == entry.native_type_key)
    {
        types.push(entry);
    }
}

/// Linear lookup in registration order, including the first-match rule.
/// Native: 0x1062f1858 compares length and `memcmp` on the first string.
/// The result is an in-memory registry ordinal, not a serialized type number.
pub fn node_type_by_name(types: &[NodeTypeDescriptor], name: &str) -> Option<usize> {
    types.iter().position(|entry| entry.persisted_name == name)
}

/// Native: 0x1062c4b08 scans the 128-bit Rust type key and panics on absence.
/// This accepts the original key explicitly; compiling `TypeId::of::<T>()`
/// would produce an unrelated key and cannot reconstruct the target registry.
pub fn runtime_type_id(types: &[NodeTypeDescriptor], native_type_key: [u64; 2]) -> usize {
    types
        .iter()
        .position(|entry| entry.native_type_key == native_type_key)
        .expect("persistent type was not registered")
}

/// 0x1062f1784 performs a bounds-checked registry read at entry+0x50.
pub fn decoded_bytes(types: &[NodeTypeDescriptor], runtime_type_id: u16) -> usize {
    types[usize::from(runtime_type_id)].decoded_bytes
}

/// Decode only the storage compression envelope, preserving the versioned
/// MessagePack bytes for a field decoder.
///
/// ClientState's registered decoder at 0x106343950 first calls
/// `lz4_flex::block::decompress_size_prepended`, then its versioned decoder at
/// 0x1061360a4. The prefix is a little-endian u32 followed by an LZ4 block.
/// No MessagePack validity, field decoding or unknown-field policy is claimed
/// by this envelope function.
pub fn decompress_client_state_envelope(
    stored: &[u8],
) -> Result<Vec<u8>, lz4_flex::block::DecompressError> {
    lz4_flex::block::decompress_size_prepended(stored)
}

/// Encode ClientState's one-field versioned array and its compression wrapper.
///
/// 0x106343a80 writes fixarray(1), encodes the Git-common-directory map, and
/// calls the size-prefixed compressor at 0x1062dbdfc. `encoded_git_dirs` must
/// already be the bytes emitted by that map's versioned encoder. Its keys,
/// values and native hash iteration order are not reconstructed here.
pub fn encode_client_state_envelope_from_encoded_git_dirs(encoded_git_dirs: &[u8]) -> Vec<u8> {
    let mut versioned = Vec::with_capacity(encoded_git_dirs.len() + 1);
    versioned.push(0x91);
    versioned.extend_from_slice(encoded_git_dirs);
    lz4_flex::block::compress_prepend_size(&versioned)
}

/// Error categories at the reconstructed Blob node boundary. The original
/// wraps these with anyhow/type-name context; its error representation is not
/// reproduced here.
#[derive(Debug)]
pub enum BlobNodeDecodeError {
    Compression(lz4_flex::block::DecompressError),
    MessagePack(crate::codec::CodecError),
}

/// Registry `Blob` serializer at 0x106343df4 writes a MessagePack binary length
/// and the bytes, then calls the size-prefixed LZ4 compressor. This implements
/// the value format for a fresh scratch buffer, not the native bytes::Bytes
/// pointer/Arc layout. Input lengths must fit MessagePack's u32 binary limit;
/// behavior for larger native slices has not been recovered.
pub fn encode_blob_node(bytes: &[u8]) -> Vec<u8> {
    let mut versioned = Vec::new();
    crate::codec::encode_bin(bytes, &mut versioned);
    lz4_flex::block::compress_prepend_size(&versioned)
}

/// Registry `Blob` decoder at 0x106343ca8 decompresses, then invokes the
/// bytes::Bytes versioned decoder at 0x106136394. The latter reads one binary
/// value and returns its declared bytes; it has no end-of-input check.
pub fn decode_blob_node(stored: &[u8]) -> Result<Vec<u8>, BlobNodeDecodeError> {
    let versioned = lz4_flex::block::decompress_size_prepended(stored)
        .map_err(BlobNodeDecodeError::Compression)?;
    let mut input = versioned.as_slice();
    crate::codec::decode_bin(&mut input)
        .map(<[u8]>::to_vec)
        .map_err(BlobNodeDecodeError::MessagePack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_client_state_compound_format_matches_independent_fixture() {
        // Constructed format fixture: the observed fixarray(1) + the standard
        // empty MessagePack map, inside a two-byte literal-only LZ4 block.
        // Protects the persisted envelope contract, including size byte order;
        // neither expected bytes nor expected plaintext come from this codec.
        // These seven compressed bytes were not captured from the target.
        let fixture = [2, 0, 0, 0, 0x20, 0x91, 0x80];
        assert_eq!(
            encode_client_state_envelope_from_encoded_git_dirs(&[0x80]),
            fixture
        );
        assert_eq!(
            decompress_client_state_envelope(&fixture).unwrap(),
            [0x91, 0x80]
        );
        // Bad compressed input must not reach a field decoder.
        assert!(decompress_client_state_envelope(&fixture[..3]).is_err());
    }

    #[test]
    fn blob_node_reads_declared_binary_and_ignores_trailing_messagepack() {
        // Constructed literal-block fixtures, not captured native compressor
        // output: bin8(3) + abc, optionally followed by nil. This guards the
        // compound persisted format and native decoder's absence of EOF check.
        let literal = [5, 0, 0, 0, 0x50, 0xc4, 3, b'a', b'b', b'c'];
        let with_tail = [6, 0, 0, 0, 0x60, 0xc4, 3, b'a', b'b', b'c', 0xc0];
        assert_eq!(encode_blob_node(b"abc"), literal);
        assert_eq!(decode_blob_node(&literal).unwrap(), b"abc");
        assert_eq!(decode_blob_node(&with_tail).unwrap(), b"abc");
        let truncated_bin = [4, 0, 0, 0, 0x40, 0xc4, 3, b'a', b'b'];
        assert!(matches!(
            decode_blob_node(&truncated_bin),
            Err(BlobNodeDecodeError::MessagePack(_))
        ));
    }
}
