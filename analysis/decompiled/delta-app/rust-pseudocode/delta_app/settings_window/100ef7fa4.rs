// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::settings_window::ConfigurationThread>::create
// Address: 0x100ef7fa4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app15settings_windowNtB2_19ConfigurationThread6create(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: *mut u64) // return-dupe
{
  let mut v1: [u8; 48]; // stack - 0x78
  let mut v2: u64; // stack - 0x48
  let mut v3: u64; // x0
  let mut v4: *mut [u8; 16]; // stack - 0x40 | x0
  let mut v5: u64; // stack - 0x38
  
  if a0 & 1 != 0 {
    __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(a2);
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26create_global_rules_thread(v1,a1,a2,a3);
    return;
  }
  v3 = *a3;
  if *((__RNvCse8sEpx4w0MC_14delta_settings7current(v3) + 0x1d8) as *mut u8) == b'\0' {
    return;
  }
  __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(a2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4a,1) as *mut [u8; 16];
  if v4 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x4a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *(v4[2] as *mut u64) = dat_10780a8cd;
  *(&mut v4[2][8] as *mut u64) = dat_10780a8d5;
  *(v4[3] as *mut u64) = dat_10780a8dd;
  *(&mut v4[3][8] as *mut u64) = CONCAT62(dat_10780a8e7,dat_10780a8e5);
  *(&mut v4[3][10] as *mut u64) = CONCAT26(dat_10780a8ed,dat_10780a8e7);
  *(&mut v4[4][2] as *mut u64) = dat_10780a8ef;
  *v4 = dat_10780a8ad;
  v4[1] = dat_10780a8bd;
  v2 = 0x4a;
  v5 = 0x4a;
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow37create_projectless_thread_with_prompt(v1,a1,&mut v2,a2,a3);
  return;
}
