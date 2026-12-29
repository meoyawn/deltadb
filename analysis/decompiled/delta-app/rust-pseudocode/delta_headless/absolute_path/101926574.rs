// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::absolute_path
// Address: 0x101926574; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless13absolute_path(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe x3
{
  let mut v1: *mut *mut (); // stack - 0x70 | x23
  let mut v2: *mut *const (); // stack - 0x68 | x22
  let mut v3: [u8; 16]; // q0 | stack - 0xc0 | x1 | x20
  let mut v4: *mut *mut (); // stack - 0x70 | x23 | x8
  let mut v5: *mut (); // stack - 0xa0
  let mut v6: [u8; 32]; // stack - 0x90
  let mut v7: *mut (); // x0 | x22
  let mut v8: u64; // stack - 0xb0 | x0 | x21 | x8
  let mut v9: *mut (); // x20
  let mut v10: i64; // stack - 0xc0 | x1 | x21
  let mut v11: u64; // x23 | x24
  let mut v12: u64; // stack - 0xb0 | x21 | x8
  let mut v13: u64; // stack - 0x98 | stack - 0xb0 | x21 | x8
  let mut v14: *mut *const (); // stack - 0x68 | stack - 0x78 | x22 | x23
  let mut v15: u64; // stack - 0x60
  
  v9 = *((*a1 as i64 + 8) as *mut *mut ());
  v11 = *(a1[1] as *mut u64);
  if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11is_absolute(v9,v11) & 1 != 0 { // branch-flip
    v3._0_16_ = *a1;
    v12 = *(a1[1] as *mut u64);
  }
  else {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&mut v4);
    v2 = v14;
    v1 = v4;
    if v4 == 0xffffffffffffffff as *mut *mut () {
      v8 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECsltTK35yF6pL_14delta_headless(v14,0x107dbb185,0x25);
      *a0 = 0xffffffffffffffff;
      a0[1] = v8;
      v10 = *(*a1 as *mut i64);
      if v10 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1); // return-dupe
      return;
    }
    v10 = *(*a1 as *mut i64);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v3,v14,v15,v9,v11);
    if v10 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1);
    }
    if v1 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
  }
  v8 = v12;
  if 0 <= (v12 as i64) {
    /* kuna: unstructured goto to label_10192662c */ panic!("kuna: unstructured goto to label_10192662c");
  }
  v11 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v8);
// label_10192662c:
    v9 = v3._8_8_ as *mut ();
    if v8 == 0 {
      v7 = 0x1 as *mut ();
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v4,1,0);
      /* kuna: unstructured goto to label_1019266c0 */ panic!("kuna: unstructured goto to label_1019266c0");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = 1;
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
    if !(v7 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v7,v9,v8);
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v4,v7,v8);
// label_1019266c0:
  if v4 != core::ptr::null_mut__ { // branch-flip
    *a0 = v8;
    a0[1] = v7 as u64;
    a0[2] = v8;
    v10 = v3._0_8_;
    if v3._0_8_ == 0 {
      return;
    }
  }
  else {
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1);
    }
    v5 = v9;
    v13 = v8;
    v4 = &mut v5;
    v14 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x1093799dd,&mut v4);
    v4 = 0xffffffffffffffff as *mut *mut ();
    v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsltTK35yF6pL_14delta_headless(v6,&mut v4);
    *a0 = 0xffffffffffffffff;
    a0[1] = v8;
    v10 = v3._0_8_;
    if v3._0_8_ == 0 {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1);
  return;
}
