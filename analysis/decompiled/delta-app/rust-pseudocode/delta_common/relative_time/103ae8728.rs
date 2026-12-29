// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::relative_time::ago
// Address: 0x103ae8728; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(mut a0: u64, mut a1: i64, mut a2: i64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x40 | x2
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: *mut i64; // stack - 0x30 | x8
  let mut v4: u64; // x9
  let mut v5: u64; // stack - 0x38 | x3
  let mut v6: *mut *const (); // stack - 0x28
  let mut v7: *mut i64; // stack - 0x20 | x8
  let mut v8: *mut *const (); // stack - 0x18
  
  if a1 != 1 { // branch-flip
    v3 = &mut v2;
    v6 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
    v7 = &mut v1;
    v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
    v4 = 0x1093b9cda;
  }
  else {
    v3 = &mut v1;
    v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
    v4 = 0x1093b9cd0;
  }
  v2 = a1;
  v1 = a2;
  v5 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v4,&mut v3);
  return;
}
