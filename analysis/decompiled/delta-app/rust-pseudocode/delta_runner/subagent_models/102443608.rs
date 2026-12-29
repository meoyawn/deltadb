// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::subagent_models::resolve_model_selector
// Address: 0x102443608; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models22resolve_model_selector(mut a0: *mut i64, mut a1: u64, mut a2: *mut u8, mut a3: u64, mut a4: u64)
{
  let mut v1: i64; // d0 | stack - 0x60 | x8
  let mut v2: *mut u8; // x1 | x22 | x8 | x9
  let mut v3: i64; // q0 | stack - 0x58
  let mut v4: i64; // d1 | stack - 0x50
  let mut v5: i64; // q1 | stack - 0x48
  
  v2 = a2;
  if a2[0x18] != 0xff {
    __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models20exact_subagent_model(&mut v1,a1,&mut a2[0x18],a2,a4);
    if v1 != 0 {
      *a0 = v1;
      a0[1] = v3;
      a0[2] = v4;
      a0[3] = v5;
      return;
    }
    v2 = core::ptr::null_mut__;
  }
  if a2[0x30] != 0xff {
    v2 = &mut a2[0x30];
  }
  if v2 != core::ptr::null_mut__ {
    __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry15model_key_by_id(a0,a1,v2,a3,a4); // tail-call
    return;
  }
  *a0 = 0;
  return;
}
