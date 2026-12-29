// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::client_api_error_report
// Address: 0x101e93fe8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsf6Ugp14WWaS_9delta_app23client_api_error_report(void *a0,unsigned long *a1,unsigned long a2)
{
  char v1 [24]; // stack - 0x80
  unsigned long *v2; // stack - 0x68 | x0 | x9
  unsigned short v3; // stack - 0x42 | w9
  char v4 [30]; // stack - 0x60
  unsigned long **v5; // stack - 0x40 | x9
  unsigned long v6; // x10 | x9
  void *v7; // stack - 0x38
  unsigned short *v8; // stack - 0x30 | x9
  void *v9; // stack - 0x28
  
  v6 = *a1 ^ 0x8000000000000000;
  if (0 <= (long)*a1)
    v6 = 3;
  if (2 < (long)v6) {
    if (v6 == 3) {
      v3 = *(unsigned short *)&a1[6];
      v5 = &v2;
      v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
      v8 = &v3;
      v9 = __RNvXs3_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3imptNtB9_7Display3fmt;
      v2 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x10938aea8,&v5);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(a0,v4,0x1095fa910);
      return;
    }
    if (v6 == 4) {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0d01,0x20,0x1095fa928); // tail-call
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0d21,0x17,0x1095fa940); // tail-call
    return;
  }
  if (v6 <= 1) {
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0ce4,0xe,0x1095fa8c8);
    ((char *)a0)[0x128] = 0;
    return;
  }
  if (a2 & 1) {
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0cf2,0xf,0x1095fa8f8);
    ((char *)a0)[0x128] = 0;
    return;
  }
  v2 = &a1[1];
  v5 = &v2;
  v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v1,0x10938ae94,&v5);
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(a0,v1,0x1095fa8e0);
  ((char *)a0)[0x128] = 0;
  return;
}
