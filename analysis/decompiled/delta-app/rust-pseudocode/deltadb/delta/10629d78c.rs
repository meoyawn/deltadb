// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::delta::Clock>::actor_id
// Address: 0x10629d78c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock8actor_id(mut a0: *mut [u8; 16], mut a1: *mut i64, mut a2: u64)
{
  let mut v1: *mut u8; // x20
  let mut v2: i64; // x19
  let mut v3: u8; // wzr
  
  v2 = *a1;
  v1 = (v2 + 0x10) as *mut u8;
  if *v1 != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v2 + 0x10,a2,0xffffffff);
  }
  else {
    *v1 = 0x1;
  }
  *a0 = *((v2 + 0x20) as *mut [u8; 16]);
  *((*a0 as i64 + 0xd) as *mut u64) = *((v2 + 0x2d) as *mut u64);
  if *v1 != 0x1 {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2 + 0x10,0); // tail-call
    return;
  }
  *v1 = v3;
  return;
}
