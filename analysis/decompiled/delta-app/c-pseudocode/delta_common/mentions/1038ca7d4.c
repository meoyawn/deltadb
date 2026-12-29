// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::mentions::parse_user_mention_target
// Address: 0x1038ca7d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common8mentions25parse_user_mention_target(unsigned long *a0,long *a1,unsigned long a2)
{
  char v1 [16]; // stack - 0x40 | w8
  unsigned long v2; // stack - 0x30 | x9
  unsigned long v3; // stack - 0x28 | x10
  
  if ((0xd <= a2) && (*a1 == 0x2f2f3a61746c6564 && *(long *)((long)a1 + 5) == 0x2f726573752f2f3a)) {
    __RNvXs5_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v1,(long)a1 + 0xd,a2 - 0xd);
    if (v1[0] == '\x01') {
      *a0 = 0;
      a0[1] = 0;
      return;
    }
    a0[2] = v2;
    a0[3] = v3;
    *a0 = 1;
    a0[1] = 0;
    return;
  }
  *a0 = 0;
  a0[1] = 0;
  return;
}
