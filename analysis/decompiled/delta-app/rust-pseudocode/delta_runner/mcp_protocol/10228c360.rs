// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::mcp_protocol::is_unsupported_protocol_version
// Address: 0x10228c360; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner12mcp_protocol31is_unsupported_protocol_version(mut a0: u64) -> bool // early-return
{
  let mut v1: *mut i64; // x0
  
  v1 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(a0,__error_codenotifications_initialized__n___User_s_Custom_Instructions_n_nThe_following_additional_instructions_are_provided_by_the_user__and_should_be_followed_to_the_best_of_your_ability_without_interfering_with_the_guidelines_above__n_n_,0xb) as *mut i64;
  if v1 == core::ptr::null_mut__ {
    return 0;
  }
  if (*v1 == -0x7ffffffffffffffe && (v1[1] == 1)) {
    return v1[2] == -0x7d16;
  }
  return 0;
}
