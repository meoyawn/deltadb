// Generated c pseudocode; not original source.
// Address: 0x10628a81c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote34broadcast_history_connection_state(long *a0,long *a1,unsigned long *a2)
{
  unsigned long *v1; // x9
  long v2; // x16
  bool v3; // tmp
  unsigned long v4; // x9
  unsigned long v5; // d0 | stack - 0x410
  long *v6 [32]; // stack - 0x160 | x25
  long **v7; // stack - 0x280 | x8
  long v8; // stack - 0x2a8 | x28
  long *v9; // stack - 0x170 | x23 | x26
  unsigned long v10; // d2 | stack - 0x3f0
  long *v11; // stack - 0x288 | x24 | x8 | x9
  long *v12; // stack - 0x168 | stack - 0x288 | stack - 0x2d8 | stack - 0x2e0 | x24
  bool v13; // tmpzr | w23 | zr
  unsigned long *v14; // tmp_ldxn | x8
  long v15; // tmp_ldxn | x1 | x10 | x8 | x9
  long *v16; // stack - 0x168 | stack - 0x170 | stack - 0x270 | stack - 0x2d0 | stack - 0x2d8 | x0 | x24 | x26
  unsigned long v17; // x0 | x20 | x21 | x28 | x9
  unsigned long *v18; // tmp_stxn | x0 | x19
  long *v19; // x1
  long *v20; // x1
  long *v21; // x1
  long *v22; // x1
  long v23; // stack - 0x2a8 | x0 | x1 | x20 | x28 | x8
  unsigned char v24; // b0 | d0 | h0 | s0 | w11 | w9
  unsigned long v25; // x10 | x11 | x14 | x21
  void *v26; // x20
  void *v27; // x23
  long *v28; // stack - 0x168 | stack - 0x288 | stack - 0x2d8 | stack - 0x2e0 | x24 | x26
  long *v29; // stack - 0x160 | stack - 0x170 | x23 | x25
  unsigned long v30; // x11 | x15 | x21 | x28 | x8
  char v31; // wzr
  char v32 [16]; // d1 | q1
  char v33 [16]; // d2 | q2 | x1:x0
  unsigned long v34; // q0 | stack - 0x408
  unsigned long v35; // d1 | stack - 0x400
  unsigned long v36; // q1 | stack - 0x3f8
  unsigned long v37; // q2 | stack - 0x3e8
  char v38 [16]; // q0 | stack - 0x3e0
  char v39 [16]; // q1 | stack - 0x3d0
  unsigned long v40; // d4 | stack - 0x3c0
  unsigned long v41; // q4 | stack - 0x3b8
  unsigned long v42; // d3 | stack - 0x3b0
  unsigned long v43; // q3 | stack - 0x3a8
  unsigned long v44; // d0 | stack - 0x3a0
  unsigned long v45; // q0 | stack - 0x398
  unsigned long v46; // d1 | stack - 0x390
  unsigned long v47; // q1 | stack - 0x388
  unsigned long v48; // stack - 0x380 | x8
  char v49; // stack - 0x2f0
  long *v50; // stack - 0x168 | stack - 0x288 | stack - 0x2d8 | stack - 0x2e0 | x24 | x26
  long *v51; // stack - 0x170 | stack - 0x2d0 | stack - 0x2d8 | x24 | x26
  long *v52; // stack - 0x2c8 | x22
  char v53 [16]; // q0 | stack - 0x2a0 | stack - 0x2c0
  long v54; // stack - 0x290 | stack - 0x2b0 | x10 | x8
  char v55 [16]; // q0 | stack - 0x2a0 | stack - 0x2c0 | x9
  long v56; // stack - 0x290 | stack - 0x2b0 | x10 | x8
  unsigned long v57; // stack - 0x278
  long *v58; // stack - 0x168 | stack - 0x270 | x0
  char v59; // stack - 0x178
  long *v60; // stack - 0x168 | stack - 0x270 | x0 | x24
  
  if (*(char *)&a0[0x11]) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&a0[0x11],a1,0xffffffff);
    v23 = a0[0x15];
  }
  else {
    *(char *)&a0[0x11] = '\x01';
    v23 = a0[0x15];
  }
  if (v23) {
    *(unsigned __int128 *)v33 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a0[0x16]);
    v20 = SUB168(*(unsigned __int128 *)v33,8);
    v23 = 0;
    v24 = SUB161(*(unsigned __int128 *)v33,7) >> 1;
    v15 = a0[0x12];
    v17 = a0[0x13];
    v25 = SUB168(*(unsigned __int128 *)v33,0) & v17;
    *(unsigned long *)v33 = *(unsigned long *)(v15 + v25);
    *(unsigned long *)&v33[8] = 0;
    v30 = CONCAT17(-((unsigned char)(*(unsigned long *)v33 >> 0x38) == v24),CONCAT16(-((unsigned char)(*(unsigned long *)v33 >> 0x30) == v24),CONCAT15(-((unsigned char)(*(unsigned long *)v33 >> 0x28) == v24),CONCAT14(-((unsigned char)(*(unsigned long *)v33 >> 0x20) == v24),CONCAT13(-((unsigned char)(*(unsigned long *)v33 >> 0x18) == v24),CONCAT12(-((unsigned char)(*(unsigned long *)v33 >> 0x10) == v24),CONCAT11(-((unsigned char)(*(unsigned long *)v33 >> 8) == v24),-((unsigned char)*(unsigned long *)v33 == v24)))))))) & 0x8080808080808080;
label_10628a8a4:
    if (!v30) {
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v33,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v33,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v33,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v33,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v33,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v33,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v33,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v33,0) == '\xff')))))))),1) & 1)) {
        v23 += 8;
        v25 = v25 + v23 & v17;
        *(unsigned long *)v33 = *(unsigned long *)(v15 + v25);
        *(unsigned long *)&v33[8] = 0;
        v30 = CONCAT17(-((unsigned char)(*(unsigned long *)v33 >> 0x38) == v24),CONCAT16(-((unsigned char)(*(unsigned long *)v33 >> 0x30) == v24),CONCAT15(-((unsigned char)(*(unsigned long *)v33 >> 0x28) == v24),CONCAT14(-((unsigned char)(*(unsigned long *)v33 >> 0x20) == v24),CONCAT13(-((unsigned char)(*(unsigned long *)v33 >> 0x18) == v24),CONCAT12(-((unsigned char)(*(unsigned long *)v33 >> 0x10) == v24),CONCAT11(-((unsigned char)(*(unsigned long *)v33 >> 8) == v24),-((unsigned char)*(unsigned long *)v33 == v24)))))))) & 0x8080808080808080;
        goto label_10628a8a4;
      }
      goto label_10628a940;
    }
    v4 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
    v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
    v2 = v15 + (v25 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v17) * -0x28;
    if (a1[1] != *(long *)(v2 + -0x20) || *a1 != *(long *)(v2 + -0x28)) {
      v30 = v30 - 1 & v30;
      goto label_10628a8a4;
    }
    v23 = *(long *)(v2 + -0x10);
    v29 = *(long **)(v2 + -8);
    if (v29) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc((long)v29 * 0x30,8);
      if (!v16) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,(long)v29 * 0x30);
        v20 = v19;
label_10628a940:
        a1 = v20;
        v28 = (long *)0x8;
        v29 = NULL;
        v16 = NULL;
        goto label_10628a9b8;
      }
    }
    else {
      v16 = (long *)0x8;
    }
    v7 = v6;
    v6[0] = NULL;
    v57 = 0;
    v58 = v16;
    v9 = v29;
    v60 = v16;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb6remote14TestSubscriberNtB1q_23DeltaRemoteHistoryEventEENCNCNvMsb_B1q_NtB1q_15TestDeltaRemote34broadcast_history_connection_state00ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3W_8for_each4callTNtB1q_16TestConnectionIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB1s_5delta10TimelineIdINtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderB2b_EENCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB8Z_3VecB4Z_E14extend_trustedBN_E0E0EB1s_(v23,v23 + (long)v29 * 0x48,&v7);
    a1 = v21;
    v28 = v60;
    v29 = v6[0];
    v16 = v9;
    goto label_10628a9b8;
  }
  v29 = NULL;
  v16 = NULL;
  v28 = (long *)0x8;
label_10628a9b8:
  v26 = (void *)0x1;
  if (*(char *)&a0[0x11] == '\x01') {
    *(char *)&a0[0x11] = v31;
    if (*(char *)&a0[0x66]) goto label_10628adcc;
    *(char *)&a0[0x66] = '\x01';
    goto label_10628a9e4;
  }
label_10628adac:
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&a0[0x11],0);
  a1 = v22; // branch-flip
  if (*(char *)&a0[0x66]) {
label_10628adcc:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&a0[0x66],a1,0xffffffff);
    v30 = a0[0x68];
    if (!v30) goto label_10628ade4;
label_10628a9f0:
    if (v30 + 1 >> 0x3d) { // branch-flip
label_10628aa48:
      v17 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility17capacity_overflow(1);
label_10628aa50:
      v26 = NULL;
    }
    else {
      v25 = (v30 + 1) * 8;
      v17 = v25 + v30 + 9;
      if ((CARRY8(v25,v30 + 9)) || (0x7ffffffffffffff8 < v17)) goto label_10628aa48;
      if (v17) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,8);
        if (v23) goto label_10628aa64;
        v17 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility9alloc_err(1,8,v17);
        goto label_10628aa50;
      }
      v23 = 8;
label_10628aa64:
      v26 = (void *)(v23 + v25);
      v17 = v30;
    }
    v27 = (void *)a0[0x67];
    memcpy(v26,v27,v17 + 9);
    memcpy((void *)((long)v26 + ~v17 * 8),(void *)((long)v27 + ~v30 * 8),v17 * 8 + 8);
    v13 = a0[0x6a] == 0;
    a0 = &a0[0x66];
    if (*(char *)a0 == '\x01') {
      *(char *)a0 = v31;
      goto label_10628aab4;
    }
  }
  else {
    *(char *)&a0[0x66] = (char)v26;
label_10628a9e4:
    v30 = a0[0x68];
    if (v30) goto label_10628a9f0;
label_10628ade4:
    v17 = 0;
    v26 = &dat_10921eb40;
    v13 = 1;
    a0 = &a0[0x66];
    if (*(char *)a0 == '\x01') {
      *(char *)a0 = v31;
      goto label_10628aab4;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a0,0);
label_10628aab4:
  v5 = *a2;
  v34 = a2[1];
  v35 = a2[2];
  v36 = a2[3];
  v44 = a2[10];
  v45 = a2[0xb];
  v46 = a2[0xc];
  v47 = a2[0xd];
  v40 = a2[6];
  v41 = a2[7];
  v42 = a2[8];
  v43 = a2[9];
  v10 = *a2;
  v37 = a2[1];
  *(unsigned __int128 *)v38 = *(char (*)[16])&a2[2];
  *(unsigned __int128 *)v39 = *(char (*)[16])&a2[4];
  v48 = a2[0xe];
  v49 = 8;
  a0 = &v28[(long)v29 * 6];
  v12 = v28;
  v50 = v28;
  v51 = v16;
  v52 = a0;
  if (!v29) {
label_10628ad34:
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb6remote16TestConnectionIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB11_5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtBZ_23DeltaRemoteHistoryEventEEENtNtNtB3c_3ops4drop4Drop4dropB11_(&v12);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(&v10);
    if ((v17) && (v23 = v17 * 9 + 0x11, v23))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long)v26 + v17 * -8 + -8,v23,8);
    return;
  }
  v29 = &v8;
  while( true ) {
    a2 = (unsigned long *)0x1;
    v16 = &v28[6];
    v23 = *v28;
    *(unsigned __int128 *)v53 = *(char (*)[16])&v28[1];
    v54 = v28[3];
    v50 = v16;
    if (!v23) goto label_10628ad34;
    v11 = (long *)v28[5];
    v8 = v23;
    memcpy(&v55,&v53,0x10);
    v56 = v54;
    if (!v13) {
      v15 = 0;
      v25 = v28[4] * 0x517cc1b727220a95;
      v24 = v25 >> 0x39;
      v25 &= v17;
      *(unsigned long *)v32 = *(unsigned long *)((long)v26 + v25);
      *(unsigned long *)&v32[8] = 0;
      v30 = CONCAT17(-((unsigned char)(*(unsigned long *)v32 >> 0x38) == v24),CONCAT16(-((unsigned char)(*(unsigned long *)v32 >> 0x30) == v24),CONCAT15(-((unsigned char)(*(unsigned long *)v32 >> 0x28) == v24),CONCAT14(-((unsigned char)(*(unsigned long *)v32 >> 0x20) == v24),CONCAT13(-((unsigned char)(*(unsigned long *)v32 >> 0x18) == v24),CONCAT12(-((unsigned char)(*(unsigned long *)v32 >> 0x10) == v24),CONCAT11(-((unsigned char)(*(unsigned long *)v32 >> 8) == v24),-((unsigned char)*(unsigned long *)v32 == v24)))))))) & 0x8080808080808080;
label_10628ac2c:
      if (v30) {
        v4 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
        v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
        if (v28[4] == *(long *)((long)v26 + (v25 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v17) * -8 + -8)) goto label_10628acb0;
        v30 = v30 - 1 & v30;
        goto label_10628ac2c;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v32,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v32,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v32,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v32,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v32,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v32,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v32,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v32,0) == '\xff')))))))),1) & 1)) {
        v15 += 8;
        v25 = v25 + v15 & v17;
        *(unsigned long *)v32 = *(unsigned long *)((long)v26 + v25);
        *(unsigned long *)&v32[8] = 0;
        v30 = CONCAT17(-((unsigned char)(*(unsigned long *)v32 >> 0x38) == v24),CONCAT16(-((unsigned char)(*(unsigned long *)v32 >> 0x30) == v24),CONCAT15(-((unsigned char)(*(unsigned long *)v32 >> 0x28) == v24),CONCAT14(-((unsigned char)(*(unsigned long *)v32 >> 0x20) == v24),CONCAT13(-((unsigned char)(*(unsigned long *)v32 >> 0x18) == v24),CONCAT12(-((unsigned char)(*(unsigned long *)v32 >> 0x10) == v24),CONCAT11(-((unsigned char)(*(unsigned long *)v32 >> 8) == v24),-((unsigned char)*(unsigned long *)v32 == v24)))))))) & 0x8080808080808080;
        goto label_10628ac2c;
      }
    }
    if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&v8,&v5)) {
      __RNvXs25_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_23DeltaRemoteHistoryEventNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v9,&v10);
      v28 = v11;
      if (v11) { // branch-flip
        v30 = v11[4];
        do {
          if (0 <= (long)v30) goto label_10628ac94;
          if (!((v30 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46,0x109946910);
            goto label_10628ada0;
          }
          v4 = v30 + 1;
          v25 = v11[4];
          v3 = v25 != v30;
          v30 = v25;
        } while (v3);
        v11[4] = v4 | 0x8000000000000000;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v18 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
        if (!v18) goto label_10628ada0;
        *v18 = 0;
        memcpy(&v18[1],&v9,0x108);
        LOAcquire();
        v14 = (unsigned long *)v28[2];
        v28[2] = (long)v18;
        LORelease();
        *v14 = (unsigned long)v18;
        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v28[6]);
      }
      else {
label_10628ac94:
        memcpy(&v7,&v9,0x108);
        v59 = 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(&v7);
      }
    }
label_10628acb0:
    if (v11) {
      LOAcquire();
      v15 = v11[5];
      v11[5] = v15 + -1;
      LORelease();
      if (v15 == 1) {
        v1 = (unsigned long *)&v11[4];
        if ((long)*v1 <= -1) {
          LOAcquire();
          *v1 = *v1 & 0x7fffffffffffffff;
          LORelease();
        }
        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v11[6]);
      }
      v15 = *v11;
      *v11 = v15 + -1;
      LORelease();
      if (v15 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEE9drop_slowB1F_(&v11);
      }
    }
    if ((*(unsigned long *)v55) && (v15 = *(unsigned long *)v55 * 0x21 + 0x29, v15))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23 + *(unsigned long *)v55 * -0x20 + -0x20,v15,8);
    v28 = v16;
    if (v16 == a0) goto label_10628ad34;
  }
label_10628ada0:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
  goto label_10628adac;
}
