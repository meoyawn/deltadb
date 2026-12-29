// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::role_avatar::SubthreadVisualKind>::badge_background
// Address: 0x103960f08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs5yj3heXl1W2_12delta_common11role_avatarNtB2_19SubthreadVisualKind16badge_background(unsigned long a0,unsigned int a1,void *a2)
{
  char v1 [16]; // stack - 0x60
  char v2 [16]; // stack - 0x50
  unsigned long v3; // d0 | ram 0x107397700 | stack - 0x40
  unsigned int v4; // s1 | s2 | s8 | w9
  unsigned int v5; // s0 | s1 | s2 | s8 | w9
  unsigned long v6; // q0 | ram 0x107397708 | stack - 0x38
  
  v4 = 0x3f0ccccd;
  if ((a1 & 0xfe) != 0xc)
    v4 = 0x3ecccccd;
  v5 = 0x3e99999a;
  if (((char *)a2)[0xc48] == '\x01')
    v5 = v4;
  __RNvMNtCs5yj3heXl1W2_12delta_common11role_avatarNtB2_19SubthreadVisualKind11badge_color(v1);
  v3 = dat_107397700;
  v6 = dat_107397708;
  __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v2,v5,&v3);
  __RNvMsd_NtCsknDSj2gI8Pz_4gpui5colorNtB5_4Hsla5blend(a0,v1,v2);
  return;
}
