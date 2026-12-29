// Generated c pseudocode; not original source.
// Address: 0x106289e5c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote26broadcast_history_presence(void *a0,long *a1) // return-dupe x4
{
  char *v1; // x0 | x8
  unsigned long *v2; // x9
  long v3; // x16
  char (*v4)[16]; // x25
  bool v5; // tmp
  long v6; // x10
  unsigned long v7; // tmp
  undefined8 v8; // stack - 0x278 | stack - 0x398 | x0 | x21 | x22
  char v9 [16]; // q0 | ram 0x109948800 | stack - 0x280 | stack - 0x390 | stack - 0x398 | x0 | x21 | x22 | x24
  char v10 [16]; // q0 | ram 0x109948800 | stack - 0x280 | stack - 0x390
  char v11 [232]; // stack - 0x260
  undefined16 v12 [17]; // q0 | stack - 0x170
  long *v13; // stack - 0x288 | x28 | x8
  bool v14; // tmpzr | w23 | zr
  unsigned long *v15; // tmp_ldxn | x8
  long v16; // stack - 0x270 | tmp_ldxn | x0 | x1 | x10 | x22 | x8 | x9
  unsigned long v17; // x0 | x19 | x20 | x25
  unsigned long v18; // x0 | x14 | x9
  unsigned long *v19; // tmp_stxn | x0 | x21
  long *v20; // stack - 0x288 | x28 | x8
  unsigned char v21; // b0 | d0 | h0 | s0 | w11 | w12
  void *v22; // x19
  unsigned long v23; // x11 | x20 | x9
  char (*v24)[16]; // x21 | x22
  char (*v25)[16]; // x21
  void *v26; // x23
  unsigned long v27; // x11 | x12 | x15 | x20 | x25 | x8
  char v28; // wzr
  char v29 [16]; // d1 | q1
  undefined8 v30; // d2 | stack - 0x280 | x24
  char v31 [16]; // q1 | ram 0x109948810 | stack - 0x270 | stack - 0x380
  char v32; // stack - 0x290
  char v33 [16]; // q1 | ram 0x109948810 | stack - 0x270 | stack - 0x380 | x22
  char v34; // stack - 0x178
  
  if (*(char *)((long)a0 + 0x330)) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x330,a1,0xffffffff);
    v27 = ((unsigned long *)a0)[0x68];
    if (!v27) goto label_10628a0bc;
label_106289ea8:
    if (v27 + 1 >> 0x3d) { // branch-flip
label_106289f00:
      v17 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility17capacity_overflow(1);
label_106289f08:
      v22 = NULL;
    }
    else {
      v23 = (v27 + 1) * 8;
      v17 = v23 + v27 + 9;
      if ((CARRY8(v23,v27 + 9)) || (0x7ffffffffffffff8 < v17)) goto label_106289f00;
      if (v17) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,8);
        if (v16) goto label_106289f1c;
        v17 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility9alloc_err(1,8,v17);
        goto label_106289f08;
      }
      v16 = 8;
label_106289f1c:
      v22 = (void *)(v16 + v23);
      v17 = v27;
    }
    v26 = ((void **)a0)[0x67];
    memcpy(v22,v26,v17 + 9);
    memcpy((void *)((long)v22 + ~v17 * 8),(void *)((long)v26 + ~v27 * 8),v17 * 8 + 8);
    v14 = ((long *)a0)[0x6a] == 0;
    if (*(char *)((long)a0 + 0x330) != '\x01') goto label_10628a0dc;
    *(char *)((long)a0 + 0x330) = v28;
label_106289f6c:
    if (*(char *)((long)a0 + 0x88)) {
label_10628a100:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow((long)a0 + 0x88);
      v16 = ((long *)a0)[0x15];
      goto label_10628a110;
    }
    *(char *)((long)a0 + 0x88) = '\x01';
  }
  else {
    *(char *)((long)a0 + 0x330) = '\x01';
    v27 = ((unsigned long *)a0)[0x68];
    if (v27) goto label_106289ea8;
label_10628a0bc:
    v17 = 0;
    v22 = &dat_10921eb40;
    v14 = 1;
    if (*(char *)((long)a0 + 0x330) == '\x01') {
      *(char *)((long)a0 + 0x330) = v28;
      goto label_106289f6c;
    }
label_10628a0dc:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow((long)a0 + 0x330,0);
    if (*(char *)((long)a0 + 0x88)) goto label_10628a100;
    *(char *)((long)a0 + 0x88) = '\x01';
  }
  v16 = ((long *)a0)[0x15];
label_10628a110:
  if (!v16) {
label_10628a114:
    v1 = &((char *)a0)[0x88];
    if (*v1 != '\x01') { // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
      if (!v17)
        return;
    }
    else {
      *v1 = v28;
      if (!v17)
        return;
    }
label_10628a12c:
    v16 = v17 * 9 + 0x11;
    if (v16) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long)v22 + v17 * -8 + -8,v16,8);
      return;
    }
    return;
  }
  v18 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_((long)a0 + 0xb0,a1);
  v16 = 0;
  v6 = ((long *)a0)[0x12];
  v23 = ((unsigned long *)a0)[0x13];
  v21 = v18 >> 0x39;
  v18 &= v23;
  v30 = *(unsigned long *)(v6 + v18);
  v27 = CONCAT17(-((unsigned char)((unsigned long)v30 >> 0x38) == v21),CONCAT16(-((unsigned char)((unsigned long)v30 >> 0x30) == v21),CONCAT15(-((unsigned char)((unsigned long)v30 >> 0x28) == v21),CONCAT14(-((unsigned char)((unsigned long)v30 >> 0x20) == v21),CONCAT13(-((unsigned char)((unsigned long)v30 >> 0x18) == v21),CONCAT12(-((unsigned char)((unsigned long)v30 >> 0x10) == v21),CONCAT11(-((unsigned char)((unsigned long)v30 >> 8) == v21),-((unsigned char)v30 == v21)))))))) & 0x8080808080808080;
  while( true ) {
    if (v27) {
      v7 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
      v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
      v3 = v6 + (v18 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v23) * -0x28;
      if (a1[1] != *(long *)(v3 + -0x20) || *a1 != *(long *)(v3 + -0x28)) {
        v27 = v27 - 1 & v27;
        continue;
      }
      __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecTNtNtCs3D23YHuNlAj_7deltadb6remote16TestConnectionIdNtNtB18_5delta9ActorUuidINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtB16_23DeltaRemoteHistoryEventEEEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB4o_5slice4iter4IterINtB16_14TestSubscriberB3d_EENCNCNvMsb_B16_NtB16_15TestDeltaRemote21send_history_presence00EE9from_iterB18_(v9,*(long *)(v3 + -0x10),*(long *)(v3 + -0x10) + *(long *)(v3 + -8) * 0x48);
      v30 = *(unsigned long *)v9;
      v8 = *(unsigned long *)&v9[8];
      v16 = *(unsigned long *)v33;
      v1 = &((char *)a0)[0x88];
      if (*v1 != '\x01') { // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
        memcpy(&v10,&dat_109948800,0x10);
        memcpy(&v31,&dat_109948810,0x10);
      }
      else {
        *v1 = v28;
        memcpy(&v10,&dat_109948800,0x10);
        memcpy(&v31,&dat_109948810,0x10);
      }
      if (*(unsigned long *)v33) { // branch-flip
        memcpy(&dat_109948800,&v10,0x10);
        memcpy(&dat_109948810,&v31,0x10);
        v4 = (char (*)[16])(*(unsigned long *)&v9[8] + *(unsigned long *)v33 * 2 * 0x10);
        memcpy(&v9,&dat_109948800,0x10);
        memcpy(&v33,&dat_109948810,0x10);
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v9,v16,v11,1);
        v24 = (char (*)[16])v8;
        do {
          v25 = &v24[2];
          *(unsigned __int128 *)v12[0] = *v24;
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v9,v12);
          v16 -= 1;
          v24 = v25;
        } while (v16);
        memcpy(&v10,&v9,0x10);
        memcpy(&v31,&v33,0x10);
        v32 = 5;
        v24 = (char (*)[16])v8;
        do {
          v20 = *(long **)&v24[1][8];
          v13 = v20;
          if (v14) {
label_10628a224:
            __RNvXs25_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_23DeltaRemoteHistoryEventNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v10);
            v20 = v13;
            if (v13) { // branch-flip
              v27 = v13[4];
              do {
                if (0 <= (long)v27) goto label_10628a350;
                if (!((v27 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46,0x109946910);
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v18 = v27 + 1;
                v23 = v13[4];
                v5 = v23 != v27;
                v27 = v23;
              } while (v5);
              v13[4] = v18 | 0x8000000000000000;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v19 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
              if (!v19)
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
              *v19 = 0;
              memcpy(&v19[1],v12,0x108);
              LOAcquire();
              v15 = (unsigned long *)v20[2];
              v20[2] = (long)v19;
              LORelease();
              *v15 = (unsigned long)v19;
              __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v20[6]);
            }
            else {
label_10628a350:
              memcpy(v9,v12,0x108);
              v34 = 1;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(v9);
            }
            v20 = v13;
          }
          else {
            v16 = 0;
            v23 = *(long *)v24[1] * 0x517cc1b727220a95;
            v21 = v23 >> 0x39;
            v23 &= v17;
            *(unsigned long *)v29 = *(unsigned long *)((long)v22 + v23);
            *(unsigned long *)&v29[8] = 0;
            v27 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v21),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v21),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v21),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v21),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v21),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v21),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v21),-((unsigned char)*(unsigned long *)v29 == v21)))))))) & 0x8080808080808080;
label_10628a2e8:
            if (!v27) {
              if (NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v29,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v29,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v29,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v29,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v29,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v29,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v29,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v29,0) == '\xff')))))))),1) & 1) goto label_10628a224;
              v16 += 8;
              v23 = v23 + v16 & v17;
              *(unsigned long *)v29 = *(unsigned long *)((long)v22 + v23);
              *(unsigned long *)&v29[8] = 0;
              v27 = CONCAT17(-((unsigned char)(*(unsigned long *)v29 >> 0x38) == v21),CONCAT16(-((unsigned char)(*(unsigned long *)v29 >> 0x30) == v21),CONCAT15(-((unsigned char)(*(unsigned long *)v29 >> 0x28) == v21),CONCAT14(-((unsigned char)(*(unsigned long *)v29 >> 0x20) == v21),CONCAT13(-((unsigned char)(*(unsigned long *)v29 >> 0x18) == v21),CONCAT12(-((unsigned char)(*(unsigned long *)v29 >> 0x10) == v21),CONCAT11(-((unsigned char)(*(unsigned long *)v29 >> 8) == v21),-((unsigned char)*(unsigned long *)v29 == v21)))))))) & 0x8080808080808080;
              goto label_10628a2e8;
            }
            v18 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
            v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
            if (*(long *)v24[1] != *(long *)((long)v22 + (v23 + ((unsigned long)LZCOUNT(v18 >> 0x20 | v18 << 0x20) >> 3) & v17) * -8 + -8)) {
              v27 = v27 - 1 & v27;
              goto label_10628a2e8;
            }
          }
          if (v20) {
            LOAcquire();
            v16 = v20[5];
            v20[5] = v16 + -1;
            LORelease();
            if (v16 == 1) {
              v2 = (unsigned long *)&v20[4];
              if ((long)*v2 <= -1) {
                LOAcquire();
                *v2 = *v2 & 0x7fffffffffffffff;
                LORelease();
              }
              __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v20[6]);
            }
            v16 = *v13;
            *v13 = v16 + -1;
            LORelease();
            if (v16 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEE9drop_slowB1F_(&v13);
            }
          }
          v24 = &v24[2];
        } while (v24 != v4);
      }
      else {
        memcpy(&dat_109948800,&v10,0x10);
        memcpy(&dat_109948810,&v31,0x10);
        v32 = 5;
        memcpy(&v9,&dat_109948800,0x10);
        memcpy(&v33,&dat_109948810,0x10);
      }
      if (v30)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v30 << 5,8);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(v10);
      if (!v17)
        return;
      goto label_10628a12c;
    }
    if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v30 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v30 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v30 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v30 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v30 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v30 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v30 >> 8) == '\xff'),-((char)v30 == '\xff')))))))),1) & 1) goto label_10628a114;
    v16 += 8;
    v18 = v18 + v16 & v23;
    v30 = *(unsigned long *)(v6 + v18);
    v27 = CONCAT17(-((unsigned char)((unsigned long)v30 >> 0x38) == v21),CONCAT16(-((unsigned char)((unsigned long)v30 >> 0x30) == v21),CONCAT15(-((unsigned char)((unsigned long)v30 >> 0x28) == v21),CONCAT14(-((unsigned char)((unsigned long)v30 >> 0x20) == v21),CONCAT13(-((unsigned char)((unsigned long)v30 >> 0x18) == v21),CONCAT12(-((unsigned char)((unsigned long)v30 >> 0x10) == v21),CONCAT11(-((unsigned char)((unsigned long)v30 >> 8) == v21),-((unsigned char)v30 == v21)))))))) & 0x8080808080808080;
  }
}
