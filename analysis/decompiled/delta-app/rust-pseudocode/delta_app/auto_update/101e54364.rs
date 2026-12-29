// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::auto_update::VersionStrip>::new
// Address: 0x101e54364; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_NtCsf6Ugp14WWaS_9delta_app11auto_updateNtB5_12VersionStrip3new(mut a0: *mut u64, mut a1: *mut u64, mut a2: u64)
{
  let mut v1: u64; // q0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  let mut v4: [u8; 16]; // x1:x0
  
  v4 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app11auto_update12VersionStripE7observeNtBV_11AutoUpdaterNCNvMs6_BV_BT_3new0EBX_(a2,a1);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v4,0),SUB168(v4,8));
  v1 = a1[1];
  v2 = a1[2];
  v3 = a1[3];
  *a0 = *a1;
  a0[1] = v1;
  a0[2] = v2;
  a0[3] = v3;
  return;
}
