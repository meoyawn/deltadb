// Generated c pseudocode; not original source.
// Address: 0x105eb3644; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend50record_history_checkpoint_builder_timeline_updatesB9_(long *a0,char *a1,long *a2,long a3,long *a4,long a5) // return-dupe x2
{
  unsigned long v1; // tmp
  unsigned char *v2; // tmp
  unsigned char v3; // tmp
  char v4 [16]; // d0 | q0 | q2 | stack - 0x158 | stack - 0x160 | stack - 0xd0 | stack - 0xd8
  char v5 [16]; // q0
  char v6 [16]; // q0 | q3 | stack - 0xb8 | x1:x0
  long v7; // d1 | stack - 0x170
  unsigned long v8; // sp | stack - 0xf0 | w8 | w9 | x24 | x8
  long *v9; // d0 | q1 | stack - 0xe0 | x8
  long *v10; // q0 | q1 | stack - 0xc0 | x8
  long *v11; // stack - 0xa0 | x8
  long *v12 [4]; // stack - 0x80 | x8
  unsigned long v13; // x0 | x10 | x25
  unsigned long *v14; // x0
  long *v15; // x0 | x24 | x26 | x28
  long *v16; // x0 | x24 | x28
  long v17; // d0 | stack - 0xa8 | tmp_ldxn | x0 | x1 | x11 | x27 | x8 | x9
  long *v18; // x8
  long *v19; // x25 | x26 | x8
  unsigned long v20; // x9
  unsigned long v21; // x13 | x9
  unsigned long v22; // d0 | x10 | x12 | x9
  unsigned long v23; // x11 | x12
  long *v24; // x24 | x26
  unsigned char v25; // b0 | d0 | h0 | s0 | w27
  char v26; // wzr
  undefined7 v27; // xzr
  char v28 [16]; // d0 | q0 | q1
  long v29; // d0 | q0 | x10
  long v30; // d1 | x28
  long v31; // q1 | x26
  unsigned char v32; // b2
  unsigned char v33; // h2
  unsigned char v34; // s2
  unsigned char v35; // s2
  unsigned char v36; // d2
  unsigned char v37; // d2
  unsigned char v38; // d2
  unsigned char v39; // d2
  long v40; // q2
  long *v41; // q1 | stack - 0x168 | stack - 0xe0
  long v42; // d0 | stack - 0x160 | stack - 0xd8
  unsigned long v43; // q0 | stack - 0x158 | stack - 0xd0
  long v44; // d0 | d1 | stack - 0x150 | stack - 0xc8
  long *v45; // q0 | q1 | stack - 0x148 | stack - 0xc0
  char v46 [16]; // d1 | d2 | q1 | q2 | stack - 0x140 | stack - 0xb0 | stack - 0xb8
  long v47; // stack - 0x130 | stack - 0xa8 | x8
  long *v48; // d0 | stack - 0x120 | stack - 0xa0
  unsigned long v49; // q0 | stack - 0x118 | stack - 0x98
  unsigned long v50; // d1 | stack - 0x110 | stack - 0x90
  long v51; // q1 | stack - 0x108 | stack - 0x88
  long *v52; // stack - 0x100 | stack - 0x80 | x8
  void *v53; // d1 | stack - 0xe8 | x1 | x10 | x8
  long v54; // d0 | q0 | stack - 0xd8
  unsigned long v55; // d1 | q0 | stack - 0xd0 | x8
  long v56; // d0 | d1 | q1 | stack - 0xc8 | x1
  long v57; // d0 | stack - 0xb8
  unsigned long v58; // q0 | stack - 0xb0 | x11 | x8
  long v59; // stack - 0xa8 | x1 | x27 | x8
  unsigned long v60; // stack - 0x98
  unsigned long v61; // stack - 0x90 | x8
  long v62; // stack - 0x88 | x1 | x2 | x22
  
  v7 = 0x1091e3662;
  v41 = (long *)0x35;
  if (a3 <= -1) {
    v53 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v8 = &v7;
    v17 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v8);
    *(int *)a0 = 10;
    a0[1] = v17;
    return;
  }
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],a2);
  v17 = 0;
  v3 = v13 >> 0x38;
  v25 = v3 >> 1;
  v29 = *(long *)&a1[8];
  v22 = *(unsigned long *)&a1[0x10];
  v30 = *a2;
  v31 = a2[1];
  v23 = v13 & v22;
  v2 = (unsigned char *)(v29 + v23);
  v32 = *v2;
  v33 = v2[1];
  v34 = v2[2];
  v35 = v2[3];
  v36 = v2[4];
  v37 = v2[5];
  v38 = v2[6];
  v39 = v2[7];
  v21 = CONCAT17(-(v39 == v25),CONCAT16(-(v38 == v25),CONCAT15(-(v37 == v25),CONCAT14(-(v36 == v25),CONCAT13(-(v35 == v25),CONCAT12(-(v34 == v25),CONCAT11(-(v33 == v25),-(v32 == v25)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v21) {
label_105eb3718:
      if (!(NEON_umaxv(CONCAT17(-(v39 == 0xff),CONCAT16(-(v38 == 0xff),CONCAT15(-(v37 == 0xff),CONCAT14(-(v36 == 0xff),CONCAT13(-(v35 == 0xff),CONCAT12(-(v34 == 0xff),CONCAT11(-(v33 == 0xff),-(v32 == 0xff)))))))),1) & 1)) goto label_105eb3728;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v8,&a1[0x88],a2);
      if ((int)v8 != -1) {
        a0[2] = (long)v9;
        a0[3] = v54;
        a0[4] = v55;
        a0[5] = v56;
        *(unsigned long *)&v6[8] = v57;
        *(unsigned long *)v6 = (unsigned long)v10;
        *(char (*)[16])&a0[6] = *(unsigned __int128 *)v6;
        a0[8] = v58;
        *(int *)a0 = v8;
        ((int *)a0)[1] = ((int *)&v8)[1];
        a0[1] = (long)v53;
        goto label_105eb3d10;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v8,&a1[0x88],v53);
      v21 = v8;
      *(unsigned long *)&v46[8] = v58;
      *(unsigned long *)v46 = v57;
      v44 = v56;
      v45 = v10;
      v47 = v59;
      v7 = (long)v53;
      v41 = v9;
      v42 = v54;
      v43 = v55;
      if (!v8) goto label_105eb3c30;
      v48 = v11;
      v49 = v60;
      v50 = v61;
      v51 = v62;
      v52 = v12[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (!v14) {
        v14 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
        v19 = v18;
        v21 = v20;
        goto label_105eb3e68;
      }
      *v14 = 1;
      v14[1] = 1;
      v14[5] = v42;
      v14[6] = v43;
      v14[7] = v44;
      v14[8] = (unsigned long)v45;
      v14[2] = v21;
      v14[9] = *(unsigned long *)v46;
      v14[10] = *(unsigned long *)&v46[8];
      v14[0xb] = v47;
      v14[3] = v7;
      v14[4] = (unsigned long)v41;
      v14[0xc] = (unsigned long)v48;
      v14[0xd] = v49;
      v14[0xe] = v50;
      v14[0xf] = v51;
      v14[0x10] = (unsigned long)v52;
      v19 = *(long **)&a1[8];
      v21 = *(unsigned long *)&a1[0x10];
      v13 = v21 & v13;
      v17 = *(long *)((long)v19 + v13);
      v22 = CONCAT17(-(v17 < 0),CONCAT16(-((char)((unsigned long)v17 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v17 >> 8) < '\0'),-((char)v17 < '\0'))))))));
      if (!v22) {
        v17 = 8;
        do {
          v13 = v13 + v17 & v21;
          v29 = *(long *)((long)v19 + v13);
          v22 = CONCAT17(-(v29 < 0),CONCAT16(-((char)((unsigned long)v29 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v29 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v29 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v29 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v29 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v29 >> 8) < '\0'),-((char)v29 < '\0'))))))));
          v17 += 8;
        } while (!v22);
      }
      v22 = (v22 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v22 & 0x5555555555555555) << 1;
      v22 = (v22 & 0xcccccccccccccccc) >> 2 | (v22 & 0x3333333333333333) << 2;
      v22 = (v22 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v22 & 0xf0f0f0f0f0f0f0f) << 4;
      v22 = (v22 & 0xff00ff00ff00ff00) >> 8 | (v22 & 0xff00ff00ff00ff) << 8;
      v22 = (v22 & 0xffff0000ffff0000) >> 0x10 | (v22 & 0xffff0000ffff) << 0x10;
      v23 = v13 + ((unsigned long)LZCOUNT(v22 >> 0x20 | v22 << 0x20) >> 3) & v21;
      v22 = ((char *)v19)[v23];
      if ('\0' <= ((char *)v19)[v23]) {
label_105eb3e68:
        v17 = *v19;
        v22 = CONCAT17(-(v17 < 0),CONCAT16(-((char)((unsigned long)v17 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v17 >> 8) < '\0'),-((char)v17 < '\0'))))))));
        v22 = (v22 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v22 & 0x5555555555555555) << 1;
        v22 = (v22 & 0xcccccccccccccccc) >> 2 | (v22 & 0x3333333333333333) << 2;
        v22 = (v22 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v22 & 0xf0f0f0f0f0f0f0f) << 4;
        v22 = (v22 & 0xff00ff00ff00ff00) >> 8 | (v22 & 0xff00ff00ff00ff) << 8;
        v22 = (v22 & 0xffff0000ffff0000) >> 0x10 | (v22 & 0xffff0000ffff) << 0x10;
        v23 = (unsigned long)LZCOUNT(v22 >> 0x20 | v22 << 0x20) >> 3;
        v22 = ((unsigned char *)v19)[v23];
      }
      ((unsigned char *)v19)[v23] = v3 >> 1;
      ((unsigned char *)v19)[(v23 - 8 & v21) + 8] = v3 >> 1;
      v19 = &v19[v23 * -3];
      v19[-3] = v30;
      v19[-2] = v31;
      v19[-1] = (long)v14;
      *(long *)v28 = *(long *)&a1[0x18] - (v22 & 1);
      *(long *)&v28[8] = *(long *)&a1[0x20] + 1;
      *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v28;
      goto label_105eb38b0;
    }
label_105eb36e4:
    v1 = (v21 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v21 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v19 = (long *)(v29 + (v23 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v22) * -0x18);
    if (v19[-2] == v31 && v19[-3] == v30) goto label_105eb38b0;
    v21 = v21 - 1 & v21;
  }
label_105eb3728:
  v17 += 8;
  v23 = v23 + v17 & v22;
  v2 = (unsigned char *)(v29 + v23);
  v32 = *v2;
  v33 = v2[1];
  v34 = v2[2];
  v35 = v2[3];
  v36 = v2[4];
  v37 = v2[5];
  v38 = v2[6];
  v39 = v2[7];
  v21 = CONCAT17(-(v39 == v25),CONCAT16(-(v38 == v25),CONCAT15(-(v37 == v25),CONCAT14(-(v36 == v25),CONCAT13(-(v35 == v25),CONCAT12(-(v34 == v25),CONCAT11(-(v33 == v25),-(v32 == v25)))))))) & 0x8080808080808080;
  if (v21) goto label_105eb36e4;
  goto label_105eb3718;
label_105eb38b0:
  v19 = &v19[-1];
  v17 = *(long *)*v19;
  if (v17 == 1)
    *(long *)*v19 = CONCAT71(v27,v26);
  v24 = (long *)*v19;
  if (v17 != 1) { // branch-flip
    v15 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v24[2]);
    v17 = *v24;
    *v24 = v17 + -1;
    LORelease();
    if (v17 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v19);
    }
    *v19 = (long)v15;
  }
  else if (v24[1] != 1) { // branch-flip
    *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v17 = SUB168(*(unsigned __int128 *)v6,8);
    v16 = SUB168(*(unsigned __int128 *)v6,0);
    v15 = v16;
    if (v17) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,v16);
    }
    if (!v15) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v16,v17);
label_105eb3c30:
      a0[4] = v44;
      a0[5] = (long)v45;
      a0[6] = *(unsigned long *)v46;
      a0[7] = *(unsigned long *)&v46[8];
      a0[8] = v47;
      *(unsigned long *)&v4[8] = v43;
      *(unsigned long *)v4 = v42;
      *a0 = v7;
      a0[1] = (long)v41;
      *(char (*)[16])&a0[2] = *(unsigned __int128 *)v4;
      goto label_105eb3d10;
    }
    *v15 = 1;
    v15[1] = 1;
    v17 = v24[2];
    v29 = v24[3];
    v30 = v24[4];
    v31 = v24[5];
    v40 = v24[7];
    *(unsigned __int128 *)v6 = *(char (*)[16])&v24[8];
    v15[6] = v24[6];
    v15[7] = v40;
    *(char (*)[16])&v15[8] = *(unsigned __int128 *)v6;
    v15[2] = v17;
    v15[3] = v29;
    v15[4] = v30;
    v15[5] = v31;
    *(unsigned __int128 *)v6 = *(char (*)[16])&v24[10];
    *(unsigned __int128 *)v28 = *(char (*)[16])&v24[0xc];
    *(unsigned __int128 *)v4 = *(char (*)[16])&v24[0xe];
    v15[0x10] = v24[0x10];
    *(char (*)[16])&v15[0xc] = *(unsigned __int128 *)v28;
    *(char (*)[16])&v15[0xe] = *(unsigned __int128 *)v4;
    *(char (*)[16])&v15[10] = *(unsigned __int128 *)v6;
    *v19 = (long)v15;
    if (v24 != (long *)0xffffffffffffffff) {
      v17 = v24[1];
      v24[1] = v17 + -1;
      LORelease();
      if (v17 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,0x88,8);
      }
    }
  }
  else {
    *v24 = 1;
    v15 = v24;
  }
  if (a5) {
    v19 = &a4[a5 * 4];
    do {
      v17 = *a4;
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_actor_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v8,&v15[2],&a1[0x88],&a4[1]);
      if ((int)v8 != -1) {
        a0[3] = v54;
        a0[4] = v55;
        a0[5] = v56;
        a0[6] = (long)v10;
        a0[7] = v57;
        a0[8] = v58;
        *(unsigned long *)&v5[8] = (unsigned long)v9;
        *(unsigned long *)v5 = (unsigned long)v53;
        *(int *)a0 = v8;
        ((int *)a0)[1] = ((int *)&v8)[1];
        *(char (*)[16])&a0[1] = *(unsigned __int128 *)v5;
        goto label_105eb3d10;
      }
      v8 = (long *)0x1;
      v55 = 1;
      v56 = (long)v53;
      v58 = 1;
      v61 = 1;
      v53 = (void *)v15[0xe];
      v59 = v17;
      v62 = a3;
      *(unsigned __int128 *)v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e3a0c,0x1d4,&v8,4);
      v17 = SUB168(*(unsigned __int128 *)v6,8);
      if (SUB168(*(unsigned __int128 *)v6,0) & 1) {
label_105eb3b28:
        *(int *)a0 = 10;
        a0[1] = v17;
        if (3 <= v8) {
          if ((v8 != (long *)0x3) && (v53 == (void *)0xffffffffffffffff)) {
            v17 = *v9;
            *v9 = v17 + -1;
            if (!(v17 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
          }
          else if (v53)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v53,1);
        }
        if (3 <= v55) {
          if ((v55 != 3) && (v56 == -1)) {
            v17 = *v10;
            *v10 = v17 + -1;
            if (!(v17 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
          }
          else if (v56)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v56,1);
        }
        if (3 <= v58) {
          if ((v58 != 3) && (v59 == -1)) {
            v17 = *v11;
            *v11 = v17 + -1;
            if (!(v17 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
          }
          else if (v59)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v59,1);
        }
        if (3 <= v61) {
          if ((v61 != 3) && (v62 == -1)) {
            v17 = *v12[0];
            *v12[0] = v17 + -1;
            if (!(v17 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
          }
          else if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v62,1);
        }
        goto label_105eb3d10;
      }
      *(unsigned __int128 *)v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e3be0,0x1ce,&v8,4);
      v17 = SUB168(*(unsigned __int128 *)v6,8);
      if (SUB168(*(unsigned __int128 *)v6,0) & 1) goto label_105eb3b28;
      if (3 <= v8) {
        if ((v8 != (long *)0x3) && (v53 == (void *)0xffffffffffffffff)) {
          v17 = *v9;
          *v9 = v17 + -1;
          if (!(v17 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
        }
        else if (v53)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v53,1);
      }
      if (3 <= v55) {
        if ((v55 != 3) && (v56 == -1)) {
          v17 = *v10;
          *v10 = v17 + -1;
          if (!(v17 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
        }
        else if (v56)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v56,1);
      }
      if (3 <= v58) {
        if ((v58 != 3) && (v59 == -1)) {
          v17 = *v11;
          *v11 = v17 + -1;
          if (!(v17 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
        }
        else if (v59)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v59,1);
      }
      if (3 <= v61) {
        if ((v61 != 3) && (v62 == -1)) {
          v17 = *v12[0];
          *v12[0] = v17 + -1;
          if (!(v17 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
        }
        else if (v62)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v62,1);
      }
      a4 = &a4[4];
    } while (a4 != v19);
  }
  *(int *)a0 = -1;
label_105eb3d10:
  if (*a1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
    return;
  }
  *a1 = v26;
  return;
}
