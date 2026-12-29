// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::client_api_error_report
// Address: 0x101e93fe8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsf6Ugp14WWaS_9delta_app23client_api_error_report(mut a0: *mut (), mut a1: *mut u64, mut a2: u64)
{
  let mut v1: [u8; 24]; // stack - 0x80
  let mut v2: *mut u64; // stack - 0x68 | x0 | x9
  let mut v3: u16; // stack - 0x42 | w9
  let mut v4: [u8; 30]; // stack - 0x60
  let mut v5: *mut *mut u64; // stack - 0x40 | x9
  let mut v6: u64; // x10 | x9
  let mut v7: *mut *const (); // stack - 0x38
  let mut v8: *mut u16; // stack - 0x30 | x9
  let mut v9: *mut *const (); // stack - 0x28
  
  v6 = *a1 ^ 0x8000000000000000;
  if 0 <= (*a1 as i64) {
    v6 = 3;
  }
  if 2 < (v6 as i64) {
    if v6 == 3 {
      v3 = *(&mut a1[6] as *mut u16);
      v5 = &mut v2;
      v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
      v8 = &mut v3;
      v9 = __RNvXs3_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3imptNtB9_7Display3fmt;
      v2 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x10938aea8,&mut v5);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(a0,v4,0x1095fa910);
      return;
    }
    if v6 == 4 {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0d01,0x20,0x1095fa928); // tail-call
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0d21,0x17,0x1095fa940); // tail-call
    return;
  }
  if v6 <= 1 {
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0ce4,0xe,0x1095fa8c8);
    *((a0 as i64 + 0x128) as *mut u8) = 0;
    return;
  }
  if a2 & 1 != 0 {
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsf6Ugp14WWaS_9delta_app(0x107de0cf2,0xf,0x1095fa8f8);
    *((a0 as i64 + 0x128) as *mut u8) = 0;
    return;
  }
  v2 = &mut a1[1];
  v5 = &mut v2;
  v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v1,0x10938ae94,&mut v5);
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(a0,v1,0x1095fa8e0);
  *((a0 as i64 + 0x128) as *mut u8) = 0;
  return;
}
