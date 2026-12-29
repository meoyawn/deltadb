// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::unavailable_tool_output_error
// Address: 0x106e18fa4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCsjRfj4QlNGuc_5tools29unavailable_tool_output_error(unsigned long a0,int a1)
{
  int v1; // stack - 0x24 | w1
  long v2; // stack - 0x60 | x1
  int *v3; // stack - 0x48 | x8
  unsigned long v4; // stack - 0x68 | x0
  unsigned long v5; // x0 | x19
  unsigned long v6; // stack - 0x58 | x8
  unsigned long v7; // stack - 0x50
  void *v8; // stack - 0x40
  long *v9; // stack - 0x38 | x8
  void *v10; // stack - 0x30
  
  v4 = a0; // branch-flip
  if (a1) {
    v3 = &v1;
    v8 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3num7nonzeroINtB5_7NonZeromENtNtB9_3fmt7Display3fmtCsjRfj4QlNGuc_5tools;
    v1 = a1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x1093ab5ac,&v3);
  }
  else {
    v2 = 0;
    v6 = 1;
    v7 = 0;
  }
  v3 = (int *)&v4;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCsd3o7nXBhynO_6thread11tool_output16ToolOutputHandleNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v9 = &v2;
  v10 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x107e8f26c,&v3);
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
  return v5;
}
