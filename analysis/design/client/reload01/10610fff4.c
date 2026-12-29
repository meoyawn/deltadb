// Generated c pseudocode; not original source.
// Address: 0x10610fff4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client28note_history_requires_reload(void *a0,char (*a1)[16])
{
  char *v1; // x21
  unsigned long v2; // x14
  long v3; // x12
  unsigned long v4; // x11
  unsigned long v5; // tmp
  bool v6; // tmp
  char v7 [16]; // q0 | stack - 0x50 | x10 | x9
  long *v8; // stack - 0x58 | x0
  long *v9; // stack - 0x50 | x0 | x21
  unsigned long v10; // x1
  unsigned long v11; // x1
  long v12; // tmp_ldxn | x8
  unsigned long v13; // x13
  unsigned char v14; // b0 | d0 | h0 | s0 | w14
  long v15; // x15
  char v16; // wzr
  unsigned long v17; // d2
  unsigned __int128 v18; // x1:x0
  unsigned long v19; // stack - 0x40
  
  *(unsigned __int128 *)v7 = *a1;
  v18 = __RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client26insert_history_reload_flag0EB1n_((long)a0 + 0x470,v7);
  v11 = SUB168(v18,8);
  v8 = SUB168(v18,0);
  if (v8[5]) {
    v12 = 0;
    v13 = (*(unsigned long *)&v7[8] ^ ((unsigned long)(*(unsigned long *)v7 * 0x517cc1b727220a95) >> 0x3b | *(unsigned long *)v7 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v3 = v8[2];
    v4 = v8[3];
    v14 = v13 >> 0x39;
    v13 &= v4;
    v17 = *(unsigned long *)(v3 + v13);
    v2 = CONCAT17(-((unsigned char)((unsigned long)v17 >> 0x38) == v14),CONCAT16(-((unsigned char)((unsigned long)v17 >> 0x30) == v14),CONCAT15(-((unsigned char)((unsigned long)v17 >> 0x28) == v14),CONCAT14(-((unsigned char)((unsigned long)v17 >> 0x20) == v14),CONCAT13(-((unsigned char)((unsigned long)v17 >> 0x18) == v14),CONCAT12(-((unsigned char)((unsigned long)v17 >> 0x10) == v14),CONCAT11(-((unsigned char)((unsigned long)v17 >> 8) == v14),-((unsigned char)v17 == v14)))))))) & 0x8080808080808080;
label_106110078:
    if (v2) {
      v5 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
      v15 = v3 + (v13 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v4) * -0x10;
      if (*(unsigned long *)&v7[8] == *(unsigned long *)(v15 + -8) && *(unsigned long *)v7 == *(long *)(v15 + -0x10)) {
        v6 = 1;
        v12 = *v8;
        *v8 = v12 + -1;
        LORelease();
        goto label_1061100f0;
      }
      v2 = v2 - 1 & v2;
      goto label_106110078;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v17 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v17 >> 8) == '\xff'),-((char)v17 == '\xff')))))))),1) & 1)) {
      v12 += 8;
      v13 = v13 + v12 & v4;
      v17 = *(unsigned long *)(v3 + v13);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v17 >> 0x38) == v14),CONCAT16(-((unsigned char)((unsigned long)v17 >> 0x30) == v14),CONCAT15(-((unsigned char)((unsigned long)v17 >> 0x28) == v14),CONCAT14(-((unsigned char)((unsigned long)v17 >> 0x20) == v14),CONCAT13(-((unsigned char)((unsigned long)v17 >> 0x18) == v14),CONCAT12(-((unsigned char)((unsigned long)v17 >> 0x10) == v14),CONCAT11(-((unsigned char)((unsigned long)v17 >> 8) == v14),-((unsigned char)v17 == v14)))))))) & 0x8080808080808080;
      goto label_106110078;
    }
  }
  v6 = 0;
  v12 = *v8;
  *v8 = v12 + -1;
  LORelease();
label_1061100f0:
  if (v12 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v8);
    v11 = v10;
  }
  if (v6)
    return;
  v1 = &((char *)a0)[0x2b0];
  if (*v1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x2b0,v11,0xffffffff);
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
    if (*v1 == '\x01') {
      *v1 = v16;
label_106110144:
      v9 = (long *)__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21existing_history_sync(a0,a1);
      goto label_106110150;
    }
  }
  else {
    *v1 = '\x01';
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
    if (*v1 == '\x01') {
      *v1 = v16;
      goto label_106110144;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0x2b0,0);
  v9 = (long *)__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21existing_history_sync(a0,a1);
label_106110150:
  if (v9) {
    *(unsigned long *)v7 = (unsigned long)v9;
    __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels12request_sync(&v9[2]);
    v12 = *v9;
    *v9 = v12 + -1;
    LORelease();
    if (v12 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(v7);
    }
  }
  *(unsigned __int128 *)v7 = ZEXT816(8) << 0x40;
  v19 = 0;
  __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client30notify_history_remote_advanced(a0,a1,v7);
  return;
}
