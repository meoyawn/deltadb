// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::titlebar_background
// Address: 0x1038f2094; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs5yj3heXl1W2_12delta_common19titlebar_background(mut a0: u64, mut a1: u64)
{
  let mut v1: [u8; 16]; // stack - 0x40
  let mut v2: [u8; 16]; // d0 | q0 | ram 0x107397700 | ram 0x107397708 | ram 0x10778e970 | ram 0x10778e978 | stack - 0x28 | stack - 0x30
  
  if *((*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a1) as *mut i64) + 0xc58) as *mut u8) != 0x1 { // branch-flip
    v2._8_8_ = dat_107397708;
    v2._0_8_ = dat_107397700;
  }
  else {
    v2._8_8_ = dat_10778e978;
    v2._0_8_ = dat_10778e970;
  }
  __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v2);
  v2._0_16_ = *((*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a1) as *mut i64) + 0x84c) as *mut [u8; 16]);
  __RNvMsd_NtCsknDSj2gI8Pz_4gpui5colorNtB5_4Hsla5blend(a0,v2,v1);
  return;
}
