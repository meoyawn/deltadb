// Generated c pseudocode; not original source.
// Address: 0x105e9e548; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend34attach_timeline_snapshot_evolutionB9_(unsigned int *a0,char *a1,long *a2,long *a3,unsigned long a4,char (*a5)[16]) // return-dupe
{
  unsigned long v1; // tmp
  unsigned char *v2; // tmp
  char v3 [16]; // d0 | q0 | q2 | stack - 0x110 | stack - 0x118 | stack - 0x198 | stack - 0x1a0
  char v4 [16]; // q0 | stack - 0x11b | stack - 0x11f | stack - 0x123 | stack - 0x127 | stack - 0x128
  char v5 [16]; // q0 | q3 | stack - 0x130 | stack - 0xf8 | x1:x0
  undefined8 v6; // q0 | stack - 0x110 | stack - 0x198
  unsigned long v7; // d2 | stack - 0x180 | stack - 0xf8
  long v8; // q1 | stack - 0x148 | stack - 0xc8
  unsigned int v9; // stack - 0x12f | stack - 0x130 | w10 | w8
  unsigned int v10; // stack - 0x120 | stack - 0x123
  long *v11; // q0 | q1 | stack - 0x100 | stack - 0x188 | x8
  long *v12; // d0 | stack - 0x160 | stack - 0xe0 | x8
  long *v13 [2]; // stack - 0x140 | stack - 0xc0 | x8
  long *v14 [2]; // stack - 0xa0 | x8
  char (*v15)[16]; // stack - 0x80 | x0 | x22 | x8
  unsigned long v16; // x0 | x10 | x14 | x16 | x25
  unsigned long *v17; // stack - 0x120 | x0
  long *v18; // stack - 0x140 | stack - 0xc0 | x0 | x24 | x26 | x28 | x8
  long *v19; // x0 | x24 | x28
  unsigned int v20; // stack - 0x130 | w8
  long v21; // d0 | stack - 0xc8 | tmp_ldxn | x1 | x11 | x24 | x25 | x27 | x8 | x9
  long *v22; // x8
  long *v23; // q0 | q1 | stack - 0x100 | stack - 0x188 | x25 | x8
  unsigned long v24; // x9
  unsigned long v25; // q2 | stack - 0x178 | stack - 0xf0 | x13 | x9
  unsigned char v26; // b0 | d0 | h0 | s0 | w10
  unsigned long v27; // d0 | d1 | stack - 0x150 | stack - 0xd0 | x0 | x10 | x12 | x14 | x9
  long v28; // d0 | d1 | q0 | stack - 0x108 | stack - 0x190 | stack - 0xe8 | x10 | x11 | x26
  unsigned long v29; // x11 | x12 | x13 | x15
  long v30; // d1 | stack - 0xa8 | x15 | x17 | x27 | x28
  long *v31; // d0 | stack - 0x160 | stack - 0xe0 | x24 | x26
  unsigned char v32; // b0 | d0 | h0 | s0 | w27
  char v33; // wzr
  undefined7 v34; // xzr
  char v35 [16]; // d0 | q0 | q1
  undefined8 v36; // d0 | q0 | stack - 0x118 | stack - 0x1a0
  long v37; // q1 | x1 | x26
  unsigned char v38; // b2
  char v39 [16]; // d2 | q2
  char v40 [16]; // d2 | q2
  unsigned char v41; // h2
  unsigned char v42; // s2
  unsigned char v43; // s2
  unsigned char v44; // d2
  unsigned char v45; // d2
  unsigned char v46; // d2
  unsigned char v47; // d2
  long v48; // q2 | stack - 0x170 | stack - 0xe8 | x8
  unsigned long v49; // d1 | stack - 0x1b0
  unsigned long v50; // q1 | stack - 0x1a8
  unsigned long v51; // d0 | stack - 0x118 | stack - 0x1a0
  unsigned long v52; // q0 | stack - 0x110 | stack - 0x198
  long v53; // d0 | d1 | stack - 0x108 | stack - 0x190
  long *v54; // q0 | q1 | stack - 0x100 | stack - 0x188
  char v55 [16]; // d1 | d2 | q1 | q2 | stack - 0x178 | stack - 0x180 | stack - 0xf0 | stack - 0xf8
  long v56; // stack - 0x170 | stack - 0xe8 | x8
  unsigned int v57; // stack - 0x12c | w9
  char v58; // stack - 0x128
  unsigned int v59; // stack - 0x127
  int v60; // stack - 0x11f | w2
  undefined3 v61; // stack - 0x11b
  char v62 [16]; // d0 | d1 | q0 | q1 | ram 0x10776b700 | stack - 0x118 | stack - 0x198 | stack - 0x1a0 | x10 | x11 | x8
  long v63; // d0 | d1 | q1 | stack - 0x108 | stack - 0x190 | x1 | x8
  unsigned long v64; // d0 | d2 | stack - 0x180 | stack - 0xf8
  unsigned long v65; // q0 | q2 | stack - 0x178 | stack - 0xf0 | x11 | x8
  long v66; // stack - 0x170 | stack - 0xe8 | x1 | x26 | x8
  unsigned long v67; // q0 | stack - 0x158 | stack - 0xd8
  unsigned long v68; // d1 | stack - 0x150 | stack - 0xd0 | x8
  long v69; // q1 | stack - 0x148 | stack - 0xc8 | x1 | x25
  unsigned long v70; // stack - 0xb0 | x8
  long v71; // stack - 0xa8 | x1 | x27
  char v72 [16]; // q0 | ram 0x106fe7200 | stack - 0x130 | stack - 0x88 | stack - 0x90 | x1 | x8
  unsigned long v73; // stack - 0x78
  
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v16 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],a2);
  v21 = 0;
  v26 = v16 >> 0x38;
  v32 = v26 >> 1;
  v28 = *(long *)&a1[8];
  v27 = *(unsigned long *)&a1[0x10];
  v30 = *a2;
  v37 = a2[1];
  v29 = v16 & v27;
  v2 = (unsigned char *)(v28 + v29);
  v38 = *v2;
  v41 = v2[1];
  v42 = v2[2];
  v43 = v2[3];
  v44 = v2[4];
  v45 = v2[5];
  v46 = v2[6];
  v47 = v2[7];
  v25 = CONCAT17(-(v47 == v32),CONCAT16(-(v46 == v32),CONCAT15(-(v45 == v32),CONCAT14(-(v44 == v32),CONCAT13(-(v43 == v32),CONCAT12(-(v42 == v32),CONCAT11(-(v41 == v32),-(v38 == v32)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v25) {
label_105e9e60c:
      if (!(NEON_umaxv(CONCAT17(-(v47 == 0xff),CONCAT16(-(v46 == 0xff),CONCAT15(-(v45 == 0xff),CONCAT14(-(v44 == 0xff),CONCAT13(-(v43 == 0xff),CONCAT12(-(v42 == 0xff),CONCAT11(-(v41 == 0xff),-(v38 == 0xff)))))))),1) & 1)) goto label_105e9e61c;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v9,&a1[0x88],a2);
      if (v9 != 0xffffffff) {
        *(unsigned long *)&a0[4] = CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3]));
        *(unsigned long *)&a0[6] = *(unsigned long *)v62;
        *(unsigned long *)&a0[8] = *(unsigned long *)&v62[8];
        *(long *)&a0[10] = v63;
        *(unsigned long *)&v5[8] = v64;
        *(unsigned long *)v5 = (unsigned long)v11;
        *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v5;
        *(unsigned long *)&a0[0x10] = v65;
        *a0 = v9;
        a0[1] = v57;
        *(unsigned long *)&a0[2] = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
        goto label_105e9ea84;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v9,&a1[0x88],CONCAT35((undefined3)v10,CONCAT41(v59,v58)));
      v8 = v69;
      v27 = v68;
      v31 = v12;
      v48 = v66;
      v25 = v65;
      v7 = v64;
      v23 = v11;
      v28 = v63;
      v36 = *(unsigned long *)v62;
      v6 = *(unsigned long *)&v62[8];
      *(unsigned long *)&v55[8] = v65;
      *(unsigned long *)v55 = v64;
      v53 = v63;
      v54 = v11;
      v21 = CONCAT44(v57,v9);
      v56 = v66;
      v49 = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
      v50 = CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3]));
      v51 = *(unsigned long *)v62;
      v52 = *(unsigned long *)&v62[8];
      if (!v21) goto label_105e9ebac;
      v18 = v13[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (!v17) {
        v17 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
        v23 = v22;
        v25 = v24;
        goto label_105e9f070;
      }
      *v17 = 1;
      v17[1] = 1;
      v17[5] = v36;
      v17[6] = v6;
      v17[7] = v28;
      v17[8] = (unsigned long)v23;
      v17[2] = v21;
      v17[9] = v7;
      v17[10] = v25;
      v17[0xb] = v48;
      v17[3] = v49;
      v17[4] = v50;
      v17[0xc] = (unsigned long)v31;
      v17[0xd] = v67;
      v17[0xe] = v27;
      v17[0xf] = v8;
      v17[0x10] = (unsigned long)v18;
      v23 = *(long **)&a1[8];
      v25 = *(unsigned long *)&a1[0x10];
      v16 = v25 & v16;
      v21 = *(long *)((long)v23 + v16);
      v27 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
      if (!v27) {
        v21 = 8;
        do {
          v16 = v16 + v21 & v25;
          v28 = *(long *)((long)v23 + v16);
          v27 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
          v21 += 8;
        } while (!v27);
      }
      v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
      v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
      v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
      v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
      v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
      v29 = v16 + ((unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3) & v25;
      v27 = ((char *)v23)[v29];
      if ('\0' <= ((char *)v23)[v29]) {
label_105e9f070:
        v21 = *v23;
        v27 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
        v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
        v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
        v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
        v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
        v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
        v29 = (unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3;
        v27 = ((unsigned char *)v23)[v29];
      }
      ((unsigned char *)v23)[v29] = v26 >> 1;
      ((unsigned char *)v23)[(v29 - 8 & v25) + 8] = v26 >> 1;
      v23 = &v23[v29 * -3];
      v23[-3] = v30;
      v23[-2] = v37;
      v23[-1] = (long)v17;
      *(long *)v35 = *(long *)&a1[0x18] - (v27 & 1);
      *(long *)&v35[8] = *(long *)&a1[0x20] + 1;
      *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v35;
      goto label_105e9e7a0;
    }
label_105e9e5d8:
    v1 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v23 = (long *)(v28 + (v29 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v27) * -0x18);
    if (v23[-2] == v37 && v23[-3] == v30) goto label_105e9e7a0;
    v25 = v25 - 1 & v25;
  }
label_105e9e61c:
  v21 += 8;
  v29 = v29 + v21 & v27;
  v2 = (unsigned char *)(v28 + v29);
  v38 = *v2;
  v41 = v2[1];
  v42 = v2[2];
  v43 = v2[3];
  v44 = v2[4];
  v45 = v2[5];
  v46 = v2[6];
  v47 = v2[7];
  v25 = CONCAT17(-(v47 == v32),CONCAT16(-(v46 == v32),CONCAT15(-(v45 == v32),CONCAT14(-(v44 == v32),CONCAT13(-(v43 == v32),CONCAT12(-(v42 == v32),CONCAT11(-(v41 == v32),-(v38 == v32)))))))) & 0x8080808080808080;
  if (v25) goto label_105e9e5d8;
  goto label_105e9e60c;
label_105e9ea2c:
  v28 = *(long *)(v21 + v16 * -0x20 + -8);
  v21 = *a3;
  __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning22intern_history_versionNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v9,&v18[2],&a1[0x88],a4);
  if (v9 == 0xffffffff) {
    v30 = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
    v37 = CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3]));
    if (v37)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v62,v37,1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
    if (!v15)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v15 = *a5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
    if (!v17) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    }
    v36 = *(unsigned long *)&(*v15)[8];
    *v17 = *(unsigned long *)*v15;
    v17[1] = v36;
    v63 = v18[0xe];
    v10._0_3_ = SUB163(dat_106fe7200,0xd);
    v59 = SUB164(dat_106fe7200,9);
    v58 = SUB161(dat_106fe7200,8);
    v57 = SUB164(dat_106fe7200,4);
    v9 = SUB164(dat_106fe7200,0);
    memcpy(&v62,&dat_10776b700,0x10);
    v61 = (undefined3)((unsigned long)v17 >> 0x28);
    v60 = (unsigned long)v17 >> 8;
    ((char *)&v10)[3] = SUB81(v17,0);
    v65 = 1;
    v68 = 1;
    v70 = 1;
    memcpy(&v72,&dat_106fe7200,0x10);
    v73 = 0x10;
    v66 = v28;
    v69 = v21;
    v71 = v30;
    *(unsigned __int128 *)v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e321d,0x1a4,&v9,6);
    if (SUB168(*(unsigned __int128 *)v5,0) & 1) {
      *a0 = 10;
      *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v5,8);
      if (3 <= CONCAT44(v57,v9)) {
        if (CONCAT44(v57,v9) != 3) { // branch-flip
          v21 = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
          if (v21 == -1) {
            v23 = (long *)CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3]));
            v21 = *v23 + -1;
            *v23 = v21;
            if (!v21)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_((long)&v10 + 3);
            goto label_105e9ec00;
          }
        }
        else {
          v21 = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
        }
        if (v21)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3])),v21,1);
      }
label_105e9ec00:
      if (3 <= (unsigned long)*(unsigned long *)&v62[8]) {
        if ((*(unsigned long *)&v62[8] != 3) && (v63 == -1)) {
          v21 = *v11;
          *v11 = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
        }
        else if (v63)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v63,1);
      }
      if (3 <= v65) {
        if ((v65 != 3) && (v66 == -1)) {
          v21 = *v12;
          *v12 = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v12);
        }
        else if (v66)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v66,1);
      }
      if (3 <= v68) {
        if ((v68 != 3) && (v69 == -1)) {
          v21 = *v13[0];
          *v13[0] = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
        }
        else if (v69)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v69,1);
      }
      if (3 <= v70) {
        if ((v70 != 3) && (v71 == -1)) {
          v21 = *v14[0];
          *v14[0] = v21 + -1;
          if (!(v21 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
        }
        else if (v71)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v71,1);
      }
      if (3 <= (unsigned long)*(unsigned long *)v72) {
        if ((*(unsigned long *)v72 != 3) && (*(unsigned long *)&v72[8] == -1)) {
          v21 = *(long *)*v15 + -1;
          *(long *)*v15 = v21;
          if (!v21)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v15);
        }
        else if (*(unsigned long *)&v72[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,*(unsigned long *)&v72[8],1);
      }
      goto label_105e9ea84;
    }
    if (3 <= CONCAT44(v57,v9)) {
      if (CONCAT44(v57,v9) != 3) { // branch-flip
        v21 = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
        if (v21 == -1) {
          v23 = (long *)CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3]));
          v21 = *v23 + -1;
          *v23 = v21;
          if (!v21)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_((long)&v10 + 3);
          goto label_105e9ec38;
        }
      }
      else {
        v21 = CONCAT35((undefined3)v10,CONCAT41(v59,v58));
      }
      if (v21)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v61,CONCAT41(v60,((char *)&v10)[3])),v21,1);
    }
label_105e9ec38:
    if (3 <= (unsigned long)*(unsigned long *)&v62[8]) {
      if ((*(unsigned long *)&v62[8] != 3) && (v63 == -1)) {
        v21 = *v11;
        *v11 = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
      }
      else if (v63)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v63,1);
    }
    if (3 <= v65) {
      if ((v65 != 3) && (v66 == -1)) {
        v21 = *v12;
        *v12 = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v12);
      }
      else if (v66)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v66,1);
    }
    if (3 <= v68) {
      if ((v68 != 3) && (v69 == -1)) {
        v21 = *v13[0];
        *v13[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
      }
      else if (v69)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v69,1);
    }
    if (3 <= v70) {
      if ((v70 != 3) && (v71 == -1)) {
        v21 = *v14[0];
        *v14[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
      }
      else if (v71)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v71,1);
    }
    if (3 <= (unsigned long)*(unsigned long *)v72) {
      if ((*(unsigned long *)v72 != 3) && (*(unsigned long *)&v72[8] == -1)) {
        v21 = *(long *)*v15 + -1;
        *(long *)*v15 = v21;
        if (!v21)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v15);
      }
      else if (*(unsigned long *)&v72[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,*(unsigned long *)&v72[8],1);
    }
    *(bool *)&a0[1] = SUB168(*(unsigned __int128 *)v5,8) == 1;
    goto label_105e9e97c;
  }
  *(long *)&a0[10] = v63;
  *(long **)&a0[0xc] = v11;
  *(unsigned long *)&a0[0xe] = v64;
  *(unsigned long *)&a0[0x10] = v65;
  *(unsigned int *)&v4[1] = v59;
  v4[0] = v58;
  *(unsigned int *)&v4[5] = v10;
  *(unsigned int *)&v4[9] = v60;
  memcpy(&v4[0xd],&v61,3);
  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v4;
  *(unsigned long *)&a0[6] = *(unsigned long *)v62;
  *(unsigned long *)&a0[8] = *(unsigned long *)&v62[8];
  a0[1] = v57;
  v20 = v9;
  goto label_105e9ea80;
label_105e9e7a0:
  v23 = &v23[-1];
  v21 = *(long *)*v23;
  if (v21 == 1)
    *(long *)*v23 = CONCAT71(v34,v33);
  v31 = (long *)*v23;
  if (v21 != 1) { // branch-flip
    v18 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v31[2]);
    v21 = *v31;
    *v31 = v21 + -1;
    LORelease();
    if (v21 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v23);
    }
    *v23 = (long)v18;
  }
  else if (v31[1] != 1) { // branch-flip
    *(unsigned __int128 *)v5 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v21 = SUB168(*(unsigned __int128 *)v5,8);
    v19 = SUB168(*(unsigned __int128 *)v5,0);
    v18 = v19;
    if (v21) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,v19);
    }
    if (!v18) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v19,v21);
label_105e9ebac:
      *(long *)&a0[8] = v53;
      *(long **)&a0[10] = v54;
      *(unsigned long *)&a0[0xc] = *(unsigned long *)v55;
      *(unsigned long *)&a0[0xe] = *(unsigned long *)&v55[8];
      *(long *)&a0[0x10] = v56;
      *(unsigned long *)&v3[8] = v52;
      *(unsigned long *)v3 = v51;
      *(unsigned long *)a0 = v49;
      *(unsigned long *)&a0[2] = v50;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v3;
      goto label_105e9ea84;
    }
    *v18 = 1;
    v18[1] = 1;
    v21 = v31[2];
    v28 = v31[3];
    v30 = v31[4];
    v37 = v31[5];
    v48 = v31[7];
    *(unsigned __int128 *)v5 = *(char (*)[16])&v31[8];
    v18[6] = v31[6];
    v18[7] = v48;
    *(char (*)[16])&v18[8] = *(unsigned __int128 *)v5;
    v18[2] = v21;
    v18[3] = v28;
    v18[4] = v30;
    v18[5] = v37;
    *(unsigned __int128 *)v5 = *(char (*)[16])&v31[10];
    *(unsigned __int128 *)v35 = *(char (*)[16])&v31[0xc];
    *(unsigned __int128 *)v3 = *(char (*)[16])&v31[0xe];
    v18[0x10] = v31[0x10];
    *(char (*)[16])&v18[0xc] = *(unsigned __int128 *)v35;
    *(char (*)[16])&v18[0xe] = *(unsigned __int128 *)v3;
    *(char (*)[16])&v18[10] = *(unsigned __int128 *)v5;
    *v23 = (long)v18;
    if (v31 != (long *)0xffffffffffffffff) {
      v21 = v31[1];
      v31[1] = v21 + -1;
      LORelease();
      if (v21 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,0x88,8);
      }
    }
  }
  else {
    *v31 = 1;
    v18 = v31;
  }
  *(unsigned __int128 *)v5 = *(char (*)[16])&a3[1];
  v59 = SUB164(*(unsigned __int128 *)v5,9);
  v58 = SUB161(*(unsigned __int128 *)v5,8);
  v57 = SUB164(*(unsigned __int128 *)v5,4);
  v9 = SUB164(*(unsigned __int128 *)v5,0);
  v60 = (unsigned long)*(unsigned long *)((long)a3 + 0x15) >> 0x20;
  v10 = (unsigned int)*(unsigned long *)((long)a3 + 0x15);
  if (v18[5]) {
    v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v18[6],&a3[1]);
    v21 = v18[2];
    v25 = v18[3];
    v26 = v27 >> 0x39;
    if (v9 & 1) { // branch-flip
      v28 = 0;
      v27 &= v25;
      *(unsigned long *)v39 = *(unsigned long *)(v21 + v27);
      *(unsigned long *)&v39[8] = 0;
      v29 = CONCAT17(-((unsigned char)(*(unsigned long *)v39 >> 0x38) == v26),CONCAT16(-((unsigned char)(*(unsigned long *)v39 >> 0x30) == v26),CONCAT15(-((unsigned char)(*(unsigned long *)v39 >> 0x28) == v26),CONCAT14(-((unsigned char)(*(unsigned long *)v39 >> 0x20) == v26),CONCAT13(-((unsigned char)(*(unsigned long *)v39 >> 0x18) == v26),CONCAT12(-((unsigned char)(*(unsigned long *)v39 >> 0x10) == v26),CONCAT11(-((unsigned char)(*(unsigned long *)v39 >> 8) == v26),-((unsigned char)*(unsigned long *)v39 == v26)))))))) & 0x8080808080808080;
label_105e9e858:
      if (v29) {
        v16 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
        v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
        v16 = v27 + ((unsigned long)LZCOUNT(v16 >> 0x20 | v16 << 0x20) >> 3) & v25;
        v30 = v21 + v16 * -0x20;
        if ((*(char *)(v30 + -0x20) == (char)v9) && (CONCAT44(v10,v59) == *(long *)(v30 + -0x17) && CONCAT17(v58,CONCAT43(v57,SUB43(v9,1))) == *(long *)(v30 + -0x1f))) goto label_105e9ea2c;
        v29 = v29 - 1 & v29;
        goto label_105e9e858;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v39,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v39,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v39,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v39,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v39,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v39,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v39,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v39,0) == '\xff')))))))),1) & 1)) {
        v28 += 8;
        v27 = v27 + v28 & v25;
        *(unsigned long *)v39 = *(unsigned long *)(v21 + v27);
        *(unsigned long *)&v39[8] = 0;
        v29 = CONCAT17(-((unsigned char)(*(unsigned long *)v39 >> 0x38) == v26),CONCAT16(-((unsigned char)(*(unsigned long *)v39 >> 0x30) == v26),CONCAT15(-((unsigned char)(*(unsigned long *)v39 >> 0x28) == v26),CONCAT14(-((unsigned char)(*(unsigned long *)v39 >> 0x20) == v26),CONCAT13(-((unsigned char)(*(unsigned long *)v39 >> 0x18) == v26),CONCAT12(-((unsigned char)(*(unsigned long *)v39 >> 0x10) == v26),CONCAT11(-((unsigned char)(*(unsigned long *)v39 >> 8) == v26),-((unsigned char)*(unsigned long *)v39 == v26)))))))) & 0x8080808080808080;
        goto label_105e9e858;
      }
    }
    else {
      v28 = 0;
      v27 &= v25;
      *(unsigned long *)v40 = *(unsigned long *)(v21 + v27);
      *(unsigned long *)&v40[8] = 0;
      v29 = CONCAT17(-((unsigned char)(*(unsigned long *)v40 >> 0x38) == v26),CONCAT16(-((unsigned char)(*(unsigned long *)v40 >> 0x30) == v26),CONCAT15(-((unsigned char)(*(unsigned long *)v40 >> 0x28) == v26),CONCAT14(-((unsigned char)(*(unsigned long *)v40 >> 0x20) == v26),CONCAT13(-((unsigned char)(*(unsigned long *)v40 >> 0x18) == v26),CONCAT12(-((unsigned char)(*(unsigned long *)v40 >> 0x10) == v26),CONCAT11(-((unsigned char)(*(unsigned long *)v40 >> 8) == v26),-((unsigned char)*(unsigned long *)v40 == v26)))))))) & 0x8080808080808080;
label_105e9e8ec:
      if (v29) {
        v16 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
        v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
        v16 = v27 + ((unsigned long)LZCOUNT(v16 >> 0x20 | v16 << 0x20) >> 3) & v25;
        v30 = v21 + v16 * -0x20;
        if (((unsigned int)*(unsigned char *)(v30 + -0x20) == (v9 & 0xff)) && ((CONCAT17(v58,CONCAT43(v57,SUB43(v9,1))) == *(long *)(v30 + -0x1f) && CONCAT44(v10,v59) == *(long *)(v30 + -0x17)) && v60 == *(int *)(v30 + -0xf))) goto label_105e9ea2c;
        v29 = v29 - 1 & v29;
        goto label_105e9e8ec;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v40,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v40,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v40,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v40,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v40,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v40,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v40,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v40,0) == '\xff')))))))),1) & 1)) {
        v28 += 8;
        v27 = v27 + v28 & v25;
        *(unsigned long *)v40 = *(unsigned long *)(v21 + v27);
        *(unsigned long *)&v40[8] = 0;
        v29 = CONCAT17(-((unsigned char)(*(unsigned long *)v40 >> 0x38) == v26),CONCAT16(-((unsigned char)(*(unsigned long *)v40 >> 0x30) == v26),CONCAT15(-((unsigned char)(*(unsigned long *)v40 >> 0x28) == v26),CONCAT14(-((unsigned char)(*(unsigned long *)v40 >> 0x20) == v26),CONCAT13(-((unsigned char)(*(unsigned long *)v40 >> 0x18) == v26),CONCAT12(-((unsigned char)(*(unsigned long *)v40 >> 0x10) == v26),CONCAT11(-((unsigned char)(*(unsigned long *)v40 >> 8) == v26),-((unsigned char)*(unsigned long *)v40 == v26)))))))) & 0x8080808080808080;
        goto label_105e9e8ec;
      }
    }
  }
  *(char *)&a0[1] = 0;
label_105e9e97c:
  v20 = 0xffffffff;
label_105e9ea80:
  *a0 = v20;
label_105e9ea84:
  if (*a1 == '\x01') {
    *a1 = v33;
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
  return;
}
