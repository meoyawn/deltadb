// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::global_skills::GlobalSkillsStore>::load
// Address: 0x1054124a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore4load(mut a0: *mut struct_149)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x28 | stack - 0x30 | stack - 0x70 | stack - 0x80 | stack - 0x88 | x8
  let mut v2: u64; // q0 | stack - 0x30 | stack - 0x88
  let mut v3: u64; // d0 | stack - 0x38 | stack - 0x50 | stack - 0x90
  let mut v4: u64; // d0 | stack - 0x50
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: *mut i64; // x0
  let mut v7: u64; // q0 | stack - 0x30 | stack - 0x48 | stack - 0x88
  let mut v8: [u8; 16]; // stack - 0x28 | stack - 0x80 | x8
  let mut v9: i64; // stack - 0x60 | x8
  let mut v10: u64; // q0 | stack - 0x48
  let mut v11: u64; // d0 | stack - 0x38 | stack - 0x90
  let mut v12: u64; // q0 | stack - 0x30 | stack - 0x88
  let mut v13: u64; // stack - 0x28 | stack - 0x80 | x8
  
  if (*a0).field_0x0 == 1 {
    v6 = (*a0).field_0x8;
    if v6 != core::ptr::null_mut__ {
      v5 = *v6;
      *v6 = v5 + 1;
      if v5 < 0 {
        (*(SoftwareBreakpoint(1,0x105412560) as *mut *const ()))(); // jump-as-call
        return;
      }
    }
    return;
  }
  if (((*a0).field_0x80 != 0xff && ((*a0).field_0xa8 & 1 != 0)) && ((*a0).field_0x48 == (*a0).field_0xa0)) {
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills5SkillENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v4,&mut (*a0).field_0x10[8]);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v3,&mut (*a0).field_0x10[0x20]);
    v2 = v7;
    v13 = v8;
    v11 = v3;
    v12 = v7;
    v9 = (*a0).field_0x48;
    v3 = v4;
    v7 = v10;
    v1._8_8_ = v8;
    v1._0_8_ = v2;
    __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCswNYa5su7Pa_12agent_skills13global_skills20GlobalSkillsSnapshotINtNtCshxvaOLs88l5_5alloc4sync3ArceEEEE3newB2y_(&mut v3);
    return;
  }
  __RNvMs0_NtCswNYa5su7Pa_12agent_skills13global_skillsNtB5_17GlobalSkillsStore10start_load(); // tail-call
  return;
}
