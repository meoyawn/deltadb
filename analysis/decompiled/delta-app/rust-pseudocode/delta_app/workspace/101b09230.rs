// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::workspace::Workspace>::newest_thread
// Address: 0x101b09230; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace13newest_thread(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: i64; // x9
  let mut v2: u64; // q0
  let mut v3: u64; // d1
  let mut v4: u64; // q1
  
  if *((a1 as i64 + 0x1b8) as *mut i64) != 0 {
    v1 = *((a1 as i64 + 0x1b0) as *mut i64) + *((a1 as i64 + 0x1b8) as *mut i64) * 0x5c0;
    v2 = *((v1 + -0x38) as *mut u64);
    v3 = *((v1 + -0x30) as *mut u64);
    v4 = *((v1 + -0x28) as *mut u64);
    *a0 = *((v1 + -0x40) as *mut u64);
    a0[1] = v2;
    a0[2] = v3;
    a0[3] = v4;
    v2 = *((v1 + -0x18) as *mut u64);
    a0[4] = *((v1 + -0x20) as *mut u64);
    a0[5] = v2;
    return;
  }
  *(&mut a0[1] as *mut u8) = 2;
  return;
}
