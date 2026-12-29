// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::ensure_mount_tables
// Address: 0x102f2d1b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(mut a0: u64, mut a1: *mut ()) -> i64
{
  let mut v1: u64; // stack - 0x50
  let mut v2: i64; // x0
  let mut v3: *mut *const (); // pc | x21
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: u64; // stack - 0x48
  let mut v6: u64; // stack - 0x40
  let mut v7: *mut *const (); // stack - 0x38
  
  v2 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables();
  if v2 != 0 {
    return v2;
  }
  v3 = *((a1 as i64 + 0x40) as *mut *mut *const ());
  v4 = (*v3)(a0,0x107e6a769,0x101,8,0);
  if SUB168(v4,0) == 1 {
    return SUB168(v4,8);
  }
  v6 = 0x1c;
  v7 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtNtBe_7history10WorktreeIdE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceCs22YO9kUvf1T_14worktree_mount;
  v1 = 0;
  v5 = 0x107e6a86a;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(0x107e6a886,0x13,0x107e6a6b9,0xb,&mut v1);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(0x107e6a886,0x13,0x107e6a655,0xd);
  v6 = 0x29;
  v7 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1H_;
  v1 = 0;
  v5 = 0x107e6a899;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(0x107e6a886,0x13,0x107e6a6ed,5,&mut v1);
  v4 = (*v3)(a0,0x107e6a8c2,0xa9,8,0);
  if SUB168(v4,0) == 1 {
    return SUB168(v4,8);
  }
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(0x107e6a96b,0x23,0x107e6a655,0xd);
  return 0;
}
