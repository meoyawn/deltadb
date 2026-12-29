// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::validate_description
// Address: 0x10542eb60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills20validate_description(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  if ((SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(),8)) && (a2)) {
    if (0x401 <= a2) {
      *a0 = dat_1090fb8a0;
      a0[1] = dat_1090fb8a8;
      a0[2] = 0x10910b021;
      a0[3] = 0xb;
      return;
    }
    *a0 = 0xffffffffffffffff;
    return;
  }
  *a0 = 3;
  a0[1] = 0x10910b021;
  a0[2] = 0xb;
  return;
}
