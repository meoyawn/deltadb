// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::auto_update::AppVersion>::full_version
// Address: 0x101e50a8c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsf6Ugp14WWaS_9delta_app11auto_updateNtB2_10AppVersion12full_version(mut a0: *mut ())
{
  let mut v1: i64; // stack - 0x40 | x9
  let mut v2: *mut (); // stack - 0x30 | x0
  let mut v3: u64; // stack - 0x38 | x10
  let mut v4: *mut *const (); // stack - 0x28
  let mut v5: *mut u8; // sp | stack - 0x20 | x9
  let mut v6: *mut *const (); // stack - 0x18
  
  v1 = *((a0 as i64 + 0x10) as *mut i64);
  v3 = *((a0 as i64 + 0x18) as *mut u64);
  if 9 <= v3 { // branch-flip
    if *((v1 + 8) as *mut u8) <= 0xbf {
      v5 = &mut v1; // return-dupe
      v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
      v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
      v2 = a0;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10938a777,&mut v2);
      return;
    }
  }
  else if v3 != 8 {
    v5 = &mut v1;
    v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
    v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
    v2 = a0;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10938a777,&mut v2);
    return;
  }
  v3 = 8;
  v5 = &mut v1;
  v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  v2 = a0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10938a777,&mut v2);
  return;
}
