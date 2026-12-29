// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::directory_mount::paths_overlap
// Address: 0x102f68c44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs22YO9kUvf1T_14worktree_mount15directory_mount13paths_overlap(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) -> u64
{
  if __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath11starts_with(a0,a1,a2,a3) & 1 != 0 {
    return 1;
  }
  return __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath11starts_with(a2,a3,a0,a1); // tail-call
}
