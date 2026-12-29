// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::CustomModelSettings>::supports_thinking
// Address: 0x104a609ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(mut a0: *mut ()) -> bool
{
  let mut v1: *mut u64; // tmp
  let mut v2: i64; // x12
  let mut v3: i64; // x10
  let mut v4: i64; // x11 | x12
  
  v3 = *((a0 as i64 + 0x20) as *mut i64);
  v2 = *((a0 as i64 + 0x28) as *mut i64) * 0x18;
  loop {
    v4 = v2;
    if (v4 == 0 || (*((v3 + 0x10) as *mut i64) != 3)) {
      break;
    }
    v1 = (v3 + 8) as *mut u64;
    v3 += 0x18;
    v2 = v4 + -0x18;
    if !(*(*v1 as *mut i16) == 0x666f && *(&mut (*v1 as *mut i16)[1] as *mut u8) == b'f') {
      break;
    }
  }
  return v4 != 0;
}
