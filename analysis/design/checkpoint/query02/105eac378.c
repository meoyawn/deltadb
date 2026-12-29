// Generated c pseudocode; not original source.
// Address: 0x105eac378; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend41record_timeline_snapshot_evolution_targetB9_(long *a0,char *a1,long *a2,long *a3,unsigned long a4) // return-dupe
{
  unsigned long v1; // d1 | stack - 0x110 | stack - 0x90
  unsigned char *v2; // tmp
  unsigned char v3; // tmp
  char v4 [16]; // d0 | q0 | q2 | stack - 0x158 | stack - 0x160 | stack - 0xd0 | stack - 0xd8
  char v5 [16]; // q0 | stack - 0xe8 | x24
  char v6 [16]; // q0 | stack - 0xe8 | x21
  char v7 [16]; // q0 | q3 | stack - 0xb8 | x1:x0
  long v8; // d2 | stack - 0x140 | stack - 0xb8
  long v9; // stack - 0x130 | stack - 0xa8 | x8
  long v10; // q1 | stack - 0x108 | stack - 0x88
  unsigned long v11; // stack - 0xf0 | w8 | w9 | x23 | x8
  long *v12; // d0 | q1 | stack - 0x168 | stack - 0xe0 | x1 | x8
  long *v13; // q0 | q1 | stack - 0x148 | stack - 0xc0 | x8
  long *v14; // d0 | stack - 0x120 | stack - 0xa0 | x8
  long *v15 [4]; // stack - 0x100 | stack - 0x80 | x8
  unsigned long v16; // x0 | x10 | x24
  unsigned long *v17; // x0
  long *v18; // d0 | stack - 0x120 | stack - 0xa0 | x0 | x23 | x25 | x27
  long *v19; // stack - 0x100 | stack - 0x80 | x0 | x23 | x27 | x8
  int v20; // stack - 0xf0 | w8
  long v21; // d0 | d1 | stack - 0x170 | stack - 0xe8 | tmp_ldxn | x1 | x11 | x24 | x26 | x8 | x9
  long *v22; // x8
  long *v23; // q1 | stack - 0x168 | stack - 0xe0 | x24 | x8
  unsigned long v24; // x9
  unsigned long v25; // stack - 0xf0 | x13 | x23 | x9
  unsigned long v26; // d0 | q0 | stack - 0x158 | stack - 0xd0 | x10 | x12 | x9
  unsigned long v27; // q2 | stack - 0x138 | stack - 0xb0 | x11 | x12
  long v28; // d0 | q0 | stack - 0x160 | stack - 0xa8 | stack - 0xd8 | x10 | x22
  long *v29; // q0 | q1 | stack - 0x148 | stack - 0xc0 | x23 | x25
  unsigned char v30; // b0 | d0 | h0 | s0 | w26
  char v31; // wzr
  undefined7 v32; // xzr
  char v33 [16]; // d0 | q0 | q1
  long v34; // d1 | x27
  long v35; // q1 | x25
  unsigned char v36; // b2
  unsigned char v37; // h2
  unsigned char v38; // s2
  unsigned char v39; // s2
  unsigned char v40; // d2
  unsigned char v41; // d2
  unsigned char v42; // d2
  unsigned char v43; // d2
  long v44; // d0 | d1 | q2 | stack - 0x150 | stack - 0xc8
  long v45; // d1 | stack - 0x170 | stack - 0xe8
  long *v46; // q1 | stack - 0x168 | stack - 0xe0
  long v47; // d0 | stack - 0x160 | stack - 0xd8
  unsigned long v48; // q0 | stack - 0x158 | stack - 0xd0
  long v49; // d0 | d1 | stack - 0x150 | stack - 0xc8
  long *v50; // q0 | q1 | stack - 0x148 | stack - 0xc0
  char v51 [16]; // d1 | d2 | q1 | q2 | stack - 0x138 | stack - 0x140 | stack - 0xb0 | stack - 0xb8
  long v52; // stack - 0x130 | stack - 0xa8 | x8
  long v53; // d1 | stack - 0x170 | stack - 0xe8 | x1 | x10 | x21 | x24 | x8
  long v54; // d0 | q0 | stack - 0x160 | stack - 0xd8 | x10
  unsigned long v55; // d1 | q0 | stack - 0x158 | stack - 0xd0 | x11 | x8
  long v56; // d0 | d1 | q1 | stack - 0x150 | stack - 0xc8 | stack - 0xe8 | x1 | x24
  long v57; // d0 | d2 | stack - 0x140 | stack - 0xb8
  unsigned long v58; // q0 | q2 | stack - 0x138 | stack - 0xb0 | x11 | x8
  long v59; // stack - 0x130 | stack - 0xa8 | x1 | x22 | x8
  unsigned long v60; // q0 | stack - 0x118 | stack - 0x98
  unsigned long v61; // d1 | stack - 0x110 | stack - 0x90 | x8
  long v62; // q1 | stack - 0x108 | stack - 0x88 | stack - 0xe8 | x1 | x21
  
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v16 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],a2);
  v21 = 0;
  v3 = v16 >> 0x38;
  v30 = v3 >> 1;
  v28 = *(long *)&a1[8];
  v26 = *(unsigned long *)&a1[0x10];
  v34 = *a2;
  v35 = a2[1];
  v27 = v16 & v26;
  v2 = (unsigned char *)(v28 + v27);
  v36 = *v2;
  v37 = v2[1];
  v38 = v2[2];
  v39 = v2[3];
  v40 = v2[4];
  v41 = v2[5];
  v42 = v2[6];
  v43 = v2[7];
  v25 = CONCAT17(-(v43 == v30),CONCAT16(-(v42 == v30),CONCAT15(-(v41 == v30),CONCAT14(-(v40 == v30),CONCAT13(-(v39 == v30),CONCAT12(-(v38 == v30),CONCAT11(-(v37 == v30),-(v36 == v30)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v25) {
label_105eac438:
      if (!(NEON_umaxv(CONCAT17(-(v43 == 0xff),CONCAT16(-(v42 == 0xff),CONCAT15(-(v41 == 0xff),CONCAT14(-(v40 == 0xff),CONCAT13(-(v39 == 0xff),CONCAT12(-(v38 == 0xff),CONCAT11(-(v37 == 0xff),-(v36 == 0xff)))))))),1) & 1)) goto label_105eac448;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v11,&a1[0x88],a2);
      if ((int)v11 != -1) {
        a0[2] = (long)v12;
        a0[3] = v54;
        a0[4] = v55;
        a0[5] = v56;
        *(unsigned long *)&v7[8] = v57;
        *(unsigned long *)v7 = (unsigned long)v13;
        *(char (*)[16])&a0[6] = *(unsigned __int128 *)v7;
        a0[8] = v58;
        *(int *)a0 = v11;
        ((int *)a0)[1] = ((int *)&v11)[1];
        a0[1] = v53;
        goto label_105eac9b8;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&a1[0x88],v53);
      v10 = v62;
      v1 = v61;
      v18 = v14;
      v9 = v59;
      v27 = v58;
      v8 = v57;
      v29 = v13;
      v44 = v56;
      v26 = v55;
      v28 = v54;
      v23 = v12;
      v21 = v53;
      v25 = v11;
      *(unsigned long *)&v51[8] = v58;
      *(unsigned long *)v51 = v57;
      v49 = v56;
      v50 = v13;
      v52 = v59;
      v45 = v53;
      v46 = v12;
      v47 = v54;
      v48 = v55;
      if (!v11) goto label_105eac7ec;
      v19 = v15[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v17) {
        *v17 = 1;
        v17[1] = 1;
        v17[5] = v28;
        v17[6] = v26;
        v17[7] = v44;
        v17[8] = (unsigned long)v29;
        v17[2] = v25;
        v17[9] = v8;
        v17[10] = v27;
        v17[0xb] = v9;
        v17[3] = v21;
        v17[4] = (unsigned long)v23;
        v17[0xc] = (unsigned long)v18;
        v17[0xd] = v60;
        v17[0xe] = v1;
        v17[0xf] = v10;
        v17[0x10] = (unsigned long)v19;
        v23 = *(long **)&a1[8];
        v25 = *(unsigned long *)&a1[0x10];
        v16 = v25 & v16;
        v21 = *(long *)((long)v23 + v16);
        v26 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
        if (!v26) {
          v21 = 8;
          do {
            v16 = v16 + v21 & v25;
            v28 = *(long *)((long)v23 + v16);
            v26 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
            v21 += 8;
          } while (!v26);
        }
        v26 = (v26 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v26 & 0x5555555555555555) << 1;
        v26 = (v26 & 0xcccccccccccccccc) >> 2 | (v26 & 0x3333333333333333) << 2;
        v26 = (v26 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v26 & 0xf0f0f0f0f0f0f0f) << 4;
        v26 = (v26 & 0xff00ff00ff00ff00) >> 8 | (v26 & 0xff00ff00ff00ff) << 8;
        v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
        v27 = v16 + ((unsigned long)LZCOUNT(v26 >> 0x20 | v26 << 0x20) >> 3) & v25;
        v26 = ((char *)v23)[v27];
        if ('\0' <= ((char *)v23)[v27]) {
label_105eacb70:
          v21 = *v23;
          v26 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
          v26 = (v26 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v26 & 0x5555555555555555) << 1;
          v26 = (v26 & 0xcccccccccccccccc) >> 2 | (v26 & 0x3333333333333333) << 2;
          v26 = (v26 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v26 & 0xf0f0f0f0f0f0f0f) << 4;
          v26 = (v26 & 0xff00ff00ff00ff00) >> 8 | (v26 & 0xff00ff00ff00ff) << 8;
          v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
          v27 = (unsigned long)LZCOUNT(v26 >> 0x20 | v26 << 0x20) >> 3;
          v26 = ((unsigned char *)v23)[v27];
        }
        ((unsigned char *)v23)[v27] = v3 >> 1;
        ((unsigned char *)v23)[(v27 - 8 & v25) + 8] = v3 >> 1;
        v23 = &v23[v27 * -3];
        v23[-3] = v34;
        v23[-2] = v35;
        v23[-1] = (long)v17;
        *(long *)v33 = *(long *)&a1[0x18] - (v26 & 1);
        *(long *)&v33[8] = *(long *)&a1[0x20] + 1;
        *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v33;
        goto label_105eac5cc;
      }
      v17 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
      v23 = v22;
      v25 = v24;
      goto label_105eacb70;
    }
label_105eac404:
    v1 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v23 = (long *)(v28 + (v27 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v26) * -0x18);
    if (v23[-2] == v35 && v23[-3] == v34) goto label_105eac5cc;
    v25 = v25 - 1 & v25;
  }
label_105eac448:
  v21 += 8;
  v27 = v27 + v21 & v26;
  v2 = (unsigned char *)(v28 + v27);
  v36 = *v2;
  v37 = v2[1];
  v38 = v2[2];
  v39 = v2[3];
  v40 = v2[4];
  v41 = v2[5];
  v42 = v2[6];
  v43 = v2[7];
  v25 = CONCAT17(-(v43 == v30),CONCAT16(-(v42 == v30),CONCAT15(-(v41 == v30),CONCAT14(-(v40 == v30),CONCAT13(-(v39 == v30),CONCAT12(-(v38 == v30),CONCAT11(-(v37 == v30),-(v36 == v30)))))))) & 0x8080808080808080;
  if (v25) goto label_105eac404;
  goto label_105eac438;
label_105eac5cc:
  v23 = &v23[-1];
  v21 = *(long *)*v23;
  if (v21 == 1)
    *(long *)*v23 = CONCAT71(v32,v31);
  v29 = (long *)*v23;
  if (v21 != 1) { // branch-flip
    v18 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v29[2]);
    v21 = *v29;
    *v29 = v21 + -1;
    LORelease();
    if (v21 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v23);
    }
    *v23 = (long)v18;
  }
  else if (v29[1] != 1) { // branch-flip
    *(unsigned __int128 *)v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v21 = SUB168(*(unsigned __int128 *)v7,8);
    v19 = SUB168(*(unsigned __int128 *)v7,0);
    v18 = v19;
    if (v21) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,v19);
    }
    if (!v18) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v19,v21);
label_105eac7ec:
      a0[4] = v49;
      a0[5] = (long)v50;
      a0[6] = *(unsigned long *)v51;
      a0[7] = *(unsigned long *)&v51[8];
      a0[8] = v52;
      *(unsigned long *)&v4[8] = v48;
      *(unsigned long *)v4 = v47;
      *a0 = v45;
      a0[1] = (long)v46;
      *(char (*)[16])&a0[2] = *(unsigned __int128 *)v4;
      goto label_105eac9b8;
    }
    *v18 = 1;
    v18[1] = 1;
    v21 = v29[2];
    v28 = v29[3];
    v34 = v29[4];
    v35 = v29[5];
    v44 = v29[7];
    *(unsigned __int128 *)v7 = *(char (*)[16])&v29[8];
    v18[6] = v29[6];
    v18[7] = v44;
    *(char (*)[16])&v18[8] = *(unsigned __int128 *)v7;
    v18[2] = v21;
    v18[3] = v28;
    v18[4] = v34;
    v18[5] = v35;
    *(unsigned __int128 *)v7 = *(char (*)[16])&v29[10];
    *(unsigned __int128 *)v33 = *(char (*)[16])&v29[0xc];
    *(unsigned __int128 *)v4 = *(char (*)[16])&v29[0xe];
    v18[0x10] = v29[0x10];
    *(char (*)[16])&v18[0xc] = *(unsigned __int128 *)v33;
    *(char (*)[16])&v18[0xe] = *(unsigned __int128 *)v4;
    *(char (*)[16])&v18[10] = *(unsigned __int128 *)v7;
    *v23 = (long)v18;
    if (v29 != (long *)0xffffffffffffffff) {
      v21 = v29[1];
      v29[1] = v21 + -1;
      LORelease();
      if (v21 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,0x88,8);
      }
    }
  }
  else {
    *v29 = 1;
    v18 = v29;
  }
  __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_actor_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&v18[2],&a1[0x88],&a3[1]);
  v21 = v53;
  if ((int)v11 != -1) { // branch-flip
    a0[3] = v54;
    a0[4] = v55;
    a0[5] = v56;
    a0[6] = (long)v13;
    a0[7] = v57;
    a0[8] = v58;
    *(unsigned long *)&v5[8] = (unsigned long)v12;
    *(unsigned long *)v5 = v53;
    *(int *)a0 = v11;
    ((int *)a0)[1] = ((int *)&v11)[1];
    *(char (*)[16])&a0[1] = *(unsigned __int128 *)v5;
  }
  else {
    v28 = *a3;
    __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning22intern_history_versionNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v11,&v18[2],&a1[0x88],a4);
    if ((int)v11 != -1) { // branch-flip
      a0[5] = v56;
      a0[6] = (long)v13;
      a0[7] = v57;
      a0[8] = v58;
      *(unsigned long *)&v6[8] = (unsigned long)v12;
      *(unsigned long *)v6 = v53;
      *(char (*)[16])&a0[1] = *(unsigned __int128 *)v6;
      a0[3] = v54;
      a0[4] = v55;
      ((int *)a0)[1] = ((int *)&v11)[1];
      v20 = v11;
    }
    else {
      if (v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v12,1);
      v11 = 1;
      v55 = 1;
      v56 = v21;
      v58 = 1;
      v61 = 1;
      v62 = v53;
      v53 = v18[0xe];
      v59 = v28;
      *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e36d6,0x158,&v11,4);
      if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
        *(int *)a0 = 10;
        a0[1] = SUB168(*(unsigned __int128 *)v7,8);
        if (3 <= v11) {
          if ((v11 != 3) && (v53 == -1)) {
            v21 = *v12;
            *v12 = v21 + -1;
            if (!(v21 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v12);
          }
          else if (v53)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v53,1);
        }
        if (3 <= v55) {
          if ((v55 != 3) && (v56 == -1)) {
            v21 = *v13;
            *v13 = v21 + -1;
            if (!(v21 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
          }
          else if (v56)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v56,1);
        }
        if (3 <= v58) {
          if ((v58 != 3) && (v59 == -1)) {
            v21 = *v14;
            *v14 = v21 + -1;
            if (!(v21 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v14);
          }
          else if (v59)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v59,1);
        }
        if (3 <= v61) {
          if ((v61 != 3) && (v62 == -1)) {
            v21 = *v15[0];
            *v15[0] = v21 + -1;
            if (!(v21 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
          }
          else if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0],v62,1);
        }
        goto label_105eac9b8;
      }
      if (3 <= v11) {
        if ((v11 != 3) && (v53 == -1)) {
          v21 = *v12;
          *v12 = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v12);
        }
        else if (v53)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v53,1);
      }
      if (3 <= v55) {
        if ((v55 != 3) && (v56 == -1)) {
          v21 = *v13;
          *v13 = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
        }
        else if (v56)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v56,1);
      }
      if (3 <= v58) {
        if ((v58 != 3) && (v59 == -1)) {
          v21 = *v14;
          *v14 = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v14);
        }
        else if (v59)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v59,1);
      }
      if (3 <= v61) {
        if ((v61 != 3) && (v62 == -1)) {
          v21 = *v15[0];
          *v15[0] = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
        }
        else if (v62)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0],v62,1);
      }
      v20 = -1;
    }
    *(int *)a0 = v20;
  }
label_105eac9b8:
  if (*a1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
    return;
  }
  *a1 = v31;
  return;
}
