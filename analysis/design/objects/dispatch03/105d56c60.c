// Generated c pseudocode; not original source.
// Address: 0x105d56c60; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtB8_7storage16StorageAllocatorNtB6_19DurableWorktreeFileE17apply_delta_batchB8_(long *a0,void *a1,long *a2) // early-return
{
  long *v1; // stack - 0x160 | x10 | x19 | x2 | x4 | x8 | x9
  unsigned long *******v2; // stack - 0xd8 | x2 | x20
  char v3; // w12
  char v4 [16]; // tmp
  char v5 [8]; // stack - 0xe0 | x19
  unsigned long *******v6; // stack - 0xd8 | x20
  long *v7 [4]; // d0 | d1 | q0 | q1 | stack - 0x160 | stack - 0x168 | stack - 0xb8 | stack - 0xc0 | x0 | x10 | x19 | x2 | x21 | x26 | x8 | x9
  long v8; // d1 | stack - 0x150 | stack - 0x180 | stack - 0xe0 | x0 | x8 | x9
  char v9 [16]; // d0 | q0 | ram 0x109939338 | stack - 0x88 | stack - 0x90 | x21 | x25 | x9
  long v10; // stack - 0xf8 | x8
  char v11 [8]; // q0 | stack - 0x90 | stack - 0xe0 | x19
  long v12; // stack - 0xd8 | x20
  unsigned long v13; // q1 | stack - 0xd8 | x0 | x21 | x26
  unsigned long v14; // d0 | stack - 0x170 | stack - 0xd0 | x0 | x11
  unsigned long v15; // q0 | stack - 0x178 | stack - 0xc8 | x0 | x9
  long *v16; // stack - 0x158 | x0 | x13 | x26
  long v17; // d1 | stack - 0x150 | stack - 0x180 | stack - 0xe0 | x0 | x1 | x11 | x19 | x20 | x8 | x9
  long v18; // x8
  unsigned long v19; // stack - 0xa0 | x10 | x11 | x12 | x13 | x19 | x21 | x25 | x9
  unsigned long v20; // x20
  long v21; // stack - 0xe0 | stack - 0xe8 | x21 | x22
  unsigned long *v22; // x22
  unsigned long v23; // stack - 0x90 | x11 | x12 | x21 | x24 | x25
  unsigned long *v24; // x24
  unsigned long v25; // x23 | x27
  unsigned long v26; // x23 | x27
  long v27; // x28
  long *v28; // stack - 0x160 | x10 | x19 | x2 | x8
  long v29; // stack - 0x158 | x2
  unsigned long v30; // q1 | stack - 0x148 | stack - 0xd8 | x0 | x21 | x26
  unsigned long v31; // d0 | stack - 0x140 | stack - 0x170 | stack - 0xd0 | x0 | x11
  unsigned long v32; // q0 | stack - 0x138 | stack - 0x178 | stack - 0xc8 | x0 | x9
  long *v33; // d0 | stack - 0x130 | stack - 0xc0 | x0 | x26
  long *v34; // q0 | stack - 0x128 | stack - 0xb8
  unsigned long v35; // stack - 0x120
  unsigned long v36; // stack - 0x118
  unsigned long v37; // d0 | stack - 0x110 | stack - 0xa0 | x10 | x11 | x19
  unsigned long v38; // q0 | stack - 0x108
  long v39; // stack - 0xf0 | x19
  long v40; // stack - 0xe8 | x21
  char v41 [16]; // q1 | stack - 0x80 | stack - 0xd0
  unsigned long v42; // d0 | stack - 0xa0 | x10 | x11 | x19
  unsigned int v43; // stack - 0x98 | w8
  unsigned int v44; // stack - 0x94
  char v45 [16]; // q0 | q1 | ram 0x109939348 | stack - 0x80
  
  v25 = ((unsigned long *)a1)[2];
  if (v25) {
    v17 = 0;
    v27 = v25 * 0x110;
    v21 = ((long *)a1)[1];
    do {
      v19 = *(unsigned long *)(v21 + v17);
      if (0 <= (long)v19)
        v19 = 0x12;
      if (!(1L << (v19 & 0x3f) & 0x61713bU)) {
        v19 = a0[5];
        v1 = (long *)a0[4];
        if ((unsigned long)a0[8] <= 1) {
          v19 = a0[8];
          v1 = &a0[4];
        }
        v23 = ((unsigned long *)a1)[8];
        v16 = (long *)*(long *)((long)a1 + 0x38);
        if (((unsigned long *)a1)[0xb] <= 1) {
          v23 = ((unsigned long *)a1)[0xb];
          v16 = (long *)((long)a1 + 0x38);
        }
        if (v19 != v23) goto label_105d56dd0;
        if (v19) {
          v17 = 0;
          goto label_105d56d80;
        }
        break;
      }
      v17 += 0x110;
    } while (v27 - v17);
    goto label_105d56ce4;
  }
  goto label_105d57140;
label_105d56dd0:
  if (!a2) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v11); // return-dupe
    v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb("history delta is missing its authored parentwinning worktree reset is missing its parent worktreeplanned cached snapshot is no longer availableplanned delta is missingplanned base snapshot is missingstored history latest state was not migratedtimeline existence was checked abovecandidate versions come from the snapshot cacherecent snapshot versions are initializedmerge preview requires a worktree mergemerge preview base is missing its worktreemerge preview incoming side is missing its worktreemerge preview target was not materializedmerge preview target is missing its worktreemerge preview result is missing its worktreetimeline runtime state was initialized above",0x2c,v11);
    return v17;
  }
  v28 = a2;
  if (v25 != 1) { // branch-flip
    v17 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_7history17HistoryDeltaBatchNtB5_16StorageAllocatorEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(a2);
    v13 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_7history17HistoryDeltaBatchNtB5_16StorageAllocatorEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&a2[1]);
    v14 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_7history17HistoryDeltaBatchNtB5_16StorageAllocatorEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&a2[2]);
    v15 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_7history17HistoryDeltaBatchNtB5_16StorageAllocatorEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&a2[3]);
    v19 = a2[5];
    v1 = (long *)a2[4];
    if ((unsigned long)a2[8] <= 1) {
      v19 = a2[8];
      v1 = &a2[4];
    }
    v23 = v19 << 5;
    if (2 <= v19) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v23,8);
      if (!v16)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v23); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      memcpy(v16,v1,v23);
      v7[0] = v16;
      v18 = 8;
      v42 = v19;
    }
    else {
      memcpy(v7,v1,v23);
      v18 = 0x20;
    }
    *(unsigned long *)((long)v7 + v18) = v19;
    v43 = *(unsigned int *)&a2[9];
    v33 = v7[0];
    v34 = v7[1];
    v35 = (unsigned long)v7[2];
    v36 = (unsigned long)v7[3];
    v8 = v17;
    v30 = v13;
    v31 = v14;
    v32 = v15;
    v38 = CONCAT44(v44,v43);
    v37 = v42;
    v7[1] = a2;
    if (v17)
      v7[1] = &v8;
  }
  else {
    v8 = 0;
    v7[1] = a2;
  }
  goto label_105d56ee8;
  while( true ) {
    if (v3) { // branch-flip
      if (*(long *)((long)v1 + v17 + 0x11) != *(long *)((long)v16 + v17 + 0x11) || *(long *)((long)v1 + v17 + 9) != *(long *)((long)v16 + v17 + 9)) goto label_105d56dd0;
    }
    else if ((*(long *)((long)v1 + v17 + 9) != *(long *)((long)v16 + v17 + 9) || *(long *)((long)v1 + v17 + 0x11) != *(long *)((long)v16 + v17 + 0x11)) || *(int *)((long)v1 + v17 + 0x19) != *(int *)((long)v16 + v17 + 0x19)) goto label_105d56dd0;
    v17 += 0x20;
    v19 -= 1;
    if (!v19) break;
label_105d56d80:
    if ((*(long *)((long)v1 + v17) != *(long *)((long)v16 + v17)) || (v3 = ((char *)v1)[v17 + 8], v3 != ((char *)v16)[v17 + 8])) goto label_105d56dd0;
  }
label_105d56ce4:
  v28 = NULL;
  v8 = 0;
  v7[1] = a0;
label_105d56ee8:
  v29 = (long)a1 + 0x38;
  memcpy(&v9,&dat_109939338,0x10);
  memcpy(&v45,&dat_109939348,0x10);
  v12 = (unsigned long *******)(v21 + v27);
  *(unsigned long *)v11 = (char[8])v21;
  *(unsigned long *)&v4[8] = 0;
  *(unsigned long *)v4 = (unsigned long)a1;
  *(unsigned __int128 *)v41 = *(unsigned __int128 *)v4 << 0x40;
  v7[0] = (long *)v9;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtBX_14HistoryVersionEEEINtB2_12SpecFromIterBU_INtNtNtNtB1K_4iter8adapters3map3MapINtNtB37_6filter6FilterINtNtB37_10filter_map9FilterMapINtNtB37_9enumerate9EnumerateINtNtNtB1K_5slice4iter4IterNtBX_12HistoryDeltaEENCNvMsi_BX_NtBX_17HistoryDeltaBatch20revised_worktree_ids0ENCNvMs15_BX_INtBX_15HistorySnapshotNtNtBZ_7storage16StorageAllocatorNtBX_19DurableWorktreeFileE25worktree_revision_parents0ENCB6H_s_0EE9from_iterBZ_(&v10,v11);
  if ((*(unsigned long *)&v9[8]) && (v17 = *(unsigned long *)&v9[8] * 0x21 + 0x29, v17))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9 + *(unsigned long *)&v9[8] * -0x20 + -0x20,v17,8);
  v24 = &((unsigned long *)a1)[3];
  v19 = *v24 - (v25 - 1);
  if (v25 - 1 <= *v24) {
    v20 = 1;
    v23 = v19;
    v26 = v25;
    while (v26) {
      if (v23 < v19) goto label_105d57128;
      v45._8_5_ = (undefined5)((unsigned long)*(unsigned long *)((long)a1 + 0x2d) >> 0x18);
      *(unsigned long *)v45 = ((unsigned long *)a1)[5];
      *(unsigned long *)&v9[8] = ((unsigned long *)a1)[4];
      *(unsigned long *)v9 = v23;
      v1 = v28;
      if (v8)
        v1 = &v8;
      memcpy(&v11,&v9,0x10);
      memcpy(&v41,&v45,0x10);
      v17 = __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtB8_7storage16StorageAllocatorNtB6_19DurableWorktreeFileE11apply_deltaB8_(a0,v11,v29,v21,v1);
      if ((v17) || (((v20 < v25 && (v8)) && (v17 = __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtB8_7storage16StorageAllocatorNtB6_19DurableWorktreeFileE11apply_deltaB8_(&v8,v9,v29,v21,0), v17)))) {
        if (v40) {
          v22 = (unsigned long *)(v39 + 0x28);
          v21 = v40;
          do {
            if ((v22[-1]) && (2 <= (unsigned long)v22[4]))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v22,v22[4] << 5,8);
            v22 = &v22[10];
            v21 -= 1;
          } while (v21);
        }
        if (v10)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v10 * 0x50,8);
        if (!v8)
          return v17;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtBE_19DurableWorktreeFileEEBG_(&v8); // return-dupe
        return v17;
      }
      v21 += 0x110;
      v23 += 1;
      v26 -= 1;
      v20 += 1;
      v27 -= 0x110;
      if (!v27) {
        __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtB8_7storage16StorageAllocatorNtB6_19DurableWorktreeFileE25record_worktree_revisionsB8_(a0,v24,&v10);
        __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch13causal_parent(v11,a1);
        v5 = *(unsigned long *)v11;
        v6 = v12;
        v2 = (unsigned long *******)&v12;
        if (!SUB164(*(unsigned __int128 *)v11,0))
          v2 = v12;
        __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe(&a0[4],v24,v2);
        if ((v5) && ((long *)0x2 <= v7[1]))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,(long)v7[1] << 5,8);
        v17 = 0;
        if (!v8)
          return 0;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtBE_19DurableWorktreeFileEEBG_(&v8);
        return v17;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("payload index out of boundshistory delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x37,0x1099399d8);
label_105d57128:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("delta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x20,0x10994bde0);
label_105d57140:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("history deltas must contain at least one payloada worktree merge must be the only payload in its batchworktree text merge identity copies must have equal-length rangesworktree text merges must be sorted and deduplicated by inodeworktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid",0x61,0x109939798);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x2a,0x1099399f0);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v11);
  v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb("history delta is missing its authored parentwinning worktree reset is missing its parent worktreeplanned cached snapshot is no longer availableplanned delta is missingplanned base snapshot is missingstored history latest state was not migratedtimeline existence was checked abovecandidate versions come from the snapshot cacherecent snapshot versions are initializedmerge preview requires a worktree mergemerge preview base is missing its worktreemerge preview incoming side is missing its worktreemerge preview target was not materializedmerge preview target is missing its worktreemerge preview result is missing its worktreetimeline runtime state was initialized above",0x2c,v11);
  return v17;
}
