// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10064d9e8

void __RNvCs40CL2fjZNU_5delta17unexpected_result(unsigned long a0,unsigned long a1)
{
  unsigned long v1; // stack - 0x70 | x0
  char v2 [24]; // stack - 0x50
  char *v3; // sp | stack - 0x20 | x8
  unsigned long v4 [2]; // stack - 0x60
  unsigned long v5; // stack - 0x68 | x1
  char *v6; // stack - 0x38
  unsigned long v7; // stack - 0x30
  unsigned short v8; // stack - 0x28
  void *v9; // stack - 0x18
  
  v3 = &v1;
  v9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
  v1 = a0;
  v5 = a1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10072bfc6,&v3);
  v7 = 0x11;
  v8 = 0x1000;
  v6 = "unexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
  v4[0] = 0;
  __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v4);
  return;
}