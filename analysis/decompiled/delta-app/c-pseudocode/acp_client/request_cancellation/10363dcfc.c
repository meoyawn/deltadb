// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::request_cancellation::CancelRequestOnDrop>::disarm
// Address: 0x10363dcfc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCslNuI3ivjBNK_10acp_client20request_cancellationNtB4_19CancelRequestOnDrop6disarm(unsigned long *a0)
{
  long v1; // tmp_ldxn | x8
  long *v2; // x8
  
  v2 = (long *)*a0;
  if (v2) {
    v1 = *v2;
    *v2 = v1 + -1;
    LORelease();
    if (v1 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client20request_cancellation5StateEE9drop_slowB2c_();
    }
  }
  *a0 = 0;
  return;
}
