// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::move_to_applications::ensure_command_succeeded
// Address: 0x1010ccab8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs8hsSsqM5tuH_9delta_app20move_to_applications24ensure_command_succeeded(void *a0,unsigned long a1,unsigned long a2)
{
  long v1; // stack - 0xb0 | x1
  long v2; // stack - 0x88 | x1
  unsigned long v3; // stack - 0xe8 | x1
  unsigned long v4; // stack - 0xc0 | x0
  unsigned long v5; // stack - 0x98 | x0
  char v6 [24]; // stack - 0xd8
  unsigned long *v7; // stack - 0x70 | x8
  unsigned __int128 v8; // x1:x0
  unsigned long v9; // stack - 0xe0 | x2
  unsigned long v10; // stack - 0xb8 | x1
  unsigned long v11; // stack - 0xa8 | x19
  unsigned long v12; // stack - 0xa0 | x1
  unsigned long v13; // stack - 0x90 | x1
  unsigned long v14; // stack - 0x80 | x20
  unsigned long v15; // stack - 0x78 | x1
  void *v16; // stack - 0x68
  int *v17; // stack - 0x60 | x21
  void *v18; // stack - 0x58
  unsigned long *v19; // stack - 0x50 | x8
  void *v20; // stack - 0x48
  unsigned long *v21; // stack - 0x40 | x8
  void *v22; // stack - 0x38
  
  if (!*(int *)((long)a0 + 0x30))
    return 0;
  v3 = a1;
  v9 = a2;
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&v1,((unsigned long *)a0)[4],((unsigned long *)a0)[5]);
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v11,v12);
  v10 = SUB168(v8,8);
  v4 = SUB168(v8,0);
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&v2,((unsigned long *)a0)[1],((unsigned long *)a0)[2]);
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v14,v15);
  v13 = SUB168(v8,8);
  v5 = SUB168(v8,0);
  v7 = &v3;
  v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v18 = __RNvXsI_NtCs82bWklYMk3w_3std7processNtB5_10ExitStatusNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v19 = &v4;
  v20 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v21 = &v5;
  v22 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v17 = (int *)((long)a0 + 0x30);
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109367e52,&v7);
  if (1 <= v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v2,1);
  if (1 <= v1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v1,1);
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v6);
}
