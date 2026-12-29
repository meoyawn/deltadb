// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::take_auto_share_file
// Address: 0x100c62b8c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app20take_auto_share_file(mut a0: *mut u64)
{
  let mut v1: u64; // q0 | stack - 0x100 | stack - 0xe0 | x21 | x8
  let mut v2: *mut *const (); // stack - 0xb0 | x20
  let mut v3: *mut u64; // stack - 0xa8 | x21
  let mut v4: *mut *const (); // stack - 0xa0 | x23
  let mut v5: *mut u64; // stack - 0xb8 | x8
  let mut v6: u64; // d0 | stack - 0x108 | stack - 0xe8 | x0 | x20
  let mut v7: u64; // q0 | stack - 0x100 | stack - 0xe0 | stack - 0xf0 | x21 | x8
  let mut v8: u64; // stack - 0xc8
  let mut v9: u8; // stack - 0x41
  let mut v10: *mut *const (); // stack - 0xb0 | x20 | x8
  let mut v11: u64; // stack - 0xe8
  let mut v12: *mut *const (); // stack - 0xb0 | stack - 0xe0 | x8
  let mut v13: u64; // d0 | q0 | stack - 0x100 | stack - 0x108 | stack - 0xe0 | stack - 0xe8 | stack - 0xf0 | x0 | x20 | x21 | x8
  let mut v14: u64; // q0 | stack - 0x100 | stack - 0xe0 | x21 | x8
  let mut v15: u64; // stack - 0xf8 | x22
  let mut v16: *mut u64; // stack - 0xd8 | x9
  let mut v17: *mut *const (); // stack - 0xd0
  let mut v18: *mut *const (); // stack - 0xc0
  let mut v19: *mut u64; // stack - 0xa8 | x21 | x8
  let mut v20: *mut *const (); // stack - 0xa0 | x23
  let mut v21: *mut u8; // stack - 0x98
  let mut v22: u64; // d0 | ram 0x107397500 | stack - 0x90
  let mut v23: u64; // q0 | ram 0x107397508 | stack - 0x88
  let mut v24: u64; // stack - 0x80
  let mut v25: u64; // stack - 0x78
  let mut v26: u64; // d0 | ram 0x10780c1f0 | ram 0x10780c1f8 | stack - 0x70
  let mut v27: u64; // stack - 0x68
  let mut v28: *mut u64; // stack - 0x60 | x10
  let mut v29: *mut u64; // stack - 0x58 | x8
  let mut v30: u64; // stack - 0x50
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&mut v5,0x107809754,0xf);
  v2 = v10;
  if v5 as u64 & 1 != 0 { // branch-flip
    if v10 != 0xffffffffffffffff as *mut *const () && v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v10,1);
    }
    *a0 = 0xffffffffffffffff;
  }
  else {
    v4 = v20;
    v3 = v19;
    v11 = 0x107809754;
    v12 = 0xf as *mut *const ();
    v13 = __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix8unsetenv(0x107809754,0xf);
    if v13 != 0 {
      v6 = v13;
      v5 = &mut v11;
      v10 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtCs82bWklYMk3w_3std3ffi6os_str5OsStrNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
      v19 = &mut v6;
      v20 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109358a27,&mut v5,0x109531900); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    if v4 != core::ptr::null_mut__ { // branch-flip
      __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v6,v3,v4);
    }
    else {
      v6 = 0xffffffffffffffff;
      v14 = 0x109561b60;
    }
    if v2 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
    }
    v1 = v14;
    v13 = v6;
    if v6 != 0xffffffffffffffff {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v5,v14,v15);
      if v5 != core::ptr::null_mut__ {
        a0[2] = v15;
        *a0 = v13;
        a0[1] = v1;
        return;
      }
      v11 = 0xffffffffffffffff;
      v12 = v10;
      if v13 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v13,1);
      }
      if dat_109a3e0f8 != 0 {
        v8 = 0x109551598;
        v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        v6 = 0;
        v24 = 0x107806481;
        v25 = 9;
        v28 = &mut v8;
        v27 = 0x109362abd;
        v5 = core::ptr::null_mut__;
        v10 = 0x107806481 as *mut *const ();
        v19 = dat_106fe7010 as *mut u64;
        v20 = dat_106fe7018 as *mut *const ();
        v21 = _crates_delta_src_delta_rs_;
        v22 = dat_107397500;
        v23 = dat_107397508;
        v26 = dat_10780c1f0;
        v29 = &mut v6;
        v30 = 0x10953c088;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v9,&mut v5);
      }
      *a0 = 0xffffffffffffffff;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
      return;
    }
    v7 = v14;
    v13 = v14;
    if dat_109a3e0f8 != 0 {
      v11 = 0x109551598;
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      v16 = &mut v7;
      v17 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      v8 = 0;
      v24 = 0x107806481;
      v25 = 9;
      v28 = &mut v11;
      v27 = 0x109362ad5;
      v5 = core::ptr::null_mut__;
      v10 = 0x107806481 as *mut *const ();
      v19 = dat_106fe7010 as *mut u64;
      v20 = dat_106fe7018 as *mut *const ();
      v21 = _crates_delta_src_delta_rs_;
      v22 = dat_107397500;
      v23 = dat_107397508;
      v26 = dat_10780c1f8;
      v29 = &mut v8;
      v30 = 0x10953c088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v9,&mut v5);
      v13 = v7;
    }
    *a0 = 0xffffffffffffffff;
    if (2 <= (v13 & 3) - 2 && (v13 & 3 != 0)) {
      v10 = (v13 - 1) as *mut *const ();
      v5 = CONCAT71(v5._1_7_,3) as *mut u64;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v10);
      return;
    }
  }
  return;
}
