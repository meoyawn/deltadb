// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::response::model_error_for_provider
// Address: 0x103572b78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent8response24model_error_for_provider(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64)
{
  let mut v1: u64; // stack - 0xc8 | x1
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: [u8; 16]; // q0 | ram 0x107eb1718 | stack - 0xb8 | stack - 0xc0 | x0
  let mut v4: *mut *const (); // pc | x8
  let mut v5: *mut i64; // stack - 0xa8 | x21
  let mut v6: u64; // d1 | stack - 0x38 | stack - 0xb0 | x8
  let mut v7: *mut i64; // q1 | stack - 0xa8 | x21
  let mut v8: [u8; 16]; // q1 | stack - 0xa0
  let mut v9: [u8; 16]; // q0 | stack - 0x90
  let mut v10: u64; // d0 | stack - 0x80
  let mut v11: u64; // q0 | stack - 0x78
  let mut v12: u64; // d1 | stack - 0x70
  let mut v13: u64; // q1 | stack - 0x68
  let mut v14: u64; // d0 | stack - 0x60
  let mut v15: u64; // q0 | stack - 0x58
  let mut v16: u64; // stack - 0x40
  let mut v17: u64; // stack - 0x38 | x8
  
  v3._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCs275vtTs9oZI_19language_model_core25LanguageModelProviderNameNtB6_7Display3fmtCsdNV5Aq88hmr_5agent as u64;
  v3._0_8_ = &mut v1 as u64;
  v1 = a2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x1093ae6a3,v3);
  if *(*a1 as *mut i64) == 0x19 {
    v5 = *(&mut (*a1)[8] as *mut *mut i64);
    v4 = *((*v5 + 0x20) as *mut *mut *const ());
    v3._0_16_ = dat_107eb1718;
    if (*v4)(v5,v3) == 0 {
      v6 = v17;
      v7 = v5;
      v3._8_8_ = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCsdNV5Aq88hmr_5agent(v3);
      v3._0_8_ = 0x19;
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(a0,v3); // return-dupe
      return;
    }
  }
  v10 = *(a1[4] as *mut u64);
  v11 = *(&mut a1[4][8] as *mut u64);
  v12 = *(a1[5] as *mut u64);
  v13 = *(&mut a1[5][8] as *mut u64);
  v14 = *(a1[6] as *mut u64);
  v15 = *(&mut a1[6][8] as *mut u64);
  v3._0_16_ = *a1;
  v6 = *(a1[1] as *mut u64);
  v7 = *(&mut a1[1][8] as *mut *mut i64);
  v8._0_16_ = a1[2];
  v9._0_16_ = a1[3];
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2,1);
  }
  __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(a0,v3);
  return;
}
