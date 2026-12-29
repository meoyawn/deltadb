// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::set_agent_profiles_import_error
// Address: 0x104a5ef70; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings31set_agent_profiles_import_error(mut a0: *mut [u8; 16], mut a1: u64) // return-dupe
{
  let mut v1: *mut i64; // x0
  let mut v2: *mut (); // x0
  let mut v3: *mut [u8; 16]; // x0 | x21
  let mut v4: u64; // x2
  let mut v5: i64; // x1 | x21
  let mut v6: *mut (); // x22
  
  v1 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBN_(a1,0x1098753c0) as *mut i64;
  v5 = *(*a0 as *mut i64);
  if *v1 != -1 { // branch-flip
    if (v5 != -1 && (v4 = v1[2], v4 == *(a0[1] as *mut u64))) {
      v6 = *((*a0 as i64 + 8) as *mut *mut ());
      v2 = v1[1] as *mut ();
      if memcmp(v2,v6,v4) == 0 {
        if v5 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1); // tail-call
          return;
        }
        return;
      }
    }
  }
  else if v5 == -1 {
    return;
  }
  v3 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10global_mutNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBS_(a1,0x1098753d8) as *mut [u8; 16];
  v5 = *(*v3 as *mut i64);
  if v5 != -1 && v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v3)[8] as *mut u64),v5,1);
  }
  *v3 = *a0;
  *(v3[1] as *mut u64) = *(a0[1] as *mut u64);
  __RINvXs_CsknDSj2gI8Pz_4gpuiNtNtB5_3app3AppNtB5_16BorrowAppContext13update_globalNtCse8sEpx4w0MC_14delta_settings8SettingsuNCNvB1h_31set_agent_profiles_import_error0EB1h_(a1,0x1098753f0); // tail-call
  return;
}
