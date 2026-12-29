// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::mentions::parse_user_mention_target
// Address: 0x1038ca7d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common8mentions25parse_user_mention_target(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: [u8; 16]; // stack - 0x40 | w8
  let mut v2: u64; // stack - 0x30 | x9
  let mut v3: u64; // stack - 0x28 | x10
  
  if (0xd <= a2 && (*a1 == 0x2f2f3a61746c6564 && *((a1 as i64 + 5) as *mut i64) == 0x2f726573752f2f3a)) {
    __RNvXs5_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v1,a1 as i64 + 0xd,a2 - 0xd);
    if v1[0] == 0x1 {
      *a0 = 0;
      a0[1] = 0;
      return;
    }
    a0[2] = v2;
    a0[3] = v3;
    *a0 = 1;
    a0[1] = 0;
    return;
  }
  *a0 = 0;
  a0[1] = 0;
  return;
}
