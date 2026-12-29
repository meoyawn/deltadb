// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::normalized_provider_rejection_message
// Address: 0x1035630d0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent37normalized_provider_rejection_message(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // stack - 0x100
  let mut v2: i64; // stack - 0xb8 | x8
  let mut v3: u64; // stack - 0x50 | stack - 0x70 | x1 | x20
  let mut v4: [u64; 4]; // stack - 0x48 | stack - 0x50 | stack - 0x68 | stack - 0x70 | x1 | x2 | x20 | x21 | x8
  let mut v5: i64; // x0
  let mut v6: *mut i64; // x0
  let mut v7: *mut (); // x0 | x21
  let mut v8: u64; // x9
  let mut v9: *mut (); // x22
  let mut v10: u64; // x23
  let mut v11: [u8; 16]; // q0 | stack - 0xa8 | stack - 0xf0
  let mut v12: u64; // d0 | stack - 0x98 | stack - 0xe0
  let mut v13: u64; // q0 | stack - 0x90 | stack - 0xd8
  let mut v14: u64; // d1 | stack - 0x88 | stack - 0xd0
  let mut v15: u64; // q1 | stack - 0x80 | stack - 0xc8
  let mut v16: u64; // stack - 0x78 | stack - 0xc0 | x8
  let mut v17: *mut i64; // stack - 0xb0 | x0 | x22
  let mut v18: [u8; 16]; // q0 | stack - 0xa8
  let mut v19: u64; // d0 | stack - 0x98
  let mut v20: u64; // q0 | stack - 0x90
  let mut v21: u64; // d1 | stack - 0x88
  let mut v22: u64; // q1 | stack - 0x80
  let mut v23: u64; // stack - 0x78 | x8
  let mut v24: u64; // stack - 0x48 | stack - 0x68 | x2 | x21
  
  v4[1] = 0;
  v4[2] = 0;
  v3 = a1;
  v4[0] = a2;
  v4[3] = a1;
  v24 = a2;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
  if v2 != -1 {
    v12 = v19;
    v13 = v20;
    v14 = v21;
    v15 = v22;
    v16 = v23;
    v11._0_16_ = v18._0_16_;
    v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0bfd,5,v1);
    if ((((v5 == 0 || (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f17,7,v5) as *mut i64, v6 == core::ptr::null_mut__)) && (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f17,7,v1) as *mut i64, v6 == core::ptr::null_mut__)) || (*v6 != -0x7ffffffffffffffd)) && ((((v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0bfd,5,v1), v5 == 0 || (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f1e,6,v5) as *mut i64, v6 == core::ptr::null_mut__)) && (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f1e,6,v1) as *mut i64, v6 == core::ptr::null_mut__)) || (*v6 != -0x7ffffffffffffffd)))) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v1);
      /* kuna: unstructured goto to label_1035632bc */ panic!("kuna: unstructured goto to label_1035632bc");
    }
    a1 = v6[3];
    if 0 <= (a1 as i64) { // branch-flip
      if a1 == 0 {
        v7 = 0x1 as *mut ();
// label_1035632e4:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v1);
        *a0 = a1;
        a0[1] = v7 as u64;
        a0[2] = a1;
        return;
      }
      v9 = v6[2] as *mut ();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1) as *mut ();
      if v7 != core::ptr::null_mut__ {
        memcpy(v7,v9,a1);
        /* kuna: unstructured goto to label_1035632e4 */ panic!("kuna: unstructured goto to label_1035632e4");
      }
    }
    else {
      v10 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a1);
  }
  if *v17 != 1 { // branch-flip
    if (*v17 == 0 && (v17[2] != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[1],v17[2],1);
    }
  }
  else {
    v8 = v17[1] & 3;
    if 2 <= v8 - 2 && v8 != 0 {
      v4[0] = v17[1] - 1;
      v3 = CONCAT71(v3._1_7_,3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v4);
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x28,8);
// label_1035632bc:
  a0[1] = a1;
  a0[2] = a2;
  *a0 = 0xffffffffffffffff;
  return;
}
