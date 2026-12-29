// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::connection_log::ConnectionLog>::clear
// Address: 0x10365cb94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog5clear(mut a0: *mut i64, mut a1: u64)
{
  let mut v1: i64; // x1
  let mut v2: *mut u8; // x0
  let mut v3: i64; // x19
  let mut v4: u8; // wzr
  
  v3 = *a0;
  if *((v3 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
  }
  else {
    *((v3 + 0x10) as *mut u8) = 0x1;
  }
  __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeINtNtB9_4sync3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordEE8truncateB1q_(v3 + 0x18,0);
  *((v3 + 0x28) as *mut u64) = 0;
  *((v3 + 0x68) as *mut u64) = 0;
  v1 = *((v3 + 0x80) as *mut i64) + 1;
  *((v3 + 0x80) as *mut i64) = v1;
  if __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderyE4sendCslNuI3ivjBNK_10acp_client(v3 + 0x48,v1) != 0 { // branch-flip
    v2 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_internal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,0x9f,0x1096f33c0) as *mut u8;
  }
  else {
    v2 = (v3 + 0x10) as *mut u8;
    if *v2 == 0x1 {
      *v2 = v4;
      return;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0); // tail-call
  return;
}
