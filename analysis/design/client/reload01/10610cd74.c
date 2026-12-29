// Generated c pseudocode; not original source.
// Address: 0x10610cd74; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client23history_requires_reload(long a0,long *a1)
{
  unsigned long v1; // x11
  unsigned long v2; // tmp
  int v3; // tmp
  long *v4; // stack - 0x30 | x0 | x8
  bool v5; // cy | tmpcy | w19
  unsigned long v6; // tmp_ldxn | x8
  long *v7; // x1
  unsigned long v8; // x9
  long v9; // d0 | x10 | x12
  long *v10; // x10 | x11
  long *v11; // x11
  long *v12; // x11
  unsigned long v13; // x13
  unsigned char v14; // b0 | d0 | h0 | s0 | w14
  unsigned long v15; // x14
  long v16; // x15
  long v17; // d0 | x12
  unsigned long v18; // d2
  unsigned __int128 v19; // x1:x0
  unsigned long v20; // stack - 0x28
  
  v4 = (long *)(a0 + 0x470);
  v19 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB2l_(&v4);
  v7 = SUB168(v19,8);
  v4 = SUB168(v19,0);
  if (v4[5]) {
    v9 = 0;
    v6 = *a1;
    v8 = a1[1];
    v13 = (v8 ^ ((unsigned long)(v6 * 0x517cc1b727220a95) >> 0x3b | v6 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v17 = v4[2];
    v1 = v4[3];
    v14 = v13 >> 0x39;
    v13 &= v1;
    v18 = *(unsigned long *)(v17 + v13);
    v15 = CONCAT17(-((unsigned char)((unsigned long)v18 >> 0x38) == v14),CONCAT16(-((unsigned char)((unsigned long)v18 >> 0x30) == v14),CONCAT15(-((unsigned char)((unsigned long)v18 >> 0x28) == v14),CONCAT14(-((unsigned char)((unsigned long)v18 >> 0x20) == v14),CONCAT13(-((unsigned char)((unsigned long)v18 >> 0x18) == v14),CONCAT12(-((unsigned char)((unsigned long)v18 >> 0x10) == v14),CONCAT11(-((unsigned char)((unsigned long)v18 >> 8) == v14),-((unsigned char)v18 == v14)))))))) & 0x8080808080808080;
    while( true ) {
      if (v15) {
        v2 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v16 = v17 + (v13 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v1) * -0x10;
        if (v8 != *(unsigned long *)(v16 + -8) || v6 != *(long *)(v16 + -0x10)) {
          v15 = v15 - 1 & v15;
          continue;
        }
        v5 = 1;
        goto label_10610ce58;
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v18 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v18 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v18 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v18 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v18 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v18 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v18 >> 8) == '\xff'),-((char)v18 == '\xff')))))))),1) & 1) goto label_10610ceac;
      v9 += 8;
      v13 = v13 + v9 & v1;
      v18 = *(unsigned long *)(v17 + v13);
      v15 = CONCAT17(-((unsigned char)((unsigned long)v18 >> 0x38) == v14),CONCAT16(-((unsigned char)((unsigned long)v18 >> 0x30) == v14),CONCAT15(-((unsigned char)((unsigned long)v18 >> 0x28) == v14),CONCAT14(-((unsigned char)((unsigned long)v18 >> 0x20) == v14),CONCAT13(-((unsigned char)((unsigned long)v18 >> 0x18) == v14),CONCAT12(-((unsigned char)((unsigned long)v18 >> 0x10) == v14),CONCAT11(-((unsigned char)((unsigned long)v18 >> 8) == v14),-((unsigned char)v18 == v14)))))))) & 0x8080808080808080;
    }
  }
  v6 = *a1;
  v8 = a1[1];
label_10610ceac:
  v10 = (long *)v4[6];
  v11 = &v10[1];
  v9 = *v10;
  v15 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
  v9 = v4[9];
  do {
    v5 = v9 != 0;
    v9 -= 1;
    if (!v5) break;
    while (!v15) {
      v12 = &v11[1];
      v17 = *v11;
      v10 = &v10[-0x30];
      v15 = CONCAT17(-(0 <= v17),CONCAT16(-('\0' <= (char)((unsigned long)v17 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v17 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v17 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v17 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v17 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v17 >> 8)),-('\0' <= (char)v17)))))))) & 0x8080808080808080;
      v11 = v12;
    }
    v1 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v15 = v15 - 1 & v15;
    v3 = (unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3;
  } while (v10[-v3 * 6L + -1] != v8 || v10[-v3 * 6L + -2] != v6);
label_10610ce58:
  v20 = 0;
  if (v7) {
    v10 = (long *)*v7;
    if (v10 == &v4[2])
      *v7 = 3;
    if (v10 == &v4[2])
      return v5;
  }
  v6 = *v4;
  *v4 = v6 + -1;
  LORelease();
  if (v6 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v4);
  }
  return v5;
}
