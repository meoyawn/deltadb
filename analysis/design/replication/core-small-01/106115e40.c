// Generated c pseudocode; not original source.
// Address: 0x106115e40; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs_NtNtCs3D23YHuNlAj_7deltadb6client29history_wide_connection_stateNtB4_33HistoryWideConnectionStateChanges9mark_seen(long *a0) // return-dupe
{
  long *v1; // x10
  long *v2; // stack - 0x28 | x0 | x20 | x8
  long v3; // tmp_ldxn | x8
  long *v4; // stack - 0x28 | x0 | x20
  long *v5; // x1
  unsigned __int128 v6; // x1:x0
  
  v2 = (long *)(*a0 + 0x10);
  v6 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECs3D23YHuNlAj_7deltadb(&v2);
  v5 = SUB168(v6,8);
  v4 = SUB168(v6,0);
  if (v5) {
    v3 = *v4;
    *v4 = v3 + 1;
    if (v3 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x106115f80))(); // jump-as-call, return-dupe
      return;
    }
    v1 = (long *)*v5;
    if (v1 == &v4[2])
      *v5 = 3;
    if (v1 != &v4[2]) {
      v3 = *v4;
      *v4 = v3 + -1;
      LORelease();
      if (v3 == 1) {
        DataMemoryBarrier(2,1);
        v2 = v4;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEE9drop_slowCs3D23YHuNlAj_7deltadb(&v2);
      }
    }
  }
  a0[2] = v4[2];
  v3 = *v4;
  *v4 = v3 + -1;
  LORelease();
  if (v3 == 1) {
    DataMemoryBarrier(2,1);
    v2 = v4;
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersioneduEE9drop_slowCs3D23YHuNlAj_7deltadb(&v2);
  }
  v2 = (long *)(a0[3] + 0x10);
  v6 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedIB1K_INtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB43_(&v2);
  v5 = SUB168(v6,8);
  v4 = SUB168(v6,0);
  if (v5) {
    v3 = *v4;
    *v4 = v3 + 1;
    if (v3 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x106115f80))();
      return;
    }
    v1 = (long *)*v5;
    if (v1 == &v4[2])
      *v5 = 3;
    if (v1 != &v4[2]) {
      v3 = *v4;
      *v4 = v3 + -1;
      LORelease();
      if (v3 == 1) {
        DataMemoryBarrier(2,1);
        v2 = v4;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedIBx_INtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEEE9drop_slowB2r_(&v2);
      }
    }
  }
  a0[5] = v4[3];
  v3 = *v4;
  *v4 = v3 + -1;
  LORelease();
  if (v3 != 1)
    return;
  DataMemoryBarrier(2,1);
  v2 = v4;
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedIBx_INtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEEE9drop_slowB2r_(&v2);
  return;
}
