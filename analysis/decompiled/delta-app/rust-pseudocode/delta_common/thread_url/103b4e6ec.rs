// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::thread_url::parse_thread_url
// Address: 0x103b4e6ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common10thread_url16parse_thread_url(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: u32; // w12 | w14
  let mut v2: u32; // w14
  let mut v3: u64; // d0 | stack - 0x50
  let mut v4: *mut u8; // x0 | x10
  let mut v5: *mut u8; // x1 | x13 | x8
  let mut v6: *mut u8; // x0 | x10 | x11
  let mut v7: i64; // x10
  let mut v8: *mut u8; // x10 | x11 | x13
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: u8; // stack - 0x48 | w8
  let mut v11: [u8; 7]; // stack - 0x47
  let mut v12: u64; // d1 | stack - 0x40
  let mut v13: u64; // q1 | stack - 0x38
  let mut v14: u64; // d0 | stack - 0x30
  let mut v15: u64; // q0 | stack - 0x28
  
  v9 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(a1,a2);
  v9 = __RNvCslNj21SK8CUd_21delta_release_channel22strip_delta_url_prefix(SUB168(v9,0),SUB168(v9,8),_thread____,7);
  v4 = SUB168(v9,0);
  if v4 == core::ptr::null_mut__ {
    *(&mut a0[1] as *mut u8) = 2;
    return;
  }
  v6 = v4;
  v8 = core::ptr::null_mut__;
  while  {
    v5 = v8;
    v6 != &mut v4[SUB168(v9,8) as i64]
  } {
    v8 = &mut v6[1];
    v1 = *v6 as u32;
    if (*v6 as u8) <= 0xff {
      if 0xe0 <= v1 { // branch-flip
        v2 = v6[2] & 0x3f | (v6[1] & 0x3f) << 6;
        if 0xf0 <= v1 { // branch-flip
          v8 = &mut v6[4];
          v1 = v6[3] & 0x3f | v2 << 6 | (v1 & 7) << 0x12;
        }
        else {
          v8 = &mut v6[3];
          v1 = v2 | (v1 & 0x1f) << 0xc;
        }
      }
      else {
        v8 = &mut v6[2];
        v1 = v6[1] & 0x3f | (v1 & 0x1f) << 6;
      }
    }
    if (v1 == 0x23 || (v7 = v5 as i64 - v6 as i64, v6 = v8, v8 = &mut v8[v7], v1 & 0xffffffef == 0x2f)) {
      /* kuna: unstructured goto to label_103b4e7e8 */ panic!("kuna: unstructured goto to label_103b4e7e8");
    }
  }
  v5 = SUB168(v9,8);
// label_103b4e7e8:
  v9 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v4,v5);
  __RNvXs5_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v3,SUB168(v9,0),SUB168(v9,8));
  if v10 == 0x2 {
    *(&mut a0[1] as *mut u8) = 2;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
    return;
  }
  *a0 = v3;
  a0[1] = CONCAT71(v11,v10);
  a0[2] = v12;
  a0[3] = v13;
  a0[4] = v14;
  a0[5] = v15;
  return;
}
