// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::chat_mode::composer_draft
// Address: 0x1039706b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode14composer_draft(mut a0: *mut (), mut a1: u64, mut a2: u64) -> i64
{
  let mut v1: [u8; 13]; // stack - 0x60
  let mut v2: [u8; 21]; // stack - 0x45
  let mut v3: i64; // x20 | x8
  let mut v4: i64; // x20 | x8
  let mut v5: i64; // x21
  let mut v6: [u8; 3]; // stack - 0x53
  let mut v7: [u8; 5]; // stack - 0x50
  
  if __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags17chat_mode_enabled(a2) & 1 == 0 {
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v2,a1);
    return __RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun25active_composer_for_actor(a0,v2);
  }
  v5 = *((a0 as i64 + 0x28) as *mut i64) * -0x138;
  v3 = *((a0 as i64 + 0x20) as *mut i64) + *((a0 as i64 + 0x28) as *mut i64) * 0x138;
  loop {
    if v5 == 0 {
      return 0;
    }
    v4 = v3 + -0x138;
    v1._0_13_ = SUB1613(*((v3 + -0x18) as *mut [u8; 16]),0);
    v7 = ((*((v3 + -0xb) as *mut u64) as u64) >> 0x18) as [u8; 5];
    v6 = *((v3 + -0xb) as *mut u64) as [u8; 3];
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v2,a1);
    v5 += 0x138;
    v3 = v4;
    if !(__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16same_draft_owner(a1,v1,v2) == 0) {
      break;
    }
  }
  return v4;
}
