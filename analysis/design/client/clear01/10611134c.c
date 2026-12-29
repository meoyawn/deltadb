// Generated c pseudocode; not original source.
// Address: 0x10611134c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client30notify_history_remote_advanced(void *a0,long *a1,char (*a2)[16]) // return-dupe x3
{
  char *v1; // x0
  long v2; // x16
  bool v3; // tmp
  unsigned long v4; // x9
  long v5; // x12
  unsigned long v6; // x10 | x11 | x13
  unsigned long v7; // tmp
  long *v8; // tmp
  long *v9; // stack - 0x40 | x20 | x8
  char (*v10)[16]; // tmp_stxn | x0
  long v11; // tmp_ldxn | x10 | x8
  unsigned long v12; // x10 | x13 | x15
  unsigned char v13; // b0 | d0 | h0 | s0 | w13
  unsigned long v14; // x11 | x14
  long v15; // tmp_ldxn | x19 | x8
  long *v16; // x20
  char v17; // wzr
  unsigned long v18; // d2 | x0 | x19
  void *v19; // stack - 0x38
  
  v15 = ((long *)a0)[0xa9];
  if (!*(char *)(v15 + 0x10)) {
    *(char *)(v15 + 0x10) = '\x01';
    v11 = *(long *)(v15 + 0x30);
    goto label_106111380;
  }
  while( true ) {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v15 + 0x10,a1,0xffffffff);
    v11 = *(long *)(v15 + 0x30);
label_106111380:
    if (!v11) break;
    v11 = 0;
    v4 = *a1;
    v14 = (a1[1] ^ ((unsigned long)(v4 * 0x517cc1b727220a95) >> 0x3b | v4 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v5 = *(long *)(v15 + 0x18);
    v6 = *(unsigned long *)(v15 + 0x20);
    v13 = v14 >> 0x39;
    v14 &= v6;
    v18 = *(unsigned long *)(v5 + v14);
    v12 = CONCAT17(-((unsigned char)((unsigned long)v18 >> 0x38) == v13),CONCAT16(-((unsigned char)((unsigned long)v18 >> 0x30) == v13),CONCAT15(-((unsigned char)((unsigned long)v18 >> 0x28) == v13),CONCAT14(-((unsigned char)((unsigned long)v18 >> 0x20) == v13),CONCAT13(-((unsigned char)((unsigned long)v18 >> 0x18) == v13),CONCAT12(-((unsigned char)((unsigned long)v18 >> 0x10) == v13),CONCAT11(-((unsigned char)((unsigned long)v18 >> 8) == v13),-((unsigned char)v18 == v13)))))))) & 0x8080808080808080;
label_1061113d0:
    if (!v12) {
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v18 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v18 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v18 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v18 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v18 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v18 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v18 >> 8) == '\xff'),-((char)v18 == '\xff')))))))),1) & 1)) {
        v11 += 8;
        v14 = v14 + v11 & v6;
        v18 = *(unsigned long *)(v5 + v14);
        v12 = CONCAT17(-((unsigned char)((unsigned long)v18 >> 0x38) == v13),CONCAT16(-((unsigned char)((unsigned long)v18 >> 0x30) == v13),CONCAT15(-((unsigned char)((unsigned long)v18 >> 0x28) == v13),CONCAT14(-((unsigned char)((unsigned long)v18 >> 0x20) == v13),CONCAT13(-((unsigned char)((unsigned long)v18 >> 0x18) == v13),CONCAT12(-((unsigned char)((unsigned long)v18 >> 0x10) == v13),CONCAT11(-((unsigned char)((unsigned long)v18 >> 8) == v13),-((unsigned char)v18 == v13)))))))) & 0x8080808080808080;
        goto label_1061113d0;
      }
      goto label_10611164c;
    }
    v7 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
    v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
    v2 = v5 + (v14 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v6) * -0x18;
    if (a1[1] != *(unsigned long *)(v2 + -0x10) || v4 != *(long *)(v2 + -0x18)) {
      v12 = v12 - 1 & v12;
      goto label_1061113d0;
    }
    v16 = *(long **)(v2 + -8);
    if (v16 != (long *)0xffffffffffffffff) { // branch-flip
      v11 = *v16;
      do {
        if (!v11) {
          v16 = NULL;
          if (*(char *)(v15 + 0x10) != '\x01') goto label_1061115ac;
          *(char *)(v15 + 0x10) = v17;
          goto label_106111488;
        }
        if (v11 < 0) {
          v9 = s_1099426f0;
          v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v9,0x109942768);
          goto label_106111610;
        }
        v4 = v11 + 1;
        v3 = *v16 != v11;
        v11 = *v16;
      } while (v3);
      *v16 = v4;
    }
    else {
      v16 = NULL;
    }
    if (*(char *)(v15 + 0x10) != '\x01') { // branch-flip
label_1061115ac:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v15 + 0x10,0);
      v11 = *(long *)*a2;
      v18 = ((unsigned long *)*a2)[1];
      v8 = (long *)v9;
    }
    else {
      *(char *)(v15 + 0x10) = v17;
label_106111488:
      v11 = *(long *)*a2;
      v18 = ((unsigned long *)*a2)[1];
      v8 = (long *)v9;
    }
    v9 = (char *)v16;
    if (!(long *)v9) goto label_106111664;
    v15 = ((long *)v9)[0x3f];
    if (!v15) {
label_10611153c:
      if (v11 != -1) { // branch-flip
        if (v11)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v11 << 5,8);
        v18 = 0;
        v15 = *(long *)v9;
        *(long *)v9 = v15 + -1;
        LORelease();
        if (v15 != 1)
          return 0;
      }
      else {
        v18 = 1;
        v15 = *(long *)v9;
        *(long *)v9 = v15 + -1;
        LORelease();
        if (v15 != 1)
          return 1;
      }
      DataMemoryBarrier(2,1); // return-dupe
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(&v9);
      return v18;
    }
    v12 = *(unsigned long *)(v15 + 0x20);
    while( true ) {
      if (0 <= (long)v12) goto label_10611153c;
      if (!((v12 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) break;
      v14 = v12 + 1;
      v6 = *(unsigned long *)(v15 + 0x20);
      v3 = v6 == v12;
      v12 = v6;
      if (v3) {
        *(unsigned long *)(v15 + 0x20) = v14 | 0x8000000000000000;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8);
        if (!v10)
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        *v10 = *a2;
        *(unsigned long *)v10[1] = *(unsigned long *)a2[1];
        *(unsigned long *)&v10[1][8] = 0;
        LOAcquire();
        v11 = *(long *)(v15 + 0x10);
        *(long *)(v15 + 0x10) = (long)v10;
        LORelease();
        *(char (**)[16])(v11 + 0x18) = v10;
        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v15 + 0x30);
        v18 = 1;
        v15 = *(long *)v9;
        *(long *)v9 = v15 + -1;
        LORelease();
        if (v15 != 1)
          return 1;
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(&v9);
        return v18;
      }
    }
label_106111610:
    a2 = (char (*)[16])0x109946910;
    a1 = SUB168(__RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46),8);
  }
label_10611164c:
  v1 = (char *)(v15 + 0x10);
  if (*v1 != '\x01') // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
  else {
    *v1 = v17;
  }
  v11 = *(long *)*a2;
  v18 = ((unsigned long *)*a2)[1];
  v8 = (long *)v9;
label_106111664:
  v9 = (char *)v8;
  if (v11) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v11 << 5,8);
    return 1;
  }
  return 1;
}
