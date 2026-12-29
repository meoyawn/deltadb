// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::disk_worktree_fs::remove_dir_all_clearing_permissions
// Address: 0x105e51df4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb16disk_worktree_fs35remove_dir_all_clearing_permissions(unsigned long a0,unsigned long a1) // return-dupe x4
{
  long v1; // stack - 0x48 | x8
  unsigned long v2; // x0 | x23
  void *v3; // pc | x8
  unsigned long v4; // x22
  
  v2 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs14remove_dir_all(a0,a1);
  if (!v2)
    return;
  v4 = v2 & 3;
  if (2 <= v4) { // branch-flip
    if (v4 != 2) { // branch-flip
      if (((unsigned int)(v2 >> 0x20) & 0xff) != 1)
        return;
    }
    else {
      v3 = *(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8);
      if (((*v3)(v2 >> 0x20) & 0xff) != 1)
        return;
    }
  }
  else if (v4) { // branch-flip
    if (*(char *)(v2 + 0x1f) != '\x01')
      return;
  }
  else if (*(char *)(v2 + 0x10) != '\x01')
    return;
  if ((2 <= v4 - 2) && (v4)) {
    v1 = v2 - 1;
    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v1);
  }
  __RNvNtCs3D23YHuNlAj_7deltadb16disk_worktree_fs28grant_owner_directory_access(a0,a1);
  __RNvNtNtCs82bWklYMk3w_3std3sys2fs14remove_dir_all(a0,a1);
  return;
}
