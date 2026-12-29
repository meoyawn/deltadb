// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::chunk::panic_out_of_bounds
// Address: 0x106f55f9c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb5chunk19panic_out_of_bounds(unsigned long a0,unsigned long a1)
{
  unsigned long v1; // stack - 0x40 | x0
  unsigned long v2; // stack - 0x38 | x1
  char *v3; // sp | stack - 0x30 | x9
  void *v4; // stack - 0x28
  unsigned long *v5; // stack - 0x20 | x9
  void *v6; // stack - 0x18
  
  v3 = &v1;
  v4 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v5 = &v2;
  v6 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v1 = a0;
  v2 = a1;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437428,&v3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
