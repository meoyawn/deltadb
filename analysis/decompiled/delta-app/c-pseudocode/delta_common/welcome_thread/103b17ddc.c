// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::welcome_thread::initial_message
// Address: 0x103b17ddc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common14welcome_thread15initial_message(unsigned long a0)
{
  char *v1; // stack - 0x40 | x10 | x8 | x9
  char *v2; // sp | stack - 0x30 | x8
  unsigned int v3; // w1
  unsigned long v4; // stack - 0x38
  void *v5; // stack - 0x28
  
  __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current();
  v1 = s_10829d2c3;
  if ((v3 & 0xff) != 2)
    v1 = (char *)0x10829d2d0;
  v4 = 0xd;
  v5 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v2 = &v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x1093ba0cb,&v2);
  return;
}
