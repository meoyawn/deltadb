// Generated c pseudocode; not original source.
// Address: 0x105d77518; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch16first_payload_id(long *a0,void *a1)
{
  unsigned long v1; // x9
  unsigned long v2; // x10
  long v3; // q0
  
  if (((long *)a1)[2]) { // branch-flip
    v1 = ((long *)a1)[2] - 1;
    v2 = ((unsigned long *)a1)[3];
    if (v1 <= v2) {
      v3 = ((long *)a1)[5];
      a0[1] = ((long *)a1)[4];
      a0[2] = v3;
      *(unsigned long *)((long)a0 + 0x15) = *(unsigned long *)((long)a1 + 0x2d);
      *a0 = v2 - v1;
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history deltas must contain at least one payloada worktree merge must be the only payload in its batchworktree text merge identity copies must have equal-length rangesworktree text merges must be sorted and deduplicated by inodeworktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid",0x30,0x109939a08);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x2a,0x1099399f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
