// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100018c3c

unsigned long __RNvCs40CL2fjZNU_5delta21require_account_store(long a0,char a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1; // stack - 0x70 | x2
  char v2 [24]; // stack - 0x40
  unsigned long *v3; // stack - 0x60
  unsigned long v4 [2]; // stack - 0x50
  unsigned long v5; // x0
  unsigned long v6; // stack - 0x68 | x3
  void *v7; // stack - 0x58
  unsigned long v8; // stack - 0x28
  unsigned long v9; // stack - 0x20
  unsigned short v10; // stack - 0x18
  
  if (a0) // branch-flip
    v5 = 0x10072c15a;
  else {
    if (a1 != '\x02')
      return 0;
    v5 = 0x10072c175;
  }
  v3 = &v1;
  v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
  v1 = a2;
  v6 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,v5,&v3);
  v9 = 0x12;
  v10 = 0xf00;
  v8 = 0x10067ae81;
  v4[0] = 0;
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v4);
}