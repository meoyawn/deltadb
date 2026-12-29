// Generated c pseudocode; not original source.
// Address: 0x105e3c6a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadataB9_(long *a0,long a1,long *a2) // return-dupe x10
{
  char v1 [16]; // q0 | stack - 0x18c | stack - 0x190 | stack - 0x194 | stack - 0x198 | stack - 0x19b
  char v2 [16]; // q0 | stack - 0x18c | stack - 0x190 | stack - 0x194 | stack - 0x198
  char v3 [16]; // q0 | stack - 0x188 | stack - 0x18c | stack - 0x194 | stack - 0x1b0
  char v4 [16]; // d2 | q0 | q2 | stack - 0x17b | stack - 0x180 | stack - 0x270 | x1:x0
  char v5 [16]; // d0 | d3 | q0 | q3 | stack - 0x16b | stack - 0x170 | stack - 0x260 | x8
  char v6 [16]; // q0 | stack - 0x100 | stack - 0x160 | stack - 0xff
  char v7 [16]; // q1 | stack - 0x150 | stack - 0xef | stack - 0xf0 | stack - 0xf8 | w8 | x8
  char v8 [16]; // q0 | stack - 0xb8 | stack - 0xc0 | x20 | x21
  int v9; // stack - 0x1a0
  int v10; // stack - 0x1a0
  unsigned int v11; // stack - 0x19c
  unsigned int v12; // stack - 0x19c
  unsigned int v13; // stack - 0x190
  int v14; // stack - 0x184
  unsigned int v15; // stack - 0x15c
  int v16; // stack - 0x1a0 | w8
  long v17; // d0 | stack - 0x210 | stack - 0x218 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | w8 | w9 | x8 | x9
  long *v18; // stack - 0x228 | x8
  char v19 [8]; // d0 | stack - 0x19c | stack - 0x1b8
  long *v20; // q0 | stack - 0x208 | stack - 0xb0 | x8
  long v21; // stack - 0x220 | stack - 0xc8 | x10 | x8 | x9
  unsigned int v22; // stack - 0x190
  undefined5 v23; // stack - 0x170
  long *v24; // stack - 0x130 | x8
  long v25; // stack - 0x100 | stack - 0x108 | x22 | x9
  char v26 [24]; // stack - 0x240
  long v27; // stack - 0x1d8 | x21 | x8
  char *v28; // stack - 0x80
  char **v29; // stack - 0x70 | x8
  unsigned long v30; // stack - 0x1f8
  unsigned long *v31; // x0
  long v32; // x0
  unsigned long v33; // stack - 0x100 | stack - 0x158 | stack - 0x1a0 | stack - 0x1d8 | stack - 0xc0 | stack - 0xf0 | tmp_ldxn | x0 | x21 | x25 | x27 | x8 | x9
  char *v34; // x0
  long v35; // d0 | d3 | stack - 0x1d0 | stack - 0x260 | stack - 0xb8 | stack - 0xf8 | x0 | x20 | x24 | x8
  long v36; // stack - 0x138 | stack - 0xc0 | x1 | x26 | x27
  long *v37; // stack - 0x180 | stack - 0x190 | stack - 0x1c8 | stack - 0xb0 | x10 | x24 | x8
  unsigned long v38; // q0 | stack - 0x100 | stack - 0x108 | stack - 0x178 | stack - 0x1d0 | x22 | x25 | x9
  char (*v39)[16]; // stack - 0x1a0 | x22 | x25
  long *v40; // q0 | q2 | x9
  long v41; // stack - 0x218 | stack - 0xc0 | x8 | x9
  long v42; // d0 | stack - 0x210 | stack - 0xb8 | x9
  long **v43; // stack - 0x200 | stack - 0xa8 | x10
  long v44; // q0 | stack - 0x198 | stack - 0x1f0 | x8
  unsigned long v45; // d1 | stack - 0x190 | stack - 0x1e8
  unsigned long v46; // q1 | stack - 0x188 | stack - 0x1e0
  long v47; // q0 | stack - 0x178 | stack - 0x1d0 | x0 | x20 | x25
  long *v48; // d1 | stack - 0x170 | stack - 0x1c8 | x8
  unsigned long v49; // q1 | stack - 0x168 | stack - 0x1c0
  unsigned long v50; // q0 | stack - 0x194 | stack - 0x1b0
  unsigned long v51; // stack - 0x18c | stack - 0x1a8 | x8
  unsigned int v52; // stack - 0x19c | w26 | w9
  unsigned int v53; // stack - 0x198
  unsigned int v54; // stack - 0x194
  unsigned int v55; // stack - 0x18c
  unsigned int v56; // stack - 0x188
  int v57; // stack - 0x184
  undefined5 v58; // stack - 0x180
  undefined3 v59; // stack - 0x17b
  undefined5 v60; // stack - 0x178
  undefined3 v61; // stack - 0x173
  undefined3 v62; // stack - 0x16b
  undefined5 v63; // stack - 0x168
  undefined3 v64; // stack - 0x163
  unsigned int v65; // stack - 0x160
  int v66; // stack - 0x15c | w9
  long v67; // stack - 0x100 | stack - 0x158 | x1 | x27
  unsigned long v68; // stack - 0x140 | x8
  long v69; // stack - 0x138 | x1 | x26
  unsigned long v70; // stack - 0x128
  unsigned long v71; // stack - 0x118
  char v72; // stack - 0x100 | w8
  undefined7 v73; // stack - 0xff
  long v74; // stack - 0xf8 | x24
  char v75; // stack - 0xf0
  undefined7 v76; // stack - 0xef
  long v77; // stack - 0xe8 | x1 | x21
  long *v78; // stack - 0xe0 | x2 | x20 | x22 | x24
  long **v79; // stack - 0xd8 | x8
  int *v80; // stack - 0xd0 | x9
  long v81; // stack - 0x218 | stack - 0xc0 | x1 | x10 | x21 | x8 | x9
  long v82; // d0 | stack - 0x220 | stack - 0xb8 | stack - 0xc8 | x10 | x20 | x8 | x9
  long *v83; // q0 | stack - 0xb0 | x10 | x8
  long **v84; // d1 | stack - 0xa8 | x10 | x8
  long v85; // q1 | stack - 0xa0
  long v86; // d0 | d2 | stack - 0x98
  long v87; // q0 | q2 | stack - 0x90
  long v88; // stack - 0x88 | x11 | x8
  unsigned long v89; // stack - 0x78
  void *v90; // stack - 0x68
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42prepared_history_replication_pack_metadataB9_(&v16);
  v33 = v67;
  v15 = v66;
  v14 = v57;
  v11 = v52;
  v9 = v16;
  if (v7[0] == '\xfe') {
    *a0 = CONCAT44(v52,v16);
    a0[1] = CONCAT44(v54,v53);
    a0[2] = CONCAT44(v55,v22);
    a0[3] = CONCAT44(v57,v56);
    a0[4] = CONCAT35(v59,v58);
    a0[5] = CONCAT35(v61,v60);
    a0[6] = CONCAT35(v62,v23);
    a0[7] = CONCAT35(v64,v63);
    a0[8] = CONCAT44(v66,v65);
    return;
  }
  if (v7[0] == '\xff') {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2f,1);
    if (v31) {
      *v31 = dat_1091df23f;
      v31[1] = dat_1091df247;
      v31[2] = dat_1091df24f;
      v31[3] = CONCAT17(dat_1091df25e,dat_1091df257);
      *(unsigned long *)((long)v31 + 0x1f) = CONCAT71(dat_1091df25f,dat_1091df25e);
      *(unsigned long *)((long)v31 + 0x27) = dat_1091df266;
      *a0 = 8;
      a0[1] = 0x2f;
      a0[2] = (long)v31;
      a0[3] = 0x2f;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2f);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v39 = (char (*)[16])&a2[3];
  v16 = (int)v39;
  v10 = v16;
  v52 = (unsigned long)v39 >> 0x20;
  v12 = v52;
  if (a2[2] == CONCAT44(v55,v22)) {
    memcpy(&v4[8],&v58,5);
    *(unsigned long *)v4 = CONCAT44(v57,v56);
    memcpy(&v4[0xd],&v59,3);
    v35 = CONCAT35(v61,v60);
    memcpy(&v5[8],&v23,5);
    *(unsigned long *)v5 = v35;
    memcpy(&v5[0xd],&v62,3);
    v37 = &a2[5];
    v40 = SUB168(*(unsigned __int128 *)v4,8);
    if ((!(((-(CONCAT44(v57,v56) == SUB168(*v39,0)) & SUB161(dat_10774e7a0,0)) + (-(v40 == SUB168(*v39,8)) & SUB161(dat_10774e7a0,4)) + (-(v35 == *v37) & SUB161(dat_10774e7a0,8)) + (-(SUB168(*(unsigned __int128 *)v5,8) == a2[6]) & SUB161(dat_10774e7a0,0xc)) ^ 0xff) & 0xf) && CONCAT35(v64,v63) == a2[7]) && (CONCAT44(v54,v53) == a2[1] && CONCAT44(v11,v9) == *a2)) {
      if (v7[0] != '\x02') { // branch-flip
        if (((v7[0] == *(char *)&a2[10]) && (v38 = CONCAT44(v66,v65), v38 == a2[8])) && (v67 == a2[9])) {
          v36 = CONCAT44(v57,v56);
          v17 = 0x1091f1ed2;
          v81 = 0x2a;
          if (0 <= v66) {
            v17 = 0x1091f1efc;
            v81 = 0x29;
            if (0 <= v67) {
              v16 = v9;
              v52 = v11;
              __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v16,a1,a2);
              if (v16 != -1) {
                a0[2] = CONCAT44(v55,v22);
                a0[3] = CONCAT44(v57,v56);
                a0[4] = CONCAT35(v59,v58);
                a0[5] = CONCAT35(v61,v60);
                a0[6] = CONCAT35(v62,v23);
                a0[7] = CONCAT35(v64,v63);
                a0[8] = CONCAT44(v66,v65);
                *(int *)a0 = v16;
                ((unsigned int *)a0)[1] = v52;
                a0[1] = CONCAT44(v54,v53);
                return;
              }
              v18 = (long *)CONCAT44(v54,v53);
              v44 = v18[0xe];
              v30 = 1;
              v27 = 1;
              v25 = 1;
              v73 = (undefined7)(v33 >> 8);
              v72 = v33;
              v28 = (char *)0x1091eb7b4;
              v89 = 0x21;
              v47 = v38;
              if (v14 < 0) {
                v29 = &v28;
                v90 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                v33 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v29);
                *(unsigned int *)a0 = 10;
                a0[1] = v33;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v25);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v27);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v30);
                v33 = *v18;
                *v18 = v33 + -1;
                LORelease();
                if (v33 != 1)
                  return;
                DataMemoryBarrier(2,1); // return-dupe
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v18);
                return;
              }
              v52 = 0;
              v16 = 1;
              v54 = (unsigned int)((unsigned long)v44 >> 0x20);
              v53 = (unsigned int)v44;
              v55 = (unsigned int)((unsigned long)v45 >> 0x20);
              v22 = (unsigned int)v45;
              v57 = (unsigned long)v46 >> 0x20;
              v56 = (unsigned int)v46;
              v59 = 0;
              v58 = 1;
              v61 = (undefined3)(v15 >> 8);
              v60 = (undefined5)v38;
              v62 = (undefined3)((unsigned long)v48 >> 0x28);
              v23 = SUB85(v48,0);
              v64 = (undefined3)((unsigned long)v49 >> 0x28);
              v63 = (undefined5)v49;
              v6[8] = v72;
              *(unsigned long *)v6 = 1;
              memcpy(&v6[9],&v73,7);
              v7[8] = v75;
              *(unsigned long *)v7 = v74;
              memcpy(&v7[9],&v76,7);
              v67 = SUB168(*(unsigned __int128 *)v6,8);
              v66 = 0;
              v65 = 1;
              v33 = a1 + 0x88;
              v68 = 1;
              v69 = v36;
              __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v17,a1 + 0x88,"SELECT delta_actor, delta_timestamp\n             FROM history_replication_outbox_entries\n             WHERE history_key = ?\n               AND entry_index BETWEEN ? AND ?\n               AND pack_sequence = ?\n             ORDER BY entry_indexreplication logical batch count mismatch..git cat-file --batch exited unexpectedly",0xf1,&v16,4,1);
              if (v17 != -1) { // branch-flip
                v42 = v82;
                v20 = v83;
                v43 = v84;
                v21 = v17;
                v41 = v81;
                if (3 <= CONCAT44(v52,v16)) {
                  if ((CONCAT44(v52,v16) != 3) && (CONCAT44(v54,v53) == -1)) {
                    v38 = *(long *)CONCAT44(v55,v22) + -1;
                    *(long *)CONCAT44(v55,v22) = v38;
                    if (!v38)
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v22);
                  }
                  else if (CONCAT44(v54,v53))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v55,v22),CONCAT44(v54,v53),1);
                }
                if (3 <= CONCAT35(v59,v58)) {
                  if ((CONCAT35(v59,v58) != 3) && (CONCAT35(v61,v60) == -1)) {
                    v38 = *(long *)CONCAT35(v62,v23) + -1;
                    *(long *)CONCAT35(v62,v23) = v38;
                    if (!v38)
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v23);
                  }
                  else if (CONCAT35(v61,v60))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v62,v23),CONCAT35(v61,v60),1);
                }
                if (3 <= CONCAT44(v66,v65)) {
                  if ((CONCAT44(v66,v65) != 3) && (v67 == -1)) {
                    v38 = *(long *)*(unsigned long *)v7;
                    *(long *)*(unsigned long *)v7 = v38 + -1;
                    if (!(v38 + -1))
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
                  }
                  else if (v67)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v7,v67,1);
                }
                if (3 <= v68) {
                  if ((v68 != 3) && (v69 == -1)) {
                    v38 = *v24;
                    *v24 = v38 + -1;
                    if (!(v38 + -1))
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v24);
                  }
                  else if (v69)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v69,1);
                }
                if (v42 != v35) { // branch-flip
                  v17 = v42;
                  v54 = 1;
                  v53 = 0x6d3c274;
                  v55 = (unsigned int)((unsigned long)&v17 >> 0x20);
                  v22 = SUB84(&v17,0);
                  v57 = 1;
                  v56 = 0x6d3c274;
                  v59 = (undefined3)((unsigned long)v37 >> 0x28);
                  v58 = SUB85(v37,0);
                  v61 = 0;
                  v60 = 0x106d3c274;
                  v16 = v10;
                  v52 = v12;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v19,0x10935a4fb,&v16);
                  v53 = SUB84(*(unsigned long *)v19,4);
                  v52 = SUB84(*(unsigned long *)v19,0);
                  v22 = (unsigned int)((unsigned long)v50 >> 0x20);
                  v54 = (unsigned int)v50;
                  v56 = (unsigned int)((unsigned long)v51 >> 0x20);
                  v55 = (unsigned int)v51;
                  *(unsigned int *)a0 = 2;
                  *(unsigned long *)((long)a0 + 4) = CONCAT44(v52,v16);
                  *(unsigned long *)((long)a0 + 0xc) = CONCAT44(v54,v53);
                  *(unsigned int *)&v3[8] = v55;
                  *(unsigned long *)v3 = v50;
                  *(unsigned int *)&v3[0xc] = v56;
                  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v3;
                  v33 = *v20;
                  *v20 = v33 + -1;
                  if (!(v33 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v20);
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v21);
                  if (v21) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v21 * 0x28,8);
                    v33 = *v18;
                    *v18 = v33 + -1;
                    LORelease();
                    if (v33 != 1)
                      return;
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v18);
                    return;
                  }
                }
                else {
                  v83 = (long *)(v41 + v35 * 0x28);
                  v17 = v41;
                  v81 = v41;
                  v82 = v21;
                  v84 = &v18;
                  __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENCNvMs2_NtB1Y_7backendINtB30_20SqliteStorageBackendNtNtB1Y_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas_0ETNtB30_13StoredDeltaIdNtNtB20_7history12DeltaBatchIdEINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtNtB1Y_5error11SqliteErrorENCINvXso_B6m_IB6k_INtB1b_3VecB5s_EB76_EINtNtNtB4_6traits7collect12FromIteratorIB6k_B5s_B76_EE9from_iterBQ_E0B7Q_EB20_(&v16,&v17);
                  v13 = v22;
                  if (v16 != -1) { // branch-flip
                    *(unsigned int *)&v2[4] = v54;
                    *(unsigned int *)v2 = v53;
                    *(unsigned int *)&v2[8] = v22;
                    *(unsigned int *)&v2[0xc] = v55;
                    a0[4] = CONCAT35(v59,v58);
                    a0[5] = CONCAT35(v61,v60);
                    a0[6] = CONCAT35(v62,v23);
                    a0[7] = CONCAT35(v64,v63);
                    a0[8] = CONCAT44(v66,v65);
                    *(char (*)[16])&a0[1] = *(unsigned __int128 *)v2;
                    a0[3] = CONCAT44(v57,v56);
                    *(int *)a0 = v16;
                    ((unsigned int *)a0)[1] = v52;
                  }
                  else {
                    v35 = CONCAT44(v54,v53);
                    v38 = CONCAT44(v55,v22);
                    v36 = CONCAT44(v57,v56);
                    __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v16,a1,a2);
                    v11 = v52;
                    if (v16 != -1) { // branch-flip
                      *(unsigned long *)((long)a0 + 0x15) = CONCAT17((char)v57,CONCAT43(v56,SUB43(v55,1)));
                      *(unsigned long *)((long)a0 + 0x1d) = CONCAT53(v58,SUB43(v57,1));
                      *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v60,v59);
                      *(unsigned long *)((long)a0 + 0x2d) = CONCAT53(v23,v61);
                      *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v63,v62);
                      *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v66,CONCAT43(v65,v64));
                      ((int *)a0)[0x11] = v66;
                      *(unsigned int *)&v1[3] = v53;
                      memcpy(&v1,(char *)&v52 + 1,3);
                      *(unsigned int *)&v1[7] = v54;
                      *(unsigned int *)&v1[0xb] = v22;
                      v1[0xf] = (char)v55;
                      *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v1;
                      *(int *)a0 = v16;
                      ((char *)a0)[4] = (char)v52;
label_105e3cddc:
                      if (v35)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v35 * 0x30,8);
                    }
                    else {
                      v37 = &v18[2];
                      v52 = v33 >> 0x20;
                      v16 = v33;
                      v54 = 1;
                      v53 = 0x993e048;
                      v55 = (unsigned int)((unsigned long)v37 >> 0x20);
                      v22 = SUB84(v37,0);
                      v57 = 0;
                      v56 = 0;
                      v71 = 0;
                      v61 = 0;
                      v60 = 0;
                      v62 = 0;
                      v23 = 0;
                      v66 = 0;
                      v65 = 0;
                      v67 = 0;
                      *(unsigned long *)&v7[8] = 0;
                      v68 = 0;
                      v24 = NULL;
                      v70 = 0;
                      if (v11 & 1) {
                        v32 = __RINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB5_9RunReader8prefetchINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1m_5slice4iter4IterTNtNtB7_7backend13StoredDeltaIdNtNtB9_7history12DeltaBatchIdEENCNvMs2_B2v_INtB2v_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas0_0EEB9_(&v16,v38,v38 + v36 * 0x30);
                        v37 = (long *)CONCAT44(v55,v22);
                        v33 = CONCAT44(v52,v16);
                        if (v32) {
                          *(unsigned int *)a0 = 10;
                          a0[1] = v32;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v16);
                          goto label_105e3cddc;
                        }
                      }
                      v55 = (unsigned int)((unsigned long)v37 >> 0x20);
                      v22 = SUB84(v37,0);
                      v52 = v33 >> 0x20;
                      v16 = v33;
                      v73 = (undefined7)(v38 >> 8);
                      v72 = v13;
                      v33 = v38 + v36 * 0x30;
                      v76 = (undefined7)(v33 >> 8);
                      v75 = (char)v33;
                      v79 = &v18;
                      v80 = &v16;
                      v25 = v38;
                      v74 = v35;
                      v77 = a1;
                      v78 = a2;
                      __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend13StoredDeltaIdNtNtB21_7history12DeltaBatchIdEENCNvMs2_B1X_INtB1X_20SqliteStorageBackendNtNtB1Z_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas1_0EB2S_INtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtNtB1Z_5error11SqliteErrorENCINvXso_B5W_IB5U_INtB1b_3VecB2S_EB6G_EINtNtNtB4_6traits7collect12FromIteratorIB5U_B2S_B6G_EE9from_iterBQ_E0B7q_EB21_(&v17,&v25);
                      if ((int)v17 != -1) { // branch-flip
                        *(unsigned long *)&v8[8] = v82;
                        *(unsigned long *)v8 = v81;
                        a0[4] = (long)v84;
                        a0[5] = v85;
                        a0[6] = v86;
                        a0[7] = v87;
                        a0[8] = v88;
                        *(int *)a0 = (int)v17;
                        ((unsigned int *)a0)[1] = ((unsigned int *)&v17)[1];
                        *(char (*)[16])&a0[1] = *(unsigned __int128 *)v8;
                        a0[3] = (long)v83;
                      }
                      else {
                        v35 = v82;
                        v33 = v81;
                        v37 = v83;
                        if (v11 & 1) {
                          v27 = 0;
                          v47 = 8;
                          v48 = NULL;
                          if (v83) {
                            v38 = (long)v83 << 5;
                            v39 = (char (*)[16])(v82 + 9);
                            do {
                              if (v39[-1][0xf] == '\x02') break;
                              v25 = *(long *)&v39[-1][7];
                              v74 = SUB168(*v39,7);
                              v73 = SUB167(*v39,0);
                              v76 = (undefined7)((unsigned long)*(unsigned long *)&(*v39)[0xf] >> 8);
                              v75 = (char)*(unsigned long *)&(*v39)[0xf];
                              v72 = v39[-1][0xf];
                              *(unsigned __int128 *)v4 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader10owning_run(&v16,&v25);
                              v36 = SUB168(*(unsigned __int128 *)v4,8);
                              if (SUB168(*(unsigned __int128 *)v4,0) & 1) {
                                *(unsigned int *)a0 = 10;
label_105e3d0a4:
                                a0[1] = v36;
                                if (v33)
                                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v33 << 5,8);
                                if (!v27) goto label_105e3d0d4;
                                v35 = v47;
                                v33 = v27;
                                goto label_105e3d0cc;
                              }
                              if (!v36) {
                                __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs1_0Bb_(&v17);
                                a0[2] = v82;
                                a0[3] = (long)v83;
                                a0[4] = (long)v84;
                                a0[5] = v85;
                                a0[6] = v86;
                                a0[7] = v87;
                                a0[8] = v88;
                                *a0 = v17;
                                v36 = v81;
                                goto label_105e3d0a4;
                              }
                              v39 = &v39[2];
                              v82 = v36 + 0x10;
                              v17 = *(long *)(v36 + 0x18);
                              v81 = v17 + *(long *)(v36 + 0x20) * 0x70;
                              __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdE14extend_trustedINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1S_5slice4iter4IterNtNtBI_9delta_run16RunBatchBoundaryENCNvMs_B30_NtB30_21HistoryDeltaRunHeader9batch_ids0EEBK_(&v27,&v17);
                              v38 -= 0x20;
                            } while (v38);
                          }
                          if (v33)
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v33 << 5,8);
                          v37 = v48;
                          v35 = v47;
                          v33 = v27;
                        }
                        if (v37 != v40) { // branch-flip
                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                          v34 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1);
                          if (!v34)
                            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28);
                          *(char (*)[16])v34 = *(unsigned __int128 *)&s_1091eab8f[0x5b05];
                          *(unsigned long *)&v34[0x10] = *(unsigned long *)&s_1091eab8f[0x5b15];
                          *(unsigned long *)&v34[0x18] = *(unsigned long *)&s_1091eab8f[0x5b1d];
                          *(unsigned long *)&v34[0x20] = *(unsigned long *)&s_1091eab8f[0x5b25];
                          *(unsigned int *)a0 = 2;
                          a0[1] = 0x28;
                          a0[2] = (long)v34;
                          a0[3] = 0x28;
                          if (v33) {
label_105e3d0cc:
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v33 << 5,8);
                          }
                        }
                        else {
                          a0[1] = v33;
                          a0[2] = v35;
                          a0[3] = (long)v40;
                          *(unsigned int *)a0 = 0xffffffff;
                        }
                      }
label_105e3d0d4:
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v16);
                    }
                  }
                  v33 = *v20;
                  *v20 = v33 + -1;
                  if (!(v33 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v20);
                }
              }
              else {
                *(unsigned int *)a0 = 10;
                a0[1] = v81;
                if (3 <= CONCAT44(v52,v16)) {
                  if ((CONCAT44(v52,v16) != 3) && (CONCAT44(v54,v53) == -1)) {
                    v33 = *(long *)CONCAT44(v55,v22) + -1;
                    *(long *)CONCAT44(v55,v22) = v33;
                    if (!v33)
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v22);
                  }
                  else if (CONCAT44(v54,v53))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v55,v22),CONCAT44(v54,v53),1);
                }
                if (3 <= CONCAT35(v59,v58)) {
                  if ((CONCAT35(v59,v58) != 3) && (CONCAT35(v61,v60) == -1)) {
                    v33 = *(long *)CONCAT35(v62,v23) + -1;
                    *(long *)CONCAT35(v62,v23) = v33;
                    if (!v33)
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v23);
                  }
                  else if (CONCAT35(v61,v60))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v62,v23),CONCAT35(v61,v60),1);
                }
                if (3 <= CONCAT44(v66,v65)) {
                  if ((CONCAT44(v66,v65) != 3) && (v67 == -1)) {
                    v33 = *(long *)*(unsigned long *)v7;
                    *(long *)*(unsigned long *)v7 = v33 + -1;
                    if (!(v33 + -1))
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
                  }
                  else if (v67)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v7,v67,1);
                }
                if (3 <= v68) {
                  if ((v68 != 3) && (v69 == -1)) {
                    v33 = *v24;
                    *v24 = v33 + -1;
                    if (!(v33 + -1)) {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v24);
                      v33 = *v18;
                      *v18 = v33 + -1;
                      LORelease();
                      if (v33 != 1)
                        return;
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v18);
                      return;
                    }
                  }
                  else if (v69) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v69,1);
                    v33 = *v18;
                    *v18 = v33 + -1;
                    LORelease();
                    if (v33 != 1)
                      return;
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v18);
                    return;
                  }
                }
              }
              v33 = *v18;
              *v18 = v33 + -1;
              LORelease();
              if (v33 != 1)
                return;
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v18);
              return;
            }
          }
          v52 = (unsigned long)&v17 >> 0x20;
          v16 = (int)&v17;
          v54 = 1;
          v53 = 0x62ff84c;
          v33 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v16);
          goto label_105e3cf14;
        }
      }
      else if (*(char *)&a2[10] == '\x02') {
        a0[1] = 0;
        a0[2] = 8;
        a0[3] = 0;
        *(unsigned int *)a0 = 0xffffffff;
        return;
      }
    }
  }
  v54 = 1;
  v53 = 0x6d3c274;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v26,0x10935a54c,&v16);
  v33 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v26);
label_105e3cf14:
  *(unsigned int *)a0 = 10;
  a0[1] = v33;
  return;
}
