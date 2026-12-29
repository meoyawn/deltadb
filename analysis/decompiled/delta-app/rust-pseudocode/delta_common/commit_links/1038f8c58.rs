// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::commit_links::detect_commit_link_at_offset
// Address: 0x1038f8c58; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common12commit_links28detect_commit_link_at_offset(mut a0: *mut u8, mut a1: *mut u8, mut a2: u64, mut a3: u64) // return-dupe x2
{
  let mut v1: *mut u8; // tmp
  let mut v2: u8; // w9
  let mut v3: i64; // stack - 0x80 | x22
  let mut v4: u64; // stack - 0x88 | stack - 0x98 | x1 | x22
  let mut v5: i64; // stack - 0x80 | x22
  let mut v6: *mut u64; // stack - 0x68 | x8
  let mut v7: u8; // stack - 0x51
  let mut v8: u64; // x1
  let mut v9: *mut u8; // x8
  let mut v10: u64; // x19 | x2 | x9
  let mut v11: u64; // x11 | x20 | x9
  let mut v12: u64; // x9
  let mut v13: u64; // stack - 0x88 | stack - 0x98 | x1 | x10 | x11 | x19 | x2 | x20 | x22 | x9
  let mut v14: u64; // x9
  let mut v15: u64; // x1 | x11 | x20 | x9
  let mut v16: u64; // stack - 0x78 | x23 | x24
  let mut v17: [u8; 16]; // x1:x0
  let mut v18: *mut (); // stack - 0x90 | x0 | x23
  let mut v19: u64; // stack - 0x88 | stack - 0x98 | x22
  let mut v20: u64; // stack - 0x78 | x23
  let mut v21: u64; // stack - 0x70
  let mut v22: *mut *const (); // stack - 0x60
  
  if (a2 <= a3 || (10 <= (a1[a3] as u8) as u32 - 0x30 && 6 <= (a1[a3] as u8 & 0xffffffdf) - 0x41)) {
// label_1038f8dd8:
    *a0 = 0xff;
    return;
  }
  v13 = a3;
  loop {
    v10 = v13;
    if v10 == 0 {
      break;
    }
    v13 = v10 - 1;
    if !((a1[v10 - 1] as u8) as u32 - 0x30 <= 9 || (a1[v10 - 1] as u8 & 0xffffffdf) - 0x41 <= 5) {
      break;
    }
  }
  v13 = a3 + 1;
  v15 = a2;
  if a2 <= v13 {
    v15 = a3 + 1;
  }
  loop {
    v11 = v13;
    v13 = v15;
    if a2 <= v11 {
      /* kuna: unstructured goto to label_1038f8d0c */ panic!("kuna: unstructured goto to label_1038f8d0c");
    }
    v13 = v11 + 1;
    if !((a1[v11] as u8) as u32 - 0x30 <= 9 || (a1[v11] as u8 & 0xffffffdf) - 0x41 <= 5) {
      break;
    }
  }
  v15 = v11;
  v13 = v11;
// label_1038f8d0c:
  if v10 != 0 {
    v12 = v10 - 1;
    if a2 <= v12 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,a2,s_1097517c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v2 = a1[v10 - 1];
    if (v2 == 0x5f || v2 as u32 - 0x30 <= 9) || (v2 & 0xffffffdf) - 0x41 <= 0x19 {
      /* kuna: unstructured goto to label_1038f8dd8 */ panic!("kuna: unstructured goto to label_1038f8dd8");
    }
  }
  if v11 < a2 {
    v2 = a1[v15];
    if (v2 == 0x5f || v2 as u32 - 0x30 <= 9) || (v2 & 0xffffffdf) - 0x41 <= 0x19 {
      /* kuna: unstructured goto to label_1038f8dd8 */ panic!("kuna: unstructured goto to label_1038f8dd8");
    }
  }
  if (((v10 <= v15 && (v15 <= a2)) && ((v10 == 0 || (0xc0 <= a1[v10])))) && ((v15 == a2 || (0xc0 <= a1[v15])))) {
    if (v13 - v10) - 7 <= 0x21 {
      v13 = v10;
      loop {
        if v15 == v13 {
          if (a2 != v10 && (((v10 != 0 && (a1[v10] <= 0xbf)) || ((v15 != a2 && (a1[v15] <= 0xbf)))))) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,v10,v15,s_1097517a8); // return-dupe
            a2 = v8;
            v12 = v14;
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,a2,s_1097517c0);
          }
          v13 = v15 - v10;
          if 0 <= (v13 as i64) {
            /* kuna: unstructured goto to label_1038f8e40 */ panic!("kuna: unstructured goto to label_1038f8e40");
          }
          v16 = 0;
          /* kuna: unstructured goto to label_1038f8e34 */ panic!("kuna: unstructured goto to label_1038f8e34");
        }
        v1 = &mut a1[v13] as *mut u8;
        v13 += 1;
        if !(0xfffffff5 < *v1 as u32 - 0x3a || 0xfffffffa <= (*v1 & 0xffffffdf) - 0x47) {
          break;
        }
      }
    }
    /* kuna: unstructured goto to label_1038f8dd8 */ panic!("kuna: unstructured goto to label_1038f8dd8");
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,v10,v15,s_1097517d8);
  /* kuna: unstructured goto to label_1038f8f18 */ panic!("kuna: unstructured goto to label_1038f8f18");
  loop {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = 1;
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1) as *mut ();
    if v18 != core::ptr::null_mut__ {
      break;
    }
// label_1038f8e34:
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v13) as *mut u8;
    a0 = v9;
// label_1038f8e40:
    if v15 == v10 {
      v18 = 0x1 as *mut ();
      /* kuna: unstructured goto to label_1038f8e80 */ panic!("kuna: unstructured goto to label_1038f8e80");
    }
  }
  memcpy(v18,&mut a1[v10],v13);
// label_1038f8e80:
  v5 = 0;
  v20 = 1;
  v21 = 0;
  v6 = &mut v4;
  v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v4 = v13;
  v19 = v13;
  if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&mut v5,0x109751908,0x1093b777f,&mut v6) == 0 {
    v16 = v20;
    v3 = v5;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,v20,v21);
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v3,1);
    }
    *(&mut a0[0x18] as *mut u64) = v10;
    *(&mut a0[0x20] as *mut u64) = v15;
    if v4 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v4,1);
    return;
  }
// label_1038f8f18:
  v17 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_,0x37,&mut v7,0x109751678,0x109751938);
  a2 = SUB168(v17,8);
  a1 = SUB168(v17,0);
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,v10,v15,s_1097517a8);
  a2 = v8;
  v12 = v14;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,a2,s_1097517c0);
}
