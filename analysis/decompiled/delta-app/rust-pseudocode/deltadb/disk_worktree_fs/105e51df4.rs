// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::disk_worktree_fs::remove_dir_all_clearing_permissions
// Address: 0x105e51df4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb16disk_worktree_fs35remove_dir_all_clearing_permissions(mut a0: u64, mut a1: u64) // return-dupe x4
{
  let mut v1: i64; // stack - 0x48 | x8
  let mut v2: u64; // x0 | x23
  let mut v3: *mut *const (); // pc | x8
  let mut v4: u64; // x22
  
  v2 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs14remove_dir_all(a0,a1);
  if v2 == 0 {
    return;
  }
  v4 = v2 & 3;
  if 2 <= v4 { // branch-flip
    if v4 != 2 { // branch-flip
      if (v2 >> 0x20) as u32 & 0xff != 1 {
        return;
      }
    }
    else {
      v3 = *((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ());
      if (*v3)(v2 >> 0x20) & 0xff != 1 {
        return;
      }
    }
  }
  else if v4 != 0 { // branch-flip
    if *((v2 + 0x1f) as *mut u8) != 0x1 {
      return;
    }
  }
  else if *((v2 + 0x10) as *mut u8) != 0x1 {
    return;
  }
  if (2 <= v4 - 2 && (v4 != 0)) {
    v1 = v2 - 1;
    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v1);
  }
  __RNvNtCs3D23YHuNlAj_7deltadb16disk_worktree_fs28grant_owner_directory_access(a0,a1);
  __RNvNtNtCs82bWklYMk3w_3std3sys2fs14remove_dir_all(a0,a1);
  return;
}
