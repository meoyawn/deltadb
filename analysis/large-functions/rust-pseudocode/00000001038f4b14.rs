// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1038f4b14
// Symbol: __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme12refine_theme
// Demangled: delta_common::delta_theme::refine_theme

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme12refine_theme(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64, mut a3: u64) // return-dupe x2
{
  let mut v1: u32; // d1 | q1 | s1 | stack - 0x176c | stack - 0x1770 | w19 | w20 | w24
  let mut v2: u32; // d2 | q2 | s2 | w27
  let mut v3: u32; // d3 | q3 | s3 | w20
  let mut v4: u64; // x25
  let mut v5: u64; // stack - 0x3228 | x9
  let mut v6: u64; // x23
  let mut v7: u64; // x28
  let mut v8: u8; // stack - 0x32ac | w22 | w8
  let mut v9: [u8; 16]; // d0 | q1 | stack - 0x1758 | stack - 0x2bd0
  let mut v10: [u8; 16]; // q1 | stack - 0x22b0 | stack - 0x31f7 | stack - 0x31f8 | stack - 0xc27 | stack - 0xc28 | w8 | x1:x0
  let mut v11: [u8; 16]; // q1 | stack - 0xc27 | stack - 0xc28 | stack - 0xc2e | stack - 0xc2f | stack - 0xc30
  let mut v12: [u8; 16]; // q0 | stack - 0xc27 | stack - 0xc28 | stack - 0xc2e | stack - 0xc2f | stack - 0xc30
  let mut v13: [u8; 16]; // q2
  let mut v14: u32; // stack - 0x176c | w20
  let mut v15: *mut (); // stack - 0xf8 | x20
  let mut v16: u64; // d0 | stack - 0x3200 | stack - 0xc30 | x19 | x8
  let mut v17: [u8; 344]; // stack - 0x31b8
  let mut v18: u8; // stack - 0xc30 | w8
  let mut v19: u8; // stack - 0x31f8 | w8
  let mut v20: *mut i64; // d0 | stack - 0x1768 | stack - 0x1770 | stack - 0x22b0 | stack - 0x3298 | stack - 0xc30 | w19 | w20 | x20 | x8 | x9
  let mut v21: u32; // stack - 0x1770 | stack - 0x22b0 | w19 | w20 | w27 | w28
  let mut v22: *mut *const (); // d1 | stack - 0x1760 | stack - 0x22a0 | x11 | x8
  let mut v23: [u8; 824]; // stack - 0x2f08
  let mut v24: i32; // stack - 0x1770 | stack - 0x2f18 | w19
  let mut v25: u64; // d0 | stack - 0x1758 | stack - 0x2bd0 | x8
  let mut v26: u32; // stack - 0x22a8
  let mut v27: [u8; 2308]; // stack - 0x2bb4
  let mut v28: u32; // stack - 0x22a0
  let mut v29: i64; // stack - 0x100 | x25 | x8
  let mut v30: *mut i64; // d0 | stack - 0xa8 | stack - 0xb0 | stack - 0xd0 | x0 | x1
  let mut v31: *mut *const (); // q1 | stack - 0x1758 | stack - 0x2298 | stack - 0x22a0 | stack - 0x31e8 | stack - 0x98 | stack - 0xc18 | x23 | x8
  let mut v32: *mut i64; // d0 | stack - 0xb0 | stack - 0xd0
  let mut v33: u64; // stack - 0x3210 | x1
  let mut v34: *mut i64; // stack - 0xd8 | x0 | x23
  let mut v35: [u8; 17]; // stack - 0x71
  let mut v36: *mut i64; // stack - 0xe8 | x0 | x21 | x24
  let mut v37: *mut u64; // x0 | x20 | x9
  let mut v38: u64; // stack - 0x3230 | x0
  let mut v39: *mut i64; // stack - 0x1768 | stack - 0x1770 | stack - 0x22a8 | stack - 0x3298 | stack - 0xa8 | stack - 0xb0 | stack - 0xe8 | x0 | x20 | x21 | x24 | x8
  let mut v40: *mut i64; // x0 | x21 | x23 | x24
  let mut v41: i64; // stack - 0x100 | stack - 0xa0 | stack - 0xe0 | stack - 0xf0 | tmp_ldxn | x0 | x1 | x19 | x22 | x25 | x8 | x9
  let mut v42: u64; // stack - 0x22a8 | stack - 0xc28 | x0 | x1 | x20
  let mut v43: u64; // stack - 0x3220 | x2 | x8
  let mut v44: u32; // stack - 0x22b0 | w28 | w8
  let mut v45: u32; // w8
  let mut v46: u64; // stack - 0x1750 | stack - 0x3218 | x8 | x9
  let mut v47: *mut *const (); // stack - 0x1758 | stack - 0x1760 | x8
  let mut v48: *mut [u8; 16]; // x8
  let mut v49: u64; // d2 | q0 | stack - 0x2bc0 | x19 | x28 | x8 | x9
  let mut v50: *mut *mut i64; // stack - 0xc20 | x9
  let mut v51: *mut i64; // x10
  let mut v52: *mut i64; // x10
  let mut v53: *mut *const (); // x11
  let mut v54: *mut *const (); // x11
  let mut v55: u32; // stack - 0x22b0 | w20
  let mut v56: i64; // x0 | x22 | x24 | x8
  let mut v57: *mut u8; // x1 | x23
  let mut v58: *mut *const (); // stack - 0x1738 | stack - 0xc18 | x23
  let mut v59: i64; // x21 | x25
  let mut v60: u8; // stack - 0xc2f | w26
  let mut v61: u32; // stack - 0x1770 | stack - 0x22b0 | w19 | w27
  let mut v62: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v63: [u8; 16]; // b1 | d0 | d1 | d3 | h1 | q0 | s0 | s1 | stack - 0x22a0 | stack - 0x22a4 | stack - 0x3240 | stack - 0x3250 | stack - 0x3260 | stack - 0x3270 | stack - 0x3280 | stack - 0x3290
  let mut v64: [u8; 16]; // b2 | d0 | d2 | d5 | h2 | q0 | q1 | s0 | s2 | stack - 0x22a0 | stack - 0x22a4 | stack - 0x3240 | stack - 0x3250 | stack - 0x3260 | stack - 0x3270 | stack - 0x3280 | stack - 0x3290
  let mut v65: [u8; 16]; // b3 | d0 | d3 | d7 | h3 | q0 | q2 | s0 | s3 | stack - 0x22a0 | stack - 0x22a4 | stack - 0x3240 | stack - 0x3250 | stack - 0x3260 | stack - 0x3270 | stack - 0x3280 | stack - 0x3290
  let mut v66: i64; // d0 | x19 | x20
  let mut v67: [u8; 16]; // q0
  let mut v68: [u8; 16]; // q0
  let mut v69: u8; // b1 | b2 | b3 | d1 | d2 | d3 | q1 | q2 | q3
  let mut v70: [u8; 16]; // b1 | d1 | h1 | q1 | s1
  let mut v71: u8; // d1 | d2 | d3 | h1 | h2 | h3 | q1 | q2 | q3
  let mut v72: u8; // d1 | d2 | d3 | q1 | q2 | q3 | s1 | s2 | s3
  let mut v73: u8; // d1 | d2 | d3 | q1 | q2 | q3 | s1 | s2 | s3
  let mut v74: [u8; 16]; // b2 | d2 | h2 | q2 | s2
  let mut v75: u64; // d4
  let mut v76: u64; // d6
  let mut v77: [u8; 16]; // b2 | d2 | d7 | h2 | q0 | s2 | stack - 0x22a8 | stack - 0x22ac | stack - 0x3240 | stack - 0x3250 | stack - 0x3260 | stack - 0x3270 | stack - 0x3280 | stack - 0x3290
  let mut v78: [u8; 16]; // b1 | d1 | d6 | h1 | q0 | s1 | stack - 0x22a8 | stack - 0x22ac | stack - 0x3240 | stack - 0x3250 | stack - 0x3260 | stack - 0x3270 | stack - 0x3280 | stack - 0x3290
  let mut v79: [u8; 16]; // b0 | d0 | d4 | h0 | q0 | s0 | stack - 0x22a8 | stack - 0x22ac | stack - 0x3240 | stack - 0x3250 | stack - 0x3260 | stack - 0x3270 | stack - 0x3280 | stack - 0x3290
  let mut v80: u64; // stack - 0x3208 | x2
  let mut v81: [u8; 7]; // stack - 0x31f7
  let mut v82: *mut *const (); // d1 | stack - 0x31f0
  let mut v83: *mut *const (); // q1 | stack - 0x31e8
  let mut v84: [u8; 16]; // q0 | stack - 0x31e0
  let mut v85: *mut *const (); // stack - 0x31d0
  let mut v86: *mut *const (); // stack - 0x31c8
  let mut v87: u64; // stack - 0x31c0 | x8
  let mut v88: u64; // stack - 0x3060
  let mut v89: u32; // stack - 0x176c | stack - 0x2f14 | w20
  let mut v90: *mut i64; // stack - 0x1768 | stack - 0x2f10 | x0 | x21
  let mut v91: i64; // d0 | q0 | stack - 0x1750 | stack - 0x2bc8 | x8 | x9
  let mut v92: u64; // q0 | stack - 0x1748 | stack - 0x2bc0 | x28 | x8
  let mut v93: i32; // stack - 0x176c | stack - 0x22ac | w20
  let mut v94: u32; // stack - 0x22a4
  let mut v95: u32; // stack - 0x229c
  let mut v96: *mut *const (); // q1 | stack - 0x1758 | stack - 0x2298 | stack - 0xc18
  let mut v97: u64; // d0 | stack - 0x1750 | stack - 0x2290 | stack - 0xc10
  let mut v98: *mut *const (); // q0 | stack - 0x1748 | stack - 0x2288 | stack - 0xc08
  let mut v99: *mut *const (); // d1 | stack - 0x1740 | stack - 0x2280 | stack - 0xc00 | x8
  let mut v100: *mut *const (); // d0 | q1 | stack - 0x2278 | stack - 0x31c8 | stack - 0xbf8
  let mut v101: u64; // q0 | stack - 0x2270 | stack - 0x31c0 | stack - 0xbf0 | x8
  let mut v102: u64; // stack - 0x2060
  let mut v103: *mut i64; // q0 | stack - 0x1768 | stack - 0x1770 | stack - 0x22a8 | stack - 0x3298 | stack - 0xc28 | x0 | x10 | x20 | x21 | x8
  let mut v104: *mut *const (); // q1 | stack - 0x1758 | stack - 0x2298 | stack - 0xc18 | x11 | x8
  let mut v105: u64; // d0 | q0 | stack - 0x1750 | stack - 0x2290 | stack - 0x2bc8 | stack - 0x3218 | stack - 0xc10 | x12 | x8 | x9
  let mut v106: *mut *const (); // q0 | stack - 0x1748 | stack - 0x2288 | stack - 0xc08 | x13
  let mut v107: *mut *const (); // stack - 0x1740 | stack - 0x2280 | stack - 0xc00 | x12 | x8
  let mut v108: *mut *const (); // d0 | stack - 0x1738 | stack - 0x2278 | stack - 0xbf8 | stack - 0xc18 | x23
  let mut v109: u64; // q0 | stack - 0x1730 | stack - 0x2270 | stack - 0xbf0 | x8
  let mut v110: u64; // stack - 0x1060
  let mut v111: u8; // stack - 0xc2f | w26
  let mut v112: [u8; 6]; // stack - 0xc2e
  let mut v113: u8; // stack - 0x31f8 | stack - 0xc28 | w8
  let mut v114: [u8; 7]; // stack - 0x31f7 | stack - 0xc27
  let mut v115: *mut *mut i64; // d1 | q0 | stack - 0xa0 | stack - 0xc20 | x25 | x8 | x9
  let mut v116: [u8; 16]; // d0 | q0 | q2 | stack - 0x1750 | stack - 0x2290 | stack - 0x31e0 | stack - 0x90 | stack - 0xc10 | x1
  let mut v117: *mut *const (); // d1 | stack - 0x1740 | stack - 0x2280 | stack - 0x31d0 | stack - 0xc00 | x8
  let mut v118: *mut *const (); // d0 | q1 | stack - 0x31c8 | stack - 0xbf8
  let mut v119: u64; // q0 | stack - 0x31c0 | stack - 0xbf0 | x8
  let mut v120: *mut (); // stack - 0xf8 | x20
  let mut v121: i64; // stack - 0xf0 | x19 | x22
  let mut v122: i64; // stack - 0xe0 | stack - 0xf0 | x1 | x19 | x22
  let mut v123: *mut i64; // q0 | stack - 0xa8 | stack - 0xc8
  let mut v124: i64; // stack - 0xc0
  let mut v125: *mut i64; // q0 | stack - 0xa8 | stack - 0xb0 | stack - 0xc8 | x0
  let mut v126: i64; // stack - 0xa0 | x8
  let mut v127: *mut *const (); // stack - 0x98 | stack - 0xc18 | x9
  let mut v128: u64; // stack - 0x90
  let mut v129: *mut *const (); // stack - 0x88 | x8
  
  v110 = 0;
  v102 = 0;
  v88 = 0;
  v8 = *(&mut a1[0xc] as *mut u8);
  v33 = a2;
  v80 = a3;
  __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1q_EE9from_iterINtNtNtB2e_8adapters3map3MapNtNtB1u_3map4IterNCNvNtCs5yj3heXl1W2_12delta_common11delta_theme12refine_theme0EEB4g_(&mut v16,a1[4],a1[4] + a1[5] * 0x68);
  if v8 != 1 { // branch-flip
    __RNvMNtNtCsl6pDUPZQ0oq_5theme6styles6statusNtB2_12StatusColors5light(v17);
  }
  else {
    __RNvMNtNtCsl6pDUPZQ0oq_5theme6styles6statusNtB2_12StatusColors4dark(v17);
  }
  v49 = v16 ^ 0x8000000000000000;
  if 0 <= (v16 as i64) {
    v49 = 5;
  }
  if 3 <= (v49 as i64) { // branch-flip
    if v49 == 3 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18 as u64 | 8,&mut v19);
      v49 = 0x8000000000000003;
      v112 = -0x800000000000;
      v111 = 0;
      v18 = 3;
      v46 = 3;
      /* kuna: unstructured goto to label_1038f4d38 */ panic!("kuna: unstructured goto to label_1038f4d38");
    }
    if v49 != 4 {
      v97 = SUB168(dat_1097097e8,8);
      v96 = SUB168(dat_1097097e8,0);
      v99 = SUB168(dat_1097097f8,8);
      v98 = SUB168(dat_1097097f8,0);
      v93 = 0;
      v21 = 0;
      v94 = 0;
      v26 = 8;
      v95 = 0;
      v28 = 0;
      __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs5yj3heXl1W2_12delta_common(&mut v21,&mut v16);
      v115 = CONCAT44(v95,v28) as *mut *const ();
      v31 = v96;
      v112 = (CONCAT44(v93,v21) >> 0x10) as [u8; 6];
      v111 = (v21 >> 8) as u8;
      v18 = v21 as u8;
      v114 = (CONCAT44(v94,v26) >> 8) as [u8; 7];
      v113 = v26 as u8;
      v116._8_8_ = v98 as u64;
      v116._0_8_ = v97;
      v117 = v99;
      v119 = v87;
      v118 = v86;
      v49 = CONCAT62(v112,v21 as i16);
      if v93 <= -1 {
        v46 = v49 ^ 0x8000000000000000;
        if v46 != 4 {
          /* kuna: unstructured goto to label_1038f4d38 */ panic!("kuna: unstructured goto to label_1038f4d38");
        }
        /* kuna: unstructured goto to label_1038f4c9c */ panic!("kuna: unstructured goto to label_1038f4c9c");
      }
      /* kuna: unstructured goto to label_1038f4d40 */ panic!("kuna: unstructured goto to label_1038f4d40");
    }
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs5yj3heXl1W2_12delta_common(&mut v18 as u64 | 8,&mut v19);
    v49 = 0x8000000000000004;
    v112 = -0x800000000000;
    v111 = 0;
    v18 = 4;
// label_1038f4c9c:
    v94 = ((v115 as u64) >> 0x20) as u32;
    v26 = SUB84(v115,0);
    v93 = ((v114 as [u8; 7]) >> 0x18) as i32;
    v21 = CONCAT71(v114,v113) as u32;
    v95 = ((v31 as u64) >> 0x20) as u32;
    v28 = SUB84(v31,0);
    __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvNtNtCsl6pDUPZQ0oq_5theme6styles6status1__NtBZ_22StatusColorsRefinementNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorECs5yj3heXl1W2_12delta_common(&mut v20,&mut v21);
// label_1038f4cc0:
    if (v49 as i64) < 0 {
// label_1038f4d80:
      if v49 != 0x8000000000000004 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v18);
      }
    }
  }
  else {
    if v49 != 0 { // branch-flip
      if v49 != 1 { // branch-flip
        v115 = v82 as *mut *mut i64;
        v114 = v81;
        v113 = v19;
        v49 = 0x8000000000000002;
        v112 = -0x800000000000;
        v111 = 0;
        v18 = 2;
        v46 = 2;
      }
      else {
        v113 = v19;
        v49 = 0x8000000000000001;
        v112 = -0x800000000000;
        v111 = 0;
        v18 = 1;
        v46 = 1;
      }
    }
    else {
      v49 = 0x8000000000000000;
      v112 = -0x800000000000;
      v111 = 0;
      v18 = 0;
      v46 = 0;
    }
// label_1038f4d38:
    if v46 == 5 {
// label_1038f4d40:
      v97 = v116._0_8_;
      v98 = v116._8_8_ as *mut *const ();
      v99 = v117;
      v100 = v118;
      v101 = v119;
      v42 = CONCAT62(v112,CONCAT11(v111,v18));
      v10[8] = v113;
      v10._0_8_ = v42;
      v10._9_7_ = v114;
      v96 = v31;
      v95 = ((v115 as u64) >> 0x20) as u32;
      v28 = SUB84(v115,0);
      v94 = ((v114 as [u8; 7]) >> 0x18) as u32;
      v26 = SUB164(v10._0_16_,8);
      v93 = ((v112 as [u8; 6]) >> 0x10) as i32;
      v21 = v42 as u32;
      __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtNtCsl6pDUPZQ0oq_5theme6styles6status1__NtB2W_22StatusColorsRefinementNtB1P_11Deserialize11deserialize9___VisitorECs5yj3heXl1W2_12delta_common(&mut v20,&mut v21);
      /* kuna: unstructured goto to label_1038f4cc0 */ panic!("kuna: unstructured goto to label_1038f4cc0");
    }
    v103 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECs5yj3heXl1W2_12delta_common(&mut v18,v35,0x1097595a0) as *mut i64;
    v20 = CONCAT44(v20._4_4_,2) as *mut i64;
    v49 = CONCAT62(v112,CONCAT11(v111,v18));
    if v112 <= -1 {
      /* kuna: unstructured goto to label_1038f4d80 */ panic!("kuna: unstructured goto to label_1038f4d80");
    }
  }
  v39 = v103;
  v1 = v20 as i32;
  if v20 as i32 != 2 { // branch-flip
    v14 = v20._4_4_;
    memcpy(&mut v21,&mut v22,0x338);
    v24 = v1;
    v89 = v14;
    v90 = v39;
    memcpy(v23,&mut v21,0x338);
    __RNvNtCsl6pDUPZQ0oq_5theme15fallback_themes27apply_status_color_defaults(&mut v24);
    __RNvXs_NtNtCsl6pDUPZQ0oq_5theme6styles6statusNtB4_12StatusColorsNtCs1tNX9xU598j_10refineable10Refineable6refine(v17,&mut v24);
    if v8 != 0 {
      __RNvMs_NtNtCsl6pDUPZQ0oq_5theme6styles7playersNtB4_12PlayerColors4dark(&mut v25);
      v37 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECs5yj3heXl1W2_12delta_common(&mut a1[3],0x108291144,7) as *mut u64;
      v65._0_16_ = v67;
      if v37 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1038f4e28 */ panic!("kuna: unstructured goto to label_1038f4e28");
      }
// label_1038f4e84:
      v41 = 0;
      v47 = core::ptr::null_mut__;
      v39 = 0x8 as *mut i64;
// label_1038f4fe4:
      v104 = &mut v39[v41 * 9] as *mut *const ();
      v105 = 0;
      v20 = v39;
      v103 = v39;
      v22 = v47;
      if v41 != 0 {
        v56 = *v39;
        if v56 != -2 { // branch-flip
          v59 = 0;
          v66 = 0;
          v49 = 1;
          v77._0_16_ = v65._0_16_;
          v64._0_16_ = v65._0_16_;
          v78._0_16_ = v65._0_16_;
          v63._0_16_ = v65._0_16_;
          v79._0_16_ = v65._0_16_;
          loop {
            v46 = v49;
            v38 = *((v39 as i64 + v66 + 8) as *mut u64);
            v4 = *((v39 as i64 + v66 + 0x18) as *mut i64);
            v5 = *((v39 as i64 + v66 + 0x20) as *mut u64);
            v42 = *((v39 as i64 + v66 + 0x28) as *mut u64);
            v6 = *((v39 as i64 + v66 + 0x30) as *mut i64);
            v43 = *((v39 as i64 + v66 + 0x38) as *mut u64);
            v7 = *((v39 as i64 + v66 + 0x40) as *mut u64);
            if v56 != -1 { // branch-flip
              __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(&mut v21,v38,*((v39 as i64 + v66 + 0x10) as *mut u64));
              v61 = v21;
              if v21 & 1 != 0 { // branch-flip
                __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v26);
              }
              else {
                v79._4_4_ = v26;
                v79._0_4_ = v93;
                v79._8_8_ = 0;
                v63._4_4_ = v28;
                v63._0_4_ = v94;
                v63._8_8_ = 0;
              }
              v61 ^= 1;
              if v4 != -1 {
                /* kuna: unstructured goto to label_1038f518c */ panic!("kuna: unstructured goto to label_1038f518c");
              }
// label_1038f50b4:
              v55 = 0;
// label_1038f50bc:
              if v6 != -1 {
                /* kuna: unstructured goto to label_1038f51e4 */ panic!("kuna: unstructured goto to label_1038f51e4");
              }
// label_1038f50c0:
              v44 = 0;
              v45 = 0;
              if v92 <= v46 - 1 {
                /* kuna: unstructured goto to label_1038f50d8 */ panic!("kuna: unstructured goto to label_1038f50d8");
              }
// label_1038f523c:
              v37 = (v91 + v59) as *mut u64;
              v49 = CONCAT44(-((v61 != 0) as u32),-((v61 != 0) as u32));
              v75 = CONCAT44(-((v55 != 0) as u32),-((v55 != 0) as u32));
              v76 = CONCAT44(-((v45 != 0) as u32),-((v45 != 0) as u32));
              *v37 = *v37 ^ (*v37 ^ v79._0_8_) & v49;
              v37[1] = v37[1] ^ (v37[1] ^ v63._0_8_) & v49;
              v37[2] = v37[2] ^ (v37[2] ^ v78._0_8_) & v75;
              v37[3] = v37[3] ^ (v37[3] ^ v64._0_8_) & v75;
              v37[4] = v37[4] ^ (v37[4] ^ v77._0_8_) & v76;
              v37[5] = v37[5] ^ (v37[5] ^ v65._0_8_) & v76;
            }
            else {
              v61 = 0;
              if v4 == -1 {
                /* kuna: unstructured goto to label_1038f50b4 */ panic!("kuna: unstructured goto to label_1038f50b4");
              }
// label_1038f518c:
              __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(&mut v21,v5,v42);
              v55 = v21;
              if v21 & 1 == 0 {
                v78._4_4_ = v26;
                v78._0_4_ = v93;
                v78._8_8_ = 0;
                v64._4_4_ = v28;
                v64._0_4_ = v94;
                v64._8_8_ = 0;
                v55 = v21 ^ 1;
                /* kuna: unstructured goto to label_1038f50bc */ panic!("kuna: unstructured goto to label_1038f50bc");
              }
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v26);
              v55 ^= 1;
              if v6 == -1 {
                /* kuna: unstructured goto to label_1038f50c0 */ panic!("kuna: unstructured goto to label_1038f50c0");
              }
// label_1038f51e4:
              __RNvNtCsl6pDUPZQ0oq_5theme6schema15try_parse_color(&mut v21,v43,v7);
              v44 = v21;
              if v21 & 1 != 0 { // branch-flip
                __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v26);
              }
              else {
                v77._4_4_ = v26;
                v77._0_4_ = v93;
                v77._8_8_ = 0;
                v65._4_4_ = v28;
                v65._0_4_ = v94;
                v65._8_8_ = 0;
              }
              v44 ^= 1;
              v45 = v44;
              if v46 - 1 < v92 {
                /* kuna: unstructured goto to label_1038f523c */ panic!("kuna: unstructured goto to label_1038f523c");
              }
// label_1038f50d8:
              v49 = v92;
              v1 = -((v61 != 0) as u32);
              v2 = -((v55 != 0) as u32);
              v3 = -((v44 != 0) as u32);
              if v92 == v25 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtNtCsl6pDUPZQ0oq_5theme6styles7players11PlayerColorE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v25);
              }
              v69 = v1 as u8;
              v62[0] = v79[0] & v69;
              v71 = (v1 >> 8) as u8;
              v62[1] = v79[1] & v71;
              v72 = (v1 >> 0x10) as u8;
              v62[2] = v79[2] & v72;
              v73 = (v1 >> 0x18) as u8;
              v62[3] = v79[3] & v73;
              v62[4] = v79[4] & v69;
              v62[5] = v79[5] & v71;
              v62[6] = v79[6] & v72;
              v62[7] = v79[7] & v73;
              v62[8] = v63[0] & v69;
              v62[9] = v63[1] & v71;
              v62[10] = v63[2] & v72;
              v62[0xb] = v63[3] & v73;
              v62[0xc] = v63[4] & v69;
              v62[0xd] = v63[5] & v71;
              v62[0xe] = v63[6] & v72;
              v62[0xf] = v63[7] & v73;
              v69 = v2 as u8;
              v70[0] = v78[0] & v69;
              v71 = (v2 >> 8) as u8;
              v70[1] = v78[1] & v71;
              v72 = (v2 >> 0x10) as u8;
              v70[2] = v78[2] & v72;
              v73 = (v2 >> 0x18) as u8;
              v70[3] = v78[3] & v73;
              v70[4] = v78[4] & v69;
              v70[5] = v78[5] & v71;
              v70[6] = v78[6] & v72;
              v70[7] = v78[7] & v73;
              v70[8] = v64[0] & v69;
              v70[9] = v64[1] & v71;
              v70[10] = v64[2] & v72;
              v70[0xb] = v64[3] & v73;
              v70[0xc] = v64[4] & v69;
              v70[0xd] = v64[5] & v71;
              v70[0xe] = v64[6] & v72;
              v70[0xf] = v64[7] & v73;
              v69 = v3 as u8;
              v74[0] = v77[0] & v69;
              v71 = (v3 >> 8) as u8;
              v74[1] = v77[1] & v71;
              v72 = (v3 >> 0x10) as u8;
              v74[2] = v77[2] & v72;
              v73 = (v3 >> 0x18) as u8;
              v74[3] = v77[3] & v73;
              v74[4] = v77[4] & v69;
              v74[5] = v77[5] & v71;
              v74[6] = v77[6] & v72;
              v74[7] = v77[7] & v73;
              v74[8] = v65[0] & v69;
              v74[9] = v65[1] & v71;
              v74[10] = v65[2] & v72;
              v74[0xb] = v65[3] & v73;
              v74[0xc] = v65[4] & v69;
              v74[0xd] = v65[5] & v71;
              v74[0xe] = v65[6] & v72;
              v74[0xf] = v65[7] & v73;
              v48 = (v91 + v49 * 0x30) as *mut [u8; 16];
              *v48 = v62._0_16_;
              v48[1] = v70._0_16_;
              v48[2] = v74._0_16_;
              v92 = v49 + 1;
            }
            if ((v56 - 1) as u64) <= 0xfffffffffffffffd {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v56,1);
            }
            if ((v4 - 1) as u64) < 0xfffffffffffffffe {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4,1);
            }
            if ((v6 - 1) as u64) <= 0xfffffffffffffffd {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v6,1);
            }
            if v41 * 0x48 + -0x48 == v66 {
              break;
            }
            v56 = *((v39 as i64 + v66 + 0x48) as *mut i64);
            v66 += 0x48;
            v59 += 0x30;
            v49 = v46 + 1;
            if !(v56 != -2) {
              break;
            }
          }
          v39 = (v39 as i64 + v66) as *mut i64;
        }
        else {
          v46 = 0;
        }
        v103 = &mut v39[9];
        v105 = v46;
      }
      v57 = &mut v18;
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCs5yj3heXl1W2_12delta_common11delta_theme19PlayerColorDocumentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v20);
      if v8 != 0 { // branch-flip
        __RNvMNtCsl6pDUPZQ0oq_5theme14default_colorsNtNtNtB4_6styles6colors11ThemeColors4dark(v27);
      }
      else {
        __RNvMNtCsl6pDUPZQ0oq_5theme14default_colorsNtNtNtB4_6styles6colors11ThemeColors5light(v27);
      }
      v112 = (v16 >> 0x10) as [u8; 6];
      v111 = (v16 >> 8) as u8;
      v18 = v16 as u8;
      v114 = v81;
      v113 = v19;
      v115 = v82 as *mut *mut i64;
      v31 = v83;
      v116._0_16_ = v84._0_16_;
      v118 = v86;
      v117 = v85;
      v119 = v87;
      v49 = v16 ^ 0x8000000000000000;
      if 0 <= (v16 as i64) {
        v49 = 5;
      }
      if v49 != 4 { // branch-flip
        if v49 == 5 {
          __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtNtCsl6pDUPZQ0oq_5theme6styles6colors1__NtB2W_21ThemeColorsRefinementNtB1P_11Deserialize11deserialize9___VisitorECs5yj3heXl1W2_12delta_common(&mut v20,&mut v16);
          /* kuna: unstructured goto to label_1038f53f8 */ panic!("kuna: unstructured goto to label_1038f53f8");
        }
        v103 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECs5yj3heXl1W2_12delta_common(&mut v18,v35,0x109759580) as *mut i64;
        v20 = CONCAT44(v20._4_4_,2) as *mut i64;
        v16 = CONCAT62(v112,CONCAT11(v111,v18));
        if v112 < 0 {
          /* kuna: unstructured goto to label_1038f53fc */ panic!("kuna: unstructured goto to label_1038f53fc");
        }
      }
      else {
        __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvNtNtCsl6pDUPZQ0oq_5theme6styles6colors1__NtBZ_21ThemeColorsRefinementNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorECs5yj3heXl1W2_12delta_common(&mut v20,&mut v19);
// label_1038f53f8:
        if (v16 as i64) <= -1 {
// label_1038f53fc:
          if v16 != 0x8000000000000004 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v18);
          }
        }
      }
      v39 = v103;
      v61 = v20 as u32;
      if v20 as u32 != 2 { // branch-flip
        v1 = v20._4_4_;
        memcpy(&mut v18,&mut v22,0xb30);
        v21 = v61;
        v93 = v1;
        v94 = ((v39 as u64) >> 0x20) as u32;
        v26 = SUB84(v39,0);
        memcpy(&mut v28,&mut v18,0xb30);
        __RNvNtCsl6pDUPZQ0oq_5theme15fallback_themes26apply_theme_color_defaults(&mut v21,&mut v25);
        __RNvXs_NtNtCsl6pDUPZQ0oq_5theme6styles6colorsNtB4_11ThemeColorsNtCs1tNX9xU598j_10refineable10Refineable6refine(v27,&mut v21);
        v37 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECs5yj3heXl1W2_12delta_common(&mut a1[3],0x108291180,7) as *mut u64;
        if v37 != core::ptr::null_mut__ {
          v49 = *v37 ^ 0x8000000000000000;
          if 0 <= (*v37 as i64) {
            v49 = 5;
          }
          if 3 <= (v49 as i64) { // branch-flip
            if v49 != 3 { // branch-flip
              if v49 != 4 { // branch-flip
                v105 = SUB168(dat_1097097e8,8);
                v104 = SUB168(dat_1097097e8,0);
                v107 = SUB168(dat_1097097f8,8);
                v106 = SUB168(dat_1097097f8,0);
                v20 = core::ptr::null_mut__;
                v103 = 0x8 as *mut i64;
                v22 = core::ptr::null_mut__;
                __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs5yj3heXl1W2_12delta_common(&mut v20,v37);
                v112 = ((v20 as u64) >> 0x10) as [u8; 6];
                v111 = ((v20 as u64) >> 8) as u8;
                v18 = v20 as u8;
                v114 = ((v103 as u64) >> 8) as [u8; 7];
                v113 = SUB81(v103,0);
                v115 = v22 as *mut *mut i64;
                v31 = v104;
                v116._8_8_ = v106 as u64;
                v116._0_8_ = v105;
                v117 = v107;
                v118 = v37[7] as *mut *const ();
                v119 = v37[8];
              }
              else {
                __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs5yj3heXl1W2_12delta_common(&mut v18 as u64 | 8,&mut v37[1]);
                v112 = -0x800000000000;
                v111 = 0;
                v18 = 4;
              }
            }
            else {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18 as u64 | 8,&mut v37[1]);
              v112 = -0x800000000000;
              v111 = 0;
              v18 = 3;
            }
          }
          else if v49 != 0 { // branch-flip
            if v49 != 1 { // branch-flip
              v115 = v37[2] as *mut *const ();
              v114 = (v37[1] >> 8) as [u8; 7];
              v113 = v37[1] as u8;
              v112 = -0x800000000000;
              v111 = 0;
              v18 = 2;
            }
            else {
              v113 = *(&mut v37[1] as *mut u8);
              v112 = -0x800000000000;
              v111 = 0;
              v18 = 1;
            }
          }
          else {
            v112 = -0x800000000000;
            v111 = 0;
            v18 = 0;
          }
          v20 = CONCAT62(v112,CONCAT11(v111,v18)) as *mut i64;
          v103 = CONCAT71(v114,v113) as *mut i64;
          v22 = v115 as *mut *const ();
          v104 = v31;
          v106 = SUB168(v116._0_16_,8);
          v105 = SUB168(v116._0_16_,0);
          v108 = v118;
          v107 = v117;
          v109 = v119;
          if v20 != 0x8000000000000004 as *mut i64 { // branch-flip
            v42 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECs5yj3heXl1W2_12delta_common(&mut v20,v35,0x109759460);
            v114 = ((v42 as u64) >> 8) as [u8; 7];
            v113 = v42 as u8;
            if v20 != 0x8000000000000004 as *mut i64 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v20);
            }
            v39 = CONCAT71(v114,v113) as *mut i64;
          }
          else {
            __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayINtNvXsh_NtNtCslyhr8wrNgdB_10serde_core2de5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB13_11Deserialize11deserialize10VecVisitorNtNtB1J_6string6StringEECs5yj3heXl1W2_12delta_common(&mut v18,&mut v20 as u64 | 8);
            v41 = CONCAT62(v112,CONCAT11(v111,v18));
            v39 = CONCAT71(v114,v113) as *mut i64;
            if 2 <= v41 + 2 {
              v50 = v115;
              /* kuna: unstructured goto to label_1038f5644 */ panic!("kuna: unstructured goto to label_1038f5644");
            }
          }
          v42 = 0x108291187;
          v43 = 0x1b;
          /* kuna: unstructured goto to label_1038f5d3c */ panic!("kuna: unstructured goto to label_1038f5d3c");
        }
        v50 = core::ptr::null_mut__;
        v41 = 0;
        v39 = 0x8 as *mut i64;
// label_1038f5644:
        v127 = &mut v39[v50 as i64 * 3] as *mut *const ();
        v30 = v39;
        v125 = v39;
        v126 = v41;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCsknDSj2gI8Pz_4gpui5color4HslaEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB4_9into_iter8IntoIterNtNtB6_6string6StringENCNvNtCs5yj3heXl1W2_12delta_common11delta_theme12refine_themes_0EE9from_iterB3Z_(&mut v29,&mut v30);
        if v121 != 0 { // branch-flip
          v15 = v120;
          v41 = v29;
          v10._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(4,v121 << 4);
          v57 = SUB168(v10._0_16_,8);
          v40 = SUB168(v10._0_16_,0);
          v39 = v40;
          if v57 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,v40) as *mut i64;
          }
          if v39 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v40,v57);
// label_1038f5788:
            v10._0_16_ = __RNvMs_NtNtCsl6pDUPZQ0oq_5theme6styles7accentsNtB4_12AccentColors5light();
            v41 = SUB168(v10._0_16_,8);
            v39 = SUB168(v10._0_16_,0);
            /* kuna: unstructured goto to label_1038f578c */ panic!("kuna: unstructured goto to label_1038f578c");
          }
          *v39 = 1;
          v39[1] = 1;
          memcpy(&mut v39[2],v15,v121 << 4);
          if v41 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v41 << 4,4);
          }
          v122 = v121;
          v57 = &mut v18;
          v36 = v39;
          v37 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECs5yj3heXl1W2_12delta_common(&mut a1[3],0x1082911a2,6) as *mut u64;
          v41 = v121;
          if v37 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1038f57b0 */ panic!("kuna: unstructured goto to label_1038f57b0");
          }
// label_1038f56f8:
          v49 = *v37 ^ 0x8000000000000000;
          if 0 <= (*v37 as i64) {
            v49 = 5;
          }
          if 3 <= (v49 as i64) { // branch-flip
            if v49 != 3 { // branch-flip
              if v49 != 4 { // branch-flip
                v105 = SUB168(dat_1097097e8,8);
                v104 = SUB168(dat_1097097e8,0);
                v107 = SUB168(dat_1097097f8,8);
                v106 = SUB168(dat_1097097f8,0);
                v20 = core::ptr::null_mut__;
                v103 = 0x8 as *mut i64;
                v22 = core::ptr::null_mut__;
                __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs5yj3heXl1W2_12delta_common(&mut v20,v37);
                v112 = ((v20 as u64) >> 0x10) as [u8; 6];
                v111 = ((v20 as u64) >> 8) as u8;
                v18 = v20 as u8;
                v114 = ((v103 as u64) >> 8) as [u8; 7];
                v113 = SUB81(v103,0);
                v115 = v22 as *mut *mut i64;
                v31 = v104;
                v116._8_8_ = v106 as u64;
                v116._0_8_ = v105;
                v117 = v107;
                v49 = v37[8];
                *(&mut v57[0x38] as *mut u64) = v37[7];
                *(&mut v57[0x40] as *mut u64) = v49;
              }
              else {
                __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs5yj3heXl1W2_12delta_common(&mut v18 as u64 | 8,&mut v37[1]);
                v112 = -0x800000000000;
                v111 = 0;
                v18 = 4;
              }
            }
            else {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18 as u64 | 8,&mut v37[1]);
              v112 = -0x800000000000;
              v111 = 0;
              v18 = 3;
            }
          }
          else if v49 != 0 { // branch-flip
            if v49 != 1 { // branch-flip
              v49 = v37[2];
              *(&mut v57[8] as *mut u64) = v37[1];
              *(&mut v57[0x10] as *mut u64) = v49;
              v112 = -0x800000000000;
              v111 = 0;
              v18 = 2;
            }
            else {
              v57[8] = *(&mut v37[1] as *mut u8);
              v112 = -0x800000000000;
              v111 = 0;
              v18 = 1;
            }
          }
          else {
            v112 = -0x800000000000;
            v111 = 0;
            v18 = 0;
          }
          v20 = CONCAT62(v112,CONCAT11(v111,v18)) as *mut i64;
          v103 = CONCAT71(v114,v113) as *mut i64;
          v22 = v115 as *mut *const ();
          v104 = v31;
          v106 = SUB168(v116._0_16_,8);
          v105 = SUB168(v116._0_16_,0);
          v108 = v118;
          v107 = v117;
          v109 = v119;
          if 0 <= v112 { // branch-flip
            __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyINtNvXs3g_NtB1P_5implsINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMappppENtB1P_11Deserialize11deserialize10MapVisitorBZ_NtNtCs5yj3heXl1W2_12delta_common11delta_theme22HighlightStyleDocumentNtNtNtB3k_4hash6random11RandomStateEEB4Z_(&mut v18,&mut v20);
            v47 = CONCAT62(v112,CONCAT11(v111,v18)) as *mut *const ();
            v56 = CONCAT71(v114,v113);
            if v47 != core::ptr::null_mut__ {
              v66 = *(v47 as *mut i64);
              v58 = v31; // branch-flip
              if v56 != 0 {
                v103 = (v56 * 0x59 + 0x61) as *mut i64;
                v22 = &mut v47[(v56 * -0xb + -0xb) * 8];
                v20 = 0x8 as *mut i64;
              }
              else {
                v20 = core::ptr::null_mut__;
                v103 = v52;
                v22 = v54;
              }
              /* kuna: unstructured goto to label_1038f5908 */ panic!("kuna: unstructured goto to label_1038f5908");
            }
          }
          else {
            v42 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECs5yj3heXl1W2_12delta_common(&mut v20,v35,0x109759420);
            v114 = ((v42 as u64) >> 8) as [u8; 7];
            v113 = v42 as u8;
            if (v20 as i64) <= -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v20);
            }
            v56 = CONCAT71(v114,v113);
          }
          v41 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECs5yj3heXl1W2_12delta_common(v56,0x1082911a8,0x1b);
          *a0 = -1;
          a0[1] = v41;
        }
        else {
          if v8 & 1 == 0 {
            /* kuna: unstructured goto to label_1038f5788 */ panic!("kuna: unstructured goto to label_1038f5788");
          }
          v10._0_16_ = __RNvMs_NtNtCsl6pDUPZQ0oq_5theme6styles7accentsNtB4_12AccentColors4dark();
          v41 = SUB168(v10._0_16_,8);
          v39 = SUB168(v10._0_16_,0);
// label_1038f578c:
          v36 = v39;
          v122 = v41;
          v37 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECs5yj3heXl1W2_12delta_common(&mut a1[3],0x1082911a2,6) as *mut u64;
          if v37 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1038f56f8 */ panic!("kuna: unstructured goto to label_1038f56f8");
          }
// label_1038f57b0:
          __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs5yj3heXl1W2_12delta_common(0x109751698);
          v58 = core::ptr::null_mut__;
          v56 = 0;
          v20 = core::ptr::null_mut__;
          v66 = -1;
          v47 = 0x106fed2e0 as *mut *const ();
          v103 = v51;
          v22 = v53;
// label_1038f5908:
          v105 = CONCAT17(-(0 <= v66),CONCAT16(-(b'\0' <= (((v66 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v66 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v66 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v66 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v66 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v66 as u64) >> 8) as u8)),-(b'\0' <= (v66 as u8))))))))) & 0x8080808080808080;
          v106 = &mut v47[8];
          v107 = &mut v47[v56 + 1];
          v112 = 0;
          v111 = 0;
          v18 = 0;
          v114 = 0;
          v113 = 8;
          v31 = core::ptr::null_mut__;
          v115 = core::ptr::null_mut__;
          v116._0_16_ = ZEXT816(4);
          v104 = v47;
          v108 = v58;
          if v58 != core::ptr::null_mut__ {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&mut v18,0,v58,8,0x18);
            if &mut v31[-v116._8_8_] < v58 {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&mut v31,v116._8_8_,v58,4,0x70);
            }
          }
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map8IntoIterNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCs5yj3heXl1W2_12delta_common11delta_theme22HighlightStyleDocumentENCNvB2x_12refine_themes0_0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB44_8for_each4callTB1T_NtNtCsknDSj2gI8Pz_4gpui5style14HighlightStyleENCINvNvNtB48_7collect14default_extend8extenderTINtNtB1X_3vec3VecB1T_EIB6I_B5c_EEB57_E0E0EB2z_(&mut v20,&mut v18);
          v32 = CONCAT62(v112,CONCAT11(v111,v18)) as *mut i64;
          v123 = CONCAT71(v114,v113) as *mut i64;
          v127 = v31;
          v126 = v115 as i64;
          v129 = SUB168(v116._0_16_,8);
          v128 = SUB168(v116._0_16_,0);
          v124 = v115 as i64;
          v114 = SUB167(v116._0_16_,1);
          v113 = SUB161(v116._0_16_,0);
          v112 = ((v31 as u64) >> 0x10) as [u8; 6];
          v111 = ((v31 as u64) >> 8) as u8;
          v18 = v31 as u8;
          v115 = v129 as *mut *mut i64;
          v30 = v32;
          v125 = v123;
          __RNvMCs2zKMZMIpBk3_12syntax_themeNtB2_11SyntaxTheme23create_capture_name_map(&mut v31,&mut v32);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut i64;
          if v40 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
            /* kuna: unstructured goto to label_1038f5c68 */ panic!("kuna: unstructured goto to label_1038f5c68");
          }
          v11[1] = v111;
          v11[0] = v18;
          v11._2_6_ = v112;
          v11[8] = v113;
          v11._9_7_ = v114;
          v13._8_8_ = v31 as u64;
          v13._0_8_ = v115 as u64;
          *v40 = 1;
          v40[1] = 1;
          *(&mut v40[2] as *mut [u8; 16]) = v11._0_16_;
          *(&mut v40[4] as *mut [u8; 16]) = v13._0_16_;
          *(&mut v40[6] as *mut [u8; 16]) = v116._0_16_;
          v34 = v40;
          v56 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECs5yj3heXl1W2_12delta_common(&mut a1[3],0x1082911c3,0x15);
          if v56 == 0 {
            v60 = 0;
// label_1038f5a4c:
            v56 = a1[1];
            v66 = a1[2];
            __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme4slug(&mut v30,v56,v66);
            v112 = ((&mut v33 as u64) >> 0x10) as [u8; 6];
            v111 = ((&mut v33 as u64) >> 8) as u8;
            v18 = &mut v33 as u8;
            v114 = 0x10389a2;
            v113 = 0x80;
            v31 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v115 = &mut v30;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v20,0x109351afe,&mut v18);
            if v30 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v125,v30,1);
              v56 = a1[1];
              v66 = a1[2];
            }
            v59 = *a1;
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v18,v56,v66);
            if v59 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v59,1);
            }
            __RNvXNtNtCsl6pDUPZQ0oq_5theme6styles6systemNtB2_12SystemColorsNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut a0[9]);
            memcpy(&mut a0[0x65],v27,0x904);
            memcpy(&mut a0[0x11],v17,0x2a0);
            v104 = v25 as *mut *const ();
            v105 = v91;
            v106 = v92 as *mut *const ();
            v9._8_8_ = v25;
            v9._0_8_ = v22 as u64;
            *a0 = v20 as i64;
            a0[1] = v103 as i64;
            *(&mut a0[2] as *mut [u8; 16]) = v9._0_16_;
            a0[4] = v91;
            a0[5] = v92;
            a0[6] = v39 as i64;
            a0[7] = v41;
            a0[8] = v40 as i64;
            *((a0 as i64 + 0xc2c) as *mut u8) = v60;
            a0[0x188] = v115 as i64;
            v12[1] = v111;
            v12[0] = v18;
            v12._2_6_ = v112;
            v12[8] = v113;
            v12._9_7_ = v114;
            *(&mut a0[0x186] as *mut [u8; 16]) = v12._0_16_;
            *(&mut a0[0x189] as *mut u8) = v8;
            if (v121 == 0 && (v29 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v29 << 4,4);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCsiplOEWqr4uH_10serde_json3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtBG_5value5ValueEECs5yj3heXl1W2_12delta_common(&mut a1[3]);
            return;
          }
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v56);
          __RINvXNvNtCs5yj3heXl1W2_12delta_common11delta_themes2_1__NtB5_24WindowBackgroundDocumentNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserializeNtNtCsiplOEWqr4uH_10serde_json5value5ValueEB7_(&mut v18,&mut v20);
          if v18 & 1 == 0 {
            v60 = v111;
            /* kuna: unstructured goto to label_1038f5a4c */ panic!("kuna: unstructured goto to label_1038f5a4c");
          }
          v41 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECs5yj3heXl1W2_12delta_common(CONCAT71(v114,v113),0x1082911d8,0x2a);
          *a0 = -1;
          a0[1] = v41;
          v41 = *v40;
          *v40 = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs2zKMZMIpBk3_12syntax_theme11SyntaxThemeE9drop_slowBI_(&mut v34);
          }
          v39 = v36;
        }
        v41 = *v39;
        *v39 = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCsknDSj2gI8Pz_4gpui5color4HslaE9drop_slowCsl6pDUPZQ0oq_5theme(&mut v36);
        }
        if (v121 == 0 && (v29 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v29 << 4,4);
        }
      }
      else {
        v42 = 0x108291166;
        v43 = 0x1a;
// label_1038f5d3c:
        v41 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECs5yj3heXl1W2_12delta_common(v39,v42,v43);
        *a0 = -1;
        a0[1] = v41;
      }
      if v25 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v25 * 0x30,4);
      }
      /* kuna: unstructured goto to label_1038f5e24 */ panic!("kuna: unstructured goto to label_1038f5e24");
    }
    __RNvMs_NtNtCsl6pDUPZQ0oq_5theme6styles7playersNtB4_12PlayerColors5light(&mut v25);
    v37 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECs5yj3heXl1W2_12delta_common(&mut a1[3],0x108291144,7) as *mut u64;
    v65._0_16_ = v68;
    if v37 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1038f4e84 */ panic!("kuna: unstructured goto to label_1038f4e84");
    }
// label_1038f4e28:
    v49 = *v37 ^ 0x8000000000000000;
    if 0 <= (*v37 as i64) {
      v49 = 5;
    }
    if 3 <= (v49 as i64) { // branch-flip
      if v49 != 3 { // branch-flip
        if v49 != 4 { // branch-flip
          v105 = SUB168(dat_1097097e8,8);
          v104 = SUB168(dat_1097097e8,0);
          v107 = SUB168(dat_1097097f8,8);
          v106 = SUB168(dat_1097097f8,0);
          v20 = core::ptr::null_mut__;
          v103 = 0x8 as *mut i64;
          v22 = core::ptr::null_mut__;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs5yj3heXl1W2_12delta_common(&mut v20,v37);
          v93 = ((v20 as u64) >> 0x20) as i32;
          v21 = v20 as u32;
          v94 = ((v103 as u64) >> 0x20) as u32;
          v26 = SUB84(v103,0);
          v95 = ((v22 as u64) >> 0x20) as u32;
          v28 = SUB84(v22,0);
          v96 = v104;
          v97 = v105;
          v98 = v106;
          v99 = v107;
          v100 = v37[7] as *mut *const ();
          v101 = v37[8];
        }
        else {
          __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs5yj3heXl1W2_12delta_common(&mut v21 as u64 | 8,&mut v37[1]);
          v93 = -0x80000000;
          v21 = 4;
        }
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21 as u64 | 8,&mut v37[1]);
        v93 = -0x80000000;
        v21 = 3;
      }
    }
    else if v49 != 0 { // branch-flip
      if v49 != 1 { // branch-flip
        v94 = (v37[1] >> 0x20) as u32;
        v26 = v37[1] as u32;
        v95 = (v37[2] >> 0x20) as u32;
        v28 = v37[2] as u32;
        v93 = -0x80000000;
        v21 = 2;
      }
      else {
        v26 = CONCAT31(v26._1_3_,*(&mut v37[1] as *mut u8));
        v93 = -0x80000000;
        v21 = 1;
      }
    }
    else {
      v93 = -0x80000000;
      v21 = 0;
    }
    v20 = CONCAT44(v93,v21) as *mut i64;
    v103 = CONCAT44(v94,v26) as *mut i64;
    v22 = CONCAT44(v95,v28) as *mut *const ();
    v104 = v96;
    v106 = v98;
    v105 = v97;
    v108 = v100;
    v107 = v99;
    v109 = v101;
    if v20 != 0x8000000000000004 as *mut i64 { // branch-flip
// label_1038f5c68:
      v42 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECs5yj3heXl1W2_12delta_common(&mut v20,v35,0x109759480);
      v94 = ((v42 as u64) >> 0x20) as u32;
      v26 = v42 as u32;
      if v20 != 0x8000000000000004 as *mut i64 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v20);
      }
      v39 = CONCAT44(v94,v26) as *mut i64;
    }
    else {
      v65._0_16_ = __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayINtNvXsh_NtNtCslyhr8wrNgdB_10serde_core2de5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB13_11Deserialize11deserialize10VecVisitorNtNtCs5yj3heXl1W2_12delta_common11delta_theme19PlayerColorDocumentEEB2Z_(&mut v21,&mut v20 as u64 | 8);
      v47 = CONCAT44(v93,v21) as *mut *const ();
      v39 = CONCAT44(v94,v26) as *mut i64;
      if (0x2 as *mut *const ()) <= &mut v47[2] {
        v41 = CONCAT44(v95,v28);
        /* kuna: unstructured goto to label_1038f4fe4 */ panic!("kuna: unstructured goto to label_1038f4fe4");
      }
    }
    v41 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECs5yj3heXl1W2_12delta_common(v39,0x10829114b,0x1b);
    *a0 = -1;
    a0[1] = v41;
    if v25 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v25 * 0x30,4);
    }
  }
  else {
    v41 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECs5yj3heXl1W2_12delta_common(v103,0x108291129,0x1b);
    *a0 = -1;
    a0[1] = v41;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs5yj3heXl1W2_12delta_common(&mut v16);
// label_1038f5e24:
  if *a1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],*a1,1);
  }
  v41 = a1[7];
  if v41 != 0 {
    v56 = v41 * 8 + 8;
    v41 = v41 + v56 + 9;
    if v41 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[6] - v56,v41,8);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSINtCsdUSM20XaA0S_8indexmap6BucketNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECs5yj3heXl1W2_12delta_common(a1[4],a1[5]);
  if a1[3] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[4],a1[3] * 0x68,8);
    return;
  }
  return;
}