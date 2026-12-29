// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::sign_in_error_report
// Address: 0x100c6259c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app20sign_in_error_report(mut a0: *mut (), mut a1: *mut struct_38, mut a2: *mut u64, mut a3: u64) // return-dupe x3
{
  let mut v1: bool; // w25 | zr
  let mut v2: [u8; 296]; // stack - 0x3a0
  let mut v3: i64; // stack - 0xa8
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x108 | stack - 0x88 | stack - 0x90 | w8
  let mut v5: *mut *mut u64; // stack - 0x240 | x8
  let mut v6: *mut u64; // stack - 0x108 | x1 | x21 | x8
  let mut v7: i64; // stack - 0x190 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x100 | stack - 0xc0
  let mut v9: [u8; 24]; // stack - 0x258
  let mut v10: [u8; 24]; // stack - 0x270
  let mut v11: u8; // stack - 0x71
  let mut v12: bool; // w25 | zr
  let mut v13: i64; // tmp_ldxn | x8
  let mut v14: i64; // x0 | x22
  let mut v15: u64; // x0
  let mut v16: *mut struct_16; // x0 | x21
  let mut v17: *mut u64; // x0 | x21
  let mut v18: u64; // x1
  let mut v19: u64; // x2
  let mut v20: i64; // x8
  let mut v21: *mut i64; // x8
  let mut v22: i64; // x20
  let mut v23: u64; // x26
  let mut v24: struct_38; // q0 | stack - 0x3b0
  let mut v25: u64; // d8
  let mut v26: u64; // d0 | stack - 0x3b0
  let mut v27: i64; // q0 | stack - 0x3a8
  let mut v28: u8; // stack - 0x278
  let mut v29: *mut *const (); // stack - 0x238
  let mut v30: *mut u8; // stack - 0x230 | x8
  let mut v31: *mut *const (); // stack - 0x228
  let mut v32: i64; // stack - 0x188 | x8
  let mut v33: i64; // stack - 0x180 | x20 | x22 | x8
  let mut v34: i64; // stack - 0x100 | stack - 0xa8
  let mut v35: i64; // stack - 0xa0 | stack - 0xf8 | x8
  let mut v36: u64; // stack - 0x98 | stack - 0xb0 | stack - 0xf0 | x8
  let mut v37: u64; // stack - 0xb0 | x8
  let mut v38: i64; // stack - 0xa0
  let mut v39: u64; // stack - 0x98 | x8
  let mut v40: i64; // stack - 0x80 | stack - 0xf8 | x8 | x9
  
  v25 = (*a1).field_0x0;
  v22 = (*a1).field_0x8;
  if (v22 != -1 && (v13 = *((v22 + 8) as *mut i64), *((v22 + 8) as *mut i64) = v13 + 1, v13 < 0)) {
    (*(SoftwareBreakpoint(1,0x100c62b8c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v24 = a1[1];
  v23 = *a2;
  if 0x8000000000000006 <= v23 { // branch-flip
    v12 = 0;
  }
  else {
    v12 = v23 < 0x8000000000000000 && *(&mut a2[6] as *mut i16) == 0x192;
  }
  v14 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config7current();
  v13 = 0;
  if 0x8000000000000005 <= v23 {
    v13 = v23 + 0x7ffffffffffffffb;
  }
  if 3 <= v13 { // branch-flip
    if v13 <= 4 {
      if v13 != 3 { // branch-flip
        v15 = 0x1078096f9;
        v19 = 0x109551550;
        v18 = 0x3c;
      }
      else {
        v15 = 0x1078096c2;
        v19 = 0x109551538;
        v18 = 0x37;
      }
// label_100c62734:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,v15,v18,v19);
      v28 = 0;
      /* kuna: unstructured goto to label_100c6279c */ panic!("kuna: unstructured goto to label_100c6279c");
    }
    if v13 != 5 { // branch-flip
      v19 = 0x109551580;
// label_100c62790:
      v15 = 0x107809652;
      v18 = 0x24;
    }
    else {
      v15 = 0x107809735;
      v19 = 0x109551568;
      v18 = 0x12;
    }
// label_100c62798:
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,v15,v18,v19);
// label_100c6279c:
    v3 = 0;
    v38 = 1;
    v40 = 0x60000020;
    v39 = 0;
    v4._8_8_ = 0x1095538a8;
    v4._0_8_ = &mut v3 as *mut u64;
    if __RNvXs1K_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB6_11SignInErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a2,v4) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,&mut v11,0x1095517e8,0x1095538d8);
      /* kuna: unstructured goto to label_100c62b70 */ panic!("kuna: unstructured goto to label_100c62b70");
    }
    v35 = v38;
    v34 = v3;
    v36 = v39;
    v6 = 0x8000000000000003 as *mut u64;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v5,v2,0x1078095f2,0xc,&mut v6);
    v1 = 0;
    if v14 == 0 {
      v1 = v12;
    }
// label_100c62a70:
    if !v1 {
      /* kuna: unstructured goto to label_100c62a74 */ panic!("kuna: unstructured goto to label_100c62a74");
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v6,0x107809747,0xd);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_16;
    if v16 != core::ptr::null_mut__ {
      (*v16).field_0x0 = 1;
      (*v16).field_0x8 = 1;
      v4._0_8_ = v6;
      v4._8_8_ = v34;
      v40 = v35;
      if v33 == v7 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v7);
      }
      v21 = (v32 + v33 * 0x28) as *mut i64;
      *v21 = v4._0_8_ as i64;
      v21[1] = v4._8_8_;
      v21[2] = v40;
      v21[3] = v16 as i64;
      v21[4] = 0x109505f78;
      v33 += 1;
      memcpy(a0,&mut v5,0x130);
      if v22 == -1 {
        return;
      }
      v13 = *((v22 + 8) as *mut i64);
      *((v22 + 8) as *mut i64) = v13 + -1;
      LORelease();
      if v13 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      return;
    }
  }
  else {
    if v13 != 0 {
      if v13 != 1 { // branch-flip
        v15 = 0x107809697;
        v19 = 0x109551520;
        v18 = 0x2b;
      }
      else {
        v15 = 0x107809676;
        v19 = 0x109551508;
        v18 = 0x21;
      }
      /* kuna: unstructured goto to label_100c62798 */ panic!("kuna: unstructured goto to label_100c62798");
    }
    v20 = v23 ^ 0x8000000000000000;
    if 0 <= (v23 as i64) {
      v20 = 3;
    }
    if v20 <= 2 {
      if v20 == 0 {
        v15 = 0x107809588;
        v19 = 0x109551448;
        v18 = 0x3d;
        /* kuna: unstructured goto to label_100c62798 */ panic!("kuna: unstructured goto to label_100c62798");
      }
      if v20 == 1 {
        /* kuna: unstructured goto to label_100c62780 */ panic!("kuna: unstructured goto to label_100c62780");
      }
      if a3 & 1 != 0 {
        v15 = 0x1078095c5;
        v19 = 0x109551478;
        v18 = 0xf;
        /* kuna: unstructured goto to label_100c62734 */ panic!("kuna: unstructured goto to label_100c62734");
      }
      v6 = &mut a2[1];
      v5 = &mut v6;
      v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v10,0x109362a8e,&mut v5);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v2,v10,0x109551460);
      /* kuna: unstructured goto to label_100c6279c */ panic!("kuna: unstructured goto to label_100c6279c");
    }
    if v20 != 3 {
      if v20 != 4 {
// label_100c62780:
        v19 = 0x1095514f0;
        /* kuna: unstructured goto to label_100c62790 */ panic!("kuna: unstructured goto to label_100c62790");
      }
      v15 = 0x10780962a;
      v19 = 0x1095514d8;
      v18 = 0x28;
      /* kuna: unstructured goto to label_100c62798 */ panic!("kuna: unstructured goto to label_100c62798");
    }
    if *(&mut a2[6] as *mut i16) != 0x192 {
      v4._0_2_ = *(&mut a2[6] as *mut i16);
      v5 = &mut v6;
      v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      v30 = v4;
      v31 = __RNvXs3_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3imptNtB9_7Display3fmt;
      v6 = a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x109362aa8,&mut v5);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v2,v9,0x109551490);
      /* kuna: unstructured goto to label_100c6279c */ panic!("kuna: unstructured goto to label_100c6279c");
    }
    if v14 == 0 {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,0x1078095d4,0x1e,0x1095514a8);
      __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtNtCsf6Ugp14WWaS_9delta_app13cloud_session11SignInErrorNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(v8,a2);
      v35 = SUB168(v8._0_16_,8);
      v34 = SUB168(v8._0_16_,0);
      v36 = v37;
      v6 = 0x8000000000000003 as *mut u64;
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v5,v2,0x1078095f2,0xc,&mut v6);
      v1 = v12;
      /* kuna: unstructured goto to label_100c62a70 */ panic!("kuna: unstructured goto to label_100c62a70");
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,0x1078095fe,0x2c,0x1095514c0);
    __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtNtCsf6Ugp14WWaS_9delta_app13cloud_session11SignInErrorNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(v8,a2);
    v35 = SUB168(v8._0_16_,8);
    v34 = SUB168(v8._0_16_,0);
    v36 = v37;
    v6 = 0x8000000000000003 as *mut u64;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v5,v2,0x1078095f2,0xc,&mut v6);
// label_100c62a74:
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v6,0x1078078af,5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
    if v17 != core::ptr::null_mut__ {
      *v17 = 1;
      v17[1] = 1;
      v17[2] = v25;
      v17[3] = v22;
      v26 = v24.field_0x0;
      v27 = v24.field_0x8;
      v17[4] = v26;
      v17[5] = v27;
      v4._0_8_ = v6;
      v4._8_8_ = v34;
      v40 = v35;
      if v33 == v7 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v7);
      }
      v21 = (v32 + v33 * 0x28) as *mut i64;
      *v21 = v4._0_8_ as i64;
      v21[1] = v4._8_8_;
      v21[2] = v40;
      v21[3] = v17 as i64;
      v21[4] = 0x109505fa8;
      v33 += 1;
      memcpy(a0,&mut v5,0x130);
      return;
    }
// label_100c62b70:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(SoftwareBreakpoint(1,0x100c62b8c) as *mut *const ()))();
  return;
}
