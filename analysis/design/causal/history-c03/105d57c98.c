// Generated c pseudocode; not original source.
// Address: 0x105d57c98; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe(unsigned long *a0,unsigned long *a1,unsigned long a2) // return-dupe x2
{
  unsigned long v1; // x23
  unsigned long *v2; // x0 | x10 | x20 | x21 | x26 | x8
  unsigned char v3; // w28
  unsigned long v4; // x8
  unsigned long *v5; // stack - 0x68 | stack - 0x70 | x10 | x25 | x26 | x8 | x9
  int v6; // w0 | w8
  unsigned int v7; // w8
  unsigned long v8; // x2 | x8
  char v9; // w8 | w9
  unsigned long v10; // q0 | x2 | x23 | x24 | x27 | x9
  unsigned long v11; // d1 | x24 | x8
  unsigned long v12; // q1 | x22 | x23 | x25
  unsigned long *v13; // stack - 0x68 | x20 | x25 | x26
  unsigned long v14; // x26
  
  __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E6retainNCNvMs4_BL_NtBL_14HistoryVersion7observe0EBN_(a0,a2);
  v11 = a0[4];
  v13 = &a0[1];
  v10 = *v13;
  v2 = (unsigned long *)*a0;
  if (v11 <= 1) {
    v10 = v11;
    v2 = a0;
  }
  if (v10) { // branch-flip
    v14 = *a1;
    if (v10 != 1) { // branch-flip
      v12 = 0;
      v3 = *(unsigned char *)&a1[1];
      do {
        v1 = (v10 >> 1) + v12;
        v5 = &v2[v1 * 4];
        v8 = *v5;
        v7 = v14 < v8;
        if (v8 < v14)
          v7 = 0xffffffff;
        if (v8 == v14) {
          v7 = (unsigned int)*(unsigned char *)&v5[1] - (unsigned int)v3;
          if (!v7) {
            v8 = 0x10;
            if (!*(unsigned char *)&v5[1])
              v8 = 0x14;
            v6 = memcmp((void *)((long)v5 + 9),(void *)((long)a1 + 9),v8);
            v7 = 0 < v6;
            if (v6 <= -1)
              v7 = 0xffffffff;
          }
        }
        if ((v7 & 0xff) != 1)
          v12 = v1;
        v10 -= v10 >> 1;
      } while (2 <= v10);
    }
    else {
      v12 = 0;
    }
    v5 = &v2[v12 * 4];
    v10 = *v5;
    v9 = v14 < v10;
    if (v10 < v14)
      v9 = '\xff';
    if (v10 != v14) { // branch-flip
      if (!v9)
        return;
    }
    else {
      v9 = *(char *)&v5[1] - *(char *)&a1[1];
      if (!v9) {
        v10 = 0x10;
        if (!*(char *)&v5[1])
          v10 = 0x14;
        v6 = memcmp((void *)((long)v5 + 9),(void *)((long)a1 + 9),v10);
        v9 = 0 < v6;
        if (v6 <= -1)
          v9 = '\xff';
      }
      if (!v9)
        return;
    }
    if (v9 == '\xff')
      v12 += 1;
  }
  else {
    v12 = 0;
  }
  v5 = v13;
  if (v11 <= 1) {
    v11 = 1;
    v5 = &a0[4];
  }
  v10 = *v5;
  if (v10 != v11) // branch-flip
    v4 = v10 - v12;
  else {
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E21reserve_one_uncheckedBM_(a0);
    v2 = (unsigned long *)*a0;
    v10 = a0[1];
    v4 = v10 - v12;
    v5 = v13;
  }
  if (v12 > v10)
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("index exceeds lengthfile tree should have a root directorycreated entry path has no parentnon-root entry path has no parentnon-root entry path has no basenamerelocated child inode not foundrelocated child is not located under its parentcoalesced inodes must both be directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination and source slices have different lengthsstored seal boundaries must resolve in their fragment indexalias summary covering at least one item must have max_source_endSealedIntervalKeystartseal_idinterval_indexinternal error: entered unreachable codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded - unbounded is invalidunbounded - unbounded is invalidderived file tree entries should have a visible ownerInodeIdordinalStartfragment_idEnd",0x14,0x1099314b0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v13 = &v2[v12 * 4];
  if (v4)
    memmove(&v13[4],v13,v4 << 5);
  *v5 = v10 + 1;
  v10 = a1[1];
  v11 = a1[2];
  v12 = a1[3];
  *v13 = *a1;
  v13[1] = v10;
  v13[2] = v11;
  v13[3] = v12;
  return;
}
