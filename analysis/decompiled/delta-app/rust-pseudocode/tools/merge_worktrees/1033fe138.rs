// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::merge_worktrees::thread_title
// Address: 0x1033fe138; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools15merge_worktrees12thread_title(mut a0: *mut i64, mut a1: u64)
{
  let mut v1: i64; // stack - 0xa0 | x22
  let mut v2: i64; // stack - 0xa8 | x21
  let mut v3: i64; // d0 | stack - 0x78
  let mut v4: *mut i64; // stack - 0x60 | x8
  let mut v5: u8; // stack - 0x41
  let mut v6: i64; // d0 | stack - 0xa0 | x22
  let mut v7: i64; // q0 | stack - 0x98 | x1
  let mut v8: i64; // q0 | stack - 0x70
  let mut v9: i64; // stack - 0x68 | x8
  let mut v10: u64; // stack - 0x58
  let mut v11: u64; // stack - 0x50
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread4name(&mut v2,a1);
  if v2 != -1 {
    v1 = v6;
    if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v6,v7),8) != 0 {
      a0[1] = v6;
      a0[2] = v7;
      *a0 = v2;
      return;
    }
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v2,1);
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v2,a1);
  v3 = 0;
  v8 = 1;
  v11 = 0x60000020;
  v4 = &mut v3;
  v9 = 0;
  v10 = 0x1096a3058;
  if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v2,&mut v4) == 0 {
    *a0 = v3;
    a0[1] = v8;
    a0[2] = v9;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyToStrError_privDownloadFailedInvalidContentUnsupportedFormatUnsupportedResponseFieldIdWorktreeLabelInvalidMarkerReadInvalidDataReadTypeMismatchOutOfRangePendingWorktreeLoadError_,0x37,&mut v5,0x1096a25b0,0x1096a3088); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
