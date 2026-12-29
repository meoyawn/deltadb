// Generated c pseudocode; not original source.
// Address: 0x1062f3e34; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs3_NtCs3D23YHuNlAj_7deltadb7storageNtB5_26StorageInvalidationJournal15reclaim_entries(unsigned long *a0) // return-dupe x2
{
  long *v1; // stack - 0x38 | x8
  unsigned long v2; // x10 | x8
  long *v3; // x10 | x9
  long v4; // x9
  long *v5; // x10 | x9
  long *v6; // x10
  unsigned long v7; // x11 | x12
  unsigned long v8; // x11
  unsigned long v9; // x12 | x9
  unsigned long v10; // d0 | x11 | x12 | x20
  long v11; // d0 | tmp_ldxn | x11 | x8
  
  v2 = a0[7];
  if (v2) {
    v3 = (long *)a0[4];
    v11 = *v3;
    v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11))))))));
    v5 = v3;
    while( true ) {
      v10 &= 0x8080808080808080;
      v5 = &v5[1];
      if (v10) break;
      v11 = *v5;
      v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11))))))));
      v3 = &v3[-0x10];
    }
    v7 = v10 - 1 & v10;
    v10 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
    v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
    v10 = *(unsigned long *)((long)v3 + (LZCOUNT(v10 >> 0x20 | v10 << 0x20) & 0x78U) * -2 + -8);
label_1062f3ed4:
    v2 -= 1;
    if (!v7) {
      v6 = v5;
      if (!v2) goto label_1062f3f00;
      do {
        v5 = &v6[1];
        v11 = *v6;
        v3 = &v3[-0x10];
        v7 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
        v6 = v5;
      } while (!v7);
    }
    v9 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
    v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
    v7 = v7 - 1 & v7;
    v9 = *(unsigned long *)((long)v3 + (LZCOUNT(v9 >> 0x20 | v9 << 0x20) & 0x78U) * -2 + -8);
    if (v9 <= v10)
      v10 = v9;
    goto label_1062f3ed4;
  }
  v10 = a0[8];
label_1062f3f00:
  v2 = a0[3];
  if (!v2)
    return;
  do {
    v9 = a0[2];
    v8 = *a0;
    v7 = 0;
    if (v8 <= v9)
      v7 = v8;
    if (v10 < *(unsigned long *)(*(long *)(a0[1] + (v9 - v7) * 8) + 0x30))
      return;
    v7 = 0;
    if (v8 <= v9 + 1)
      v7 = v8;
    a0[2] = (v9 + 1) - v7;
    a0[3] = v2 - 1;
    v1 = *(long **)(a0[1] + v9 * 8);
    v4 = v1[3];
    v11 = v1[5];
    v2 = v1[6] + 1;
    if (v1[6] == -1)
      v2 = 0xffffffffffffffff;
    a0[9] = v2;
    a0[10] = a0[10] - (v11 + v4);
    v11 = *v1;
    *v1 = v11 + -1;
    LORelease();
    if (v11 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb7storage19StorageInvalidationE9drop_slowBK_(&v1);
    }
    v2 = a0[3];
  } while (v2);
  return;
}
