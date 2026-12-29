// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::request_cancellation::CancelRequestOnDrop>::disarm
// Address: 0x10363dcfc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client20request_cancellationNtB4_19CancelRequestOnDrop6disarm(mut a0: *mut u64)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut i64; // x8
  
  v2 = *a0 as *mut i64;
  if v2 != core::ptr::null_mut__ {
    v1 = *v2;
    *v2 = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client20request_cancellation5StateEE9drop_slowB2c_();
    }
  }
  *a0 = 0;
  return;
}
