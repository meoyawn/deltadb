// Generated c pseudocode; not original source.
// Address: 0x105fc00e8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RINvMs9_Cs1l1avPAxHTj_8arc_swapINtB6_10ArcSwapAnyINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE3rcuBL_NCNvMsY_B1l_NtB1l_6Client25clear_timeline_sync_state0EB1n_(long a0,long *a1,char (*a2)[16])
{
  long *v1; // x10 | x8
  unsigned long v2; // stack - 0xb8 | x27
  unsigned long v3; // tmp
  unsigned char *v4; // tmp
  char v5 [16]; // q0 | stack - 0xb8 | stack - 0xc0
  void *v6; // pc
  long *v7; // stack - 0xe0 | stack - 0xf0 | x0 | x19 | x21
  char v8 [16]; // d1 | q0 | q1 | stack - 0xe0 | x0 | x23 | x8 | x9
  long v9; // stack - 0xc0 | x26
  char v10 [16]; // q0 | stack - 0xa0
  long v11; // stack - 0xc0 | tmp_ldxn | x26 | x8
  long *v12; // stack - 0xe0 | x0 | x19 | x21
  unsigned long *v13; // x0 | x9
  long *v14; // x1 | x20 | x9
  unsigned char v15; // b8 | d8 | h8 | s8 | w8
  long v16; // tmp_ldxn | x10 | x8
  char v17; // w10
  unsigned long v18; // x11
  unsigned long v19; // x12 | x9
  long v20; // x13
  long v21; // x10 | x14
  long *v22; // stack - 0xe0 | stack - 0xf0 | x0 | x19 | x21
  long *v23; // stack - 0xe8 | x1 | x20
  unsigned long v24; // x25
  unsigned char v25; // b0
  char v26 [16]; // d0 | q0 | x1:x0
  unsigned long v27; // d0
  unsigned long v28; // d0
  unsigned long v29; // d0 | x12 | x13
  unsigned char v30; // h0
  unsigned char v31; // s0
  unsigned char v32; // s0
  unsigned char v33; // d0
  unsigned char v34; // d0
  unsigned char v35; // d0
  unsigned char v36; // d0
  long *v37; // stack - 0xe8 | x1 | x20
  char v38 [16]; // q1 | q2 | stack - 0xc8 | stack - 0xd0 | x10 | x8
  unsigned long v39; // stack - 0xb8 | x27
  char v40 [16]; // q1 | stack - 0xb0
  char v41 [16]; // q1 | stack - 0x90
  long v42; // d0 | stack - 0x80
  long v43; // q0 | stack - 0x78
  
  *(unsigned long *)v8 = a0;
  *(unsigned __int128 *)v26 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB2l_(v8);
  v11 = *a1;
  v2 = a1[1];
  v24 = (v2 ^ ((unsigned long)(v11 * 0x517cc1b727220a95) >> 0x3b | v11 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v15 = v24 >> 0x39;
  v22 = SUB168(*(unsigned __int128 *)v26,0);
  v23 = SUB168(*(unsigned __int128 *)v26,8);
  while( true ) {
    v7 = v22; // branch-flip
    v37 = v23;
    if (v22[5]) {
      v16 = 0;
      v21 = v22[2];
      v19 = v22[3];
      v18 = v24 & v19;
      *(unsigned long *)v26 = *(unsigned long *)(v21 + v18);
      *(unsigned long *)&v26[8] = 0;
      v29 = CONCAT17(-((unsigned char)(*(unsigned long *)v26 >> 0x38) == v15),CONCAT16(-((unsigned char)(*(unsigned long *)v26 >> 0x30) == v15),CONCAT15(-((unsigned char)(*(unsigned long *)v26 >> 0x28) == v15),CONCAT14(-((unsigned char)(*(unsigned long *)v26 >> 0x20) == v15),CONCAT13(-((unsigned char)(*(unsigned long *)v26 >> 0x18) == v15),CONCAT12(-((unsigned char)(*(unsigned long *)v26 >> 0x10) == v15),CONCAT11(-((unsigned char)(*(unsigned long *)v26 >> 8) == v15),-((unsigned char)*(unsigned long *)v26 == v15)))))))) & 0x8080808080808080;
label_105fc0198:
      if (!v29) {
        if (NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v26,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v26,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v26,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v26,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v26,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v26,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v26,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v26,0) == '\xff')))))))),1) & 1) goto label_105fc0204;
        v16 += 8;
        v18 = v18 + v16 & v19;
        *(unsigned long *)v26 = *(unsigned long *)(v21 + v18);
        *(unsigned long *)&v26[8] = 0;
        v29 = CONCAT17(-((unsigned char)(*(unsigned long *)v26 >> 0x38) == v15),CONCAT16(-((unsigned char)(*(unsigned long *)v26 >> 0x30) == v15),CONCAT15(-((unsigned char)(*(unsigned long *)v26 >> 0x28) == v15),CONCAT14(-((unsigned char)(*(unsigned long *)v26 >> 0x20) == v15),CONCAT13(-((unsigned char)(*(unsigned long *)v26 >> 0x18) == v15),CONCAT12(-((unsigned char)(*(unsigned long *)v26 >> 0x10) == v15),CONCAT11(-((unsigned char)(*(unsigned long *)v26 >> 8) == v15),-((unsigned char)*(unsigned long *)v26 == v15)))))))) & 0x8080808080808080;
        goto label_105fc0198;
      }
      v3 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v20 = v21 + (v18 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v19) * -0x10;
      if (v2 != *(unsigned long *)(v20 + -8) || v11 != *(long *)(v20 + -0x10)) {
        v29 = v29 - 1 & v29;
        goto label_105fc0198;
      }
label_105fc0220:
      __RNvXsb_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIduEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBT_(v8,&v22[2]);
      __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtNtB1S_5clone5Clone5cloneBQ_(&v9,&v22[6]);
      v16 = 0;
      v19 = v24 & *(unsigned long *)&v8[8];
      v4 = (unsigned char *)(*(unsigned long *)v8 + v19);
      v25 = *v4;
      v30 = v4[1];
      v31 = v4[2];
      v32 = v4[3];
      v33 = v4[4];
      v34 = v4[5];
      v35 = v4[6];
      v36 = v4[7];
      v29 = CONCAT17(-(v36 == v15),CONCAT16(-(v35 == v15),CONCAT15(-(v34 == v15),CONCAT14(-(v33 == v15),CONCAT13(-(v32 == v15),CONCAT12(-(v31 == v15),CONCAT11(-(v30 == v15),-(v25 == v15)))))))) & 0x8080808080808080;
label_105fc0254:
      if (!v29) {
        if (!(NEON_umaxv(CONCAT17(-(v36 == 0xff),CONCAT16(-(v35 == 0xff),CONCAT15(-(v34 == 0xff),CONCAT14(-(v33 == 0xff),CONCAT13(-(v32 == 0xff),CONCAT12(-(v31 == 0xff),CONCAT11(-(v30 == 0xff),-(v25 == 0xff)))))))),1) & 1)) {
          v16 += 8;
          v19 = v19 + v16 & *(unsigned long *)&v8[8];
          v4 = (unsigned char *)(*(unsigned long *)v8 + v19);
          v25 = *v4;
          v30 = v4[1];
          v31 = v4[2];
          v32 = v4[3];
          v33 = v4[4];
          v34 = v4[5];
          v35 = v4[6];
          v36 = v4[7];
          v29 = CONCAT17(-(v36 == v15),CONCAT16(-(v35 == v15),CONCAT15(-(v34 == v15),CONCAT14(-(v33 == v15),CONCAT13(-(v32 == v15),CONCAT12(-(v31 == v15),CONCAT11(-(v30 == v15),-(v25 == v15)))))))) & 0x8080808080808080;
          goto label_105fc0254;
        }
        goto label_105fc035c;
      }
      v18 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
      v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
      v18 = v19 + ((unsigned long)LZCOUNT(v18 >> 0x20 | v18 << 0x20) >> 3) & *(unsigned long *)&v8[8];
      v21 = *(unsigned long *)v8 + v18 * -0x10;
      if (v2 != *(unsigned long *)(v21 + -8) || v11 != *(long *)(v21 + -0x10)) {
        v29 = v29 - 1 & v29;
        goto label_105fc0254;
      }
      v13 = (unsigned long *)(*(unsigned long *)v8 + (v18 - 8 & *(unsigned long *)&v8[8]));
      v27 = *v13;
      v28 = *(unsigned long *)(*(unsigned long *)v8 + v18);
      v29 = CONCAT17(-((char)((unsigned long)v28 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v28 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v28 >> 8) == '\xff'),-((char)v28 == '\xff'))))))));
      v29 = (v29 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v29 & 0x5555555555555555) << 1;
      v29 = (v29 & 0xcccccccccccccccc) >> 2 | (v29 & 0x3333333333333333) << 2;
      v29 = (v29 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v29 & 0xf0f0f0f0f0f0f0f) << 4;
      v29 = (v29 & 0xff00ff00ff00ff00) >> 8 | (v29 & 0xff00ff00ff00ff) << 8;
      v29 = (v29 & 0xffff0000ffff0000) >> 0x10 | (v29 & 0xffff0000ffff) << 0x10;
      if (8 <= ((unsigned long)LZCOUNT(v29 >> 0x20 | v29 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v27 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v27 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v27 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v27 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v27 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v27 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v27 >> 8) == '\xff'),-((char)v27 == '\xff'))))))))) >> 3)) // branch-flip
        v17 = 0x80;
      else {
        *(unsigned long *)v38 += 1;
        v17 = 0xff;
      }
      *(char *)(*(unsigned long *)v8 + v18) = v17;
      *(char *)&v13[1] = v17;
      *(unsigned long *)&v38[8] -= 1;
label_105fc035c:
      v42 = *a1;
      v43 = a1[1];
      *(unsigned __int128 *)v10 = *a2;
      *(unsigned __int128 *)v41 = a2[1];
      __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBU_(&v9,v10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
      if (!v13) {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
        v6 = (void *)SoftwareBreakpoint(1,0x105fc04d8); // jump-as-call, return-dupe
        return (long *)(*v6)();
      }
      *v13 = 1;
      v13[1] = 1;
      v13[2] = *(unsigned long *)v8;
      v13[3] = *(unsigned long *)&v8[8];
      *(unsigned long *)&v5[8] = v39;
      *(unsigned long *)v5 = v9;
      *(char (*)[16])&v13[4] = *(unsigned __int128 *)v38;
      *(char (*)[16])&v13[6] = *(unsigned __int128 *)v5;
      *(char (*)[16])&v13[8] = *(unsigned __int128 *)v40;
      *(unsigned __int128 *)v26 = __RINvXs4_NtNtCs1l1avPAxHTj_8arc_swap8strategy6hybridINtB6_14HybridStrategyNtB6_13DefaultConfigEINtNtB8_6sealed3CaSINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE16compare_and_swapRB1N_EB2p_(a0 + 8,a0,v22,v13);
      v14 = SUB168(*(unsigned __int128 *)v26,8);
      v12 = SUB168(*(unsigned __int128 *)v26,0);
    }
    else {
label_105fc0204:
      *(unsigned __int128 *)v8 = *a2;
      *(unsigned __int128 *)v38 = a2[1];
      v9 = v11;
      v39 = v2;
      if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBU_(&v22[6],v8) & 1) goto label_105fc0220;
      v16 = *v22;
      *v22 = v16 + 1;
      if (v16 < 0) {
        v6 = (void *)SoftwareBreakpoint(1,0x105fc04d8);
        return (long *)(*v6)();
      }
      *(unsigned __int128 *)v26 = __RINvXs4_NtNtCs1l1avPAxHTj_8arc_swap8strategy6hybridINtB6_14HybridStrategyNtB6_13DefaultConfigEINtNtB8_6sealed3CaSINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEE16compare_and_swapRB1N_EB2p_(a0 + 8,a0,v22,v22);
      v14 = SUB168(*(unsigned __int128 *)v26,8);
      v12 = SUB168(*(unsigned __int128 *)v26,0);
    }
    if (v22 == v12) {
      if (v14) {
        v11 = *v12;
        *v12 = v11 + 1;
        if (v11 < 0) {
          v6 = (void *)SoftwareBreakpoint(1,0x105fc04d8);
          return (long *)(*v6)();
        }
        v1 = (long *)*v14;
        if (v1 == &v12[2])
          *v14 = 3;
        if (v1 != &v12[2]) {
          *(unsigned long *)v8 = (unsigned long)v12;
          v11 = *v12;
          *v12 = v11 + -1;
          LORelease();
          if (v11 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(v8);
          }
        }
      }
      v37 = NULL;
      if (v23) {
        v14 = (long *)*v23;
        if (v14 == &v22[2])
          *v23 = 3;
        if (v14 == &v22[2])
          return v12;
      }
      v11 = *v22;
      *v22 = v11 + -1;
      LORelease();
      if (v11 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v7);
      }
      return v12;
    }
    v37 = NULL;
    if (v23) { // branch-flip
      v1 = (long *)*v23;
      if (v1 == &v22[2])
        *v23 = 3;
      if (v1 != &v22[2]) goto label_105fc03e4;
    }
    else {
label_105fc03e4:
      v16 = *v22;
      *v22 = v16 + -1;
      LORelease();
      if (v16 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v7);
      }
    }
    v22 = v12;
    v23 = v14;
  }
}
