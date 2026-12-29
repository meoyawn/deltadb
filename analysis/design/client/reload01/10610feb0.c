// Generated c pseudocode; not original source.
// Address: 0x10610feb0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client28history_requires_full_reload(long a0,long *a1) // return-dupe x2
{
  unsigned long v1; // x14
  long *v2; // x10
  unsigned long v3; // x9
  long v4; // x12
  unsigned long v5; // x11
  unsigned long v6; // tmp
  long *v7; // stack - 0x30 | x0 | x8
  long *v8; // x1
  long v9; // tmp_ldxn | x8
  unsigned long v10; // x13
  unsigned char v11; // b0 | d0 | h0 | s0 | w14
  long v12; // x15
  unsigned long v13; // d2 | x19
  unsigned __int128 v14; // x1:x0
  unsigned long v15; // stack - 0x28
  
  v7 = (long *)(a0 + 0x470);
  v14 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0EB2l_(&v7);
  v8 = SUB168(v14,8);
  v7 = SUB168(v14,0);
  if (v7[5]) {
    v9 = 0;
    v3 = *a1;
    v10 = (a1[1] ^ ((unsigned long)(v3 * 0x517cc1b727220a95) >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v4 = v7[2];
    v5 = v7[3];
    v11 = v10 >> 0x39;
    v10 &= v5;
    v13 = *(unsigned long *)(v4 + v10);
    v1 = CONCAT17(-((unsigned char)((unsigned long)v13 >> 0x38) == v11),CONCAT16(-((unsigned char)((unsigned long)v13 >> 0x30) == v11),CONCAT15(-((unsigned char)((unsigned long)v13 >> 0x28) == v11),CONCAT14(-((unsigned char)((unsigned long)v13 >> 0x20) == v11),CONCAT13(-((unsigned char)((unsigned long)v13 >> 0x18) == v11),CONCAT12(-((unsigned char)((unsigned long)v13 >> 0x10) == v11),CONCAT11(-((unsigned char)((unsigned long)v13 >> 8) == v11),-((unsigned char)v13 == v11)))))))) & 0x8080808080808080;
label_10610ff28:
    if (v1) {
      v6 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
      v12 = v4 + (v10 + ((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 3) & v5) * -0x10;
      if (a1[1] == *(unsigned long *)(v12 + -8) && v3 == *(long *)(v12 + -0x10)) {
        v13 = 1;
        goto label_10610ff98;
      }
      v1 = v1 - 1 & v1;
      goto label_10610ff28;
    }
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v13 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v13 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v13 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v13 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v13 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v13 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v13 >> 8) == '\xff'),-((char)v13 == '\xff')))))))),1) & 1)) {
      v9 += 8;
      v10 = v10 + v9 & v5;
      v13 = *(unsigned long *)(v4 + v10);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v13 >> 0x38) == v11),CONCAT16(-((unsigned char)((unsigned long)v13 >> 0x30) == v11),CONCAT15(-((unsigned char)((unsigned long)v13 >> 0x28) == v11),CONCAT14(-((unsigned char)((unsigned long)v13 >> 0x20) == v11),CONCAT13(-((unsigned char)((unsigned long)v13 >> 0x18) == v11),CONCAT12(-((unsigned char)((unsigned long)v13 >> 0x10) == v11),CONCAT11(-((unsigned char)((unsigned long)v13 >> 8) == v11),-((unsigned char)v13 == v11)))))))) & 0x8080808080808080;
      goto label_10610ff28;
    }
  }
  v13 = 0;
label_10610ff98:
  if (v8) {
    v2 = (long *)*v8;
    if (v2 == &v7[2])
      *v8 = 3;
    if (v2 == &v7[2])
      return v13;
  }
  v15 = 0;
  v9 = *v7;
  *v7 = v9 + -1;
  LORelease();
  if (v9 != 1)
    return v13;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client11ReloadStateE9drop_slowBK_(&v7);
  return v13;
}
