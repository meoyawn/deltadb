// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::SessionSignInSource>::report_local_error
// Address: 0x100c674cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs7_Cs8hsSsqM5tuH_9delta_appNtB5_19SessionSignInSource18report_local_error(unsigned long a0,char (*a1)[16],unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5) // return-dupe
{
  unsigned long v1; // stack - 0xe0 | x3
  unsigned long v2; // stack - 0xe8 | x2
  unsigned long *v3; // stack - 0xd0 | x0 | x8
  unsigned long v4 [2]; // stack - 0xb0
  char v5; // stack - 0x21
  char v6 [16]; // q0 | stack - 0xa0
  unsigned long v7; // stack - 0xd8 | x4
  void *v8; // stack - 0xc8
  unsigned long *v9; // stack - 0xc0 | x8
  void *v10; // stack - 0xb8
  char v11 [16]; // d0 | q0 | q1 | ram 0x106fe7010 | ram 0x106fe7018 | stack - 0x88 | stack - 0x90
  char *v12; // stack - 0x80 | x8
  unsigned long v13; // d0 | ram 0x107397500 | stack - 0x78
  unsigned long v14; // q0 | ram 0x107397508 | stack - 0x70
  unsigned long v15; // stack - 0x68
  unsigned long v16; // stack - 0x60
  unsigned long v17; // d0 | ram 0x10780c200 | stack - 0x58
  unsigned long v18; // stack - 0x50
  unsigned long **v19; // stack - 0x48 | x10
  unsigned long *v20; // stack - 0x40 | x8
  unsigned long v21; // stack - 0x38
  
  v2 = a2;
  v1 = a3;
  v7 = a4;
  if (dat_109a3e0f8) {
    v3 = &v1;
    v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v9 = &v2;
    v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCs6SvTSpOxgPN_6anyhow5ErrorNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v4[0] = 0;
    v15 = 0x107806481;
    v16 = 9;
    v19 = &v3;
    v18 = 0x107809e38;
    *(unsigned __int128 *)v6 = ZEXT816(0x107806481) << 0x40;
    *(unsigned long *)&v11[8] = dat_106fe7018;
    *(unsigned long *)v11 = dat_106fe7010;
    v12 = "crates/delta/src/delta.rs";
    v13 = dat_107397500;
    v14 = dat_107397508;
    v17 = dat_10780c200;
    v20 = v4;
    v21 = 0x10953c088;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v5,v6);
  }
  if (*(long *)a1[2] != 0x445781ac92f280df || *(long *)&a1[1][8] != 0x53ebfa14d5568851)
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109551840); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(unsigned __int128 *)v6 = *a1;
  *(unsigned __int128 *)v11 = a1[1];
  v12 = *(char **)a1[2];
  v3 = (unsigned long *)__RINvMsz_NtCsknDSj2gI8Pz_4gpui6windowINtB6_12WindowHandleNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE6updateNtNtNtB8_3app13async_context8AsyncAppuNCNvMs7_BU_NtBU_19SessionSignInSource18report_local_error0EBU_(v6,a5,&v1);
  if (!v3)
    return;
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
  return;
}
