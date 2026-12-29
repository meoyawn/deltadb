// Generated c pseudocode; not original source.
// Address: 0x106123310; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvNtCs3D23YHuNlAj_7deltadb6client25apply_history_delta_batch(void *a0,void *a1,void *a2) // early-return
{
  long v1; // stack - 0xd0 | x8 | x9
  long v2; // x11
  unsigned long ****v3; // stack - 0x88 | x2 | x20 | x22
  char v4; // w11
  unsigned long v5; // x10 | x25 | x26 | x27 | x9
  long *v6; // stack - 0xd8 | x27
  long *v7; // x9
  char v8 [16]; // tmp
  char v9 [16]; // tmp
  char v10 [8]; // stack - 0x90 | x21 | x23
  unsigned long ****v11; // stack - 0x88 | x20 | x22
  char v12 [16]; // d0 | q0 | ram 0x109939338 | stack - 0xa8 | stack - 0xb0 | x26 | x27 | x8 | x9
  long v13; // stack - 0xc8 | x8
  char v14 [8]; // q0 | stack - 0x90 | stack - 0xb0 | x21 | x23
  long v15; // stack - 0x88 | x20 | x22
  void *v16; // stack - 0x68 | x1 | x22 | x27 | x3
  long v17; // x0 | x1 | x11 | x20 | x8 | x9
  unsigned long v18; // x10 | x25 | x9
  unsigned long v19; // stack - 0xb0 | x10 | x11 | x12 | x13 | x19 | x25 | x26 | x27 | x9
  long v20; // x19 | x9
  unsigned long *v21; // x22
  long v22; // stack - 0x90 | stack - 0xb8 | x21 | x23
  unsigned long v23; // x24
  long *v24; // stack - 0xd8 | x27
  unsigned long v25; // x27
  long v26; // stack - 0xc0 | x19
  long v27; // stack - 0xb8 | x21
  char v28 [16]; // q0 | q1 | ram 0x109939348 | stack - 0x9b | stack - 0xa0 | x9
  char v29 [16]; // q1 | stack - 0x80 | stack - 0xa0
  char *v30; // stack - 0x70 | x25 | x28
  void *v31; // stack - 0x68 | x1 | x22 | x27 | x3 | x8
  
  v23 = ((unsigned long *)a2)[2];
  if (v23) {
    v24 = &((long *)a1)[4];
    v5 = ((unsigned long *)a1)[5];
    v6 = (long *)*v24;
    if (((unsigned long *)a1)[8] <= 1) {
      v5 = ((unsigned long *)a1)[8];
      v6 = v24;
    }
    v19 = ((unsigned long *)a2)[8];
    v7 = (long *)*(long *)((long)a2 + 0x38);
    if (((unsigned long *)a2)[0xb] <= 1) {
      v19 = ((unsigned long *)a2)[0xb];
      v7 = (long *)((long)a2 + 0x38);
    }
    if (v5 != v19) {
      v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("history delta authored parent does not match replay parentfront element existsthe remote is offlinethe account is signed outthis version of Delta is no longer supported by the serverno remote is configuredit is unavailable to this accounta hydration window requires one planned deltainvalid_fragment_lineage",0x3a); // tail-call, return-dupe
      return v17;
    }
    if (v5) {
      v17 = 0;
      v19 = v5;
      do {
        if ((*(long *)((long)v6 + v17) != *(long *)((long)v7 + v17)) || (v4 = ((char *)v6)[v17 + 8], v4 != ((char *)v7)[v17 + 8])) {
          v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("history delta authored parent does not match replay parentfront element existsthe remote is offlinethe account is signed outthis version of Delta is no longer supported by the serverno remote is configuredit is unavailable to this accounta hydration window requires one planned deltainvalid_fragment_lineage",0x3a);
          return v17;
        }
        if (v4) { // branch-flip
          if (*(long *)((long)v6 + v17 + 0x11) != *(long *)((long)v7 + v17 + 0x11) || *(long *)((long)v6 + v17 + 9) != *(long *)((long)v7 + v17 + 9)) {
            v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("history delta authored parent does not match replay parentfront element existsthe remote is offlinethe account is signed outthis version of Delta is no longer supported by the serverno remote is configuredit is unavailable to this accounta hydration window requires one planned deltainvalid_fragment_lineage",0x3a);
            return v17;
          }
        }
        else if ((*(long *)((long)v6 + v17 + 9) != *(long *)((long)v7 + v17 + 9) || *(long *)((long)v6 + v17 + 0x11) != *(long *)((long)v7 + v17 + 0x11)) || *(int *)((long)v6 + v17 + 0x19) != *(int *)((long)v7 + v17 + 0x19)) {
          v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("history delta authored parent does not match replay parentfront element existsthe remote is offlinethe account is signed outthis version of Delta is no longer supported by the serverno remote is configuredit is unavailable to this accounta hydration window requires one planned deltainvalid_fragment_lineage",0x3a);
          return v17;
        }
        v17 += 0x20;
        v19 -= 1;
      } while (v19);
    }
    v17 = 0;
    v20 = v23 * 0x110;
    v22 = ((long *)a2)[1];
    v1 = v22 + v20;
    do {
      v19 = *(unsigned long *)(v22 + v17);
      if (0 <= (long)v19)
        v19 = 0x12;
      v31 = a1;
      if (!(1L << (v19 & 0x3f) & 0x61713bU)) {
        memcpy(&v12,&dat_109939338,0x10);
        memcpy(&v28,&dat_109939348,0x10);
        v15 = (unsigned long ****)(v22 + v23 * 0x110);
        *(unsigned long *)v14 = (char[8])v22;
        *(unsigned long *)&v9[8] = 0;
        *(unsigned long *)v9 = (unsigned long)a2;
        *(unsigned __int128 *)v29 = *(unsigned __int128 *)v9 << 0x40;
        v30 = v12;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtBX_14HistoryVersionEEEINtB2_12SpecFromIterBU_INtNtNtNtB1K_4iter8adapters3map3MapINtNtB37_6filter6FilterINtNtB37_10filter_map9FilterMapINtNtB37_9enumerate9EnumerateINtNtNtB1K_5slice4iter4IterNtBX_12HistoryDeltaEENCNvMsi_BX_NtBX_17HistoryDeltaBatch20revised_worktree_ids0ENCNvMs15_BX_INtBX_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBX_12WorktreeFileE25worktree_revision_parents0ENCB6H_s_0EE9from_iterBZ_(&v13,v14);
        if ((*(unsigned long *)&v12[8]) && (v17 = *(unsigned long *)&v12[8] * 0x21 + 0x29, v17))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v12 + *(unsigned long *)&v12[8] * -0x20 + -0x20,v17,8);
        v19 = ((unsigned long *)a2)[3] - (v23 - 1);
        if (((unsigned long *)a2)[3] < v23 - 1) {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x2a,0x1099399f0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v25 = 0;
        goto label_1061235f4;
      }
      v17 += 0x110;
    } while (v20 - v17);
    memcpy(&v12,&dat_109939338,0x10);
    memcpy(&v28,&dat_109939348,0x10);
    v15 = (unsigned long ****)(v22 + v23 * 0x110);
    *(unsigned long *)v14 = (char[8])v22;
    *(unsigned long *)&v8[8] = 0;
    *(unsigned long *)v8 = (unsigned long)a2;
    *(unsigned __int128 *)v29 = *(unsigned __int128 *)v8 << 0x40;
    v30 = v12;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtBX_14HistoryVersionEEEINtB2_12SpecFromIterBU_INtNtNtNtB1K_4iter8adapters3map3MapINtNtB37_6filter6FilterINtNtB37_10filter_map9FilterMapINtNtB37_9enumerate9EnumerateINtNtNtB1K_5slice4iter4IterNtBX_12HistoryDeltaEENCNvMsi_BX_NtBX_17HistoryDeltaBatch20revised_worktree_ids0ENCNvMs15_BX_INtBX_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtBX_12WorktreeFileE25worktree_revision_parents0ENCB6H_s_0EE9from_iterBZ_(&v13,v14);
    if ((*(unsigned long *)&v12[8]) && (v17 = *(unsigned long *)&v12[8] * 0x21 + 0x29, v17))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v12 + *(unsigned long *)&v12[8] * -0x20 + -0x20,v17,8);
    v5 = ((unsigned long *)a2)[3] - (v23 - 1);
    if (v23 - 1 <= ((unsigned long *)a2)[3]) {
      v19 = v5;
      do {
        if (!v23) goto label_106123894;
        if (v19 < v5) goto label_1061238ac;
        v28._8_5_ = (undefined5)((unsigned long)*(unsigned long *)((long)a2 + 0x2d) >> 0x18);
        *(unsigned long *)v28 = ((unsigned long *)a2)[5];
        *(unsigned long *)&v12[8] = ((unsigned long *)a2)[4];
        *(unsigned long *)v12 = v19;
        memcpy(&v14,&v12,0x10);
        memcpy(&v29,&v28,0x10);
        v17 = __RINvNtCs3D23YHuNlAj_7deltadb6client19apply_history_deltaNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB4_7history12WorktreeFileINtNtB4_4text4TextNtNtB4_5delta7DeltaIdBS_EEB4_(a0,v14,v22,0);
        if ((v17) || (v17 = __RINvNtCs3D23YHuNlAj_7deltadb6client19apply_history_deltaNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB4_7history12WorktreeFileINtNtB4_4text4TextNtNtB4_5delta7DeltaIdBS_EEB4_(a1,v12,v22,0), v17)) {
label_106123808:
          if (v27) {
            v21 = (unsigned long *)(v26 + 0x28);
            v22 = v27;
            do {
              if ((v21[-1]) && (2 <= (unsigned long)v21[4]))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[4] << 5,8);
              v21 = &v21[10];
              v22 -= 1;
            } while (v22);
          }
          if (v13)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v13 * 0x50,8);
          return v17;
        }
        v22 += 0x110;
        v19 += 1;
        v23 -= 1;
        v20 -= 0x110;
      } while (v20);
      goto label_10612372c;
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x2a,0x1099399f0);
  }
  goto label_1061238c4;
label_1061235f4:
  do {
    if (v25 == v23) goto label_106123894;
    if (CARRY8(v19,v25)) goto label_1061238ac;
    v28._0_5_ = SUB85(((unsigned long *)a2)[5],0);
    *(unsigned long *)&v28[5] = *(unsigned long *)((long)a2 + 0x2d);
    *(unsigned long *)&v12[8] = ((unsigned long *)a2)[4];
    *(unsigned long *)v12 = v19 + v25;
    v18 = ((unsigned long *)a0)[5];
    v17 = ((long *)a0)[4];
    if (((unsigned long *)a0)[8] <= 1) {
      v18 = ((unsigned long *)a0)[8];
      v17 = (long)a0 + 0x20;
    }
    v16 = a1;
    if (v18 == v5)
      v16 = NULL;
    if (v18 == v5 && v5) {
      v20 = 0;
      v18 = v5;
      do {
        if ((*(long *)(v17 + v20) != *(long *)((long)v7 + v20)) || (v4 = *(char *)(v17 + v20 + 8), v4 != ((char *)v7)[v20 + 8])) {
label_1061236d8:
          v16 = a1;
          goto label_1061236e4;
        }
        if (v4) { // branch-flip
          if (*(long *)(v17 + v20 + 0x11) != *(long *)((long)v7 + v20 + 0x11) || *(long *)(v17 + v20 + 9) != *(long *)((long)v7 + v20 + 9)) goto label_1061236d8;
        }
        else {
          v2 = v17 + v20;
          if ((*(long *)(v2 + 9) != *(long *)((long)v7 + v20 + 9) || *(long *)(v2 + 0x11) != *(long *)((long)v7 + v20 + 0x11)) || *(int *)(v2 + 0x19) != *(int *)((long)v7 + v20 + 0x19)) goto label_1061236d8;
        }
        v20 += 0x20;
        v18 -= 1;
      } while (v18);
      v16 = NULL;
    }
label_1061236e4:
    memcpy(&v14,&v12,0x10);
    memcpy(&v29,&v28,0x10);
    v17 = __RINvNtCs3D23YHuNlAj_7deltadb6client19apply_history_deltaNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB4_7history12WorktreeFileINtNtB4_4text4TextNtNtB4_5delta7DeltaIdBS_EEB4_(a0,v14,v22,v16);
    if ((v17) || (v17 = __RINvNtCs3D23YHuNlAj_7deltadb6client19apply_history_deltaNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB4_7history12WorktreeFileINtNtB4_4text4TextNtNtB4_5delta7DeltaIdBS_EEB4_(a1,v12,v22,0), v17)) goto label_106123808;
    v22 += 0x110;
    v25 += 1;
  } while (v22 != v1);
label_10612372c:
  __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtBI_14HistoryVersionEEENtNtB1v_5clone5Clone5cloneBK_(v14,&v13);
  __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB6_12WorktreeFileE25record_worktree_revisionsB8_(a0,(long)a2 + 0x18,v14);
  __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB6_12WorktreeFileE25record_worktree_revisionsB8_(a1,(long)a2 + 0x18,&v13);
  *(unsigned __int128 *)v12 = *(char (*)[16])((long)a2 + 0x18);
  *(unsigned __int128 *)v28 = *(char (*)[16])((long)a2 + 0x28);
  __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch13causal_parent(v14,a2);
  v10 = *(unsigned long *)v14;
  v11 = v15;
  v3 = (unsigned long ****)&v15;
  if (!SUB164(*(unsigned __int128 *)v14,0))
    v3 = v15;
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe((long)a0 + 0x20,v12,v3);
  if ((v10) && ((void *)0x2 <= v31))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,(long)v31 << 5,8);
  *(unsigned __int128 *)v12 = *(char (*)[16])((long)a2 + 0x18);
  *(unsigned __int128 *)v28 = *(char (*)[16])((long)a2 + 0x28);
  __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch13causal_parent(v14,a2);
  v10 = *(unsigned long *)v14;
  v11 = v15;
  v3 = (unsigned long ****)&v15;
  if (!SUB164(*(unsigned __int128 *)v14,0))
    v3 = v15;
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe(v24,v12,v3);
  if ((v10) && ((void *)0x2 <= v31))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,(long)v31 << 5,8);
  return 0;
label_106123894:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("payload index out of boundshistory delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x37,0x1099399d8);
label_1061238ac:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("delta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x20,0x10994bde0);
label_1061238c4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("history deltas must contain at least one payloadhistory delta serialization failedcoalescible unsaved delta existsbuffer space exhausted; sending this messages would overflow the stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheda newly constructed mount owns its error streamrepository index exceeds SQLite integer rangeINSERT OR REPLACE INTO app_repositories\n         (id, repository_index, state)\n         VALUES (?, ?, ?)SELECT id, repository_index, state\n         FROM app_repositories\n         ORDER BY repository_indexidinvalid app_repositories idinvalid repository indexstateCREATE TABLE IF NOT EXISTS app_repositories (\n            id BLOB PRIMARY KEY,\n            repository_index INTEGER NOT NULL,\n            state BLOB NOT NULL\n        )SELECT 1\n             FROM sqlite_master\n             WHERE type = \'table\' AND name = \'app_repositories\'github.com",0x61,0x109946b38);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x2a,0x1099399f0);
}
