// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_settings::NativeSettings>::default_shell
// Address: 0x104a616e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings13default_shell(mut a0: *mut ()) -> i64
{
  let mut v1: i64; // x0
  let mut v2: [u8; 16]; // x1:x0
  
  if *((a0 as i64 + 0x18) as *mut i64) == -1 {
    return 0;
  }
  v2 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x28) as *mut u64));
  v1 = 0;
  if SUB168(v2,8) != 0 && SUB168(v2,0) != 0 {
    v1 = SUB168(v2,0);
  }
  return v1;
}
