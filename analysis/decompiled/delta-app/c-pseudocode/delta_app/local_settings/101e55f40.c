// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::local_settings::stop
// Address: 0x101e55f40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings4stop(unsigned long a0) // return-dupe x2
{
  char v1 [8]; // stack - 0x2e0
  char v2 [480]; // stack - 0x2c0
  long v3; // tmp_ldxn | x8
  long v4; // stack - 0x2d8 | x0
  unsigned long v5; // stack - 0xe0
  unsigned long v6; // stack - 0xd8
  unsigned long v7; // d0 | ram 0x106fe71c0 | stack - 0xd0
  unsigned long v8; // q0 | ram 0x106fe71c8 | stack - 0xc8
  unsigned long v9; // stack - 0xb0
  unsigned long v10; // stack - 0x98
  unsigned long v11; // stack - 0x80
  unsigned long v12; // stack - 0x70
  unsigned long v13; // stack - 0x68
  unsigned long v14; // stack - 0x58
  unsigned int v15; // s0 | stack - 0x50
  unsigned short v16; // stack - 0x4c
  char v17; // stack - 0x4a
  char v18; // stack - 0x48
  
  __RNvXsj_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettingsNtNtCs8Mbv00yxnRz_4core7default7Default7default(v2);
  v5 = 0;
  v6 = 8;
  v7 = dat_106fe71c0;
  v8 = dat_106fe71c8;
  v9 = 0xffffffffffffffff;
  v10 = 0xffffffffffffffff;
  v11 = 0;
  v14 = 0;
  v12 = 0;
  v13 = 0;
  v15 = (unsigned int)dat_107397d18;
  v16 = 0x101;
  v17 = 0;
  v18 = 0xff;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document14begin_settings(v1,v2,a0);
  if (v4 == -1)
    return;
  v3 = *(long *)(v4 + 8);
  *(long *)(v4 + 8) = v3 + -1;
  LORelease();
  if (v3 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,0x50,8);
  return;
}
