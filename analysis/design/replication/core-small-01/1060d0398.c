// Generated c pseudocode; not original source.
// Address: 0x1060d0398; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb6client29history_wide_connection_stateNtB5_23HistoryWideRemoteStates6update(long *a0,long *a1,char (*a2)[16],char (*a3)[16]) // return-dupe x5
{
  long v1; // x13
  unsigned long *v2; // x10
  unsigned long v3; // x16
  long v4; // x8
  unsigned long v5; // x11
  unsigned char *v6; // tmp
  char v7 [16]; // q1 | stack - 0x70
  unsigned long v8; // stack - 0xa8 | x0 | x21
  long v9; // stack - 0xa0 | x25
  char v10 [16]; // q0 | stack - 0x80
  int v11; // w0 | w24
  char (*v12)[16]; // x0
  void *v13; // pc | x8
  long v14; // x9
  char v15; // w11
  long v16; // x12
  unsigned long v17; // x13 | x15
  unsigned char v18; // b0 | d0 | h0 | s0 | w14
  unsigned long v19; // x17
  unsigned long v20; // d0
  unsigned long v21; // d0
  unsigned long v22; // d0 | x10 | x12
  char v23 [16]; // d0 | q0 | stack - 0xb0
  unsigned char v24; // b2
  unsigned char v25; // h2
  unsigned char v26; // s2
  unsigned char v27; // s2
  unsigned char v28; // d2
  unsigned char v29; // d2
  unsigned char v30; // d2
  unsigned char v31; // d2
  unsigned long *v32; // stack - 0xc0 | x26 | x8
  void *v33; // stack - 0xb8 | x1 | x22
  unsigned long v34; // stack - 0xb0 | x2 | x23 | x9
  void *v35; // stack - 0x98 | stack - 0xb8 | x1 | x20 | x22
  unsigned long v36; // stack - 0x90 | stack - 0xb0 | x2 | x20 | x23 | x9
  unsigned long v37; // stack - 0x88 | stack - 0xa8 | x0 | x21
  char v38 [16]; // q2 | stack - 0x60
  
  v14 = *(long *)*a2;
  v22 = ((unsigned long *)*a2)[1];
  if (v22 == a1[1] && v14 == *a1) {
    if (!*(long *)*a3)
      return;
    (**(void **)(*(long *)*a3 + 0x20))(*(unsigned long *)&a3[1][8],((unsigned long *)*a3)[1],*(unsigned long *)a3[1]); // jump-as-call
    return;
  }
  if (!*(long *)*a3) {
    v16 = 0;
    v17 = (v22 ^ ((unsigned long)(v14 * 0x517cc1b727220a95) >> 0x3b | v14 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v4 = *a0;
    v5 = a0[1];
    v18 = v17 >> 0x39;
    v17 &= v5;
    v6 = (unsigned char *)(v4 + v17);
    v24 = *v6;
    v25 = v6[1];
    v26 = v6[2];
    v27 = v6[3];
    v28 = v6[4];
    v29 = v6[5];
    v30 = v6[6];
    v31 = v6[7];
    v3 = CONCAT17(-(v31 == v18),CONCAT16(-(v30 == v18),CONCAT15(-(v29 == v18),CONCAT14(-(v28 == v18),CONCAT13(-(v27 == v18),CONCAT12(-(v26 == v18),CONCAT11(-(v25 == v18),-(v24 == v18)))))))) & 0x8080808080808080;
    while( true ) {
      if (!v3) {
        if (!(NEON_umaxv(CONCAT17(-(v31 == 0xff),CONCAT16(-(v30 == 0xff),CONCAT15(-(v29 == 0xff),CONCAT14(-(v28 == 0xff),CONCAT13(-(v27 == 0xff),CONCAT12(-(v26 == 0xff),CONCAT11(-(v25 == 0xff),-(v24 == 0xff)))))))),1) & 1)) {
          v16 += 8;
          v17 = v17 + v16 & v5;
          v6 = (unsigned char *)(v4 + v17);
          v24 = *v6;
          v25 = v6[1];
          v26 = v6[2];
          v27 = v6[3];
          v28 = v6[4];
          v29 = v6[5];
          v30 = v6[6];
          v31 = v6[7];
          v3 = CONCAT17(-(v31 == v18),CONCAT16(-(v30 == v18),CONCAT15(-(v29 == v18),CONCAT14(-(v28 == v18),CONCAT13(-(v27 == v18),CONCAT12(-(v26 == v18),CONCAT11(-(v25 == v18),-(v24 == v18)))))))) & 0x8080808080808080;
          continue;
        }
        return;
      }
      v19 = (v3 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v3 >> 7 & 0xff00ff00ff00ff) << 8;
      v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
      v19 = v17 + ((unsigned long)LZCOUNT(v19 >> 0x20 | v19 << 0x20) >> 3) & v5;
      v1 = v4 + v19 * -0x30;
      if (v22 == *(unsigned long *)(v1 + -0x28) && v14 == *(long *)(v1 + -0x30)) {
        v14 = ((long)(v19 * 0x30) >> 4) * -0x5555555555555555;
        v2 = (unsigned long *)(v4 + (v14 - 8U & v5));
        v20 = *v2;
        v21 = *(unsigned long *)(v4 + v14);
        v22 = CONCAT17(-((char)((unsigned long)v21 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v21 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v21 >> 8) == '\xff'),-((char)v21 == '\xff'))))))));
        v22 = (v22 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v22 & 0x5555555555555555) << 1;
        v22 = (v22 & 0xcccccccccccccccc) >> 2 | (v22 & 0x3333333333333333) << 2;
        v22 = (v22 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v22 & 0xf0f0f0f0f0f0f0f) << 4;
        v22 = (v22 & 0xff00ff00ff00ff00) >> 8 | (v22 & 0xff00ff00ff00ff) << 8;
        v22 = (v22 & 0xffff0000ffff0000) >> 0x10 | (v22 & 0xffff0000ffff) << 0x10;
        if (8 <= ((unsigned long)LZCOUNT(v22 >> 0x20 | v22 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v20 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v20 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v20 >> 8) == '\xff'),-((char)v20 == '\xff'))))))))) >> 3)) // branch-flip
          v15 = 0x80;
        else {
          a0[2] = a0[2] + 1;
          v15 = 0xff;
        }
        *(char *)(v4 + v14) = v15;
        *(char *)&v2[1] = v15;
        a0[3] = a0[3] + -1;
        if (!*(long *)(v1 + -0x20))
          return;
        v35 = *(void **)(v1 + -0x18);
        v36 = *(unsigned long *)(v1 + -0x10);
        v37 = *(unsigned long *)(v1 + -8);
        v13 = *(void **)(*(long *)(v1 + -0x20) + 0x20);
        goto label_1060d062c;
      }
      v3 = v3 - 1 & v3;
    }
  }
  *(unsigned __int128 *)v23 = a3[1];
  v32 = SUB168(*a3,0);
  v33 = SUB168(*a3,8);
  v34 = SUB168(*(unsigned __int128 *)v23,0);
  (*(void *)*v32)(v7,&v8,v33,v34);
  *(unsigned __int128 *)v10 = *a2;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v9,a0,v10,v7);
  v8 = SUB168(*(unsigned __int128 *)v23,8);
  if (v9) { // branch-flip
    if (v32) {
      if (v36 == v34) {
        v11 = memcmp(v35,v33,v34);
        (*(void *)v32[4])(v8,v33,v34);
        (**(void **)(v9 + 0x20))(v37,v35,v34);
        if (!v11)
          return;
        goto label_1060d0630;
      }
      (*(void *)v32[4])(v8);
    }
    v13 = *(void **)(v9 + 0x20);
  }
  else {
    if (!v32)
      return;
    v13 = (void *)v32[4];
    v37 = v8;
    v35 = v33;
    v36 = v34;
  }
label_1060d062c:
  (*v13)(v37,v35,v36);
label_1060d0630:
  __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB25_5clone5Clone5cloneBO_(v7,a0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  if (v12) {
    *(unsigned long *)&v23[8] = 1;
    *(unsigned long *)v23 = 1;
    *v12 = *(unsigned __int128 *)v23;
    v12[1] = *(unsigned __int128 *)v7;
    v12[2] = *(unsigned __int128 *)v38;
    __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE4sendB2j_(&a0[4],v12);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
