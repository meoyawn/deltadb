// Generated c pseudocode; not original source.
// Address: 0x10610e0f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client25clear_timeline_sync_state(void *a0,char (*a1)[16],char (*a2)[16]) // return-dupe x2
{
  char *v1; // x0 | x26
  long v2; // x11 | x25
  unsigned long *v3; // x9
  long v4; // x10 | x23
  unsigned long v5; // tmp
  unsigned char *v6; // tmp
  char v7 [16]; // q0 | stack - 0xa0
  long *v8; // stack - 0xa8 | x0 | x19
  long v9; // tmp_ldxn | x10 | x22 | x24 | x8
  int v10; // w0
  long *v11; // stack - 0xa8 | x0 | x19
  unsigned long v12; // x1
  unsigned long v13; // x1
  unsigned long v14; // x1
  unsigned long v15; // x1
  long v16; // x10 | x8
  unsigned char v17; // b2 | b8 | d8 | h8 | s8 | w10
  unsigned long v18; // x11 | x15 | x9
  unsigned char v19; // b0 | d0 | d1 | h0 | s0 | w12
  char v20; // w12
  unsigned long v21; // x12 | x9
  long v22; // x10 | x13 | x8
  unsigned long v23; // x13 | x24 | x9
  char v24; // wzr
  unsigned long v25; // d0 | x1
  unsigned long v26; // d0
  unsigned long v27; // d0 | x13 | x14 | x25
  unsigned char v28; // b1 | h2
  char v29 [16]; // d1 | q1 | x1:x0
  unsigned char v30; // h1 | s2
  unsigned char v31; // s1 | s2
  unsigned char v32; // d2 | s1
  unsigned char v33; // d1 | d2
  unsigned char v34; // d1 | d2
  unsigned char v35; // d1 | d2
  char v36 [16]; // q1 | stack - 0x90
  char v37 [16]; // q2 | stack - 0x80
  
  *(unsigned __int128 *)v29 = __RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client25clear_timeline_sync_state0EB1n_((long)a0 + 0x470);
  v25 = SUB168(*(unsigned __int128 *)v29,8);
  v11 = SUB168(*(unsigned __int128 *)v29,0);
  v9 = *(long *)*a1;
  v27 = ((unsigned long *)*a1)[1];
  v8 = v11;
  if (v11[5]) {
    v16 = 0;
    v18 = (v27 ^ ((unsigned long)(v9 * 0x517cc1b727220a95) >> 0x3b | v9 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v4 = v11[2];
    v23 = v11[3];
    v19 = v18 >> 0x39;
    v18 &= v23;
    v6 = (unsigned char *)(v4 + v18);
    v17 = *v6;
    v28 = v6[1];
    v30 = v6[2];
    v31 = v6[3];
    v32 = v6[4];
    v33 = v6[5];
    v34 = v6[6];
    v35 = v6[7];
    v21 = CONCAT17(-(v35 == v19),CONCAT16(-(v34 == v19),CONCAT15(-(v33 == v19),CONCAT14(-(v32 == v19),CONCAT13(-(v31 == v19),CONCAT12(-(v30 == v19),CONCAT11(-(v28 == v19),-(v17 == v19)))))))) & 0x8080808080808080;
label_10610e188:
    if (v21) {
      v5 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
      v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
      v22 = v4 + (v18 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v23) * -0x10;
      if (v27 == *(unsigned long *)(v22 + -8) && v9 == *(long *)(v22 + -0x10)) goto label_10610e210;
      v21 = v21 - 1 & v21;
      goto label_10610e188;
    }
    if (!(NEON_umaxv(CONCAT17(-(v35 == 0xff),CONCAT16(-(v34 == 0xff),CONCAT15(-(v33 == 0xff),CONCAT14(-(v32 == 0xff),CONCAT13(-(v31 == 0xff),CONCAT12(-(v30 == 0xff),CONCAT11(-(v28 == 0xff),-(v17 == 0xff)))))))),1) & 1)) {
      v16 += 8;
      v18 = v18 + v16 & v23;
      v6 = (unsigned char *)(v4 + v18);
      v17 = *v6;
      v28 = v6[1];
      v30 = v6[2];
      v31 = v6[3];
      v32 = v6[4];
      v33 = v6[5];
      v34 = v6[6];
      v35 = v6[7];
      v21 = CONCAT17(-(v35 == v19),CONCAT16(-(v34 == v19),CONCAT15(-(v33 == v19),CONCAT14(-(v32 == v19),CONCAT13(-(v31 == v19),CONCAT12(-(v30 == v19),CONCAT11(-(v28 == v19),-(v17 == v19)))))))) & 0x8080808080808080;
      goto label_10610e188;
    }
  }
  *(unsigned __int128 *)v37 = *a1;
  *(unsigned __int128 *)v7 = *a2;
  *(unsigned __int128 *)v36 = a2[1];
  v10 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBU_(&v11[6],v7);
  v25 = v12; // branch-flip
  if (v10) {
label_10610e210:
    v1 = &((char *)a0)[0x2b0];
    if (*v1) { // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x2b0,v25,0xffffffff);
      __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
      if (*v1 == '\x01') {
        *v1 = v24;
        v25 = v14;
        goto label_10610e23c;
      }
    }
    else {
      *v1 = '\x01';
      __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb((long)a0 + 0x2b8);
      if (*v1 == '\x01') {
        *v1 = v24;
        v25 = v13;
        goto label_10610e23c;
      }
    }
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0x2b0,0);
    v25 = v15;
    if (*(char *)((long)a0 + 0x420)) {
label_10610e50c:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x420,v25,0xffffffff);
      v16 = ((long *)a0)[0x88];
      goto label_10610e51c;
    }
    *(char *)((long)a0 + 0x420) = '\x01';
  }
  else {
label_10610e23c:
    if (*(char *)((long)a0 + 0x420)) goto label_10610e50c;
    *(char *)((long)a0 + 0x420) = '\x01';
  }
  v16 = ((long *)a0)[0x88];
label_10610e51c:
  if (v16) {
    v16 = 0;
    v23 = (v27 ^ ((unsigned long)(v9 * 0x517cc1b727220a95) >> 0x3b | v9 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v18 = ((unsigned long *)a0)[0x86];
    v17 = v23 >> 0x39;
    v22 = ((long *)a0)[0x85];
    v9 = *(long *)*a1;
    v4 = ((long *)*a1)[1];
    v21 = v23 & v18;
    *(unsigned long *)v29 = *(unsigned long *)(v22 + v21);
    *(unsigned long *)&v29[8] = 0;
    v27 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v17),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v17),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v17),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v17),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v17),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v17),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v17),-((unsigned char)*(unsigned long *)v29 == v17)))))))) & 0x8080808080808080;
label_10610e29c:
    if (!v27) {
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v29,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v29,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v29,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v29,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v29,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v29,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v29,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v29,0) == '\xff')))))))),1) & 1)) {
        v16 += 8;
        v21 = v21 + v16 & v18;
        *(unsigned long *)v29 = *(unsigned long *)(v22 + v21);
        *(unsigned long *)&v29[8] = 0;
        v27 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v17),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v17),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v17),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v17),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v17),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v17),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v17),-((unsigned char)*(unsigned long *)v29 == v17)))))))) & 0x8080808080808080;
        goto label_10610e29c;
      }
      goto label_10610e31c;
    }
    v5 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
    v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
    v2 = v22 + (v21 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v18) * -0x28;
    if (v4 != *(long *)(v2 + -0x20) || v9 != *(long *)(v2 + -0x28)) {
      v27 = v27 - 1 & v27;
      goto label_10610e29c;
    }
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client20OutgoingHistoryDeltaE6retainNCNvMsY_BH_NtBH_6Client25clear_timeline_sync_states_0EBJ_(v2 + -0x18,a2);
    if (!*(long *)(v2 + -8)) {
      v16 = 0;
      v21 = ((unsigned long *)a0)[0x86];
      v22 = ((long *)a0)[0x85];
      v23 &= v21;
      v6 = (unsigned char *)(v22 + v23);
      v28 = *v6;
      v30 = v6[1];
      v31 = v6[2];
      v32 = v6[3];
      v33 = v6[4];
      v34 = v6[5];
      v35 = v6[6];
      v19 = v6[7];
      v27 = CONCAT17(-(v19 == v17),CONCAT16(-(v35 == v17),CONCAT15(-(v34 == v17),CONCAT14(-(v33 == v17),CONCAT13(-(v32 == v17),CONCAT12(-(v31 == v17),CONCAT11(-(v30 == v17),-(v28 == v17)))))))) & 0x8080808080808080;
      goto label_10610e398;
    }
  }
label_10610e31c:
  v1 = &((char *)a0)[0x420];
  if (*v1 != '\x01') { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
    v9 = *v11;
    *v11 = v9 + -1;
    LORelease();
    if (v9 != 1)
      return;
  }
  else {
    *v1 = v24;
    v9 = *v11;
    *v11 = v9 + -1;
    LORelease();
    if (v9 != 1)
      return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v8);
  return;
label_10610e398:
  if (!v27) {
    if (!(NEON_umaxv(CONCAT17(-(v19 == 0xff),CONCAT16(-(v35 == 0xff),CONCAT15(-(v34 == 0xff),CONCAT14(-(v33 == 0xff),CONCAT13(-(v32 == 0xff),CONCAT12(-(v31 == 0xff),CONCAT11(-(v30 == 0xff),-(v28 == 0xff)))))))),1) & 1)) {
      v16 += 8;
      v23 = v23 + v16 & v21;
      v6 = (unsigned char *)(v22 + v23);
      v28 = *v6;
      v30 = v6[1];
      v31 = v6[2];
      v32 = v6[3];
      v33 = v6[4];
      v34 = v6[5];
      v35 = v6[6];
      v19 = v6[7];
      v27 = CONCAT17(-(v19 == v17),CONCAT16(-(v35 == v17),CONCAT15(-(v34 == v17),CONCAT14(-(v33 == v17),CONCAT13(-(v32 == v17),CONCAT12(-(v31 == v17),CONCAT11(-(v30 == v17),-(v28 == v17)))))))) & 0x8080808080808080;
      goto label_10610e398;
    }
    goto label_10610e31c;
  }
  v18 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
  v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
  v18 = v23 + ((unsigned long)LZCOUNT(v18 >> 0x20 | v18 << 0x20) >> 3) & v21;
  v2 = v22 + v18 * -0x28;
  if (v4 == *(long *)(v2 + -0x20) && v9 == *(long *)(v2 + -0x28)) {
    v9 = ((long)(v18 * 0x28) >> 3) * -0x3333333333333333;
    v3 = (unsigned long *)(v22 + (v9 - 8U & v21));
    v25 = *v3;
    v26 = *(unsigned long *)(v22 + v9);
    v27 = CONCAT17(-((char)((unsigned long)v26 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v26 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v26 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v26 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v26 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v26 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v26 >> 8) == '\xff'),-((char)v26 == '\xff'))))))));
    v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
    v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
    v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
    v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
    v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
    if (8 <= ((unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v25 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v25 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v25 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v25 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v25 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v25 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v25 >> 8) == '\xff'),-((char)v25 == '\xff'))))))))) >> 3)) // branch-flip
      v20 = 0x80;
    else {
      ((long *)a0)[0x87] = ((long *)a0)[0x87] + 1;
      v20 = 0xff;
    }
    *(char *)(v22 + v9) = v20;
    *(char *)&v3[1] = v20;
    ((long *)a0)[0x88] = ((long *)a0)[0x88] + -1;
    if ((unsigned long)(*(long *)(v2 + -0x18) - 1U) <= 0xfffffffffffffffd)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v2 + -0x10),*(long *)(v2 + -0x18) << 6,8);
    goto label_10610e31c;
  }
  v27 = v27 - 1 & v27;
  goto label_10610e398;
}
