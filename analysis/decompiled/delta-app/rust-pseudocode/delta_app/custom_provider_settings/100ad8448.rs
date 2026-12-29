// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::custom_provider_settings::parse_positive_integer
// Address: 0x100ad8448; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app24custom_provider_settings22parse_positive_integer(mut a0: u64, mut a1: u64, mut a2: *mut u8, mut a3: i64) -> [u8; 16]
{
  let mut v1: u8; // w8
  let mut v2: u32; // w12
  let mut v3: [u8; 16]; // x1
  let mut v4: u64; // stack - 0x30 | x0
  let mut v5: *mut u8; // sp | stack - 0x20 | x8
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: u64; // x1
  let mut v8: *mut u8; // x8
  let mut v9: u64; // x9
  let mut v10: u64; // x11
  let mut v11: u64; // stack - 0x28 | x1
  let mut v12: *mut *const (); // stack - 0x18
  
  v5 = &mut v4;
  if a3 != 1 { // branch-flip
    if a3 == 0 {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app; // return-dupe
      v4 = a0;
      v11 = a1;
      v6._8_8_ = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&mut v5);
      v6._0_8_ = 1;
      return v6._0_16_;
    }
    v1 = *a2;
  }
  else {
    v1 = *a2;
    if (v1 == 0x2b || (v1 == 0x2d)) {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      v4 = a0;
      v11 = a1;
      v6._8_8_ = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&mut v5);
      v6._0_8_ = 1;
      return v6._0_16_;
    }
  }
  if v1 == 0x2b {
    a2 = &mut a2[1];
  }
  v9 = a3 - (v1 == 0x2b) as u64;
  if 0x11 <= v9 { // branch-flip
    v7 = 0;
    loop {
      if v9 == 0 {
        /* kuna: unstructured goto to label_100ad84c4 */ panic!("kuna: unstructured goto to label_100ad84c4");
      }
      if SUB168(ZEXT816(v7) * ZEXT816(10),8) != 0 {
        break;
      }
      v10 = v7 * 10;
      v8 = &mut a2[1];
      v2 = *a2 as u32 - 0x30;
      v7 = v10 + v2;
      if (9 < v2 || (v9 = v9 - 1, a2 = v8, CARRY8(v10,v2 as u64))) {
        break;
      }
    }
  }
  else if v9 != 0 {
    v7 = 0;
    loop {
      v8 = &mut a2[1];
      if 9 < *a2 as u32 - 0x30 {
        v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        v4 = a0;
        v11 = a1;
        v6._8_8_ = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&mut v5);
        v6._0_8_ = 1;
        return v6._0_16_;
      }
      v7 = v7 * 10 + (*a2 as u32 - 0x30) as u64;
      v9 -= 1;
      a2 = v8;
      if !(v9 != 0) {
        break;
      }
    }
// label_100ad84c4:
    if v7 != 0 {
      v3._8_8_ = 0;
      v3._0_8_ = v7;
      return v3._0_16_ << 0x40;
    }
  }
// label_100ad8518:
  v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v4 = a0;
  v11 = a1;
  v6._8_8_ = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109361d99,&mut v5);
  v6._0_8_ = 1;
  return v6._0_16_;
}
