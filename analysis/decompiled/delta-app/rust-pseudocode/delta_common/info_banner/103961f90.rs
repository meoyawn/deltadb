// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::info_banner::InfoBanner>::action
// Address: 0x103961f90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs5yj3heXl1W2_12delta_common11info_bannerNtB5_10InfoBanner6action(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut u64)
{
  let mut v1: *mut u64; // x8
  let mut v2: i64; // q0 | x22
  let mut v3: u64; // q0
  let mut v4: u64; // d1
  let mut v5: i64; // d1
  let mut v6: u64; // q1
  let mut v7: i64; // q1
  
  v2 = a1[2];
  if v2 == *a1 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtB7_4sync3ArceENtNtCs8Xwf1g8Uyxg_8tools_ui14tool_formatter21AnyToolFormatSnapshotEE8grow_oneCs5yj3heXl1W2_12delta_common(a1);
  }
  v1 = (a1[1] + v2 * 0x40) as *mut u64;
  v3 = a2[1];
  v4 = a2[2];
  v6 = a2[3];
  *v1 = *a2;
  v1[1] = v3;
  v1[2] = v4;
  v1[3] = v6;
  v3 = a2[5];
  v4 = a2[6];
  v6 = a2[7];
  v1[4] = a2[4];
  v1[5] = v3;
  v1[6] = v4;
  v1[7] = v6;
  a1[2] = v2 + 1;
  v2 = a1[5];
  v5 = a1[6];
  v7 = a1[7];
  a0[4] = a1[4];
  a0[5] = v2;
  a0[6] = v5;
  a0[7] = v7;
  a0[8] = a1[8];
  v2 = a1[1];
  v5 = a1[2];
  v7 = a1[3];
  *a0 = *a1;
  a0[1] = v2;
  a0[2] = v5;
  a0[3] = v7;
  return;
}
