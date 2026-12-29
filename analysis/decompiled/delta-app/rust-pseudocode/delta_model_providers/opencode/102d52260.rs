// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_model_providers::opencode::protocol_for_transport
// Address: 0x102d52260; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode22protocol_for_transport(mut a0: *mut struct_70, mut a1: i64) -> u64 // return-dupe x3
{
  if a1 == 0xe {
    if (*a0).field_0x0 == 0x2f6b64732d696140 && *((&mut (*a0).field_0x0 as i64 + 6) as *mut i64) == 0x69616e65706f2f6b {
      return 1;
    }
    if (*a0).field_0x0 == 0x2f6b64732d696140 && *((&mut (*a0).field_0x0 as i64 + 6) as *mut i64) == 0x656c676f6f672f6b {
      return 3;
    }
    return 0xff;
  }
  if a1 == 0x19 {
    if (((*a0).field_0x0 == 0x2f6b64732d696140 && (*a0).field_0x8 == 0x632d69616e65706f) && (*a0).field_0x10 == 0x6c62697461706d6f) && (*a0).field_0x18 == b'e' {
      return 2;
    }
    return 0xff;
  }
  if a1 == 0x11 {
    if ((*a0).field_0x0 == 0x2f6b64732d696140 && (*a0).field_0x8 == 0x69706f7268746e61) && *(&mut (*a0).field_0x10 as *mut u8) == b'c' {
      return 0;
    }
    return 0xff;
  }
  return 0xff;
}
