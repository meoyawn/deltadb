// Generated c pseudocode; not original source.
// Address: 0x10628af10; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote39broadcast_history_wide_connection_state(long *a0,long *a1,long *a2,char (*a3)[16])
{
  long v1; // x15
  unsigned long v2; // x9
  unsigned long *v3; // x9
  char v4; // w19
  long v5; // x14 | x17
  bool v6; // tmp
  char v7 [272]; // stack - 0x170
  char v8 [16]; // q0 | stack - 0x390
  char v9 [264]; // stack - 0x280
  long *v10; // stack - 0x288 | x27 | x8
  bool v11; // tmpzr | w25 | zr
  unsigned long *v12; // tmp_ldxn | x8
  long v13; // tmp_ldxn | x10 | x12 | x14 | x17 | x9
  unsigned long v14; // x0 | x19 | x20 | x21 | x26 | x9
  unsigned long *v15; // tmp_stxn | x0 | x23
  long *v16; // stack - 0x288 | stack - 0x398 | x0 | x1 | x19 | x27 | x28
  long *v17; // x1
  long v18; // tmp_ldxn | x0 | x1 | x10 | x19 | x8 | x9
  long *v19; // stack - 0x288 | stack - 0x398 | stack - 0x3a0 | x0 | x27 | x28 | x8
  unsigned char v20; // b0 | d0 | h0 | s0 | w12 | w9
  unsigned long v21; // x11
  long *v22; // x12 | x20 | x24
  long v23; // x13 | x16
  unsigned long v24; // x11 | x12 | x14 | x21 | x8
  char v25; // w19
  unsigned long v26; // x0 | x15 | x19 | x21 | x26
  void *v27; // x20 | x21
  void *v28; // x25
  long *v29; // stack - 0x288 | x0 | x27 | x8
  long *v30; // stack - 0x288 | stack - 0x398 | x0 | x23 | x27 | x28
  char v31; // wzr
  char v32 [16]; // d1 | q1
  char v33 [16]; // d2 | q2 | x1:x0
  char v34 [16]; // q1 | stack - 0x380
  long v35; // d2 | stack - 0x370
  long v36; // q2 | stack - 0x368
  char v37; // stack - 0x290
  char v38; // stack - 0x178
  
  if (!*(char *)&a0[0x11]) {
    *(char *)&a0[0x11] = '\x01';
    v18 = a0[0x15];
    goto label_10628af58;
  }
label_10628b0c0:
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&a0[0x11],a1,0xffffffff);
  v18 = a0[0x15];
label_10628af58:
  if (v18) { // branch-flip
    *(unsigned __int128 *)v33 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a0[0x16]);
    v16 = SUB168(*(unsigned __int128 *)v33,8);
    v18 = 0;
    v20 = SUB161(*(unsigned __int128 *)v33,7) >> 1;
    v13 = a0[0x12];
    v14 = a0[0x13];
    v29 = (long *)0x8;
    v24 = SUB168(*(unsigned __int128 *)v33,0) & v14;
    *(unsigned long *)v33 = *(unsigned long *)(v13 + v24);
    *(unsigned long *)&v33[8] = 0;
    v26 = CONCAT17(-((unsigned char)(*(unsigned long *)v33 >> 0x38) == v20),CONCAT16(-((unsigned char)(*(unsigned long *)v33 >> 0x30) == v20),CONCAT15(-((unsigned char)(*(unsigned long *)v33 >> 0x28) == v20),CONCAT14(-((unsigned char)(*(unsigned long *)v33 >> 0x20) == v20),CONCAT13(-((unsigned char)(*(unsigned long *)v33 >> 0x18) == v20),CONCAT12(-((unsigned char)(*(unsigned long *)v33 >> 0x10) == v20),CONCAT11(-((unsigned char)(*(unsigned long *)v33 >> 8) == v20),-((unsigned char)*(unsigned long *)v33 == v20)))))))) & 0x8080808080808080;
label_10628af9c:
    if (!v26) {
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v33,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v33,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v33,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v33,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v33,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v33,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v33,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v33,0) == '\xff')))))))),1) & 1)) {
        v18 += 8;
        v24 = v24 + v18 & v14;
        *(unsigned long *)v33 = *(unsigned long *)(v13 + v24);
        *(unsigned long *)&v33[8] = 0;
        v26 = CONCAT17(-((unsigned char)(*(unsigned long *)v33 >> 0x38) == v20),CONCAT16(-((unsigned char)(*(unsigned long *)v33 >> 0x30) == v20),CONCAT15(-((unsigned char)(*(unsigned long *)v33 >> 0x28) == v20),CONCAT14(-((unsigned char)(*(unsigned long *)v33 >> 0x20) == v20),CONCAT13(-((unsigned char)(*(unsigned long *)v33 >> 0x18) == v20),CONCAT12(-((unsigned char)(*(unsigned long *)v33 >> 0x10) == v20),CONCAT11(-((unsigned char)(*(unsigned long *)v33 >> 8) == v20),-((unsigned char)*(unsigned long *)v33 == v20)))))))) & 0x8080808080808080;
        goto label_10628af9c;
      }
      v30 = NULL;
      goto label_10628b0e4;
    }
    v21 = (v26 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v26 >> 7 & 0xff00ff00ff00ff) << 8;
    v21 = (v21 & 0xffff0000ffff0000) >> 0x10 | (v21 & 0xffff0000ffff) << 0x10;
    v23 = v13 + (v24 + ((unsigned long)LZCOUNT(v21 >> 0x20 | v21 << 0x20) >> 3) & v14) * -0x28;
    if (a1[1] != *(long *)(v23 + -0x20) || *a1 != *(long *)(v23 + -0x28)) {
      v26 = v26 - 1 & v26;
      goto label_10628af9c;
    }
    v30 = *(long **)(v23 + -8);
    if (!v30) goto label_10628b0e0;
    v18 = *(long *)(v23 + -0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    *(unsigned __int128 *)v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc((long)v30 << 4,8);
    v16 = SUB168(*(unsigned __int128 *)v33,8);
    v29 = SUB168(*(unsigned __int128 *)v33,0);
    if (!v29)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,(long)v30 << 4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v19 = NULL;
    do {
      v13 = v18 + (long)v19 * 0x48;
      v23 = *(long *)(v13 + 0x28);
      v22 = *(long **)(v13 + 0x40);
      if (v22) {
        v13 = v22[5];
        do {
          if (v13 == 0x3fffffffffffffff) {
            a1 = SUB168(__RNvNtCs8Mbv00yxnRz_4core9panicking5panic("cannot clone `Sender` -- too many outstanding senders",0x35,0x109947180),8);
            goto label_10628b0c0;
          }
          v1 = v13 + 1;
          v5 = v22[5];
          v11 = v5 != v13;
          v13 = v5;
        } while (v11);
        v22[5] = v1;
        v13 = *v22;
        *v22 = v13 + 1;
        if (v13 <= -1) {
          (*(void *)SoftwareBreakpoint(1,0x10628b0a0))(); // jump-as-call
          return;
        }
      }
      v29[(long)v19 * 2] = v23;
      (&v29[(long)v19 * 2])[1] = (long)v22;
      v19 = (long *)((long)v19 + 1);
    } while (v19 != v30);
  }
  else {
    v30 = NULL;
    v16 = a1;
label_10628b0e0:
    v29 = (long *)0x8;
  }
label_10628b0e4:
  v26 = 1;
  v25 = '\x01';
  if (*(char *)&a0[0x11] == '\x01') {
    *(char *)&a0[0x11] = v31;
    if (*(char *)&a0[0x66]) goto label_10628b518;
    *(char *)&a0[0x66] = '\x01';
    v25 = '\x01';
    goto label_10628b110;
  }
label_10628b4f8:
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&a0[0x11],0);
  v25 = v26;
  v16 = v17; // branch-flip
  if (*(char *)&a0[0x66]) {
label_10628b518:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&a0[0x66],v16,0xffffffff);
    v26 = a0[0x68];
    v16 = v29;
    v19 = v30;
  }
  else {
    *(char *)&a0[0x66] = v25;
label_10628b110:
    v26 = a0[0x68];
    v16 = v29;
    v19 = v30;
  }
  if (!v26) {
    v14 = 0;
    v27 = &dat_10921eb40;
    v11 = 1;
    v4 = *(char *)&a0[0x66];
    if (v4 == v25)
      *(char *)&a0[0x66] = v31;
    goto label_10628b1d8;
  }
  if (v26 + 1 >> 0x3d) { // branch-flip
label_10628b170:
    v14 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility17capacity_overflow(1);
label_10628b178:
    v27 = NULL;
  }
  else {
    v24 = (v26 + 1) * 8;
    v14 = v24 + v26 + 9;
    if ((CARRY8(v24,v26 + 9)) || (0x7ffffffffffffff8 < v14)) goto label_10628b170;
    if (v14) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,8);
      if (v18) goto label_10628b18c;
      v14 = __RNvMNtCs3fRkGY2FHAU_9hashbrown3rawNtB2_11Fallibility9alloc_err(1,8,v14);
      goto label_10628b178;
    }
    v18 = 8;
label_10628b18c:
    v27 = (void *)(v18 + v24);
    v14 = v26;
  }
  v28 = (void *)a0[0x67];
  memcpy(v27,v28,v14 + 9);
  memcpy((void *)((long)v27 + ~v14 * 8),(void *)((long)v28 + ~v26 * 8),v14 * 8 + 8);
  v11 = a0[0x6a] == 0;
  v4 = *(char *)&a0[0x66];
  if (v4 == v25)
    *(char *)&a0[0x66] = v31;
label_10628b1d8:
  if (v4 != '\x01')
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&a0[0x66],0);
  v35 = *a2;
  v36 = a2[1];
  *(unsigned __int128 *)v8 = *a3;
  *(unsigned __int128 *)v34 = a3[1];
  v37 = 10;
  v22 = &v16[(long)v19 * 2];
  v30 = v16;
  if (!v19) {
label_10628b3f8:
    if ((long)v22 - (long)v30) {
      v26 = (unsigned long)((long)v22 - (long)v30) >> 4;
      v30 = &v30[1];
      do {
        v18 = *v30;
        if (v18) {
          LOAcquire();
          v13 = *(long *)(v18 + 0x28);
          *(long *)(v18 + 0x28) = v13 + -1;
          LORelease();
          if (v13 == 1) {
            v3 = (unsigned long *)(v18 + 0x20);
            if ((long)*v3 <= -1) {
              LOAcquire();
              *v3 = *v3 & 0x7fffffffffffffff;
              LORelease();
            }
            __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v18 + 0x30);
          }
          v18 = *(long *)*v30;
          *(long *)*v30 = v18 + -1;
          LORelease();
          if (v18 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEE9drop_slowB1F_(v30);
          }
        }
        v30 = &v30[2];
        v26 -= 1;
      } while (v26);
    }
    if (v19)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,(long)v19 * 0x10,8);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(v8);
    if ((v14) && (v18 = v14 * 9 + 0x11, v18))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long)v27 + v14 * -8 + -8,v18,8);
    return;
  }
  a3 = (char (*)[16])0x7fffffffffffffff;
  a2 = (long *)0x517cc1b727220a95;
  while( true ) {
    v26 = 0xffffffffffffffff;
    v29 = (long *)v30[1];
    v10 = v29;
    if (!v11) {
      v18 = 0;
      v21 = *v30 * 0x517cc1b727220a95;
      v20 = v21 >> 0x39;
      v21 &= v14;
      *(unsigned long *)v32 = *(unsigned long *)((long)v27 + v21);
      *(unsigned long *)&v32[8] = 0;
      v24 = CONCAT17(-((unsigned char)(*(unsigned long *)v32 >> 0x38) == v20),CONCAT16(-((unsigned char)(*(unsigned long *)v32 >> 0x30) == v20),CONCAT15(-((unsigned char)(*(unsigned long *)v32 >> 0x28) == v20),CONCAT14(-((unsigned char)(*(unsigned long *)v32 >> 0x20) == v20),CONCAT13(-((unsigned char)(*(unsigned long *)v32 >> 0x18) == v20),CONCAT12(-((unsigned char)(*(unsigned long *)v32 >> 0x10) == v20),CONCAT11(-((unsigned char)(*(unsigned long *)v32 >> 8) == v20),-((unsigned char)*(unsigned long *)v32 == v20)))))))) & 0x8080808080808080;
label_10628b320:
      if (v24) {
        v2 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        if (*v30 == *(long *)((long)v27 + (v21 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v14) * -8 + -8)) goto label_10628b3a8;
        v24 = v24 - 1 & v24;
        goto label_10628b320;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v32,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v32,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v32,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v32,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v32,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v32,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v32,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v32,0) == '\xff')))))))),1) & 1)) {
        v18 += 8;
        v21 = v21 + v18 & v14;
        *(unsigned long *)v32 = *(unsigned long *)((long)v27 + v21);
        *(unsigned long *)&v32[8] = 0;
        v24 = CONCAT17(-((unsigned char)(*(unsigned long *)v32 >> 0x38) == v20),CONCAT16(-((unsigned char)(*(unsigned long *)v32 >> 0x30) == v20),CONCAT15(-((unsigned char)(*(unsigned long *)v32 >> 0x28) == v20),CONCAT14(-((unsigned char)(*(unsigned long *)v32 >> 0x20) == v20),CONCAT13(-((unsigned char)(*(unsigned long *)v32 >> 0x18) == v20),CONCAT12(-((unsigned char)(*(unsigned long *)v32 >> 0x10) == v20),CONCAT11(-((unsigned char)(*(unsigned long *)v32 >> 8) == v20),-((unsigned char)*(unsigned long *)v32 == v20)))))))) & 0x8080808080808080;
        goto label_10628b320;
      }
    }
    __RNvXs25_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_23DeltaRemoteHistoryEventNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v7,v8);
    v29 = v10;
    if (v10) { // branch-flip
      v24 = v10[4];
      do {
        if (0 <= (long)v24) goto label_10628b388;
        if (!((v24 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46,0x109946910);
          a0 = v22;
          goto label_10628b4ec;
        }
        v2 = v24 + 1;
        v21 = v10[4];
        v6 = v21 != v24;
        v24 = v21;
      } while (v6);
      v10[4] = v2 | 0x8000000000000000;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
      v26 = v14;
      a0 = a2;
      if (!v15) goto label_10628b4ec;
      *v15 = 0;
      memcpy(&v15[1],v7,0x108);
      LOAcquire();
      v12 = (unsigned long *)v29[2];
      v29[2] = (long)v15;
      LORelease();
      *v12 = (unsigned long)v15;
      __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v29[6]);
    }
    else {
label_10628b388:
      memcpy(v9,v7,0x108);
      v38 = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEBF_(v9);
    }
    v29 = v10;
label_10628b3a8:
    if (v29) {
      LOAcquire();
      v18 = v29[5];
      v29[5] = v18 + -1;
      LORelease();
      if (v18 == 1) {
        v3 = (unsigned long *)&v29[4];
        if ((long)*v3 <= -1) {
          LOAcquire();
          *v3 = *v3 & 0x7fffffffffffffff;
          LORelease();
        }
        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v29[6]);
      }
      v18 = *v10;
      *v10 = v18 + -1;
      LORelease();
      if (v18 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventEE9drop_slowB1F_(&v10);
      }
    }
    v30 = &v30[2];
    if (v30 == v22) goto label_10628b3f8;
  }
label_10628b4ec:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
  goto label_10628b4f8;
}
