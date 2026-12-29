// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::chat_mode::composer_draft
// Address: 0x1039706b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode14composer_draft(void *a0,unsigned long a1,unsigned long a2)
{
  char v1 [13]; // stack - 0x60
  char v2 [21]; // stack - 0x45
  long v3; // x20 | x8
  long v4; // x20 | x8
  long v5; // x21
  undefined3 v6; // stack - 0x53
  undefined5 v7; // stack - 0x50
  
  if (!(__RNvNtCs5yj3heXl1W2_12delta_common13feature_flags17chat_mode_enabled(a2) & 1)) {
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v2,a1);
    return __RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun25active_composer_for_actor(a0,v2);
  }
  v5 = ((long *)a0)[5] * -0x138;
  v3 = ((long *)a0)[4] + ((long *)a0)[5] * 0x138;
  do {
    if (!v5)
      return 0;
    v4 = v3 + -0x138;
    v1._0_13_ = SUB1613(*(char (*)[16])(v3 + -0x18),0);
    v7 = (undefined5)((unsigned long)*(unsigned long *)(v3 + -0xb) >> 0x18);
    v6 = (undefined3)*(unsigned long *)(v3 + -0xb);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v2,a1);
    v5 += 0x138;
    v3 = v4;
  } while (!__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16same_draft_owner(a1,v1,v2));
  return v4;
}
