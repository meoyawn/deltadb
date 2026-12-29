// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::storage_roots_for_source
// Address: 0x102f2ec98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount24storage_roots_for_source(unsigned long *a0,unsigned long a1,unsigned long a2,unsigned char *a3,unsigned long a4,unsigned long a5,unsigned int a6)
{
  char v1 [16]; // q1 | stack - 0x58 | x1:x0
  undefined8 v2; // stack - 0x98 | x20
  char *v3; // stack - 0x88 | x1 | x20 | x8
  char *v4; // d0 | stack - 0x70 | stack - 0x78 | x21 | x22 | x8
  char v5 [16]; // q0 | stack - 0x98 | stack - 0xa0 | x0 | x20 | x21
  char *v6; // stack - 0xb8 | x21
  unsigned long v7; // q1 | stack - 0x58
  void *v8; // x0
  void *v9; // stack - 0x68 | stack - 0x80 | stack - 0xb0 | x0 | x20 | x21
  unsigned long v10; // x0
  char *v11; // stack - 0x70 | stack - 0x88 | stack - 0xb8 | x1 | x20 | x21
  char *v12; // stack - 0x60 | stack - 0x78 | stack - 0xa8 | x22
  undefined8 v13; // stack - 0xa0 | x21 | x23
  void *v14; // stack - 0xb0 | x20
  char *v15; // stack - 0xa8 | x22
  char *v16; // stack - 0x78 | stack - 0x90 | x8
  void *v17; // stack - 0x80 | x0 | x21 | x22
  char *v18; // stack - 0x68 | stack - 0x78 | x1 | x22
  void *v19; // q0 | stack - 0x68 | x0 | x20 | x22
  char *v20; // d1 | stack - 0x60 | stack - 0x78 | x22
  char v21 [16]; // q0 | stack - 0x50
  
  if (a6 & 1) { // branch-flip
    if (*a3 & 1) {
      __RNvCs1aoB3gXmycE_4dirs8home_dir(&v3);
      v11 = v3;
      if (v3 == (char *)0xffffffffffffffff) {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v4);
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount("failed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x2d,&v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      v12 = v18;
      v9 = v17;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v4,v17,v18);
      if (!v4) {
        if (v11)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
        v3 = "the Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)";
        v17 = (void *)0x2a;
        v18 = v19;
        v4 = (char *)0xffffffffffffffff;
        v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs22YO9kUvf1T_14worktree_mount(&v3,&v4);
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      if (0 <= (long)v12) {
        if (v12) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v13 = 1;
          v8 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
          if (!v8) goto label_102f2ecf8;
          v4 = v12;
          v19 = v8;
          memcpy(v8,v9,(unsigned long)v12);
          v20 = v12;
        }
        else {
          v4 = NULL;
          v19 = (void *)0x1;
          v20 = NULL;
        }
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v3,v9,v12,".deltafailed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",6);
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v7,v17,v18,"clonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",6);
        *(unsigned long *)&v1[8] = v7;
        *(unsigned long *)v1 = (unsigned long)v20;
        *a0 = (unsigned long)v4;
        a0[1] = (unsigned long)v19;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v1;
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v21;
        *(char *)&a0[6] = 1;
        if (v3)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v3,1);
        if (!v11)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1); // return-dupe
        return;
      }
      v13 = 0;
label_102f2ecf8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,v12);
      goto label_102f2ed04;
    }
    __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client27managed_git_repository_root(&v4);
    v9 = v19;
    if (v4 == (char *)0xffffffffffffffff) goto label_102f2ee08;
    v11 = v4;
    v12 = v20;
  }
  else {
label_102f2ed04:
    *(unsigned __int128 *)v1 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(a4,a5);
    if (((SUB168(*(unsigned __int128 *)v1,0)) && (SUB168(*(unsigned __int128 *)v1,8) == 4)) && (*SUB168(*(unsigned __int128 *)v1,0) == 0x7469672e)) {
      *(unsigned __int128 *)v1 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(a4,a5);
      if ((SUB168(*(unsigned __int128 *)v1,0)) && (__RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&v3,SUB168(*(unsigned __int128 *)v1,0),SUB168(*(unsigned __int128 *)v1,8)), v3 != (char *)0xffffffffffffffff)) {
        *(unsigned long *)&v5[8] = (unsigned long)v17;
        *(unsigned long *)v5 = (unsigned long)v3;
        v16 = v18;
      }
      else {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v4);
        *(unsigned long *)&v5[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs22YO9kUvf1T_14worktree_mount("git common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x27,&v4);
        *(unsigned long *)v5 = 0xffffffffffffffff;
      }
    }
    else {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(v5,a4,a5);
    }
    v13 = *(unsigned long *)v5;
    v2 = *(unsigned long *)&v5[8];
    v9 = (void *)*(unsigned long *)&v5[8];
    if (*(unsigned long *)v5 == -1) {
label_102f2ee08:
      *a0 = 0xffffffffffffffff;
      a0[1] = (unsigned long)v9;
      return;
    }
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v6,*(unsigned long *)&v5[8],v16,".deltafailed to determine the Runner home directorythe Runner home directory must be absoluteclonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",6);
    if (v13)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v13,1);
    v9 = v14;
    v11 = v6;
    v12 = v15;
  }
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v4,v9,v12,"worktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",9);
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v7,v9,v12,"clonesworktreesINSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",6);
  *a0 = (unsigned long)v4;
  a0[1] = (unsigned long)v19;
  a0[2] = (unsigned long)v20;
  a0[3] = v7;
  *(char (*)[16])&a0[4] = *(unsigned __int128 *)v21;
  *(char *)&a0[6] = 0;
  if (!v11)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
  return;
}
