// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::storage::sqlite_connection::Row>::into_values
// Address: 0x1062fa6d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_3Row11into_values(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16])
{
  let mut v1: i64; // x9
  let mut v2: *mut i64; // x8
  
  *a0 = *a1;
  *(a0[1] as *mut u64) = *(a1[1] as *mut u64);
  v2 = *(&mut a1[1][8] as *mut *mut i64);
  v1 = *v2 + -1;
  *v2 = v1;
  if v1 != 0 {
    return;
  }
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut a1[1][8]); // tail-call
  return;
}
