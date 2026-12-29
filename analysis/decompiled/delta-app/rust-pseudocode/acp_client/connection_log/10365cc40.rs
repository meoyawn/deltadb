// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::connection_log::ConnectionLog>::subscribe
// Address: 0x10365cc40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog9subscribe(mut a0: u64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: *mut u8; // x20
  let mut v2: i64; // x19
  let mut v3: u8; // wzr
  
  v2 = *a1;
  v1 = (v2 + 0x10) as *mut u8;
  if *v1 != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v2 + 0x10,a2,0xffffffff);
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateyE9subscribeCslNuI3ivjBNK_10acp_client(a0,v2 + 0x50,*((v2 + 0x60) as *mut u64));
    if *v1 == 0x1 {
      *v1 = v3;
      return;
    }
  }
  else {
    *v1 = 0x1;
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateyE9subscribeCslNuI3ivjBNK_10acp_client(v2 + 0x50,*((v2 + 0x60) as *mut u64));
    if *v1 == 0x1 {
      *v1 = v3;
      return;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2 + 0x10,0); // tail-call
  return;
}
