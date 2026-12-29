// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::resize_handle::resize_divider
// Address: 0x103b6f6a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common13resize_handle14resize_divider(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64, mut a4: *mut ())
{
  let mut v1: [u64; 127]; // stack - 0xaa0
  let mut v2: [u8; 1016]; // stack - 0x570
  let mut v3: *mut u64; // sp | x21
  let mut v4: [u8; 16]; // q0
  let mut v5: u64; // q0
  let mut v6: i64; // stack - 0x6a8 | x8
  let mut v7: i64; // stack - 0x178 | x8
  
  v3 = v1;
  v1[0] = 0;
  __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v2,0x1097684a8);
  *((v7 + 0x1e8) as *mut u64) = 0x3f80000000000000;
  *((v7 + 0x1f0) as *mut u64) = 0x3f80000000000002;
  *((v7 + 0x150) as *mut u64) = 0;
  v5 = *((a4 as i64 + 0x2c) as *mut u64);
  *((v7 + 0x158) as *mut u64) = *((a4 as i64 + 0x24) as *mut u64);
  *((v7 + 0x160) as *mut u64) = v5;
  v4 = ZEXT816(0);
  *((v7 + 0x178) as *mut [u8; 16]) = v4;
  *((v7 + 0x188) as *mut [u8; 16]) = v4;
  *((v7 + 0x168) as *mut [u8; 16]) = v4;
  if a3 & 1 != 0 { // branch-flip
    v3 = v2 as *mut u8;
    memcpy(v1,v2,0x530);
    *((v6 + 0x150) as *mut u64) = 0;
    v5 = *((a4 as i64 + 0x3c) as *mut u64);
    *((v6 + 0x158) as *mut u64) = *((a4 as i64 + 0x34) as *mut u64);
    *((v6 + 0x160) as *mut u64) = v5;
    *((v6 + 0x178) as *mut u64) = 0;
    *((v6 + 0x180) as *mut u64) = 0;
    *((v6 + 0x188) as *mut u64) = 0;
    *((v6 + 400) as *mut u64) = 0;
    *((v6 + 0x168) as *mut u64) = 0;
    *((v6 + 0x170) as *mut u64) = 0;
  }
  else {
    __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtB5_18InteractiveElement11group_hoverReNCNCNvNtCs5yj3heXl1W2_12delta_common13resize_handle14resize_divider00EB1v_(v1,v2,a1,a2,a4);
  }
  memcpy(a0,v3,0x530);
  return;
}
