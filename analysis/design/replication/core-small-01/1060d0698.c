// Generated c pseudocode; not original source.
// Address: 0x1060d0698; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb6client29history_wide_connection_stateNtB5_23HistoryWideRemoteStates7replace(char (*a0)[16],long *a1,char (*a2)[16]) // return-dupe
{
  unsigned long *v1; // x9
  unsigned long v2; // x21
  int v3; // tmp
  char v4 [16]; // d1 | q1 | stack - 0x58 | stack - 0x60
  char v5 [16]; // q2 | stack - 0x58 | stack - 0x60
  char v6 [16]; // q0 | q1 | stack - 0x70
  char (*v7)[16]; // x0
  long v8; // x1 | x19 | x20 | x8
  char v9; // w10
  unsigned long v10; // x11 | x13
  unsigned char v11; // b0 | d0 | h0 | s0 | w12
  unsigned long v12; // x15
  long *v13; // x22 | x23
  long *v14; // x22 | x23
  long *v15; // x23
  unsigned long v16; // d0 | x12 | x14 | x25
  unsigned long v17; // d0
  unsigned long v18; // d0
  long v19; // d0 | x1 | x21 | x9
  long v20; // d0
  char v21 [16]; // d0 | q0
  char v22 [16]; // d2 | q2
  unsigned long v23; // d1 | stack - 0x60
  unsigned long v24; // q1 | stack - 0x58
  
  v8 = 0;
  v19 = *a1;
  v10 = (a1[1] ^ ((unsigned long)(v19 * 0x517cc1b727220a95) >> 0x3b | v19 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v13 = *(long **)*a2;
  v2 = ((unsigned long *)*a2)[1];
  v11 = v10 >> 0x39;
  v10 &= v2;
  *(unsigned long *)v22 = *(unsigned long *)((long)v13 + v10);
  *(unsigned long *)&v22[8] = 0;
  v16 = CONCAT17(-((unsigned char)(*(unsigned long *)v22 >> 0x38) == v11),CONCAT16(-((unsigned char)(*(unsigned long *)v22 >> 0x30) == v11),CONCAT15(-((unsigned char)(*(unsigned long *)v22 >> 0x28) == v11),CONCAT14(-((unsigned char)(*(unsigned long *)v22 >> 0x20) == v11),CONCAT13(-((unsigned char)(*(unsigned long *)v22 >> 0x18) == v11),CONCAT12(-((unsigned char)(*(unsigned long *)v22 >> 0x10) == v11),CONCAT11(-((unsigned char)(*(unsigned long *)v22 >> 8) == v11),-((unsigned char)*(unsigned long *)v22 == v11)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v16) {
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v22,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v22,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v22,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v22,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v22,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v22,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v22,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v22,0) == '\xff')))))))),1) & 1)) {
        v8 += 8;
        v10 = v10 + v8 & v2;
        *(unsigned long *)v22 = *(unsigned long *)((long)v13 + v10);
        *(unsigned long *)&v22[8] = 0;
        v16 = CONCAT17(-((unsigned char)(*(unsigned long *)v22 >> 0x38) == v11),CONCAT16(-((unsigned char)(*(unsigned long *)v22 >> 0x30) == v11),CONCAT15(-((unsigned char)(*(unsigned long *)v22 >> 0x28) == v11),CONCAT14(-((unsigned char)(*(unsigned long *)v22 >> 0x20) == v11),CONCAT13(-((unsigned char)(*(unsigned long *)v22 >> 0x18) == v11),CONCAT12(-((unsigned char)(*(unsigned long *)v22 >> 0x10) == v11),CONCAT11(-((unsigned char)(*(unsigned long *)v22 >> 8) == v11),-((unsigned char)*(unsigned long *)v22 == v11)))))))) & 0x8080808080808080;
        continue;
      }
      goto label_1060d0810;
    }
    v12 = (v16 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v16 >> 7 & 0xff00ff00ff00ff) << 8;
    v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
    v12 = v10 + ((unsigned long)LZCOUNT(v12 >> 0x20 | v12 << 0x20) >> 3) & v2;
    if (a1[1] == v13[v12 * -6 + -5] && v19 == v13[v12 * -6 + -6]) {
      v8 = ((long)(v12 * 0x30) >> 4) * -0x5555555555555555;
      v1 = (unsigned long *)((long)v13 + (v8 - 8U & v2));
      v17 = *v1;
      v18 = *(unsigned long *)((long)v13 + v8);
      v16 = CONCAT17(-((char)((unsigned long)v18 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v18 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v18 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v18 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v18 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v18 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v18 >> 8) == '\xff'),-((char)v18 == '\xff'))))))));
      v16 = (v16 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v16 & 0x5555555555555555) << 1;
      v16 = (v16 & 0xcccccccccccccccc) >> 2 | (v16 & 0x3333333333333333) << 2;
      v16 = (v16 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v16 & 0xf0f0f0f0f0f0f0f) << 4;
      v16 = (v16 & 0xff00ff00ff00ff00) >> 8 | (v16 & 0xff00ff00ff00ff) << 8;
      v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
      if (8 <= ((unsigned long)LZCOUNT(v16 >> 0x20 | v16 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v17 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v17 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v17 >> 8) == '\xff'),-((char)v17 == '\xff'))))))))) >> 3)) // branch-flip
        v9 = 0x80;
      else {
        *(long *)a2[1] = *(long *)a2[1] + 1;
        v9 = 0xff;
      }
      ((char *)v13)[v8] = v9;
      *(char *)&v1[1] = v9;
      *(long *)&a2[1][8] = *(long *)&a2[1][8] + -1;
      if (v13[v12 * -6 + -4])
        (**(void **)(v13[v12 * -6 + -4] + 0x20))(v13[v12 * -6 + -1],v13[v12 * -6 + -3],v13[v12 * -6 + -2]);
label_1060d0810:
      if (!__RNvXs4_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB2o_3cmp9PartialEq2eqB17_(a0,a2)) {
        *(unsigned __int128 *)v6 = *a2;
        v23 = *(unsigned long *)a2[1];
        v24 = *(unsigned long *)&a2[1][8];
        v8 = ((long *)*a0)[1];
        if (v8) {
          v19 = *(long *)&a0[1][8];
          if (v19) {
            v14 = *(long **)*a0;
            v13 = &v14[1];
            v20 = *v14;
            v16 = CONCAT17(-(0 <= v20),CONCAT16(-('\0' <= (char)((unsigned long)v20 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v20 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v20 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v20 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v20 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v20 >> 8)),-('\0' <= (char)v20)))))))) & 0x8080808080808080;
            do {
              while (!v16) {
                v15 = &v13[1];
                v20 = *v13;
                v14 = &v14[-0x30];
                v16 = CONCAT17(-(0 <= v20),CONCAT16(-('\0' <= (char)((unsigned long)v20 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v20 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v20 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v20 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v20 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v20 >> 8)),-('\0' <= (char)v20)))))))) & 0x8080808080808080;
                v13 = v15;
              }
              v2 = (v16 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v16 >> 7 & 0xff00ff00ff00ff) << 8;
              v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
              v16 = v16 - 1 & v16;
              v3 = (unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3;
              v19 -= 1;
              (**(void **)(v14[-v3 * 6L + -4] + 0x20))(v14[-v3 * 6L + -1],v14[-v3 * 6L + -3],v14[-v3 * 6L + -2]);
            } while (v19);
          }
          v19 = v8 * 0x31 + 0x39;
          if (v19)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)*a0 + v8 * -0x30 + -0x30,v19,8);
        }
        *(unsigned long *)&v4[8] = v24;
        *(unsigned long *)v4 = v23;
        *a0 = *(unsigned __int128 *)v6;
        a0[1] = *(unsigned __int128 *)v4;
        __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB25_5clone5Clone5cloneBO_(v6,a0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
        if (!v7)
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        *(unsigned long *)&v21[8] = 1;
        *(unsigned long *)v21 = 1;
        *(unsigned long *)&v5[8] = v24;
        *(unsigned long *)v5 = v23;
        *v7 = *(unsigned __int128 *)v21;
        v7[1] = *(unsigned __int128 *)v6;
        v7[2] = *(unsigned __int128 *)v5;
        __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE4sendB2j_(&a0[2],v7); // tail-call
        return;
      }
      if (!v2)
        return;
      v8 = *(long *)&a2[1][8];
      if (v8) {
        v14 = &v13[1];
        v19 = *v13;
        v16 = CONCAT17(-(0 <= v19),CONCAT16(-('\0' <= (char)((unsigned long)v19 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v19 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v19 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v19 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v19 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v19 >> 8)),-('\0' <= (char)v19)))))))) & 0x8080808080808080;
        do {
          while (!v16) {
            v15 = &v14[1];
            v19 = *v14;
            v13 = &v13[-0x30];
            v16 = CONCAT17(-(0 <= v19),CONCAT16(-('\0' <= (char)((unsigned long)v19 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v19 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v19 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v19 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v19 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v19 >> 8)),-('\0' <= (char)v19)))))))) & 0x8080808080808080;
            v14 = v15;
          }
          v10 = (v16 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v16 >> 7 & 0xff00ff00ff00ff) << 8;
          v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
          v16 = v16 - 1 & v16;
          v3 = (unsigned long)LZCOUNT(v10 >> 0x20 | v10 << 0x20) >> 3;
          v8 -= 1;
          (**(void **)(v13[-v3 * 6L + -4] + 0x20))(v13[-v3 * 6L + -1],v13[-v3 * 6L + -3],v13[-v3 * 6L + -2]);
        } while (v8);
      }
      v8 = v2 * 0x31 + 0x39;
      if (v8) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)*a2 + v2 * -0x30 + -0x30,v8,8); // tail-call
        return;
      }
      return;
    }
    v16 = v16 - 1 & v16;
  }
}
