// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::initialize_mount_tables
// Address: 0x102f2e9b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables(unsigned long a0)
{
  long v1; // tmp
  int v2; // stack - 0x4c | w22
  void *v3; // stack - 0x48 | x19
  long v4; // stack - 0x50 | w22 | w8 | x0 | x21 | x8
  unsigned int v5; // stack - 0x4c | stack - 0x54 | w8
  long v6; // x0
  unsigned long v7; // x22
  void *v8; // stack - 0x48 | x19
  unsigned long v9; // stack - 0x40
  void *v10; // stack - 0x38
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&v4,a0);
  v3 = v8;
  v1 = v4;
  if (v4) {
    v7 = ((unsigned long *)v8)[7];
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&v4,v4,v7,"worktree_mount_schema_version.deltafailed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x1d);
    if ((int)v4 != 1) {
      v5 = ((unsigned int *)&v4)[1];
      if (4 <= ((unsigned int *)&v4)[1]) { // branch-flip
        v4 = &v5;
        v8 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v9 = 0x107e6aaa4;
        v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&v4);
      }
      else {
        v6 = __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12ensure_table(v1,v3);
        if (!v6) {
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&v4,v1,v7,"worktree_mount_schema_version.deltafailed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x1d);
          if ((int)v4 == 1)
            return (long)v8;
          v2 = ((int *)&v4)[1];
          v6 = __RNvCs22YO9kUvf1T_14worktree_mount19ensure_mount_tables(v1,v3);
          if (!v6) {
            if (v2)
              return 0;
            v6 = __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import6import(a0);
            if (!v6) {
              __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&v4,a0);
              if (v4)
                return __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v4,v8,"worktree_mount_schema_version.deltafailed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x1d,3); // tail-call
              return (long)v8;
            }
          }
        }
      }
      return v6;
    }
  }
  return (long)v8;
}
