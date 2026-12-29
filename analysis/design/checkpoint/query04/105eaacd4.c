// Generated c pseudocode; not original source.
// Address: 0x105eaacd4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend40history_checkpoint_proof_covers_delta_idB9_(unsigned int *a0,long a1,unsigned long a2,long *a3,long *a4) // return-dupe x5
{
  unsigned long v1; // x11 | x13
  unsigned long v2; // x25
  char v3 [16]; // q0 | stack - 0x1c0
  long *v4; // stack - 0x1e8 | x23 | x8
  unsigned int v5; // stack - 0x17f | stack - 0x180 | w8
  long *v6; // stack - 0x1e8 | x23 | x8
  long v7; // stack - 0x1e0 | x8 | x9
  long v8; // stack - 0x1d8 | x10 | x9
  long v9; // stack - 0x78 | x1
  long *v10; // stack - 0x1a8 | x10 | x9
  long *v11; // stack - 0x1a8 | stack - 0x1d0 | x8 | x9
  unsigned int v12; // stack - 0x170 | stack - 0x173
  long *v13; // d2 | stack - 0x150 | x8
  long *v14 [2]; // stack - 0x130 | x8
  long *v15 [2]; // stack - 0x110 | x8
  long *v16 [2]; // stack - 0xf0 | x8
  long *v17 [2]; // stack - 0xd0 | x8
  long *v18 [2]; // stack - 0xb0 | x8
  long *v19 [2]; // stack - 0x90 | x8
  long *v20 [2]; // stack - 0x70 | x8
  long v21; // tmp_ldxn | x1 | x24 | x8 | x9
  unsigned long v22; // x0 | x10 | x12
  unsigned char v23; // b0 | d0 | h0 | s0 | w8
  long v24; // stack - 0x138 | stack - 0x98 | x22 | x9
  long v25; // x9
  unsigned long v26; // x12 | x14
  long v27; // stack - 0x158 | stack - 0xb8 | x13 | x15 | x26
  long v28; // x13 | x15
  char v29 [16]; // d2 | q0 | q2 | stack - 0x180
  char v30 [16]; // d2 | q2
  char v31 [16]; // d2 | q2
  char v32 [16]; // d2 | q2
  void *v33; // stack - 0x1a0 | stack - 0x1c8 | x8
  unsigned long v34; // stack - 0x188 | stack - 0x1b0 | x10
  void *v35; // stack - 0x1a0 | x8
  long *v36; // stack - 0x198 | stack - 0x1c0 | x11 | x8
  void *v37; // stack - 0x190 | stack - 0x1b8 | x9
  unsigned long v38; // stack - 0x188 | x10
  unsigned int v39; // stack - 0x17c | w10
  char v40; // stack - 0x178
  unsigned int v41; // stack - 0x177
  int v42; // stack - 0x16f | w0
  undefined3 v43; // stack - 0x16b
  unsigned long v44; // q0 | stack - 0x168
  unsigned long v45; // d1 | stack - 0x160 | x8
  long v46; // q1 | stack - 0x158 | stack - 0xb8 | x1 | x26
  unsigned long v47; // q2 | stack - 0x148
  unsigned long v48; // stack - 0x140 | x8 | x9
  long v49; // stack - 0x138 | stack - 0x98 | x1 | x22
  unsigned long v50; // stack - 0x120 | x8
  long v51; // stack - 0x118 | stack - 0x1e0 | x1 | x9
  unsigned long v52; // stack - 0x100 | x8
  long v53; // stack - 0x1d8 | stack - 0xf8 | x1 | x10
  unsigned long v54; // stack - 0xe0 | x8
  long v55; // stack - 0x178 | stack - 0xd8 | x1 | x8
  unsigned long v56; // stack - 0xc0 | x8
  long v57; // stack - 0x158 | stack - 0xb8 | x1 | x26
  unsigned long v58; // stack - 0xa0 | x8
  long v59; // stack - 0x138 | stack - 0x98 | x1 | x22
  unsigned long v60; // stack - 0x80 | x8
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v5,a1,a2);
  if (v5 != 0xffffffff) {
    *(unsigned long *)&a0[4] = CONCAT35(v43,CONCAT41(v42,((char *)&v12)[3]));
    *(unsigned long *)&a0[6] = v44;
    *(unsigned long *)&a0[8] = v45;
    *(long *)&a0[10] = v46;
    *(long **)&a0[0xc] = v13;
    *(unsigned long *)&a0[0xe] = v47;
    *(unsigned long *)&a0[0x10] = v48;
    *a0 = v5;
    a0[1] = v39;
    *(unsigned long *)&a0[2] = CONCAT35((undefined3)v12,CONCAT41(v41,v40));
    return;
  }
  v4 = (long *)CONCAT35((undefined3)v12,CONCAT41(v41,v40));
  *(unsigned __int128 *)v29 = *(char (*)[16])&a3[1];
  v41 = SUB164(*(unsigned __int128 *)v29,9);
  v40 = SUB161(*(unsigned __int128 *)v29,8);
  v39 = SUB164(*(unsigned __int128 *)v29,4);
  v5 = SUB164(*(unsigned __int128 *)v29,0);
  v42 = (unsigned long)*(unsigned long *)((long)a3 + 0x15) >> 0x20;
  v12 = (unsigned int)*(unsigned long *)((long)a3 + 0x15);
  v6 = v4;
  if (v4[5]) {
    v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v4[6],&a3[1]);
    v21 = v4[2];
    v2 = v4[3];
    v23 = v22 >> 0x39;
    if (v5 & 1) { // branch-flip
      v24 = 0;
      v22 &= v2;
      *(unsigned long *)v30 = *(unsigned long *)(v21 + v22);
      *(unsigned long *)&v30[8] = 0;
      v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v30 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v30 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v30 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v30 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v30 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v30 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v30 >> 8) == v23),-((unsigned char)*(unsigned long *)v30 == v23)))))))) & 0x8080808080808080;
label_105eaadb4:
      if (v1) {
        v26 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
        v26 = v22 + ((unsigned long)LZCOUNT(v26 >> 0x20 | v26 << 0x20) >> 3) & v2;
        v27 = v21 + v26 * -0x20;
        if (((unsigned int)*(unsigned char *)(v27 + -0x20) == (v5 & 0xff)) && (CONCAT44(v12,v41) == *(long *)(v27 + -0x17) && CONCAT17(v40,CONCAT43(v39,SUB43(v5,1))) == *(long *)(v27 + -0x1f))) goto label_105eaaee0;
        v1 = v1 - 1 & v1;
        goto label_105eaadb4;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v30,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v30,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v30,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v30,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v30,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v30,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v30,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v30,0) == '\xff')))))))),1) & 1)) {
        v24 += 8;
        v22 = v22 + v24 & v2;
        *(unsigned long *)v30 = *(unsigned long *)(v21 + v22);
        *(unsigned long *)&v30[8] = 0;
        v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v30 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v30 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v30 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v30 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v30 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v30 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v30 >> 8) == v23),-((unsigned char)*(unsigned long *)v30 == v23)))))))) & 0x8080808080808080;
        goto label_105eaadb4;
      }
    }
    else {
      v24 = 0;
      v22 &= v2;
      *(unsigned long *)v29 = *(unsigned long *)(v21 + v22);
      *(unsigned long *)&v29[8] = 0;
      v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v23),-((unsigned char)*(unsigned long *)v29 == v23)))))))) & 0x8080808080808080;
label_105eaae48:
      if (v1) {
        v26 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
        v26 = v22 + ((unsigned long)LZCOUNT(v26 >> 0x20 | v26 << 0x20) >> 3) & v2;
        v27 = v21 + v26 * -0x20;
        if (((unsigned int)*(unsigned char *)(v27 + -0x20) == (v5 & 0xff)) && ((CONCAT17(v40,CONCAT43(v39,SUB43(v5,1))) == *(long *)(v27 + -0x1f) && CONCAT44(v12,v41) == *(long *)(v27 + -0x17)) && v42 == *(int *)(v27 + -0xf))) goto label_105eaaee0;
        v1 = v1 - 1 & v1;
        goto label_105eaae48;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v29,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v29,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v29,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v29,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v29,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v29,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v29,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v29,0) == '\xff')))))))),1) & 1)) {
        v24 += 8;
        v22 = v22 + v24 & v2;
        *(unsigned long *)v29 = *(unsigned long *)(v21 + v22);
        *(unsigned long *)&v29[8] = 0;
        v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v23),-((unsigned char)*(unsigned long *)v29 == v23)))))))) & 0x8080808080808080;
        goto label_105eaae48;
      }
    }
  }
  goto label_105eab05c;
label_105eab0b0:
  v7 = *(long *)(v21 + v26 * -0x20 + -8);
  v8 = *a4;
  v10 = &v7;
  v36 = &v8;
  v35 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
  v37 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x10935e10a,&v10);
  v55 = v6[0xe];
  v39 = 0;
  v5 = 1;
  v12._0_3_ = (undefined3)((unsigned long)v55 >> 0x28);
  v41 = (unsigned int)((unsigned long)v55 >> 8);
  v40 = (char)v55;
  v45 = 1;
  v48 = 1;
  v50 = 1;
  v51 = v7;
  v52 = 1;
  v53 = v8;
  v54 = 1;
  v56 = 1;
  v58 = 1;
  v60 = 3;
  v46 = v27;
  v49 = v24;
  v57 = v27;
  v59 = v24;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v10,a1 + 0x88,0x1091fa155,0x1e3,&v5,9,1);
  if (v10 == (long *)0xffffffffffffffff) {
    *a0 = 10;
    *(void **)&a0[2] = v35;
    if (3 <= CONCAT44(v39,v5)) {
      if (CONCAT44(v39,v5) != 3) { // branch-flip
        v21 = CONCAT35((undefined3)v12,CONCAT41(v41,v40));
        if (v21 == -1) {
          v4 = (long *)CONCAT35(v43,CONCAT41(v42,((char *)&v12)[3]));
          v21 = *v4 + -1;
          *v4 = v21;
          if (!v21)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_((long)&v12 + 3);
          goto label_105eab418;
        }
      }
      else {
        v21 = CONCAT35((undefined3)v12,CONCAT41(v41,v40));
      }
      if (v21)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v43,CONCAT41(v42,((char *)&v12)[3])),v21,1);
    }
label_105eab418:
    if (3 <= v45) {
      if ((v45 != 3) && (v46 == -1)) {
        v21 = *v13;
        *v13 = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
      }
      else if (v46)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v46,1);
    }
    if (3 <= v48) {
      if ((v48 != 3) && (v49 == -1)) {
        v21 = *v14[0];
        *v14[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
      }
      else if (v49)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v49,1);
    }
    if (3 <= v50) {
      if ((v50 != 3) && (v51 == -1)) {
        v21 = *v15[0];
        *v15[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
      }
      else if (v51)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0],v51,1);
    }
    if (3 <= v52) {
      if ((v52 != 3) && (v53 == -1)) {
        v21 = *v16[0];
        *v16[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v16);
      }
      else if (v53)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[0],v53,1);
    }
    if (3 <= v54) {
      if ((v54 != 3) && (v55 == -1)) {
        v21 = *v17[0];
        *v17[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v17);
      }
      else if (v55)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[0],v55,1);
    }
    if (3 <= v56) {
      if ((v56 != 3) && (v57 == -1)) {
        v21 = *v18[0];
        *v18[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v18);
      }
      else if (v57)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18[0],v57,1);
    }
    if (3 <= v58) {
      if ((v58 != 3) && (v59 == -1)) {
        v21 = *v19[0];
        *v19[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v19);
      }
      else if (v59)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[0],v59,1);
    }
    if (3 <= v60) {
      if ((v60 != 3) && (v9 == -1)) {
        v21 = *v20[0];
        *v20[0] = v21 + -1;
        if (!(v21 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v20);
      }
      else if (v9) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20[0],v9,1);
        v21 = *v6;
        *v6 = v21 + -1;
        LORelease();
        if (v21 != 1)
          return;
        DataMemoryBarrier(2,1); // return-dupe
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v6);
        return;
      }
    }
    v21 = *v6;
    *v6 = v21 + -1;
    LORelease();
    if (v21 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v6);
    return;
  }
  *(unsigned long *)&v3[8] = (unsigned long)v37;
  *(unsigned long *)v3 = (unsigned long)v36;
  v34 = v38;
  v11 = v10;
  v33 = v35;
  *(bool *)&a0[1] = v36 != NULL;
  *a0 = 0xffffffff;
  v21 = *(long *)v37;
  *(long *)v37 = v21 + -1;
  if (!(v21 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v3[8]);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v11);
  if (v11)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,(long)v11 * 0x28,8);
  if (3 <= CONCAT44(v39,v5)) {
    if (CONCAT44(v39,v5) != 3) { // branch-flip
      v21 = CONCAT35((undefined3)v12,CONCAT41(v41,v40));
      if (v21 == -1) {
        v4 = (long *)CONCAT35(v43,CONCAT41(v42,((char *)&v12)[3]));
        v21 = *v4 + -1;
        *v4 = v21;
        if (!v21)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_((long)&v12 + 3);
        goto label_105eab224;
      }
    }
    else {
      v21 = CONCAT35((undefined3)v12,CONCAT41(v41,v40));
    }
    if (v21)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v43,CONCAT41(v42,((char *)&v12)[3])),v21,1);
  }
label_105eab224:
  if (3 <= v45) {
    if ((v45 != 3) && (v46 == -1)) {
      v21 = *v13;
      *v13 = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v13);
    }
    else if (v46)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v46,1);
  }
  if (3 <= v48) {
    if ((v48 != 3) && (v49 == -1)) {
      v21 = *v14[0];
      *v14[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
    }
    else if (v49)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v49,1);
  }
  if (3 <= v50) {
    if ((v50 != 3) && (v51 == -1)) {
      v21 = *v15[0];
      *v15[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
    }
    else if (v51)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0],v51,1);
  }
  if (3 <= v52) {
    if ((v52 != 3) && (v53 == -1)) {
      v21 = *v16[0];
      *v16[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v16);
    }
    else if (v53)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[0],v53,1);
  }
  if (3 <= v54) {
    if ((v54 != 3) && (v55 == -1)) {
      v21 = *v17[0];
      *v17[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v17);
    }
    else if (v55)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[0],v55,1);
  }
  if (3 <= v56) {
    if ((v56 != 3) && (v57 == -1)) {
      v21 = *v18[0];
      *v18[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v18);
    }
    else if (v57)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18[0],v57,1);
  }
  if (3 <= v58) {
    if ((v58 != 3) && (v59 == -1)) {
      v21 = *v19[0];
      *v19[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v19);
    }
    else if (v59)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[0],v59,1);
  }
  if (3 <= v60) {
    if ((v60 != 3) && (v9 == -1)) {
      v21 = *v20[0];
      *v20[0] = v21 + -1;
      if (!(v21 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v20);
    }
    else if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20[0],v9,1);
  }
  v21 = *v6;
  *v6 = v21 + -1;
  LORelease();
  if (v21 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v6);
  return;
label_105eaaee0:
  v27 = *(long *)(v21 + v26 * -0x20 + -8);
  v24 = *a3;
  *(unsigned __int128 *)v29 = *(char (*)[16])&a4[1];
  v41 = SUB164(*(unsigned __int128 *)v29,9);
  v40 = SUB161(*(unsigned __int128 *)v29,8);
  v39 = SUB164(*(unsigned __int128 *)v29,4);
  v5 = SUB164(*(unsigned __int128 *)v29,0);
  v42 = (unsigned long)*(unsigned long *)((long)a4 + 0x15) >> 0x20;
  v12 = (unsigned int)*(unsigned long *)((long)a4 + 0x15);
  v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v4[6],&a4[1]);
  v23 = v22 >> 0x39;
  if (v5 & 1) { // branch-flip
    v25 = 0;
    v22 &= v2;
    *(unsigned long *)v31 = *(unsigned long *)(v21 + v22);
    *(unsigned long *)&v31[8] = 0;
    v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v31 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v31 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v31 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v31 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v31 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v31 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v31 >> 8) == v23),-((unsigned char)*(unsigned long *)v31 == v23)))))))) & 0x8080808080808080;
label_105eaaf3c:
    if (v1) {
      v26 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
      v26 = v22 + ((unsigned long)LZCOUNT(v26 >> 0x20 | v26 << 0x20) >> 3) & v2;
      v28 = v21 + v26 * -0x20;
      if (((unsigned int)*(unsigned char *)(v28 + -0x20) == (v5 & 0xff)) && (CONCAT44(v12,v41) == *(long *)(v28 + -0x17) && CONCAT17(v40,CONCAT43(v39,SUB43(v5,1))) == *(long *)(v28 + -0x1f))) goto label_105eab0b0;
      v1 = v1 - 1 & v1;
      goto label_105eaaf3c;
    }
    if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v31,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v31,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v31,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v31,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v31,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v31,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v31,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v31,0) == '\xff')))))))),1) & 1)) {
      v25 += 8;
      v22 = v22 + v25 & v2;
      *(unsigned long *)v31 = *(unsigned long *)(v21 + v22);
      *(unsigned long *)&v31[8] = 0;
      v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v31 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v31 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v31 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v31 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v31 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v31 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v31 >> 8) == v23),-((unsigned char)*(unsigned long *)v31 == v23)))))))) & 0x8080808080808080;
      goto label_105eaaf3c;
    }
  }
  else {
    v25 = 0;
    v22 &= v2;
    *(unsigned long *)v32 = *(unsigned long *)(v21 + v22);
    *(unsigned long *)&v32[8] = 0;
    v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v32 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v32 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v32 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v32 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v32 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v32 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v32 >> 8) == v23),-((unsigned char)*(unsigned long *)v32 == v23)))))))) & 0x8080808080808080;
label_105eaafd0:
    if (v1) {
      v26 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
      v26 = v22 + ((unsigned long)LZCOUNT(v26 >> 0x20 | v26 << 0x20) >> 3) & v2;
      v28 = v21 + v26 * -0x20;
      if (((unsigned int)*(unsigned char *)(v28 + -0x20) == (v5 & 0xff)) && ((CONCAT17(v40,CONCAT43(v39,SUB43(v5,1))) == *(long *)(v28 + -0x1f) && CONCAT44(v12,v41) == *(long *)(v28 + -0x17)) && v42 == *(int *)(v28 + -0xf))) goto label_105eab0b0;
      v1 = v1 - 1 & v1;
      goto label_105eaafd0;
    }
    if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v32,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v32,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v32,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v32,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v32,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v32,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v32,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v32,0) == '\xff')))))))),1) & 1)) {
      v25 += 8;
      v22 = v22 + v25 & v2;
      *(unsigned long *)v32 = *(unsigned long *)(v21 + v22);
      *(unsigned long *)&v32[8] = 0;
      v1 = CONCAT17(-((unsigned char)(*(unsigned long *)v32 >> 0x38) == v23),CONCAT16(-((unsigned char)(*(unsigned long *)v32 >> 0x30) == v23),CONCAT15(-((unsigned char)(*(unsigned long *)v32 >> 0x28) == v23),CONCAT14(-((unsigned char)(*(unsigned long *)v32 >> 0x20) == v23),CONCAT13(-((unsigned char)(*(unsigned long *)v32 >> 0x18) == v23),CONCAT12(-((unsigned char)(*(unsigned long *)v32 >> 0x10) == v23),CONCAT11(-((unsigned char)(*(unsigned long *)v32 >> 8) == v23),-((unsigned char)*(unsigned long *)v32 == v23)))))))) & 0x8080808080808080;
      goto label_105eaafd0;
    }
  }
label_105eab05c:
  *(char *)&a0[1] = 0;
  *a0 = 0xffffffff;
  v21 = *v4;
  *v4 = v21 + -1;
  LORelease();
  if (v21 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v6);
  return;
}
