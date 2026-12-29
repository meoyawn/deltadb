// Generated c pseudocode; not original source.
// Address: 0x10610d7e4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client24clear_history_sync_state(void *a0,long *a1) // return-dupe x2
{
  char *v1; // x0 | x25
  unsigned long *v2; // x9
  char v3; // w8
  int v4; // tmp
  long *v5; // stack - 0x58 | x0 | x21
  long *v6; // stack - 0x58 | x0 | x21
  unsigned long v7; // x1
  unsigned long v8; // x1
  unsigned long v9; // x1
  long v10; // d0 | x10 | x12 | x8
  long v11; // d0 | x10 | x8
  long *v12; // x8 | x9
  long v13; // tmp_ldxn | x24 | x8 | x9
  long *v14; // x9
  long *v15; // x9
  char v16; // w10 | w11
  unsigned char v17; // b0 | d0 | h0 | s0 | w11 | w12 | w13
  unsigned long v18; // x11 | x17
  unsigned long v19; // x12 | x13 | x9
  unsigned long v20; // x12
  unsigned long v21; // d0 | x11 | x12 | x13 | x14 | x16
  unsigned long v22; // x12 | x15 | x23
  long v23; // x13 | x15
  char v24; // wzr
  unsigned long v25; // d0 | d2 | x1
  unsigned long v26; // d0 | d2
  unsigned __int128 v27; // x1:x0
  
  if (*(char *)((long)a0 + 0x4a0)) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x4a0,a1,0xffffffff);
  else {
    *(char *)((long)a0 + 0x4a0) = '\x01';
  }
  v13 = 0;
  v11 = *a1;
  v22 = a1[1];
  v19 = (v22 ^ ((unsigned long)(v11 * 0x517cc1b727220a95) >> 0x3b | v11 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v18 = ((unsigned long *)a0)[0x96];
  v10 = ((long *)a0)[0x95];
  v17 = v19 >> 0x39;
  v19 &= v18;
  v25 = *(unsigned long *)(v10 + v19);
  v21 = CONCAT17(-((unsigned char)((unsigned long)v25 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v25 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v25 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v25 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v25 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v25 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v25 >> 8) == v17),-((unsigned char)v25 == v17)))))))) & 0x8080808080808080;
label_10610d86c:
  if (!v21) {
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v25 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v25 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v25 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v25 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v25 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v25 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v25 >> 8) == '\xff'),-((char)v25 == '\xff')))))))),1) & 1)) {
      v13 += 8;
      v19 = v19 + v13 & v18;
      v25 = *(unsigned long *)(v10 + v19);
      v21 = CONCAT17(-((unsigned char)((unsigned long)v25 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v25 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v25 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v25 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v25 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v25 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v25 >> 8) == v17),-((unsigned char)v25 == v17)))))))) & 0x8080808080808080;
      goto label_10610d86c;
    }
    goto label_10610d944;
  }
  v20 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
  v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
  v20 = v19 + ((unsigned long)LZCOUNT(v20 >> 0x20 | v20 << 0x20) >> 3) & v18;
  v23 = v10 + v20 * -0x10;
  if (v22 != *(unsigned long *)(v23 + -8) || v11 != *(long *)(v23 + -0x10)) {
    v21 = v21 - 1 & v21;
    goto label_10610d86c;
  }
  v2 = (unsigned long *)(v10 + (v20 - 8 & v18));
  v25 = *v2;
  v26 = *(unsigned long *)(v10 + v20);
  v21 = CONCAT17(-((char)((unsigned long)v26 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v26 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v26 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v26 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v26 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v26 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v26 >> 8) == '\xff'),-((char)v26 == '\xff'))))))));
  v21 = (v21 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v21 & 0x5555555555555555) << 1;
  v21 = (v21 & 0xcccccccccccccccc) >> 2 | (v21 & 0x3333333333333333) << 2;
  v21 = (v21 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v21 & 0xf0f0f0f0f0f0f0f) << 4;
  v21 = (v21 & 0xff00ff00ff00ff00) >> 8 | (v21 & 0xff00ff00ff00ff) << 8;
  v21 = (v21 & 0xffff0000ffff0000) >> 0x10 | (v21 & 0xffff0000ffff) << 0x10;
  if (8 <= ((unsigned long)LZCOUNT(v21 >> 0x20 | v21 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v25 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v25 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v25 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v25 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v25 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v25 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v25 >> 8) == '\xff'),-((char)v25 == '\xff'))))))))) >> 3)) // branch-flip
    v16 = 0x80;
  else {
    ((long *)a0)[0x97] = ((long *)a0)[0x97] + 1;
    v16 = 0xff;
  }
  *(char *)(v10 + v20) = v16;
  *(char *)&v2[1] = v16;
  ((long *)a0)[0x98] = ((long *)a0)[0x98] + -1;
label_10610d944:
  if (*(char *)((long)a0 + 0x4a0) != '\x01') // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0x4a0,0);
  else {
    *(char *)((long)a0 + 0x4a0) = v24;
  }
  v27 = __RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client24clear_history_sync_state0EB1n_((long)a0 + 0x470,a1);
  v25 = SUB168(v27,8);
  v6 = SUB168(v27,0);
  v13 = *a1;
  v5 = v6;
  if (v6[5]) {
    v11 = 0;
    v18 = (v22 ^ ((unsigned long)(v13 * 0x517cc1b727220a95) >> 0x3b | v13 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v10 = v6[2];
    v19 = v6[3];
    v17 = v18 >> 0x39;
    v18 &= v19;
    v26 = *(unsigned long *)(v10 + v18);
    v21 = CONCAT17(-((unsigned char)((unsigned long)v26 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v26 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v26 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v26 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v26 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v26 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v26 >> 8) == v17),-((unsigned char)v26 == v17)))))))) & 0x8080808080808080;
label_10610d9ac:
    if (v21) {
      v20 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
      v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
      v23 = v10 + (v18 + ((unsigned long)LZCOUNT(v20 >> 0x20 | v20 << 0x20) >> 3) & v19) * -0x10;
      if (v22 == *(unsigned long *)(v23 + -8) && v13 == *(long *)(v23 + -0x10)) goto label_10610da88;
      v21 = v21 - 1 & v21;
      goto label_10610d9ac;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v26 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v26 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v26 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v26 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v26 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v26 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v26 >> 8) == '\xff'),-((char)v26 == '\xff')))))))),1) & 1)) {
      v11 += 8;
      v18 = v18 + v11 & v19;
      v26 = *(unsigned long *)(v10 + v18);
      v21 = CONCAT17(-((unsigned char)((unsigned long)v26 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v26 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v26 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v26 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v26 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v26 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v26 >> 8) == v17),-((unsigned char)v26 == v17)))))))) & 0x8080808080808080;
      goto label_10610d9ac;
    }
  }
  v12 = (long *)v6[6];
  v14 = &v12[1];
  v11 = *v12;
  v21 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
  v11 = v6[9];
  do {
    if (!v11) goto label_10610dab4;
    while (!v21) {
      v15 = &v14[1];
      v10 = *v14;
      v12 = &v12[-0x30];
      v21 = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
      v14 = v15;
    }
    v19 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
    v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
    v21 = v21 - 1 & v21;
    v4 = (unsigned long)LZCOUNT(v19 >> 0x20 | v19 << 0x20) >> 3;
    v11 -= 1;
  } while (v12[-v4 * 6L + -1] != v22 || v12[-v4 * 6L + -2] != v13);
label_10610da88:
  v1 = &((char *)a0)[0x2b0];
  if (*v1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x2b0,v25,0xffffffff);
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
    if (*v1 != '\x01') {
label_10610dcc4:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0x2b0,0);
      v3 = *(char *)((long)a0 + 0x420);
      v25 = v9;
      if (!v3)
        *(char *)((long)a0 + 0x420) = '\x01';
      goto label_10610dce4;
    }
    *v1 = v24;
    v25 = v8;
  }
  else {
    *v1 = '\x01';
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
    if (*v1 != '\x01') goto label_10610dcc4;
    *v1 = v24;
    v25 = v7;
  }
label_10610dab4:
  v3 = *(char *)((long)a0 + 0x420);
  if (!v3)
    *(char *)((long)a0 + 0x420) = '\x01';
label_10610dce4:
  if (v3)
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x420,v25,0xffffffff);
  v11 = 0;
  v22 = (v22 ^ ((unsigned long)(v13 * 0x517cc1b727220a95) >> 0x3b | v13 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v19 = ((unsigned long *)a0)[0x86];
  v13 = ((long *)a0)[0x85];
  v17 = v22 >> 0x39;
  v22 &= v19;
  v25 = *(unsigned long *)(v13 + v22);
  v21 = CONCAT17(-((unsigned char)((unsigned long)v25 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v25 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v25 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v25 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v25 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v25 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v25 >> 8) == v17),-((unsigned char)v25 == v17)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v21) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v25 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v25 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v25 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v25 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v25 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v25 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v25 >> 8) == '\xff'),-((char)v25 == '\xff')))))))),1) & 1)) {
        v11 += 8;
        v22 = v22 + v11 & v19;
        v25 = *(unsigned long *)(v13 + v22);
        v21 = CONCAT17(-((unsigned char)((unsigned long)v25 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v25 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v25 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v25 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v25 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v25 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v25 >> 8) == v17),-((unsigned char)v25 == v17)))))))) & 0x8080808080808080;
        continue;
      }
      goto label_10610dc1c;
    }
    v18 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
    v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
    v18 = v22 + ((unsigned long)LZCOUNT(v18 >> 0x20 | v18 << 0x20) >> 3) & v19;
    v10 = v13 + v18 * -0x28;
    if (a1[1] == *(long *)(v10 + -0x20) && *a1 == *(long *)(v10 + -0x28)) {
      v11 = ((long)(v18 * 0x28) >> 3) * -0x3333333333333333;
      v2 = (unsigned long *)(v13 + (v11 - 8U & v19));
      v25 = *v2;
      v26 = *(unsigned long *)(v13 + v11);
      v21 = CONCAT17(-((char)((unsigned long)v26 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v26 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v26 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v26 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v26 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v26 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v26 >> 8) == '\xff'),-((char)v26 == '\xff'))))))));
      v21 = (v21 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v21 & 0x5555555555555555) << 1;
      v21 = (v21 & 0xcccccccccccccccc) >> 2 | (v21 & 0x3333333333333333) << 2;
      v21 = (v21 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v21 & 0xf0f0f0f0f0f0f0f) << 4;
      v21 = (v21 & 0xff00ff00ff00ff00) >> 8 | (v21 & 0xff00ff00ff00ff) << 8;
      v21 = (v21 & 0xffff0000ffff0000) >> 0x10 | (v21 & 0xffff0000ffff) << 0x10;
      if (8 <= ((unsigned long)LZCOUNT(v21 >> 0x20 | v21 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v25 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v25 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v25 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v25 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v25 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v25 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v25 >> 8) == '\xff'),-((char)v25 == '\xff'))))))))) >> 3)) // branch-flip
        v16 = 0x80;
      else {
        ((long *)a0)[0x87] = ((long *)a0)[0x87] + 1;
        v16 = 0xff;
      }
      *(char *)(v13 + v11) = v16;
      *(char *)&v2[1] = v16;
      ((long *)a0)[0x88] = ((long *)a0)[0x88] + -1;
      if ((unsigned long)(*(long *)(v10 + -0x18) - 1U) <= 0xfffffffffffffffd)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v10 + -0x10),*(long *)(v10 + -0x18) << 6,8);
label_10610dc1c:
      v1 = &((char *)a0)[0x420];
      if (*v1 != '\x01') { // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
        v13 = *v6;
        *v6 = v13 + -1;
        LORelease();
        if (v13 != 1)
          return;
      }
      else {
        *v1 = v24;
        v13 = *v6;
        *v6 = v13 + -1;
        LORelease();
        if (v13 != 1)
          return;
      }
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v5);
      return;
    }
    v21 = v21 - 1 & v21;
  }
}
