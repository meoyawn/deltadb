// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::blocks::CompactionBlock>::provider_id
// Address: 0x10522bb90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCsd3o7nXBhynO_6thread6blocksNtB4_15CompactionBlock11provider_id(mut a0: *mut u64, mut a1: u64) -> [u8; 16]
{
  let mut v1: [u8; 16]; // x1
  let mut v2: *mut *const (); // pc
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: i64; // x8 | x9
  
  v4 = *a0 ^ 0x8000000000000000;
  if 0 <= (*a0 as i64) {
    v4 = 3;
  }
  if v4 <= 2 {
    if v4 != 0 { // branch-flip
      v3 = *(a0[3] as *mut i64);
      *(a0[3] as *mut i64) = v3 + 1;
      if 0 <= v3 {
        return *(&mut a0[3] as *mut [u8; 16]);
      }
    }
    else {
      v3 = *(a0[1] as *mut i64);
      *(a0[1] as *mut i64) = v3 + 1;
      if 0 <= v3 {
        return *(&mut a0[1] as *mut [u8; 16]);
      }
    }
    v2 = SoftwareBreakpoint(1,0x10522bbf8) as *mut *const (); // jump-as-call
    return (*v2)();
  }
  v1._8_8_ = 0;
  v1._0_8_ = a1;
  return v1._0_16_ << 0x40;
}
