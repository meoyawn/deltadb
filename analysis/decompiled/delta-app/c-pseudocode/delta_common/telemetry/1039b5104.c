// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::telemetry::worktree_merge_progress_snapshot
// Address: 0x1039b5104; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common9telemetry32worktree_merge_progress_snapshot(struct_55 *a0,long *a1)
{
  unsigned int v1; // w8
  unsigned int v2; // w0 | w21
  unsigned int v3; // w0 | w22
  unsigned int v4; // w0
  unsigned long v5; // x8
  unsigned long v6; // x23
  unsigned long v7; // x24
  unsigned long v8; // x25
  unsigned long v9; // x26
  
  v5 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress5phase() & 0xff;
  v6 = *(unsigned long *)(v5 * 8 + 0x108297b78);
  v7 = *(unsigned long *)(v5 * 8 + 0x1097591f8);
  v1 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress11merge_stage(a1) & 0xff;
  v8 = *(unsigned long *)(v1 * 8UL + 0x108297bb0);
  v9 = *(unsigned long *)(v1 * 8UL + 0x109759230);
  v2 = __RNvMs_NtCs3D23YHuNlAj_7deltadb23worktree_merge_progressNtB4_21WorktreeMergeProgress13apply_retries(*a1 + 0x10);
  v3 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress16worktrees_merged(a1);
  v4 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress14text_conflicts(a1);
  a0->field_0x0 = v7;
  a0->field_0x8 = v6;
  a0->field_0x10 = v9;
  a0->field_0x18 = v8;
  a0->field_0x20 = v2;
  a0->field_0x24 = v3;
  a0->field_0x28 = v4;
  return;
}
