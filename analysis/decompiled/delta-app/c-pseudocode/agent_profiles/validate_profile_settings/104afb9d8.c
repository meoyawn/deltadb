// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::validate_profile_settings
// Address: 0x104afb9d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings(unsigned long *a0)
{
  long v1; // x1
  long v2; // stack - 0x78 | x21 | x8
  long v3; // x8
  unsigned long v4; // d0 | stack - 0x70 | x20
  unsigned long v5; // q0 | stack - 0x68
  long v6; // d1 | stack - 0x60 | x9
  long v7; // q1 | stack - 0x58 | x9
  unsigned long v8; // d0 | stack - 0x50
  unsigned long v9; // q0 | stack - 0x48
  unsigned long v10; // stack - 0x40 | x8
  
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&v2);
  if (v2 != -1) {
    v3 = v7 * 8 + 8;
    v1 = v7 + v3 + 9;
    if (v7 && v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6 - v3,v1,8);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1e_(&v2);
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v2 * 0xf0,8);
    *a0 = 0xffffffffffffffff;
    return;
  }
  *a0 = v4;
  a0[1] = v5;
  a0[2] = v6;
  a0[3] = v7;
  a0[4] = v8;
  a0[5] = v9;
  a0[6] = v10;
  return;
}
