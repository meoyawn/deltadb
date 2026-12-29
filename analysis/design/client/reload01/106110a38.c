// Generated c pseudocode; not original source.
// Address: 0x106110a38; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client29note_timeline_requires_reload(void *a0,char (*a1)[16],char (*a2)[16])
{
  char *v1; // x21
  char v2 [16]; // stack - 0x58 | x1:x0
  char v3 [16]; // q0 | stack - 0x70
  long *v4; // stack - 0x38 | x0 | x22
  long v5; // tmp_ldxn | x8
  long *v6; // stack - 0x70 | x0 | x21 | x22
  unsigned long v7; // x1
  unsigned long v8; // x1
  char v9; // wzr
  char v10 [16]; // q1 | stack - 0x60
  char v11 [16]; // q2 | stack - 0x50
  
  *(unsigned __int128 *)v11 = *a1;
  *(unsigned __int128 *)v3 = *a2;
  *(unsigned __int128 *)v10 = a2[1];
  v6 = (long *)__RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client27insert_timeline_reload_flag0EB1n_((long)a0 + 0x470,v3);
  v4 = v6;
  *(unsigned __int128 *)v2 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBU_(&v6[6],v3);
  v7 = SUB168(*(unsigned __int128 *)v2,8);
  v5 = *v6;
  *v6 = v5 + -1;
  LORelease();
  if (v5 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v4);
    v7 = v8;
  }
  if (SUB168(*(unsigned __int128 *)v2,0) & 1)
    return;
  v1 = &((char *)a0)[0x2b0];
  if (*v1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x2b0,v7,0xffffffff);
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
    if (*v1 == '\x01') {
      *v1 = v9;
label_106110aec:
      v6 = (long *)__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21existing_history_sync(a0,a1);
      goto label_106110b90;
    }
  }
  else {
    *v1 = '\x01';
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
    if (*v1 == '\x01') {
      *v1 = v9;
      goto label_106110aec;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0x2b0,0);
  v6 = (long *)__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21existing_history_sync(a0,a1);
label_106110b90:
  if (v6) {
    *(unsigned long *)v3 = (unsigned long)v6;
    __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels12request_sync(&v6[2]);
    v5 = *v6;
    *v6 = v5 + -1;
    LORelease();
    if (v5 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(v3);
    }
  }
  *(unsigned __int128 *)v3 = ZEXT816(8) << 0x40;
  *(unsigned long *)&v2[8] = 0;
  *(unsigned long *)v2 = *(unsigned long *)&v10[8];
  *(unsigned __int128 *)v10 = *(unsigned __int128 *)v2 << 0x40;
  __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client30notify_history_remote_advanced(a0,a1,v3);
  return;
}
