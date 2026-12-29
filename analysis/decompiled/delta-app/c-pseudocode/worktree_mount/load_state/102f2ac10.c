// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::load_state
// Address: 0x102f2ac10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount10load_state(long *a0,unsigned long a1)
{
  long v1; // tmp
  void *v2; // stack - 0xd8 | x22
  long v3; // stack - 0x58 | stack - 0xd0 | x23
  long v4; // stack - 0x68 | stack - 0xe0 | w8 | x21 | x8 | x9
  void *v5; // stack - 0xd8 | x0 | x22 | x8
  char v6 [8]; // stack - 0x50
  long v7; // stack - 0x64 | stack - 0x68 | x8
  long v8; // x9
  long v9; // d0 | stack - 0x58 | stack - 0xa0 | stack - 0xd0 | x23
  void *v10; // q0 | stack - 0x50 | stack - 0x98 | stack - 0xc8 | x8
  long v11; // d1 | stack - 0x90 | stack - 0xc0 | x10
  long v12; // q1 | stack - 0x88 | stack - 0xb8
  long v13; // d0 | d1 | stack - 0x80 | stack - 0xb0
  long v14; // q0 | q1 | stack - 0x78 | stack - 0xa8
  void *v15; // stack - 0x60 | stack - 0xd8 | x8
  long v16; // stack - 0x48 | stack - 0xc0 | x10
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&v4);
  v1 = v4;
  if (!v4) {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v5);
    __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(a0,a1);
    return;
  }
  v2 = v5;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&v4,v4,v5,"worktree_mount_schema_version.deltafailed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x1d);
  if ((int)v4 != 1) { // branch-flip
    v7 = CONCAT44(((unsigned int *)&v7)[1],((unsigned int *)&v4)[1]);
    if (4 <= ((unsigned int *)&v4)[1]) { // branch-flip
      v4 = &v7;
      v5 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
      v9 = 0x107e6aaa4;
      v10 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
      a0[1] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a2f0b,&v4);
    }
    else {
      (**(void **)&v2[0x18])(&v4,v1,0x107e6a6fe,0x6b,8,0);
      v3 = v9;
      if (v4 != (long *)0xffffffffffffffff) {
        v16 = v11;
        v7 = v4;
        v15 = v5;
        v8 = *(long *)v10;
        *(long *)v10 = v8 + -1;
        if (!(v8 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v6);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&v7);
        if (v7)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7 * 0x28,8);
        if (v3) // branch-flip
          __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(v1,v2);
        else {
          __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import4load(&v4,a1);
        }
        if (v4) {
          *a0 = v4;
          a0[1] = (long)v5;
          a0[2] = v9;
          a0[3] = (long)v10;
          a0[4] = v11;
          a0[5] = v12;
          a0[6] = v13;
          a0[7] = v14;
          return;
        }
      }
      a0[1] = (long)v5;
    }
  }
  else {
    a0[1] = (long)v5;
  }
  *a0 = 0;
  return;
}
