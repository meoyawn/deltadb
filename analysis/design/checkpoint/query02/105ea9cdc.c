// Generated c pseudocode; not original source.
// Address: 0x105ea9cdc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend38oldest_checkpoint_publication_in_phaseB9_(unsigned long *a0,long a1,unsigned long a2,unsigned char a3) // return-dupe
{
  char v1 [16]; // d1 | q0 | q1 | stack - 0x258 | stack - 0x260 | stack - 0xc0 | stack - 0xc8
  char v2 [16]; // q0 | stack - 0x100 | stack - 0x1e0 | stack - 0x1e8 | stack - 0x1e9 | stack - 0xf7
  char v3 [16]; // q0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x60
  char v4 [16]; // q1 | stack - 0x198 | stack - 0x1a0 | stack - 0x50 | x8
  char v5 [8]; // q0 | stack - 0x107 | stack - 0x108 | stack - 0x138
  int v6; // stack - 0x120 | w8
  unsigned long v7; // stack - 0x188 | x8
  long *v8 [2]; // stack - 0x130 | x8
  long v9; // stack - 0x148 | x8 | x9
  long v10; // stack - 0x68 | x22 | x8
  long *v11 [23]; // stack - 0x268 | x8 | x9
  long *v12 [2]; // stack - 0x158 | x8
  long *v13 [2]; // stack - 0x178 | x8
  long v14; // stack - 0x138 | tmp_ldxn | x8 | x9
  char (*v15)[16]; // x10
  long v16; // stack - 0x68 | x22
  unsigned long v17; // d1
  unsigned long v18; // q1
  unsigned long v19; // d0 | stack - 0x1b0
  unsigned long v20; // q0 | stack - 0x1a8
  unsigned long v21; // d1 | stack - 0x1a0
  unsigned long v22; // q1 | stack - 0x198
  long v23; // stack - 0x180 | x1 | x8
  unsigned long v24; // stack - 0x168
  unsigned long v25; // stack - 0x160 | x1 | x2 | x22 | x9
  char (*v26)[16]; // stack - 0x140 | x8
  unsigned int v27; // stack - 0x11c | w9
  char v28; // stack - 0x118 | w8
  undefined7 v29; // stack - 0x117 | stack - 0x200
  char v30; // stack - 0x110 | stack - 0x1f9
  undefined7 v31; // stack - 0x10f | stack - 0x1f8
  char v32; // stack - 0x108 | stack - 0x1f1
  undefined7 v33; // stack - 0x107 | stack - 0x1f0
  char v34; // stack - 0x100 | stack - 0x1e9
  undefined7 v35; // stack - 0xff
  char v36; // stack - 0xf8
  undefined7 v37; // stack - 0x1e0 | stack - 0xf7
  char v38; // stack - 0x1d9 | stack - 0xf0
  undefined7 v39; // stack - 0x1d8 | stack - 0xef
  char v40; // stack - 0x1d1 | stack - 0xe8
  undefined7 v41; // stack - 0x1d0 | stack - 0xe7
  char v42; // stack - 0x1c9 | stack - 0xe0
  undefined7 v43; // stack - 0x1c8 | stack - 0xdf
  char v44; // stack - 0x1c1 | stack - 0xd8
  undefined7 v45; // stack - 0x1c0 | stack - 0xd7
  unsigned long v46; // q0 | q1 | stack - 0x1b9 | stack - 0xd0 | x8
  unsigned long v47; // d1 | stack - 0x260 | stack - 0xc8
  unsigned long v48; // q1 | stack - 0x258 | stack - 0xc0
  unsigned long v49; // d0 | d1 | stack - 0x250 | stack - 0xb8
  unsigned long v50; // q0 | q1 | stack - 0x248 | stack - 0xb0
  unsigned long v51; // d0 | stack - 0x240 | stack - 0xa8
  unsigned long v52; // q0 | stack - 0x238 | stack - 0xa0
  unsigned long v53; // d1 | stack - 0x230 | stack - 0x98
  unsigned long v54; // q1 | stack - 0x228 | stack - 0x90
  unsigned long v55; // d0 | d2 | stack - 0x220 | stack - 0x88
  unsigned long v56; // q0 | q2 | stack - 0x218 | stack - 0x80
  unsigned long v57; // d1 | d3 | stack - 0x210 | stack - 0x78
  unsigned long v58; // q1 | q3 | stack - 0x208 | stack - 0x70
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v6,a1,a2);
  if (v6 != -1) {
    a0[4] = CONCAT71(v31,v30);
    a0[5] = CONCAT71(v33,v32);
    a0[6] = CONCAT71(v35,v34);
    a0[7] = CONCAT71(v37,v36);
    a0[8] = CONCAT71(v39,v38);
    a0[9] = CONCAT71(v41,v40);
    a0[10] = CONCAT71(v43,v42);
    *(int *)&a0[2] = v6;
    ((unsigned int *)a0)[5] = v27;
    a0[3] = CONCAT71(v29,v28);
    *(char *)&a0[1] = 0xff;
    return;
  }
  v11[0] = (long *)CONCAT71(v29,v28);
  v23 = v11[0][0xe];
  v7 = 1;
  v24 = 1;
  v25 = a3;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v6,a1 + 0x88,0x1091f9c2e,0x475,&v7,2,1);
  v9 = CONCAT44(v27,v6);
  v26 = (char (*)[16])CONCAT71(v29,v28);
  if (v9 != -1) { // branch-flip
    v14 = CONCAT71(v31,v30);
    v5[8] = v32;
    *(unsigned long *)v5 = (char[8])v14;
    memcpy(&v5[9],&v33,7);
    if (v14) { // branch-flip
      v16 = *(long *)*v26;
      v19 = *(unsigned long *)&(*v26)[8];
      v20 = *(unsigned long *)v26[1];
      v21 = *(unsigned long *)&v26[1][8];
      v22 = *(unsigned long *)v26[2];
      v15 = (char (*)[16])((long)v26 + (v14 + -1) * 0x28);
      *(unsigned __int128 *)v1 = *v15;
      v17 = *(unsigned long *)v15[1];
      v18 = *(unsigned long *)&v15[1][8];
      *(unsigned long *)v26[2] = *(unsigned long *)v15[2];
      *v26 = *(unsigned __int128 *)v1;
      *(unsigned long *)v26[1] = v17;
      *(unsigned long *)&v26[1][8] = v18;
      *(unsigned long *)v5 = (char[8])(v14 + -1);
      v14 = *v8[0] + -1;
      *v8[0] = v14;
    }
    else {
      v16 = -1;
      v14 = *v8[0] + -1;
      *v8[0] = v14;
    }
    if (!v14)
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v8);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v9);
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v9 * 0x28,8);
    if (v16 != -1) { // branch-flip
      *(unsigned long *)&v3[8] = v20;
      *(unsigned long *)v3 = v19;
      *(unsigned long *)&v4[8] = v22;
      *(unsigned long *)v4 = v21;
      v10 = v16;
      __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend33decode_checkpoint_publication_row(&v6,a2,&v11[0][2],&v10);
      v14 = *(long *)*(unsigned long *)v4;
      *(long *)*(unsigned long *)v4 = v14 + -1;
      if (!(v14 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v10);
      if (v10)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v3,v10 << 5,8);
      if (v28 != '\x02') { // branch-flip
        *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v34,v33);
        *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v36,v35);
        *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v38,v37);
        *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v40,v39);
        *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v42,v41);
        *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v44,v43);
        a0[9] = CONCAT71(v45,v44);
        a0[10] = v46;
        *(unsigned long *)((long)a0 + 9) = CONCAT17(v30,v29);
        *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v32,v31);
        a0[0xf] = v51;
        a0[0x10] = v52;
        a0[0x11] = v53;
        a0[0x12] = v54;
        a0[0x13] = v55;
        a0[0x14] = v56;
        a0[0x15] = v57;
        a0[0x16] = v58;
        *(unsigned long *)&v1[8] = v48;
        *(unsigned long *)v1 = v47;
        *(char (*)[16])&a0[0xb] = *(unsigned __int128 *)v1;
        a0[0xd] = v49;
        a0[0xe] = v50;
        *a0 = CONCAT44(v27,v6);
        *(char *)&a0[1] = v28;
      }
      else {
        *(unsigned long *)&v2[1] = CONCAT17(v36,v35);
        v2[0] = v34;
        memcpy(&v2[9],&v37,7);
        a0[6] = CONCAT71(v39,v38);
        a0[7] = CONCAT71(v41,v40);
        a0[8] = CONCAT71(v43,v42);
        a0[9] = CONCAT71(v45,v44);
        a0[10] = v46;
        a0[2] = CONCAT71(v31,v30);
        a0[3] = CONCAT71(v33,v32);
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v2;
        *(char *)&a0[1] = 0xff;
      }
    }
    else {
      *(char *)&a0[1] = 2;
    }
    if (3 <= v7) {
      if ((v7 != 3) && (v23 == -1)) {
        v14 = *v13[0];
        *v13[0] = v14 + -1;
        if (!(v14 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
      }
      else if (v23)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v23,1);
    }
  }
  else {
    *(unsigned int *)&a0[2] = 10;
    a0[3] = (unsigned long)v26;
    *(char *)&a0[1] = 0xff;
    if (3 <= v7) {
      if ((v7 != 3) && (v23 == -1)) {
        v14 = *v13[0];
        *v13[0] = v14 + -1;
        if (!(v14 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
      }
      else if (v23)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v23,1);
    }
  }
  if (3 <= v24) {
    if ((v24 != 3) && (v25 == 0xffffffffffffffff)) {
      v14 = *v12[0];
      *v12[0] = v14 + -1;
      if (!(v14 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
    }
    else if (v25)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v25,1);
  }
  v14 = *v11[0];
  *v11[0] = v14 + -1;
  LORelease();
  if (v14 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v11);
    return;
  }
  return;
}
