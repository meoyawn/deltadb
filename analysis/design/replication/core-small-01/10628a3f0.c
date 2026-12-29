// Generated c pseudocode; not original source.
// Address: 0x10628a3f0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote31send_connection_state_snapshots(void *a0,long *a1,char (*a2)[16],unsigned long a3) // return-dupe
{
  unsigned long v1; // x10
  unsigned long v2; // x12 | x9
  bool v3; // tmp
  char v4 [16]; // q1 | stack - 0x150 | stack - 0x250 | stack - 0x280
  char v5 [16]; // stack - 0x240
  char v6; // stack - 0x170
  char v7; // stack - 0x168
  char v8 [16]; // q0 | stack - 0x140 | stack - 0x150 | stack - 0x250
  char v9 [16]; // q1 | stack - 0x130 | stack - 0x240
  unsigned long v10; // q0 | stack - 0x118 | stack - 0x228
  unsigned long v11; // d1 | stack - 0x110 | stack - 0x220
  unsigned long v12; // q1 | stack - 0x108 | stack - 0x218
  unsigned long v13; // d0 | stack - 0x100 | stack - 0x210
  unsigned long v14; // q0 | stack - 0x208 | stack - 0xf8
  unsigned long v15; // d1 | stack - 0x200 | stack - 0xf0
  unsigned long v16; // q1 | stack - 0x1f8 | stack - 0xe8
  unsigned long v17; // d0 | stack - 0x1f0 | stack - 0xe0
  unsigned long v18; // q0 | stack - 0x1e8 | stack - 0xd8
  unsigned long v19; // d1 | stack - 0x1e0 | stack - 0xd0
  unsigned long v20; // q1 | stack - 0x1d8 | stack - 0xc8
  unsigned long v21; // d0 | stack - 0x1d0 | stack - 0xc0
  unsigned long v22; // q0 | stack - 0x1c8 | stack - 0xb8
  unsigned long v23; // d1 | stack - 0x1c0 | stack - 0xb0
  unsigned long v24; // q1 | stack - 0x1b8 | stack - 0xa8
  unsigned long v25; // d0 | stack - 0x1b0 | stack - 0xa0
  unsigned long v26; // q0 | stack - 0x1a8 | stack - 0x98
  unsigned long v27; // d1 | stack - 0x1a0 | stack - 0x90
  unsigned long v28; // q1 | stack - 0x198 | stack - 0x88
  unsigned long v29; // d0 | stack - 0x190 | stack - 0x80
  unsigned long v30; // q0 | stack - 0x188 | stack - 0x78
  unsigned long v31; // d1 | stack - 0x180 | stack - 0x70
  unsigned long v32; // q1 | stack - 0x178 | stack - 0x68
  char v33 [16]; // q0 | stack - 0x160 | stack - 0x290
  char v34 [16]; // q0 | stack - 0x60
  long *v35; // stack - 0x270 | x10 | x8
  char v36 [16]; // d0 | q0 | ram 0x10994f728 | stack - 0x160 | stack - 0x290
  unsigned long *v37; // tmp_ldxn | x8
  unsigned long *v38; // tmp_stxn | x0
  unsigned long v39; // x1
  unsigned long v40; // x1
  unsigned long v41; // d0 | stack - 0x120 | stack - 0x230 | x1
  unsigned long v42; // x1
  long v43; // x12 | x9
  char *v44; // x22
  char v45; // w23
  char v46; // w23
  char v47; // wzr
  char v48; // wzr
  long v49; // d0 | x21
  long v50; // d0
  char v51 [16]; // q1 | stack - 0x150 | stack - 0x280 | x8
  unsigned long v52; // q0 | stack - 0x158 | stack - 0x268 | x10 | x11
  long *v53; // stack - 0x260 | x10 | x11
  long v54; // q1 | stack - 0x148 | stack - 0x258 | x9
  char v55 [16]; // q0 | stack - 0x140 | stack - 0x250 | x12
  char v56 [16]; // stack - 0x240 | x24 | x3
  char v57; // stack - 0x170
  char v58; // stack - 0x168
  char v59 [16]; // d1 | q1 | ram 0x10994f738 | stack - 0x150 | stack - 0x280 | x8
  char v60 [16]; // q0 | stack - 0x140 | stack - 0x250
  char v61 [16]; // q1 | stack - 0x130 | stack - 0x240
  unsigned long v62; // d0 | stack - 0x120 | stack - 0x230
  unsigned long v63; // q0 | stack - 0x118 | stack - 0x228
  unsigned long v64; // d1 | stack - 0x110 | stack - 0x220
  unsigned long v65; // q1 | stack - 0x108 | stack - 0x218
  unsigned long v66; // d0 | stack - 0x100 | stack - 0x210
  unsigned long v67; // q0 | stack - 0x208 | stack - 0xf8
  unsigned long v68; // d1 | stack - 0x200 | stack - 0xf0
  unsigned long v69; // q1 | stack - 0x1f8 | stack - 0xe8
  unsigned long v70; // d0 | stack - 0x1f0 | stack - 0xe0
  unsigned long v71; // q0 | stack - 0x1e8 | stack - 0xd8
  unsigned long v72; // d1 | stack - 0x1e0 | stack - 0xd0
  unsigned long v73; // q1 | stack - 0x1d8 | stack - 0xc8
  unsigned long v74; // d0 | stack - 0x1d0 | stack - 0xc0
  unsigned long v75; // q0 | stack - 0x1c8 | stack - 0xb8
  unsigned long v76; // d1 | stack - 0x1c0 | stack - 0xb0
  unsigned long v77; // q1 | stack - 0x1b8 | stack - 0xa8
  unsigned long v78; // d0 | stack - 0x1b0 | stack - 0xa0
  unsigned long v79; // q0 | stack - 0x1a8 | stack - 0x98
  unsigned long v80; // d1 | stack - 0x1a0 | stack - 0x90
  unsigned long v81; // q1 | stack - 0x198 | stack - 0x88
  unsigned long v82; // d0 | stack - 0x190 | stack - 0x80
  unsigned long v83; // q0 | stack - 0x188 | stack - 0x78
  unsigned long v84; // d1 | stack - 0x180 | stack - 0x70
  unsigned long v85; // q1 | stack - 0x178 | stack - 0x68
  
  *(unsigned __int128 *)v34 = *a2;
  v44 = &((char *)a0)[0xc0];
  if (*v44) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0xc0,a1,0xffffffff);
  else {
    *v44 = '\x01';
  }
  v35 = ((long **)a0)[0x19];
  v54 = (long)v35 + ((long *)a0)[0x1a] + 1;
  v53 = &v35[1];
  v49 = *v35;
  v52 = CONCAT17(-(0 <= v49),CONCAT16(-('\0' <= (char)((unsigned long)v49 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v49 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v49 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v49 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v49 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v49 >> 8)),-('\0' <= (char)v49)))))))) & 0x8080808080808080;
  *(unsigned long *)&v55[8] = (unsigned long)v34;
  *(unsigned long *)v55 = ((unsigned long *)a0)[0x1c];
  *(unsigned long *)v56 = a3;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb6remote28RemoteHistoryConnectionStateEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2C_6filter6FilterINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterTNtNtB15_7history9HistoryIdNtNtB15_5delta9ActorUuidNtB53_10TimelineIdENtB13_26TestHistoryConnectionStateENCNvMsb_B13_NtB13_15TestDeltaRemote33history_connection_state_snapshot0ENCB6j_s_0EE9from_iterB15_(v33,&v35);
  v46 = *v44; // branch-flip
  if (v46 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0xc0,0);
    *(unsigned long *)v59 = *(unsigned long *)v51;
    v49 = *a1;
  }
  else {
    *v44 = v47;
    *(unsigned long *)v59 = *(unsigned long *)v51;
    v49 = *a1;
  }
  if (v49) { // branch-flip
    v43 = *(unsigned long *)(v49 + 0x20);
    do {
      if (0 <= v43) goto label_10628a5ac;
      if (!((v43 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) goto label_10628a75c;
      v1 = v43 + 1;
      v2 = *(unsigned long *)(v49 + 0x20);
      v3 = v2 != v43;
      v43 = v2;
    } while (v3);
    *(unsigned long *)(v49 + 0x20) = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v38 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
    if (!v38)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v38[0x19] = v78;
    v38[0x1a] = v79;
    v38[0x1b] = v80;
    v38[0x1c] = v81;
    v38[0x1d] = v82;
    v38[0x1e] = v83;
    v38[0x1f] = v84;
    v38[0x20] = v85;
    v38[0x11] = v70;
    v38[0x12] = v71;
    v38[0x13] = v72;
    v38[0x14] = v73;
    v38[0x15] = v74;
    v38[0x16] = v75;
    v38[0x17] = v76;
    v38[0x18] = v77;
    v38[9] = v62;
    v38[10] = v63;
    v38[0xb] = v64;
    v38[0xc] = v65;
    v38[0xd] = v66;
    v38[0xe] = v67;
    v38[0xf] = v68;
    v38[0x10] = v69;
    v38[1] = *(unsigned long *)v36;
    v38[2] = *(unsigned long *)&v36[8];
    v38[3] = *(unsigned long *)v59;
    v38[4] = *(unsigned long *)&v59[8];
    *(char (*)[16])&v38[5] = *(unsigned __int128 *)v60;
    *v38 = 0;
    *(char (*)[16])&v38[7] = *(unsigned __int128 *)v61;
    *(char *)&v38[0x21] = 7;
    LOAcquire();
    v37 = *(unsigned long **)(unsigned long *)(v49 + 0x10);
    *(unsigned long *)(v49 + 0x10) = (unsigned long)v38;
    LORelease();
    *v37 = (unsigned long)v38;
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v49 + 0x30);
    v41 = v39;
  }
  else {
label_10628a5ac:
    *(unsigned long *)v36 = SUB168(*(unsigned __int128 *)v33,0);
    *(unsigned long *)&v36[8] = SUB168(*(unsigned __int128 *)v33,8);
    *(unsigned long *)v59 = SUB168(v8,0);
    *(unsigned long *)&v59[8] = SUB168(v8,8);
    v35 = (long *)*(unsigned long *)v36;
    v52 = *(unsigned long *)&v36[8];
    v53 = (long *)*(unsigned long *)v59;
    v54 = *(unsigned long *)&v59[8];
    v57 = 7;
    v58 = 1;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(&v35);
    v41 = v40;
  }
  v44 = &((char *)a0)[0xf8];
  v46 = '\x01';
  if (!*v44) {
    *v44 = '\x01';
    goto label_10628a61c;
  }
  while( true ) {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0xf8,v41,0xffffffff);
label_10628a61c:
    v35 = ((long **)a0)[0x20];
    v54 = (long)v35 + ((long *)a0)[0x21] + 1;
    v50 = *v35;
    v53 = &v35[1];
    v52 = CONCAT17(-(0 <= v50),CONCAT16(-('\0' <= (char)((unsigned long)v50 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v50 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v50 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v50 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v50 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v50 >> 8)),-('\0' <= (char)v50)))))))) & 0x8080808080808080;
    memcpy(&v36,&dat_10994f728,0x10);
    memcpy(&v59,&dat_10994f738,0x10);
    *(unsigned long *)&v55[8] = (unsigned long)a2;
    *(unsigned long *)v55 = ((unsigned long *)a0)[0x23];
    __RINvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_4IterTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBQ_5delta9ActorUuidENtNtBQ_6remote30TestHistoryWideConnectionStateENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB2J_8adapters6filter11filter_foldTRBL_RB1S_EuNCNvMsb_B1U_NtB1U_15TestDeltaRemote31send_connection_state_snapshots0NCINvNtB3L_3map8map_foldB4k_TB1u_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesEuNCB4y_s_0NCINvNvB2D_8for_each4callB65_NCINvXs1i_B6_INtB6_7HashMapB1u_B6a_INtNtB2L_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB2H_7collect6ExtendB65_E6extendINtB5I_3MapINtB3J_6FilterINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterBL_B1S_EB4w_EB6M_EE0E0E0E0EBQ_(&v35,a2,v36);
    memcpy(&v33,&v36,0x10);
    memcpy(&v51,&v59,0x10);
    v46 = *v44;
    if (v46 == v45)
      *v44 = v48;
    if (v46 != '\x01')
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0xf8,0);
    if (!v49) break;
    v43 = *(unsigned long *)(v49 + 0x20);
    while( true ) {
      if (0 <= v43) goto label_10628a79c;
      if (!((v43 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) break;
      v1 = v43 + 1;
      v2 = *(unsigned long *)(v49 + 0x20);
      v3 = v2 == v43;
      v43 = v2;
      if (v3) {
        *(unsigned long *)(v49 + 0x20) = v1 | 0x8000000000000000;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v38 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
        if (v38) {
          v38[0x19] = v78;
          v38[0x1a] = v79;
          v38[0x1b] = v80;
          v38[0x1c] = v81;
          v38[0x1d] = v82;
          v38[0x1e] = v83;
          v38[0x1f] = v84;
          v38[0x20] = v85;
          v38[0x11] = v70;
          v38[0x12] = v71;
          v38[0x13] = v72;
          v38[0x14] = v73;
          v38[0x15] = v74;
          v38[0x16] = v75;
          v38[0x17] = v76;
          v38[0x18] = v77;
          v38[9] = v62;
          v38[10] = v63;
          v38[0xb] = v64;
          v38[0xc] = v65;
          v38[0xd] = v66;
          v38[0xe] = v67;
          v38[0xf] = v68;
          v38[0x10] = v69;
          v38[1] = *(unsigned long *)v36;
          v38[2] = *(unsigned long *)&v36[8];
          v38[3] = *(unsigned long *)v59;
          v38[4] = *(unsigned long *)&v59[8];
          *(char (*)[16])&v38[5] = *(unsigned __int128 *)v60;
          *v38 = 0;
          *(char (*)[16])&v38[7] = *(unsigned __int128 *)v61;
          *(char *)&v38[0x21] = 9;
          LOAcquire();
          v37 = *(unsigned long **)(unsigned long *)(v49 + 0x10);
          *(unsigned long *)(v49 + 0x10) = (unsigned long)v38;
          LORelease();
          *v37 = (unsigned long)v38;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v49 + 0x30);
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
      }
    }
label_10628a75c:
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46,0x109946910);
    v41 = v42;
  }
label_10628a79c:
  *(unsigned long *)v59 = SUB168(v4,0);
  *(unsigned long *)&v59[8] = SUB168(v4,8);
  v35 = (long *)*(unsigned long *)v36;
  v52 = *(unsigned long *)&v36[8];
  v53 = (long *)*(unsigned long *)v59;
  v54 = *(unsigned long *)&v59[8];
  v57 = 9;
  v58 = 1;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(&v35);
  return;
}
