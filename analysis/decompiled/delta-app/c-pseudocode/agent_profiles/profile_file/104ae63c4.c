// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::profile_file::profile_id_from_file_name
// Address: 0x104ae63c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file25profile_id_from_file_name(unsigned long *a0,long a1,unsigned long a2)
{
  long v1; // stack - 0x80 | x0
  long v2; // stack - 0x70 | x8
  char v3; // stack - 0x41 | stack - 0x68 | w8
  unsigned long v4; // stack - 0x60 | x9
  char *v5; // sp | stack - 0x40 | x8
  unsigned long v6; // stack - 0x78 | x1
  char v7; // stack - 0x68 | w8
  undefined7 v8; // stack - 0x67
  unsigned long v9; // stack - 0x58 | x8
  unsigned long v10; // stack - 0x50 | x10
  void *v11; // stack - 0x38
  char *v12; // stack - 0x30 | x8
  void *v13; // stack - 0x28
  
  if (((4 <= a2) && (*(int *)(a1 + a2 + -4) == 0x6c6d6f74 && a2 != 4)) && (*(char *)(a1 + a2 + -5) == '.')) {
    v1 = a1;
    v6 = a2;
    __RNvXs0_CshTRkAf01xzq_14agent_profilesNtB5_14AgentProfileIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&v2,a1,a2 - 5);
    if (v2) {
      *a0 = 0xffffffffffffffff;
      a0[1] = v2;
      a0[2] = CONCAT71(v8,v7);
      return;
    }
    v3 = v7;
    v11 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshTRkAf01xzq_14agent_profiles;
    v12 = &v3;
    v13 = __RNvXsm_CshTRkAf01xzq_14agent_profilesNtB5_16InvalidProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v5 = &v1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x1093eeffe,&v5);
    *a0 = v4;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  *a0 = 0xfffffffffffffffe;
  return;
}
