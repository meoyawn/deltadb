// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::merge_worktrees::thread_title
// Address: 0x1033fe138; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools15merge_worktrees12thread_title(long *a0,unsigned long a1)
{
  long v1; // stack - 0xa0 | x22
  long v2; // stack - 0xa8 | x21
  long v3; // d0 | stack - 0x78
  long *v4; // stack - 0x60 | x8
  char v5; // stack - 0x41
  long v6; // d0 | stack - 0xa0 | x22
  long v7; // q0 | stack - 0x98 | x1
  long v8; // q0 | stack - 0x70
  long v9; // stack - 0x68 | x8
  unsigned long v10; // stack - 0x58
  unsigned long v11; // stack - 0x50
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread4name(&v2,a1);
  if (v2 != -1) {
    v1 = v6;
    if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(v6,v7),8)) {
      a0[1] = v6;
      a0[2] = v7;
      *a0 = v2;
      return;
    }
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v2,1);
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v2,a1);
  v3 = 0;
  v8 = 1;
  v11 = 0x60000020;
  v4 = &v3;
  v9 = 0;
  v10 = 0x1096a3058;
  if (!__RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v2,&v4)) {
    *a0 = v3;
    a0[1] = v8;
    a0[2] = v9;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyToStrError_privDownloadFailedInvalidContentUnsupportedFormatUnsupportedResponseFieldIdWorktreeLabelInvalidMarkerReadInvalidDataReadTypeMismatchOutOfRangePendingWorktreeLoadError",0x37,&v5,0x1096a25b0,0x1096a3088); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
