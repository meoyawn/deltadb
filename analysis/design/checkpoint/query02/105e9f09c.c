// Generated c pseudocode; not original source.
// Address: 0x105e9f09c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend34finish_timeline_snapshot_evolutionB9_(long *a0,char *a1,long *a2,long *a3) // return-dupe x2
{
  char v1; // w21 | w8
  unsigned long v2; // tmp
  unsigned char *v3; // tmp
  unsigned char v4; // tmp
  char v5 [16]; // d0 | q0 | q1 | stack - 0x138 | stack - 0x140 | stack - 0xe8 | stack - 0xf0
  char v6 [16]; // q0 | q3 | stack - 0xd0 | x1:x0
  undefined8 v7; // q0 | stack - 0x138 | stack - 0xe8
  undefined8 v8; // d0 | d1 | stack - 0x130 | stack - 0xe0
  long v9; // stack - 0x108 | w8 | w9 | x23
  long *v10; // q0 | q1 | stack - 0x128 | stack - 0xd8 | x0 | x8 | x9
  unsigned long v11; // x0 | x10 | x22
  unsigned long *v12; // x0
  long *v13; // x0 | x23 | x24 | x26
  long *v14; // x0 | x24 | x26
  unsigned long v15; // x0 | x13 | x22 | x9
  unsigned int v16; // w8
  long v17; // d0 | stack - 0x100 | stack - 0x108 | tmp_ldxn | x1 | x11 | x22 | x23 | x25 | x8 | x9
  long *v18; // x8
  long *v19; // q0 | q1 | stack - 0x128 | stack - 0xd8 | x22 | x8
  long v20; // d0 | d1 | q0 | stack - 0x100 | stack - 0x150 | x10 | x9
  unsigned long v21; // x9
  unsigned long v22; // d0 | x10 | x12 | x9
  unsigned long v23; // x11 | x12
  char v24; // w21
  long *v25; // x23 | x24
  unsigned char v26; // b0 | d0 | h0 | s0 | w25
  char v27; // wzr
  undefined7 v28; // xzr
  char v29 [16]; // d0 | q0 | q2
  long v30; // d1 | x26
  long v31; // q1 | x24
  unsigned char v32; // b2
  unsigned char v33; // h2
  unsigned char v34; // s2
  unsigned char v35; // s2
  unsigned char v36; // d2
  unsigned char v37; // d2
  unsigned char v38; // d2
  unsigned char v39; // d2
  long v40; // d1 | d2 | q2 | stack - 0x120 | stack - 0xd0
  long v41; // d1 | stack - 0x100 | stack - 0x150 | x10 | x22
  long v42; // d0 | q1 | stack - 0x148 | stack - 0xf8
  long v43; // d0 | q0 | stack - 0x140 | stack - 0xf0
  char v44 [16]; // d0 | d1 | q0 | q1 | ram 0x106fe7200 | stack - 0x130 | stack - 0x138 | stack - 0xe0 | stack - 0xe8 | x8
  long v45; // d1 | d2 | stack - 0x120 | stack - 0xd0
  long v46; // q1 | q2 | stack - 0x118 | stack - 0xc8 | x11
  long v47; // stack - 0x110 | stack - 0xc0 | x8
  char v48 [16]; // q0 | stack - 0xb8
  char v49 [16]; // q1 | stack - 0xa8
  unsigned long v50; // stack - 0x98 | x8
  char v51 [16]; // d0 | q0 | stack - 0x90 | stack - 0xb8
  char v52 [16]; // d1 | q1 | stack - 0x80 | stack - 0xa8
  unsigned long v53; // stack - 0x70 | stack - 0x98 | x8
  
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v11 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],a2);
  v17 = 0;
  v4 = v11 >> 0x38;
  v26 = v4 >> 1;
  v20 = *(long *)&a1[8];
  v22 = *(unsigned long *)&a1[0x10];
  v30 = *a2;
  v31 = a2[1];
  v23 = v11 & v22;
  v3 = (unsigned char *)(v20 + v23);
  v32 = *v3;
  v33 = v3[1];
  v34 = v3[2];
  v35 = v3[3];
  v36 = v3[4];
  v37 = v3[5];
  v38 = v3[6];
  v39 = v3[7];
  v15 = CONCAT17(-(v39 == v26),CONCAT16(-(v38 == v26),CONCAT15(-(v37 == v26),CONCAT14(-(v36 == v26),CONCAT13(-(v35 == v26),CONCAT12(-(v34 == v26),CONCAT11(-(v33 == v26),-(v32 == v26)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v15) {
label_105e9f158:
      if (!(NEON_umaxv(CONCAT17(-(v39 == 0xff),CONCAT16(-(v38 == 0xff),CONCAT15(-(v37 == 0xff),CONCAT14(-(v36 == 0xff),CONCAT13(-(v35 == 0xff),CONCAT12(-(v34 == 0xff),CONCAT11(-(v33 == 0xff),-(v32 == 0xff)))))))),1) & 1)) goto label_105e9f168;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v9,&a1[0x88],a2);
      if ((int)v9 != -1) {
        a0[2] = v42;
        a0[3] = v43;
        a0[4] = *(unsigned long *)v44;
        a0[5] = *(unsigned long *)&v44[8];
        *(unsigned long *)&v6[8] = v45;
        *(unsigned long *)v6 = (unsigned long)v10;
        *(char (*)[16])&a0[6] = *(unsigned __int128 *)v6;
        a0[8] = v46;
        *(int *)a0 = (int)v9;
        ((unsigned int *)a0)[1] = ((unsigned int *)&v9)[1];
        a0[1] = v41;
        v1 = *a1;
        if (v1 == '\x01')
          *a1 = v27;
        goto label_105e9f1ec;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v9,&a1[0x88],v41);
      v40 = v45;
      v19 = v10;
      v20 = v41;
      v17 = v9;
      v7 = *(unsigned long *)v44;
      v8 = *(unsigned long *)&v44[8];
      if (!v9) {
        a0[4] = *(unsigned long *)&v44[8];
        a0[5] = (long)v10;
        a0[6] = v45;
        a0[7] = v46;
        a0[8] = v47;
        *(unsigned long *)&v5[8] = *(unsigned long *)v44;
        *(unsigned long *)v5 = v43;
        *a0 = v41;
        a0[1] = v42;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v5;
        if (*a1 == '\x01') {
          *a1 = v27;
          return;
        }
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0); // return-dupe
        return;
      }
      memcpy(&v51,&v48,0x10);
      memcpy(&v52,&v49,0x10);
      v53 = v50;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v12 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v12) {
        *v12 = 1;
        v12[1] = 1;
        v12[5] = v43;
        v12[6] = v7;
        v12[7] = v8;
        v12[8] = (unsigned long)v19;
        v12[2] = v17;
        v12[9] = v40;
        v12[10] = v46;
        v12[0xb] = v47;
        v12[3] = v20;
        v12[4] = v42;
        v12[0xc] = *(unsigned long *)v51;
        v12[0xd] = *(unsigned long *)&v51[8];
        v12[0xe] = *(unsigned long *)v52;
        v12[0xf] = *(unsigned long *)&v52[8];
        v12[0x10] = v53;
        v19 = *(long **)&a1[8];
        v15 = *(unsigned long *)&a1[0x10];
        v11 = v15 & v11;
        v17 = *(long *)((long)v19 + v11);
        v22 = CONCAT17(-(v17 < 0),CONCAT16(-((char)((unsigned long)v17 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v17 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v17 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v17 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v17 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v17 >> 8) < '\0'),-((char)v17 < '\0'))))))));
        if (!v22) {
          v17 = 8;
          do {
            v11 = v11 + v17 & v15;
            v20 = *(long *)((long)v19 + v11);
            v22 = CONCAT17(-(v20 < 0),CONCAT16(-((char)((unsigned long)v20 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v20 >> 8) < '\0'),-((char)v20 < '\0'))))))));
            v17 += 8;
          } while (!v22);
        }
        v22 = (v22 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v22 & 0x5555555555555555) << 1;
        v22 = (v22 & 0xcccccccccccccccc) >> 2 | (v22 & 0x3333333333333333) << 2;
        v22 = (v22 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v22 & 0xf0f0f0f0f0f0f0f) << 4;
        v22 = (v22 & 0xff00ff00ff00ff00) >> 8 | (v22 & 0xff00ff00ff00ff) << 8;
        v22 = (v22 & 0xffff0000ffff0000) >> 0x10 | (v22 & 0xffff0000ffff) << 0x10;
        v23 = v11 + ((unsigned long)LZCOUNT(v22 >> 0x20 | v22 << 0x20) >> 3) & v15;
        v22 = ((char *)v19)[v23];
        if ('\0' <= ((char *)v19)[v23]) {
label_105e9f5ac:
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
        ((unsigned char *)v19)[v23] = v4 >> 1;
        ((unsigned char *)v19)[(v23 - 8 & v15) + 8] = v4 >> 1;
        v19 = &v19[v23 * -3];
        v19[-3] = v30;
        v19[-2] = v31;
        v19[-1] = (long)v12;
        *(long *)v29 = *(long *)&a1[0x18] - (v22 & 1);
        *(long *)&v29[8] = *(long *)&a1[0x20] + 1;
        *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v29;
        goto label_105e9f308;
      }
      v12 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
      v19 = v18;
      v15 = v21;
      goto label_105e9f5ac;
    }
label_105e9f124:
    v2 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v19 = (long *)(v20 + (v23 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v22) * -0x18);
    if (v19[-2] == v31 && v19[-3] == v30) goto label_105e9f308;
    v15 = v15 - 1 & v15;
  }
label_105e9f168:
  v17 += 8;
  v23 = v23 + v17 & v22;
  v3 = (unsigned char *)(v20 + v23);
  v32 = *v3;
  v33 = v3[1];
  v34 = v3[2];
  v35 = v3[3];
  v36 = v3[4];
  v37 = v3[5];
  v38 = v3[6];
  v39 = v3[7];
  v15 = CONCAT17(-(v39 == v26),CONCAT16(-(v38 == v26),CONCAT15(-(v37 == v26),CONCAT14(-(v36 == v26),CONCAT13(-(v35 == v26),CONCAT12(-(v34 == v26),CONCAT11(-(v33 == v26),-(v32 == v26)))))))) & 0x8080808080808080;
  if (v15) goto label_105e9f124;
  goto label_105e9f158;
label_105e9f308:
  v19 = &v19[-1];
  v17 = *(long *)*v19;
  if (v17 == 1)
    *(long *)*v19 = CONCAT71(v28,v27);
  v25 = (long *)*v19;
  if (v17 != 1) { // branch-flip
    v13 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v25[2]);
    v17 = *v25;
    *v25 = v17 + -1;
    LORelease();
    if (v17 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v19);
    }
    *v19 = (long)v13;
label_105e9f364:
    v17 = v13[0xe];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
    if (!v10)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v20 = a3[1];
    *v10 = *a3;
    v10[1] = v20;
    a3 = (long *)0x1;
    v24 = '\x01';
    v9 = 1;
    memcpy(&v44,&dat_106fe7200,0x10);
    v45 = 0x10;
    v41 = v17;
    *(unsigned __int128 *)v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e33c1,0xbb,&v9,2);
    v17 = SUB168(*(unsigned __int128 *)v6,8);
    v15 = SUB168(*(unsigned __int128 *)v6,0);
    if ((unsigned long)*(unsigned long *)v44 <= 2) goto label_105e9f4a8;
    if ((*(unsigned long *)v44 == 3) || (*(unsigned long *)&v44[8] != -1)) {
      if (*(unsigned long *)&v44[8]) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,*(unsigned long *)&v44[8],1);
        v24 = '\x01';
      }
      goto label_105e9f4a8;
    }
  }
  else {
    if (v25[1] == 1) {
      *v25 = 1;
      v13 = v25;
      goto label_105e9f364;
    }
    *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v17 = SUB168(*(unsigned __int128 *)v6,8);
    v14 = SUB168(*(unsigned __int128 *)v6,0);
    v13 = v14;
    if (v17) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,v14);
    }
    if (v13) {
      *v13 = 1;
      v13[1] = 1;
      v17 = v25[2];
      v20 = v25[3];
      v30 = v25[4];
      v31 = v25[5];
      v40 = v25[7];
      *(unsigned __int128 *)v6 = *(char (*)[16])&v25[8];
      v13[6] = v25[6];
      v13[7] = v40;
      *(char (*)[16])&v13[8] = *(unsigned __int128 *)v6;
      v13[2] = v17;
      v13[3] = v20;
      v13[4] = v30;
      v13[5] = v31;
      *(unsigned __int128 *)v6 = *(char (*)[16])&v25[10];
      *(unsigned __int128 *)v5 = *(char (*)[16])&v25[0xc];
      *(unsigned __int128 *)v29 = *(char (*)[16])&v25[0xe];
      v13[0x10] = v25[0x10];
      *(char (*)[16])&v13[0xc] = *(unsigned __int128 *)v5;
      *(char (*)[16])&v13[0xe] = *(unsigned __int128 *)v29;
      *(char (*)[16])&v13[10] = *(unsigned __int128 *)v6;
      *v19 = (long)v13;
      if (v25 != (long *)0xffffffffffffffff) {
        v17 = v25[1];
        v25[1] = v17 + -1;
        LORelease();
        if (v17 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,0x88,8);
        }
      }
      goto label_105e9f364;
    }
    *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v14,v17);
    v17 = SUB168(*(unsigned __int128 *)v6,8);
    v15 = SUB168(*(unsigned __int128 *)v6,0);
  }
  v24 = (char)a3;
  v20 = *v10;
  *v10 = v20 + -1;
  if (!(v20 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
label_105e9f4a8:
  v16 = 10;
  if (!(v15 & 1))
    v16 = 0xffffffff;
  *(unsigned int *)a0 = v16;
  a0[1] = v17;
  v1 = *a1;
  if (v1 == v24)
    *a1 = v27;
label_105e9f1ec:
  if (v1 == '\x01')
    return;
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
  return;
}
