// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::read_file::format_worktree_read_error
// Address: 0x106e15828; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools9read_file26format_worktree_read_error(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) -> u64
{
  let mut v1: u64; // stack - 0x68 | x0
  let mut v2: u64; // stack - 0x58 | x3
  let mut v3: *mut u64; // stack - 0x50 | x9
  let mut v4: u64; // x0 | x19
  let mut v5: u64; // stack - 0x60 | x1
  let mut v6: *mut *const (); // stack - 0x48
  let mut v7: u64; // stack - 0x40 | x2
  let mut v8: *mut *const (); // stack - 0x38
  let mut v9: *mut u64; // stack - 0x30 | x8
  let mut v10: *mut *const (); // stack - 0x28
  
  v3 = &mut v1;
  v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v8 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v9 = &mut v2;
  v10 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v1 = a0;
  v5 = a1;
  v2 = a3;
  v7 = a2;
  v4 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x107e85dda,&mut v3);
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
  return v4;
}
