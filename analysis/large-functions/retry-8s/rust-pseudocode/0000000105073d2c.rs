// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105073d2c; symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector16tool_call_fields

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector16tool_call_fields(mut a0: *mut [u8; 16], mut a1: i64, mut a2: *mut [u8; 16], mut a3: *mut [u8; 16], mut a4: *mut i64, mut a5: *mut [u8; 16], mut a6: *mut u8) // return-dupe x2
{
  let mut v1: u64; // tmp
  let mut v2: [u8; 16]; // d0 | q0 | q1 | ram 0x1098a9780 | ram 0x1098a9790 | stack - 0x1c0 | stack - 0x300 | stack - 0x378 | stack - 0x380 | stack - 0x3b0 | x1:x0
  let mut v3: [u8; 16]; // d1 | q0 | q1 | ram 0x1098a9790 | stack - 0x368 | stack - 0x370 | stack - 0x3c0 | x1:x0
  let mut v4: [u8; 16]; // q0 | stack - 0x268
  let mut v5: [u8; 16]; // q1 | x1:x0
  let mut v6: [u8; 16]; // q1
  let mut v7: [u8; 16]; // q0 | stack - 0xcf | stack - 0xd0
  let mut v8: [u8; 16]; // q0 | stack - 0x170 | stack - 0x90 | stack - 0x98
  let mut v9: *mut u32; // stack - 0x1e8 | x19
  let mut v10: [u8; 16]; // q0 | q1 | ram 0x107d98dc0 | ram 0x107dcecd0 | ram 0x107e08d20 | stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x1d8 | stack - 0x3d8 | stack - 0xb0 | w8 | x11 | x22 | x23 | x27 | x28 | x8
  let mut v11: *mut [u8; 16]; // stack - 0x238 | x22 | x8
  let mut v12: u64; // stack - 0x318
  let mut v13: *mut [u8; 16]; // d0 | stack - 0x130 | stack - 0xc0 | x20 | x27 | x3 | x8
  let mut v14: u64; // stack - 0x1d8 | x8
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x188 | stack - 0x190 | stack - 0x230 | stack - 0x238 | stack - 0x280 | stack - 0x2d0 | stack - 0x310 | stack - 0xb0 | stack - 0xb8 | x8
  let mut v16: [u8; 16]; // q0 | q1 | ram 0x107e08d20 | stack - 0x280
  let mut v17: [u8; 16]; // d1 | q0 | q1 | stack - 0x2d0 | stack - 0x318 | x22
  let mut v18: u64; // stack - 0x148
  let mut v19: i64; // stack - 0x1f0 | x1
  let mut v20: *mut [u8; 16]; // d0 | q0 | stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x190 | stack - 0x390 | stack - 0xb0 | stack - 0xb8 | x2 | x28 | x8 | x9
  let mut v21: *mut i64; // stack - 0x1d0 | x0 | x8
  let mut v22: u8; // tmpzr | zr
  let mut v23: u64; // d0 | d2 | q0 | x0
  let mut v24: *mut [u8; 16]; // stack - 0x2c8 | stack - 0x310 | x0 | x22 | x26
  let mut v25: *mut [u8; 16]; // stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x270 | stack - 0x310 | stack - 0x3c0 | stack - 0x3c8 | stack - 0xb0 | x0 | x1 | x10 | x22 | x23 | x24 | x25 | x27 | x5 | x8 | x9
  let mut v26: *mut (); // stack - 0x120 | x0 | x19 | x21 | x23
  let mut v27: *mut u64; // x0 | x19
  let mut v28: *mut u64; // x0
  let mut v29: *mut u32; // stack - 0x120 | stack - 0x140 | stack - 0x1e8 | stack - 0x278 | stack - 0x2c8 | x0
  let mut v30: *mut [u8; 16]; // stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x230 | stack - 0x390 | stack - 0xb8 | stack - 0xc0 | x0 | x20 | x3 | x8
  let mut v31: *mut i64; // stack - 0x1d0 | x0 | x1
  let mut v32: i64; // stack - 0x200 | stack - 0x388 | tmp_ldxn | x0 | x1 | x27 | x8
  let mut v33: i64; // x1
  let mut v34: u32; // w8
  let mut v35: i32; // w8
  let mut v36: *mut i64; // stack - 0x1d0 | x0 | x23 | x8
  let mut v37: i64; // x8
  let mut v38: *mut [u8; 16]; // stack - 0xc0 | x0 | x24 | x25 | x27 | x8
  let mut v39: u64; // stack - 0x118 | stack - 0x128 | stack - 0x1b8 | stack - 0x1d8 | stack - 0x2f8 | x22 | x8 | x9
  let mut v40: *mut [u8; 16]; // x8
  let mut v41: u32; // w9
  let mut v42: u64; // x9
  let mut v43: u64; // x0 | x10 | x14
  let mut v44: u64; // x10
  let mut v45: *mut [u8; 16]; // x10
  let mut v46: u8; // b0 | d0 | h0 | s0 | w11
  let mut v47: *mut i64; // x16
  let mut v48: u64; // stack - 0x1c0 | stack - 0x300 | x0 | x19 | x25
  let mut v49: *mut u8; // stack - 0x120 | x0 | x19
  let mut v50: *mut [u8; 16]; // stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x1a0 | stack - 0x238 | stack - 0x2c8 | stack - 0x310 | x0 | x1 | x22 | x26
  let mut v51: *mut [u8; 16]; // stack - 0x118 | stack - 0x128 | stack - 0x198 | stack - 0x238 | stack - 0x2c8 | stack - 0x310 | x1 | x22 | x25 | x26
  let mut v52: *mut [u8; 16]; // stack - 0x3c8 | stack - 0xb0 | x10 | x23
  let mut v53: *mut (); // x23
  let mut v54: *mut [u8; 16]; // x0 | x24 | x25 | x27
  let mut v55: *mut u8; // stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x1a0 | stack - 0x1c8 | x0 | x27
  let mut v56: u64; // stack - 0x118 | stack - 0x128 | x15 | x28 | x8 | x9
  let mut v57: *mut [u8; 16]; // stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x198 | stack - 0x1f8 | stack - 0x390 | stack - 0xb0 | stack - 0xb8 | x1 | x2 | x28
  let mut v58: u64; // d1 | q0
  let mut v59: u64; // q1
  let mut v60: *mut [u8; 16]; // stack - 0x3d8 | stack - 0xb8 | x8
  let mut v61: *mut [u8; 16]; // stack - 0x3c8 | stack - 0xb0 | x10 | x23 | x27 | x5 | x9
  let mut v62: [u8; 16]; // q0 | q1 | ram 0x1098a9790 | stack - 0x3c0 | x19
  let mut v63: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | ram 0x1098a9790 | stack - 0x1c0 | stack - 0x300 | stack - 0x3b0
  let mut v64: [u8; 16]; // q0 | q1 | ram 0x1098a9780 | stack - 0x1c0 | stack - 0x3a0 | x1 | x10
  let mut v65: *mut [u8; 16]; // stack - 0x390 | x0 | x2 | x28
  let mut v66: *mut (); // stack - 0x388 | x11
  let mut v67: u64; // d0 | stack - 0x380
  let mut v68: u64; // q0 | stack - 0x378
  let mut v69: u64; // d1 | stack - 0x370
  let mut v70: u64; // q1 | stack - 0x368
  let mut v71: u64; // d0 | stack - 0x360
  let mut v72: u64; // q0 | stack - 0x358
  let mut v73: u64; // d1 | stack - 0x350
  let mut v74: u64; // q1 | stack - 0x348
  let mut v75: [u8; 16]; // d0 | q0 | stack - 0x340
  let mut v76: u64; // d1 | stack - 0x330
  let mut v77: u64; // q1 | stack - 0x328
  let mut v78: *mut [u8; 16]; // stack - 0x2c8 | stack - 0x310 | x0 | x22
  let mut v79: *mut i64; // stack - 0x2c0 | stack - 0x308 | x21 | x8
  let mut v80: u64; // stack - 0x1c0 | stack - 0x300
  let mut v81: u64; // d0 | stack - 0x1b8 | stack - 0x2f8
  let mut v82: [u8; 16]; // d1 | q0 | q1 | ram 0x1098a9790 | stack - 0x2f0 | stack - 0x3c0
  let mut v83: i64; // q1 | stack - 0x298 | stack - 0x2e0 | x0
  let mut v84: i64; // stack - 0x290 | stack - 0x2d8 | x1 | x8
  let mut v85: [u8; 16]; // d0 | q0 | stack - 0x2c0 | stack - 0x300 | x10 | x8
  let mut v86: u64; // d0 | stack - 0x2b0 | stack - 0x2f8 | x9
  let mut v87: u64; // q0 | stack - 0x2a8 | stack - 0x2f0
  let mut v88: u64; // d1 | stack - 0x2a0 | stack - 0x2e8
  let mut v89: i64; // q1 | stack - 0x298 | stack - 0x2e0 | x0
  let mut v90: i64; // stack - 0x290 | stack - 0x2d8 | x1 | x8
  let mut v91: *mut [u8; 16]; // stack - 0x270 | x0 | x24 | x8
  let mut v92: u64; // stack - 0x268
  let mut v93: u64; // d0 | stack - 0x260
  let mut v94: u64; // q0 | stack - 0x258
  let mut v95: u64; // d1 | stack - 0x250
  let mut v96: i64; // q1 | stack - 0x248 | x0
  let mut v97: u64; // stack - 0x240 | x1 | x8
  let mut v98: *mut [u8; 16]; // stack - 0x118 | stack - 0x128 | stack - 0x230 | x0 | x20 | x9
  let mut v99: u64; // d0 | stack - 0x228 | x8
  let mut v100: [u8; 16]; // d0 | q0 | q1 | ram 0x1098a9780 | stack - 0x1c0 | stack - 0x220 | stack - 0x300 | stack - 0x3b0
  let mut v101: [u8; 16]; // d1 | q0 | q1 | ram 0x1098a9780 | ram 0x1098a9790 | stack - 0x1c0 | stack - 0x210 | stack - 0x300 | stack - 0x3b0 | stack - 0x3c0
  let mut v102: i64; // q1 | stack - 0x200 | x0 | x27
  let mut v103: *mut [u8; 16]; // stack - 0x1f8 | x1 | x28 | x8
  let mut v104: *mut u32; // stack - 0x1e8 | x0 | x19
  let mut v105: *mut i64; // stack - 0x118 | stack - 0x128 | stack - 0x1e0 | x21 | x8
  let mut v106: *mut [u8; 16]; // stack - 0x1c8 | x8
  let mut v107: u64; // stack - 0x1c0 | stack - 0x300
  let mut v108: u64; // d0 | stack - 0x1b8 | stack - 0x2f8
  let mut v109: [u8; 16]; // d1 | q0 | q1 | ram 0x1098a9780 | ram 0x1098a9790 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x300 | stack - 0x3b0 | stack - 0x3c0
  let mut v110: *mut [u8; 16]; // q1 | stack - 0x1a0 | x0 | x22
  let mut v111: *mut [u8; 16]; // stack - 0x198 | x1 | x25 | x28 | x8
  let mut v112: *mut [u8; 16]; // stack - 0x180 | stack - 0x1c8 | stack - 0x270 | x8
  let mut v113: u64; // q1 | stack - 0x178 | stack - 0xa0
  let mut v114: [u8; 16]; // q1 | stack - 0x160 | stack - 0x88
  let mut v115: u64; // stack - 0x150 | stack - 0x78 | x8
  let mut v116: *mut u32; // stack - 0x140 | x0
  let mut v117: u64; // stack - 0x138 | x8
  let mut v118: [u8; 16]; // d1 | q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x1c0 | stack - 0x1c8 | stack - 0xa8 | stack - 0xb0 | x0 | x19 | x20 | x21 | x22 | x23 | x27 | x28
  let mut v119: u64; // d0 | stack - 0x110 | stack - 0x1b8 | stack - 0xa0
  let mut v120: u64; // q0 | stack - 0x108 | stack - 0x1b0 | stack - 0x98
  let mut v121: u64; // d1 | stack - 0x100 | stack - 0x1a8 | stack - 0x90 | x8
  let mut v122: *mut [u8; 16]; // q1 | stack - 0x1a0 | stack - 0xf8
  let mut v123: *mut [u8; 16]; // stack - 0x198 | stack - 0xf0 | x8
  let mut v124: [u8; 7]; // stack - 0xdf
  let mut v125: u8; // stack - 0xd8
  let mut v126: [u8; 7]; // stack - 0xd7
  let mut v127: u8; // stack - 0xd0
  let mut v128: [u8; 7]; // stack - 0xcf
  let mut v129: *mut [u8; 16]; // stack - 0xb0 | stack - 0xc8 | x8
  let mut v130: *mut [u8; 16]; // d1 | q0 | stack - 0x120 | stack - 0x188 | stack - 0x3c8 | stack - 0xb0 | x1 | x10 | x27 | x28 | x5 | x8 | x9
  let mut v131: u64; // d1 | q1 | stack - 0x118 | stack - 0xa8 | x2
  let mut v132: u64; // d0 | q1 | stack - 0xa0 | x0
  let mut v133: u64; // q0 | stack - 0x98
  let mut v134: u64; // stack - 0x90 | x8
  let mut v135: [u8; 16]; // q1 | stack - 0x88
  let mut v136: u64; // stack - 0x150 | stack - 0x78 | x8
  
  v64._0_8_ = a1;
  v25 = &mut v10;
  v24 = &mut v11 as *mut [u8; 16];
  v49 = &mut v12 as *mut u8;
  v54 = v25;
  v57 = a2;
  if (a4[7] == 0x12 && (v36 = a4[6] as *mut i64, (*v36 == 0x6c616e7265747865 && v36[1] == 0x61635f6c6f6f745f) && *(&mut v36[2] as *mut i16) == 0x6c6c)) {
    v51 = (a4[0xa2] + (*((a4[0xa3] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0)) as *mut [u8; 16];
    (**((a4[0xa3] + 0x18) as *mut *mut *const ()))(&mut v13,&mut v51[1]);
    if v20 == 0x13b4b5165243d1f9 as *mut [u8; 16] && v13 == 0xabee90b1e3b1c13f as *mut [u8; 16] {
      v67 = *(v51[1] as *mut u64);
      v68 = *(&mut v51[1][8] as *mut u64);
      v69 = *(v51[2] as *mut u64);
      v70 = *(&mut v51[2][8] as *mut u64);
      v71 = *(v51[3] as *mut u64);
      v72 = *(&mut v51[3][8] as *mut u64);
      v73 = *(v51[4] as *mut u64);
      v74 = *(&mut v51[4][8] as *mut u64);
      v75._0_16_ = v51[5];
      v76 = *(v51[6] as *mut u64);
      v77 = *(&mut v51[6][8] as *mut u64);
      v32 = *(a5[1] as *mut i64);
      v38 = v25;
      v55 = a5 as *mut u8;
      if ((*(*a5 as *mut i64) - v32) as u64) < 3 {
        /* kuna: unstructured goto to label_10507640c */ panic!("kuna: unstructured goto to label_10507640c");
      }
      /* kuna: unstructured goto to label_105073e40 */ panic!("kuna: unstructured goto to label_105073e40");
    }
  }
  v32 = *(__RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtCsd3o7nXBhynO_6thread14ToolCallStatusE4readBR_(&mut a4[0x98],a3) as *mut i64);
  v37 = *(__RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtCsd3o7nXBhynO_6thread14ToolCallStatusE4readBR_(&mut a4[0x98],a3) as *mut i64);
  if 2 <= v37 { // branch-flip
    if v37 != 2 { // branch-flip
      if v37 != 3 { // branch-flip
// label_105073f98:
        v55 = _in_progresstoolCallId_;
        v50 = 0xb as *mut [u8; 16];
      }
      else {
        v55 = _cancelledin_progresstoolCallId_;
        v50 = 0x9 as *mut [u8; 16];
      }
    }
    else {
      v55 = _failedunknownreadyretiredcomment_seta_comment_member_contributes_its_order_keyassertion_failed__k____self_len__called__Result::unwrap____on_an__Err__valueassertion_failed__self_is_char_boundary_new_len__;
      v50 = 0x6 as *mut [u8; 16];
    }
  }
  else if v37 != 0 { // branch-flip
    v55 = _completedcancelledin_progresstoolCallId_;
    v50 = 0x9 as *mut [u8; 16];
  }
  else {
    if *a4 != 0 {
      /* kuna: unstructured goto to label_105073f98 */ panic!("kuna: unstructured goto to label_105073f98");
    }
    v55 = _pendingcompletedcancelledin_progresstoolCallId_;
    v50 = 0x7 as *mut [u8; 16];
  }
  v36 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
    v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v84 = SUB168(v2._0_16_,8);
    v83 = SUB168(v2._0_16_,0);
    v36[1] = v84;
    *(&mut v36[2] as *mut u8) = 1;
  }
  else {
    v83 = *v36;
    v84 = v36[1];
  }
  *v36 = v83 + 1;
  v3._0_16_ = dat_1098a9790;
  v2._0_16_ = dat_1098a9780;
  v12 = 0;
  v78 = 0x8 as *mut [u8; 16];
  v62._0_16_ = dat_1098a9790;
  v63._0_16_ = dat_1098a9780;
  v81 = SUB168(dat_1098a9780,8);
  v39 = v81;
  v80 = SUB168(dat_1098a9780,0);
  v48 = v80;
  v82._0_16_ = dat_1098a9790;
  v79 = core::ptr::null_mut__;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut i64;
  if v31 != core::ptr::null_mut__ { // branch-flip
    *(&mut v31[1] as *mut u16) = 0x6449;
    *v31 = s_1090e8a8f._36_8_;
    v14 = 10;
    v21 = v31;
    v106 = 0xa as *mut [u8; 16];
    v57 = a4[0xa1] as *mut [u8; 16];
    if 0 <= (v57 as i64) {
      /* kuna: unstructured goto to label_105074080 */ panic!("kuna: unstructured goto to label_105074080");
    }
    v24 = core::ptr::null_mut__;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,v57);
      v54 = v25;
// label_105074080:
      v25 = a0;
      if v57 == core::ptr::null_mut__ {
        v118._0_8_ = 0x1 as *mut ();
        /* kuna: unstructured goto to label_1050740c8 */ panic!("kuna: unstructured goto to label_1050740c8");
      }
      a0 = a4[0xa0] as *mut [u8; 16];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = 0x1 as *mut [u8; 16];
      v118._0_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut ();
      if !(v118._0_8_ == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v118._0_8_,&mut a0[1],v57 as u64);
    v54 = &mut v10;
    v24 = &mut v11 as *mut [u8; 16];
// label_1050740c8:
    v10._8_8_ = v57 as u64;
    v10._0_8_ = 0x8000000000000003;
    v118._8_8_ = v57 as u64;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v14);
    v15._0_16_ = v24[6];
    v112 = v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
    v15._0_16_ = *(&mut v54[7][8] as *mut [u8; 16]);
    v112 = *(&mut v54[8][8] as *mut u64) as *mut [u8; 16];
    v113 = *(v54[9] as *mut u64);
    v8._0_16_ = *(&mut v54[9][8] as *mut [u8; 16]);
    v114._0_16_ = *(&mut v54[10][8] as *mut [u8; 16]);
    v115 = v136;
    if *(*(&mut v54[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut i64;
    if v31 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
    }
    *(v31 as *mut u32) = 0x656d616e;
    v14 = 4;
    v21 = v31;
    v106 = 0x4 as *mut [u8; 16];
    v56 = a4[7];
    v38 = v54;
    if 0 <= (v56 as i64) {
      /* kuna: unstructured goto to label_10507418c */ panic!("kuna: unstructured goto to label_10507418c");
    }
    v25 = core::ptr::null_mut__;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v25,v56);
      v38 = v54;
// label_10507418c:
      v54 = v25;
      if v56 == 0 {
        v26 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_1050741d4 */ panic!("kuna: unstructured goto to label_1050741d4");
      }
      v24 = a4[6] as *mut [u8; 16];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = 0x1 as *mut [u8; 16];
      v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v56,1) as *mut ();
      if !(v26 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v26,v24,v56);
    v38 = &mut v10;
    v24 = &mut v11 as *mut [u8; 16];
// label_1050741d4:
    v10._8_8_ = v56;
    v10._0_8_ = 0x8000000000000003;
    v118._8_8_ = v56;
    v118._0_8_ = v26;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v14);
    v15._0_16_ = v24[6];
    v112 = v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
    v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
    v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
    v113 = *(v38[9] as *mut u64);
    v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
    v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
    v115 = v136;
    if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut i64;
    if v31 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1050764fc */ panic!("kuna: unstructured goto to label_1050764fc");
    }
    ((v31 as i64 + 4) as *mut u8)[0] = b'u';
    ((v31 as i64 + 4) as *mut u8)[1] = b's';
    *(v31 as *mut u32) = 0x74617473;
    v14 = 6;
    v21 = v31;
    v106 = 0x6 as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v50,1) as *mut ();
    v57 = a2;
    if v26 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105076514 */ panic!("kuna: unstructured goto to label_105076514");
    }
    memcpy(v26,v55,v50 as u64);
    v10._8_8_ = v50 as u64;
    v10._0_8_ = 0x8000000000000003;
    v118._8_8_ = v50 as u64;
    v118._0_8_ = v26;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v14);
    v15._0_16_ = v24[6];
    v112 = v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
    v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
    v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
    v113 = *(v38[9] as *mut u64);
    v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
    v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
    v115 = v136;
    if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut i64;
    if v31 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105076508 */ panic!("kuna: unstructured goto to label_105076508");
    }
    *v31 = 0x7475706e49776172;
    v14 = 8;
    v21 = v31;
    v106 = 0x8 as *mut [u8; 16];
    v27 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCsiplOEWqr4uH_10serde_json5value5ValueE4readCsd3o7nXBhynO_6thread(&mut a4[0x94],a3) as *mut u64;
    v56 = *v27 ^ 0x8000000000000000;
    if 0 <= (*v27 as i64) {
      v56 = 5;
    }
    if 3 <= (v56 as i64) { // branch-flip
      if v56 != 3 { // branch-flip
        if v56 != 4 { // branch-flip
          *(&mut v38[8][8] as *mut [u8; 16]) = v2._0_16_;
          *(&mut v38[9][8] as *mut [u8; 16]) = v3._0_16_;
          v13 = core::ptr::null_mut__;
          v20 = 0x8 as *mut [u8; 16];
          v130 = core::ptr::null_mut__;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsd3o7nXBhynO_6thread(&mut v13,v27);
          v10._8_8_ = v20 as u64;
          v10._0_8_ = v13 as u64;
          v118._8_8_ = v131;
          v118._0_8_ = v130;
          v119 = v132;
          v120 = v133;
          v121 = v134;
          *(&mut v38[3][8] as *mut [u8; 16]) = *(&mut v27[7] as *mut [u8; 16]);
        }
        else {
          __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECsd3o7nXBhynO_6thread(v10 as u64 | 8,v27[2],v27[3]);
          v10._0_8_ = 0x8000000000000004;
        }
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10 as u64 | 8,&mut v27[1]);
        v10._0_8_ = 0x8000000000000003;
      }
    }
    else if v56 != 0 { // branch-flip
      if v56 != 1 { // branch-flip
        *(&mut (*v38)[8] as *mut [u8; 16]) = *(&mut v27[1] as *mut [u8; 16]);
        v10._0_8_ = 0x8000000000000002;
      }
      else {
        v10[8] = *(&mut v27[1] as *mut u8);
        v10._0_8_ = 0x8000000000000001;
      }
    }
    else {
      v10._0_8_ = 0x8000000000000000;
    }
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v14);
    v15._0_16_ = v24[6];
    v112 = v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
    v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
    v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
    v113 = *(v38[9] as *mut u64);
    v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
    v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
    v115 = v136;
    if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
    }
    v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(a2,&mut a4[0x34]);
    v25 = SUB168(v5._0_16_,8);
    v51 = v50;
    if SUB168(v5._0_16_,0) != 1 {
// label_1050746a4:
      v31 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEE4readCsd3o7nXBhynO_6thread(&mut a4[0x9c],a3) as *mut i64;
      v57 = a2;
      v61 = a5;
      v65 = a2;
      if *v31 == -1 {
        /* kuna: unstructured goto to label_105074728 */ panic!("kuna: unstructured goto to label_105074728");
      }
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,v31);
      v55 = v13 as *mut u8;
      if v13 == 0xffffffffffffffff as *mut [u8; 16] {
        /* kuna: unstructured goto to label_105074728 */ panic!("kuna: unstructured goto to label_105074728");
      }
      v60 = v20;
      v57 = v130;
      loop {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut i64;
        if v31 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10507652c */ panic!("kuna: unstructured goto to label_10507652c");
        }
        *(&mut v31[1] as *mut u8) = b't';
        *v31 = s_1090e8af5._7_8_;
        v14 = 9;
        v21 = v31;
        v106 = 0x9 as *mut [u8; 16];
        if 0 <= (v57 as i64) {
          if v57 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v51 = 0x1 as *mut [u8; 16];
            v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut u8;
            if v49 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10507471c */ panic!("kuna: unstructured goto to label_10507471c");
            }
            memcpy(v49,v60,v57 as u64);
          }
          else {
            v49 = 0x1 as *mut u8;
          }
          v10._8_8_ = v57 as u64;
          v10._0_8_ = 0x8000000000000003;
          v118._8_8_ = v57 as u64;
          v118._0_8_ = v49;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v14);
          v15._0_16_ = v24[6];
          v112 = v106;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
          if v29 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105076520 */ panic!("kuna: unstructured goto to label_105076520");
          }
          *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
          *v29 = 0x746e6f63;
          v18 = 7;
          v116 = v29;
          v117 = 7;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v50 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105076400 */ panic!("kuna: unstructured goto to label_105076400");
          }
          if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
            v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v103 = SUB168(v5._0_16_,8);
            v102 = SUB168(v5._0_16_,0);
            v36[1] = v103 as i64;
            *(&mut v36[2] as *mut u8) = 1;
          }
          else {
            v102 = *v36;
            v103 = v36[1] as *mut [u8; 16];
          }
          *v36 = v102 + 1;
          v11 = core::ptr::null_mut__;
          v98 = 0x8 as *mut [u8; 16];
          *(&mut v24[1][8] as *mut [u8; 16]) = v2._0_16_;
          *(&mut v24[2][8] as *mut [u8; 16]) = v3._0_16_;
          v99 = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut i64;
          if v31 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
          }
          *(v31 as *mut u32) = 0x65707974;
          v14 = 4;
          v21 = v31;
          v106 = 0x4 as *mut [u8; 16];
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
          if v29 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105076520 */ panic!("kuna: unstructured goto to label_105076520");
          }
          *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
          *v29 = 0x746e6f63;
          v10._0_16_ = dat_107dcecd0;
          v118._8_8_ = 7;
          v118._0_8_ = v29;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v102,v103,&mut v14);
          v15._0_16_ = v24[6];
          v112 = v106;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v11,v23,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
          if v29 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105076520 */ panic!("kuna: unstructured goto to label_105076520");
          }
          *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
          *v29 = 0x746e6f63;
          v17._8_8_ = v29 as u64;
          v17._0_8_ = 7;
          v85._0_8_ = 7;
          if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
            v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v111 = SUB168(v5._0_16_,8);
            v110 = SUB168(v5._0_16_,0);
            v36[1] = v111 as i64;
            *(&mut v36[2] as *mut u8) = 1;
          }
          else {
            v110 = *v36 as *mut [u8; 16];
            v111 = v36[1] as *mut [u8; 16];
          }
          *v36 = &mut (*v110)[1] as i64;
          v14 = 0;
          v21 = 0x8 as *mut i64;
          *(&mut v24[7][8] as *mut [u8; 16]) = v2._0_16_;
          *(&mut v24[8][8] as *mut [u8; 16]) = v3._0_16_;
          v106 = core::ptr::null_mut__;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
          if v29 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
          }
          *v29 = 0x65707974;
          v16._8_8_ = v29 as u64;
          v16._0_8_ = 4;
          v91 = 0x4 as *mut [u8; 16];
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
          if v29 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
          }
          *v29 = 0x74786574;
          v10._0_16_ = dat_107d98dc0;
          v118._8_8_ = 4;
          v118._0_8_ = v29;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v110,v111,v16);
          v15._0_16_ = v16._0_16_;
          v112 = v91;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v23,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
          if v29 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
          }
          *v29 = 0x74786574;
          v16._8_8_ = v29 as u64;
          v16._0_8_ = 4;
          v91 = 0x4 as *mut [u8; 16];
          if v57 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut ();
            if v26 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_105076544 */ panic!("kuna: unstructured goto to label_105076544");
            }
            memcpy(v26,v60,v57 as u64);
          }
          else {
            v26 = 0x1 as *mut ();
          }
          v10._0_8_ = 0x8000000000000003;
          v118._8_8_ = v57 as u64;
          v118._0_8_ = v26;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v110,v111,v16);
          v15._0_16_ = v16._0_16_;
          v112 = v91;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v23,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          v119 = *(v24[8] as *mut u64);
          v120 = *(&mut v24[8][8] as *mut u64);
          v121 = *(v24[9] as *mut u64);
          v122 = *(&mut v24[9][8] as *mut *mut [u8; 16]);
          v123 = v111;
          v10._0_16_ = v24[6];
          v118._0_16_ = v24[7];
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v102,v103,v17);
          v15._0_16_ = v17._0_16_;
          v112 = v85._0_8_ as *mut [u8; 16];
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v11,v23,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          v23 = *(&mut v24[2][8] as *mut u64);
          v58 = *(v24[3] as *mut u64);
          v59 = *(&mut v24[3][8] as *mut u64);
          *(v50[2] as *mut u64) = *(v24[2] as *mut u64);
          *(&mut v50[2][8] as *mut u64) = v23;
          *(v50[3] as *mut u64) = v58;
          *(&mut v50[3][8] as *mut u64) = v59;
          *(v50[4] as *mut *mut [u8; 16]) = v103;
          v23 = *(v24[1] as *mut u64);
          v58 = *(&mut v24[1][8] as *mut u64);
          *v50 = *v24;
          *(v50[1] as *mut u64) = v23;
          *(&mut v50[1][8] as *mut u64) = v58;
          v118._8_8_ = 1;
          v118._0_8_ = v50;
          v10._0_16_ = dat_107e08d20;
          v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v18);
          v15._0_16_ = v24[0xf];
          v112 = v117 as *mut [u8; 16];
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          break;
        }
        v51 = core::ptr::null_mut__;
// label_10507471c:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v51,v57);
// label_105074728:
        if v32 != 0 {
          /* kuna: unstructured goto to label_105074d04 */ panic!("kuna: unstructured goto to label_105074d04");
        }
        v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,&mut a4[0x54]);
        v51 = SUB168(v5._0_16_,8);
        if SUB168(v5._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_105074d04 */ panic!("kuna: unstructured goto to label_105074d04");
        }
        v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,&mut a4[100]);
        if SUB168(v5._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_105074d04 */ panic!("kuna: unstructured goto to label_105074d04");
        }
        if SUB168(v5._0_16_,8) <= v51 {
          /* kuna: unstructured goto to label_105074d04 */ panic!("kuna: unstructured goto to label_105074d04");
        }
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&mut v13,v57,v51,SUB168(v5._0_16_,8));
        __RNvNtCsd3o7nXBhynO_6thread14item_projector5clean(v10,&mut v13);
        v55 = v10._0_8_ as *mut u8;
        if v10._0_8_ as *mut [u8; 16] == 0xffffffffffffffff as *mut [u8; 16] {
          /* kuna: unstructured goto to label_105074d04 */ panic!("kuna: unstructured goto to label_105074d04");
        }
        v60 = v10._8_8_ as *mut [u8; 16];
        v57 = v118._0_8_;
        if !(v118._0_8_ != core::ptr::null_mut__) {
          break;
        }
      }
      v57 = a2;
      if v55 as *mut [u8; 16] != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v55,1);
      }
// label_105074d04:
      v49 = &mut v12 as *mut u8;
      if *((a1 + 0x17f0) as *mut i64) != 0 {
        v13 = a3;
        v20 = v57;
        v130 = a5;
        (**((*((a1 + 0x17f8) as *mut i64) + 0x18) as *mut *mut *const ()))(*((a1 + 0x17f0) as *mut i64) + (*((*((a1 + 0x17f8) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a4,&mut v13,&mut v12);
      }
      a4 = v79;
      v86 = v81;
      v87 = v82._0_8_;
      v88 = v82._8_8_;
      v89 = v83;
      v90 = v84;
      v85._8_8_ = v80;
      v85._0_8_ = v79 as u64;
      v17._8_8_ = v78 as u64;
      v17._0_8_ = v12;
      if (v32 != 0 || (v79 == core::ptr::null_mut__)) {
        /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
      }
      if v79 != 0x1 as *mut i64 {
        v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECsd3o7nXBhynO_6thread(v83,v84,_rawOutputuser_messageagent_messageagent_thoughttool_callexitedbackgroundedshellcompactionmodel_changedexternal_editschange_guide_rejectedworktrees_updated_,9);
        v32 = 0;
        v51 = v17._8_8_ as *mut [u8; 16];
        v46 = (v43 >> 0x39) as u8;
        v43 &= v86;
        v23 = *((v85._8_8_ + v43) as *mut u64);
        v56 = CONCAT17(-(((v23 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v23 as u64) >> 8) as u8 == v46),-(v23 as u8 == v46)))))))) & 0x8080808080808080;
        loop {
          while v56 == 0 {
            if NEON_umaxv(CONCAT17(-(((v23 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v23 as u64) >> 8) as u8 == 0xff),-(v23 as u8 == 0xff)))))))),1) & 1 != 0 {
              /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
            }
            v32 += 8;
            v43 = v43 + v32 & v86;
            v23 = *((v85._8_8_ + v43) as *mut u64);
            v56 = CONCAT17(-(((v23 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v23 as u64) >> 8) as u8 == v46),-(v23 as u8 == v46)))))))) & 0x8080808080808080;
          }
          v1 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v31 = *((v85._8_8_ + (v43 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v86) * -8 + -8) as *mut *mut i64);
          v22 = v31 == a4;
          v66 = core::ptr::null_mut__;
          if a4 <= v31 {
            /* kuna: unstructured goto to label_105076578 */ panic!("kuna: unstructured goto to label_105076578");
          }
          if (*((v17._8_8_ + v31 as i64 * 0x68 + 0x10) as *mut i64) == 9 && (v47 = *((v17._8_8_ + v31 as i64 * 0x68 + 8) as *mut *mut i64), *v47 == 0x757074754f776172 && *(&mut v47[1] as *mut u8) == b't')) {
            break;
          }
          v56 = v56 - 1 & v56;
        }
        v24 = (v17._8_8_ + v31 as i64 * 0x68) as *mut [u8; 16];
        if *(&mut v24[1][8] as *mut i64) == -0x7ffffffffffffffd {
          a3 = &mut v24[2];
          if a4 == 0x1 as *mut i64 {
            /* kuna: unstructured goto to label_105074f74 */ panic!("kuna: unstructured goto to label_105074f74");
          }
          v49 = _contentrawOutputuser_messageagent_messageagent_thoughttool_callexitedbackgroundedshellcompactionmodel_changedexternal_editschange_guide_rejectedworktrees_updated_;
          v5._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECsd3o7nXBhynO_6thread(v17,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECsd3o7nXBhynO_6thread(v89,v90,_contentrawOutputuser_messageagent_messageagent_thoughttool_callexitedbackgroundedshellcompactionmodel_changedexternal_editschange_guide_rejectedworktrees_updated_,7),_contentrawOutputuser_messageagent_messageagent_thoughttool_callexitedbackgroundedshellcompactionmodel_changedexternal_editschange_guide_rejectedworktrees_updated_,7);
          v31 = SUB168(v5._0_16_,8);
          if SUB168(v5._0_16_,0) & 1 == 0 {
            /* kuna: unstructured goto to label_105075eb4 */ panic!("kuna: unstructured goto to label_105075eb4");
          }
          if v31 < a4 {
            /* kuna: unstructured goto to label_105075ec8 */ panic!("kuna: unstructured goto to label_105075ec8");
          }
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v31,a4,s_1098a9738);
          v56 = v42;
          v43 = v44;
          /* kuna: unstructured goto to label_105074f4c */ panic!("kuna: unstructured goto to label_105074f4c");
        }
        /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
      }
      if *(v78[1] as *mut i64) != 9 {
        /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
      }
      v56 = 0x7261774f75747075;
      v43 = **(&mut (*v78)[8] as *mut *mut u64);
      v43 = (v43 & 0xff00ff00ff00ff00) >> 8 | (v43 & 0xff00ff00ff00ff) << 8;
      v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
      v43 = v43 >> 0x20 | v43 << 0x20;
      v51 = v78;
      if v43 != 0x7261774f75747075 { // branch-flip
// label_105074f4c:
        v35 = 1;
        if v56 < v43 {
          v35 = -1;
        }
        v24 = v51;
        if v35 != 0 {
          /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
        }
      }
      else {
        v24 = v78;
        if *(&mut (*(&mut (*v78)[8] as *mut *mut u64))[1] as *mut u8) != b't' {
          /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
        }
      }
      if *(&mut v24[1][8] as *mut i64) != -0x7ffffffffffffffd {
        /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
      }
      a3 = &mut v24[2];
      v51 = v24;
// label_105074f74:
      if *(v51[1] as *mut i64) != 7 { // branch-flip
// label_105075eb4:
        a4 = core::ptr::null_mut__;
      }
      else {
        v34 = 0x636f6e74;
        v41 = **(&mut (*v51)[8] as *mut *mut u32);
        v41 = (v41 & 0xff00ff00) >> 8 | (v41 & 0xff00ff) << 8;
        v41 = v41 >> 0x10 | v41 << 0x10;
        if v41 != 0x636f6e74 { // branch-flip
// label_105075ea4:
          v35 = 1;
          if v34 < v41 {
            v35 = -1;
          }
        }
        else {
          v34 = 0x74656e74;
          v41 = *((*(&mut (*v51)[8] as *mut *mut u32) as i64 + 3) as *mut u32);
          v41 = (v41 & 0xff00ff00) >> 8 | (v41 & 0xff00ff) << 8;
          v41 = v41 >> 0x10 | v41 << 0x10;
          if v41 != 0x74656e74 {
            /* kuna: unstructured goto to label_105075ea4 */ panic!("kuna: unstructured goto to label_105075ea4");
          }
          v35 = 0;
        }
        if v35 != 0 {
          /* kuna: unstructured goto to label_105075eb4 */ panic!("kuna: unstructured goto to label_105075eb4");
        }
        v31 = core::ptr::null_mut__;
// label_105075ec8:
        a4 = (v51 as i64 + v31 as i64 * 0x68 + 0x18) as *mut i64;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
      if v25 == core::ptr::null_mut__ {
// label_105076400:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
        v32 = v33;
        a0 = v54;
// label_10507640c:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsd3o7nXBhynO_6thread(v55,v32,3,8,0x20);
        v32 = *(*((v55 as i64 + 0x10) as *mut [u8; 16]) as *mut i64);
        v54 = v38;
// label_105073e40:
        v25 = (*(&mut (*(v55 as *mut [u8; 16]))[8] as *mut i64) + v32 * 0x20) as *mut [u8; 16];
        *(v25[2] as *mut u64) = v71;
        *(&mut v25[2][8] as *mut u64) = v72;
        *(v25[3] as *mut u64) = v73;
        *(&mut v25[3][8] as *mut u64) = v74;
        *(v25[4] as *mut u64) = v75._0_8_;
        *(&mut v25[4][8] as *mut u64) = v75._8_8_;
        *(v25[5] as *mut u64) = v76;
        *(&mut v25[5][8] as *mut u64) = v77;
        v2._8_8_ = v68;
        v2._0_8_ = v67;
        v3._8_8_ = v70;
        v3._0_8_ = v69;
        *v25 = v2._0_16_;
        v25[1] = v3._0_16_;
        *(*((v55 as i64 + 0x10) as *mut [u8; 16]) as *mut i64) = v32 + 3;
        v2._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,&mut a4[0x34]);
        if SUB168(v2._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_105074fd0 */ panic!("kuna: unstructured goto to label_105074fd0");
        }
        v3._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v57,&mut a4[0x44]);
        v55 = core::ptr::null_mut__;
        v66 = 0x1 as *mut ();
        if SUB168(v3._0_16_,0) != 1 { // branch-flip
          v25 = core::ptr::null_mut__;
          v49 = &mut v12 as *mut u8;
        }
        else {
          v49 = &mut v12 as *mut u8;
          v25 = core::ptr::null_mut__;
          if SUB168(v2._0_16_,8) < SUB168(v3._0_16_,8) {
            __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&mut v13,v57,SUB168(v2._0_16_,8),SUB168(v3._0_16_,8));
            __RNvNtCsd3o7nXBhynO_6thread14item_projector5clean(v10,&mut v13);
            if v10._0_8_ as *mut [u8; 16] != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
              v25 = v10._0_8_ as *mut [u8; 16];
              if v118._0_8_ != core::ptr::null_mut__ {
                v66 = v10._8_8_ as *mut ();
                v55 = v118._0_8_;
                if (((v118._0_8_ <= (0xa as *mut [u8; 16]) || (*(&mut ((v10._8_8_ + v118._0_8_ as i64) as *mut u8)[-0xb] as *mut i64) != 0x696146209480e220 || *(&mut ((v10._8_8_ + v118._0_8_ as i64) as *mut u8)[-8] as *mut i64) != 0x64656c6961462094)) || (v55 = &mut (*((v118._0_8_ as i64 + -0x10) as *mut [u8; 16]))[5], v55 as *mut [u8; 16] == core::ptr::null_mut__)) || (0xc0 <= *((v10._8_8_ + v55 as i64) as *mut u8))) {
                  /* kuna: unstructured goto to label_105074fdc */ panic!("kuna: unstructured goto to label_105074fdc");
                }
                /* kuna: unstructured goto to label_1050764cc */ panic!("kuna: unstructured goto to label_1050764cc");
              }
              if v10._0_8_ as *mut [u8; 16] != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10._8_8_,v10._0_8_,1);
                v25 = core::ptr::null_mut__; // crossjump-dupe
              }
            }
            else {
// label_105074fd0:
              v25 = core::ptr::null_mut__;
            }
            v55 = core::ptr::null_mut__;
            v66 = 0x1 as *mut ();
          }
        }
// label_105074fdc:
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot20resolve_anchor_range(v10,v57,&mut a4[0x54]);
        if v10._0_8_ != 1 { // branch-flip
          v19 = 0;
          v104 = 0x1 as *mut u32;
          v105 = core::ptr::null_mut__;
        }
        else {
          __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&mut v13,v57,v10._8_8_,v118._0_8_);
          __RNvNtCsd3o7nXBhynO_6thread14item_projector5clean(&mut v19,&mut v13);
        }
        v36 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtCsd3o7nXBhynO_6thread14ToolCallStatusE4readBR_(&mut a4[0x98],a3) as *mut i64;
        v62._0_8_ = v25 as u64;
        v50 = v51;
        if *v36 != 3 {
          v28 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtNtCsd3o7nXBhynO_6thread8external9tool_call22ExternalToolCallStatusE4readBV_(&mut v51[5],a3) as *mut u64;
          v38 = *v28 as *mut [u8; 16];
          v22 = v38 == 0x5 as *mut [u8; 16];
          if v38 <= (0x4 as *mut [u8; 16]) {
            v52 = *((v38 as i64 * 8 + 0x1090e9088) as *mut *mut [u8; 16]);
            v24 = *((v38 as i64 * 8 + 0x1098a9e30) as *mut *mut [u8; 16]);
            v13 = v38;
            /* kuna: unstructured goto to label_1050750b4 */ panic!("kuna: unstructured goto to label_1050750b4");
          }
          v22 = v38 == 0x6 as *mut [u8; 16];
          if v22 as bool {
            (**(v28[1] as *mut *mut *const ()))(&mut v20,&mut v28[4],v28[2],v28[3]);
            v13 = 0x6 as *mut [u8; 16];
            v24 = 0x1090e8aa8 as *mut [u8; 16];
            v52 = 0xb as *mut [u8; 16];
            /* kuna: unstructured goto to label_1050750b4 */ panic!("kuna: unstructured goto to label_1050750b4");
          }
          v32 = *(v28[1] as *mut i64);
          *(v28[1] as *mut i64) = v32 + 1;
          if 0 <= v32 {
            v30 = v28[1] as *mut [u8; 16];
            v52 = v28[2] as *mut [u8; 16];
            v13 = 0x5 as *mut [u8; 16];
            v20 = v30;
            v130 = v52;
            if 0 <= (v52 as i64) {
              /* kuna: unstructured goto to label_105076588 */ panic!("kuna: unstructured goto to label_105076588");
            }
            v48 = 0;
            v38 = v54;
// label_1050756c4:
            v54 = a0;
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v48,v25);
// label_1050756d0:
            v50 = v51;
            if !(v22 as bool) {
              /* kuna: unstructured goto to label_105075e88 */ panic!("kuna: unstructured goto to label_105075e88");
            }
            v32 = *v21;
            *v21 = v32 + -1;
            LORelease();
            v22 = v32 == 1;
            if v22 as bool {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v21);
            }
// label_105075458:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut i64;
            a2 = v57;
            if v36 != core::ptr::null_mut__ {
              ((v36 as i64 + 4) as *mut u8)[0] = b'u';
              ((v36 as i64 + 4) as *mut u8)[1] = b's';
              *(v36 as *mut u32) = 0x74617473;
              v14 = 6;
              v21 = v36;
              v106 = 0x6 as *mut [u8; 16];
              if v25 != core::ptr::null_mut__ { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v25,1) as *mut ();
                v30 = a3;
                if v26 == core::ptr::null_mut__ {
                  loop {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v25);
// label_10507656c:
                    v31 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a4) as *mut i64;
                    a3 = v30;
                    v51 = v50;
// label_105076578:
                    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v31,a4,0x1098b4678);
                    v30 = v40;
                    v52 = v45;
                    a0 = v54;
// label_105076588:
                    v50 = v51; // branch-flip
                    if v52 != core::ptr::null_mut__ {
                      v24 = &mut v30[1];
                      v54 = &mut v10;
// label_1050750b4:
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v48 = 1;
                      v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1) as *mut [u8; 16];
                      v51 = v50;
                      v25 = v52;
                      v38 = v54;
                      if v30 == core::ptr::null_mut__ {
                        /* kuna: unstructured goto to label_1050756c4 */ panic!("kuna: unstructured goto to label_1050756c4");
                      }
                      v65 = v30;
                      memcpy(v30,v24,v52 as u64);
                      v49 = &mut v12 as *mut u8;
                      if (0x5 as *mut [u8; 16]) <= v13 {
                        if v13 == 0x5 as *mut [u8; 16] {
                          v32 = *(*v20 as *mut i64);
                          *(*v20 as *mut i64) = v32 + -1;
                          LORelease();
                          /* kuna: unstructured goto to label_1050765cc */ panic!("kuna: unstructured goto to label_1050765cc");
                        }
                        (**(v20[2] as *mut *mut *const ()))(v132,v130,v131);
                      }
                    }
                    else {
                      v65 = 0x1 as *mut [u8; 16];
                      v54 = &mut v10;
                      v32 = *(*v20 as *mut i64);
                      *(*v20 as *mut i64) = v32 + -1;
                      LORelease();
// label_1050765cc:
                      v49 = &mut v12 as *mut u8;
                      if v32 == 1 {
                        v49 = &mut v12 as *mut u8;
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v20);
                      }
                    }
// label_1050750ec:
                    v24 = (*dat_1099fcff8)() as *mut [u8; 16];
                    if v24[1][0] != 0x1 { // branch-flip
                      v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
                      v97 = SUB168(v2._0_16_,8);
                      v96 = SUB168(v2._0_16_,0);
                      *(&mut (*v24)[8] as *mut u64) = v97;
                      v24[1][0] = 0x1;
                    }
                    else {
                      v96 = *(*v24 as *mut i64);
                      v97 = *(&mut (*v24)[8] as *mut u64);
                    }
                    *(*v24 as *mut i64) = v96 + 1;
                    v2._0_16_ = dat_1098a9790;
                    v16._0_16_ = ZEXT816(8) << 0x40;
                    v63._0_16_ = dat_1098a9790;
                    v64._0_16_ = dat_1098a9780;
                    *(&mut v49[0xb0] as *mut [u8; 16]) = dat_1098a9780;
                    *(&mut v49[0xc0] as *mut [u8; 16]) = v2._0_16_;
                    v91 = core::ptr::null_mut__;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut i64;
                    if v36 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_1050764e4 */ panic!("kuna: unstructured goto to label_1050764e4");
                    }
                    *(&mut v36[1] as *mut u16) = 0x6449;
                    *v36 = s_1090e8a8f._36_8_;
                    v14 = 10;
                    v21 = v36;
                    v106 = 0xa as *mut [u8; 16];
                    v57 = a4[0xa1] as *mut [u8; 16];
                    v38 = v54;
                    if 0 <= (v57 as i64) {
                      /* kuna: unstructured goto to label_105075190 */ panic!("kuna: unstructured goto to label_105075190");
                    }
                    v48 = 0;
                    loop {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v48,v57);
                      v38 = v54;
// label_105075190:
                      v54 = a0;
                      if v57 == core::ptr::null_mut__ {
                        v25 = 0x1 as *mut [u8; 16];
                        /* kuna: unstructured goto to label_1050751d8 */ panic!("kuna: unstructured goto to label_1050751d8");
                      }
                      a0 = a4[0xa0] as *mut [u8; 16];
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v48 = 1;
                      v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut [u8; 16];
                      if !(v25 == core::ptr::null_mut__) {
                        break;
                      }
                    }
                    memcpy(v25,&mut a0[1],v57 as u64);
                    v38 = &mut v10;
// label_1050751d8:
                    v10._8_8_ = v57 as u64;
                    v10._0_8_ = 0x8000000000000003;
                    v118._8_8_ = v57 as u64;
                    v118._0_8_ = v25;
                    v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v14);
                    v15._0_8_ = v14 as *mut [u8; 16];
                    v15._8_8_ = v21 as *mut [u8; 16];
                    v112 = v106;
                    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
                    v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
                    v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
                    v113 = *(v38[9] as *mut u64);
                    v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
                    v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
                    v115 = v136;
                    v22 = *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) == -1;
                    if !(v22 as bool) {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
                    }
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut i64;
                    if v36 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_105076538 */ panic!("kuna: unstructured goto to label_105076538");
                    }
                    *((v36 as i64 + 4) as *mut u8) = b'e';
                    *(v36 as *mut u32) = 0x6c746974;
                    v14 = 5;
                    v21 = v36;
                    v106 = 0x5 as *mut [u8; 16];
                    v61 = v52;
                    if v55 as *mut [u8; 16] == core::ptr::null_mut__ {
                      v26 = 0x1 as *mut ();
                      /* kuna: unstructured goto to label_1050752c0 */ panic!("kuna: unstructured goto to label_1050752c0");
                    }
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v55,1) as *mut ();
                    if v26 != core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_1050752a8 */ panic!("kuna: unstructured goto to label_1050752a8");
                    }
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v55);
                    v30 = a3;
                  }
                }
                memcpy(v26,v65,v25 as u64);
              }
              else {
                v26 = 0x1 as *mut ();
              }
              v10._8_8_ = v25 as u64;
              v10._0_8_ = 0x8000000000000003;
              v118._8_8_ = v25 as u64;
              v118._0_8_ = v26;
              v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v14);
              v15._0_8_ = v14 as *mut [u8; 16];
              v15._8_8_ = v21 as *mut [u8; 16];
              v112 = v106;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
              v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
              v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
              v113 = *(v38[9] as *mut u64);
              v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
              v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
              v115 = v136;
              if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut i64;
              if v36 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105076508 */ panic!("kuna: unstructured goto to label_105076508");
              }
              *v36 = 0x7475706e49776172;
              v14 = 8;
              v21 = v36;
              v106 = 0x8 as *mut [u8; 16];
              v27 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCsiplOEWqr4uH_10serde_json5value5ValueE4readCsd3o7nXBhynO_6thread(&mut a4[0x94],a3) as *mut u64;
              v39 = *v27 ^ 0x8000000000000000;
              if 0 <= (*v27 as i64) {
                v39 = 5;
              }
              if 3 <= (v39 as i64) { // branch-flip
                if v39 != 3 { // branch-flip
                  if v39 != 4 { // branch-flip
                    *(&mut v38[8][8] as *mut [u8; 16]) = v64._0_16_;
                    *(&mut v38[9][8] as *mut [u8; 16]) = v63._0_16_;
                    v13 = core::ptr::null_mut__;
                    v20 = 0x8 as *mut [u8; 16];
                    v130 = core::ptr::null_mut__;
                    __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCsd3o7nXBhynO_6thread(&mut v13,v27);
                    v10._8_8_ = v20 as u64;
                    v10._0_8_ = v13 as u64;
                    v118._8_8_ = v131;
                    v118._0_8_ = v130;
                    v119 = v132;
                    v120 = v133;
                    v121 = v134;
                    *(&mut v38[3][8] as *mut [u8; 16]) = *(&mut v27[7] as *mut [u8; 16]);
                  }
                  else {
                    __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECsd3o7nXBhynO_6thread(v10 as u64 | 8,v27[2],v27[3]);
                    v10._0_8_ = 0x8000000000000004;
                  }
                }
                else {
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10 as u64 | 8,&mut v27[1]);
                  v10._0_8_ = 0x8000000000000003;
                }
              }
              else if v39 != 0 { // branch-flip
                if v39 != 1 { // branch-flip
                  *(&mut (*v38)[8] as *mut [u8; 16]) = *(&mut v27[1] as *mut [u8; 16]);
                  v10._0_8_ = 0x8000000000000002;
                }
                else {
                  v10[8] = *(&mut v27[1] as *mut u8);
                  v10._0_8_ = 0x8000000000000001;
                }
              }
              else {
                v10._0_8_ = 0x8000000000000000;
              }
              v49 = &mut v12 as *mut u8;
              v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v14);
              v15._0_8_ = v14 as *mut [u8; 16];
              v15._8_8_ = v21 as *mut [u8; 16];
              v112 = v106;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
              v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
              v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
              v113 = *(v38[9] as *mut u64);
              v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
              v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
              v115 = v136;
              if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
              }
              v28 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCshxvaOLs88l5_5alloc4sync3ArceEEE4readCsd3o7nXBhynO_6thread(&mut v50[1],a3) as *mut u64;
              v36 = *v28 as *mut i64;
              if v36 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105075954 */ panic!("kuna: unstructured goto to label_105075954");
              }
              v32 = *v36;
              *v36 = v32 + 1;
              if v32 < 0 {
                (*(SoftwareBreakpoint(1,0x105076554) as *mut *const ()))(); // jump-as-call, return-dupe
                return;
              }
              v11 = *v28 as *mut [u8; 16];
              v98 = v28[1] as *mut [u8; 16];
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut i64;
              if v36 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
              }
              a3 = v98;
              *(v36 as *mut u32) = 0x656d616e;
              v14 = 4;
              v21 = v36;
              v106 = 0x4 as *mut [u8; 16];
              v51 = v50;
              if 0 <= (v98 as i64) {
                /* kuna: unstructured goto to label_105075864 */ panic!("kuna: unstructured goto to label_105075864");
              }
              v49 = core::ptr::null_mut__;
              /* kuna: unstructured goto to label_105075858 */ panic!("kuna: unstructured goto to label_105075858");
            }
            /* kuna: unstructured goto to label_1050764fc */ panic!("kuna: unstructured goto to label_1050764fc");
          }
          (*(SoftwareBreakpoint(1,0x105076554) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1) as *mut [u8; 16];
        if v65 != core::ptr::null_mut__ {
          (*v65)[8] = b'd';
          *(*v65 as *mut u64) = s_1090e8a8f._16_8_;
          v52 = 0x9 as *mut [u8; 16];
          /* kuna: unstructured goto to label_1050750ec */ panic!("kuna: unstructured goto to label_1050750ec");
        }
        /* kuna: unstructured goto to label_10507652c */ panic!("kuna: unstructured goto to label_10507652c");
      }
      if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
        v5._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v103 = SUB168(v5._0_16_,8);
        v102 = SUB168(v5._0_16_,0);
        v36[1] = v103 as i64;
        *(&mut v36[2] as *mut u8) = 1;
      }
      else {
        v102 = *v36;
        v103 = v36[1] as *mut [u8; 16];
      }
      *v36 = v102 + 1;
      v11 = core::ptr::null_mut__;
      v98 = 0x8 as *mut [u8; 16];
      v100._0_16_ = v2._0_16_;
      v50 = &mut v11 as *mut [u8; 16];
      v101._0_16_ = v3._0_16_;
      v99 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut i64;
      if v31 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
      }
      *(v31 as *mut u32) = 0x65707974;
      v14 = 4;
      v21 = v31;
      v106 = 0x4 as *mut [u8; 16];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
      if v29 != core::ptr::null_mut__ {
        *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
        *v29 = 0x746e6f63;
        v10._0_16_ = dat_107dcecd0;
        v118._8_8_ = 7;
        v118._0_8_ = v29;
        v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v102,v103,&mut v14);
        v15._0_8_ = v14 as *mut [u8; 16];
        v15._8_8_ = v21 as *mut [u8; 16];
        v112 = v106;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v11,v23,v15,v10);
        v15._8_8_ = v130;
        v15._0_8_ = v20;
        v112 = v131 as *mut [u8; 16];
        v113 = v132;
        v8._8_8_ = v134;
        v8._0_8_ = v133;
        v114._0_16_ = v135._0_16_;
        v115 = v136;
        if v20 != 0xffffffffffffffff as *mut [u8; 16] {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
        if v29 != core::ptr::null_mut__ {
          *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
          *v29 = 0x746e6f63;
          v19 = 7;
          v104 = v29;
          v105 = 0x7 as *mut i64;
          if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
            v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v51 = SUB168(v2._0_16_,8);
            v50 = SUB168(v2._0_16_,0);
            v36[1] = v51 as i64;
            *(&mut v36[2] as *mut u8) = 1;
          }
          else {
            v50 = *v36 as *mut [u8; 16];
            v51 = v36[1] as *mut [u8; 16];
          }
          *v36 = &mut (*v50)[1] as i64;
          v14 = 0;
          v21 = 0x8 as *mut i64;
          v109._0_16_ = v3._0_16_;
          v106 = core::ptr::null_mut__;
          v107 = v48;
          v108 = v39;
          v110 = v50;
          v111 = v51;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
          if v29 != core::ptr::null_mut__ {
            *v29 = 0x65707974;
            v18 = 4;
            v116 = v29;
            v117 = 4;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
            if v29 != core::ptr::null_mut__ {
              *v29 = 0x74786574;
              v10._0_16_ = dat_107d98dc0;
              v118._8_8_ = 4;
              v118._0_8_ = v29;
              v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v50,v51,&mut v18);
              v15._0_8_ = v18 as *mut [u8; 16];
              v15._8_8_ = v116 as *mut [u8; 16];
              v112 = v117 as *mut [u8; 16];
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v48,v15,v10);
              v15._8_8_ = v130;
              v15._0_8_ = v20;
              v112 = v131 as *mut [u8; 16];
              v113 = v132;
              v8._8_8_ = v134;
              v8._0_8_ = v133;
              v114._0_16_ = v135._0_16_;
              v115 = v136;
              if v20 != 0xffffffffffffffff as *mut [u8; 16] {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
              if v29 != core::ptr::null_mut__ {
                *v29 = 0x74786574;
                v18 = 4;
                v116 = v29;
                v117 = 4;
                v39 = *(v24[3] as *mut u64);
                if 0 <= (v39 as i64) {
                  /* kuna: unstructured goto to label_105076198 */ panic!("kuna: unstructured goto to label_105076198");
                }
                v48 = 0;
                loop {
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v48,v39);
// label_105076198:
                  if v39 == 0 {
                    v26 = 0x1 as *mut ();
                    /* kuna: unstructured goto to label_1050761d0 */ panic!("kuna: unstructured goto to label_1050761d0");
                  }
                  v53 = *(&mut v24[2][8] as *mut *mut ());
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v48 = 1;
                  v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,1) as *mut ();
                  if !(v26 == core::ptr::null_mut__) {
                    break;
                  }
                }
                memcpy(v26,v53,v39);
// label_1050761d0:
                v10._8_8_ = v39;
                v10._0_8_ = 0x8000000000000003;
                v118._8_8_ = v39;
                v118._0_8_ = v26;
                v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v110,v111,&mut v18);
                v15._0_8_ = v18 as *mut [u8; 16];
                v15._8_8_ = v116 as *mut [u8; 16];
                v112 = v117 as *mut [u8; 16];
                __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v48,v15,v10);
                v15._8_8_ = v130;
                v15._0_8_ = v20;
                v112 = v131 as *mut [u8; 16];
                v113 = v132;
                v114._0_16_ = v135._0_16_;
                v115 = v136;
                if v20 != 0xffffffffffffffff as *mut [u8; 16] {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
                }
                v119 = v108;
                v120 = v109._0_8_;
                v121 = v109._8_8_;
                v122 = v110;
                v123 = v111;
                v10._8_8_ = v21 as u64;
                v10._0_8_ = v14;
                v118._8_8_ = v107;
                v118._0_8_ = v106;
                v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v102,v103,&mut v19);
                v15._0_8_ = v19 as *mut [u8; 16];
                v15._8_8_ = v104 as *mut [u8; 16];
                v112 = v105 as *mut [u8; 16];
                __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v11,v48,v15,v10);
                v15._8_8_ = v130;
                v15._0_8_ = v20;
                v112 = v131 as *mut [u8; 16];
                v113 = v132;
                v114._0_16_ = v135._0_16_;
                v115 = v136;
                if v20 != 0xffffffffffffffff as *mut [u8; 16] {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
                }
                *(v25[2] as *mut u64) = v100._8_8_;
                *(&mut v25[2][8] as *mut u64) = v101._0_8_;
                *(v25[3] as *mut u64) = v101._8_8_;
                *(&mut v25[3][8] as *mut i64) = v102;
                *(v25[4] as *mut *mut [u8; 16]) = v103;
                v6._8_8_ = v98 as u64;
                v6._0_8_ = v11 as u64;
                *v25 = v6._0_16_;
                *(v25[1] as *mut u64) = v99;
                *(&mut v25[1][8] as *mut u64) = v100._0_8_;
                v91 = v25;
                v92 = 1;
                v16._0_16_ = dat_107e08d20;
                if a4 != core::ptr::null_mut__ {
                  if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a4,v16) & 1 != 0 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v16);
                    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,a3);
                    v128 = ((v20 as u64) >> 8) as [u8; 7];
                    v127 = SUB81(v20,0);
                    v126 = ((v13 as u64) >> 8) as [u8; 7];
                    v125 = SUB81(v13,0);
                    v129 = v130;
                    if (*a6 == 0x1 && (*(&mut a6[8] as *mut i64) != 0)) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a6[0x10] as *mut u64),*(&mut a6[8] as *mut i64),1);
                    }
                    *a6 = 0x1;
                    *(&mut a6[1] as *mut u64) = CONCAT17(v125,v124);
                    *(&mut a6[9] as *mut u64) = CONCAT17(v127,v126);
                    v7._1_7_ = v128;
                    v7[0] = v127;
                    v7._8_8_ = v129 as u64;
                    *(&mut a6[0x10] as *mut [u8; 16]) = v7._0_16_;
                    __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeeECsd3o7nXBhynO_6thread(&mut v13,v17,_rawOutputuser_messageagent_messageagent_thoughttool_callexitedbackgroundedshellcompactionmodel_changedexternal_editschange_guide_rejectedworktrees_updated_,9);
                    if v13 != 0xffffffffffffffff as *mut [u8; 16] {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(&mut v13);
                    }
                    __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeeECsd3o7nXBhynO_6thread(&mut v13,v17,_contentrawOutputuser_messageagent_messageagent_thoughttool_callexitedbackgroundedshellcompactionmodel_changedexternal_editschange_guide_rejectedworktrees_updated_,7);
                    if v13 != 0xffffffffffffffff as *mut [u8; 16] {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(&mut v13);
                    }
                    /* kuna: unstructured goto to label_105074d68 */ panic!("kuna: unstructured goto to label_105074d68");
                  }
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v16);
// label_105074d68:
                *(v54[2] as *mut u64) = v86;
                *(&mut v54[2][8] as *mut u64) = v87;
                *(v54[3] as *mut u64) = v88;
                *(&mut v54[3][8] as *mut i64) = v89;
                *(v54[4] as *mut i64) = v90;
                *(*v54 as *mut u64) = v17._0_8_;
                *(&mut (*v54)[8] as *mut u64) = v17._8_8_;
                *(v54[1] as *mut u64) = v85._0_8_;
                *(&mut v54[1][8] as *mut u64) = v85._8_8_;
                return;
              }
            }
          }
          /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
        }
      }
      /* kuna: unstructured goto to label_105076520 */ panic!("kuna: unstructured goto to label_105076520");
    }
    v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(a2,&mut a4[0x44]);
    v51 = v25;
    if (SUB168(v5._0_16_,0) != 1 || (SUB168(v5._0_16_,8) <= v25)) {
      /* kuna: unstructured goto to label_1050746a4 */ panic!("kuna: unstructured goto to label_1050746a4");
    }
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&mut v13,a2,v25,SUB168(v5._0_16_,8));
    __RNvNtCsd3o7nXBhynO_6thread14item_projector5clean(v10,&mut v13);
    v51 = v10._0_8_ as *mut [u8; 16];
    if v10._0_8_ as *mut [u8; 16] == 0xffffffffffffffff as *mut [u8; 16] {
      /* kuna: unstructured goto to label_1050746a4 */ panic!("kuna: unstructured goto to label_1050746a4");
    }
    v55 = v10._8_8_ as *mut u8;
    if v118._0_8_ == core::ptr::null_mut__ {
// label_10507468c:
      if v51 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v51,1);
      }
      /* kuna: unstructured goto to label_1050746a4 */ panic!("kuna: unstructured goto to label_1050746a4");
    }
    v57 = v118._0_8_;
    if ((((0xb as *mut [u8; 16]) <= v118._0_8_ && (*(&mut (*((v118._0_8_ as i64 + -0x10) as *mut [u8; 16]))[&mut (v10._8_8_ as *mut u8)[5] as i64] as *mut i64) == 0x696146209480e220 && *(&mut (*((v118._0_8_ as i64 + -0x10) as *mut [u8; 16]))[&mut (v10._8_8_ as *mut u8)[8] as i64] as *mut i64) == 0x64656c6961462094)) && (v57 = &mut (*((v118._0_8_ as i64 + -0x10) as *mut [u8; 16]))[5] as *mut [u8; 16], v57 != core::ptr::null_mut__)) && (((*v57)[(v10._8_8_ as *mut u8) as i64] as u8) <= 0xbf)) {
// label_1050764cc:
      __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__self_is_char_boundary_new_len__,0x30,s_1098a9b00);
      v50 = v51;
      /* kuna: unstructured goto to label_1050764e4 */ panic!("kuna: unstructured goto to label_1050764e4");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut i64;
    if v31 != core::ptr::null_mut__ {
      *((v31 as i64 + 4) as *mut u8) = b'e';
      *(v31 as *mut u32) = 0x6c746974;
      v14 = 5;
      v21 = v31;
      v106 = 0x5 as *mut [u8; 16];
      if v57 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut ();
        if v26 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105076544 */ panic!("kuna: unstructured goto to label_105076544");
        }
        memcpy(v26,v55,v57 as u64);
      }
      else {
        v26 = 0x1 as *mut ();
      }
      v10._8_8_ = v57 as u64;
      v10._0_8_ = 0x8000000000000003;
      v118._8_8_ = v57 as u64;
      v118._0_8_ = v26;
      v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v83,v84,&mut v14);
      v15._0_16_ = v24[6];
      v112 = v106;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v12,v23,v15,v10);
      v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
      v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
      v113 = *(v38[9] as *mut u64);
      v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
      v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
      v115 = v136;
      if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
      }
      /* kuna: unstructured goto to label_10507468c */ panic!("kuna: unstructured goto to label_10507468c");
    }
  }
  else {
// label_1050764e4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
// label_1050764f0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
    a2 = v57;
// label_1050764fc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
// label_105076508:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
    v57 = a2;
// label_105076514:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v50);
// label_105076520:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7);
// label_10507652c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
  }
// label_105076538:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
// label_105076544:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v57);
  (*(SoftwareBreakpoint(1,0x105076554) as *mut *const ()))();
  return;
  loop {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v49 = 0x1 as *mut u8;
    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
    if v26 != core::ptr::null_mut__ {
      break;
    }
// label_105075858:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v49,a3);
    v51 = v50;
// label_105075864:
    v50 = v11;
    if a3 == core::ptr::null_mut__ {
      v26 = 0x1 as *mut ();
      /* kuna: unstructured goto to label_1050758b4 */ panic!("kuna: unstructured goto to label_1050758b4");
    }
  }
  memcpy(v26,&mut v50[1],a3 as u64);
  v49 = &mut v12 as *mut u8;
  v51 = v50;
// label_1050758b4:
  v10._8_8_ = a3 as u64;
  v10._0_8_ = 0x8000000000000003;
  v118._8_8_ = a3 as u64;
  v118._0_8_ = v26;
  v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v14);
  v15._0_8_ = v14 as *mut [u8; 16];
  v15._8_8_ = v21 as *mut [u8; 16];
  v112 = v106;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
  v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
  v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
  v113 = *(v38[9] as *mut u64);
  v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
  v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
  v115 = v136;
  if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
  }
  v32 = *(*v11 as *mut i64);
  *(*v11 as *mut i64) = v32 + -1;
  LORelease();
  v50 = v51;
  if v32 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v11);
  }
// label_105075954:
  a4 = v105;
  if v105 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105075df4 */ panic!("kuna: unstructured goto to label_105075df4");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
  if v29 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105076520 */ panic!("kuna: unstructured goto to label_105076520");
  }
  *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
  *v29 = 0x746e6f63;
  v18 = 7;
  v116 = v29;
  v117 = 7;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
  v51 = v50;
  if v30 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1050759ac */ panic!("kuna: unstructured goto to label_1050759ac");
  }
  /* kuna: unstructured goto to label_105076400 */ panic!("kuna: unstructured goto to label_105076400");
// label_1050759ac:
  if v24[1][0] != 0x1 { // branch-flip
    v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v57 = SUB168(v2._0_16_,8);
    v32 = SUB168(v2._0_16_,0);
    *(&mut (*v24)[8] as *mut *mut [u8; 16]) = v57;
    v24[1][0] = 0x1;
  }
  else {
    v32 = *(*v24 as *mut i64);
    v57 = *(&mut (*v24)[8] as *mut *mut [u8; 16]);
  }
  *(*v24 as *mut i64) = v32 + 1;
  v11 = core::ptr::null_mut__;
  v98 = 0x8 as *mut [u8; 16];
  *(&mut v49[0xf8] as *mut [u8; 16]) = v64._0_16_;
  v101._0_16_ = v63._0_16_;
  v99 = 0;
  v102 = v32;
  v103 = v57;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut i64;
  if v36 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
  }
  *(v36 as *mut u32) = 0x65707974;
  v14 = 4;
  v21 = v36;
  v106 = 0x4 as *mut [u8; 16];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
  if v29 != core::ptr::null_mut__ {
    *((v29 as i64 + 3) as *mut u32) = 0x746e6574;
    *v29 = 0x746e6f63;
    v10._0_16_ = dat_107dcecd0;
    v118._8_8_ = 7;
    v118._0_8_ = v29;
    v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v32,v57,&mut v14);
    v15._0_8_ = v14 as *mut [u8; 16];
    v15._8_8_ = v21 as *mut [u8; 16];
    v112 = v106;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v11,v48,v15,v10);
    v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
    v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
    v113 = *(v38[9] as *mut u64);
    v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
    v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
    v115 = v136;
    if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut [u8; 16];
    if v25 != core::ptr::null_mut__ {
      *((v25 as i64 + 3) as *mut u8) = b't';
      *((v25 as i64 + 4) as *mut u8) = b'e';
      *((v25 as i64 + 5) as *mut u8) = b'n';
      *((v25 as i64 + 6) as *mut u8) = b't';
      *((v25 as i64 + 0) as *mut u8) = b'c';
      *((v25 as i64 + 1) as *mut u8) = b'o';
      *((v25 as i64 + 2) as *mut u8) = b'n';
      *((v25 as i64 + 3) as *mut u8) = b't';
      v12 = 7;
      v78 = v25;
      v79 = 0x7 as *mut i64;
      if v24[1][0] != 0x1 { // branch-flip
        v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v57 = SUB168(v2._0_16_,8);
        v55 = SUB168(v2._0_16_,0);
        *(&mut (*v24)[8] as *mut *mut [u8; 16]) = v57;
        v24[1][0] = 0x1;
      }
      else {
        v55 = *(*v24 as *mut *mut u8);
        v57 = *(&mut (*v24)[8] as *mut *mut [u8; 16]);
      }
      *(*v24 as *mut *mut u8) = &mut (*(v55 as *mut [u8; 16]))[1];
      v14 = 0;
      v21 = 0x8 as *mut i64;
      v50 = &mut v11 as *mut [u8; 16];
      v108 = SUB168(v64._0_16_,8);
      v107 = SUB168(v64._0_16_,0);
      v109._0_16_ = v63._0_16_;
      v106 = core::ptr::null_mut__;
      v110 = v55 as *mut [u8; 16];
      v111 = v57;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
      if v29 != core::ptr::null_mut__ {
        *v29 = 0x65707974;
        v17._8_8_ = v29 as u64;
        v17._0_8_ = 4;
        v85._0_8_ = 4;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
        if v29 != core::ptr::null_mut__ {
          *v29 = 0x74786574;
          v10._0_16_ = dat_107d98dc0;
          v118._8_8_ = 4;
          v118._0_8_ = v29;
          v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v55,v57,v17);
          v15._0_16_ = v17._0_16_;
          v112 = v85._0_8_ as *mut [u8; 16];
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v48,v15,v10);
          v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
          v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
          v113 = *(v38[9] as *mut u64);
          v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
          v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
          v115 = v136;
          v22 = *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) == -1;
          if !(v22 as bool) {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
          if v29 != core::ptr::null_mut__ {
            v9 = v104;
            *v29 = 0x74786574;
            v17._8_8_ = v29 as u64;
            v17._0_8_ = 4;
            v85._0_8_ = 4;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1) as *mut ();
            if v26 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10507656c */ panic!("kuna: unstructured goto to label_10507656c");
            }
            memcpy(v26,v9,a4 as u64);
            v10._8_8_ = a4 as u64;
            v10._0_8_ = 0x8000000000000003;
            v118._8_8_ = a4 as u64;
            v118._0_8_ = v26;
            v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v110,v111,v17);
            v15._0_16_ = v17._0_16_;
            v112 = v85._0_8_ as *mut [u8; 16];
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v14,v48,v15,v10);
            v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
            v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
            v113 = *(v38[9] as *mut u64);
            v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
            v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
            v115 = v136;
            if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
            }
            v119 = v108;
            v120 = v109._0_8_;
            v121 = v109._8_8_;
            v122 = v110;
            v123 = v111;
            v10._8_8_ = v21 as u64;
            v10._0_8_ = v14;
            v118._8_8_ = v107;
            v118._0_8_ = v106;
            v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v102,v103,&mut v12);
            v15._0_8_ = v12 as *mut [u8; 16];
            v15._8_8_ = v78;
            v112 = v79 as *mut [u8; 16];
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,&mut v11,v48,v15,v10);
            v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
            v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
            v113 = *(v38[9] as *mut u64);
            v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
            v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
            v115 = v136;
            if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
            }
            *(v30[2] as *mut u64) = v100._8_8_;
            *(&mut v30[2][8] as *mut u64) = v101._0_8_;
            *(v30[3] as *mut u64) = v101._8_8_;
            *(&mut v30[3][8] as *mut i64) = v102;
            *(v30[4] as *mut *mut [u8; 16]) = v103;
            v5._8_8_ = v98 as u64;
            v5._0_8_ = v11 as u64;
            *v30 = v5._0_16_;
            *(v30[1] as *mut u64) = v99;
            *(&mut v30[1][8] as *mut u64) = v100._0_8_;
            v118._8_8_ = 1;
            v118._0_8_ = v30;
            v10._0_16_ = dat_107e08d20;
            v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v18);
            v15._0_8_ = v18 as *mut [u8; 16];
            v15._8_8_ = v116 as *mut [u8; 16];
            v112 = v117 as *mut [u8; 16];
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
            v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
            v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
            v113 = *(v38[9] as *mut u64);
            v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
            v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
            v115 = v136;
            v25 = v61;
            if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
            }
// label_105075df4:
            *(v54[2] as *mut u64) = v93;
            *(&mut v54[2][8] as *mut u64) = v94;
            *(v54[3] as *mut u64) = v95;
            *(&mut v54[3][8] as *mut i64) = v96;
            *(v54[4] as *mut u64) = v97;
            v4._8_8_ = v92;
            v4._0_8_ = v91 as u64;
            *v54 = v16._0_16_;
            v54[1] = v4._0_16_;
            if v25 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v25,1);
            }
            if v19 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v19,1);
            }
            if v62._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v62._0_8_,1);
              return;
            }
            return;
          }
        }
      }
      /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
    }
  }
  /* kuna: unstructured goto to label_105076520 */ panic!("kuna: unstructured goto to label_105076520");
// label_1050752a8:
  memcpy(v26,v66,v55 as u64);
// label_1050752c0:
  v10._8_8_ = v55 as u64;
  v10._0_8_ = 0x8000000000000003;
  v118._8_8_ = v55 as u64;
  v118._0_8_ = v26;
  v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v14);
  v15._0_8_ = v14 as *mut [u8; 16];
  v15._8_8_ = v21 as *mut [u8; 16];
  v112 = v106;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
  v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
  v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
  v113 = *(v38[9] as *mut u64);
  v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
  v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
  v115 = v136;
  if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut [u8; 16];
  if v25 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1050764f0 */ panic!("kuna: unstructured goto to label_1050764f0");
  }
  *((v25 as i64 + 0) as *mut u8) = b'k';
  *((v25 as i64 + 1) as *mut u8) = b'i';
  *((v25 as i64 + 2) as *mut u8) = b'n';
  *((v25 as i64 + 3) as *mut u8) = b'd';
  v11 = 0x4 as *mut [u8; 16];
  v98 = v25;
  v99 = 4;
  v27 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtNtCsd3o7nXBhynO_6thread8external9tool_call16ExternalToolKindE4readBV_(&mut v50[3],a3) as *mut u64;
  v39 = *v27;
  v22 = v39 == 10;
  if 10 <= v39 { // branch-flip
    v22 = v39 == 0xb;
    if v22 as bool {
      (**(v27[1] as *mut *mut *const ()))(&mut v21,&mut v27[4],v27[2],v27[3]);
      v14 = 0xb;
      v57 = 0x1090e8aea as *mut [u8; 16];
      v55 = 0x5 as *mut u8;
    }
    else {
      v32 = *(v27[1] as *mut i64);
      *(v27[1] as *mut i64) = v32 + 1;
      if v32 <= -1 {
        (*(SoftwareBreakpoint(1,0x105076554) as *mut *const ()))();
        return;
      }
      v21 = v27[1] as *mut i64;
      v55 = v27[2] as *mut [u8; 16];
      v14 = 10;
      v106 = v55 as *mut [u8; 16];
      if (v55 as i64) <= -1 {
        v25 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_105075e7c */ panic!("kuna: unstructured goto to label_105075e7c");
      }
      if v55 as *mut [u8; 16] == core::ptr::null_mut__ {
        v26 = 0x1 as *mut ();
        v38 = &mut v10;
        /* kuna: unstructured goto to label_1050753c8 */ panic!("kuna: unstructured goto to label_1050753c8");
      }
      v57 = &mut v21[2] as *mut [u8; 16];
      v38 = &mut v10;
    }
  }
  else {
    v57 = *((v39 * 8 + 0x1098a9e58) as *mut *mut [u8; 16]);
    v55 = *((v39 * 8 + 0x1090e90b0) as *mut *mut u8);
    v14 = v39;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v25 = 0x1 as *mut [u8; 16];
  v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v55,1) as *mut ();
  if v26 != core::ptr::null_mut__ {
    memcpy(v26,v57,v55 as u64);
// label_1050753c8:
    v10._8_8_ = v55 as u64;
    v10._0_8_ = 0x8000000000000003;
    v118._8_8_ = v55 as u64;
    v118._0_8_ = v26;
    v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsd3o7nXBhynO_6thread(v96,v97,&mut v11);
    v15._0_8_ = v11;
    v15._8_8_ = v98;
    v112 = v99 as *mut [u8; 16];
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsd3o7nXBhynO_6thread(&mut v13,v16,v48,v15,v10);
    v15._0_16_ = *(&mut v38[7][8] as *mut [u8; 16]);
    v112 = *(&mut v38[8][8] as *mut u64) as *mut [u8; 16];
    v113 = *(v38[9] as *mut u64);
    v8._0_16_ = *(&mut v38[9][8] as *mut [u8; 16]);
    v114._0_16_ = *(&mut v38[10][8] as *mut [u8; 16]);
    v115 = v136;
    if *(*(&mut v38[7][8] as *mut [u8; 16]) as *mut i64) != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsd3o7nXBhynO_6thread(v15);
    }
    v22 = v14 == 10;
    v51 = v50;
    v25 = v52;
    if 10 <= v14 {
      /* kuna: unstructured goto to label_1050756d0 */ panic!("kuna: unstructured goto to label_1050756d0");
    }
    /* kuna: unstructured goto to label_105075458 */ panic!("kuna: unstructured goto to label_105075458");
  }
// label_105075e7c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v25,v55);
// label_105075e88:
  (*(v21[4] as *mut *const ()))(v108,v106,v107);
  /* kuna: unstructured goto to label_105075458 */ panic!("kuna: unstructured goto to label_105075458");
}