// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::custom_provider_settings::parse_positive_integer
// Address: 0x100ad8448; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings22parse_positive_integer(unsigned long a0,unsigned long a1,unsigned char *a2,long a3)
{
  unsigned char v1; // w8
  unsigned int v2; // w12
  char v3 [16]; // x1
  unsigned long v4; // stack - 0x30 | x0
  char *v5; // sp | stack - 0x20 | x8
  char v6 [16]; // x1:x0
  unsigned long v7; // x1
  unsigned char *v8; // x8
  unsigned long v9; // x9
  unsigned long v10; // x11
  unsigned long v11; // stack - 0x28 | x1
  void *v12; // stack - 0x18
  
  v5 = &v4;
  if (a3 != 1) { // branch-flip
    if (!a3) {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app; // return-dupe
      v4 = a0;
      v11 = a1;
      *(unsigned long *)&v6[8] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&v5);
      *(unsigned long *)v6 = 1;
      return *(unsigned __int128 *)v6;
    }
    v1 = *a2;
  }
  else {
    v1 = *a2;
    if ((v1 == 0x2b) || (v1 == 0x2d)) {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      v4 = a0;
      v11 = a1;
      *(unsigned long *)&v6[8] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&v5);
      *(unsigned long *)v6 = 1;
      return *(unsigned __int128 *)v6;
    }
  }
  if (v1 == 0x2b)
    a2 = &a2[1];
  v9 = a3 - (unsigned long)(v1 == 0x2b);
  if (0x11 <= v9) { // branch-flip
    v7 = 0;
    while( true ) {
      if (!v9) goto label_100ad84c4;
      if (SUB168(ZEXT816(v7) * ZEXT816(10),8)) break;
      v10 = v7 * 10;
      v8 = &a2[1];
      v2 = (unsigned int)*a2 - 0x30;
      v7 = v10 + v2;
      if ((9 < v2) || (v9 = v9 - 1, a2 = v8, CARRY8(v10,(unsigned long)v2))) break;
    }
  }
  else if (v9) {
    v7 = 0;
    do {
      v8 = &a2[1];
      if (9 < (unsigned int)*a2 - 0x30) {
        v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        v4 = a0;
        v11 = a1;
        *(unsigned long *)&v6[8] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&v5);
        *(unsigned long *)v6 = 1;
        return *(unsigned __int128 *)v6;
      }
      v7 = v7 * 10 + ((unsigned int)*a2 - 0x30);
      v9 -= 1;
      a2 = v8;
    } while (v9);
label_100ad84c4:
    if (v7) {
      *(unsigned long *)&v3[8] = 0;
      *(unsigned long *)v3 = v7;
      return *(unsigned __int128 *)v3 << 0x40;
    }
  }
label_100ad8518:
  v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v4 = a0;
  v11 = a1;
  *(unsigned long *)&v6[8] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&v5);
  *(unsigned long *)v6 = 1;
  return *(unsigned __int128 *)v6;
}
