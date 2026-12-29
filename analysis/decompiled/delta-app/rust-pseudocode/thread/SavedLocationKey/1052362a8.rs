// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::SavedLocationKey>::as_bytes
// Address: 0x1052362a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsh_Csd3o7nXBhynO_6threadNtB5_16SavedLocationKey8as_bytes(mut a0: *mut i64) -> [u8; 16]
{
  let mut v1: u64; // x1 | x10 | x8
  let mut v2: *mut i64; // x0
  let mut v3: [u8; 16]; // x10 | x1:x0 | x8
  
  v1 = a0[1];
  v2 = *a0 as *mut i64;
  if (a0[2] as u64) <= 0xc {
    v1 = a0[2];
    v2 = a0;
  }
  v3._8_8_ = v1;
  v3._0_8_ = v2 as u64;
  return v3._0_16_;
}
