// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102634008; symbol: __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView24update_mention_picker_in

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView24update_mention_picker_in(mut a0: i64, mut a1: *mut u64, mut a2: u32, mut a3: *mut u8) // return-dupe x8
{
  let mut v1: *mut u64; // d1 | stack - 0x420 | stack - 0x4c8 | stack - 0x59f | stack - 0xaa8 | x12 | x22 | x28 | x8
  let mut v2: u8; // stack - 0x478 | stack - 0x748 | stack - 0xa30 | stack - 0xa74 | stack - 0xa98 | w26 | w27 | w8
  let mut v3: [u8; 16]; // q1 | stack - 0x3d8 | stack - 0x430 | stack - 0x4b8 | stack - 0x533 | stack - 0x537 | stack - 0x538 | stack - 0x53f | stack - 0x540
  let mut v4: [u8; 16]; // q1 | stack - 0x420 | stack - 0x533 | stack - 0x537 | stack - 0x538 | stack - 0x53f | stack - 0x540
  let mut v5: [u8; 16]; // q0 | stack - 0x430
  let mut v6: [u8; 16]; // q0 | stack - 0x3d8 | stack - 0x400 | stack - 0x470 | stack - 0x520 | x8
  let mut v7: [u8; 16]; // stack - 0x400 | stack - 0x430 | stack - 0x4a8 | stack - 0x5af | stack - 0x5b0 | stack - 0x5b8
  let mut v8: u8; // stack - 0x590 | stack - 0x5a8 | stack - 0x5b0 | stack - 0x860 | stack - 0xab4 | w8 | w9
  let mut v9: *mut u64; // stack - 0x420 | stack - 0x428 | stack - 0x4c8 | stack - 0x540 | stack - 0x80 | stack - 0xa48 | x10 | x23 | x24 | x8
  let mut v10: [u8; 7]; // stack - 0x418 | stack - 0x597
  let mut v11: u8; // stack - 0x540 | stack - 0x590 | stack - 0x5a0
  let mut v12: [u8; 7]; // stack - 0x58f
  let mut v13: u64; // stack - 0x588 | stack - 0x5a7 | stack - 0x5af
  let mut v14: u32; // stack - 0x578 | w22
  let mut v15: i64; // stack - 0x408 | stack - 0x558
  let mut v16: [u8; 7]; // stack - 0x547
  let mut v17: u8; // stack - 0x538 | stack - 0x540 | stack - 0x598
  let mut v18: [u8; 7]; // stack - 0x53f
  let mut v19: u8; // stack - 0x411 | stack - 0x538
  let mut v20: [u8; 3]; // stack - 0x533
  let mut v21: *mut i64; // stack - 0x4d8
  let mut v22: u64; // stack - 0x440
  let mut v23: *mut u64; // stack - 0x420 | x8
  let mut v24: [u8; 7]; // stack - 0x418 | stack - 0x477
  let mut v25: u8; // stack - 0x409 | stack - 0x411
  let mut v26: [u8; 7]; // stack - 0x410 | stack - 0x418
  let mut v27: u8; // stack - 0x409
  let mut v28: *mut i64; // stack - 0x3e8 | stack - 0x490
  let mut v29: u64; // stack - 0x3e0 | stack - 0x498
  let mut v30: *mut i64; // stack - 0x3e8 | stack - 0x90
  let mut v31: *mut u64; // stack - 0x80
  let mut v32: u64; // stack - 0x488
  let mut v33: u8; // stack - 0x478
  let mut v34: [u8; 7]; // stack - 0x410
  let mut v35: *mut [u8; 16]; // stack - 0xa38 | stack - 0xab0 | x10 | x8
  let mut v36: i64; // stack - 0x890 | stack - 0xac8 | x8 | x9
  let mut v37: [u8; 16]; // d1 | q0 | q1 | stack - 0x780 | w8 | x8
  let mut v38: [u8; 16]; // d0 | q0 | stack - 0x428 | stack - 0x430 | stack - 0x4d0 | stack - 0x548 | stack - 0x560 | stack - 0x5a7 | stack - 0x5af | stack - 0x85f | stack - 0x88 | stack - 0xa48 | stack - 0xa58 | stack - 0xa60 | stack - 0xa80 | w22 | x1 | x10 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v39: *mut [u8; 16]; // stack - 0xa38 | stack - 0xab0 | x0 | x10 | x8
  let mut v40: *mut i64; // d0 | q0 | stack - 0x3e8 | stack - 0x490 | stack - 0x550
  let mut v41: [u8; 56]; // stack - 0x2d0
  let mut v42: [u8; 280]; // stack - 0x9f0
  let mut v43: [u8; 56]; // stack - 0x8d8
  let mut v44: [u8; 399]; // stack - 0x21f
  let mut v45: u64; // stack - 0x748 | stack - 0xa30 | stack - 0xa98 | w8 | x8
  let mut v46: u64; // d0 | stack - 0x470 | x8
  let mut v47: *mut i64; // d0 | stack - 0x430 | stack - 0x4d8 | x1
  let mut v48: [u8; 63]; // stack - 0x747
  let mut v49: u64; // d0 | q2 | stack - 0x470 | stack - 0x768 | x1 | x8
  let mut v50: u64; // d0 | stack - 0x5b8 | stack - 0x868 | stack - 0xac0 | x10 | x9
  let mut v51: *mut [u8; 16]; // stack - 0x750 | stack - 0xa38 | stack - 0xab0 | x10 | x8
  let mut v52: u64; // stack - 0x588 | stack - 0x8a0 | stack - 0xaa0 | x10 | x8
  let mut v53: u32; // stack - 0x578 | stack - 0xab8 | w22 | w8 | w9
  let mut v54: u8; // stack - 0x574 | w0 | w23 | w8
  let mut v55: [u8; 11]; // stack - 0x573 | w0 | w22 | w8
  let mut v56: *mut i64; // d0 | stack - 0x430 | stack - 0x550 | x12
  let mut v57: *mut i64; // stack - 0x90 | x8
  let mut v58: *mut u64; // stack - 0x568 | x9
  let mut v59: [u8; 280]; // stack - 0x708
  let mut v60: [u8; 56]; // stack - 0x5f0
  let mut v61: [u8; 16]; // d0 | q0 | stack - 0x400 | stack - 0x4a8
  let mut v62: [u8; 24]; // stack - 0x508
  let mut v63: [u64; 3]; // stack - 0x4f0
  let mut v64: [u8; 16]; // q0 | stack - 0x520
  let mut v65: u8; // h3 | stack - 0x430 | stack - 0x574 | w0 | w10 | w22 | w23 | w8
  let mut v66: u8; // s3 | stack - 0x573 | w0 | w22 | w8
  let mut v67: i32; // stack - 0x537 | w0 | w22
  let mut v68: i32; // w0
  let mut v69: u32; // stack - 0xa74 | w0 | w8 | w9
  let mut v70: u64; // stack - 0x430 | stack - 0x4f0 | stack - 0x580 | x0 | x9
  let mut v71: i32; // w1 | w23
  let mut v72: i32; // w1
  let mut v73: i64; // stack - 0x558 | stack - 0x560 | x1
  let mut v74: *mut u64; // stack - 0x428 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x548 | stack - 0x88 | stack - 0xa58 | x1 | x10 | x22 | x23 | x8
  let mut v75: u64; // q0 | stack - 0x3e0 | stack - 0x5a7 | stack - 0x5af | x2
  let mut v76: u64; // d4 | stack - 0x440 | stack - 0x460 | stack - 0x510 | x0 | x11 | x20 | x8
  let mut v77: *mut u64; // q0 | stack - 0x468 | x10 | x21 | x8
  let mut v78: *mut u64; // stack - 0x480 | stack - 0x4c8 | x8
  let mut v79: *mut u64; // stack - 0x480 | stack - 0x4c0 | stack - 0x4d0 | stack - 0x59f | x10 | x8 | x9
  let mut v80: *mut u8; // q0 | stack - 0x408 | x8
  let mut v81: *mut u8; // x8
  let mut v82: *mut u64; // d1 | stack - 0x418 | stack - 0x420 | stack - 0x428 | stack - 0x4c0 | stack - 0x538 | stack - 0x568 | stack - 0x59f | stack - 0x78 | stack - 0xa48 | stack - 0xa50 | stack - 0xa90 | x11 | x23 | x24 | x8 | x9
  let mut v83: *mut i64; // stack - 0x550 | x25 | x9
  let mut v84: u64; // stack - 0x418 | stack - 0x560 | stack - 0x890 | stack - 0xac8 | x1 | x10 | x27 | x8 | x9
  let mut v85: *mut u64; // stack - 0x480 | x10
  let mut v86: *mut u64; // x10
  let mut v87: bool; // w20
  let mut v88: u32; // stack - 0xa74 | w0 | w22 | w8 | w9
  let mut v89: u64; // stack - 0x430 | stack - 0x580 | stack - 0x588 | stack - 0x8a0 | stack - 0xa88 | x22 | x27
  let mut v90: *mut u64; // stack - 0x428 | stack - 0x568 | stack - 0x59f | stack - 0xa48 | stack - 0xa90 | x23 | x24 | x8
  let mut v91: [u8; 16]; // d0 | q0 | stack - 0x430 | stack - 0x520 | x1:x0
  let mut v92: u64; // d0 | stack - 0x460 | stack - 0x470
  let mut v93: u64; // d0 | stack - 0x450 | stack - 0x460
  let mut v94: u64; // q0 | stack - 0x448 | stack - 0x458
  let mut v95: u64; // d1 | stack - 0x450 | stack - 0x460
  let mut v96: u64; // q1 | stack - 0x448 | stack - 0x458
  let mut v97: u64; // d3 | stack - 0x3f0 | stack - 0x4f0
  let mut v98: u8; // s3 | stack - 0x548
  let mut v99: u8; // d3
  let mut v100: u8; // d3
  let mut v101: u8; // d3
  let mut v102: u8; // d3
  let mut v103: u64; // stack - 0x868 | stack - 0xac0 | x10 | x9
  let mut v104: u32; // stack - 0xab8 | w8 | w9
  let mut v105: *mut u64; // stack - 0x428 | stack - 0xa48 | stack - 0xa90 | x23 | x24 | x8 | x9
  let mut v106: u32; // stack - 0xa80 | w0 | w8
  let mut v107: *mut u64; // stack - 0x420 | stack - 0x428 | stack - 0xa70 | x0 | x28 | x9
  let mut v108: *mut u64; // stack - 0x420 | stack - 0xa68 | x8 | x9
  let mut v109: i64; // stack - 0x430 | stack - 0xa60 | x1 | x8
  let mut v110: *mut u64; // stack - 0xa58 | x8
  let mut v111: *mut u64; // stack - 0xa50
  let mut v112: *mut u64; // stack - 0xa48
  let mut v113: *mut i64; // stack - 0x430 | stack - 0x4d8 | stack - 0x550 | stack - 0x90 | stack - 0xa40 | x22 | x27 | x8
  let mut v114: u64; // stack - 0x8a0 | stack - 0xaa0 | x10 | x22 | x8
  let mut v115: u64; // stack - 0x898 | stack - 0xaa8 | x8 | x9
  let mut v116: i64; // stack - 0x888 | x8
  let mut v117: u64; // stack - 0x880
  let mut v118: u64; // stack - 0x878
  let mut v119: u64; // stack - 0x870
  let mut v120: u64; // stack - 0x868 | x10
  let mut v121: u8; // stack - 0x860 | stack - 0xab4 | w8
  let mut v122: [u8; 16]; // q0 | stack - 0x85f
  let mut v123: *mut u64; // d1 | stack - 0x84f
  let mut v124: [u8; 7]; // stack - 0x847
  let mut v125: u8; // stack - 0x840
  let mut v126: [u8; 7]; // stack - 0x83f
  let mut v127: u8; // stack - 0x788 | w8
  let mut v128: *mut u64; // d2 | stack - 0x4c8 | stack - 0x770 | x8
  let mut v129: *mut u64; // q0 | stack - 0x468 | stack - 0x760
  let mut v130: u64; // stack - 0x460 | stack - 0x758 | x8
  let mut v131: u8; // stack - 0x748 | stack - 0xa30 | stack - 0xa98 | w8
  let mut v132: u8; // stack - 0x5b0 | stack - 0x860 | stack - 0xab4 | w8 | w9
  let mut v133: u64; // d0 | stack - 0x430 | stack - 0x5a8 | stack - 0x5af
  let mut v134: u64; // q0 | stack - 0x428 | stack - 0x5a0 | stack - 0x5a7
  let mut v135: *mut u64; // d1 | stack - 0x420 | stack - 0x598 | stack - 0x59f
  let mut v136: [u8; 7]; // stack - 0x418 | stack - 0x597
  let mut v137: u8; // stack - 0x411 | stack - 0x590
  let mut v138: [u8; 7]; // stack - 0x410 | stack - 0x58f
  let mut v139: u64; // stack - 0x580 | stack - 0x898 | stack - 0xaa8 | x8 | x9
  let mut v140: i64; // stack - 0x428 | stack - 0x430 | stack - 0x560 | x8
  let mut v141: i64; // stack - 0x558 | x10
  let mut v142: u8; // stack - 0x548 | w13
  let mut v143: [u8; 7]; // stack - 0x547
  let mut v144: u8; // stack - 0x540
  let mut v145: [u8; 7]; // stack - 0x53f
  let mut v146: u8; // stack - 0x538
  let mut v147: i32; // stack - 0x537 | w1
  let mut v148: [u8; 3]; // stack - 0x533
  let mut v149: i64; // d0 | stack - 0x3c8 | stack - 0x530 | x11
  let mut v150: i64; // q0 | stack - 0x3c0 | stack - 0x528 | x10
  let mut v151: u64; // stack - 0x460 | stack - 0x510 | x8 | x9
  let mut v152: *mut u64; // q0 | stack - 0x420 | stack - 0x428 | stack - 0x4d0 | x22 | x28
  let mut v153: *mut u64; // d1 | stack - 0x4c8 | x22 | x8
  let mut v154: *mut u64; // q1 | stack - 0x418 | stack - 0x4c0
  let mut v155: [u8; 16]; // q1 | stack - 0x410 | stack - 0x4b8
  let mut v156: [u8; 16]; // q0 | stack - 0x4a8
  let mut v157: u64; // d0 | stack - 0x498
  let mut v158: *mut i64; // q0 | stack - 0x490
  let mut v159: u64; // d1 | stack - 0x488
  let mut v160: *mut u64; // q1 | stack - 0x3d8 | stack - 0x428 | stack - 0x480 | stack - 0xa48 | stack - 0xa90 | x23 | x24 | x8 | x9
  let mut v161: u8; // stack - 0x478 | stack - 0xa74 | w26 | w8
  let mut v162: [u8; 7]; // stack - 0x477
  let mut v163: *mut u64; // q0 | stack - 0x468 | x8
  let mut v164: u64; // stack - 0x460 | x23 | x8 | x9
  let mut v165: u64; // stack - 0x458
  let mut v166: u64; // stack - 0x450
  let mut v167: u64; // stack - 0x448
  let mut v168: u64; // stack - 0x440
  let mut v169: *mut u64; // d0 | d1 | stack - 0x420 | stack - 0x4c8 | stack - 0x568 | stack - 0x59f | stack - 0x84f | stack - 0xa50 | x10 | x22 | x28 | x8 | x9
  let mut v170: [u8; 7]; // stack - 0x418 | stack - 0x847
  let mut v171: u8; // stack - 0x411 | stack - 0x840
  let mut v172: [u8; 7]; // stack - 0x410 | stack - 0x83f
  let mut v173: u8; // stack - 0x409
  let mut v174: *mut u8; // q0 | stack - 0x408
  let mut v175: u64; // d0 | stack - 0x3f0 | stack - 0x498
  let mut v176: u64; // d0 | d1 | q0 | stack - 0x3e0 | stack - 0x488
  let mut v177: [u8; 16]; // d0 | q0 | q1 | stack - 0x3d8 | stack - 0x477 | stack - 0x478 | stack - 0xa74 | w26 | w8
  let mut v178: i64; // d0 | q0 | stack - 0x3c8 | stack - 0x530
  let mut v179: i64; // q0 | stack - 0x3c0 | stack - 0x528 | x9
  let mut v180: *mut u64; // stack - 0x298 | x8
  let mut v181: *mut u64; // stack - 0x290 | x8
  let mut v182: u64; // stack - 0x88 | x23
  let mut v183: *mut u64; // stack - 0x80 | x2
  
  v83 = &mut v36;
  if (7 <= a2 & 0xff || (1 << ((a2 & 0x1f) as u64) & 0x76 == 0)) {
    if *(a1 as *mut u8) != 0xfe { // branch-flip
// label_102634144:
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v39 = a1[5] as *mut [u8; 16];
      v76 = *(*v39 as *mut u64);
      *(*v39 as *mut u64) = v76 + 1;
      if 0xffffffffffffffff <= v76 {
        (*(SoftwareBreakpoint(1,0x102635414) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v45 = a1[6];
    }
    else {
// label_102634100:
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v37,a0 + 0x2030);
      v90 = v135;
      v13 = v134;
      v75 = v133;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v133 = v75;
      v90 = v135;
      v13 = v134;
      v75 = v133;
      v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
      v133 = v75;
      v90 = v135;
      v13 = v134;
      v75 = v133;
      if v39 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
        (*(SoftwareBreakpoint(1,0x102635414) as *mut *const ()))();
        return;
      }
      v91._8_8_ = 1;
      v91._0_8_ = 1;
      *v39 = v91._0_16_;
      *(v39[1] as *mut u64) = v37._0_8_;
      *(&mut v39[1][8] as *mut u64) = v37._8_8_;
      *(v39[2] as *mut *mut u64) = v128;
      *(&mut v39[2][8] as *mut u64) = v49;
      v45 = 0x109636a58;
    }
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    (**((v45 + 0x20) as *mut *mut *const ()))(v38,&mut v39[1][*((v45 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0],*(a3 as *mut u64));
    v90 = v135;
    v13 = v134;
    v75 = v133;
    if v38[0] == 0xff {
// label_10263424c:
      v84 = *(*v39 as *mut i64) + -1;
      *(*v39 as *mut i64) = v84;
      if v84 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v39);
        v133 = v75;
        v90 = v135;
        v13 = v134;
        v75 = v133;
      }
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v38._0_8_ = 0xffffffffffffffff;
      v37._0_8_ = 0xffffffffffffffff;
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18set_mention_picker(a0,v38,v37,a3);
      v90 = v135;
      v13 = v134;
      v75 = v133;
      /* kuna: unstructured goto to label_1026343d0 */ panic!("kuna: unstructured goto to label_1026343d0");
    }
    v2 = v38[0] - 3;
    if v38[0] <= 2 {
      v2 = 0x2;
    }
    if v2 != b'\0' { // branch-flip
      if v2 != 0x1 { // branch-flip
        if v38[0] != 1 {
          /* kuna: unstructured goto to label_10263424c */ panic!("kuna: unstructured goto to label_10263424c");
        }
        v110 = CONCAT17(v173,v172) as *mut u64;
        v113 = 0x1 as *mut i64;
      }
      else {
        v113 = core::ptr::null_mut__;
      }
      v84 = *(*v39 as *mut i64) + -1;
      *(*v39 as *mut i64) = v84;
    }
    else {
      if *(a1 as *mut u8) != 0xfe {
        /* kuna: unstructured goto to label_10263424c */ panic!("kuna: unstructured goto to label_10263424c");
      }
      v113 = 0x2 as *mut i64;
      v84 = *(*v39 as *mut i64) + -1;
      *(*v39 as *mut i64) = v84;
    }
    if v84 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v39);
      v133 = v75;
      v90 = v135;
      v13 = v134;
      v75 = v133;
    }
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    if v2 != b'\0' { // branch-flip
      v90 = CONCAT17(v171,v170) as *mut u64;
      if v2 != 0x1 {
        if v38[0] != 0 {
          v38._8_8_ = CONCAT17(v171,v170) as *mut u64;
        }
        v90 = v38._8_8_;
      }
    }
    else {
      v90 = v38._8_8_;
    }
    v38._8_8_ = v74;
    v38._0_8_ = v113 as u64;
    v171 = ((v82 as u64) >> 0x38) as u8;
    v19 = v171;
    v170 = SUB87(v82,0);
    v10 = v170;
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView11target_text(v37,a0,v38,*(a3 as *mut u64));
    v1 = v135;
    v13 = v134;
    v75 = v133;
    if v37[8] != 0xff { // branch-flip
      memcpy(v38,v37,0x1a8);
      v133 = v75;
      v1 = v135;
      v13 = v134;
      v75 = v133;
      if (v90 < v180 || (v181 < v90)) {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(&mut v40);
        v133 = v75;
        v90 = v135;
        v13 = v134;
        v75 = v133;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v41);
        v133 = v75;
        v90 = v135;
        v13 = v134;
        v75 = v133;
        /* kuna: unstructured goto to label_102634364 */ panic!("kuna: unstructured goto to label_102634364");
      }
      memcpy(&mut v39,v37,0x1a8);
      v133 = v75;
      v1 = v135;
      v13 = v134;
      v75 = v133;
      if v45 as u8 == 0xff {
        /* kuna: unstructured goto to label_10263436c */ panic!("kuna: unstructured goto to label_10263436c");
      }
      v89 = v114;
      __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker14detect_trigger(v38,&mut v39,v114,v90);
      v133 = v75;
      v91._0_16_ = v38._0_16_;
      v1 = v135;
      v13 = v134;
      v75 = v133;
      v70 = v38._8_8_ as u64;
      if v38._8_8_ == 0xffffffffffffffff as *mut u64 {
        __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker21detect_symbol_trigger(v38,&mut v39,v89,v115,v90);
        v133 = v75;
        v1 = v135;
        v75 = v134;
        v13 = v133;
        v109 = v38._0_8_;
        if v38._0_8_ != -1 {
          v107 = v38._8_8_;
          v108 = v169;
          v89 = CONCAT17(v171,v170);
          v105 = CONCAT17(v173,v172) as *mut u64;
          /* kuna: unstructured goto to label_10263454c */ panic!("kuna: unstructured goto to label_10263454c");
        }
        v84 = *((a0 + 0x16b0) as *mut i64);
        /* kuna: unstructured goto to label_102634374 */ panic!("kuna: unstructured goto to label_102634374");
      }
      v109 = v38._8_8_ as i64;
      v108 = CONCAT17(v171,v170) as *mut u64;
      v107 = v169;
      v89 = v38._0_8_;
      v105 = v90;
// label_10263454c:
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      if *((a0 + 0x27d0) as *mut i64) != -1 { // branch-flip
        v76 = __RNvXs_NtCs8IpwkmZUuEM_11thread_view14mention_editorNtB4_13MentionEditorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 + 0x2838,a1);
        v1 = v135;
        v13 = v134;
        v75 = v133;
        if v76 & 1 == 0 {
          /* kuna: unstructured goto to label_10263459c */ panic!("kuna: unstructured goto to label_10263459c");
        }
        v38._8_8_ = v74;
        v38._0_8_ = v113 as u64;
        v76 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView20mention_picker_is_at(a0,v38,v89,*(a3 as *mut u64));
        v133 = v75;
        v1 = v135;
        v13 = v134;
        v75 = v133;
      }
      else {
// label_10263459c:
        v17 = v135._7_1_;
        v11 = v134._7_1_;
        v8 = v133._7_1_;
        v76 = 0;
      }
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v35 = v39;
      v69 = v76 as u32;
      if ((6 < a2 & 0xff || (1 << ((a2 & 0x1f) as u64) & 0x76 == 0)) || (v76 & 1 != 0)) {
        v2 = v45 as u8;
        if v45 as u8 == 0xff {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107e459f1,0x22,0x109637b88);
          v90 = v135;
          v13 = v134;
          v75 = v133;
          v17 = v135._7_1_; // return-dupe
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v83,v169); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v106 = SUB164(v91._0_16_,8);
        memcpy(v44,(&mut v45 as i64 + 1) as *mut (),399);
        __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v36,a0 + 0x290);
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread4name(&mut v46,a0 + 0x290);
        v84 = v36;
        if v36 != -1 { // branch-flip
          v38._0_16_ = v122._0_16_;
          v169 = v123;
          v170 = v124;
          v172 = v126;
          v171 = v125;
          v103 = v120;
          if 2 <= v36 { // branch-flip
            if v36 != 2 { // branch-flip
// label_10263470c:
              v104 = 0x3001;
            }
            else {
              v104 = 0x2601;
            }
          }
          else if v36 != 0 { // branch-flip
            v104 = 0x720000;
          }
          else {
            if v127 & 1 == 0 {
              /* kuna: unstructured goto to label_10263470c */ panic!("kuna: unstructured goto to label_10263470c");
            }
            v104 = 0x1200000;
          }
        }
        else {
          v104 = 0xfe0000;
          v8 = 2;
        }
        if __RNvXs_NtCs8IpwkmZUuEM_11thread_view14mention_editorNtB4_13MentionEditorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,0x107e44978) != 0 { // branch-flip
          v65 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView26target_supports_delta_help(a0,&mut v47);
        }
        else {
          v65 = 0;
        }
        if v113 != 0x2 as *mut i64 { // branch-flip
          v66 = 0;
        }
        else {
          v66 = __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags17chat_mode_enabled(*(a3 as *mut u64));
        }
        v51 = v35;
        v131 = v2;
        memcpy(v48,v44,399);
        v139 = v115;
        v1 = &mut v49;
        v49 = v46;
        v129 = v163;
        v50 = v103;
        v133._7_1_ = SUB161(v38._0_16_,7);
        v134._7_1_ = SUB161(v38._0_16_,0xf);
        v135._7_1_ = ((v169 as u64) >> 0x38) as u8;
        v136 = v170;
        v52 = v114;
        v138 = v172;
        v137 = v171;
        v53 = v104;
        v37._0_16_ = ZEXT816(8) << 0x40;
        v88 = v69 ^ 1;
        if 3 <= a2 & 0xff {
          v88 = 1;
        }
        v130 = v164;
        v128 = core::ptr::null_mut__;
        v132 = v8;
        if (v88 & 1 != 0 || (*((a0 + 0x27d0) as *mut i64) == -1)) {
// label_102634904:
          v17 = v135._7_1_;
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          if v70 != -1 {
            __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker11parse_query(v38,v107,v108);
            v82 = v135;
            v13 = v134;
            v75 = v133;
            v65 = v38[0];
            v88 = v38[0] as u32;
            if 0xfe <= v88 - 1 { // branch-flip
              __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(v38,a0 + 0x290);
              v82 = v135;
              v13 = v134;
              v75 = v133;
              v70 = v38._0_8_;
              v84 = v38._8_8_ as i64 + v169 as i64 * 0x10;
              v38._0_8_ = v38._8_8_ as u64;
              v169 = v70 as *mut u64;
              v171 = (v84 >> 0x38) as u8;
              v170 = v84 as [u8; 7];
              v173 = (((a0 + 0x2140) as u64) >> 0x38) as u8;
              v172 = (a0 + 0x2140) as [u8; 7];
              __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEEINtB4_18SpecFromIterNestedB13_INtNtNtNtB1Y_4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterB14_ENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB53_10ThreadView24update_mention_picker_ins8_0EE9from_iterB53_(&mut v47,v38);
              v82 = v135;
              v13 = v134;
              v75 = v133;
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEENtNtNtB1A_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v37);
              v82 = v135;
              v13 = v134;
              v75 = v133;
              if v37._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37._8_8_,v37._0_8_ * 0x28,8);
                v82 = v135;
                v13 = v134;
                v75 = v133;
              }
              v17 = v135._7_1_;
              v11 = v134._7_1_;
              v8 = v133._7_1_;
              v37._8_8_ = v152 as u64;
              v37._0_8_ = v47 as u64;
              v128 = v153;
              __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread23worktree_entry_listings(&mut v58,a0 + 0x290);
              v82 = v135;
              v13 = v134;
              v75 = v133;
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v56,a0 + 0x290);
              v82 = v135;
              v13 = v134;
              v75 = v133;
              if v88 == 0xff {
// label_102634bc4:
                v17 = v135._7_1_;
                v11 = v134._7_1_;
                v8 = v133._7_1_;
                (**((*((a0 + 0x2138) as *mut i64) + 0x130) as *mut *mut *const ()))(v38,*((a0 + 0x2130) as *mut i64) + (*((*((a0 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*(a3 as *mut u64));
                v82 = v135;
                v13 = v134;
                v75 = v133;
                v70 = v38._0_8_;
                v84 = v38._8_8_ as i64 + v169 as i64 * 0x80;
                v38._0_8_ = v38._8_8_ as u64;
                v169 = v70 as *mut u64;
                v171 = (v84 >> 0x38) as u8;
                v170 = v84 as [u8; 7];
                __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker13ThreadListingEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevINtNtB6_9into_iter8IntoIterB13_EEE9from_iterCs8IpwkmZUuEM_11thread_view(&mut v46,v38);
                v82 = v135;
                v13 = v134;
                v75 = v133;
                if v164 != 0 {
                  v84 = v164 << 7;
                  v77 = v163; // branch-flip
                  if v142 & 1 != 0 {
                    loop {
                      if ((v77[0xe] == v150 && v77[0xd] == v149 && (v77[9] as *mut i64 == v56)) && ((*(&mut v77[10] as *mut u8) == v142 && (*((v77 as i64 + 0x59) as *mut i64) == CONCAT17(v146,v145) && *((v77 as i64 + 0x51) as *mut i64) == CONCAT17(v144,v143))))) {
                        /* kuna: unstructured goto to label_102634cf4 */ panic!("kuna: unstructured goto to label_102634cf4");
                      }
                      v77 = &mut v77[0x10];
                      v84 -= 0x80;
                      if !(v84 != 0) {
                        break;
                      }
                    }
                  }
                  else {
                    loop {
                      if (((v77[0xe] == v150 && v77[0xd] == v149 && (v77[9] as *mut i64 == v56)) && (*(&mut v77[10] as *mut u8) == v142)) && ((*((v77 as i64 + 0x51) as *mut i64) == CONCAT17(v144,v143) && *((v77 as i64 + 0x59) as *mut i64) == CONCAT17(v146,v145)) && *((v77 as i64 + 0x61) as *mut i32) == v147)) {
                        /* kuna: unstructured goto to label_102634cf4 */ panic!("kuna: unstructured goto to label_102634cf4");
                      }
                      v77 = &mut v77[0x10];
                      v84 -= 0x80;
                      if !(v84 != 0) {
                        break;
                      }
                    }
                  }
                }
                if v49 != 0xffffffffffffffff { // branch-flip
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v47,v1);
                  v82 = v135;
                  v13 = v134;
                  v75 = v133;
                }
                else {
                  __RNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB7_10ThreadView24update_mention_picker_insc_0B7_(&mut v47);
                  v82 = v135;
                  v13 = v134;
                  v75 = v133;
                }
                v74 = v152;
                v17 = v135._7_1_;
                v11 = v134._7_1_;
                v8 = v133._7_1_;
                __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v61,v152,v153);
                v82 = v135;
                v13 = v134;
                v75 = v133;
                if v47 != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v47,1);
                  v82 = v135;
                  v13 = v134;
                  v75 = v133;
                }
                v14 = v53;
                v17 = v135._7_1_;
                v11 = v134._7_1_;
                v8 = v133._7_1_;
                v7[8] = v132;
                v7._0_8_ = v50;
                v7._9_8_ = v133;
                v82 = CONCAT81(v134,v8) as *mut u64;
                v171 = ((v135 as u64) >> 0x30) as u8;
                v170 = CONCAT81(v135,v11) as [u8; 7];
                v80 = CONCAT71(v138,v137) as *mut u8;
                v173 = ((v136 as [u8; 7]) >> 0x30) as u8;
                v172 = CONCAT71(v136,v17) as [u8; 7];
                v75 = CONCAT71(v143,v142);
                v3._1_7_ = v145;
                v3[0] = v144;
                v3[8] = v146;
                v3._9_4_ = v147;
                v3._13_3_ = v148;
                v40 = v56;
                if v164 == v46 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker13ThreadListingE8grow_oneCs8IpwkmZUuEM_11thread_view(&mut v46);
                  v82 = v135;
                  v13 = v134;
                  v75 = v133;
                }
                v17 = v135._7_1_;
                v11 = v134._7_1_;
                v8 = v133._7_1_;
                v77 = &mut v163[v164 * 0x10];
                *v77 = v38._0_8_;
                v77[1] = v38._8_8_ as u64;
                v77[8] = v175;
                v77[9] = v40 as u64;
                v77[10] = v176;
                v77[0xb] = v177._0_8_;
                v77[0xc] = v177._8_8_;
                v77[0xd] = v178;
                v77[0xe] = v179;
                v77[2] = v169 as u64;
                v77[3] = CONCAT17(v171,v170);
                v77[4] = CONCAT17(v173,v172);
                v77[5] = v174 as u64;
                v77[6] = v61._0_8_;
                v77[7] = v61._8_8_;
                *(&mut v77[0xf] as *mut u32) = v14;
                v76 = v164 + 1;
                /* kuna: unstructured goto to label_102634ef8 */ panic!("kuna: unstructured goto to label_102634ef8");
              }
            }
            else {
              v58 = core::ptr::null_mut__;
              v140 = 8;
              v141 = 0;
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v56,a0 + 0x290);
              v82 = v135;
              v13 = v134;
              v75 = v133;
              if v65 == 1 {
                /* kuna: unstructured goto to label_102634bc4 */ panic!("kuna: unstructured goto to label_102634bc4");
              }
            }
            v17 = v135._7_1_;
            v11 = v134._7_1_;
            v8 = v133._7_1_;
            v64._0_16_ = ZEXT816(8) << 0x40;
            v151 = 0;
            /* kuna: unstructured goto to label_102634f0c */ panic!("kuna: unstructured goto to label_102634f0c");
          }
          __RNvNtCs5yj3heXl1W2_12delta_common12custom_emoji13custom_emojis(&mut v57,a0 + 0x290);
          v90 = v135;
          v13 = v134;
          v75 = v133;
          v70 = __RNvMs0_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_15SymbolCatalogue6global(*(a3 as *mut u64));
          v90 = v135;
          v13 = v134;
          v75 = v133;
          __RNvMs4_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_13MentionPicker11for_symbols(&mut v47,v70,v182,v183,v89,v105,v107,v108);
          v1 = v153;
          v90 = v135;
          v13 = v134;
          v75 = v133;
          if v153 != core::ptr::null_mut__ { // branch-flip
            v69 ^= 1;
            if *((a0 + 0x27d0) as *mut i64) == -1 {
              v69 = 1;
            }
            if (v69 & 1 == 0 && (*((a0 + 0x2831) as *mut u8) == 0x2)) {
              v79 = (v153 as i64 + -1) as *mut u64;
              if *((a0 + 0x2828) as *mut *mut u64) <= ((v153 as i64 + -1) as *mut u64) {
                v79 = *((a0 + 0x2828) as *mut *mut u64);
              }
              v2 = *((a0 + 0x2830) as *mut u8);
            }
            v92 = *a1;
            v77 = a1[1] as *mut u64;
            v95 = a1[2];
            v96 = a1[3];
            v93 = a1[4];
            v94 = a1[5];
            v76 = a1[6];
            v175 = v157;
            v40 = v158;
            v176 = v159;
            v177._9_7_ = v162;
            v177[8] = v161;
            v177._0_8_ = v160 as u64;
            v38._8_8_ = v152;
            v38._0_8_ = v47 as u64;
            v169 = v153;
            v171 = ((v154 as u64) >> 0x38) as u8;
            v170 = SUB87(v154,0);
            v174 = SUB168(v155._0_16_,8);
            v173 = SUB161(v155._0_16_,7);
            v172 = SUB167(v155._0_16_,0);
            v61._0_16_ = v156._0_16_;
            v143 = ((v74 as u64) >> 8) as [u8; 7];
            v142 = v74 as u8;
            v148 = ((v82 as u64) >> 0x28) as [u8; 3];
            v147 = ((v82 as u64) >> 8) as i32;
            v146 = SUB81(v82,0);
            v145 = ((v9 as u64) >> 8) as [u8; 7];
            v144 = SUB81(v9,0);
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19open_mention_picker(a0,&mut v46,v38,&mut v56,a3);
            v90 = v135;
            v13 = v134;
            v75 = v133;
            memcpy(v38,v37,0x210);
            v90 = v135;
            v13 = v134;
            v75 = v133;
            if *((a0 + 0x1b10) as *mut i64) != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(a0 + 0x1b88);
              v90 = v135;
              v13 = v134;
              v75 = v133;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(a0 + 0x1ca0);
              v90 = v135;
              v13 = v134;
              v75 = v133;
              v73 = *((a0 + 0x1b28) as *mut i64);
              if (v73 != -1 && (v73 != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1b30) as *mut u64),v73,1);
                v90 = v135;
                v13 = v134;
                v75 = v133;
              }
              v17 = v135._7_1_;
              v11 = v134._7_1_;
              v8 = v133._7_1_;
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEENtNtNtB1A_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(a0 + 0x1b10);
              v90 = v135;
              v13 = v134;
              v75 = v133;
              if *((a0 + 0x1b10) as *mut i64) != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1b18) as *mut u64),*((a0 + 0x1b10) as *mut i64) * 0x28,8);
                v90 = v135;
                v13 = v134;
                v75 = v133;
              }
            }
            v17 = v135._7_1_;
            v11 = v134._7_1_;
            v8 = v133._7_1_;
            memcpy((a0 + 0x1b10) as *mut (),v38,0x210);
            v90 = v135;
            v13 = v134;
            v75 = v133;
          }
          else {
            v38._0_8_ = 0xffffffffffffffff;
            v46 = 0xffffffffffffffff;
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18set_mention_picker(a0,v38,&mut v46,a3);
            v90 = v135;
            v13 = v134;
            v75 = v133;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker13MentionPickerECs8IpwkmZUuEM_11thread_view(&mut v47);
            v90 = v135;
            v13 = v134;
            v75 = v133;
          }
          v17 = v135._7_1_;
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common12custom_emoji11CustomEmojiENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v57);
          v90 = v135;
          v13 = v134;
          v75 = v133;
          if v57 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v182,(v57 as i64) << 6,8);
            v90 = v135;
            v13 = v134;
            v75 = v133;
          }
          v17 = v135._7_1_;
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          if v1 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102634d84 */ panic!("kuna: unstructured goto to label_102634d84");
          }
          v87 = 0;
        }
        else {
          if (*((a0 + 0x2831) as *mut u8) == 0x1 || (((v70 == -1) == (*((a0 + 0x2831) as *mut u8) != 0x2) || (*((a0 + 0x2810) as *mut *mut u64) != v108)))) {
            /* kuna: unstructured goto to label_102634904 */ panic!("kuna: unstructured goto to label_102634904");
          }
          v67 = memcmp(*((a0 + 0x2808) as *mut *mut ()),v107,v108 as u64);
          v79 = v135;
          v13 = v134;
          v75 = v133;
          if (v67 != 0 || ((*((a0 + 0x2820) as *mut *mut u64) != v105 || (*((a0 + 0x1b10) as *mut i64) == -1)))) {
            /* kuna: unstructured goto to label_102634904 */ panic!("kuna: unstructured goto to label_102634904");
          }
          v38._8_8_ = &mut v52;
          v38._0_8_ = &mut v51 as u64;
          v80 = &mut v54;
          v171 = ((&mut v50 as u64) >> 0x38) as u8;
          v170 = SUB87(&mut v50,0);
          v173 = ((&mut v53 as u64) >> 0x38) as u8;
          v172 = SUB87(&mut v53,0);
          v61._0_8_ = v55 as u64;
          v76 = __RNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB7_10ThreadView24update_mention_picker_ins5_0B7_(v38,a0 + 0x1b10);
          v79 = v135;
          v13 = v134;
          v75 = v133;
          if v76 & 1 == 0 {
            /* kuna: unstructured goto to label_102634904 */ panic!("kuna: unstructured goto to label_102634904");
          }
// label_102634d84:
          v17 = v135._7_1_;
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v59);
          v90 = v135;
          v13 = v134;
          v75 = v133;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v60);
          v90 = v135;
          v13 = v134;
          v75 = v133;
          if (v49 != 0xffffffffffffffff && (v49 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v129,v49,1);
            v90 = v135;
            v13 = v134;
            v75 = v133;
          }
          v17 = v135._7_1_;
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEENtNtNtB1A_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v37);
          v90 = v135;
          v13 = v134;
          v75 = v133;
          if v37._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37._8_8_,v37._0_8_ * 0x28,8);
            v90 = v135;
            v13 = v134;
            v75 = v133;
          }
          v17 = v135._7_1_;
          v11 = v134._7_1_;
          v8 = v133._7_1_;
          v87 = 1;
        }
        v17 = v135._7_1_;
        v11 = v134._7_1_;
        v8 = v133._7_1_;
        if (v84 != -1 && (v84 == 3)) {
          (**((v116 + 0x20) as *mut *mut *const ()))(v119,v117,v118);
          v90 = v135;
          v13 = v134;
          v75 = v133;
        }
        v17 = v135._7_1_;
        v11 = v134._7_1_;
        v8 = v133._7_1_;
        if v109 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,v109,1);
          v90 = v135;
          v13 = v134;
          v75 = v133;
        }
        v17 = v135._7_1_;
        v11 = v134._7_1_;
        v8 = v133._7_1_;
        if !v87 {
          return;
        }
        /* kuna: unstructured goto to label_1026343d0 */ panic!("kuna: unstructured goto to label_1026343d0");
      }
      v38._0_8_ = 0xffffffffffffffff;
      v37._0_8_ = 0xffffffffffffffff;
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18set_mention_picker(a0,v38,v37,a3);
      v90 = v135;
      v13 = v134;
      v75 = v133;
      if v109 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,v109,1);
        v133 = v75;
        v90 = v135;
        v13 = v134;
        v75 = v133;
      }
    }
    else {
// label_102634364:
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v45 = CONCAT71(v45._1_7_,0xff);
// label_10263436c:
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v84 = *((a0 + 0x16b0) as *mut i64);
// label_102634374:
      if (v84 != -1 && ((v113 != 0x2 as *mut i64) == (v84 != 2))) {
        if (v113 == 0x2 as *mut i64 || (v84 == 2)) {
          /* kuna: unstructured goto to label_1026346cc */ panic!("kuna: unstructured goto to label_1026346cc");
        }
        if *((a0 + 0x16c8) as *mut *mut u64) == v82 && *((a0 + 0x16c0) as *mut *mut u64) == v9 {
          if v84 != 1 { // branch-flip
            if v113 == core::ptr::null_mut__ {
// label_1026346cc:
              if (*((a0 + 0x27d0) as *mut i64) != -1 && (*((a0 + 0x2831) as *mut u8) == 0x1)) {
                /* kuna: unstructured goto to label_1026343b0 */ panic!("kuna: unstructured goto to label_1026343b0");
              }
            }
          }
          else if (v113 == 0x1 as *mut i64 && (*((a0 + 0x16b8) as *mut *mut u64) == v74)) {
            /* kuna: unstructured goto to label_1026346cc */ panic!("kuna: unstructured goto to label_1026346cc");
          }
        }
      }
      v38._8_8_ = SUB168(v3._0_16_,8);
      v38._0_8_ = 0xffffffffffffffff;
      v37._0_8_ = 0xffffffffffffffff;
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18set_mention_picker(a0,v38,v37,a3);
      v90 = v135;
      v13 = v134;
      v75 = v133;
    }
// label_1026343b0:
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    if v45 as u8 != 0xff {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v42);
      v90 = v135;
      v13 = v134;
      v75 = v133;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(v43);
      v133 = v75;
      v90 = v135;
      v13 = v134;
      v75 = v133;
    }
// label_1026343d0:
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    v65 = *(a1 as *mut u8);
  }
  else {
    if *((a0 + 0x27d0) as *mut i64) == -1 {
      /* kuna: unstructured goto to label_1026343d0 */ panic!("kuna: unstructured goto to label_1026343d0");
    }
    v65 = *(a1 as *mut u8);
    if (*((a0 + 0x2838) as *mut u8) != 0xfe && (v65 != 0xfe)) {
      v67 = (**((*((a0 + 0x2868) as *mut i64) + 0x18) as *mut *mut *const ()))(*((a0 + 0x2860) as *mut i64) + (*((*((a0 + 0x2868) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
      v90 = v135;
      v13 = v134;
      v75 = v133;
      v68 = (**((a1[6] + 0x18) as *mut *mut *const ()))(a1[5] + (*((a1[6] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
      v133 = v75;
      v90 = v135;
      v13 = v134;
      v75 = v133;
      if v71 == v72 && v67 == v68 {
        /* kuna: unstructured goto to label_102634144 */ panic!("kuna: unstructured goto to label_102634144");
      }
      /* kuna: unstructured goto to label_1026343d0 */ panic!("kuna: unstructured goto to label_1026343d0");
    }
    if (*((a0 + 0x2838) as *mut u8) == 0xfe && (v65 == 0xfe)) {
      /* kuna: unstructured goto to label_102634100 */ panic!("kuna: unstructured goto to label_102634100");
    }
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  if v65 == 0xfe {
    return;
  }
  v83 = a1[5] as *mut i64;
  v84 = *v83 + -1;
  *v83 = v84;
  if v84 != 0 { // branch-flip
    if v65 == 0xff {
      return;
    }
  }
  else {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut a1[5]);
    v90 = v135;
    v13 = v134;
    v75 = v133;
    v65 = *(a1 as *mut u8);
    if v65 == 0xff {
      return;
    }
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  if v65 <= 3 {
    return;
  }
  if v65 != 4 {
    (**((a1[1] + 0x20) as *mut *mut *const ()))(a1[4],a1[2],a1[3]);
    return;
  }
  v76 = a1[3];
  if v76 != 0 {
    v77 = (a1[2] + 0x20) as *mut u64;
    loop {
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      if v77[3] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77[4],v77[3],1);
        v90 = v135;
        v13 = v134;
        v75 = v133;
      }
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      if (v77[-2] != 0 && (v77[-1] != 0)) {
        (**((v77[-1] + 0x20) as *mut *mut *const ()))(v77[2],*v77,v77[1]);
        v90 = v135;
        v13 = v134;
        v75 = v133;
      }
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v77 = &mut v77[0x14];
      v76 -= 1;
      if !(v76 != 0) {
        break;
      }
    }
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  if a1[1] == 0 {
    return;
  }
  v107 = a1[2] as *mut u64;
  v109 = a1[1] * 0xa0;
  v75 = 8;
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,v109,v75); // return-dupe
  return;
// label_102634cf4:
  v77[2] = CONCAT81(v13,v133._7_1_);
  v77[3] = CONCAT81(v82,v134._7_1_);
  v77[4] = CONCAT71(v136,v135._7_1_);
  v77[5] = CONCAT71(v138,v137);
  *v77 = v50;
  v77[1] = CONCAT81(v75,v132);
  *(&mut v77[0xf] as *mut u32) = v53;
// label_102634ef8:
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  v6._8_8_ = v163 as u64;
  v6._0_8_ = v46;
  v151 = v164;
// label_102634f0c:
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  v88 = 0;
  if *((a0 + 0x27d0) as *mut i64) != -1 {
    v88 = v69;
  }
  if v88 & 1 != 0 { // branch-flip
    v105 = *((a0 + 0x2828) as *mut *mut u64);
    v2 = *((a0 + 0x2830) as *mut u8);
    v106 = __RNvMs4_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_13MentionPicker16is_category_menu(a0 + 0x27d0);
    v82 = v135;
    v13 = v134;
    v75 = v133;
  }
  else {
    v2 = 0x2;
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  v84 = v140 + v141 * 0x38;
  v38._8_8_ = v140 as *mut u64;
  v38._0_8_ = v140;
  v169 = v58;
  v171 = (v84 >> 0x38) as u8;
  v170 = v84 as [u8; 7];
  v173 = (((a0 + 0x2140) as u64) >> 0x38) as u8;
  v172 = (a0 + 0x2140) as [u8; 7];
  __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker11FileListingEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtB46_5delta17LocalRepositoryIdNtNtB46_9file_tree9EntryPathEENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5Z_10ThreadView24update_mention_picker_insf_0EE9from_iterB5Z_(v62,v38);
  v82 = v135;
  v13 = v134;
  v75 = v133;
  v91._0_16_ = __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_picker17user_search_query(v107,v108);
  v82 = v135;
  v13 = v134;
  v75 = v133;
  v74 = SUB168(v91._0_16_,8);
  if SUB168(v91._0_16_,0) != core::ptr::null_mut__ {
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8IpwkmZUuEM_11thread_view(v38,v74,0,1,1);
    v82 = v135;
    v13 = v134;
    v75 = v133;
    v70 = v38._8_8_ as u64;
    v83 = v38._8_8_ as *mut i64;
    if v38._0_8_ == 1 {
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v83,v169);
    }
    v1 = v169;
    if v74 != core::ptr::null_mut__ {
      memcpy(v169,SUB168(v91._0_16_,0),v74 as u64);
      v82 = v135;
      v13 = v134;
      v75 = v133;
      if 8 <= v74 { // branch-flip
        if 0x40 <= v74 { // branch-flip
          v78 = (v74 as u64 & 0xffffffffffffffc0) as *mut u64;
          v76 = v74 as u64 & 0xffffffffffffffc0;
          v79 = &mut v1[4];
          loop {
            *(&mut v79[-4] as *mut u8) = -(((*(&mut v79[-4] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[-4] as *mut u8);
            *((v79 as i64 + -0x1f) as *mut u8) = -(((*((v79 as i64 + -0x1f) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x1f) as *mut u8);
            *((v79 as i64 + -0x1e) as *mut u8) = -(((*((v79 as i64 + -0x1e) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x1e) as *mut u8);
            *((v79 as i64 + -0x1d) as *mut u8) = -(((*((v79 as i64 + -0x1d) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x1d) as *mut u8);
            *((v79 as i64 + -0x1c) as *mut u8) = -(((*((v79 as i64 + -0x1c) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x1c) as *mut u8);
            *((v79 as i64 + -0x1b) as *mut u8) = -(((*((v79 as i64 + -0x1b) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x1b) as *mut u8);
            *((v79 as i64 + -0x1a) as *mut u8) = -(((*((v79 as i64 + -0x1a) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x1a) as *mut u8);
            *((v79 as i64 + -0x19) as *mut u8) = -(((*((v79 as i64 + -0x19) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x19) as *mut u8);
            *(&mut v79[-3] as *mut u8) = -(((*(&mut v79[-3] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[-3] as *mut u8);
            *((v79 as i64 + -0x17) as *mut u8) = -(((*((v79 as i64 + -0x17) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x17) as *mut u8);
            *((v79 as i64 + -0x16) as *mut u8) = -(((*((v79 as i64 + -0x16) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x16) as *mut u8);
            *((v79 as i64 + -0x15) as *mut u8) = -(((*((v79 as i64 + -0x15) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x15) as *mut u8);
            *((v79 as i64 + -0x14) as *mut u8) = -(((*((v79 as i64 + -0x14) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x14) as *mut u8);
            *((v79 as i64 + -0x13) as *mut u8) = -(((*((v79 as i64 + -0x13) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x13) as *mut u8);
            *((v79 as i64 + -0x12) as *mut u8) = -(((*((v79 as i64 + -0x12) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x12) as *mut u8);
            *((v79 as i64 + -0x11) as *mut u8) = -(((*((v79 as i64 + -0x11) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0x11) as *mut u8);
            *(&mut v79[-2] as *mut u8) = -(((*(&mut v79[-2] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[-2] as *mut u8);
            *((v79 as i64 + -0xf) as *mut u8) = -(((*((v79 as i64 + -0xf) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0xf) as *mut u8);
            *((v79 as i64 + -0xe) as *mut u8) = -(((*((v79 as i64 + -0xe) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0xe) as *mut u8);
            *((v79 as i64 + -0xd) as *mut u8) = -(((*((v79 as i64 + -0xd) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0xd) as *mut u8);
            *((v79 as i64 + -0xc) as *mut u8) = -(((*((v79 as i64 + -0xc) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0xc) as *mut u8);
            *((v79 as i64 + -0xb) as *mut u8) = -(((*((v79 as i64 + -0xb) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -0xb) as *mut u8);
            *((v79 as i64 + -10) as *mut u8) = -(((*((v79 as i64 + -10) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -10) as *mut u8);
            *((v79 as i64 + -9) as *mut u8) = -(((*((v79 as i64 + -9) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -9) as *mut u8);
            *(&mut v79[-1] as *mut u8) = -(((*(&mut v79[-1] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[-1] as *mut u8);
            *((v79 as i64 + -7) as *mut u8) = -(((*((v79 as i64 + -7) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -7) as *mut u8);
            *((v79 as i64 + -6) as *mut u8) = -(((*((v79 as i64 + -6) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -6) as *mut u8);
            *((v79 as i64 + -5) as *mut u8) = -(((*((v79 as i64 + -5) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -5) as *mut u8);
            *((v79 as i64 + -4) as *mut u8) = -(((*((v79 as i64 + -4) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -4) as *mut u8);
            *((v79 as i64 + -3) as *mut u8) = -(((*((v79 as i64 + -3) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -3) as *mut u8);
            *((v79 as i64 + -2) as *mut u8) = -(((*((v79 as i64 + -2) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -2) as *mut u8);
            *((v79 as i64 + -1) as *mut u8) = -(((*((v79 as i64 + -1) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + -1) as *mut u8);
            v85 = &mut v79[8];
            *(v79 as *mut u8) = -(((*(v79 as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(v79 as *mut u8);
            *((v79 as i64 + 1) as *mut u8) = -(((*((v79 as i64 + 1) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 1) as *mut u8);
            *((v79 as i64 + 2) as *mut u8) = -(((*((v79 as i64 + 2) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 2) as *mut u8);
            *((v79 as i64 + 3) as *mut u8) = -(((*((v79 as i64 + 3) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 3) as *mut u8);
            *((v79 as i64 + 4) as *mut u8) = -(((*((v79 as i64 + 4) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 4) as *mut u8);
            *((v79 as i64 + 5) as *mut u8) = -(((*((v79 as i64 + 5) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 5) as *mut u8);
            *((v79 as i64 + 6) as *mut u8) = -(((*((v79 as i64 + 6) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 6) as *mut u8);
            *((v79 as i64 + 7) as *mut u8) = -(((*((v79 as i64 + 7) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 7) as *mut u8);
            *(&mut v79[1] as *mut u8) = -(((*(&mut v79[1] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[1] as *mut u8);
            *((v79 as i64 + 9) as *mut u8) = -(((*((v79 as i64 + 9) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 9) as *mut u8);
            *((v79 as i64 + 10) as *mut u8) = -(((*((v79 as i64 + 10) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 10) as *mut u8);
            *((v79 as i64 + 0xb) as *mut u8) = -(((*((v79 as i64 + 0xb) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0xb) as *mut u8);
            *((v79 as i64 + 0xc) as *mut u8) = -(((*((v79 as i64 + 0xc) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0xc) as *mut u8);
            *((v79 as i64 + 0xd) as *mut u8) = -(((*((v79 as i64 + 0xd) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0xd) as *mut u8);
            *((v79 as i64 + 0xe) as *mut u8) = -(((*((v79 as i64 + 0xe) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0xe) as *mut u8);
            *((v79 as i64 + 0xf) as *mut u8) = -(((*((v79 as i64 + 0xf) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0xf) as *mut u8);
            *(&mut v79[2] as *mut u8) = -(((*(&mut v79[2] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[2] as *mut u8);
            *((v79 as i64 + 0x11) as *mut u8) = -(((*((v79 as i64 + 0x11) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x11) as *mut u8);
            *((v79 as i64 + 0x12) as *mut u8) = -(((*((v79 as i64 + 0x12) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x12) as *mut u8);
            *((v79 as i64 + 0x13) as *mut u8) = -(((*((v79 as i64 + 0x13) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x13) as *mut u8);
            *((v79 as i64 + 0x14) as *mut u8) = -(((*((v79 as i64 + 0x14) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x14) as *mut u8);
            *((v79 as i64 + 0x15) as *mut u8) = -(((*((v79 as i64 + 0x15) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x15) as *mut u8);
            *((v79 as i64 + 0x16) as *mut u8) = -(((*((v79 as i64 + 0x16) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x16) as *mut u8);
            *((v79 as i64 + 0x17) as *mut u8) = -(((*((v79 as i64 + 0x17) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x17) as *mut u8);
            *(&mut v79[3] as *mut u8) = -(((*(&mut v79[3] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v79[3] as *mut u8);
            *((v79 as i64 + 0x19) as *mut u8) = -(((*((v79 as i64 + 0x19) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x19) as *mut u8);
            *((v79 as i64 + 0x1a) as *mut u8) = -(((*((v79 as i64 + 0x1a) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x1a) as *mut u8);
            *((v79 as i64 + 0x1b) as *mut u8) = -(((*((v79 as i64 + 0x1b) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x1b) as *mut u8);
            *((v79 as i64 + 0x1c) as *mut u8) = -(((*((v79 as i64 + 0x1c) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x1c) as *mut u8);
            *((v79 as i64 + 0x1d) as *mut u8) = -(((*((v79 as i64 + 0x1d) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x1d) as *mut u8);
            *((v79 as i64 + 0x1e) as *mut u8) = -(((*((v79 as i64 + 0x1e) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x1e) as *mut u8);
            *((v79 as i64 + 0x1f) as *mut u8) = -(((*((v79 as i64 + 0x1f) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v79 as i64 + 0x1f) as *mut u8);
            v76 -= 0x40;
            v79 = v85;
            if !(v76 != 0) {
              break;
            }
          }
          if v74 == v78 {
            /* kuna: unstructured goto to label_1026350f0 */ panic!("kuna: unstructured goto to label_1026350f0");
          }
          v79 = v78;
          if v74 as u64 & 0x38 == 0 {
            /* kuna: unstructured goto to label_1026350c4 */ panic!("kuna: unstructured goto to label_1026350c4");
          }
        }
        else {
          v79 = core::ptr::null_mut__;
        }
        v78 = (v74 as u64 & 0xfffffffffffffff8) as *mut u64;
        v84 = v79 as i64 - v78 as i64;
        v77 = (v1 as i64 + v79 as i64) as *mut u64;
        loop {
          v97 = *v77;
          v65 = ((v97 as u64) >> 8) as u8;
          v66 = ((v97 as u64) >> 0x10) as u8;
          v98 = ((v97 as u64) >> 0x18) as u8;
          v99 = ((v97 as u64) >> 0x20) as u8;
          v100 = ((v97 as u64) >> 0x28) as u8;
          v101 = ((v97 as u64) >> 0x30) as u8;
          v102 = ((v97 as u64) >> 0x38) as u8;
          v76 = CONCAT17(-(((v102 + 0xbf) as u8) < 0x1a),CONCAT16(-(((v101 + 0xbf) as u8) < 0x1a),CONCAT15(-(((v100 + 0xbf) as u8) < 0x1a),CONCAT14(-(((v99 + 0xbf) as u8) < 0x1a),CONCAT13(-(((v98 + 0xbf) as u8) < 0x1a),CONCAT12(-(((v66 + 0xbf) as u8) < 0x1a),CONCAT11(-(((v65 + 0xbf) as u8) < 0x1a),-(((v97 as u8 + 0xbf) as u8) < 0x1a)))))))) & 0x2020202020202020;
          v86 = &mut v77[1];
          *v77 = CONCAT17((v76 >> 0x38) as u8 | v102,CONCAT16((v76 >> 0x30) as u8 | v101,CONCAT15((v76 >> 0x28) as u8 | v100,CONCAT14((v76 >> 0x20) as u8 | v99,CONCAT13((v76 >> 0x18) as u8 | v98,CONCAT12((v76 >> 0x10) as u8 | v66,CONCAT11((v76 >> 8) as u8 | v65,v76 as u8 | v97 as u8)))))));
          v84 += 8;
          v77 = v86;
          if !(v84 != 0) {
            break;
          }
        }
        if v74 == v78 {
          /* kuna: unstructured goto to label_1026350f0 */ panic!("kuna: unstructured goto to label_1026350f0");
        }
      }
      else {
        v78 = core::ptr::null_mut__;
      }
// label_1026350c4:
      v84 = v74 as i64 - v78 as i64;
      v80 = (v1 as i64 + v78 as i64) as *mut u8;
      loop {
        v65 = 0x20;
        if 0x1a <= *v80 as u32 - 0x41 {
          v65 = 0;
        }
        v81 = &mut v80[1];
        *v80 = v65 | *v80;
        v84 -= 1;
        v80 = v81;
        if !(v84 != 0) {
          break;
        }
      }
    }
// label_1026350f0:
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    v47 = v70 as *mut i64;
    v152 = v1;
    v84 = *((a0 + 0x1728) as *mut i64);
    if v84 != -1 && *((a0 + 0x1738) as *mut *mut u64) == v74 { // branch-flip
      v67 = memcmp(*((a0 + 0x1730) as *mut *mut ()),v1,v74 as u64);
      v82 = v135;
      v13 = v134;
      v75 = v133;
      if v67 == 0 {
        if v70 as *mut i64 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v70,1);
          v82 = v135;
          v13 = v134;
          v75 = v133;
        }
        /* kuna: unstructured goto to label_1026351b0 */ panic!("kuna: unstructured goto to label_1026351b0");
      }
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v38,&mut v47);
      v82 = v135;
      v13 = v134;
      v75 = v133;
// label_102635160:
      v17 = v135._7_1_;
      v11 = v134._7_1_;
      v8 = v133._7_1_;
      v84 = *((a0 + 0x1728) as *mut i64);
      if v84 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1730) as *mut u64),v84,1);
        v82 = v135;
        v13 = v134;
        v75 = v133;
      }
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v38,&mut v47);
      v82 = v135;
      v13 = v134;
      v75 = v133;
      if v84 != -1 {
        /* kuna: unstructured goto to label_102635160 */ panic!("kuna: unstructured goto to label_102635160");
      }
    }
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    *((a0 + 0x1728) as *mut i64) = v38._0_8_;
    *((a0 + 0x1730) as *mut *mut u64) = v38._8_8_;
    *((a0 + 0x1738) as *mut *mut u64) = v169;
    v5._8_8_ = v152 as u64;
    v5._0_8_ = v47 as u64;
    v169 = v153;
    v65 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view13user_mentionsNtB6_10ThreadView24search_mentionable_users(a0,v38,a3);
    v82 = v135;
    v13 = v134;
    v75 = v133;
    *((a0 + 0x1879) as *mut u8) = v65;
  }
// label_1026351b0:
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  if *((a0 + 0x1879) as *mut u8) & 1 != 0 { // branch-flip
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread4user4UserENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8IpwkmZUuEM_11thread_view(v63,a0 + 0x1710);
    v82 = v135;
    v13 = v134;
    v75 = v133;
  }
  else {
    v63[0] = 0xffffffffffffffff;
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  v4._1_7_ = v145;
  v4[0] = v144;
  v4[8] = v146;
  v4._9_4_ = v147;
  v4._13_3_ = v148;
  v171 = ((v148 as [u8; 3]) >> 0x10) as u8;
  v170 = SUB167(v4._0_16_,8);
  v174 = v150 as *mut u8;
  v173 = ((v149 as u64) >> 0x38) as u8;
  v172 = v149 as [u8; 7];
  __RNvMs4_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_13MentionPicker3new(&mut v47,v89,v90,v107,v108,v62,v64,v63,*((a0 + 0x2610) as *mut u64),*((a0 + 0x2618) as *mut u64),v38);
  v90 = v135;
  v13 = v134;
  v75 = v133;
  if v54 & 1 == 0 {
    __RINvMs4_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB6_13MentionPicker14retain_matchesNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB1N_10ThreadView24update_mention_picker_insg_0EB1N_(&mut v47);
    v90 = v135;
    v13 = v134;
    v75 = v133;
  }
  if v66 & 1 == 0 {
    __RINvMs4_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB6_13MentionPicker14retain_matchesNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB1N_10ThreadView24update_mention_picker_insh_0EB1N_(&mut v47);
    v90 = v135;
    v13 = v134;
    v75 = v133;
  }
  if v2 != 0x2 {
    v69 = __RNvMs4_NtNtCs5yj3heXl1W2_12delta_common11thread_view14mention_pickerNtB5_13MentionPicker16is_category_menu(&mut v47);
    v90 = v135;
    v13 = v134;
    v75 = v133;
    if ((v106 ^ v69) & 1 == 0 && (v82 = (v153 as i64 - (v153 != core::ptr::null_mut__) as u64) as *mut u64, v105 <= v82)) {
      v82 = v105;
    }
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  v92 = *a1;
  v77 = a1[1] as *mut u64;
  v95 = a1[2];
  v96 = a1[3];
  v93 = a1[4];
  v94 = a1[5];
  v76 = a1[6];
  v175 = v157;
  v40 = v158;
  v176 = v159;
  v177._9_7_ = v162;
  v177[8] = v161;
  v177._0_8_ = v160 as u64;
  v38._8_8_ = v152;
  v38._0_8_ = v47 as u64;
  v169 = v153;
  v171 = ((v154 as u64) >> 0x38) as u8;
  v170 = SUB87(v154,0);
  v174 = SUB168(v155._0_16_,8);
  v173 = SUB161(v155._0_16_,7);
  v172 = SUB167(v155._0_16_,0);
  v61._0_16_ = v156._0_16_;
  __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19open_mention_picker(a0,&mut v46,v38,&mut v57,a3);
  v90 = v135;
  v13 = v134;
  v75 = v133;
  memcpy(v38,v37,0x210);
  v90 = v135;
  v13 = v134;
  v75 = v133;
  if *((a0 + 0x1b10) as *mut i64) != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(a0 + 0x1b88);
    v90 = v135;
    v13 = v134;
    v75 = v133;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8IpwkmZUuEM_11thread_view(a0 + 0x1ca0);
    v90 = v135;
    v13 = v134;
    v75 = v133;
    v84 = *((a0 + 0x1b28) as *mut i64);
    if (v84 != -1 && (v84 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1b30) as *mut u64),v84,1);
      v90 = v135;
      v13 = v134;
      v75 = v133;
    }
    v17 = v135._7_1_;
    v11 = v134._7_1_;
    v8 = v133._7_1_;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEENtNtNtB1A_3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(a0 + 0x1b10);
    v90 = v135;
    v13 = v134;
    v75 = v133;
    if *((a0 + 0x1b10) as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x1b18) as *mut u64),*((a0 + 0x1b10) as *mut i64) * 0x28,8);
      v90 = v135;
      v13 = v134;
      v75 = v133;
    }
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  memcpy((a0 + 0x1b10) as *mut (),v38,0x210);
  v90 = v135;
  v13 = v134;
  v75 = v133;
  if (v36 != -1 && (v36 == 3)) {
    (**((v116 + 0x20) as *mut *mut *const ()))(v119,v117,v118);
    v90 = v135;
    v13 = v134;
    v75 = v133;
  }
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  if v109 == 0 {
    return;
  }
  v75 = 1;
  v17 = v135._7_1_;
  v11 = v134._7_1_;
  v8 = v133._7_1_;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v107,v109,v75);
  return;
}