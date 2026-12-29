// Generated c pseudocode; not original source.
// Address: 0x105fbfbc8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client24clear_history_sync_state0EB1n_(long *a0,long *a1)
{
  unsigned long v1; // x22
  unsigned long v2; // tmp
  unsigned char *v3; // tmp
  int v4; // tmp
  char v5 [16]; // q2 | stack - 0xa0 | stack - 0xa8
  char v6 [16]; // q0 | stack - 0x90
  char v7 [16]; // q1 | stack - 0x80 | stack - 0x88
  void *v8; // pc
  long *v9; // stack - 0x78 | stack - 0xc8 | x0 | x19 | x21
  long v10; // d1 | stack - 0xb8 | x8
  long *v11; // stack - 0x98 | x11 | x15 | x9
  long *v12; // stack - 0x78 | x0 | x19 | x21
  long v13; // tmp_ldxn | x24 | x8
  long *v14; // stack - 0x78 | stack - 0xc8 | x0 | x19 | x21
  unsigned long *v15; // x0 | x9
  long *v16; // stack - 0xc0 | x1 | x20
  unsigned char v17; // b8 | d8 | h8 | s8 | w8
  long v18; // d0 | stack - 0x88 | tmp_ldxn | x10 | x12 | x13 | x8
  long *v19; // stack - 0x78 | x0 | x11 | x19 | x21 | x8 | x9
  long *v20; // stack - 0x98 | x1 | x11 | x15 | x20 | x9
  long *v21; // x10 | x11 | x17 | x8 | x9
  char v22; // w10 | w27
  unsigned long v23; // x11
  unsigned long v24; // d0 | x11 | x12 | x13 | x16
  unsigned long v25; // d0 | x1 | x12 | x2 | x9
  long v26; // d0 | x13 | x17
  unsigned long v27; // x25
  unsigned char v28; // b0
  char v29 [16]; // d0 | q0 | x1:x0
  long v30; // d0 | stack - 0x80 | x10 | x14 | x8
  unsigned long v31; // d0
  unsigned long v32; // d0
  unsigned char v33; // h0
  unsigned char v34; // s0
  unsigned char v35; // s0
  unsigned char v36; // d0
  unsigned char v37; // d0
  unsigned char v38; // d0
  unsigned char v39; // d0
  long *v40; // stack - 0xc0 | x1 | x20
  unsigned long v41; // q1 | stack - 0xb0 | x9
  long v42; // stack - 0xa8 | x10
  long v43; // stack - 0xa0 | x8
  unsigned long v44; // stack - 0x90 | x10
  long v45; // stack - 0x88 | x12 | x13
  long v46; // stack - 0x80 | x14 | x8
  
  v9 = a0;
  *(unsigned __int128 *)v29 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB2l_(&v9);
  v13 = *a1;
  v1 = a1[1];
  v27 = (v1 ^ ((unsigned long)(v13 * 0x517cc1b727220a95) >> 0x3b | v13 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v17 = v27 >> 0x39;
  v19 = SUB168(*(unsigned __int128 *)v29,0);
  v16 = SUB168(*(unsigned __int128 *)v29,8);
label_105fbfc5c:
  v14 = v19;
  v9 = v14; // branch-flip
  v40 = v16;
  if (v14[5]) {
    v18 = 0;
    v30 = v14[2];
    v25 = v14[3];
    v23 = v27 & v25;
    *(unsigned long *)v29 = *(unsigned long *)(v30 + v23);
    *(unsigned long *)&v29[8] = 0;
    v24 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v17),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v17),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v17),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v17),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v17),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v17),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v17),-((unsigned char)*(unsigned long *)v29 == v17)))))))) & 0x8080808080808080;
label_105fbfc88:
    if (!v24) {
      if (NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v29,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v29,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v29,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v29,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v29,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v29,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v29,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v29,0) == '\xff')))))))),1) & 1) goto label_105fbfcf0;
      v18 += 8;
      v23 = v23 + v18 & v25;
      *(unsigned long *)v29 = *(unsigned long *)(v30 + v23);
      *(unsigned long *)&v29[8] = 0;
      v24 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v17),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v17),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v17),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v17),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v17),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v17),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v17),-((unsigned char)*(unsigned long *)v29 == v17)))))))) & 0x8080808080808080;
      goto label_105fbfc88;
    }
    v2 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v26 = v30 + (v23 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v25) * -0x10;
    if (!(v1 == *(unsigned long *)(v26 + -8) && v13 == *(long *)(v26 + -0x10))) {
      v24 = v24 - 1 & v24;
      goto label_105fbfc88;
    }
  }
  else {
label_105fbfcf0:
    v19 = (long *)v14[6];
    v20 = &v19[1];
    v18 = *v19;
    v24 = CONCAT17(-(0 <= v18),CONCAT16(-('\0' <= (char)((unsigned long)v18 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v18 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v18 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v18 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v18 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v18 >> 8)),-('\0' <= (char)v18)))))))) & 0x8080808080808080;
    v18 = v14[9];
    do {
      if (!v18) {
        v18 = *v14;
        *v14 = v18 + 1;
        if (v18 < 0) {
          v8 = (void *)SoftwareBreakpoint(1,0x105fc00e8); // jump-as-call, return-dupe
          return (long *)(*v8)();
        }
        *(unsigned __int128 *)v29 = __RINvXs4_NtNtCs1l1avPAxHTj_8arc_swap8strategy6hybridINtB6_14HybridStrategyNtB6_13DefaultConfigEINtNtB8_6sealed3CaSINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE16compare_and_swapRB1N_EB2p_(&a0[1],a0,v14,v14);
        v20 = SUB168(*(unsigned __int128 *)v29,8);
        v19 = SUB168(*(unsigned __int128 *)v29,0);
        goto label_105fbfe70;
      }
      while (!v24) {
        v21 = &v20[1];
        v30 = *v20;
        v19 = &v19[-0x30];
        v24 = CONCAT17(-(0 <= v30),CONCAT16(-('\0' <= (char)((unsigned long)v30 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v30 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v30 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v30 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v30 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v30 >> 8)),-('\0' <= (char)v30)))))))) & 0x8080808080808080;
        v20 = v21;
      }
      v25 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
      v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
      v24 = v24 - 1 & v24;
      v4 = (unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3;
      v18 -= 1;
    } while (v19[-v4 * 6L + -1] != v1 || v19[-v4 * 6L + -2] != v13);
  }
  __RNvXsb_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIduEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBT_(&v10,&v14[2]);
  __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB1S_5clone5Clone5cloneBQ_(&v11,&v14[6]);
  v18 = 0;
  v25 = v27 & v41;
  v3 = (unsigned char *)(v10 + v25);
  v28 = *v3;
  v33 = v3[1];
  v34 = v3[2];
  v35 = v3[3];
  v36 = v3[4];
  v37 = v3[5];
  v38 = v3[6];
  v39 = v3[7];
  v24 = CONCAT17(-(v39 == v17),CONCAT16(-(v38 == v17),CONCAT15(-(v37 == v17),CONCAT14(-(v36 == v17),CONCAT13(-(v35 == v17),CONCAT12(-(v34 == v17),CONCAT11(-(v33 == v17),-(v28 == v17)))))))) & 0x8080808080808080;
label_105fbfd9c:
  if (!v24) {
    if (!(NEON_umaxv(CONCAT17(-(v39 == 0xff),CONCAT16(-(v38 == 0xff),CONCAT15(-(v37 == 0xff),CONCAT14(-(v36 == 0xff),CONCAT13(-(v35 == 0xff),CONCAT12(-(v34 == 0xff),CONCAT11(-(v33 == 0xff),-(v28 == 0xff)))))))),1) & 1)) {
      v18 += 8;
      v25 = v25 + v18 & v41;
      v3 = (unsigned char *)(v10 + v25);
      v28 = *v3;
      v33 = v3[1];
      v34 = v3[2];
      v35 = v3[3];
      v36 = v3[4];
      v37 = v3[5];
      v38 = v3[6];
      v39 = v3[7];
      v24 = CONCAT17(-(v39 == v17),CONCAT16(-(v38 == v17),CONCAT15(-(v37 == v17),CONCAT14(-(v36 == v17),CONCAT13(-(v35 == v17),CONCAT12(-(v34 == v17),CONCAT11(-(v33 == v17),-(v28 == v17)))))))) & 0x8080808080808080;
      goto label_105fbfd9c;
    }
    goto label_105fbfe9c;
  }
  v23 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
  v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
  v23 = v25 + ((unsigned long)LZCOUNT(v23 >> 0x20 | v23 << 0x20) >> 3) & v41;
  v30 = v10 + v23 * -0x10;
  if (v1 != *(unsigned long *)(v30 + -8) || v13 != *(long *)(v30 + -0x10)) {
    v24 = v24 - 1 & v24;
    goto label_105fbfd9c;
  }
  v15 = (unsigned long *)(v10 + (v23 - 8 & v41));
  v31 = *v15;
  v32 = *(unsigned long *)(v10 + v23);
  v24 = CONCAT17(-((char)((unsigned long)v32 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v32 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v32 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v32 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v32 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v32 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v32 >> 8) == '\xff'),-((char)v32 == '\xff'))))))));
  v24 = (v24 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v24 & 0x5555555555555555) << 1;
  v24 = (v24 & 0xcccccccccccccccc) >> 2 | (v24 & 0x3333333333333333) << 2;
  v24 = (v24 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v24 & 0xf0f0f0f0f0f0f0f) << 4;
  v24 = (v24 & 0xff00ff00ff00ff00) >> 8 | (v24 & 0xff00ff00ff00ff) << 8;
  v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
  if (8 <= ((unsigned long)LZCOUNT(v24 >> 0x20 | v24 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v31 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v31 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v31 >> 8) == '\xff'),-((char)v31 == '\xff'))))))))) >> 3)) // branch-flip
    v22 = 0x80;
  else {
    v42 += 1;
    v22 = 0xff;
  }
  *(char *)(v10 + v23) = v22;
  *(char *)&v15[1] = v22;
  v43 -= 1;
label_105fbfe9c:
  if (v46) {
    v19 = &v11[1];
    v18 = *v11;
    v24 = CONCAT17(-(0 <= v18),CONCAT16(-('\0' <= (char)((unsigned long)v18 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v18 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v18 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v18 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v18 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v18 >> 8)),-('\0' <= (char)v18)))))))) & 0x8080808080808080;
    v20 = v11;
    v30 = v46;
    v18 = v45;
    do {
      while (!v24) {
        v21 = &v19[1];
        v26 = *v19;
        v20 = &v20[-0x30];
        v24 = CONCAT17(-(0 <= v26),CONCAT16(-('\0' <= (char)((unsigned long)v26 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v26 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v26 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v26 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v26 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v26 >> 8)),-('\0' <= (char)v26)))))))) & 0x8080808080808080;
        v19 = v21;
      }
      v25 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
      v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
      v21 = &v20[-(int)((unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3) * 6L];
      if (v21[-1] == v1 && v21[-2] == v13) {
        v26 = ((long)v11 - (long)v21 >> 4) * -0x5555555555555555;
        v15 = (unsigned long *)((long)v11 + (v26 - 8U & v44));
        v31 = *v15;
        v32 = *(unsigned long *)((long)v11 + v26);
        v25 = CONCAT17(-((char)((unsigned long)v32 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v32 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v32 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v32 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v32 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v32 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v32 >> 8) == '\xff'),-((char)v32 == '\xff'))))))));
        v25 = (v25 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v25 & 0x5555555555555555) << 1;
        v25 = (v25 & 0xcccccccccccccccc) >> 2 | (v25 & 0x3333333333333333) << 2;
        v25 = (v25 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v25 & 0xf0f0f0f0f0f0f0f) << 4;
        v25 = (v25 & 0xff00ff00ff00ff00) >> 8 | (v25 & 0xff00ff00ff00ff) << 8;
        v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
        v25 = ((unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v31 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v31 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v31 >> 8) == '\xff'),-((char)v31 == '\xff'))))))))) >> 3);
        if (v25 <= 7) {
          v45 = v18 + 1;
          v18 += 1;
        }
        v22 = 0x80;
        if (v25 <= 7)
          v22 = 0xff;
        ((char *)v11)[v26] = v22;
        *(char *)&v15[1] = v22;
        v46 -= 1;
      }
      v24 = v24 - 1 & v24;
      v30 -= 1;
    } while (v30);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v15 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
  if (!v15) {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
    v8 = (void *)SoftwareBreakpoint(1,0x105fc00e8);
    return (long *)(*v8)();
  }
  *(unsigned long *)&v5[8] = v43;
  *(unsigned long *)v5 = v42;
  *v15 = 1;
  v15[1] = 1;
  v15[2] = v10;
  v15[3] = v41;
  *(unsigned long *)&v6[8] = v44;
  *(unsigned long *)v6 = (unsigned long)v11;
  *(unsigned long *)&v7[8] = v46;
  *(unsigned long *)v7 = v45;
  *(char (*)[16])&v15[4] = *(unsigned __int128 *)v5;
  *(char (*)[16])&v15[6] = *(unsigned __int128 *)v6;
  *(char (*)[16])&v15[8] = *(unsigned __int128 *)v7;
  *(unsigned __int128 *)v29 = __RINvXs4_NtNtCs1l1avPAxHTj_8arc_swap8strategy6hybridINtB6_14HybridStrategyNtB6_13DefaultConfigEINtNtB8_6sealed3CaSINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE16compare_and_swapRB1N_EB2p_(&a0[1],a0,v14,v15);
  v20 = SUB168(*(unsigned __int128 *)v29,8);
  v19 = SUB168(*(unsigned __int128 *)v29,0);
label_105fbfe70:
  if (v14 != v19) {
    v40 = NULL;
    if (v16) goto label_105fbffe0;
    goto label_105fbfff4;
  }
  if (v20) {
    v13 = *v19;
    *v19 = v13 + 1;
    if (v13 < 0) {
      v8 = (void *)SoftwareBreakpoint(1,0x105fc00e8);
      return (long *)(*v8)();
    }
    v21 = (long *)*v20;
    if (v21 == &v19[2])
      *v20 = 3;
    if (v21 != &v19[2]) {
      v13 = *v19;
      *v19 = v13 + -1;
      LORelease();
      v12 = v19;
      if (v13 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v12);
      }
    }
  }
  v40 = NULL;
  if (v16) {
    v20 = (long *)*v16;
    if (v20 == &v14[2])
      *v16 = 3;
    if (v20 == &v14[2])
      return v19;
  }
  v13 = *v14;
  *v14 = v13 + -1;
  LORelease();
  if (v13 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v9);
  }
  return v19;
label_105fbffe0:
  v21 = (long *)*v16;
  if (v21 == &v14[2])
    *v16 = 3;
  v16 = v20;
  if (v21 != &v14[2]) {
label_105fbfff4:
    v18 = *v14;
    *v14 = v18 + -1;
    LORelease();
    v16 = v20;
    if (v18 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v9);
    }
  }
  goto label_105fbfc5c;
}
