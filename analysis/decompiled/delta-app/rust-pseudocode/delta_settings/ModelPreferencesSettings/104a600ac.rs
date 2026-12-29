// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::ModelPreferencesSettings>::is_expanded
// Address: 0x104a600ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_Cse8sEpx4w0MC_14delta_settingsNtB5_24ModelPreferencesSettings11is_expanded(mut a0: *mut (), mut a1: *mut (), mut a2: u64) -> u64
{
  let mut v1: *mut (); // x0
  let mut v2: i64; // x21
  let mut v3: *mut u64; // x22
  
  if *((a0 as i64 + 0x10) as *mut i64) == 0 {
    return 0;
  }
  v2 = *((a0 as i64 + 0x10) as *mut i64) * 0x18;
  v3 = (*((a0 as i64 + 8) as *mut i64) + 0x10) as *mut u64;
  while  {
    (*v3 != a2 || (v1 = v3[-1] as *mut (), memcmp(v1,a1,a2) != 0))
  } {
    v3 = &mut v3[3];
    v2 -= 0x18;
    if v2 == 0 {
      return 0;
    }
  }
  return 1;
}
