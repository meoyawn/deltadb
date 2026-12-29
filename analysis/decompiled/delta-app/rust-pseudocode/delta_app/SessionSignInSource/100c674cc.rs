// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::SessionSignInSource>::report_local_error
// Address: 0x100c674cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cs8hsSsqM5tuH_9delta_appNtB5_19SessionSignInSource18report_local_error(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64) // return-dupe
{
  let mut v1: u64; // stack - 0xe0 | x3
  let mut v2: u64; // stack - 0xe8 | x2
  let mut v3: *mut u64; // stack - 0xd0 | x0 | x8
  let mut v4: [u64; 2]; // stack - 0xb0
  let mut v5: u8; // stack - 0x21
  let mut v6: [u8; 16]; // q0 | stack - 0xa0
  let mut v7: u64; // stack - 0xd8 | x4
  let mut v8: *mut *const (); // stack - 0xc8
  let mut v9: *mut u64; // stack - 0xc0 | x8
  let mut v10: *mut *const (); // stack - 0xb8
  let mut v11: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe7010 | ram 0x106fe7018 | stack - 0x88 | stack - 0x90
  let mut v12: *mut u8; // stack - 0x80 | x8
  let mut v13: u64; // d0 | ram 0x107397500 | stack - 0x78
  let mut v14: u64; // q0 | ram 0x107397508 | stack - 0x70
  let mut v15: u64; // stack - 0x68
  let mut v16: u64; // stack - 0x60
  let mut v17: u64; // d0 | ram 0x10780c200 | stack - 0x58
  let mut v18: u64; // stack - 0x50
  let mut v19: *mut *mut u64; // stack - 0x48 | x10
  let mut v20: *mut u64; // stack - 0x40 | x8
  let mut v21: u64; // stack - 0x38
  
  v2 = a2;
  v1 = a3;
  v7 = a4;
  if dat_109a3e0f8 != 0 {
    v3 = &mut v1;
    v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v9 = &mut v2;
    v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCs6SvTSpOxgPN_6anyhow5ErrorNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    v4[0] = 0;
    v15 = 0x107806481;
    v16 = 9;
    v19 = &mut v3;
    v18 = 0x107809e38;
    v6._0_16_ = ZEXT816(0x107806481) << 0x40;
    v11._8_8_ = dat_106fe7018;
    v11._0_8_ = dat_106fe7010;
    v12 = _crates_delta_src_delta_rs_;
    v13 = dat_107397500;
    v14 = dat_107397508;
    v17 = dat_10780c200;
    v20 = v4;
    v21 = 0x10953c088;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v5,v6);
  }
  if *(a1[2] as *mut i64) != 0x445781ac92f280df || *(&mut a1[1][8] as *mut i64) != 0x53ebfa14d5568851 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109551840); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v6._0_16_ = *a1;
  v11._0_16_ = a1[1];
  v12 = *(a1[2] as *mut *mut u8);
  v3 = __RINvMsz_NtCsknDSj2gI8Pz_4gpui6windowINtB6_12WindowHandleNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE6updateNtNtNtB8_3app13async_context8AsyncAppuNCNvMs7_BU_NtBU_19SessionSignInSource18report_local_error0EBU_(v6,a5,&mut v1) as *mut u64;
  if v3 == core::ptr::null_mut__ {
    return;
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  return;
}
