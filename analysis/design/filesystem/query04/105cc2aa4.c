// Generated c pseudocode; not original source.
// Address: 0x105cc2aa4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsB_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_18DiskReconcileScope5merge(unsigned long *a0,unsigned long *a1,unsigned int *a2) // return-dupe x3
{
  unsigned long *v1; // x0 | x8
  unsigned long v2; // stack - 0x68 | stack - 0x88 | x10
  unsigned long v3; // stack - 0x70 | stack - 0x90 | stack - 0xc0 | x22
  unsigned long v4; // stack - 0x68 | stack - 0x88 | stack - 0xb8 | x20
  unsigned int v5; // w23
  char v6 [16]; // d0 | q0 | stack - 0xb8 | stack - 0xc0 | x10 | x20 | x22 | x9
  long v7 [2]; // stack - 0x58 | x8
  unsigned long v8; // stack - 0x80 | stack - 0xa0 | x11 | x8 | x9
  long v9; // tmp_ldxn | x8
  long *v10; // x8
  unsigned long v11; // stack - 0x70 | stack - 0x90 | x9
  unsigned long v12; // x11
  unsigned long v13; // stack - 0x60 | stack - 0xb0 | x21
  char v14 [16]; // q0 | stack - 0xc0
  unsigned long v15; // stack - 0xb0 | x21 | x8
  unsigned long v16; // stack - 0x98
  unsigned long v17; // stack - 0x70 | stack - 0x90 | stack - 0xc0 | x22 | x9
  unsigned long v18; // stack - 0x68 | stack - 0x88 | stack - 0xb8 | x10 | x20
  unsigned long v19; // stack - 0x80 | stack - 0xa0 | x11 | x8 | x9
  unsigned long v20; // stack - 0x78
  unsigned long v21; // stack - 0x70 | stack - 0x90 | stack - 0xc0 | x22 | x9
  unsigned long v22; // stack - 0x68 | stack - 0x88 | stack - 0xb8 | x10 | x20
  unsigned long v23; // stack - 0x60 | stack - 0xb0 | x21 | x8
  long v24; // stack - 0x48 | x9
  
  v12 = *a1;
  v11 = *(unsigned long *)*(char (*)[16])&a1[1];
  v2 = a1[2];
  v23 = a1[3];
  v5 = *a2;
  v3 = *(unsigned long *)*(char (*)[16])&a2[2];
  v4 = *(unsigned long *)&a2[4];
  v13 = *(unsigned long *)&a2[6];
  if ((v12 == 1) && (v5 & 1)) {
    v14 = *(char (*)[16])&a1[1];
    v15 = a1[3];
    v18 = v4;
    v23 = v13;
    v17 = v3;
    if (v15 < v13) {
      *(unsigned long *)v6 = SUB168(v14,0);
      *(unsigned long *)&v6[8] = SUB168(v14,8);
      v18 = *(unsigned long *)&v6[8];
      v23 = v15;
      v17 = *(unsigned long *)v6;
      v14 = *(char (*)[16])&a2[2];
      v15 = v13;
    }
    memcpy(&v6,&v14,0x10);
    if (!v17)
      v23 = 0;
    v8 = v17 != 0;
    v16 = 0;
    v20 = 0;
    v19 = v8;
    v21 = v17;
    v22 = v18;
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    while (v7[0]) {
      v1 = (unsigned long *)(v7[0] + v24 * 0x10);
      __RNvMsB_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_18DiskReconcileScope11insert_path(v6,*v1,v1[1]);
      __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    }
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    while (v7[0]) {
      v1 = (unsigned long *)(v7[0] + v24 * 0x10);
      v10 = (long *)*v1;
      v9 = *v10;
      *v10 = v9 + -1;
      LORelease();
      if (v9 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v1);
      }
      __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    }
    a0[1] = *(unsigned long *)v6;
    a0[2] = *(unsigned long *)&v6[8];
    a0[3] = v15;
    *a0 = 1;
    return;
  }
  *a0 = 0;
  if (v12 & 1) {
    if (!v11)
      v23 = 0;
    else {
      v16 = 0;
      v20 = 0;
      v17 = v11;
      v18 = v2;
      v21 = v11;
      v22 = v2;
    }
    v8 = v11 != 0;
    v19 = v8;
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    while (v7[0]) {
      v1 = (unsigned long *)(v7[0] + v24 * 0x10);
      v10 = (long *)*v1;
      v9 = *v10;
      *v10 = v9 + -1;
      LORelease();
      if (v9 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v1);
      }
      __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    }
  }
  if (v5 & 1) {
    if (!v3)
      v13 = 0;
    else {
      v16 = 0;
      v20 = 0;
      v17 = v3;
      v18 = v4;
      v21 = v3;
      v22 = v4;
    }
    v8 = v3 != 0;
    v19 = v8;
    v23 = v13;
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
    if (v7[0]) {
      do {
        v1 = (unsigned long *)(v7[0] + v24 * 0x10);
        v10 = (long *)*v1;
        v9 = *v10;
        *v10 = v9 + -1;
        LORelease();
        if (v9 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v1);
        }
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB7_7set_val9SetValZSTE10dying_nextB1b_(v7,&v8);
      } while (v7[0]);
      return;
    }
    return;
  }
  return;
}
