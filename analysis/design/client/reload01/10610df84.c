// Generated c pseudocode; not original source.
// Address: 0x10610df84; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client24timeline_requires_reload(long a0,char (*a1)[16],char (*a2)[16])
{
  unsigned long v1; // x14
  long *v2; // x10
  unsigned long v3; // x9
  long v4; // x12
  unsigned long v5; // x10
  unsigned long v6; // x11
  unsigned long v7; // tmp
  unsigned char *v8; // tmp
  unsigned long v9; // x0 | x19
  long *v10; // stack - 0x70 | x0 | x19
  char v11 [16]; // q0 | stack - 0x60 | x8
  long *v12; // stack - 0x70 | x0 | x19
  long *v13; // x1 | x20
  long v14; // tmp_ldxn | x8
  unsigned long v15; // x13
  unsigned char v16; // b0 | d0 | h0 | s0 | w14
  long v17; // x15
  unsigned char v18; // b2
  unsigned char v19; // h2
  unsigned char v20; // s2
  unsigned char v21; // s2
  unsigned char v22; // d2
  unsigned char v23; // d2
  unsigned char v24; // d2
  unsigned char v25; // d2
  unsigned __int128 v26; // x1:x0
  unsigned long v27; // stack - 0x68
  char v28 [16]; // q1 | stack - 0x50
  char v29 [16]; // q2 | stack - 0x40
  
  *(unsigned long *)v11 = a0 + 0x470;
  v26 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB2l_(v11);
  v13 = SUB168(v26,8);
  v12 = SUB168(v26,0);
  v10 = v12;
  if (!v12[5]) {
label_10610e074:
    *(unsigned __int128 *)v29 = *a1;
    *(unsigned __int128 *)v11 = *a2;
    *(unsigned __int128 *)v28 = a2[1];
    v9 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBU_(&v12[6],v11);
label_10610e094:
    if (v13) {
      v2 = (long *)*v13;
      if (v2 == &v12[2])
        *v13 = 3;
      if (v2 == &v12[2])
        return v9;
    }
    v27 = 0;
    v14 = *v12;
    *v12 = v14 + -1;
    LORelease();
    if (v14 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v10);
    }
    return v9;
  }
  v14 = 0;
  v3 = *(long *)*a1;
  v5 = ((unsigned long *)*a1)[1];
  v15 = (v5 ^ ((unsigned long)(v3 * 0x517cc1b727220a95) >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v4 = v12[2];
  v6 = v12[3];
  v16 = v15 >> 0x39;
  v15 &= v6;
  v8 = (unsigned char *)(v4 + v15);
  v18 = *v8;
  v19 = v8[1];
  v20 = v8[2];
  v21 = v8[3];
  v22 = v8[4];
  v23 = v8[5];
  v24 = v8[6];
  v25 = v8[7];
  v1 = CONCAT17(-(v25 == v16),CONCAT16(-(v24 == v16),CONCAT15(-(v23 == v16),CONCAT14(-(v22 == v16),CONCAT13(-(v21 == v16),CONCAT12(-(v20 == v16),CONCAT11(-(v19 == v16),-(v18 == v16)))))))) & 0x8080808080808080;
  while( true ) {
    if (v1) {
      v7 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
      v17 = v4 + (v15 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v6) * -0x10;
      if (v5 != *(unsigned long *)(v17 + -8) || v3 != *(long *)(v17 + -0x10)) {
        v1 = v1 - 1 & v1;
        continue;
      }
      v9 = 1;
      goto label_10610e094;
    }
    if (NEON_umaxv(CONCAT17(-(v25 == 0xff),CONCAT16(-(v24 == 0xff),CONCAT15(-(v23 == 0xff),CONCAT14(-(v22 == 0xff),CONCAT13(-(v21 == 0xff),CONCAT12(-(v20 == 0xff),CONCAT11(-(v19 == 0xff),-(v18 == 0xff)))))))),1) & 1) goto label_10610e074;
    v14 += 8;
    v15 = v15 + v14 & v6;
    v8 = (unsigned char *)(v4 + v15);
    v18 = *v8;
    v19 = v8[1];
    v20 = v8[2];
    v21 = v8[3];
    v22 = v8[4];
    v23 = v8[5];
    v24 = v8[6];
    v25 = v8[7];
    v1 = CONCAT17(-(v25 == v16),CONCAT16(-(v24 == v16),CONCAT15(-(v23 == v16),CONCAT14(-(v22 == v16),CONCAT13(-(v21 == v16),CONCAT12(-(v20 == v16),CONCAT11(-(v19 == v16),-(v18 == v16)))))))) & 0x8080808080808080;
  }
}
