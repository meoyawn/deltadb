// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::relative_time::format_relative_time
// Address: 0x103ae8070; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common13relative_time20format_relative_time(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: *mut u8; // stack - 0x58 | x10 | x8
  let mut v2: *mut *mut u8; // stack - 0x40 | x8
  let mut v3: *mut u8; // stack - 0x50
  let mut v4: u64; // x0
  let mut v5: *mut u64; // x0
  let mut v6: u64; // x0
  let mut v7: u64; // stack - 0x48
  let mut v8: *mut *const (); // stack - 0x38
  let mut v9: *mut *mut u8; // stack - 0x30 | x8
  let mut v10: *mut *const (); // stack - 0x28
  
  v4 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive8datetimeNtB2_13NaiveDateTime21signed_duration_since(a2,a1);
  if ((v4 as i64) < 0 || (v4 <= 0x3b)) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
    if v5 != core::ptr::null_mut__ {
      *v5 = 0x776f6e207473754a;
      *a0 = 8;
      a0[1] = v5 as u64;
      a0[2] = 8;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if 0xe10 <= v4 { // branch-flip
    if 0x2a2 < v4 >> 7 {
      if 0x2a2 < v4 >> 8 {
        if v4 <= 0x93a7f {
          __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,v4 / 0x15180,0x10829caa9,3); // tail-call
          return;
        }
        if v4 <= 0x278cff {
          __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,v4 * 0x6ef5de4d >> 0x32,_weekhour_,4); // tail-call
          return;
        }
        if v4 <= 0x1e1337f {
          __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,v4 * 0xcf2049a1 >> 0x35,0x10829caa4,5); // tail-call
          return;
        }
        __RNvNtCs5yj3heXl1W2_12delta_common13relative_time3ago(a0,(v4 >> 7) / 0x3c267,_yearweekhour_,4); // tail-call
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut u64;
      if v5 != core::ptr::null_mut__ {
        *(&mut v5[1] as *mut u8) = 0x79;
        *v5 = dat_10829ca9b;
        *a0 = 9;
        a0[1] = v5 as u64;
        a0[2] = 9;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
    }
    v1 = (v4 * 0x91a2b3c5 >> 0x2b) as *mut u8;
    v3 = _hour_;
    v7 = 4;
    if 0xe1 <= v4 >> 5 {
      v2 = &mut v1; // return-dupe
      v8 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v9 = &mut v3;
      v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v6 = 0x1093b9cda;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v6,&mut v2); // return-dupe
      return;
    }
  }
  else {
    v1 = (v4 / 0x3c) as *mut u8;
    v3 = 0x10829caac as *mut u8;
    v7 = 6;
    if 0x77 < v4 {
      v2 = &mut v1;
      v8 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v9 = &mut v3;
      v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v6 = 0x1093b9cda;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v6,&mut v2);
      return;
    }
  }
  v2 = &mut v3;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
  v6 = 0x1093b9cd0;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,v6,&mut v2);
  return;
}
