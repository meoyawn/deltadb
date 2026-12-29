// Generated c pseudocode; not original source.
// Address: 0x1062fb0cc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState16invalidate_nodes(void *a0,long *a1,long a2)
{
  long *v1; // x25
  unsigned long v2; // x13
  bool v3; // tmp
  long v4; // x11 | x9
  unsigned long v5; // x10
  char v6; // w22
  unsigned long v7; // tmp
  long *v8; // stack - 0x60 | x8
  char *v9; // x0 | x21
  long v10; // tmp_ldxn | x10 | x8
  unsigned long v11; // x12
  unsigned char v12; // b0 | d0 | h0 | s0 | w13
  long v13; // x14
  long *v14; // stack - 0x60 | x26
  unsigned long v15; // d1
  void *v16; // stack - 0x58
  
  v9 = (char *)(*dat_1099fccf8)();
  v6 = *v9;
  *v9 = 1;
  if ((!a2) || (!((long *)a0)[9])) {
label_1062fb260:
    *v9 = v6;
    return;
  }
  v1 = &a1[a2];
label_1062fb140:
  v10 = 0;
  v11 = *a1 * 0x517cc1b727220a95;
  v4 = ((long *)a0)[6];
  v5 = ((unsigned long *)a0)[7];
  v12 = v11 >> 0x39;
  v11 &= v5;
  v15 = *(unsigned long *)(v4 + v11);
  v2 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
label_1062fb16c:
  if (!v2) {
    if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1)) {
      v10 += 8;
      v11 = v11 + v10 & v5;
      v15 = *(unsigned long *)(v4 + v11);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v12),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v12),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v12),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v12),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v12),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v12),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v12),-((unsigned char)v15 == v12)))))))) & 0x8080808080808080;
      goto label_1062fb16c;
    }
    goto label_1062fb248;
  }
  v7 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
  v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
  v13 = v4 + (v11 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v5) * -0x10;
  if (*a1 != *(long *)(v13 + -0x10)) {
    v2 = v2 - 1 & v2;
    goto label_1062fb16c;
  }
  v14 = *(long **)(v13 + -8);
  if (v14 != (long *)0xffffffffffffffff) {
    v10 = *v14;
    goto label_1062fb1e0;
  }
  goto label_1062fb248;
  while( true ) {
    if (v10 < 0) {
      v8 = s_1099426f0;
      v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v8,0x109942768);
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e690); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v4 = v10 + 1;
    v3 = *v14 == v10;
    v10 = *v14;
    if (v3) break;
label_1062fb1e0:
    if (!v10) goto label_1062fb248;
  }
  *v14 = v4;
  v8 = (char *)v14;
  if (v14[2])
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e690);
  v14[2] = -1;
  __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11unload_node(a0,&v14[3]);
  v14[2] = v14[2] + 1;
  v10 = *(long *)v8;
  *(long *)v8 = v10 + -1;
  LORelease();
  if (v10 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v8);
  }
label_1062fb248:
  do {
    a1 = &a1[1];
    if (a1 == v1) goto label_1062fb260;
  } while (!((long *)a0)[9]);
  goto label_1062fb140;
}
