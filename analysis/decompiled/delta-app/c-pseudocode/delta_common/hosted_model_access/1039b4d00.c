// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::hosted_model_access::organization_data_privacy_url
// Address: 0x1039b4d00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access29organization_data_privacy_url(long a0,unsigned char *a1,unsigned long a2,unsigned long a3)
{
  unsigned char v1; // w12
  unsigned char v2; // w11 | w14
  unsigned long v3; // stack - 0x70 | x2
  long v4; // stack - 0x50 | x0
  unsigned long v5; // stack - 0x60
  long *v6; // stack - 0x40 | x9
  int v7; // w10
  unsigned char *v8; // x11 | x13
  unsigned int v9; // w12 | w14
  unsigned long v10; // stack - 0x68 | x3
  unsigned long v11; // stack - 0x58
  unsigned char *v12; // stack - 0x48 | x1 | x9
  void *v13; // stack - 0x38
  char *v14; // sp | stack - 0x30 | x9
  void *v15; // stack - 0x28
  unsigned long *v16; // stack - 0x20 | x9
  void *v17; // stack - 0x18
  
  v14 = &v3;
  v5 = 0x1082937bb;
  v11 = 0xc;
  do {
    v12 = a1;
    if (!v12) break;
    v8 = &v12[a0 + -1];
    v7 = (unsigned int)(char)*v8;
    if (v7 <= -1) {
      v8 = &v12[a0 + -2];
      v1 = *v8;
      if (-0x40 <= (char)v1) // branch-flip
        v9 = (int)(char)v1 & 0x1f;
      else {
        v8 = &v12[a0 + -3];
        v2 = *v8;
        if ('\xc0' <= (char)v2) // branch-flip
          v9 = (int)(char)v2 & 0xf;
        else {
          v8 = &v12[a0 + -4];
          v9 = v2 & 0x3f | (*v8 & 7) << 6;
        }
        v9 = v1 & 0x3f | v9 << 6;
      }
      v7 = v7 & 0x3f | v9 << 6;
    }
    a1 = &v8[-a0];
  } while (v7 == 0x2f);
  v6 = &v4;
  v13 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v16 = &v5;
  v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v3 = a2;
  v10 = a3;
  v4 = a0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10938027e,&v6);
  return;
}
