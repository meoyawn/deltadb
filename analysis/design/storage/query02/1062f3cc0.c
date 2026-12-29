// Generated c pseudocode; not original source.
// Address: 0x1062f3cc0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs3_NtCs3D23YHuNlAj_7deltadb7storageNtB5_26StorageInvalidationJournal15plan_for_reader(unsigned long *a0,unsigned long *a1,long a2,unsigned long a3)
{
  unsigned long v1; // tmp
  long v2; // x10
  unsigned long v3; // stack - 0x50 | x2
  long v4; // stack - 0x48 | x9
  long v5; // stack - 0x40 | x9
  long v6; // x10 | x9
  unsigned long v7; // x10 | x13 | x9
  unsigned long v8; // x10 | x11
  unsigned long v9; // x11 | x12 | x13
  unsigned long v10; // x12
  unsigned char v11; // b0 | d0 | h0 | s0 | w13
  long v12; // x14 | x9
  unsigned long v13; // d2
  long v14; // stack - 0x38 | x11
  unsigned long v15; // stack - 0x30 | x12
  long v16; // stack - 0x28 | x9
  long *v17; // stack - 0x20 | x9
  char *v18; // sp | stack - 0x18 | x10
  
  v3 = a3;
  if (!a1[7]) {
label_1062f3da8:
    a1 = (unsigned long *)__RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("no entry found for keySQL access is unavailable for this storage backenda run must contain batchesinvalid run batch byte rangerun batch IDs overlaprun payload timestamp underflowempty run batchrun byte length mismatchNode is already loadedNode must be loaded to serializefailed to write the buffered data",0x16,0x10994d6f8);
label_1062f3dc0:
    v7 = a1[3];
    if (v7) { // branch-flip
      v8 = *a1;
      v9 = 0;
      if (v8 <= a1[2])
        v9 = v8;
      v12 = a1[2] - v9;
      v10 = v8 - v12;
      v2 = v7 - v10;
      v9 = v12 + v7;
      if (v10 <= v7 && v2)
        v9 = v8;
      v6 = 0;
      if (v10 <= v7 && v2)
        v6 = v2;
    }
    else {
      v12 = 0;
      v9 = 0;
      v6 = 0;
    }
    v15 = a1[1];
    v5 = v15 + v12 * 8;
    v14 = v15 + v9 * 8;
    v16 = v15 + v6 * 8;
    v17 = &v4;
    v18 = &v3;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecINtNtB6_4sync3ArcNtNtCs3D23YHuNlAj_7deltadb7storage19StorageInvalidationEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2M_6filter6FilterINtNtNtNtB6_11collections9vec_deque4iter4IterB11_ENCNvMs3_B1k_NtB1k_26StorageInvalidationJournal15plan_for_reader0EEE9from_iterB1m_(&v5);
    return;
  }
  v6 = 0;
  v9 = a1[4];
  v8 = a1[5];
  v11 = (unsigned long)(a2 * 0x517cc1b727220a95) >> 0x39;
  v10 = a2 * 0x517cc1b727220a95 & v8;
  v13 = *(unsigned long *)(v9 + v10);
  v7 = CONCAT17(-((unsigned char)((unsigned long)v13 >> 0x38) == v11),CONCAT16(-((unsigned char)((unsigned long)v13 >> 0x30) == v11),CONCAT15(-((unsigned char)((unsigned long)v13 >> 0x28) == v11),CONCAT14(-((unsigned char)((unsigned long)v13 >> 0x20) == v11),CONCAT13(-((unsigned char)((unsigned long)v13 >> 0x18) == v11),CONCAT12(-((unsigned char)((unsigned long)v13 >> 0x10) == v11),CONCAT11(-((unsigned char)((unsigned long)v13 >> 8) == v11),-((unsigned char)v13 == v11)))))))) & 0x8080808080808080;
  while( true ) {
    if (v7) {
      v1 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v12 = v9 + (v10 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v8) * -0x10;
      if (a2 != *(long *)(v12 + -0x10)) {
        v7 = v7 - 1 & v7;
        continue;
      }
      v4 = *(long *)(v12 + -8);
      v7 = v4 + 1;
      if (v4 == -1)
        v7 = 0xffffffffffffffff;
      if (v7 < a1[9]) {
        *a0 = 0xffffffffffffffff;
        return;
      }
      goto label_1062f3dc0;
    }
    if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v13 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v13 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v13 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v13 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v13 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v13 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v13 >> 8) == '\xff'),-((char)v13 == '\xff')))))))),1) & 1) goto label_1062f3da8;
    v6 += 8;
    v10 = v10 + v6 & v8;
    v13 = *(unsigned long *)(v9 + v10);
    v7 = CONCAT17(-((unsigned char)((unsigned long)v13 >> 0x38) == v11),CONCAT16(-((unsigned char)((unsigned long)v13 >> 0x30) == v11),CONCAT15(-((unsigned char)((unsigned long)v13 >> 0x28) == v11),CONCAT14(-((unsigned char)((unsigned long)v13 >> 0x20) == v11),CONCAT13(-((unsigned char)((unsigned long)v13 >> 0x18) == v11),CONCAT12(-((unsigned char)((unsigned long)v13 >> 0x10) == v11),CONCAT11(-((unsigned char)((unsigned long)v13 >> 8) == v11),-((unsigned char)v13 == v11)))))))) & 0x8080808080808080;
  }
}
