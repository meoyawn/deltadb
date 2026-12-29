// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::stub::Stub<deltadb::worktree::Worktree>>::on_timeline
// Address: 0x1029970b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb4stubINtB2_4StubNtCsd3o7nXBhynO_6thread10ThreadDataE11on_timelineCs8IpwkmZUuEM_11thread_view(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64)
{
  let mut v1: u64; // q0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  
  *(&mut a0[8] as *mut [u8; 16]) = *((a1 as i64 + 0x40) as *mut [u8; 16]);
  __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[10],a1 as i64 + 0x50);
  (*(**((a1 as i64 + 0x20) as *mut *mut u64) as *mut *const ()))(&mut a0[4],a1 as i64 + 0x38,*((a1 as i64 + 0x28) as *mut u64),*((a1 as i64 + 0x30) as *mut u64));
  v1 = a2[1];
  v2 = a2[2];
  v3 = a2[3];
  *a0 = *a2;
  a0[1] = v1;
  a0[2] = v2;
  a0[3] = v3;
  return;
}
