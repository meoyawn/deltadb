// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::window_title
// Address: 0x1038f1fa0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs5yj3heXl1W2_12delta_common12window_title(unsigned long *a0,long a1,unsigned long a2)
{
  long v1; // stack - 0x50 | x0 | x21
  char *v2; // sp | stack - 0x40 | x8
  unsigned int *v3; // x0
  unsigned long v4; // stack - 0x48 | x1 | x20
  void *v5; // stack - 0x38
  
  if ((a1) && (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(),8))) {
    v5 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
    v1 = a1;
    v4 = a2;
    v2 = &v1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x1093b7649,&v2);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
  if (v3) {
    *(char *)&v3[1] = 0x61;
    *v3 = 0x746c6544;
    *a0 = 5;
    a0[1] = (unsigned long)v3;
    a0[2] = 5;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
