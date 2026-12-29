// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::url::parse_join_url
// Address: 0x101c2278c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app3url14parse_join_url(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: u32; // w12 | w14
  let mut v2: bool; // tmp
  let mut v3: u32; // w14
  let mut v4: [u32; 4]; // stack - 0x60 | w8
  let mut v5: u64; // x0 | x21
  let mut v6: *mut u8; // x0 | x10
  let mut v7: u64; // x1 | x20
  let mut v8: *mut u8; // x1 | x8
  let mut v9: *mut u8; // x1 | x13 | x8
  let mut v10: *mut u8; // x0 | x10 | x11
  let mut v11: i64; // x0 | x10 | x22
  let mut v12: *mut u8; // x10 | x11 | x13
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: u64; // stack - 0x50 | x8
  let mut v16: u64; // stack - 0x48 | x9
  
  v13 = __RNvCslNj21SK8CUd_21delta_release_channel19configured_site_url();
  v11 = SUB168(v13,0);
  v14 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(a1,a2);
  v7 = SUB168(v14,8);
  v5 = SUB168(v14,0);
  v14 = __RNvCslNj21SK8CUd_21delta_release_channel22strip_delta_url_prefix(v5,v7,_join__,5);
  v8 = SUB168(v14,8);
  v6 = SUB168(v14,0);
  if v6 == core::ptr::null_mut__ {
    if v11 != 0 { // branch-flip
      v14 = __RNvCslNj21SK8CUd_21delta_release_channel21strip_site_url_prefix(v5,v7,v11,SUB168(v13,8),_join__,5);
      v8 = SUB168(v14,8);
      v6 = SUB168(v14,0);
      if v6 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c227e4 */ panic!("kuna: unstructured goto to label_101c227e4");
      }
      v13 = __RNvCslNj21SK8CUd_21delta_release_channel21strip_site_url_prefix(v5,v7,v11,SUB168(v13,8),_threads_referrerInternalendpointUpToDate_,8);
      v8 = SUB168(v13,8);
      v6 = SUB168(v13,0);
    }
    else {
      v13 = __RNvCslNj21SK8CUd_21delta_release_channel36strip_delta_web_url_prefix_with_site(v5,v7,_join__,5,0);
      v8 = SUB168(v13,8);
      v6 = SUB168(v13,0);
      if v6 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101c227e4 */ panic!("kuna: unstructured goto to label_101c227e4");
      }
      v13 = __RNvCslNj21SK8CUd_21delta_release_channel36strip_delta_web_url_prefix_with_site(v5,v7,_threads_referrerInternalendpointUpToDate_,8,0);
      v8 = SUB168(v13,8);
      v6 = SUB168(v13,0);
    }
    if v6 == core::ptr::null_mut__ {
      *a0 = 0;
      a0[1] = 0;
      return;
    }
  }
// label_101c227e4:
  v10 = v6;
  v12 = core::ptr::null_mut__;
  while  {
    v9 = v12;
    v10 != &mut v6[v8 as i64]
  } {
    v12 = &mut v10[1];
    v1 = *v10 as u32;
    if (*v10 as u8) <= 0xff {
      if 0xe0 <= v1 { // branch-flip
        v3 = v10[2] & 0x3f | (v10[1] & 0x3f) << 6;
        if 0xf0 <= v1 { // branch-flip
          v12 = &mut v10[4];
          v1 = v10[3] & 0x3f | v3 << 6 | (v1 & 7) << 0x12;
        }
        else {
          v12 = &mut v10[3];
          v1 = v3 | (v1 & 0x1f) << 0xc;
        }
      }
      else {
        v12 = &mut v10[2];
        v1 = v10[1] & 0x3f | (v1 & 0x1f) << 6;
      }
    }
    if (v1 == 0x23 || (v11 = v9 as i64 - v10 as i64, v10 = v12, v12 = &mut v12[v11], v1 & 0xffffffef == 0x2f)) {
      /* kuna: unstructured goto to label_101c2289c */ panic!("kuna: unstructured goto to label_101c2289c");
    }
  }
  v9 = v8;
// label_101c2289c:
  v13 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(v6,v9);
  __RNvXs0_NtCs5yj3heXl1W2_12delta_common15cloud_thread_idNtB5_13CloudThreadIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v4,SUB168(v13,0),SUB168(v13,8));
  v2 = v4[0] & 1 == 0;
  if v2 {
    a0[2] = v15;
    a0[3] = v16;
  }
  else {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v4 as u64 | 8);
  }
  *a0 = v2 as u64;
  a0[1] = 0;
  return;
}
