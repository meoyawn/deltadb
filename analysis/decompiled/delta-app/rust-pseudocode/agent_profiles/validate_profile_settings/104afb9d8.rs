// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::validate_profile_settings
// Address: 0x104afb9d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings(mut a0: *mut u64)
{
  let mut v1: i64; // x1
  let mut v2: i64; // stack - 0x78 | x21 | x8
  let mut v3: i64; // x8
  let mut v4: u64; // d0 | stack - 0x70 | x20
  let mut v5: u64; // q0 | stack - 0x68
  let mut v6: i64; // d1 | stack - 0x60 | x9
  let mut v7: i64; // q1 | stack - 0x58 | x9
  let mut v8: u64; // d0 | stack - 0x50
  let mut v9: u64; // q0 | stack - 0x48
  let mut v10: u64; // stack - 0x40 | x8
  
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v2);
  if v2 != -1 {
    v3 = v7 * 8 + 8;
    v1 = v7 + v3 + 9;
    if v7 != 0 && v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6 - v3,v1,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1e_(&mut v2);
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v2 * 0xf0,8);
    }
    *a0 = 0xffffffffffffffff;
    return;
  }
  *a0 = v4;
  a0[1] = v5;
  a0[2] = v6;
  a0[3] = v7;
  a0[4] = v8;
  a0[5] = v9;
  a0[6] = v10;
  return;
}
