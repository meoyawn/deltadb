// Generated c pseudocode; not original source.
// Address: 0x105eb3e88; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend53finish_history_checkpoint_builder_timeline_evaluationB9_(unsigned int *a0,char *a1,long *a2,unsigned int a3) // return-dupe
{
  unsigned long v1; // tmp
  unsigned char *v2; // tmp
  char v3 [16]; // d0 | q0 | q2 | stack - 0x178 | stack - 0x180 | stack - 0xf0
  char v4 [16]; // q0 | stack - 0x104 | stack - 0x138 | stack - 0xf8 | stack - 0xfc
  char v5 [16]; // q0 | q3 | stack - 0x110 | stack - 0xd8 | x1:x0
  undefined8 v6; // stack - 0x198 | x23
  char v7 [16]; // q0 | stack - 0x1a0 | x23 | x25
  unsigned int v8; // stack - 0x10f | stack - 0x110 | w11 | w2 | w22 | w8
  unsigned int v9; // stack - 0x100
  long *v10; // q1 | stack - 0xe0 | x8
  long *v11; // stack - 0xc0 | x8
  long *v12 [2]; // stack - 0xa0 | x8
  long *v13 [4]; // stack - 0x80 | x8
  char v14 [16]; // d0 | q0 | stack - 0x104 | stack - 0x140 | stack - 0xb8
  unsigned long v15; // x0 | x10 | x16 | x24
  unsigned long *v16; // x0
  long *v17; // x0 | x23 | x25 | x27
  long *v18; // x0 | x23 | x27
  long v19; // d0 | stack - 0x108 | tmp_ldxn | x1 | x11 | x26 | x27 | x8 | x9
  undefined8 v20; // d2 | stack - 0x103 | stack - 0x1a0 | x0 | x25 | x8
  long *v21; // x8
  long *v22; // x24 | x8
  unsigned long v23; // x9
  unsigned long v24; // d3 | x13 | x15 | x9
  unsigned long v25; // d0 | x10 | x12 | x9
  unsigned char v26; // b0 | d0 | h0 | s0 | w11
  unsigned long v27; // x0 | x11 | x12 | x14
  long v28; // d1 | stack - 0xc8 | x17 | x25
  long v29; // d0 | q0 | stack - 0xa8 | x10 | x24 | x8
  long *v30; // x23 | x25
  unsigned char v31; // b0 | d0 | h0 | s0 | w26
  long v32; // q1 | stack - 0x108 | stack - 0x88 | x26
  long v33; // q2 | stack - 0xe8 | x27
  char v34; // wzr
  undefined7 v35; // xzr
  char v36 [16]; // d0 | q0 | q1
  unsigned char v37; // b2
  unsigned char v38; // h2
  unsigned char v39; // s2
  unsigned char v40; // s2
  unsigned char v41; // d2
  unsigned char v42; // d2
  unsigned char v43; // d2
  unsigned char v44; // d2
  unsigned long v45; // d1 | stack - 0x190
  unsigned long v46; // q1 | stack - 0x188
  unsigned long v47; // d0 | stack - 0x180
  unsigned long v48; // q0 | stack - 0x178 | stack - 0xf0
  long v49; // d0 | d1 | stack - 0x170 | stack - 0xe8
  long *v50; // q0 | q1 | stack - 0x168 | stack - 0xe0
  char v51 [16]; // d1 | d2 | q1 | q2 | stack - 0x160 | stack - 0xd0 | stack - 0xd8
  long v52; // stack - 0x150 | stack - 0xc8 | x8
  char v53 [16]; // d1 | q1 | stack - 0x130 | stack - 0xa8 | stack - 0xb0
  long *v54; // stack - 0x120 | stack - 0xa0 | x8
  unsigned int v55; // stack - 0x10c | w9
  unsigned int v56; // stack - 0x107 | stack - 0x108
  unsigned int v57; // stack - 0x104
  unsigned int v58; // stack - 0xfc
  unsigned int v59; // stack - 0xf8
  unsigned int v60; // stack - 0xf4
  unsigned long v61; // d1 | q0 | stack - 0xf0 | x8
  long v62; // d1 | q1 | stack - 0xe8 | x1 | x27
  unsigned long v63; // stack - 0xd8
  unsigned long v64; // stack - 0xd0 | x11 | x8
  long v65; // stack - 0xc8 | x1 | x25 | x8
  unsigned long v66; // stack - 0xb8
  unsigned long v67; // stack - 0xb0 | x8
  long v68; // stack - 0xa8 | x1 | x24
  unsigned long v69; // stack - 0x90 | x8
  long v70; // stack - 0x108 | stack - 0x88 | x1 | x26
  
  *(unsigned __int128 *)v7 = *(char (*)[16])&a2[4];
  if (*a1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,a2,0xffffffff);
  else {
    *a1 = '\x01';
  }
  v20 = *(unsigned long *)v7;
  v6 = *(unsigned long *)&v7[8];
  v15 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[0x28],v7);
  v19 = 0;
  v29 = *(long *)&a1[8];
  v25 = *(unsigned long *)&a1[0x10];
  v26 = v15 >> 0x38;
  v31 = v26 >> 1;
  v27 = v15 & v25;
  v2 = (unsigned char *)(v29 + v27);
  v37 = *v2;
  v38 = v2[1];
  v39 = v2[2];
  v40 = v2[3];
  v41 = v2[4];
  v42 = v2[5];
  v43 = v2[6];
  v44 = v2[7];
  v24 = CONCAT17(-(v44 == v31),CONCAT16(-(v43 == v31),CONCAT15(-(v42 == v31),CONCAT14(-(v41 == v31),CONCAT13(-(v40 == v31),CONCAT12(-(v39 == v31),CONCAT11(-(v38 == v31),-(v37 == v31)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v24) {
label_105eb3f4c:
      if (!(NEON_umaxv(CONCAT17(-(v44 == 0xff),CONCAT16(-(v43 == 0xff),CONCAT15(-(v42 == 0xff),CONCAT14(-(v41 == 0xff),CONCAT13(-(v40 == 0xff),CONCAT12(-(v39 == 0xff),CONCAT11(-(v38 == 0xff),-(v37 == 0xff)))))))),1) & 1)) goto label_105eb3f5c;
      if (!*(long *)&a1[0x18])
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(&a1[8],1,&a1[0x28],1);
      __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v8,&a1[0x88],v7);
      if (v8 != 0xffffffff) {
        *(unsigned long *)&a0[4] = CONCAT44(v58,v9);
        *(unsigned long *)&a0[6] = CONCAT44(v60,v59);
        *(unsigned long *)&a0[8] = v61;
        *(long *)&a0[10] = v62;
        *(unsigned long *)&v5[8] = v63;
        *(unsigned long *)v5 = (unsigned long)v10;
        *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v5;
        *(unsigned long *)&a0[0x10] = v64;
        *a0 = v8;
        a0[1] = v55;
        *(unsigned long *)&a0[2] = CONCAT44(v57,v56);
        goto label_105eb464c;
      }
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v8,&a1[0x88],CONCAT44(v57,v56));
      v47 = CONCAT44(v60,v59);
      *(unsigned long *)&v51[8] = v64;
      *(unsigned long *)v51 = v63;
      v49 = v62;
      v50 = v10;
      v19 = CONCAT44(v55,v8);
      v52 = v65;
      v45 = CONCAT44(v57,v56);
      v46 = CONCAT44(v58,v9);
      v48 = v61;
      if (!v19) goto label_105eb43dc;
      *(unsigned long *)&v14[8] = v66;
      *(unsigned long *)v14 = (unsigned long)v11;
      *(unsigned long *)&v53[8] = v68;
      *(unsigned long *)v53 = v67;
      v54 = v12[0];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
      if (!v16) {
        v16 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
        v22 = v21;
        v24 = v23;
        goto label_105eb4c2c;
      }
      *v16 = 1;
      v16[1] = 1;
      v16[5] = v47;
      v16[6] = v48;
      v16[7] = v49;
      v16[8] = (unsigned long)v50;
      v16[2] = v19;
      v16[9] = *(unsigned long *)v51;
      v16[10] = *(unsigned long *)&v51[8];
      v16[0xb] = v52;
      v16[3] = v45;
      v16[4] = v46;
      v16[0xc] = *(unsigned long *)v14;
      v16[0xd] = *(unsigned long *)&v14[8];
      v16[0xe] = *(unsigned long *)v53;
      v16[0xf] = *(unsigned long *)&v53[8];
      v16[0x10] = (unsigned long)v54;
      v22 = *(long **)&a1[8];
      v24 = *(unsigned long *)&a1[0x10];
      v15 = v24 & v15;
      v19 = *(long *)((long)v22 + v15);
      v25 = CONCAT17(-(v19 < 0),CONCAT16(-((char)((unsigned long)v19 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v19 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v19 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v19 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v19 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v19 >> 8) < '\0'),-((char)v19 < '\0'))))))));
      if (!v25) {
        v19 = 8;
        do {
          v15 = v15 + v19 & v24;
          v29 = *(long *)((long)v22 + v15);
          v25 = CONCAT17(-(v29 < 0),CONCAT16(-((char)((unsigned long)v29 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v29 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v29 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v29 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v29 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v29 >> 8) < '\0'),-((char)v29 < '\0'))))))));
          v19 += 8;
        } while (!v25);
      }
      v25 = (v25 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v25 & 0x5555555555555555) << 1;
      v25 = (v25 & 0xcccccccccccccccc) >> 2 | (v25 & 0x3333333333333333) << 2;
      v25 = (v25 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v25 & 0xf0f0f0f0f0f0f0f) << 4;
      v25 = (v25 & 0xff00ff00ff00ff00) >> 8 | (v25 & 0xff00ff00ff00ff) << 8;
      v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
      v27 = v15 + ((unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3) & v24;
      v25 = ((char *)v22)[v27];
      if ('\0' <= ((char *)v22)[v27]) {
label_105eb4c2c:
        v19 = *v22;
        v25 = CONCAT17(-(v19 < 0),CONCAT16(-((char)((unsigned long)v19 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v19 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v19 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v19 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v19 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v19 >> 8) < '\0'),-((char)v19 < '\0'))))))));
        v25 = (v25 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v25 & 0x5555555555555555) << 1;
        v25 = (v25 & 0xcccccccccccccccc) >> 2 | (v25 & 0x3333333333333333) << 2;
        v25 = (v25 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v25 & 0xf0f0f0f0f0f0f0f) << 4;
        v25 = (v25 & 0xff00ff00ff00ff00) >> 8 | (v25 & 0xff00ff00ff00ff) << 8;
        v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
        v27 = (unsigned long)LZCOUNT(v25 >> 0x20 | v25 << 0x20) >> 3;
        v25 = ((unsigned char *)v22)[v27];
      }
      ((unsigned char *)v22)[v27] = v26 >> 1;
      ((unsigned char *)v22)[(v27 - 8 & v24) + 8] = v26 >> 1;
      v22 = &v22[v27 * -3];
      v22[-3] = v20;
      v22[-2] = v6;
      v22[-1] = (long)v16;
      *(long *)v36 = *(long *)&a1[0x18] - (v25 & 1);
      *(long *)&v36[8] = *(long *)&a1[0x20] + 1;
      *(char (*)[16])&a1[0x18] = *(unsigned __int128 *)v36;
      goto label_105eb40e0;
    }
label_105eb3f18:
    v1 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v22 = (long *)(v29 + (v27 + ((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) & v25) * -0x18);
    if (v22[-2] == v6 && v22[-3] == v20) goto label_105eb40e0;
    v24 = v24 - 1 & v24;
  }
label_105eb3f5c:
  v19 += 8;
  v27 = v27 + v19 & v25;
  v2 = (unsigned char *)(v29 + v27);
  v37 = *v2;
  v38 = v2[1];
  v39 = v2[2];
  v40 = v2[3];
  v41 = v2[4];
  v42 = v2[5];
  v43 = v2[6];
  v44 = v2[7];
  v24 = CONCAT17(-(v44 == v31),CONCAT16(-(v43 == v31),CONCAT15(-(v42 == v31),CONCAT14(-(v41 == v31),CONCAT13(-(v40 == v31),CONCAT12(-(v39 == v31),CONCAT11(-(v38 == v31),-(v37 == v31)))))))) & 0x8080808080808080;
  if (v24) goto label_105eb3f18;
  goto label_105eb3f4c;
label_105eb4268:
  v28 = *(long *)(v29 + v15 * -0x20 + -8);
  v29 = *a2;
  v19 = a2[6];
  *(unsigned long *)&v14[8] = 0x2e;
  *(unsigned long *)v14 = 0x1091e3994;
  if (0 <= v19) {
    v32 = a2[7];
    *(unsigned long *)&v14[8] = 0x32;
    *(unsigned long *)v14 = 0x1091e39da;
    if (0 <= v32) {
      v33 = v17[0xe];
      v55 = 0;
      v8 = 1;
      v57 = (unsigned int)((unsigned long)v19 >> 0x20);
      v56 = (unsigned int)v19;
      v61 = 1;
      v64 = 1;
      v67 = 1;
      v69 = 1;
      v62 = v33;
      v65 = v28;
      v68 = v29;
      v70 = v32;
      *(unsigned __int128 *)v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e3dae,0x10d,&v8,5);
      if (SUB168(*(unsigned __int128 *)v5,0) & 1) { // branch-flip
        *a0 = 10;
        *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v5,8);
        if (3 <= CONCAT44(v55,v8)) {
          if ((CONCAT44(v55,v8) != 3) && (CONCAT44(v57,v56) == -1)) {
            v19 = *(long *)CONCAT44(v58,v9) + -1;
            *(long *)CONCAT44(v58,v9) = v19;
            if (!v19)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
          }
          else if (CONCAT44(v57,v56))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v58,v9),CONCAT44(v57,v56),1);
        }
        if (3 <= v61) {
          if ((v61 != 3) && (v62 == -1)) {
            v19 = *v10;
            *v10 = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
          }
          else if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v62,1);
        }
        if (3 <= v64) {
          if ((v64 != 3) && (v65 == -1)) {
            v19 = *v11;
            *v11 = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
          }
          else if (v65)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v65,1);
        }
        if (3 <= v67) {
          if ((v67 != 3) && (v68 == -1)) {
            v19 = *v12[0];
            *v12[0] = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
          }
          else if (v68)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v68,1);
        }
      }
      else {
        if (3 <= CONCAT44(v55,v8)) {
          if ((CONCAT44(v55,v8) != 3) && (CONCAT44(v57,v56) == -1)) {
            v19 = *(long *)CONCAT44(v58,v9) + -1;
            *(long *)CONCAT44(v58,v9) = v19;
            if (!v19)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
          }
          else if (CONCAT44(v57,v56))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v58,v9),CONCAT44(v57,v56),1);
        }
        if (3 <= v61) {
          if ((v61 != 3) && (v62 == -1)) {
            v19 = *v10;
            *v10 = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
          }
          else if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v62,1);
        }
        if (3 <= v64) {
          if ((v64 != 3) && (v65 == -1)) {
            v19 = *v11;
            *v11 = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
          }
          else if (v65)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v65,1);
        }
        if (3 <= v67) {
          if ((v67 != 3) && (v68 == -1)) {
            v19 = *v12[0];
            *v12[0] = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
          }
          else if (v68)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v68,1);
        }
        if (3 <= v69) {
          if ((v69 != 3) && (v70 == -1)) {
            v19 = *v13[0];
            *v13[0] = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
          }
          else if (v70)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v70,1);
        }
        if (!SUB168(*(unsigned __int128 *)v5,8)) goto label_105eb4640;
        v55 = 0;
        v57 = (unsigned int)((unsigned long)v32 >> 0x20);
        v56 = (unsigned int)v32;
        v61 = 1;
        v64 = 1;
        v67 = 1;
        v69 = 1;
        v8 = a3;
        v62 = v33;
        v65 = v28;
        v68 = v29;
        v70 = v32;
        *(unsigned __int128 *)v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[0x88],0x1091e3ebb,0x11f,&v8,5);
        if (!(SUB168(*(unsigned __int128 *)v5,0) & 1)) {
          if (3 <= CONCAT44(v55,v8)) {
            if ((CONCAT44(v55,v8) != 3) && (CONCAT44(v57,v56) == -1)) {
              v19 = *(long *)CONCAT44(v58,v9) + -1;
              *(long *)CONCAT44(v58,v9) = v19;
              if (!v19)
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
            }
            else if (CONCAT44(v57,v56))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v58,v9),CONCAT44(v57,v56),1);
          }
          if (3 <= v61) {
            if ((v61 != 3) && (v62 == -1)) {
              v19 = *v10;
              *v10 = v19 + -1;
              if (!(v19 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
            }
            else if (v62)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v62,1);
          }
          if (3 <= v64) {
            if ((v64 != 3) && (v65 == -1)) {
              v19 = *v11;
              *v11 = v19 + -1;
              if (!(v19 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
            }
            else if (v65)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v65,1);
          }
          if (3 <= v67) {
            if ((v67 != 3) && (v68 == -1)) {
              v19 = *v12[0];
              *v12[0] = v19 + -1;
              if (!(v19 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
            }
            else if (v68)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v68,1);
          }
          if (3 <= v69) {
            if ((v69 != 3) && (v70 == -1)) {
              v19 = *v13[0];
              *v13[0] = v19 + -1;
              if (!(v19 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
            }
            else if (v70)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v70,1);
          }
          if (SUB168(*(unsigned __int128 *)v5,8) != 1) {
            v55 = (unsigned long)a2 >> 0x20;
            v8 = (unsigned int)a2;
            v57 = 1;
            v56 = 0x5e65fa4;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10935983b,&v8);
            v56 = SUB164(*(unsigned __int128 *)v14,4);
            v55 = SUB164(*(unsigned __int128 *)v14,0);
            v9 = SUB164(*(unsigned __int128 *)v14,0xc);
            v57 = SUB164(*(unsigned __int128 *)v14,8);
            v59 = SUB164(*(unsigned __int128 *)v53,4);
            v58 = SUB164(*(unsigned __int128 *)v53,0);
            *a0 = 8;
            *(unsigned long *)&a0[1] = CONCAT44(v55,v8);
            *(long *)&a0[3] = SUB168(*(unsigned __int128 *)v14,4);
            *(unsigned int *)&v4[8] = v58;
            *(unsigned long *)v4 = *(unsigned long *)&v14[8];
            *(unsigned int *)&v4[0xc] = v59;
            *(char (*)[16])&a0[4] = *(unsigned __int128 *)v4;
            goto label_105eb464c;
          }
          *(char *)&a0[1] = 1;
          goto label_105eb4644;
        }
        *a0 = 10;
        *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v5,8);
        if (3 <= CONCAT44(v55,v8)) {
          if ((CONCAT44(v55,v8) != 3) && (CONCAT44(v57,v56) == -1)) {
            v19 = *(long *)CONCAT44(v58,v9) + -1;
            *(long *)CONCAT44(v58,v9) = v19;
            if (!v19)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
          }
          else if (CONCAT44(v57,v56))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v58,v9),CONCAT44(v57,v56),1);
        }
        if (3 <= v61) {
          if ((v61 != 3) && (v62 == -1)) {
            v19 = *v10;
            *v10 = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
          }
          else if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v62,1);
        }
        if (3 <= v64) {
          if ((v64 != 3) && (v65 == -1)) {
            v19 = *v11;
            *v11 = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
          }
          else if (v65)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v65,1);
        }
        if (3 <= v67) {
          if ((v67 != 3) && (v68 == -1)) {
            v19 = *v12[0];
            *v12[0] = v19 + -1;
            if (!(v19 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
          }
          else if (v68)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v68,1);
        }
      }
      if (3 <= v69) {
        if ((v69 != 3) && (v70 == -1)) {
          v19 = *v13[0];
          *v13[0] = v19 + -1;
          if (!(v19 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
        }
        else if (v70)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v70,1);
      }
      goto label_105eb464c;
    }
  }
  v55 = (unsigned long)v14 >> 0x20;
  v8 = (unsigned int)v14;
  v57 = 1;
  v56 = 0x62ff84c;
  v20 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v8);
  *a0 = 10;
  *(unsigned long *)&a0[2] = v20;
  goto label_105eb464c;
label_105eb40e0:
  v22 = &v22[-1];
  v19 = *(long *)*v22;
  if (v19 == 1)
    *(long *)*v22 = CONCAT71(v35,v34);
  v30 = (long *)*v22;
  if (v19 != 1) { // branch-flip
    v17 = (long *)__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v30[2]);
    v19 = *v30;
    *v30 = v19 + -1;
    LORelease();
    if (v19 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v22);
    }
    *v22 = (long)v17;
  }
  else if (v30[1] != 1) { // branch-flip
    *(unsigned __int128 *)v5 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x78);
    v19 = SUB168(*(unsigned __int128 *)v5,8);
    v18 = SUB168(*(unsigned __int128 *)v5,0);
    v17 = v18;
    if (v19) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,v18);
    }
    if (!v17) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v18,v19);
label_105eb43dc:
      *(long *)&a0[8] = v49;
      *(long **)&a0[10] = v50;
      *(unsigned long *)&a0[0xc] = *(unsigned long *)v51;
      *(unsigned long *)&a0[0xe] = *(unsigned long *)&v51[8];
      *(long *)&a0[0x10] = v52;
      *(unsigned long *)&v3[8] = v48;
      *(unsigned long *)v3 = v47;
      *(unsigned long *)a0 = v45;
      *(unsigned long *)&a0[2] = v46;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v3;
      goto label_105eb464c;
    }
    *v17 = 1;
    v17[1] = 1;
    v19 = v30[2];
    v29 = v30[3];
    v28 = v30[4];
    v32 = v30[5];
    v33 = v30[7];
    *(unsigned __int128 *)v5 = *(char (*)[16])&v30[8];
    v17[6] = v30[6];
    v17[7] = v33;
    *(char (*)[16])&v17[8] = *(unsigned __int128 *)v5;
    v17[2] = v19;
    v17[3] = v29;
    v17[4] = v28;
    v17[5] = v32;
    *(unsigned __int128 *)v5 = *(char (*)[16])&v30[10];
    *(unsigned __int128 *)v36 = *(char (*)[16])&v30[0xc];
    *(unsigned __int128 *)v3 = *(char (*)[16])&v30[0xe];
    v17[0x10] = v30[0x10];
    *(char (*)[16])&v17[0xc] = *(unsigned __int128 *)v36;
    *(char (*)[16])&v17[0xe] = *(unsigned __int128 *)v3;
    *(char (*)[16])&v17[10] = *(unsigned __int128 *)v5;
    *v22 = (long)v17;
    if (v30 != (long *)0xffffffffffffffff) {
      v19 = v30[1];
      v30[1] = v19 + -1;
      LORelease();
      if (v19 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x88,8);
      }
    }
  }
  else {
    *v30 = 1;
    v17 = v30;
  }
  *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
  v56 = SUB164(*(unsigned __int128 *)v5,8);
  v55 = SUB164(*(unsigned __int128 *)v5,4);
  v8 = SUB164(*(unsigned __int128 *)v5,0);
  v20 = *(unsigned long *)((long)a2 + 0x15);
  *(char *)&v58 = (char)((unsigned long)v20 >> 0x38);
  v9 = (unsigned int)((unsigned long)v20 >> 0x18);
  *(char *)&v57 = SUB161(*(unsigned __int128 *)v5,0xc);
  v57._1_3_ = (undefined3)v20;
  if (v17[5]) {
    v27 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v17[6],&a2[1]);
    v19 = 0;
    v29 = v17[2];
    v25 = v17[3];
    v26 = v27 >> 0x39;
    v27 &= v25;
    v20 = *(unsigned long *)(v29 + v27);
    v24 = CONCAT17(-((unsigned char)((unsigned long)v20 >> 0x38) == v26),CONCAT16(-((unsigned char)((unsigned long)v20 >> 0x30) == v26),CONCAT15(-((unsigned char)((unsigned long)v20 >> 0x28) == v26),CONCAT14(-((unsigned char)((unsigned long)v20 >> 0x20) == v26),CONCAT13(-((unsigned char)((unsigned long)v20 >> 0x18) == v26),CONCAT12(-((unsigned char)((unsigned long)v20 >> 0x10) == v26),CONCAT11(-((unsigned char)((unsigned long)v20 >> 8) == v26),-((unsigned char)v20 == v26))))))));
    while( true ) {
      v24 &= 0x8080808080808080;
      if (v24) {
        if (v8 & 1) { // branch-flip
          do {
            v15 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
            v15 = (v15 & 0xffff0000ffff0000) >> 0x10 | (v15 & 0xffff0000ffff) << 0x10;
            v15 = v27 + ((unsigned long)LZCOUNT(v15 >> 0x20 | v15 << 0x20) >> 3) & v25;
            v28 = v29 + v15 * -0x20;
            if ((*(char *)(v28 + -0x20) == (char)v8) && (CONCAT17((char)v9,CONCAT43(v57,SUB43(v56,1))) == *(long *)(v28 + -0x17) && CONCAT17((char)v56,CONCAT43(v55,SUB43(v8,1))) == *(long *)(v28 + -0x1f))) goto label_105eb4268;
            v24 = v24 - 1 & v24;
          } while (v24);
        }
        else {
          do {
            v15 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
            v15 = (v15 & 0xffff0000ffff0000) >> 0x10 | (v15 & 0xffff0000ffff) << 0x10;
            v15 = v27 + ((unsigned long)LZCOUNT(v15 >> 0x20 | v15 << 0x20) >> 3) & v25;
            v28 = v29 + v15 * -0x20;
            if ((unsigned int)*(unsigned char *)(v28 + -0x20) == (v8 & 0xff)) {
              if ((CONCAT17((char)v56,CONCAT43(v55,SUB43(v8,1))) == *(long *)(v28 + -0x1f) && CONCAT17((char)v9,CONCAT43(v57,SUB43(v56,1))) == *(long *)(v28 + -0x17)) && CONCAT13((char)v58,SUB43(v9,1)) == *(int *)(v28 + -0xf)) goto label_105eb4268;
            }
            v24 = v24 - 1 & v24;
          } while (v24);
        }
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v20 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v20 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v20 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v20 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v20 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v20 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v20 >> 8) == '\xff'),-((char)v20 == '\xff')))))))),1) & 1) break;
      v19 += 8;
      v27 = v27 + v19 & v25;
      v20 = *(unsigned long *)(v29 + v27);
      v24 = CONCAT17(-((unsigned char)((unsigned long)v20 >> 0x38) == v26),CONCAT16(-((unsigned char)((unsigned long)v20 >> 0x30) == v26),CONCAT15(-((unsigned char)((unsigned long)v20 >> 0x28) == v26),CONCAT14(-((unsigned char)((unsigned long)v20 >> 0x20) == v26),CONCAT13(-((unsigned char)((unsigned long)v20 >> 0x18) == v26),CONCAT12(-((unsigned char)((unsigned long)v20 >> 0x10) == v26),CONCAT11(-((unsigned char)((unsigned long)v20 >> 8) == v26),-((unsigned char)v20 == v26))))))));
    }
  }
label_105eb4640:
  *(char *)&a0[1] = 0;
label_105eb4644:
  *a0 = 0xffffffff;
label_105eb464c:
  if (*a1 == '\x01') {
    *a1 = v34;
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
  return;
}
