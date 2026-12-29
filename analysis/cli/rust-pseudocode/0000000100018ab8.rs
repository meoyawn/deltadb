// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100018ab8; symbol: delta::normalize_open_target

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta21normalize_open_target(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u64; // x23
  let mut v2: i64; // stack - 0xa8 | x20 | x24
  let mut v3: i64; // stack - 0xa0 | x0 | x21 | x23
  let mut v4: i64; // stack - 0x90 | x8 | x9
  let mut v5: i64; // stack - 0xa8 | x24
  let mut v6: i64; // stack - 0x60 | x21
  let mut v7: *mut i64; // stack - 0x50 | x8
  let mut v8: i64; // stack - 0xa8 | x20 | x24 | x8
  let mut v9: i64; // stack - 0x60 | stack - 0xa0 | x0 | x21 | x23
  let mut v10: i64; // stack - 0x58 | stack - 0x98 | x22
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: i64; // stack - 0xa0 | x23
  let mut v13: i64; // stack - 0x58 | stack - 0x98 | x22
  let mut v14: u8; // stack - 0x88 | w8
  let mut v15: [u8; 7]; // stack - 0x87
  let mut v16: u64; // stack - 0x80 | x24
  let mut v17: i64; // stack - 0x58 | x22
  let mut v18: *mut *const (); // stack - 0x48
  
  v8 = *a1;
  if v8 == -1 {
    v8 = -1;
    /* kuna: unstructured goto to label_100018bd4 */ panic!("kuna: unstructured goto to label_100018bd4");
  }
  v9 = a1[1];
  v10 = a1[2];
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v4,v9,v10);
  if v4 != 1 {
    v1 = CONCAT71(v15,v14);
    __RNvNtCsf6Ugp14WWaS_9delta_app3url14parse_join_url(&mut v4,v1,v16);
    if (v4 != 0 || CONCAT71(v15,v14) != 0 || (__RNvNtCs5yj3heXl1W2_12delta_common10thread_url16parse_thread_url(&mut v4,v1,v16), v14 != 0x2)) {
      /* kuna: unstructured goto to label_100018bac */ panic!("kuna: unstructured goto to label_100018bac");
    }
    v11 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs40CL2fjZNU_5delta(v1,v16);
    if __RNvCslNj21SK8CUd_21delta_release_channel22strip_delta_url_prefix(SUB168(v11,0),SUB168(v11,8),1,0) != 0 {
      /* kuna: unstructured goto to label_100018bac */ panic!("kuna: unstructured goto to label_100018bac");
    }
  }
  if v10 != 0 { // branch-flip
    __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v5,v9,v10);
    v2 = v5;
    v3 = v12;
    if v5 == -1 {
      /* kuna: unstructured goto to label_100018bf8 */ panic!("kuna: unstructured goto to label_100018bf8");
    }
  }
  else {
    v12 = 0x1007602d8;
// label_100018bf8:
    v7 = &mut v6;
    v18 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v6 = v9;
    v17 = v10;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4,0x10072c889,&mut v7);
    v13 = v10;
    v2 = -1;
    v3 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v12,&mut v4);
  }
  v10 = v13;
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v8,1);
  }
  if v2 != -1 {
    v8 = v2;
    v9 = v3;
// label_100018bac:
    *a0 = v8;
    a0[1] = v9;
    a0[2] = v10;
    return;
  }
  v8 = -2;
  a0[1] = v3;
// label_100018bd4:
  *a0 = v8;
  return;
}
