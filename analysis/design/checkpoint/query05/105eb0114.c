// Generated c pseudocode; not original source.
// Address: 0x105eb0114; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend45insert_history_checkpoint_satisfied_delta_idsB9_(long *a0,char *a1,long *a2,long *a3,long *a4,long a5) // return-dupe
{
  unsigned long v1; // d1 | stack - 0x130 | stack - 0xb0
  unsigned char *v2; // tmp
  unsigned char v3; // tmp
  char v4 [16]; // d0 | q0 | q1 | stack - 0x178 | stack - 0x180 | stack - 0xf0 | stack - 0xf8
  char v5 [16]; // q0 | stack - 0x108 | x26 | x8
  char v6 [16]; // q0 | q3 | stack - 0xd8 | x1:x0
  long v7; // d1 | d2 | stack - 0x160 | stack - 0xd8
  long v8; // stack - 0x150 | stack - 0xc8 | x8
  long v9; // q1 | stack - 0x128 | stack - 0xa8
  unsigned long v10; // stack - 0x110 | w8 | w9 | x24 | x8
  long *v11; // d0 | q1 | stack - 0x100 | stack - 0x188 | x8
  long *v12; // q0 | q1 | stack - 0x168 | stack - 0xe0 | x8
  long *v13; // d0 | stack - 0x140 | stack - 0xc0 | x8
  long *v14 [2]; // stack - 0x120 | stack - 0xa0 | x8
  long *v15 [4]; // stack - 0x80 | x8
  unsigned long v16; // x0 | x10 | x25
  unsigned long *v17; // x0
  long *v18; // d0 | stack - 0x140 | stack - 0xc0 | x0 | x24 | x26 | x28
  long *v19; // stack - 0x120 | stack - 0xa0 | x0 | x24 | x28 | x8
  long v20; // d0 | d1 | stack - 0x108 | stack - 0x190 | tmp_ldxn | x1 | x11 | x26 | x27 | x8 | x9
  long *v21; // x8
  long *v22; // q1 | stack - 0x100 | stack - 0x188 | x25 | x28 | x8
  unsigned long v23; // x9
  unsigned long v24; // stack - 0x110 | x13 | x24 | x9
  unsigned long v25; // d0 | q0 | stack - 0x178 | stack - 0xf0 | x10 | x12 | x9
  unsigned long v26; // q1 | q2 | stack - 0x158 | stack - 0xd0 | x11 | x12
  long v27; // q1 | stack - 0x88 | x23 | x26 | x9
  long v28; // d0 | q0 | stack - 0x180 | stack - 0xf8 | x10 | x25
  long *v29; // q0 | q1 | stack - 0x168 | stack - 0xe0 | x24 | x26
  unsigned char v30; // b0 | d0 | h0 | s0 | w27
  long v31; // d1 | stack - 0xc8 | x27 | x28
  char v32; // wzr
  undefined7 v33; // xzr
  char v34 [16]; // d0 | q0 | q2
  unsigned char v35; // b2
  unsigned char v36; // h2
  unsigned char v37; // s2
  unsigned char v38; // s2
  unsigned char v39; // d2
  unsigned char v40; // d2
  unsigned char v41; // d2
  unsigned char v42; // d2
  long v43; // d0 | d1 | q2 | stack - 0x170 | stack - 0xe8
  long v44; // d1 | stack - 0x108 | stack - 0x190 | x1 | x10 | x26 | x8 | x9
  long v45; // d0 | q0 | stack - 0x180 | stack - 0xf8
  unsigned long v46; // d1 | q0 | stack - 0x178 | stack - 0xf0 | x8
  long v47; // d0 | d1 | q1 | stack - 0x108 | stack - 0x170 | stack - 0xe8 | x1 | x26
  long v48; // d0 | d1 | d2 | stack - 0x160 | stack - 0xd8
  unsigned long v49; // q0 | q1 | q2 | stack - 0x158 | stack - 0xd0 | x11 | x8
  long v50; // stack - 0x150 | stack - 0xc8 | x1 | x27 | x8
  unsigned long v51; // q0 | stack - 0x138 | stack - 0xb8
  unsigned long v52; // d1 | stack - 0x130 | stack - 0xb0 | x8
  long v53; // q1 | stack - 0x108 | stack - 0x128 | stack - 0xa8 | x1 | x8
  unsigned long v54; // stack - 0x90 | x8
  long v55; // stack - 0x88 | x1 | x23
  
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v16 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],a2);
  v20 = 0;
  v3 = v16 >> 0x38;
  v30 = v3 >> 1;
  v28 = *(long *)&a1[8];
  v25 = *(unsigned long *)&a1[0x10];
  v31 = *a2;
  v27 = a2[1];
  v26 = v16 & v25;
  v2 = (unsigned char *)(v28 + v26);
  v35 = *v2;
  v36 = v2[1];
  v37 = v2[2];
  v38 = v2[3];
  v39 = v2[4];
  v40 = v2[5];
  v41 = v2[6];
  v42 = v2[7];
  v24 = CONCAT17(-(v42 == v30),CONCAT16(-(v41 == v30),CONCAT15(-(v40 == v30),CONCAT14(-(v39 == v30),CONCAT13(-(v38 == v30),CONCAT12(-(v37 == v30),CONCAT11(-(v36 == v30),-(v35 == v30)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v24) {
label_105eb01d4:
      if (!(NEON_umaxv(CONCAT17(-(v42 == 0xff),CONCAT16(-(v41 == 0xff),CONCAT15(-(v40 == 0xff),CONCAT14(-(v39 == 0xff),CONCAT13(-(v38 == 0xff),CONCAT12(-(v37 == 0xff),CONCAT11(-(v36 == 0xff),-(v35 == 0xff)))))))),1) & 1)) goto label_105eb01e4;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v10,&a1[0x88],a2);
      if ((int)v10 != -1) {
        a0[2] = (long)v11;
        a0[3] = v45;
        a0[4] = v46;
        a0[5] = v47;
        *(unsigned long *)&v6[8] = v48;
        *(unsigned long *)v6 = (unsigned long)v12;
        *(char (*)[16])&a0[6] = *(unsigned __int128 *)v6;
        a0[8] = v49;
        *(int *)a0 = v10;
        ((int *)a0)[1] = ((int *)&v10)[1];
        a0[1] = v44;
        goto label_105eb0878;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v10,&a1[0x88],v44);
      v9 = v53;
      v1 = v52;
      v18 = v13;
      v8 = v50;
      v26 = v49;
      v7 = v48;
      v29 = v12;
      v43 = v47;
      v25 = v46;
      v28 = v45;
      v22 = v11;
      v20 = v44;
      v24 = v10;
      if (!v10) {
        a0[4] = v47;
        a0[5] = (long)v12;
        a0[6] = v48;
        a0[7] = v49;
        a0[8] = v50;
        *(unsigned long *)&v4[8] = v46;
        *(unsigned long *)v4 = v45;
        *a0 = v44;
        a0[1] = (long)v11;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v4;
        goto label_105eb0878;
      }
      v19 = v14[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v17) {
        *v17 = 1;
        v17[1] = 1;
        v17[5] = v28;
        v17[6] = v25;
        v17[7] = v43;
        v17[8] = (unsigned long)v29;
        v17[2] = v24;
        v17[9] = v7;
        v17[10] = v26;
        v17[0xb] = v8;
        v17[3] = v20;
        v17[4] = (unsigned long)v22;
        v17[0xc] = (unsigned long)v18;
        v17[0xd] = v51;
        v17[0xe] = v1;
        v17[0xf] = v9;
        v17[0x10] = (unsigned long)v19;
        v22 = *(long **)&a1[8];
        v24 = *(unsigned long *)&a1[0x10];
        v16 = v24 & v16;
        v20 = *(long *)((long)v22 + v16);
        v25 = CONCAT17(-(v20 < 0),CONCAT16(-((char)((unsigned long)v20 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v20 >> 8) < '\0'),-((char)v20 < '\0'))))))));
        if (!v25) {
          v20 = 8;
          do {
            v16 = v16 + v20 & v24;
            v28 = *(long *)((long)v22 + v16);
            v25 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
            v20 += 8;
          } while (!v25);
        }
        v25 = (v25 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v25 & 0x5555555555555555) << 1;
        v25 = (v25 & 0xcccccccccccccccc) >> 2 | (v25 & 0x3333333333333333) << 2;
        v25 = (v25 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v25 & 0xf0f0f0f0f0f0f0f) << 4;
        v25 = (v25 & 0xff00ff00ff00ff00) >> 8 | (v25 & 0xff00ff00ff00ff) << 8;
        v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
        v26 = v16 + ((unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3) & v24;
        v25 = ((char *)v22)[v26];
        if ('\0' <= ((char *)v22)[v26]) {
label_105eb09c4:
          v20 = *v22;
          v25 = CONCAT17(-(v20 < 0),CONCAT16(-((char)((unsigned long)v20 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v20 >> 8) < '\0'),-((char)v20 < '\0'))))))));
          v25 = (v25 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v25 & 0x5555555555555555) << 1;
          v25 = (v25 & 0xcccccccccccccccc) >> 2 | (v25 & 0x3333333333333333) << 2;
          v25 = (v25 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v25 & 0xf0f0f0f0f0f0f0f) << 4;
          v25 = (v25 & 0xff00ff00ff00ff00) >> 8 | (v25 & 0xff00ff00ff00ff) << 8;
          v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
          v26 = (unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3;
          v25 = ((unsigned char *)v22)[v26];
        }
        ((unsigned char *)v22)[v26] = v3 >> 1;
        ((unsigned char *)v22)[(v26 - 8 & v24) + 8] = v3 >> 1;
        v22 = &v22[v26 * -3];
        v22[-3] = v31;
        v22[-2] = v27;
        v22[-1] = (long)v17;
        *(long *)v34 = *(long *)&a1[0x18] - (v25 & 1);
        *(long *)&v34[8] = *(long *)&a1[0x20] + 1;
        *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v34;
        goto label_105eb036c;
      }
      v17 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
      v22 = v21;
      v24 = v23;
      goto label_105eb09c4;
    }
label_105eb01a0:
    v1 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v22 = (long *)(v28 + (v26 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v25) * -0x18);
    if (v22[-2] == v27 && v22[-3] == v31) goto label_105eb036c;
    v24 = v24 - 1 & v24;
  }
label_105eb01e4:
  v20 += 8;
  v26 = v26 + v20 & v25;
  v2 = (unsigned char *)(v28 + v26);
  v35 = *v2;
  v36 = v2[1];
  v37 = v2[2];
  v38 = v2[3];
  v39 = v2[4];
  v40 = v2[5];
  v41 = v2[6];
  v42 = v2[7];
  v24 = CONCAT17(-(v42 == v30),CONCAT16(-(v41 == v30),CONCAT15(-(v40 == v30),CONCAT14(-(v39 == v30),CONCAT13(-(v38 == v30),CONCAT12(-(v37 == v30),CONCAT11(-(v36 == v30),-(v35 == v30)))))))) & 0x8080808080808080;
  if (v24) goto label_105eb01a0;
  goto label_105eb01d4;
label_105eb036c:
  v22 = &v22[-1];
  v20 = *(long *)*v22;
  if (v20 == 1)
    *(long *)*v22 = CONCAT71(v33,v32);
  v29 = (long *)*v22;
  if (v20 != 1) { // branch-flip
    v18 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v29[2]);
    v20 = *v29;
    *v29 = v20 + -1;
    LORelease();
    if (v20 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v22);
    }
    *v22 = (long)v18;
  }
  else if (v29[1] != 1) { // branch-flip
    *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v20 = SUB168(*(unsigned __int128 *)v6,8);
    v19 = SUB168(*(unsigned __int128 *)v6,0);
    v18 = v19;
    if (v20) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,v19);
    }
    if (!v18) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v19,v20);
label_105eb0738:
      *(int *)a0 = 10;
      a0[1] = (long)a3;
      if (3 <= v10) {
        if ((v10 != 3) && (v44 == -1)) {
          v20 = *v11;
          *v11 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
        }
        else if (v44)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v44,1);
      }
      if (3 <= v46) {
        if ((v46 != 3) && (v47 == -1)) {
          v20 = *v12;
          *v12 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v12);
        }
        else if (v47)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v47,1);
      }
      if (3 <= v49) {
        if ((v49 != 3) && (v50 == -1)) {
          v20 = *v13;
          *v13 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
        }
        else if (v50)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v50,1);
      }
      if (3 <= v52) {
        if ((v52 != 3) && (v53 == -1)) {
          v20 = *v14[0];
          *v14[0] = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
        }
        else if (v53)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v53,1);
      }
      if (3 <= v54) {
        if ((v54 != 3) && (v55 == -1)) {
          v20 = *v15[0];
          *v15[0] = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
        }
        else if (v55)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0],v55,1);
      }
      goto label_105eb0878;
    }
    *v18 = 1;
    v18[1] = 1;
    v20 = v29[2];
    v28 = v29[3];
    v31 = v29[4];
    v27 = v29[5];
    v43 = v29[7];
    *(unsigned __int128 *)v6 = *(char (*)[16])&v29[8];
    v18[6] = v29[6];
    v18[7] = v43;
    *(char (*)[16])&v18[8] = *(unsigned __int128 *)v6;
    v18[2] = v20;
    v18[3] = v28;
    v18[4] = v31;
    v18[5] = v27;
    *(unsigned __int128 *)v6 = *(char (*)[16])&v29[10];
    *(unsigned __int128 *)v4 = *(char (*)[16])&v29[0xc];
    *(unsigned __int128 *)v34 = *(char (*)[16])&v29[0xe];
    v18[0x10] = v29[0x10];
    *(char (*)[16])&v18[0xc] = *(unsigned __int128 *)v4;
    *(char (*)[16])&v18[0xe] = *(unsigned __int128 *)v34;
    *(char (*)[16])&v18[10] = *(unsigned __int128 *)v6;
    *v22 = (long)v18;
    if (v29 != (long *)0xffffffffffffffff) {
      v20 = v29[1];
      v29[1] = v20 + -1;
      LORelease();
      if (v20 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,0x88,8);
      }
    }
  }
  else {
    *v29 = 1;
    v18 = v29;
  }
  __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_actor_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v10,&v18[2],&a1[0x88],&a3[1]);
  v20 = v44;
  if ((int)v10 != -1) { // branch-flip
label_105eb03e8:
    a0[3] = v45;
    a0[4] = v46;
    a0[5] = v47;
    a0[6] = (long)v12;
    a0[7] = v48;
    a0[8] = v49;
    *(unsigned long *)&v5[8] = (unsigned long)v11;
    *(unsigned long *)v5 = v44;
    *(int *)a0 = v10;
    ((int *)a0)[1] = ((int *)&v10)[1];
    *(char (*)[16])&a0[1] = *(unsigned __int128 *)v5;
  }
  else {
    v28 = 0;
    if (a5) {
      v31 = *a3;
      v22 = &a4[a5 * 4];
      do {
        v27 = *a4;
        __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_actor_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v10,&v18[2],&a1[0x88],&a4[1]);
        if ((int)v10 != -1) goto label_105eb03e8;
        v10 = 1;
        v46 = 1;
        v47 = v20;
        v49 = 1;
        v52 = 1;
        v53 = v44;
        v54 = 1;
        v44 = v18[0xe];
        v50 = v31;
        v55 = v27;
        *(unsigned __int128 *)v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e38c1,0xc9,&v10,5);
        a3 = SUB168(*(unsigned __int128 *)v6,8);
        if (SUB168(*(unsigned __int128 *)v6,0) == 1) goto label_105eb0738;
        if (3 <= v10) {
          if ((v10 != 3) && (v44 == -1)) {
            v27 = *v11;
            *v11 = v27 + -1;
            if (!(v27 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
          }
          else if (v44)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v44,1);
        }
        if (3 <= v46) {
          if ((v46 != 3) && (v47 == -1)) {
            v27 = *v12;
            *v12 = v27 + -1;
            if (!(v27 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v12);
          }
          else if (v47)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v47,1);
        }
        if (3 <= v49) {
          if ((v49 != 3) && (v50 == -1)) {
            v27 = *v13;
            *v13 = v27 + -1;
            if (!(v27 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
          }
          else if (v50)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v50,1);
        }
        if (3 <= v52) {
          if ((v52 != 3) && (v53 == -1)) {
            v27 = *v14[0];
            *v14[0] = v27 + -1;
            if (!(v27 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
          }
          else if (v53)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v53,1);
        }
        if (3 <= v54) {
          if ((v54 != 3) && (v55 == -1)) {
            v27 = *v15[0];
            *v15[0] = v27 + -1;
            if (!(v27 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
          }
          else if (v55)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0],v55,1);
        }
        v28 += (long)a3;
        a4 = &a4[4];
      } while (a4 != v22);
    }
    a0[1] = v28;
    *(int *)a0 = -1;
  }
label_105eb0878:
  if (*a1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
    return;
  }
  *a1 = v32;
  return;
}
