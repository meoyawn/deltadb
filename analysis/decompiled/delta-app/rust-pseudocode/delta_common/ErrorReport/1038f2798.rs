// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::ErrorReport>::with_thread_version
// Address: 0x1038f2798; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport19with_thread_version(mut a0: *mut (), mut a1: *mut (), mut a2: *mut u64)
{
  let mut v1: u64; // q0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  
  if (*((a1 as i64 + 0x20) as *mut i64) != 0 && (2 <= *((a1 as i64 + 0x48) as *mut u64))) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x28) as *mut u64),*((a1 as i64 + 0x48) as *mut u64) << 5,8);
  }
  *((a1 as i64 + 0x20) as *mut u64) = 1;
  v1 = a2[1];
  v2 = a2[2];
  v3 = a2[3];
  *((a1 as i64 + 0x28) as *mut u64) = *a2;
  *((a1 as i64 + 0x30) as *mut u64) = v1;
  *((a1 as i64 + 0x38) as *mut u64) = v2;
  *((a1 as i64 + 0x40) as *mut u64) = v3;
  *((a1 as i64 + 0x48) as *mut u64) = a2[4];
  memcpy(a0,a1,0x130); // tail-call
  return;
}
