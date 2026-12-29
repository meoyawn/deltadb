// Generated c pseudocode; not original source.
// Address: 0x105eb09e4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend45next_history_checkpoint_builder_timeline_workB9_(int *a0,long a1,char (*a2)[16]) // return-dupe x2
{
  unsigned int v1; // w22
  long v2; // x10
  unsigned long v3; // x9
  unsigned long v4; // tmp
  char v5 [16]; // q0 | q1 | stack - 0x188 | stack - 0x88 | x1:x0
  char v6 [16]; // q1 | stack - 0x158 | stack - 0x160 | stack - 0xe8 | x8
  char v7 [8]; // q0 | stack - 0x138 | stack - 0xac | stack - 0xb0
  char (**v8)[16]; // stack - 0xc8 | w24 | w28 | w8 | w9 | x9
  unsigned long v9; // stack - 0x100 | x21 | x8
  long *v10 [2]; // stack - 0x130 | x8
  char (**v11)[16]; // stack - 0x148 | stack - 0xc8 | x8 | x9
  char (*v12)[16]; // stack - 0x178 | x24 | x8
  char (*v13)[16]; // stack - 0x80 | x1 | x21 | x8
  long *v14; // q0 | stack - 0x168 | stack - 0xf0 | x8
  undefined8 v15; // stack - 0xd8
  char (*v16)[16]; // stack - 0xc0 | x10 | x21 | x23 | x8
  long v17; // stack - 0x138 | tmp_ldxn | x8 | x9
  unsigned long v18; // x0 | x11
  char (*v19)[16]; // stack - 0x80 | x0 | x1 | x21
  char (*v20)[16]; // stack - 0x190 | x1 | x8
  char (*v21)[16]; // stack - 0x190 | stack - 0x80 | x0 | x1 | x21 | x8
  char (*v22)[16]; // stack - 0x178 | x10 | x24
  unsigned char v23; // b0 | d0 | h0 | s0 | w11 | w25 | w8
  long v24; // x13
  unsigned long v25; // stack - 0x100 | x12 | x21
  int v26; // stack - 0x194 | stack - 0xc8 | w24 | w8
  int v27; // stack - 0xc8 | w24
  unsigned int v28; // stack - 0xac | w25
  unsigned long v29; // x26
  int v30; // stack - 0xb8 | w27
  int v31; // stack - 0xc4 | w28
  unsigned long v32; // x28
  unsigned long v33; // q1
  unsigned long v34; // d1 | d2
  char (*v35)[16]; // d1 | stack - 0x190 | stack - 0x90 | x1 | x8
  unsigned long v36; // q1 | stack - 0x188 | stack - 0x88
  long v37; // d0 | stack - 0x170
  long *v38; // q0 | stack - 0x168
  unsigned long v39; // d1 | stack - 0x160
  unsigned long v40; // q1 | stack - 0x158
  char (*v41)[16]; // stack - 0x140
  char v42 [16]; // d0 | q0 | stack - 0x120 | stack - 0x98 | stack - 0xa0
  unsigned short v43; // stack - 0x104 | stack - 0xa3 | w8
  char v44; // stack - 0x102 | stack - 0xa1 | w8
  char v45 [16]; // d0 | stack - 0x170 | stack - 0xf8 | x1 | x8
  undefined8 v46; // stack - 0xd0
  int v47; // stack - 0xb8 | w27
  unsigned int v48; // stack - 0xb4
  unsigned int v49; // stack - 0xb0
  unsigned int v50; // stack - 0xac | w25
  undefined5 v51; // stack - 0xa8 | x20
  unsigned short v52; // stack - 0xa3 | w8
  char v53; // stack - 0x102 | stack - 0xa1 | w8
  unsigned long v54; // q1 | stack - 0xa0
  unsigned long v55; // d0 | stack - 0x98
  char (*v56)[16]; // d1 | q0 | stack - 0x90
  unsigned long v57; // q1 | stack - 0x88 | x11
  void *v58; // stack - 0x78
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v8,a1,a2);
  if ((int)v8 != -1) {
    *(unsigned long *)&a0[4] = CONCAT44(v48,v47);
    *(unsigned long *)&a0[6] = CONCAT44(v50,v49);
    *(unsigned long *)&a0[8] = CONCAT17(v53,CONCAT25(v52,v51));
    *(unsigned long *)&a0[10] = v54;
    *(unsigned long *)&a0[0xc] = v55;
    *(char (**)[16])&a0[0xe] = v56;
    *(unsigned long *)&a0[0x10] = v57;
    *a0 = (int)v8;
    a0[1] = ((int *)&v8)[1];
    *(void **)&a0[2] = v16;
    return;
  }
  v12 = (char (*)[16])v16;
  v9 = 1;
  v45 = *(long *)*(char (*)[16])((long)v16 + 0x70);
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v8,a1 + 0x88,0x1091fb240,0x10b,&v9,1,1);
  if (v8 == (char (**)[16])0xffffffffffffffff) {
    *a0 = 10;
    *(void **)&a0[2] = v16;
    if (3 <= v9) {
      if ((v9 != 3) && (v45 == -1)) {
        v17 = *v14;
        *v14 = v17 + -1;
        if (!(v17 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v14);
      }
      else if (v45)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v45,1);
    }
    goto label_105eb0cb4;
  }
  v17 = CONCAT44(v48,v47);
  *(unsigned int *)&v7[8] = v49;
  *(unsigned long *)v7 = (char[8])v17;
  *(unsigned int *)&v7[0xc] = v50;
  v11 = v8;
  v41 = (char (*)[16])v16;
  if (v17) { // branch-flip
    v25 = *(unsigned long *)*(char (*)[16])v16;
    v37 = ((long *)*(char (*)[16])v16)[1];
    v38 = *(long **)*(char (*)[16])((long)v16 + 0x10);
    v39 = ((unsigned long *)*(char (*)[16])((long)v16 + 0x10))[1];
    v40 = *(unsigned long *)*(char (*)[16])((long)v16 + 0x20);
    v22 = (char (*)[16])((long)v16 + (v17 + -1) * 0x28);
    *(unsigned __int128 *)v5 = *v22;
    v34 = *(unsigned long *)v22[1];
    v33 = ((unsigned long *)v22[1])[1];
    *(unsigned long *)*(char (*)[16])((long)v16 + 0x20) = *(unsigned long *)v22[2];
    *(char (*)[16])v16 = *(unsigned __int128 *)v5;
    *(unsigned long *)*(char (*)[16])((long)v16 + 0x10) = v34;
    ((unsigned long *)*(char (*)[16])((long)v16 + 0x10))[1] = v33;
    *(unsigned long *)v7 = (char[8])(v17 + -1);
    v17 = *v10[0] + -1;
    *v10[0] = v17;
  }
  else {
    v25 = 0xffffffffffffffff;
    v17 = *v10[0] + -1;
    *v10[0] = v17;
  }
  if (!v17)
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v10);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v11);
  if (v11)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,(long)v11 * 0x28,8);
  if (3 <= v9) {
    if ((v9 != 3) && (v45 == -1)) {
      v17 = *v14;
      *v14 = v17 + -1;
      if (!(v17 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v14);
    }
    else if (v45)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v45,1);
  }
  v22 = v12;
  if (v25 == 0xffffffffffffffff) {
    *(char *)&a0[4] = 2;
label_105eb0c10:
    *a0 = -1;
    goto label_105eb0cb4;
  }
  v45 = v37;
  v14 = v38;
  *(unsigned long *)&v6[8] = v40;
  *(unsigned long *)v6 = v39;
  v9 = v25;
  *(unsigned __int128 *)v5 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v9,0x1091e08ff,0xe);
  v19 = SUB168(*(unsigned __int128 *)v5,8);
  if (SUB168(*(unsigned __int128 *)v5,0) & 1) { // branch-flip
label_105eb0bf0:
    v26 = 10;
    v17 = *(long *)*(unsigned long *)v6 + -1;
    *(long *)*(unsigned long *)v6 = v17;
    v27 = 10;
    v31 = v32;
    v21 = v19;
  }
  else {
    *(unsigned __int128 *)v5 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v9,0x1091e090d,0x12);
    v20 = SUB168(*(unsigned __int128 *)v5,8);
    v21 = v20;
    if (!(SUB168(*(unsigned __int128 *)v5,0) & 1)) {
      v13 = v19;
      if (((long *)v22[5])[1]) {
        v18 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRxECs3D23YHuNlAj_7deltadb(&v22[6],&v13);
        v17 = 0;
        v2 = *(long *)v22[4];
        v3 = ((unsigned long *)v22[4])[1];
        v23 = v18 >> 0x39;
        v18 &= v3;
        v34 = *(unsigned long *)(v2 + v18);
        v25 = CONCAT17(-((unsigned char)((unsigned long)v34 >> 0x38) == v23),CONCAT16(-((unsigned char)((unsigned long)v34 >> 0x30) == v23),CONCAT15(-((unsigned char)((unsigned long)v34 >> 0x28) == v23),CONCAT14(-((unsigned char)((unsigned long)v34 >> 0x20) == v23),CONCAT13(-((unsigned char)((unsigned long)v34 >> 0x18) == v23),CONCAT12(-((unsigned char)((unsigned long)v34 >> 0x10) == v23),CONCAT11(-((unsigned char)((unsigned long)v34 >> 8) == v23),-((unsigned char)v34 == v23)))))))) & 0x8080808080808080;
label_105eb0d38:
        v35 = v20;
        if (v25) {
          v4 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v24 = v2 + (v18 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v3) * -0x20;
          if (*(char (**)[16])(v24 + -0x20) == v19) {
            v30 = *(int *)(v24 + -0x18);
            v32 = *(unsigned long *)(v24 + -0x14);
            v23 = *(unsigned char *)(v24 + -4);
            v28 = v23;
            v26 = *(int *)(v24 + -0xc);
            v1 = *(unsigned int *)(v24 + -8);
            v29 = v1;
            *(unsigned __int128 *)v5 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v9,0x1091e398a,10);
            v19 = SUB168(*(unsigned __int128 *)v5,8);
            if (SUB168(*(unsigned __int128 *)v5,0) & 1) goto label_105eb0bf0;
            v15 = 0x1091e3994;
            v46 = 0x2e;
            if (0 <= (long)v19) { // branch-flip
              *(unsigned __int128 *)v5 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v9,0x1091e39c2,0x18);
              v21 = SUB168(*(unsigned __int128 *)v5,8);
              if (SUB168(*(unsigned __int128 *)v5,0) == 1) goto label_105eb0c34;
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v8,v21,0x1091e39da,0x32);
              if ((int)v8 == -1) {
                v22 = (char (*)[16])v16;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v9);
                *(unsigned __int128 *)v42 = *a2;
                *(char (*)[16])&a0[10] = *(unsigned __int128 *)v42;
                *(char (**)[16])&a0[2] = v20;
                a0[4] = v30;
                *(unsigned long *)&a0[5] = v32;
                *(unsigned char *)&a0[9] = v23;
                a0[7] = v26;
                a0[8] = v1;
                *(char (**)[16])&a0[0xe] = v19;
                *(char (**)[16])&a0[0x10] = v22;
                goto label_105eb0c10;
              }
              *(unsigned long *)&v42[8] = v55;
              *(unsigned long *)v42 = v54;
              v35 = v56;
              v36 = v57;
              v29 = CONCAT44(v49,v48);
              v43 = v52;
              v26 = (int)v8;
            }
            else {
              v13 = (char (*)[16])&v15;
              v58 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v16,0x109436771,&v13);
              *(unsigned long *)&v42[8] = v55;
              *(unsigned long *)v42 = v54;
              v35 = v56;
              v36 = v57;
              v29 = CONCAT44(v49,v48);
              v43 = v52;
              v26 = 2;
            }
            a2 = (char (*)[16])(unsigned long)v51;
            v17 = *(long *)*(unsigned long *)v6 + -1;
            *(long *)*(unsigned long *)v6 = v17;
            v27 = v26;
            v44 = v53;
            v30 = v47;
            v31 = ((int *)&v8)[1];
            v28 = v50;
            v21 = (char (*)[16])v16;
            goto label_105eb0f64;
          }
          v25 = v25 - 1 & v25;
          goto label_105eb0d38;
        }
        if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v34 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v34 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v34 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v34 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v34 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v34 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v34 >> 8) == '\xff'),-((char)v34 == '\xff')))))))),1) & 1)) {
          v17 += 8;
          v18 = v18 + v17 & v3;
          v34 = *(unsigned long *)(v2 + v18);
          v25 = CONCAT17(-((unsigned char)((unsigned long)v34 >> 0x38) == v23),CONCAT16(-((unsigned char)((unsigned long)v34 >> 0x30) == v23),CONCAT15(-((unsigned char)((unsigned long)v34 >> 0x28) == v23),CONCAT14(-((unsigned char)((unsigned long)v34 >> 0x20) == v23),CONCAT13(-((unsigned char)((unsigned long)v34 >> 0x18) == v23),CONCAT12(-((unsigned char)((unsigned long)v34 >> 0x10) == v23),CONCAT11(-((unsigned char)((unsigned long)v34 >> 8) == v23),-((unsigned char)v34 == v23)))))))) & 0x8080808080808080;
          goto label_105eb0d38;
        }
      }
      v8 = &v13;
      v16 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v19 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943713c,&v8);
      goto label_105eb0bf0;
    }
label_105eb0c34:
    v31 = v32;
    v27 = 10;
    v26 = 10;
    v17 = *(long *)*(unsigned long *)v6 + -1;
    *(long *)*(unsigned long *)v6 = v17;
  }
label_105eb0f64:
  if (!v17) {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v6);
    v26 = v27;
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v9);
  if (v9)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v9 << 5,8);
  *(unsigned short *)((long)a0 + 0x25) = v43;
  ((char *)a0)[0x27] = v44;
  *(unsigned long *)&a0[10] = *(unsigned long *)v42;
  *(unsigned long *)&a0[0xc] = *(unsigned long *)&v42[8];
  *a0 = v26;
  a0[1] = v31;
  *(char (**)[16])&a0[2] = v21;
  a0[4] = v30;
  *(unsigned long *)&a0[5] = v29;
  a0[7] = v28;
  a0[8] = (int)a2;
  *(char *)&a0[9] = (unsigned long)a2 >> 0x20;
  *(unsigned long *)&v5[8] = v36;
  *(unsigned long *)v5 = (unsigned long)v35;
  *(char (*)[16])&a0[0xe] = *(unsigned __int128 *)v5;
label_105eb0cb4:
  v17 = *(long *)*v12;
  *(long *)*v12 = v17 + -1;
  LORelease();
  if (v17 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v12);
    return;
  }
  return;
}
