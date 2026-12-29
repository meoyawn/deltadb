// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_headless::ThreadSyncReport>::is_success
// Address: 0x10192a4e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsltTK35yF6pL_14delta_headlessNtB2_16ThreadSyncReport10is_success(mut a0: *mut ()) -> bool
{
  let mut v1: i64; // x10
  let mut v2: *mut i64; // x8
  let mut v3: *mut i64; // x8
  let mut v4: i64; // x10 | x9
  let mut v5: i64; // x11
  
  v2 = *((a0 as i64 + 8) as *mut *mut i64);
  v1 = *((a0 as i64 + 0x10) as *mut i64) * 0x38;
  loop {
    v4 = v1;
    if v4 == 0 {
      break;
    }
    v3 = &mut v2[7];
    v5 = *v2;
    v2 = v3;
    v1 = v4 + -0x38;
    if !(v5 != -1) {
      break;
    }
  }
  return v4 == 0;
}
