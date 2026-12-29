// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::RequestItemField>::parse
// Address: 0x103564908; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse(mut a0: *mut struct_13, mut a1: i64) -> u64 // return-dupe x2
{
  if a1 == 0x11 {
    if ((*a0).field_0x0 == 0x6574707972636e65 && (*a0).field_0x8 == 0x6e65746e6f635f64) && (*a0).field_0x10 == b't' {
      return 1;
    }
    return 2;
  }
  if a1 == 6 {
    if *(&mut (*a0).field_0x0 as *mut i32) == 0x7074756f && *((&mut (*a0).field_0x0 as i64 + 4) as *mut i16) == 0x7475 {
      return 0;
    }
    return 2;
  }
  return 2;
}
