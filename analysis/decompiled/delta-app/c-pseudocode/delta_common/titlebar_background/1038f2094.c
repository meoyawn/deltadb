// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::titlebar_background
// Address: 0x1038f2094; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs5yj3heXl1W2_12delta_common19titlebar_background(unsigned long a0,unsigned long a1)
{
  char v1 [16]; // stack - 0x40
  char v2 [16]; // d0 | q0 | ram 0x107397700 | ram 0x107397708 | ram 0x10778e970 | ram 0x10778e978 | stack - 0x28 | stack - 0x30
  
  if (*(char *)(*(long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a1) + 0xc58) != '\x01') { // branch-flip
    *(unsigned long *)&v2[8] = dat_107397708;
    *(unsigned long *)v2 = dat_107397700;
  }
  else {
    *(unsigned long *)&v2[8] = dat_10778e978;
    *(unsigned long *)v2 = dat_10778e970;
  }
  __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v2);
  *(unsigned __int128 *)v2 = *(char (*)[16])(*(long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a1) + 0x84c);
  __RNvMsd_NtCsknDSj2gI8Pz_4gpui5colorNtB5_4Hsla5blend(a0,v2,v1);
  return;
}
