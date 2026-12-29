// Generated c pseudocode; not original source.
// Address: 0x105e9dc64; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend34append_history_timeline_checkpointB9_(int *a0,char *a1,long *a2,long *a3,long a4) // return-dupe
{
  unsigned long v1; // tmp
  unsigned char *v2; // tmp
  unsigned char v3; // tmp
  char v4 [16]; // d0 | q0 | q2 | stack - 0x178 | stack - 0x180 | stack - 0xf0 | stack - 0xf8
  char v5 [16]; // q0 | stack - 0x100 | stack - 0x128 | stack - 0x12c | stack - 0x130 | stack - 0x134 | stack - 0xfc
  char v6 [16]; // q0 | stack - 0x100 | stack - 0x104 | stack - 0x108 | stack - 0xfc
  char v7 [8]; // q0 | stack - 0x100 | stack - 0x104 | stack - 0x108 | stack - 0x130 | stack - 0x134 | stack - 0x138 | stack - 0x13c | stack - 0x88 | stack - 0xfc | x1
  char v8 [16]; // q0 | q3 | stack - 0xd8 | x1:x0
  unsigned long v9; // d0 | stack - 0x180 | stack - 0xf8
  unsigned long v10; // d2 | stack - 0x160 | stack - 0xd8
  long v11; // q1 | stack - 0xa8
  int v12; // stack - 0x110 | w8
  unsigned int v13; // stack - 0x100 | stack - 0x134
  long *v14; // d0 | q0 | q1 | stack - 0x168 | stack - 0xe0 | x8
  long *v15; // d0 | stack - 0xc0 | x8
  long *v16 [2]; // stack - 0x120 | stack - 0xa0 | x8
  long *v17; // stack - 0x80 | x8
  unsigned long v18; // x0 | x10 | x23
  unsigned long *v19; // x0
  long *v20; // stack - 0x120 | stack - 0xa0 | x0 | x24 | x25 | x27 | x8
  long *v21; // x0 | x24 | x27
  int v22; // stack - 0x110 | w8
  long v23; // d0 | stack - 0xe8 | tmp_ldxn | x1 | x11 | x23 | x24 | x26 | x8 | x9
  long *v24; // x8
  long *v25; // q0 | q1 | stack - 0x168 | stack - 0xe0 | x23 | x8
  unsigned long v26; // x9
  unsigned long v27; // q0 | stack - 0x178 | stack - 0xf0 | x13 | x9
  unsigned long v28; // d0 | q2 | stack - 0x158 | stack - 0xd0 | x10 | x12 | x9
  unsigned long v29; // d1 | stack - 0xb0 | x11 | x12
  long *v30; // d0 | stack - 0xc0 | x24 | x25
  long v31; // d0 | d1 | q0 | stack - 0x170 | stack - 0xc8 | stack - 0xe8 | x10 | x25
  unsigned char v32; // b0 | d0 | h0 | s0 | w26
  char v33; // wzr
  undefined7 v34; // xzr
  char v35 [16]; // d0 | q0 | q1
  long v36; // d1 | x27
  long v37; // q1 | x25
  unsigned char v38; // b2
  unsigned char v39; // h2
  unsigned char v40; // s2
  unsigned char v41; // s2
  unsigned char v42; // d2
  unsigned char v43; // d2
  unsigned char v44; // d2
  unsigned char v45; // d2
  long v46; // q2 | stack - 0x150 | stack - 0xc8 | x8
  unsigned long v47; // d1 | stack - 0x190
  unsigned long v48; // q1 | stack - 0x188
  unsigned long v49; // d0 | stack - 0x180 | stack - 0xf8
  unsigned long v50; // q0 | stack - 0x178 | stack - 0xf0
  unsigned long v51; // d0 | d1 | stack - 0x170 | stack - 0xe8
  long *v52; // q0 | q1 | stack - 0x168 | stack - 0xe0
  char v53 [16]; // d1 | d2 | q1 | q2 | stack - 0x158 | stack - 0x160 | stack - 0xd0 | stack - 0xd8
  long v54; // stack - 0x150 | stack - 0xc8 | x8
  unsigned int v55; // stack - 0x12c
  unsigned int v56; // stack - 0x128
  int v57; // stack - 0x10c | stack - 0x140 | w9
  unsigned int v58; // stack - 0x108 | stack - 0x13c
  unsigned int v59; // stack - 0x104 | stack - 0x138
  unsigned int v60; // stack - 0x130 | stack - 0xfc
  unsigned long v61; // d0 | q0 | stack - 0x12c | stack - 0x180 | stack - 0xf8 | x8
  unsigned long v62; // d1 | q0 | stack - 0x178 | stack - 0xf0 | x8
  long v63; // d0 | d1 | q1 | stack - 0x170 | stack - 0xe8 | x1 | x23
  unsigned long v64; // d0 | d2 | q0 | stack - 0x160 | stack - 0xd8
  unsigned long v65; // q0 | q2 | stack - 0x158 | stack - 0xd0 | x11 | x8 | x9
  long v66; // stack - 0x150 | stack - 0xc8 | x1 | x25 | x8
  unsigned long v67; // q0 | stack - 0xb8
  unsigned long v68; // d1 | stack - 0xb0 | x8
  long v69; // q1 | stack - 0xa8 | x1 | x21 | x3
  unsigned long v70; // stack - 0x90 | x8
  unsigned long v71; // q0 | stack - 0x12c | stack - 0x78 | stack - 0xf8 | x8
  
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v18 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],a2);
  v23 = 0;
  v3 = v18 >> 0x38;
  v32 = v3 >> 1;
  v31 = *(long *)&a1[8];
  v28 = *(unsigned long *)&a1[0x10];
  v36 = *a2;
  v37 = a2[1];
  v29 = v18 & v28;
  v2 = (unsigned char *)(v31 + v29);
  v38 = *v2;
  v39 = v2[1];
  v40 = v2[2];
  v41 = v2[3];
  v42 = v2[4];
  v43 = v2[5];
  v44 = v2[6];
  v45 = v2[7];
  v27 = CONCAT17(-(v45 == v32),CONCAT16(-(v44 == v32),CONCAT15(-(v43 == v32),CONCAT14(-(v42 == v32),CONCAT13(-(v41 == v32),CONCAT12(-(v40 == v32),CONCAT11(-(v39 == v32),-(v38 == v32)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v27) {
label_105e9dd24:
      if (!(NEON_umaxv(CONCAT17(-(v45 == 0xff),CONCAT16(-(v44 == 0xff),CONCAT15(-(v43 == 0xff),CONCAT14(-(v42 == 0xff),CONCAT13(-(v41 == 0xff),CONCAT12(-(v40 == 0xff),CONCAT11(-(v39 == 0xff),-(v38 == 0xff)))))))),1) & 1)) goto label_105e9dd34;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v12,&a1[0x88],a2);
      if (v12 != -1) {
        *(unsigned long *)&a0[4] = CONCAT44(v60,v13);
        *(unsigned long *)&a0[6] = v61;
        *(unsigned long *)&a0[8] = v62;
        *(long *)&a0[10] = v63;
        *(unsigned long *)&v8[8] = v64;
        *(unsigned long *)v8 = (unsigned long)v14;
        *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v8;
        *(unsigned long *)&a0[0x10] = v65;
        *a0 = v12;
        a0[1] = v57;
        *(unsigned long *)&a0[2] = CONCAT44(v59,v58);
        goto label_105e9e328;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v12,&a1[0x88],CONCAT44(v59,v58));
      v11 = v69;
      v29 = v68;
      v30 = v15;
      v46 = v66;
      v28 = v65;
      v10 = v64;
      v25 = v14;
      v31 = v63;
      v27 = v62;
      v9 = v61;
      *(unsigned long *)&v53[8] = v65;
      *(unsigned long *)v53 = v64;
      v51 = v63;
      v52 = v14;
      v23 = CONCAT44(v57,v12);
      v54 = v66;
      v47 = CONCAT44(v59,v58);
      v48 = CONCAT44(v60,v13);
      v49 = v61;
      v50 = v62;
      if (!v23) goto label_105e9e0ec;
      v20 = v16[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (v19) {
        *v19 = 1;
        v19[1] = 1;
        v19[5] = v9;
        v19[6] = v27;
        v19[7] = v31;
        v19[8] = (unsigned long)v25;
        v19[2] = v23;
        v19[9] = v10;
        v19[10] = v28;
        v19[0xb] = v46;
        v19[3] = v47;
        v19[4] = v48;
        v19[0xc] = (unsigned long)v30;
        v19[0xd] = v67;
        v19[0xe] = v29;
        v19[0xf] = v11;
        v19[0x10] = (unsigned long)v20;
        v25 = *(long **)&a1[8];
        v27 = *(unsigned long *)&a1[0x10];
        v18 = v27 & v18;
        v23 = *(long *)((long)v25 + v18);
        v28 = CONCAT17(-(v23 < 0),CONCAT16(-((char)((unsigned long)v23 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v23 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v23 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v23 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v23 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v23 >> 8) < '\0'),-((char)v23 < '\0'))))))));
        if (!v28) {
          v23 = 8;
          do {
            v18 = v18 + v23 & v27;
            v31 = *(long *)((long)v25 + v18);
            v28 = CONCAT17(-(v31 < 0),CONCAT16(-((char)((unsigned long)v31 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v31 >> 8) < '\0'),-((char)v31 < '\0'))))))));
            v23 += 8;
          } while (!v28);
        }
        v28 = (v28 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v28 & 0x5555555555555555) << 1;
        v28 = (v28 & 0xcccccccccccccccc) >> 2 | (v28 & 0x3333333333333333) << 2;
        v28 = (v28 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v28 & 0xf0f0f0f0f0f0f0f) << 4;
        v28 = (v28 & 0xff00ff00ff00ff00) >> 8 | (v28 & 0xff00ff00ff00ff) << 8;
        v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
        v29 = v18 + ((unsigned long)LZCOUNT(v28 >> 0x20 | v28 << 0x20) >> 3) & v27;
        v28 = ((char *)v25)[v29];
        if ('\0' <= ((char *)v25)[v29]) {
label_105e9e528:
          v23 = *v25;
          v28 = CONCAT17(-(v23 < 0),CONCAT16(-((char)((unsigned long)v23 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v23 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v23 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v23 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v23 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v23 >> 8) < '\0'),-((char)v23 < '\0'))))))));
          v28 = (v28 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v28 & 0x5555555555555555) << 1;
          v28 = (v28 & 0xcccccccccccccccc) >> 2 | (v28 & 0x3333333333333333) << 2;
          v28 = (v28 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v28 & 0xf0f0f0f0f0f0f0f) << 4;
          v28 = (v28 & 0xff00ff00ff00ff00) >> 8 | (v28 & 0xff00ff00ff00ff) << 8;
          v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
          v29 = (unsigned long)LZCOUNT(v28 >> 0x20 | v28 << 0x20) >> 3;
          v28 = ((unsigned char *)v25)[v29];
        }
        ((unsigned char *)v25)[v29] = v3 >> 1;
        ((unsigned char *)v25)[(v29 - 8 & v27) + 8] = v3 >> 1;
        v25 = &v25[v29 * -3];
        v25[-3] = v36;
        v25[-2] = v37;
        v25[-1] = (long)v19;
        *(long *)v35 = *(long *)&a1[0x18] - (v28 & 1);
        *(long *)&v35[8] = *(long *)&a1[0x20] + 1;
        *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v35;
        goto label_105e9deb8;
      }
      v19 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
      v25 = v24;
      v27 = v26;
      goto label_105e9e528;
    }
label_105e9dcf0:
    v1 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v25 = (long *)(v31 + (v29 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v28) * -0x18);
    if (v25[-2] == v37 && v25[-3] == v36) goto label_105e9deb8;
    v27 = v27 - 1 & v27;
  }
label_105e9dd34:
  v23 += 8;
  v29 = v29 + v23 & v28;
  v2 = (unsigned char *)(v31 + v29);
  v38 = *v2;
  v39 = v2[1];
  v40 = v2[2];
  v41 = v2[3];
  v42 = v2[4];
  v43 = v2[5];
  v44 = v2[6];
  v45 = v2[7];
  v27 = CONCAT17(-(v45 == v32),CONCAT16(-(v44 == v32),CONCAT15(-(v43 == v32),CONCAT14(-(v42 == v32),CONCAT13(-(v41 == v32),CONCAT12(-(v40 == v32),CONCAT11(-(v39 == v32),-(v38 == v32)))))))) & 0x8080808080808080;
  if (v27) goto label_105e9dcf0;
  goto label_105e9dd24;
label_105e9deb8:
  v25 = &v25[-1];
  v23 = *(long *)*v25;
  if (v23 == 1)
    *(long *)*v25 = CONCAT71(v34,v33);
  v30 = (long *)*v25;
  if (v23 != 1) { // branch-flip
    v20 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v30[2]);
    v23 = *v30;
    *v30 = v23 + -1;
    LORelease();
    if (v23 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v25);
    }
    *v25 = (long)v20;
  }
  else if (v30[1] != 1) { // branch-flip
    *(unsigned __int128 *)v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v23 = SUB168(*(unsigned __int128 *)v8,8);
    v21 = SUB168(*(unsigned __int128 *)v8,0);
    v20 = v21;
    if (v23) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v20 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v23,v21);
    }
    if (!v20) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v21,v23);
label_105e9e0ec:
      *(unsigned long *)&a0[8] = v51;
      *(long **)&a0[10] = v52;
      *(unsigned long *)&a0[0xc] = *(unsigned long *)v53;
      *(unsigned long *)&a0[0xe] = *(unsigned long *)&v53[8];
      *(long *)&a0[0x10] = v54;
      *(unsigned long *)&v4[8] = v50;
      *(unsigned long *)v4 = v49;
      *(unsigned long *)a0 = v47;
      *(unsigned long *)&a0[2] = v48;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v4;
      goto label_105e9e328;
    }
    *v20 = 1;
    v20[1] = 1;
    v23 = v30[2];
    v31 = v30[3];
    v36 = v30[4];
    v37 = v30[5];
    v46 = v30[7];
    *(unsigned __int128 *)v8 = *(char (*)[16])&v30[8];
    v20[6] = v30[6];
    v20[7] = v46;
    *(char (*)[16])&v20[8] = *(unsigned __int128 *)v8;
    v20[2] = v23;
    v20[3] = v31;
    v20[4] = v36;
    v20[5] = v37;
    *(unsigned __int128 *)v8 = *(char (*)[16])&v30[10];
    *(unsigned __int128 *)v35 = *(char (*)[16])&v30[0xc];
    *(unsigned __int128 *)v4 = *(char (*)[16])&v30[0xe];
    v20[0x10] = v30[0x10];
    *(char (*)[16])&v20[0xc] = *(unsigned __int128 *)v35;
    *(char (*)[16])&v20[0xe] = *(unsigned __int128 *)v4;
    *(char (*)[16])&v20[10] = *(unsigned __int128 *)v8;
    *v25 = (long)v20;
    if (v30 != (long *)0xffffffffffffffff) {
      v23 = v30[1];
      v30[1] = v23 + -1;
      LORelease();
      if (v23 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x88,8);
      }
    }
  }
  else {
    *v30 = 1;
    v20 = v30;
  }
  __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_actor_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v12,&v20[2],&a1[0x88],&a3[1]);
  if (v12 != -1) { // branch-flip
    *(unsigned long *)&a0[6] = v61;
    *(unsigned long *)&a0[8] = v62;
    *(long *)&a0[10] = v63;
    *(long **)&a0[0xc] = v14;
    *(unsigned long *)&a0[0xe] = v64;
    *(unsigned long *)&a0[0x10] = v65;
    *(unsigned int *)&v6[4] = v59;
    *(unsigned int *)v6 = v58;
    *(unsigned int *)&v6[8] = v13;
    *(unsigned int *)&v6[0xc] = v60;
    *a0 = v12;
    a0[1] = v57;
    *(char (*)[16])&a0[2] = *(unsigned __int128 *)v6;
  }
  else {
    v23 = CONCAT44(v59,v58);
    v31 = *a3;
    __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19encode_version_textNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v12,&a1[0x88],&v20[2],&a3[4]);
    v55 = (unsigned int)v61;
    v56 = (unsigned int)((unsigned long)v61 >> 0x20);
    if (v12 != -1) { // branch-flip
      *(unsigned long *)&a0[8] = v62;
      *(long *)&a0[10] = v63;
      *(long **)&a0[0xc] = v14;
      *(unsigned long *)&a0[0xe] = v64;
      *(unsigned long *)&a0[0x10] = v65;
      *(unsigned long *)&a0[1] = CONCAT44(v58,v57);
      *(unsigned long *)&a0[3] = CONCAT44(v13,v59);
      *(unsigned int *)&v5[4] = v60;
      *(unsigned int *)v5 = v13;
      *(unsigned int *)&v5[8] = v55;
      *(unsigned int *)&v5[0xc] = v56;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v5;
      v22 = v12;
    }
    else {
      *(unsigned int *)&v7[4] = v59;
      *(unsigned int *)v7 = v58;
      *(unsigned int *)&v7[8] = v13;
      *(unsigned int *)&v7[0xc] = v60;
      v71 = v61;
      v57 = 0;
      v12 = 1;
      v59 = (unsigned int)((unsigned long)v20[0xe] >> 0x20);
      v58 = (unsigned int)v20[0xe];
      v62 = 1;
      v65 = 1;
      v68 = 1;
      v70 = 3;
      v63 = v23;
      v66 = v31;
      v69 = a4;
      *(unsigned __int128 *)v8 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e3177,0xa6,&v12,5);
      if (SUB168(*(unsigned __int128 *)v8,0) & 1) {
        *a0 = 10;
        *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v8,8);
        if (3 <= CONCAT44(v57,v12)) {
          if ((CONCAT44(v57,v12) != 3) && (CONCAT44(v59,v58) == -1)) {
            v23 = *(long *)CONCAT44(v60,v13) + -1;
            *(long *)CONCAT44(v60,v13) = v23;
            if (!v23)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
          }
          else if (CONCAT44(v59,v58))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v60,v13),CONCAT44(v59,v58),1);
        }
        if (3 <= v62) {
          if ((v62 != 3) && (v63 == -1)) {
            v23 = *v14;
            *v14 = v23 + -1;
            if (!(v23 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v14);
          }
          else if (v63)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v63,1);
        }
        if (3 <= v65) {
          if ((v65 != 3) && (v66 == -1)) {
            v23 = *v15;
            *v15 = v23 + -1;
            if (!(v23 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v15);
          }
          else if (v66)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v66,1);
        }
        if (3 <= v68) {
          if ((v68 != 3) && (v69 == -1)) {
            v23 = *v16[0];
            *v16[0] = v23 + -1;
            if (!(v23 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v16);
          }
          else if (v69)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[0],v69,1);
        }
        if (3 <= v70) {
          if ((v70 != 3) && (*(unsigned long *)v7 == 0xffffffffffffffff)) {
            v23 = *v17;
            *v17 = v23 + -1;
            if (!(v23 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v17);
          }
          else if (*(unsigned long *)v7)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,*(unsigned long *)v7,1);
        }
        goto label_105e9e328;
      }
      if (3 <= CONCAT44(v57,v12)) {
        if ((CONCAT44(v57,v12) != 3) && (CONCAT44(v59,v58) == -1)) {
          v23 = *(long *)CONCAT44(v60,v13) + -1;
          *(long *)CONCAT44(v60,v13) = v23;
          if (!v23)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
        }
        else if (CONCAT44(v59,v58))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v60,v13),CONCAT44(v59,v58),1);
      }
      if (3 <= v62) {
        if ((v62 != 3) && (v63 == -1)) {
          v23 = *v14;
          *v14 = v23 + -1;
          if (!(v23 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v14);
        }
        else if (v63)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v63,1);
      }
      if (3 <= v65) {
        if ((v65 != 3) && (v66 == -1)) {
          v23 = *v15;
          *v15 = v23 + -1;
          if (!(v23 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v15);
        }
        else if (v66)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v66,1);
      }
      if (3 <= v68) {
        if ((v68 != 3) && (v69 == -1)) {
          v23 = *v16[0];
          *v16[0] = v23 + -1;
          if (!(v23 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v16);
        }
        else if (v69)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[0],v69,1);
      }
      if (3 <= v70) {
        if ((v70 != 3) && (*(unsigned long *)v7 == 0xffffffffffffffff)) {
          v23 = *v17;
          *v17 = v23 + -1;
          if (!(v23 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v17);
        }
        else if (*(unsigned long *)v7)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,*(unsigned long *)v7,1);
      }
      v22 = -1;
    }
    *a0 = v22;
  }
label_105e9e328:
  if (*a1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
    return;
  }
  *a1 = v33;
  return;
}
