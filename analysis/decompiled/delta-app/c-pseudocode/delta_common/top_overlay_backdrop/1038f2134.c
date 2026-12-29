// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::top_overlay_backdrop
// Address: 0x1038f2134; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs5yj3heXl1W2_12delta_common20top_overlay_backdrop(void *a0)
{
  unsigned long v1; // d0 | stack - 0x570
  unsigned long v2; // d0 | ram 0x107397700 | stack - 0x560
  char v3 [191]; // stack - 0x160
  unsigned long v4; // q0 | stack - 0x568
  unsigned long v5; // q0 | ram 0x107397708 | stack - 0x558
  long v6; // stack - 0x168 | x21
  char v7; // stack - 0xa1
  
  v1 = 0;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&v2,0x109751660);
  v7 = 1;
  *(char *)(v6 + 0x275) = 1;
  *(unsigned long *)(v6 + 0x1c8) = 0;
  *(unsigned long *)(v6 + 0x1d0) = 0;
  *(unsigned long *)(v6 + 0x1d8) = 0;
  *(unsigned long *)(v6 + 0x1e0) = 0;
  *(char *)(v6 + 0x27c) = 4;
  *(char *)(v6 + 0x279) = 2;
  *(unsigned long *)(v6 + 0x198) = 0x40f0000000000001;
  memcpy(a0,&v2,0x3f8);
  memcpy((void *)((long)a0 + 0x400),v3,0x130);
  v2 = dat_107397700;
  v5 = dat_107397708;
  __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(&v1,&v2);
  *(unsigned long *)(v6 + 0x150) = 0;
  *(unsigned long *)(v6 + 0x158) = v1;
  *(unsigned long *)(v6 + 0x160) = v4;
  *(unsigned long *)(v6 + 0x168) = 0;
  *(unsigned long *)(v6 + 0x170) = 0;
  *(unsigned long *)(v6 + 0x178) = 0;
  *(unsigned long *)(v6 + 0x180) = 0;
  *(unsigned long *)(v6 + 0x188) = 0;
  *(unsigned long *)(v6 + 400) = 0;
  ((long *)a0)[0x7f] = v6;
  return;
}
