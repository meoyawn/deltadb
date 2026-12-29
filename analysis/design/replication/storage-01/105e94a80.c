// Generated c pseudocode; not original source.
// Address: 0x105e94a80; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend31history_replication_outbox_sizeB9_(unsigned long *a0,long a1,unsigned long a2) // return-dupe x2
{
  char v1 [16]; // d2 | d3 | q2 | q3 | q4 | stack - 0x128 | stack - 0x130 | stack - 0xc9 | stack - 0xd0 | stack - 0xd4 | stack - 0xd8 | x1 | x8
  unsigned long v2; // x27
  unsigned long v3; // x28
  unsigned long v4; // stack - 0x168 | x8 | x9
  unsigned long v5; // stack - 0x170 | x10 | x8
  unsigned long v6; // stack - 0x178 | x8
  unsigned long v7; // x22
  char v8 [8]; // q0 | stack - 0x148 | stack - 0xb9 | stack - 0xc0 | stack - 0xc1 | stack - 0xc8 | x8
  char v9 [16]; // q3 | stack - 0x120 | stack - 0xb9 | stack - 0xc0 | stack - 0xc1 | stack - 0xc8
  char v10 [16]; // q0 | stack - 0x110 | stack - 0xa9 | stack - 0xb0 | stack - 0xb1 | stack - 0xb8
  char v11 [16]; // q0 | stack - 0x110 | stack - 0xa9 | stack - 0xb0 | stack - 0xb1 | stack - 0xb8
  char v12 [16]; // q0 | stack - 0x99 | stack - 0xa0 | stack - 0xa1 | stack - 0xa8 | x1:x0
  char v13 [16]; // q0 | stack - 0x99 | stack - 0xa0 | stack - 0xa1 | stack - 0xa8
  char v14 [16]; // q1 | stack - 0x100 | stack - 0x99 | stack - 0xa0 | stack - 0xa1 | stack - 0xa8
  long *v15; // stack - 0x150 | x22 | x8
  unsigned int v16; // stack - 0xd4
  int v17; // stack - 0xd8 | w8
  long *v18 [2]; // stack - 0x140 | x8
  long v19; // stack - 0x158 | x8 | x9
  long *v20; // stack - 0x160 | x8
  unsigned long v21; // stack - 0x80
  undefined7 v22; // stack - 0xd0
  long *v23 [6]; // stack - 0x120 | x0 | x8
  long v24; // stack - 0x128 | tmp_ldxn | x1 | x24 | x8 | x9
  long v25; // x1 | x24
  unsigned long v26; // x2 | x26
  unsigned long v27; // x25
  long *v28; // stack - 0x120 | stack - 0x150 | x0 | x22 | x8
  char v29 [16]; // q2 | stack - 0x90 | stack - 0x98 | stack - 0xf0 | x8
  unsigned int v30; // stack - 0xd4 | w8 | w9
  char v31; // stack - 0xc9
  undefined7 v32; // stack - 0xc8
  char v33; // stack - 0xc1
  undefined7 v34; // stack - 0xc0
  char v35; // stack - 0xb9
  undefined7 v36; // stack - 0xb8
  char v37; // stack - 0xb1
  undefined7 v38; // stack - 0xb0
  char v39; // stack - 0xa9
  undefined7 v40; // stack - 0xa8
  char v41; // stack - 0xa1
  undefined7 v42; // stack - 0xa0
  char v43; // stack - 0x99
  unsigned long v44; // q2 | q4 | stack - 0x108 | stack - 0x98 | stack - 0xf0 | x10 | x11 | x8
  unsigned long v45; // stack - 0x90
  char v46; // stack - 0x88 | w8
  unsigned int v47; // stack - 0x87 | w9
  undefined3 v48; // stack - 0x83
  unsigned long v49; // stack - 0x78
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v17,a1,a2);
  if (v17 != -1) {
    a0[3] = CONCAT17(v33,v32);
    a0[4] = CONCAT17(v35,v34);
    a0[5] = CONCAT17(v37,v36);
    a0[6] = CONCAT17(v39,v38);
    a0[7] = CONCAT17(v41,v40);
    a0[8] = CONCAT17(v43,v42);
    a0[9] = v44;
    *(int *)&a0[1] = v17;
    ((unsigned int *)a0)[3] = v30;
    a0[2] = CONCAT17(v31,v22);
    *a0 = 2;
    return;
  }
  v20 = (long *)CONCAT17(v31,v22);
  *(unsigned long *)&v1[8] = v20[0xe];
  *(unsigned long *)v1 = 1;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v17,a1 + 0x88,0x1091f7ce3,0x28e,v1,1,1);
  v19 = CONCAT44(v30,v17);
  v28 = (long *)CONCAT17(v31,v22);
  if (v19 != -1) { // branch-flip
    v8[7] = v33;
    memcpy(&v8,&v32,7);
    memcpy(&v8[8],&v34,7);
    v8[0xf] = v35;
    if (3 <= (unsigned long)*(unsigned long *)v1) {
      if ((*(unsigned long *)v1 != 3) && (*(unsigned long *)&v1[8] == -1)) {
        v24 = *v23[0];
        *v23[0] = v24 + -1;
        if (!(v24 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v23);
      }
      else if (*(unsigned long *)&v1[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[0],*(unsigned long *)&v1[8],1);
    }
    v16 = v30;
    v15 = v28;
    if ((*(unsigned long *)v8) && (v28)) {
      *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v28,0x1091e2a4b,0x11);
      v25 = SUB168(*(unsigned __int128 *)v12,8);
      v24 = v25;
      if (SUB168(*(unsigned __int128 *)v12,0) & 1) goto label_105e94bec;
      v21 = 0x1091e2a5c;
      v49 = 0x25;
      if (0 <= v25) { // branch-flip
        __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v17,v15,0x10776b8d0,0x10);
        if (CONCAT44(v30,v17) != 2) { // branch-flip
          if (CONCAT44(v30,v17) != 1) // branch-flip
            v26 = 0;
          else {
            __RNCNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionENtB7_14StorageBackend31history_replication_outbox_size0Bb_(&v17,CONCAT17(v31,v22));
            v27 = CONCAT17(v31,v22);
            *(unsigned long *)&v1[8] = CONCAT17(v37,v36);
            *(unsigned long *)v1 = CONCAT17(v35,v34);
            if (v17 != -1) {
              a0[6] = CONCAT17(v39,v38);
              a0[7] = CONCAT17(v41,v40);
              a0[8] = CONCAT17(v43,v42);
              a0[9] = v44;
              a0[1] = CONCAT44(v30,v17);
              a0[2] = CONCAT17(v31,v22);
              a0[3] = CONCAT17(v33,v32);
              a0[4] = CONCAT17(v35,v34);
              a0[5] = CONCAT17(v37,v36);
              goto label_105e94d64;
            }
            v26 = 1;
          }
          *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v15,0x1091e2a81,0x17);
          v24 = SUB168(*(unsigned __int128 *)v12,8);
          if (SUB168(*(unsigned __int128 *)v12,0) & 1) { // branch-flip
label_105e94bec:
            *(unsigned int *)&a0[1] = 10;
            a0[2] = v24;
          }
          else {
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v17,v24,0x1091e2a98,0x2b);
            if (v17 == -1) {
              v2 = CONCAT17(v31,v22);
              *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v15,0x1091e2ac3,0x14);
              v24 = SUB168(*(unsigned __int128 *)v12,8);
              if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e94bec;
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v17,v24,0x1091e2ad7,0x2b);
              if (v17 == -1) {
                v3 = CONCAT17(v31,v22);
                *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v15,0x1091e2b02,0x16);
                v24 = SUB168(*(unsigned __int128 *)v12,8);
                if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e94bec;
                __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v17,v24,0x1091e2b18,0x2a);
                if (v17 == -1) {
                  v4 = CONCAT17(v31,v22);
                  *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v15,0x1091e2b42,0x1a);
                  v24 = SUB168(*(unsigned __int128 *)v12,8);
                  if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e94bec;
                  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v17,v24,0x1091e2b5c,0x2e);
                  if (v17 == -1) {
                    v5 = CONCAT17(v31,v22);
                    *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v15,0x1091e2b8a,0x13);
                    v24 = SUB168(*(unsigned __int128 *)v12,8);
                    if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e94bec;
                    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v17,v24,0x1091e2b9d,0x2a);
                    if (v17 == -1) {
                      v6 = CONCAT17(v31,v22);
                      *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v15,0x1091f7117,0x11);
                      v24 = SUB168(*(unsigned __int128 *)v12,8);
                      if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e94bec;
                      __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v17,v24,0x1091f7128,0x25);
                      if (v17 == -1) {
                        v7 = CONCAT17(v31,v22);
                        __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42prepared_history_replication_pack_metadataB9_(&v17,a1,a2);
                        if (v46 != '\xfe') {
                          v11[7] = v37;
                          memcpy(&v11,&v36,7);
                          memcpy(&v11[8],&v38,7);
                          v11[0xf] = v39;
                          v14[7] = v41;
                          memcpy(&v14,&v40,7);
                          memcpy(&v14[8],&v42,7);
                          v14[0xf] = v43;
                          *(unsigned long *)&v29[8] = v45;
                          *(unsigned long *)v29 = v44;
                          *(unsigned int *)&v1[4] = v30;
                          *(unsigned int *)v1 = v17;
                          memcpy(&v1[8],&v22,7);
                          v1[0xf] = v31;
                          v9[7] = v33;
                          memcpy(&v9,&v32,7);
                          memcpy(&v9[8],&v34,7);
                          v9[0xf] = v35;
                          *(unsigned int *)((long)a0 + 0x61) = v47;
                          ((unsigned int *)a0)[0x19] = CONCAT31(v48,((char *)&v47)[3]);
                          *(char (*)[16])&a0[6] = *(unsigned __int128 *)v11;
                          *(char (*)[16])&a0[8] = *(unsigned __int128 *)v14;
                          *(char (*)[16])&a0[10] = *(unsigned __int128 *)v29;
                          *(char (*)[16])&a0[2] = *(unsigned __int128 *)v1;
                          *(char (*)[16])&a0[4] = *(unsigned __int128 *)v9;
                          *a0 = v26;
                          a0[1] = v27;
                          *(char *)&a0[0xc] = v46;
                          a0[0xd] = v25;
                          a0[0xe] = v2;
                          a0[0xf] = v3;
                          a0[0x10] = v4;
                          a0[0x11] = v5;
                          a0[0x12] = v6;
                          a0[0x13] = v7;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection11QueryResultEBH_(&v19);
                          goto label_105e94c7c;
                        }
                        v10[7] = v37;
                        memcpy(&v10,&v36,7);
                        memcpy(&v10[8],&v38,7);
                        v10[0xf] = v39;
                        *(unsigned long *)v29 = v44;
                        *(unsigned long *)&v1[8] = CONCAT17(v31,v22);
                        *(unsigned long *)v1 = CONCAT44(v30,v17);
                        a0[3] = CONCAT17(v33,v32);
                        a0[4] = CONCAT17(v35,v34);
                        *(char (*)[16])&a0[5] = *(unsigned __int128 *)v10;
                        a0[7] = CONCAT17(v41,v40);
                        a0[8] = CONCAT17(v43,v42);
                        a0[9] = v44;
                        a0[1] = CONCAT44(v30,v17);
                        a0[2] = CONCAT17(v31,v22);
                        goto label_105e94d64;
                      }
                    }
                  }
                }
              }
            }
            a0[3] = CONCAT17(v33,v32);
            a0[4] = CONCAT17(v35,v34);
            a0[5] = CONCAT17(v37,v36);
            a0[6] = CONCAT17(v39,v38);
            v13[7] = v41;
            memcpy(&v13,&v40,7);
            memcpy(&v13[8],&v42,7);
            v13[0xf] = v43;
            *(char (*)[16])&a0[7] = *(unsigned __int128 *)v13;
            a0[9] = v44;
            *(int *)&a0[1] = v17;
            ((unsigned int *)a0)[3] = v30;
            a0[2] = CONCAT17(v31,v22);
          }
        }
        else {
          *(unsigned int *)&a0[1] = 10;
          a0[2] = CONCAT17(v31,v22);
        }
      }
      else {
        *(unsigned long *)&v1[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long *)v1 = (unsigned long)&v21;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109436771,v1);
        a0[3] = CONCAT17(v33,v32);
        a0[4] = CONCAT17(v35,v34);
        a0[5] = CONCAT17(v37,v36);
        a0[6] = CONCAT17(v39,v38);
        v12[7] = v41;
        memcpy(&v12,&v40,7);
        memcpy(&v12[8],&v42,7);
        v12[0xf] = v43;
        *(char (*)[16])&a0[7] = *(unsigned __int128 *)v12;
        a0[9] = v44;
        *(unsigned int *)&a0[1] = 2;
        ((unsigned int *)a0)[3] = v30;
        a0[2] = CONCAT17(v31,v22);
      }
label_105e94d64:
      *a0 = 2;
      v24 = *v18[0] + -1;
      *v18[0] = v24;
    }
    else {
      v22 = 0;
      v30 &= 0xffffff;
      v32 = 0;
      v31 = 0;
      v34 = 0;
      v33 = 0;
      v36 = 0;
      v35 = 0;
      v38 = 0;
      v37 = 0;
      v40 = 0;
      v39 = 0;
      *(unsigned long *)((long)a0 + 0x61) = CONCAT44(v16,v17) & 0xffffffffffffff;
      *(unsigned long *)((long)a0 + 0x69) = 0;
      v42 = 0;
      v41 = 0;
      *a0 = 0;
      *(char *)&a0[0xc] = 0xff;
      *(unsigned long *)((long)a0 + 0x71) = 0;
      *(unsigned long *)((long)a0 + 0x79) = 0;
      *(unsigned long *)((long)a0 + 0x81) = 0;
      *(unsigned long *)((long)a0 + 0x89) = 0;
      *(char (*)[16])&a0[0x12] = ZEXT816(0);
      v24 = *v18[0] + -1;
      *v18[0] = v24;
    }
    if (!v24)
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v18);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v19);
    if (!v19) goto label_105e94c7c;
    v26 = 8;
    v24 = v19 * 0x28;
  }
  else {
    *(unsigned int *)&a0[1] = 10;
    a0[2] = (unsigned long)v28;
    *a0 = 2;
    if ((unsigned long)*(unsigned long *)v1 <= 2) goto label_105e94c7c;
    if ((*(unsigned long *)v1 != 3) && (*(unsigned long *)&v1[8] == -1)) {
      v24 = *v23[0];
      *v23[0] = v24 + -1;
      if (!(v24 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v23);
      goto label_105e94c7c;
    }
    if (!*(unsigned long *)&v1[8]) goto label_105e94c7c;
    v26 = 1;
    v28 = v23[0];
    v24 = *(unsigned long *)&v1[8];
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v24,v26);
label_105e94c7c:
  v24 = *v20;
  *v20 = v24 + -1;
  LORelease();
  if (v24 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v20);
    return;
  }
  return;
}
