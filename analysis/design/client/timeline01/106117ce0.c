// Generated c pseudocode; not original source.
// Address: 0x106117ce0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline9wake_sync(unsigned long *a0,long *a1) // return-dupe
{
  unsigned long v1; // x10
  unsigned long v2; // x12 | x9
  bool v3; // tmp
  unsigned long v4; // stack - 0x80
  long *v5; // stack - 0x88 | x1 | x20 | x8
  long v6; // tmp_ldxn | x8 | x9
  unsigned long *v7; // tmp_stxn | x0
  unsigned long v8; // x12 | x8 | x9
  unsigned long *v9; // stack - 0x78 | x19 | x9
  unsigned long *v10; // stack - 0x78 | x19
  char v11; // stack - 0x28
  
  v9 = (unsigned long *)*a0;
  v8 = *v9;
  *v9 = v8 + 1;
  v5 = a1;
  if (0xffffffffffffffff <= v8) {
    (*(void *)SoftwareBreakpoint(1,0x106117e28))(); // jump-as-call, return-dupe
    return;
  }
  if (a1) { // branch-flip
    v8 = a1[4];
    do {
      if (0 <= (long)v8) goto label_106117d94;
      if (!((v8 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46,0x109946910);
        (*(void *)SoftwareBreakpoint(1,0x106117e28))();
        return;
      }
      v1 = v8 + 1;
      v2 = a1[4];
      v3 = v2 != v8;
      v8 = v2;
    } while (v3);
    a1[4] = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8);
    if (!v7)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v7 = 1;
    v7[1] = (unsigned long)v9;
    v7[0xb] = 0;
    LOAcquire();
    v6 = a1[2];
    a1[2] = (long)v7;
    LORelease();
    *(unsigned long **)(v6 + 0x58) = v7;
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&a1[6]);
  }
  else {
label_106117d94:
    v4 = 1;
    v11 = 1;
    v10 = v9;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client21TimelineDriverMessageEBF_(&v4);
  }
  if (!v5)
    return;
  LOAcquire();
  v6 = v5[5];
  v5[5] = v6 + -1;
  LORelease();
  if (v6 == 1) {
    v9 = (unsigned long *)&v5[4];
    if ((long)*v9 <= -1) {
      LOAcquire();
      *v9 = *v9 & 0x7fffffffffffffff;
      LORelease();
    }
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v5[6]);
  }
  v6 = *v5;
  *v5 = v6 + -1;
  LORelease();
  if (v6 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCs3D23YHuNlAj_7deltadb6client21TimelineDriverMessageEE9drop_slowB1F_(&v5);
  return;
}
