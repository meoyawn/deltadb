// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::request_cancellation::QueuedRequestCancellation>::is_cancelled
// Address: 0x10363ca98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation12is_cancelled(mut a0: *mut i64, mut a1: u64) -> u8
{
  let mut v1: *mut u8; // x20
  let mut v2: u8; // w0 | w20
  let mut v3: i64; // x19
  let mut v4: u8; // wzr
  
  v3 = *a0;
  v1 = (v3 + 0x10) as *mut u8;
  if *v1 != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
    v2 = *((v3 + 0x48) as *mut u8);
    if *v1 == 0x1 {
      *v1 = v4;
      return v2;
    }
  }
  else {
    *v1 = 0x1;
    v2 = *((v3 + 0x48) as *mut u8);
    if *v1 == 0x1 {
      *v1 = v4;
      return v2;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v3 + 0x10,0);
  return v2;
}
