// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::worktree_root_for_common_dir
// Address: 0x102f2f228; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount28worktree_root_for_common_dir(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // x1:x0
  
  v1 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name();
  if (((SUB168(v1,0) != core::ptr::null_mut__ && (SUB168(v1,8) == 4)) && (*SUB168(v1,0) == 0x7469672e)) && (v1 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(a1,a2), SUB168(v1,0) != 0)) {
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,SUB168(v1,0),SUB168(v1,8)); // tail-call
    return;
  }
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,a1,a2); // tail-call
  return;
}
