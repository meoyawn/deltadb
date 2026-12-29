// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::telemetry::worktree_merge_progress_snapshot
// Address: 0x1039b5104; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common9telemetry32worktree_merge_progress_snapshot(mut a0: *mut struct_55, mut a1: *mut i64)
{
  let mut v1: u32; // w8
  let mut v2: u32; // w0 | w21
  let mut v3: u32; // w0 | w22
  let mut v4: u32; // w0
  let mut v5: u64; // x8
  let mut v6: u64; // x23
  let mut v7: u64; // x24
  let mut v8: u64; // x25
  let mut v9: u64; // x26
  
  v5 = (__RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress5phase() & 0xff) as u64;
  v6 = *((v5 * 8 + 0x108297b78) as *mut u64);
  v7 = *((v5 * 8 + 0x1097591f8) as *mut u64);
  v1 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress11merge_stage(a1) & 0xff;
  v8 = *((v1 as u64 * 8 + 0x108297bb0) as *mut u64);
  v9 = *((v1 as u64 * 8 + 0x109759230) as *mut u64);
  v2 = __RNvMs_NtCs3D23YHuNlAj_7deltadb23worktree_merge_progressNtB4_21WorktreeMergeProgress13apply_retries(*a1 + 0x10);
  v3 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress16worktrees_merged(a1);
  v4 = __RNvMs_NtCsd3o7nXBhynO_6thread23worktree_merge_progressNtB4_28WorktreeMergeAttemptProgress14text_conflicts(a1);
  (*a0).field_0x0 = v7;
  (*a0).field_0x8 = v6;
  (*a0).field_0x10 = v9;
  (*a0).field_0x18 = v8;
  (*a0).field_0x20 = v2;
  (*a0).field_0x24 = v3;
  (*a0).field_0x28 = v4;
  return;
}
