// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::skill_file_path_for_directory
// Address: 0x10542ed2c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills29skill_file_path_for_directory(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  char **v1; // stack - 0x48 | x22
  void *v2; // stack - 0x40 | x2 | x20
  char **v3; // stack - 0x48 | x22 | x8
  char *v4; // stack - 0x58
  void *v5; // stack - 0x40 | x0 | x2 | x20 | x21 | x3
  unsigned long v6; // stack - 0x50
  void *v7; // stack - 0x40 | x2 | x20
  long v8; // stack - 0x38 | x3
  
  v4 = "SKILL.mdUsernameTag name--deletedetachedattachedResponsefd != -1Split Up";
  v6 = 8;
  __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(&v3,"SKILL.mdUsernameTag name--deletedetachedattachedResponsefd != -1Split Up",8,0,0x1098b9ec8);
  v2 = v7;
  v1 = v3;
  v5 = v7;
  if (v3 != (char **)0xfffffffffffffffe) {
    if (v3 == (char **)0xffffffffffffffff) {
      if (v7) {
        __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath4join(a0,a1,a2,v7,v8); // tail-call
        return;
      }
      goto label_10542edb8;
    }
    v3 = &v4;
    v7 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCswNYa5su7Pa_12agent_skills;
    v5 = (long)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(&v3);
    if (v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
  }
  v8 = (long)v5;
label_10542edb8:
  *a0 = 0xffffffffffffffff;
  a0[1] = v8;
  return;
}
