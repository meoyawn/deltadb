// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::remote_sync_signal::RoundSignal>::receiver
// Address: 0x1062f6880; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs3D23YHuNlAj_7deltadb18remote_sync_signalNtB4_11RoundSignal8receiver(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: *mut i64; // x10
  let mut v2: i64; // d0 | stack - 0x40 | x8
  let mut v3: *mut i64; // stack - 0x28 | x0 | x20 | x8
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut i64; // stack - 0x28 | x0 | x20
  let mut v6: *mut i64; // x1
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: i64; // q0 | stack - 0x38
  let mut v9: i64; // stack - 0x30 | x8
  
  __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeBN_(&mut v2,a1,*((a1 as i64 + 0x10) as *mut u64));
  v3 = (v2 + 0x10) as *mut i64;
  v7 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB33_(&mut v3);
  v6 = SUB168(v7,8);
  v5 = SUB168(v7,0);
  if v6 != core::ptr::null_mut__ {
    v4 = *v5;
    *v5 = v4 + 1;
    if v4 < 0 {
      (*(SoftwareBreakpoint(1,0x1062f694c) as *mut *const ()))(); // jump-as-call
      return;
    }
    v1 = *v6 as *mut i64;
    if v1 == &mut v5[2] {
      *v6 = 3;
    }
    if v1 != &mut v5[2] {
      v4 = *v5;
      *v5 = v4 + -1;
      LORelease();
      if v4 == 1 {
        DataMemoryBarrier(2,1);
        v3 = v5;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundEE9drop_slowB1s_(&mut v3);
      }
    }
  }
  v9 = v5[2];
  v4 = *v5;
  *v5 = v4 + -1;
  LORelease();
  if v4 == 1 {
    DataMemoryBarrier(2,1);
    v3 = v5;
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundEE9drop_slowB1s_(&mut v3);
  }
  *a0 = v2;
  a0[1] = v8;
  a0[2] = v9;
  return;
}
