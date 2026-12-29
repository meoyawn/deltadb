// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_inspector::open_window
// Address: 0x100f1defc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app17history_inspector11open_window(mut a0: *mut [u8; 16], mut a1: *mut ()) // return-dupe x3
{
  let mut v1: *mut u32; // x9
  let mut v2: *mut u32; // x12
  let mut v3: *mut u64; // x8 | x9
  let mut v4: *mut i32; // x8
  let mut v5: bool; // tmp
  let mut v6: u32; // w10
  let mut v7: [u8; 16]; // d2 | q2 | stack - 0x696c | stack - 0x6a58 | stack - 0x6b38 | stack - 0x6b40 | stack - 0x6b44
  let mut v8: [u8; 12]; // d1 | stack - 0x694c | stack - 0x6a38 | stack - 0x6b20 | stack - 0x6b24
  let mut v9: [u8; 16]; // q0 | q1 | q4 | ram 0x10780c300 | stack - 0x2368 | stack - 0x2380 | stack - 0x2b00 | stack - 0x6940 | stack - 0x6a21 | stack - 0x6a28 | stack - 0x6a30 | stack - 0x6b18 | stack - 0x6b70 | x1:x0
  let mut v10: [u8; 8]; // d0 | q0 | stack - 0x237c | stack - 0x2380 | stack - 0x2b00 | stack - 0x2c20 | w20 | w21 | w8 | x22 | x8
  let mut v11: [u8; 20]; // stack - 0x691c
  let mut v12: u8; // stack - 0x68e0
  let mut v13: [u64; 2]; // stack - 0x69f0
  let mut v14: u64; // stack - 0x4638 | stack - 0x4640 | stack - 0x68d8 | x0 | x22
  let mut v15: [u8; 32]; // stack - 0xe0
  let mut v16: [u8; 8]; // stack - 0x80
  let mut v17: i64; // q1 | stack - 0x2368 | stack - 0x2ae8 | stack - 0x6998 | x9
  let mut v18: [u32; 2]; // stack - 0xc0
  let mut v19: u32; // stack - 0x23a0 | w1
  let mut v20: u64; // q0 | stack - 0x2378 | x0 | x21 | x22 | x8 | x9
  let mut v21: i64; // tmp_ldxn | x0 | x22 | x8
  let mut v22: i64; // tmp_ldxn | x8
  let mut v23: u64; // stack - 0x2318 | x0 | x23
  let mut v24: *mut (); // x0 | x20
  let mut v25: *mut [u8; 16]; // stack - 0x2378 | x0 | x20 | x8
  let mut v26: *mut u32; // x12 | x9
  let mut v27: i32; // stack - 0x237c | w20
  let mut v28: i32; // stack - 0x2380 | w21
  let mut v29: u64; // x21
  let mut v30: [u8; 8]; // stack - 0x2380 | x22
  let mut v31: u32; // stack - 0x6b54
  let mut v32: u32; // stack - 0x6b50
  let mut v33: u32; // stack - 0x6b4c
  let mut v34: u32; // stack - 0x6b48
  let mut v35: u32; // stack - 0x6b44
  let mut v36: u32; // stack - 0x6b38
  let mut v37: u32; // stack - 0x6b34
  let mut v38: u32; // stack - 0x6b30
  let mut v39: u32; // stack - 0x6b2c
  let mut v40: u32; // stack - 0x6b28
  let mut v41: u32; // stack - 0x6b24
  let mut v42: u32; // stack - 0x6b18
  let mut v43: u32; // stack - 0x6aec
  let mut v44: u32; // stack - 0x6ae8 | w8
  let mut v45: u64; // d1 | stack - 0x6a68 | stack - 0x6b50
  let mut v46: u64; // q1 | stack - 0x6a60 | stack - 0x6b48
  let mut v47: u64; // d2 | stack - 0x6a58 | stack - 0x6b40
  let mut v48: u64; // q2 | stack - 0x6a50 | stack - 0x6b38
  let mut v49: u64; // d1 | stack - 0x6a48 | stack - 0x6b30
  let mut v50: u64; // q1 | stack - 0x6a40 | stack - 0x6b28
  let mut v51: u64; // d1 | stack - 0x6a38 | stack - 0x6b20
  let mut v52: u64; // q1 | stack - 0x6a30 | stack - 0x6b18
  let mut v53: [u8; 6]; // stack - 0x6a28
  let mut v54: u8; // stack - 0x6a21
  let mut v55: u64; // stack - 0x69e0
  let mut v56: u64; // stack - 0x69c8
  let mut v57: u64; // d0 | stack - 0x2380 | stack - 0x69b0
  let mut v58: u64; // stack - 0x69a8
  let mut v59: *mut u32; // d1 | stack - 0x2370 | stack - 0x69a0
  let mut v60: i64; // q1 | stack - 0x2368 | stack - 0x6998 | x9
  let mut v61: u8; // stack - 0x698c
  let mut v62: u64; // stack - 0x6988
  let mut v63: u32; // stack - 0x6980
  let mut v64: u64; // d1 | stack - 0x697c
  let mut v65: u64; // q1 | stack - 0x6974
  let mut v66: u64; // d1 | stack - 0x695c
  let mut v67: u64; // q1 | stack - 0x6954
  let mut v68: u32; // stack - 0x6940 | stack - 0x6b18
  let mut v69: [u8; 12]; // stack - 0x693c
  let mut v70: u64; // stack - 0x6930
  let mut v71: u32; // stack - 0x6928
  let mut v72: u64; // d1 | ram 0x107811de8 | stack - 0x6924
  let mut v73: u64; // d0 | ram 0x107811c20 | stack - 0x6908
  let mut v74: [u8; 16]; // q0 | stack - 0x6900 | x0
  let mut v75: [u8; 16]; // q1 | stack - 0x68f0
  let mut v76: [u8; 7]; // stack - 0x68df
  let mut v77: u64; // stack - 0x68d8 | x22
  let mut v78: u64; // stack - 0x6060
  let mut v79: u64; // stack - 0x4638 | stack - 0x4640 | x0
  let mut v80: [u8; 16]; // q0 | stack - 0x2c20
  let mut v81: [u8; 16]; // q1 | stack - 0x2370 | stack - 0x2c10
  let mut v82: u64; // stack - 0x2360 | stack - 0x2c00 | x8
  let mut v83: [u8; 16]; // stack - 0x2b00
  let mut v84: [u8; 16]; // d1 | q1 | stack - 0x2390 | stack - 0x2af0
  let mut v85: *mut *const (); // d0 | stack - 0x2360 | stack - 0x2ae0
  let mut v86: u64; // q0 | stack - 0x2ad8
  let mut v87: u64; // stack - 0x2ad0 | x8
  let mut v88: u32; // stack - 0x239c | w2
  let mut v89: [u8; 16]; // q1 | stack - 0x2390
  let mut v90: *mut u32; // d1 | stack - 0x2370 | x22 | x8
  let mut v91: u32; // stack - 0x2360 | stack - 0x6ae8 | w8
  let mut v92: u32; // stack - 0x235c
  let mut v93: u64; // q0 | stack - 0x2358 | stack - 0x2ad8
  let mut v94: u64; // stack - 0x2350 | stack - 0x2ad0 | x8
  let mut v95: u8; // stack - 0x2348
  let mut v96: [u8; 16]; // q0 | stack - 0x2338 | stack - 0x6900
  let mut v97: [u8; 16]; // q1 | stack - 0x2328 | stack - 0x68f0
  let mut v98: u64; // stack - 0x2318 | x0 | x23
  let mut v99: u64; // stack - 0x2310 | x0
  let mut v100: u32; // stack - 0x2308
  let mut v101: u8; // stack - 0x22e8
  let mut v102: u8; // stack - 0x22d7
  let mut v103: [u8; 16]; // q0 | q1 | ram 0x10780c300 | stack - 0x2368 | stack - 0x6b70 | stack - 0xb8
  let mut v104: u64; // d0 | stack - 0xa8
  let mut v105: u64; // q1 | stack - 0x78 | stack - 0x98
  let mut v106: [u8; 16]; // q2 | stack - 0x70 | stack - 0x90
  let mut v107: u64; // q1 | stack - 0x78
  let mut v108: [u8; 16]; // q2 | stack - 0x70
  
  v78 = 0;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(v10,a1);
  v30 = v10._0_8_;
  v29 = v20 as u64;
  if v90 != core::ptr::null_mut__ {
    v26 = (v20 as i64 + 4) as *mut u32;
    loop {
      if (*(&mut v26[7] as *mut i64) == -0x57c690678c3b478d && *(&mut v26[5] as *mut i64) == -0x23e4c2957d1c103a) && v26[-1] != 0 {
        v12 = 1;
        v14 = 0;
        v20 = &mut v12 as *mut [u8; 16];
        v10._0_8_ = &mut v14 as [u8; 8];
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_window_erased(a1,v26[-1],*v26,v10,0x109556508);
        if v14 & 1 == 0 {
          /* kuna: unstructured goto to label_100f1e8d4 */ panic!("kuna: unstructured goto to label_100f1e8d4");
        }
        if v79 != 0 {
          /* kuna: unstructured goto to label_100f1e45c */ panic!("kuna: unstructured goto to label_100f1e45c");
        }
        /* kuna: unstructured goto to label_100f1e4a0 */ panic!("kuna: unstructured goto to label_100f1e4a0");
      }
      v1 = &mut v26[10];
      v2 = &mut v26[9];
      v26 = v1;
      if !(v2 != (v20 as i64 + v90 as i64 * 0x28) as *mut u32) {
        break;
      }
    }
  }
  if v10._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v10._0_8_ as i64 * 0x28,8);
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,0x107bb839c as *mut u8,0x22);
  v29 = 0xff;
  v91 = v44;
  v60 = (v43 as u64) << 0x20;
  v57 = v10._0_8_;
  v58 = v20 as u64;
  v59 = v90;
  v17 = v60;
  __RNvMst_NtCsknDSj2gI8Pz_4gpui8platformNtB5_12WindowBounds8centered(v11,a1);
  v37 = ((v48 as u64) >> 0x20) as u32;
  v36 = v48 as u32;
  v39 = ((v49 as u64) >> 0x20) as u32;
  v38 = v49 as u32;
  v41 = ((v50 as u64) >> 0x20) as u32;
  v40 = v50 as u32;
  v42 = v52 as u32;
  v33 = ((v45 as u64) >> 0x20) as u32;
  v32 = v45 as u32;
  v35 = ((v46 as u64) >> 0x20) as u32;
  v34 = v46 as u32;
  v9[0xe] = 2;
  v9._8_6_ = v53;
  v9[0xf] = v54;
  v55 = 0xffffffffffffffff;
  v56 = 0xffffffffffffffff;
  v13[0] = 0;
  v61 = 0;
  v62 = 0;
  v64 = CONCAT44(v32,v31);
  v65 = CONCAT44(v34,v33);
  v7._4_8_ = v47;
  v7._0_4_ = v35;
  v7._12_4_ = v36;
  v66 = CONCAT44(v38,v37);
  v67 = CONCAT44(v40,v39);
  v8._4_8_ = v51;
  v8._0_4_ = v41;
  v9._0_8_ = v52;
  v69._0_12_ = SUB1612(v9._0_16_,4);
  v68 = v42;
  v70 = 0;
  v63 = 0x1fc9f08;
  v71 = 1;
  v72 = dat_107811de8;
  v73 = dat_107811c20;
  v74._0_16_ = *a0;
  v75._0_16_ = a0[1];
  *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
  a0 = *((a1 as i64 + 0x88) as *mut *mut [u8; 16]);
  v25 = (*((a1 as i64 + 0x90) as *mut u32) as u64) as *mut [u8; 16];
  if a0 <= v25 {
    if a0 <= (0xfffffffe as *mut [u8; 16]) {
      if a0 == *((a1 as i64 + 0x78) as *mut *mut [u8; 16]) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(a1 as i64 + 0x78);
      }
      v3 = (*((a1 as i64 + 0x80) as *mut i64) + a0 as i64 * 0x10) as *mut u64;
      *v3 = 0;
      v29 = 1;
      *(&mut v3[1] as *mut u32) = 1;
      *((a1 as i64 + 0x88) as *mut i64) = *a0 as i64 + 1;
      *((a1 as i64 + 0x90) as *mut i32) = a0 as i32 + 1;
      /* kuna: unstructured goto to label_100f1e1b4 */ panic!("kuna: unstructured goto to label_100f1e1b4");
    }
// label_100f1e8b0:
    __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_full_,0xf,s_109554720);
// label_100f1e8c8:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109561f78);
// label_100f1e8d4:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v10);
    v79 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10780db60,0x10,v10);
// label_100f1e45c:
    v20 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut [u8; 16];
    v10._0_8_ = &mut v14 as [u8; 8];
    v14 = v79;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568e60,0x107767f3a,v10,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v14);
// label_100f1e4a0:
    if v30 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v30 as i64 * 0x28,8);
    }
    v21 = *((*a0 as i64 + 8) as *mut i64);
    if v21 != -1 {
      v22 = *((v21 + 8) as *mut i64);
      *((v21 + 8) as *mut i64) = v22 + -1;
      LORelease();
      if v22 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
        return;
      }
      return;
    }
    return;
  }
  v3 = (*((a1 as i64 + 0x80) as *mut i64) + v25 as i64 * 0x10) as *mut u64;
  v6 = *(&mut v3[1] as *mut u32);
  v29 = (v6 | 1) as u64;
  *((a1 as i64 + 0x90) as *mut u32) = *(v3 as *mut u32);
  *v3 = 0;
  *(&mut v3[1] as *mut u32) = v6 | 1;
  a0 = v25;
// label_100f1e1b4:
  v9._0_16_ = dat_10780c300;
  *((a1 as i64 + 0x94) as *mut i32) = *((a1 as i64 + 0x94) as *mut i32) + 1;
  v28 = v29 as i32;
  v27 = a0 as i32;
  v10._4_4_ = v27;
  v10._0_4_ = v28;
  v20 = 0x107812ba4 as *mut [u8; 16];
  v90 = 0x2e as *mut u32;
  v92 = SUB164(dat_10780c300,0xc);
  v91 = SUB164(dat_10780c300,8);
  v17 = SUB168(dat_10780c300,0);
  __RNvMst_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window3new(&mut v12,v10,v13,a1);
  if CONCAT71(v76,v12) == 2 {
    if ((a0 as u64 & 0xffffffff < *((a1 as i64 + 0x88) as *mut u64) && (*((a1 as i64 + 0x80) as *mut i64) != 0)) && (v3 = (*((a1 as i64 + 0x80) as *mut i64) + (a0 as u64 & 0xffffffff) * 0x10) as *mut u64, *(&mut v3[1] as *mut i32) == v28)) {
      v23 = *v3;
      *(v3 as *mut u32) = *((a1 as i64 + 0x90) as *mut u32);
      *((a1 as i64 + 0x90) as *mut i32) = v27;
      *((a1 as i64 + 0x94) as *mut i32) = *((a1 as i64 + 0x94) as *mut i32) + -1;
      *(&mut v3[1] as *mut i32) = v28 + 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v23);
    }
    if v74._8_8_ != -1 {
      v21 = *((v74._8_8_ + 8) as *mut i64);
      *((v74._8_8_ + 8) as *mut i64) = v21 + -1;
      LORelease();
      if v21 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74._8_8_,0x50,8);
      }
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
    v14 = v77;
    v20 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut [u8; 16];
    v10._0_8_ = &mut v14 as [u8; 8];
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568e48,0x107767f3a,v10,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v14);
    return;
  }
  memcpy(&mut v14,&mut v12,0x22a0);
  v21 = *((a1 as i64 + 0x148) as *mut i64);
  if v21 == *((a1 as i64 + 0x138) as *mut i64) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCsknDSj2gI8Pz_4gpui8geometry5PointNtBP_6PixelsEE8grow_oneBR_(a1 as i64 + 0x138);
  }
  v4 = (*((a1 as i64 + 0x140) as *mut i64) + v21 * 8) as *mut i32;
  *v4 = v28;
  v4[1] = v27;
  *((a1 as i64 + 0x148) as *mut i64) = v21 + 1;
  __RNvNtCs8jh2l0cvhm7_16delta_appearance20settings_integration21apply_window_rem_size(&mut v14,a1);
  *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app17history_inspector16HistoryInspectorEB1a_(v15,a1 as i64 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v16,v15);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v10,v15);
  v21 = v20 as i64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v17,a1,0x109568330);
  v23 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
  v99 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
  v96._0_16_ = v74._0_16_;
  v97._0_16_ = v75._0_16_;
  v10._0_8_ = 0;
  v20 = 0x8 as *mut [u8; 16];
  v90 = core::ptr::null_mut__;
  v101 = 0;
  v102 = 0;
  v100 = 0;
  v98 = v23;
  v95 = 0xff;
  if v21 != -1 {
    v22 = *((v21 + 8) as *mut i64);
    *((v21 + 8) as *mut i64) = v22 + -1;
    LORelease();
    if v22 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    }
  }
  if *((a1 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
    v104 = *((*((a1 as i64 + 0x140) as *mut i64) + *((a1 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v104 = 0;
  }
  v105 = v107;
  v106._0_16_ = v108._0_16_;
  v103._0_16_ = v9._0_16_;
  v18[0] = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,v18);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app17history_inspector16HistoryInspectorEB19_(&mut v19,a1 as i64 + 0x28,v15,v10);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
  v16[0] = 1;
  v18[0] &= 0xffffff00;
  v20 = &mut v19 as *mut [u8; 16];
  v10._0_8_ = v16 as [u8; 8];
  v30 = 0x107812ba4;
  v90 = v18;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v19,0x107812ba4,0x2e,v10,0x109562648);
  if v18[0] & 1 == 0 {
    /* kuna: unstructured goto to label_100f1e8c8 */ panic!("kuna: unstructured goto to label_100f1e8c8");
  }
  __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(&mut v14);
  v9._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 as i64 + 0x28,v19,v88);
  if SUB168(v9._0_16_,0) != 0 {
    (**((SUB168(v9._0_16_,8) + 0x18) as *mut *mut *const ()))(v10);
    if v20 == 0xa8396f9873c4b873 as *mut [u8; 16] && v10._0_8_ == 0xdc1b3d6a82e3efc6 {
      __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,SUB168(v9._0_16_,0) + 0x18);
      __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window5focus(&mut v14,v10,a1);
      __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v10);
      v21 = *(v20 as *mut i64);
      *(v20 as *mut i64) = v21 + -1;
      LORelease();
      if v21 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v20);
      }
      if *((a1 as i64 + 0x148) as *mut i64) != 0 {
        *((a1 as i64 + 0x148) as *mut i64) = *((a1 as i64 + 0x148) as *mut i64) + -1;
      }
      v10._0_16_ = v83._0_16_;
      v9._0_16_ = v10._0_16_;
      v90 = v84._0_8_ as *mut u32;
      v17 = v84._8_8_;
      v92 = ((v85 as u64) >> 0x20) as u32;
      v91 = SUB84(v85,0);
      v93 = v86;
      v94 = v87;
      v84._0_16_ = v89._0_16_;
      v85 = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs8hsSsqM5tuH_9delta_app17history_inspector16HistoryInspectorEBO_;
      v86 = 0x107812ba4;
      v87 = 0x2e;
      v10._0_4_ = SUB164(v83._0_16_,0);
      v5 = v10._0_4_ != 0;
      v10._0_16_ = v9._0_16_;
      if v5 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v10);
        if v20 != 0xffffffffffffffff as *mut [u8; 16] {
          v21 = *((v20 as i64 + 8) as *mut i64);
          *((v20 as i64 + 8) as *mut i64) = v21 + -1;
          LORelease();
          if v21 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,0x50,8);
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v25 != core::ptr::null_mut__ { // branch-flip
        *v25 = v80._0_16_;
        v25[1] = v81._0_16_;
        *(v25[2] as *mut u64) = v82;
        v20 = v25;
        v90 = 0x109558810 as *mut u32;
        v10._0_4_ = 4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,v10);
        __RNvMs3_NtCsknDSj2gI8Pz_4gpui6windowNtB5_16ArenaClearNeeded5clear(__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window4draw(&mut v14,a1),a1);
        v10._0_16_ = v80._0_16_;
        v17 = SUB168(v81._0_16_,8);
        v90 = SUB168(v81._0_16_,0);
        v92 = ((v82 as u64) >> 0x20) as u32;
        v91 = v82 as u32;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsknDSj2gI8Pz_4gpui6window8WindowIdNtBP_15AnyWindowHandleNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs8hsSsqM5tuH_9delta_app(v18,a1 as i64 + 0x2e8,v29,a0,v10);
        if (*((a1 as i64 + 0x88) as *mut u64) <= a0 as u64 & 0xffffffff || (v30 = (*((a1 as i64 + 0x80) as *mut i64) + (a0 as u64 & 0xffffffff) * 0x10) as *mut u64, *((v30 as i64 + 8) as *mut i32) != v28)) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095655f8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v10,&mut v14,0x22a0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22a0,8) as *mut ();
        if v24 != core::ptr::null_mut__ {
          memcpy(v24,v10,0x22a0);
          v23 = *(v30 as *mut u64);
          *(v30 as *mut *mut ()) = v24;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v23);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
          return;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x22a0);
      /* kuna: unstructured goto to label_100f1e8b0 */ panic!("kuna: unstructured goto to label_100f1e8b0");
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107812925,4,0x107812ba4,0x2e,0x109561360);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095655f8);
}
