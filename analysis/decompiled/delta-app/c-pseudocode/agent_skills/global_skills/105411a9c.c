// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::global_skills::GlobalSkillsStore>::invalidate
// Address: 0x105411a9c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10invalidate(struct_21 *a0,struct_20 *a1)
{
  long *v1; // stack - 0x30 | x0 | x19
  long v2; // tmp_ldxn | x8
  long *v3; // stack - 0x30 | x0 | x19
  unsigned __int128 v4; // x1:x0
  unsigned long v5; // stack - 0x28 | x1
  
  if (a0->field_0xa0 == -1)
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("global skills generation overflowedglobal skills were not installed with the application filesystemglobal skills were installed with a different application filesystema Display implementation returned an error unexpectedlyErrorentity releasedagent_skills::global_skills::GlobalSkillsStoremid > len",0x23,0x1098b8818); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  a0->field_0xa0 = a0->field_0xa0 + 1;
  if (!a0->field_0x0) {
    v4 = __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load();
    v5 = SUB168(v4,8);
    v3 = SUB168(v4,0);
    v1 = v3;
    __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEENtNtNtB1X_3ops4drop4Drop4dropB2y_(&v1);
    if (v3) {
      v2 = *v3;
      *v3 = v2 + -1;
      LORelease();
      if (v2 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotIBx_eEEEEE9drop_slowB35_(&v1);
      }
    }
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(a1->field_0x0,a1->field_0x8,a1->field_0xc);
  return;
}
