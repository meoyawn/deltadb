// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_records::HistoryRecordChannels>::receiver
// Address: 0x1062f06e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb15history_recordsNtB2_21HistoryRecordChannels8receiver(char (*a0)[16],long *a1,unsigned long a2,unsigned long a3,char (*a4)[16])
{
  unsigned long v1; // x10
  unsigned long v2; // x12 | x9
  bool v3; // tmp
  char v4 [16]; // q0 | q1 | stack - 0x78 | stack - 0x80
  unsigned long v5; // stack - 0x88 | x24
  unsigned long v6; // stack - 0x88 | x24
  long v7; // tmp_ldxn | x8
  struct_2 *v8; // tmp_stxn | x0
  long v9; // x12 | x9
  long v10; // x22
  unsigned long v11; // stack - 0x80 | x1 | x21
  unsigned long v12; // stack - 0x78 | x2 | x20
  unsigned long v13; // stack - 0x70 | stack - 0x88 | x24 | x8
  char v14 [16]; // q0 | stack - 0x68
  char v15 [16]; // q1 | stack - 0x58
  char v16; // stack - 0x48
  
  __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&v6);
  v5 = v6;
  *(unsigned long *)&v4[8] = v12;
  *(unsigned long *)v4 = v11;
  *a0 = *(unsigned __int128 *)v4;
  *(unsigned long *)a0[1] = v13;
  v10 = *a1;
  if (v10) {
    v9 = *(unsigned long *)(v10 + 0x20);
    do {
      if (0 <= v9) {
        v6 = 0; // return-dupe
        v13 = v5;
        *(unsigned __int128 *)v14 = *a4;
        *(unsigned __int128 *)v15 = a4[1];
        v16 = 1;
        v11 = a2;
        v12 = a3;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("history record notification task is runningcapacity must be positiveassertion failed: k <= self.len()called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v6,0x10994d4e0,0x10994d3e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if (!((v9 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x46,0x109946910);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48); // return-dupe
        v6 = 0;
        v13 = v5;
        *(unsigned __int128 *)v14 = *a4;
        *(unsigned __int128 *)v15 = a4[1];
        v16 = 1;
        v11 = a2;
        v12 = a3;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("history record notification task is runningcapacity must be positiveassertion failed: k <= self.len()called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v6,0x10994d4e0,0x10994d3e0);
      }
      v1 = v9 + 1;
      v2 = *(unsigned long *)(v10 + 0x20);
      v3 = v2 != v9;
      v9 = v2;
    } while (v3);
    *(unsigned long *)(v10 + 0x20) = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = (struct_2 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
    if (v8) {
      v8->field_0x0 = 0;
      v8->field_0x8 = a2;
      v8->field_0x10 = a3;
      v8->field_0x18 = v6;
      *(unsigned __int128 *)v4 = a4[1];
      *(char (*)[16])v8->field_0x20 = *a4;
      *(char (*)[16])&v8->field_0x20[0x10] = *(unsigned __int128 *)v4;
      v8->field_0x40 = 0;
      LOAcquire();
      v7 = *(long *)(v10 + 0x10);
      *(long *)(v10 + 0x10) = (long)v8;
      LORelease();
      *(struct_2 **)(v7 + 0x40) = v8;
      __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v10 + 0x30); // tail-call
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  v6 = 0;
  v13 = v5;
  *(unsigned __int128 *)v14 = *a4;
  *(unsigned __int128 *)v15 = a4[1];
  v16 = 1;
  v11 = a2;
  v12 = a3;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("history record notification task is runningcapacity must be positiveassertion failed: k <= self.len()called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v6,0x10994d4e0,0x10994d3e0);
}
