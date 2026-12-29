// Generated c pseudocode; not original source.
// Address: 0x105e96d54; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend32next_timeline_snapshot_evolutionB9_(int *a0,long a1,unsigned long a2) // return-dupe x2
{
  char v1 [16]; // stack - 0xc8 | x9
  long *v2; // stack - 0x110 | stack - 0x150 | x24
  void *v3; // stack - 0x78 | x21
  char (*v4)[16]; // stack - 0x160 | stack - 0x170 | x10 | x8
  long v5; // stack - 0x168 | w8 | w9 | x20 | x8 | x9
  unsigned long v6; // stack - 0xf8 | x8
  long v7; // stack - 0x168 | stack - 0xd8 | x8 | x9
  int v8; // stack - 0x80 | stack - 0xa0 | w8
  unsigned long *v9; // stack - 0xa0 | w26 | w8 | x8
  long *v10; // q0 | stack - 0x110 | stack - 0x150 | stack - 0xc0 | x24 | x8
  long *v11 [2]; // stack - 0xe8 | x8
  unsigned long v12; // stack - 0xb0
  unsigned long v13; // x0
  void *v14; // stack - 0x78 | stack - 0x98 | x0 | x20 | x21
  long v15; // stack - 0xc8 | x9
  long v16; // tmp_ldxn | x22 | x8 | x9
  char (*v17)[16]; // x10
  long *v18; // x10
  long *v19; // x14
  long v20; // stack - 0x168 | x20
  int v21; // w23
  int v22; // w23
  int v23; // stack - 0x90 | w25
  int v24; // stack - 0x9c | w26
  char v25 [16]; // q0
  unsigned long v26; // d1
  unsigned long v27; // q1
  char (*v28)[16]; // stack - 0x120 | stack - 0x160 | x10 | x8 | x9
  unsigned long v29; // d0 | stack - 0x118 | stack - 0x158 | stack - 0xc8 | x1 | x9
  long v30; // d1 | stack - 0x108 | stack - 0x148 | x10 | x9
  unsigned long v31; // q1 | stack - 0x140
  unsigned long v32; // d0 | stack - 0x138
  unsigned long v33; // q0 | stack - 0x130
  unsigned long v34; // stack - 0x128 | x11
  char (*v35)[16]; // d0 | stack - 0x120 | stack - 0x160 | x9
  unsigned long v36; // q0 | stack - 0x118 | stack - 0x158 | x1
  long *v37; // d1 | stack - 0x110 | stack - 0x150 | x24
  long v38; // q1 | stack - 0x108 | stack - 0x148 | x9
  long v39; // stack - 0xf0 | x1 | x8
  char (*v40)[16]; // stack - 0x160 | stack - 0xd0 | x8
  long v41; // stack - 0x148 | stack - 0xb8 | x10
  unsigned long v42; // stack - 0xa8
  void *v43; // stack - 0x98 | x20
  int v44; // stack - 0x90 | w25
  unsigned long v45; // stack - 0x6c | stack - 0x8c | x9
  unsigned int v46; // stack - 0x84 | w9
  int v47; // stack - 0x7c | stack - 0x9c | w26
  void *v48; // stack - 0x78 | stack - 0x98 | x20 | x21
  int v49; // stack - 0x70 | stack - 0x90 | w25
  unsigned int v50; // stack - 0x6c
  unsigned int v51; // stack - 0x68
  unsigned int v52; // stack - 0x64 | stack - 0x84 | w9
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v5,a1,a2);
  if ((int)v5 != -1) {
    *(unsigned long *)&a0[4] = v29;
    *(long **)&a0[6] = v10;
    *(long *)&a0[8] = v30;
    *(unsigned long *)&a0[10] = v31;
    *(unsigned long *)&a0[0xc] = v32;
    *(unsigned long *)&a0[0xe] = v33;
    *(unsigned long *)&a0[0x10] = v34;
    *a0 = (int)v5;
    a0[1] = ((int *)&v5)[1];
    *(char (**)[16])&a0[2] = v28;
    return;
  }
  v4 = v28;
  v39 = *(long *)v28[7];
  v6 = 1;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v5,a1 + 0x88,0x1091f8224,0x1b4,&v6,1,1);
  if (v5 != -1) { // branch-flip
    v41 = v30;
    v7 = v5;
    v40 = v28;
    if (v29) { // branch-flip
      v20 = *(long *)*v28;
      v35 = *(char (**)[16])&(*v28)[8];
      v36 = *(unsigned long *)v28[1];
      v37 = *(long **)&v28[1][8];
      v38 = *(long *)v28[2];
      v15 = v29 - 1;
      v17 = (char (*)[16])((long)v28 + v15 * 0x28);
      v25 = *v17;
      v26 = *(unsigned long *)v17[1];
      v27 = *(unsigned long *)&v17[1][8];
      *(unsigned long *)v28[2] = *(unsigned long *)v17[2];
      *v28 = v25;
      *(unsigned long *)v28[1] = v26;
      *(unsigned long *)&v28[1][8] = v27;
      v16 = *v10 + -1;
      *v10 = v16;
    }
    else {
      v20 = -1;
      v16 = *v10 + -1;
      *v10 = v16;
      v15 = 0;
    }
    *(unsigned long *)&v1[8] = (unsigned long)v10;
    *(unsigned long *)v1 = v15;
    if (!v16)
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v1[8]);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v7);
    if (v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v7 * 0x28,8);
    v2 = v37;
    if (v20 != -1) { // branch-flip
      v29 = v36;
      v28 = v35;
      v30 = v38;
      v10 = v37;
      v12 = 0x1091e255d;
      v42 = 0x15;
      v5 = v20;
      if (v38) {
        v13 = 0;
        v16 = v38 * 0x18;
        v18 = &v37[4];
        do {
          if ((*v18 == 0x15) && (v19 = (long *)v18[-1], (*v19 == 0x655f657669746361 && v19[1] == 0x6e6f6974756c6f76) && *(long *)((long)v19 + 0xd) == 0x646975755f6e6f69)) {
            if (v36 <= v13)
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v13,v36,0x10994cb80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&v8,&v35[v13 * 2]);
            v3 = v48;
            v16 = CONCAT44(v47,v8);
            v14 = v48;
            if (v16 == -1) goto label_105e9713c;
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&v9,v48,CONCAT44(v50,v49));
            v24 = ((int *)&v9)[1];
            if ((int)v9 != -1) { // branch-flip
              v51 = (unsigned int)((unsigned long)v45 >> 0x20);
              v50 = (unsigned int)v45;
              v48 = v43;
              v52 = v46;
              v49 = v44;
              v8 = (int)v9;
              v47 = ((int *)&v9)[1];
              v21 = 10;
              v14 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(&v8);
            }
            else {
              v21 = -1;
              v14 = v43;
            }
            if (v16)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v16,1);
            v16 = *v2 + -1;
            *v2 = v16;
            v23 = v44;
            v22 = v21;
            goto label_105e96fc0;
          }
          v13 += 1;
          v18 = &v18[3];
          v16 -= 0x18;
        } while (v16);
      }
      v9 = &v12;
      v43 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
      v14 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943d222,&v9);
label_105e9713c:
      v22 = 10;
      v21 = 10;
      v16 = *v2 + -1;
      *v2 = v16;
label_105e96fc0:
      if (!v16) {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v10);
        v21 = v22;
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
      if (v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v5 << 5,8);
      if (v21 != -1) { // branch-flip
        *a0 = v21;
        a0[1] = v24;
        *(void **)&a0[2] = v14;
        a0[4] = v23;
      }
      else {
        *(char *)&a0[1] = 1;
        *(int *)((long)a0 + 5) = v24;
        *(void **)((long)a0 + 9) = v14;
        *(int *)((long)a0 + 0x11) = v23;
        *a0 = -1;
      }
    }
    else {
      *(char *)&a0[1] = 0;
      *a0 = -1;
    }
    if (v6 <= 2) goto label_105e970d8;
  }
  else {
    *a0 = 10;
    *(char (**)[16])&a0[2] = v28;
    if (v6 <= 2) goto label_105e970d8;
  }
  if ((v6 != 3) && (v39 == -1)) {
    v16 = *v11[0];
    *v11[0] = v16 + -1;
    if (!(v16 + -1))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v11);
  }
  else if (v39)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0],v39,1);
label_105e970d8:
  v16 = *(long *)*v4;
  *(long *)*v4 = v16 + -1;
  LORelease();
  if (v16 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v4);
  return;
}
