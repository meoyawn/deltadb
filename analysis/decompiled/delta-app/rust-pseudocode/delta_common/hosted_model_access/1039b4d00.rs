// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::hosted_model_access::organization_data_privacy_url
// Address: 0x1039b4d00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common19hosted_model_access29organization_data_privacy_url(mut a0: i64, mut a1: *mut u8, mut a2: u64, mut a3: u64)
{
  let mut v1: u8; // w12
  let mut v2: u8; // w11 | w14
  let mut v3: u64; // stack - 0x70 | x2
  let mut v4: i64; // stack - 0x50 | x0
  let mut v5: u64; // stack - 0x60
  let mut v6: *mut i64; // stack - 0x40 | x9
  let mut v7: i32; // w10
  let mut v8: *mut u8; // x11 | x13
  let mut v9: u32; // w12 | w14
  let mut v10: u64; // stack - 0x68 | x3
  let mut v11: u64; // stack - 0x58
  let mut v12: *mut u8; // stack - 0x48 | x1 | x9
  let mut v13: *mut *const (); // stack - 0x38
  let mut v14: *mut u8; // sp | stack - 0x30 | x9
  let mut v15: *mut *const (); // stack - 0x28
  let mut v16: *mut u64; // stack - 0x20 | x9
  let mut v17: *mut *const (); // stack - 0x18
  
  v14 = &mut v3;
  v5 = 0x1082937bb;
  v11 = 0xc;
  loop {
    v12 = a1;
    if v12 == core::ptr::null_mut__ {
      break;
    }
    v8 = &mut v12[a0 + -1];
    v7 = (*v8 as u8) as u32;
    if v7 <= -1 {
      v8 = &mut v12[a0 + -2];
      v1 = *v8;
      if -0x40 <= v1 as u8 { // branch-flip
        v9 = (v1 as u8) as i32 & 0x1f;
      }
      else {
        v8 = &mut v12[a0 + -3];
        v2 = *v8;
        if 0xc0 <= (v2 as u8) { // branch-flip
          v9 = (v2 as u8) as i32 & 0xf;
        }
        else {
          v8 = &mut v12[a0 + -4];
          v9 = v2 & 0x3f | (*v8 & 7) << 6;
        }
        v9 = v1 & 0x3f | v9 << 6;
      }
      v7 = v7 & 0x3f | v9 << 6;
    }
    a1 = &mut v8[-a0];
    if !(v7 == 0x2f) {
      break;
    }
  }
  v6 = &mut v4;
  v13 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v16 = &mut v5;
  v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v3 = a2;
  v10 = a3;
  v4 = a0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10938027e,&mut v6);
  return;
}
