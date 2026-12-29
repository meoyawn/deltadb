// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::read_file::format_worktree_read_error
// Address: 0x106e15828; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCsjRfj4QlNGuc_5tools9read_file26format_worktree_read_error(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1; // stack - 0x68 | x0
  unsigned long v2; // stack - 0x58 | x3
  unsigned long *v3; // stack - 0x50 | x9
  unsigned long v4; // x0 | x19
  unsigned long v5; // stack - 0x60 | x1
  void *v6; // stack - 0x48
  unsigned long v7; // stack - 0x40 | x2
  void *v8; // stack - 0x38
  unsigned long *v9; // stack - 0x30 | x8
  void *v10; // stack - 0x28
  
  v3 = &v1;
  v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v8 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v9 = &v2;
  v10 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v1 = a0;
  v5 = a1;
  v2 = a3;
  v7 = a2;
  v4 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x107e85dda,&v3);
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v2);
  return v4;
}
