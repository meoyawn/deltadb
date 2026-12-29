// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::welcome_thread::initial_message
// Address: 0x103b17ddc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common14welcome_thread15initial_message(mut a0: u64)
{
  let mut v1: *mut u8; // stack - 0x40 | x10 | x8 | x9
  let mut v2: *mut u8; // sp | stack - 0x30 | x8
  let mut v3: u32; // w1
  let mut v4: u64; // stack - 0x38
  let mut v5: *mut *const (); // stack - 0x28
  
  __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current();
  v1 = s_10829d2c3;
  if v3 & 0xff != 2 {
    v1 = 0x10829d2d0 as *mut u8;
  }
  v4 = 0xd;
  v5 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v2 = &mut v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x1093ba0cb,&mut v2);
  return;
}
