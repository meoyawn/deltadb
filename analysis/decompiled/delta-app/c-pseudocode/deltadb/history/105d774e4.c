// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history::HistoryDeltaBatch>::worktree_merge
// Address: 0x105d774e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch14worktree_merge(void *a0)
{
  long *v1; // tmp
  long v2; // x0 | x9
  long v3; // x8
  long v4; // x0 | x9
  
  v3 = ((long *)a0)[2] * 0x110;
  v4 = ((long *)a0)[1] + -0x110;
  do {
    if (!v3)
      return 0;
    v2 = v4 + 0x110;
    v1 = (long *)(v4 + 0x110);
    v3 -= 0x110;
    v4 = v2;
  } while (*v1 < 0);
  return v2;
}
