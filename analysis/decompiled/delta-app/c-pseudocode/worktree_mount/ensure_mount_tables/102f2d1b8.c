// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::ensure_mount_tables
// Address: 0x102f2d1b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(unsigned long a0,void *a1)
{
  unsigned long v1; // stack - 0x50
  long v2; // x0
  void *v3; // pc | x21
  unsigned __int128 v4; // x1:x0
  unsigned long v5; // stack - 0x48
  unsigned long v6; // stack - 0x40
  void *v7; // stack - 0x38
  
  v2 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables();
  if (v2)
    return v2;
  v3 = ((void **)a1)[8];
  v4 = (*v3)(a0,0x107e6a769,0x101,8,0);
  if (SUB168(v4,0) == 1)
    return SUB168(v4,8);
  v6 = 0x1c;
  v7 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtNtBe_7history10WorktreeIdE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceCs22YO9kUvf1T_14worktree_mount;
  v1 = 0;
  v5 = 0x107e6a86a;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(0x107e6a886,0x13,0x107e6a6b9,0xb,&v1);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(0x107e6a886,0x13,0x107e6a655,0xd);
  v6 = 0x29;
  v7 = __RNvYNCINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtBa_16AppTableRegistry25register_versioned_columnNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceB1H_;
  v1 = 0;
  v5 = 0x107e6a899;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry8register(0x107e6a886,0x13,0x107e6a6ed,5,&v1);
  v4 = (*v3)(a0,0x107e6a8c2,0xa9,8,0);
  if (SUB168(v4,0) == 1)
    return SUB168(v4,8);
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB4_16AppTableRegistry29register_non_retaining_column(0x107e6a96b,0x23,0x107e6a655,0xd);
  return 0;
}
