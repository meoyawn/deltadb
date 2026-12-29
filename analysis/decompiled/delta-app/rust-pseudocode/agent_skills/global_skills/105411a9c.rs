// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::global_skills::GlobalSkillsStore>::invalidate
// Address: 0x105411a9c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10invalidate(mut a0: *mut struct_21, mut a1: *mut struct_20)
{
  let mut v1: *mut i64; // stack - 0x30 | x0 | x19
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut i64; // stack - 0x30 | x0 | x19
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: u64; // stack - 0x28 | x1
  
  if (*a0).field_0xa0 == -1 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_global_skills_generation_overflowedglobal_skills_were_not_installed_with_the_application_filesystemglobal_skills_were_installed_with_a_different_application_filesystema_Display_implementation_returned_an_error_unexpectedlyErrorentity_releasedagent_skills::global_skills::GlobalSkillsStoremid___len_,0x23,0x1098b8818); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  (*a0).field_0xa0 = (*a0).field_0xa0 + 1;
  if (*a0).field_0x0 == 0 {
    v4 = __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load();
    v5 = SUB168(v4,8);
    v3 = SUB168(v4,0);
    v1 = v3;
    __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEENtNtNtB1X_3ops4drop4Drop4dropB2y_(&mut v1);
    if v3 != core::ptr::null_mut__ {
      v2 = *v3;
      *v3 = v2 + -1;
      LORelease();
      if v2 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotIBx_eEEEEE9drop_slowB35_(&mut v1);
      }
    }
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify((*a1).field_0x0,(*a1).field_0x8,(*a1).field_0xc);
  return;
}
