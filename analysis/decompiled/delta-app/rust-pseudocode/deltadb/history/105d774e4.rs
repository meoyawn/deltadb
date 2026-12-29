// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history::HistoryDeltaBatch>::worktree_merge
// Address: 0x105d774e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch14worktree_merge(mut a0: *mut ()) -> i64
{
  let mut v1: *mut i64; // tmp
  let mut v2: i64; // x0 | x9
  let mut v3: i64; // x8
  let mut v4: i64; // x0 | x9
  
  v3 = *((a0 as i64 + 0x10) as *mut i64) * 0x110;
  v4 = *((a0 as i64 + 8) as *mut i64) + -0x110;
  loop {
    if v3 == 0 {
      return 0;
    }
    v2 = v4 + 0x110;
    v1 = (v4 + 0x110) as *mut i64;
    v3 -= 0x110;
    v4 = v2;
    if !(*v1 < 0) {
      break;
    }
  }
  return v2;
}
