// Generated c pseudocode; not original source.
// Address: 0x10610f5b4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client27insert_timeline_reload_flag(long a0,unsigned long a1)
{
  long *v1; // stack - 0x28 | x0 | x20
  long v2; // tmp_ldxn | x8
  unsigned int v3; // w0 | w19
  long *v4; // x0 | x20
  
  v4 = (long *)__RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client27insert_timeline_reload_flag0EB1n_(a0 + 0x470);
  v1 = v4;
  v3 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBU_(&v4[6],a1);
  v2 = *v4;
  *v4 = v2 + -1;
  LORelease();
  if (v2 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v1);
  }
  return v3 ^ 1;
}
