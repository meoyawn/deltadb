// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1010ccec8; symbol: __RNvNtCs8hsSsqM5tuH_9delta_app7acp_log11open_window

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app7acp_log11open_window(mut a0: *mut [u8; 16], mut a1: *mut ())
{
  let mut v1: u8; // stack - 0x6e14 | w8
  let mut v2: u8; // stack - 0x2520 | stack - 0x6e14 | stack - 0x6e28 | w8
  let mut v3: [u8; 16]; // q2 | stack - 0x6bec | stack - 0x6de4 | stack - 0x6de8 | stack - 0x6dec | stack - 0x6df0
  let mut v4: [u8; 12]; // d1 | stack - 0x6bcc | stack - 0x6cd8 | stack - 0x6dcc | stack - 0x6dd0
  let mut v5: [u8; 16]; // q0 | q1 | q4 | ram 0x10780c320 | stack - 0x25e8 | stack - 0x25f8 | stack - 0x6bc0 | stack - 0x6cd0 | stack - 0x6dbc | stack - 0x6dc4 | stack - 0x6e10 | stack - 0xb0 | x8
  let mut v6: [u8; 16]; // q1 | stack - 0x6d78 | stack - 0x6d80
  let mut v7: [u8; 16]; // q0 | stack - 0x2600 | stack - 0x2620 | stack - 0x6b78 | stack - 0x6b80
  let mut v8: [u8; 16]; // q1 | stack - 0x25f0 | stack - 0x2610 | stack - 0x6b68 | stack - 0x6b70
  let mut v9: [u8; 16]; // d1 | q1 | stack - 0x48a8 | stack - 0x48ac | stack - 0x48b0 | stack - 0x6b50
  let mut v10: [u8; 16]; // q0 | stack - 0x25dc | stack - 0x25e0 | x1:x0
  let mut v11: [u8; 16]; // q0 | stack - 0x25dc | stack - 0x25e0
  let mut v12: [u8; 16]; // q0 | stack - 0x251f | stack - 0x2520 | stack - 0x48c0 | stack - 0x6e10 | w8 | x0 | x20
  let mut v13: u64; // stack - 0x6e78 | x8
  let mut v14: [u8; 16]; // q0 | stack - 0x14c | stack - 0x150 | stack - 0x154 | stack - 0x158 | stack - 0x2d80
  let mut v15: [u8; 16]; // stack - 0x6c68 | stack - 0x6d78 | x1:x0 | x8
  let mut v16: [u8; 7]; // stack - 0xa0
  let mut v17: *mut [u8; 16]; // stack - 0x25e8 | stack - 0x6e40 | x8
  let mut v18: *mut i64; // stack - 0x2570 | stack - 0x6e20 | x9
  let mut v19: u8; // stack - 0x24d8 | stack - 0x6e6c | w8
  let mut v20: u32; // stack - 0x150 | w21
  let mut v21: u32; // stack - 0x14c | w20
  let mut v22: u32; // stack - 0x150 | stack - 0x2600 | stack - 0x340 | stack - 0x6e14 | w23 | w8
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x6c70
  let mut v24: [u8; 20]; // stack - 0x6b9c
  let mut v25: u32; // stack - 0x158
  let mut v26: *mut [u8; 16]; // stack - 0x158 | stack - 0x33c | stack - 0x340 | w8 | x1 | x19 | x20 | x21
  let mut v27: [u8; 16]; // d0 | q0 | stack - 0x338 | stack - 0x48c0 | stack - 0x6b60 | x20 | x8
  let mut v28: [u8; 32]; // stack - 0x360
  let mut v29: [u8; 8]; // d1 | stack - 0x130 | stack - 0x25e0
  let mut v30: u32; // stack - 0x150 | w21
  let mut v31: u32; // stack - 0x110 | w25
  let mut v32: u32; // stack - 0xf0 | w27
  let mut v33: i64; // d0 | stack - 0xb0
  let mut v34: u64; // d0 | d1 | stack - 0x320 | stack - 0x90
  let mut v35: [u8; 16]; // q1 | ram 0x106fed610 | stack - 0x338 | stack - 0x6b58 | x0 | x20
  let mut v36: i64; // d0 | stack - 0xb0 | stack - 0xd0
  let mut v37: [u8; 32]; // stack - 0x24b8
  let mut v38: *mut u64; // stack - 0x2508 | x9
  let mut v39: *mut [u8; 16]; // q0 | stack - 0x148 | stack - 0x25e8 | stack - 0x25f8 | stack - 0x6e10 | stack - 0x6e38 | x0 | x10 | x21 | x8 | x9
  let mut v40: [*mut i64; 2]; // stack - 0x6d38 | x8
  let mut v41: *mut i64; // q0 | stack - 0x6da8 | x8
  let mut v42: u32; // stack - 0x6e00
  let mut v43: u8; // stack - 0x2520 | w8
  let mut v44: [u8; 16]; // stack - 0x2550
  let mut v45: *mut [u8; 16]; // q0 | q1 | stack - 0x128 | stack - 0x148 | stack - 0x25d8 | stack - 0x2d58 | x22
  let mut v46: bool; // tmpzr | zr
  let mut v47: i64; // q0 | stack - 0x25f0 | stack - 0x6e50 | tmp_ldxn | x0 | x1 | x20 | x8 | x9
  let mut v48: i64; // stack - 0x25f0 | stack - 0x6e08 | tmp_ldxn | x8
  let mut v49: u64; // stack - 0x25b0 | stack - 0x338 | stack - 0x6b58 | stack - 0x6e58 | x0 | x20 | x24 | x27 | x8
  let mut v50: u64; // stack - 0x6e48 | x0 | x11 | x9
  let mut v51: *mut u64; // x0 | x23
  let mut v52: *mut u64; // x0
  let mut v53: *mut (); // x0 | x23
  let mut v54: *mut u64; // stack - 0x48b8 | x0 | x24 | x8 | x9
  let mut v55: *mut [u8; 16]; // stack - 0x25f8 | stack - 0x338 | stack - 0x340 | stack - 0x6e38 | x0 | x10 | x21 | x8 | x9
  let mut v56: u64; // x8
  let mut v57: *mut u32; // x9
  let mut v58: *mut u32; // x9
  let mut v59: u32; // stack - 0x25fc | stack - 0x33c | w21
  let mut v60: *mut [u8; 16]; // stack - 0x25f8 | stack - 0x338 | stack - 0x340 | stack - 0x6e20 | x21 | x8
  let mut v61: *mut [u8; 16]; // stack - 0x148 | x22
  let mut v62: u32; // stack - 0x2600 | stack - 0x340 | stack - 0x6e14 | stack - 0x6e5c | w23 | w25 | w8
  let mut v63: i32; // w24
  let mut v64: *mut u32; // x25
  let mut v65: *mut u8; // x1 | x26
  let mut v66: *mut u32; // x27 | x8
  let mut v67: *mut u32; // x28
  let mut v68: u64; // stack - 0x2500 | stack - 0x6ea0 | x8
  let mut v69: u64; // stack - 0x25a0 | stack - 0x6e98 | x8
  let mut v70: *mut u64; // stack - 0x2508 | stack - 0x6e90 | x9
  let mut v71: u64; // stack - 0x2558 | stack - 0x6e88 | x8
  let mut v72: *mut [u8; 16]; // stack - 0x25e8 | stack - 0x25f8 | stack - 0x6e10 | x0
  let mut v73: u32; // stack - 0x6dfc
  let mut v74: u32; // stack - 0x6df8
  let mut v75: u32; // stack - 0x6df4
  let mut v76: u32; // stack - 0x6df0
  let mut v77: u32; // stack - 0x6dec
  let mut v78: u32; // stack - 0x6de8
  let mut v79: u32; // stack - 0x6de4
  let mut v80: u32; // stack - 0x6de0
  let mut v81: u32; // stack - 0x6ddc
  let mut v82: u32; // stack - 0x6dd8
  let mut v83: u32; // stack - 0x6dd4
  let mut v84: u32; // stack - 0x6dd0
  let mut v85: u64; // d1 | stack - 0x6cd8 | stack - 0x6dcc
  let mut v86: u32; // stack - 0x6dc4
  let mut v87: u32; // stack - 0x6dc0
  let mut v88: u64; // stack - 0x6dbc | x8
  let mut v89: u64; // d0 | stack - 0x6db0 | w8
  let mut v90: *mut [u8; 16]; // stack - 0x148 | stack - 0x6da0 | x8
  let mut v91: u32; // stack - 0x6d98
  let mut v92: u32; // stack - 0x6d94
  let mut v93: u32; // stack - 0x6d90 | w8
  let mut v94: u8; // stack - 0x6d8c
  let mut v95: u64; // d0 | stack - 0x6c70 | stack - 0x6d80
  let mut v96: u64; // q0 | stack - 0x6c68 | stack - 0x6d78 | x8
  let mut v97: u64; // d0 | d1 | stack - 0x6c60 | stack - 0x6d70
  let mut v98: [u8; 7]; // stack - 0x6d68
  let mut v99: u8; // stack - 0x6d61
  let mut v100: [u8; 7]; // stack - 0x6d60
  let mut v101: u64; // stack - 0x6d58
  let mut v102: u64; // q1 | stack - 0x6d50
  let mut v103: u64; // stack - 0x6d48 | x11
  let mut v104: u8; // stack - 0x6d40 | w8
  let mut v105: i32; // stack - 0x6d28 | w8
  let mut v106: u8; // stack - 0x6d1c
  let mut v107: u64; // stack - 0x6d18
  let mut v108: u32; // stack - 0x6d10
  let mut v109: u64; // d1 | stack - 0x6d08 | stack - 0x6dfc
  let mut v110: u64; // q1 | stack - 0x6d00 | stack - 0x6df4
  let mut v111: u64; // d1 | stack - 0x6cf8 | stack - 0x6dec
  let mut v112: u64; // q1 | stack - 0x6cf0 | stack - 0x6de4
  let mut v113: u64; // d1 | stack - 0x6ce8 | stack - 0x6ddc
  let mut v114: u64; // q1 | stack - 0x6ce0 | stack - 0x6dd4
  let mut v115: u64; // d1 | stack - 0x6cd8 | stack - 0x6dcc
  let mut v116: u64; // q1 | stack - 0x6cd0 | stack - 0x6dc4
  let mut v117: [u8; 6]; // stack - 0x6cc8
  let mut v118: u8; // stack - 0x6cc2
  let mut v119: u8; // stack - 0x6cc1
  let mut v120: u64; // stack - 0x6cc0
  let mut v121: u32; // stack - 0x6cb8
  let mut v122: u32; // stack - 0x6cac
  let mut v123: u64; // d0 | ram 0x107811c20 | stack - 0x6c98
  let mut v124: [u8; 16]; // q0 | stack - 0x6c90
  let mut v125: u32; // stack - 0x6c80 | w8 | w9
  let mut v126: u64; // d1 | stack - 0x6c60
  let mut v127: u64; // q1 | stack - 0x6c58 | stack - 0x6d68
  let mut v128: u64; // stack - 0x6c48
  let mut v129: u64; // q1 | stack - 0x6c40 | stack - 0x6d50
  let mut v130: u64; // stack - 0x6c38 | stack - 0x6d48 | x11
  let mut v131: *mut [u8; 16]; // q0 | stack - 0x25f8 | stack - 0x6c28
  let mut v132: i64; // d1 | stack - 0x25f0 | stack - 0x6c20
  let mut v133: *mut [u8; 16]; // q1 | stack - 0x25e8 | stack - 0x6c18 | x9
  let mut v134: u32; // stack - 0x6c10 | stack - 0x6d90 | w8
  let mut v135: u8; // stack - 0x6c0c
  let mut v136: u64; // stack - 0x6c08
  let mut v137: u32; // stack - 0x6c00
  let mut v138: u64; // d1 | stack - 0x6bfc
  let mut v139: u64; // q1 | stack - 0x6bf4
  let mut v140: u64; // d1 | stack - 0x6bdc
  let mut v141: u64; // q1 | stack - 0x6bd4
  let mut v142: u32; // stack - 0x6bc0 | stack - 0x6dc4
  let mut v143: [u8; 12]; // stack - 0x6bbc
  let mut v144: u64; // stack - 0x6bb0
  let mut v145: u32; // stack - 0x6ba8
  let mut v146: u64; // d1 | ram 0x107bba520 | stack - 0x6ba4
  let mut v147: u64; // d0 | ram 0x107811c20 | stack - 0x6b88
  let mut v148: i64; // d2 | stack - 0x6b80 | x1
  let mut v149: i64; // q2 | stack - 0x6b78
  let mut v150: i64; // d1 | stack - 0x6b70
  let mut v151: i64; // q1 | stack - 0x6b68
  let mut v152: u64; // stack - 0x48a0 | stack - 0x6b40 | x8 | x9
  let mut v153: u64; // stack - 0x6060
  let mut v154: u32; // stack - 0x48b0 | w8
  let mut v155: u32; // stack - 0x48ac
  let mut v156: u64; // stack - 0x48a8
  let mut v157: u64; // stack - 0x48a0 | x8
  let mut v158: [u8; 16]; // q0 | stack - 0x2600 | stack - 0x2ea0
  let mut v159: [u8; 16]; // q1 | stack - 0x25f0 | stack - 0x2e90
  let mut v160: u64; // stack - 0x25e0 | stack - 0x2e80 | x8
  let mut v161: [u8; 16]; // d1 | stack - 0x2d70
  let mut v162: *mut [u8; 16]; // q1 | stack - 0x2d68
  let mut v163: *mut *const (); // d0 | stack - 0x25e0 | stack - 0x2d60
  let mut v164: *mut [u8; 16]; // q0 | stack - 0x2d58
  let mut v165: u64; // stack - 0x25d0 | stack - 0x2d50 | x8
  let mut v166: u32; // stack - 0x2648
  let mut v167: u32; // stack - 0x14c | stack - 0x25fc | stack - 0x33c | w21
  let mut v168: i64; // d1 | stack - 0x140 | stack - 0x25f0 | stack - 0x2d70 | stack - 0x6e08 | stack - 0x6e50 | x8 | x9
  let mut v169: *mut [u8; 16]; // d0 | q1 | stack - 0x138 | stack - 0x25e8 | stack - 0x25f8 | stack - 0x2d68 | stack - 0x6c18 | stack - 0x6e10 | stack - 0x6e40 | x8 | x9
  let mut v170: u32; // stack - 0x150 | stack - 0x25e0 | stack - 0x6d90 | w21 | w8
  let mut v171: u32; // stack - 0x14c | stack - 0x25dc | w20
  let mut v172: [u8; 16]; // q0 | q1 | q2 | stack - 0x120 | stack - 0x140 | stack - 0x25d0 | stack - 0x2d50 | x8
  let mut v173: u64; // stack - 0x25c0
  let mut v174: u64; // stack - 0x25b8
  let mut v175: u64; // stack - 0x25b0 | stack - 0x6e58 | x27 | x8
  let mut v176: u64; // stack - 0x25a8
  let mut v177: u64; // stack - 0x25a0 | x8
  let mut v178: u64; // stack - 0x2598
  let mut v179: u64; // stack - 0x2590
  let mut v180: u64; // stack - 0x2588
  let mut v181: u64; // stack - 0x2580
  let mut v182: u64; // d0 | ram 0x106fe71c0 | stack - 0x2578 | x8
  let mut v183: *mut i64; // q0 | ram 0x106fe71c8 | stack - 0x2570 | stack - 0x6e20 | x9
  let mut v184: u64; // stack - 0x2568 | stack - 0x6e30 | x8
  let mut v185: *mut u64; // stack - 0x2560 | x28
  let mut v186: u64; // stack - 0x2558 | x8
  let mut v187: u16; // stack - 0x2540
  let mut v188: u8; // stack - 0x2538 | w8
  let mut v189: [u8; 7]; // stack - 0x2537
  let mut v190: u64; // stack - 0x2530
  let mut v191: u64; // stack - 0x2528 | stack - 0x6df0 | x8
  let mut v192: [u8; 7]; // stack - 0x251f
  let mut v193: *mut u64; // stack - 0x2518 | x0 | x23
  let mut v194: u64; // stack - 0x2510 | stack - 0x48b0 | x8
  let mut v195: u64; // stack - 0x2500 | stack - 0x6ea0 | x8
  let mut v196: *mut i64; // stack - 0x24f8 | stack - 0x6e68 | x10 | x8
  let mut v197: *mut i64; // stack - 0x24f0 | x25
  let mut v198: u8; // stack - 0x24e8
  let mut v199: [u8; 7]; // stack - 0x24e7
  let mut v200: *mut u64; // stack - 0x24e0 | x27
  let mut v201: u8; // stack - 0x24d8 | stack - 0x6e6c | w8
  let mut v202: u8; // stack - 0x24c8
  let mut v203: u64; // q0 | stack - 0x108 | stack - 0x2498
  let mut v204: u64; // d1 | stack - 0x100 | stack - 0x2490
  let mut v205: u64; // q1 | stack - 0x2488 | stack - 0xf8
  let mut v206: u64; // q0 | stack - 0x2478 | stack - 0xe8
  let mut v207: u64; // d1 | stack - 0x2470 | stack - 0xe0
  let mut v208: u64; // q1 | stack - 0x2468 | stack - 0xd8
  let mut v209: i64; // d0 | stack - 0x2460 | stack - 0xd0
  let mut v210: u64; // stack - 0x2440 | x0 | x24
  let mut v211: u64; // stack - 0x2438 | x0
  let mut v212: u64; // stack - 0x2430
  let mut v213: u64; // stack - 0x2428
  let mut v214: u8; // stack - 0x2420
  let mut v215: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x10780c320 | stack - 0x25e8 | stack - 0x25f8 | stack - 0x320 | stack - 0x328 | stack - 0x6e10 | stack - 0x90
  let mut v216: u64; // q1 | stack - 0x318 | stack - 0x88
  let mut v217: u32; // stack - 0x154
  let mut v218: u32; // stack - 0x14c | w20
  let mut v219: *mut [u8; 16]; // stack - 0x148 | x22 | x8
  let mut v220: i64; // stack - 0x140
  let mut v221: *mut [u8; 16]; // stack - 0x138
  let mut v222: *mut [u8; 16]; // q1 | stack - 0x128
  let mut v223: [u8; 16]; // q2 | stack - 0x120
  let mut v224: u32; // stack - 0x10c | w26
  let mut v225: u64; // q0 | stack - 0x108
  let mut v226: u64; // d1 | stack - 0x100
  let mut v227: u64; // q1 | stack - 0xf8
  let mut v228: u32; // stack - 0xec | w28
  let mut v229: u64; // q0 | stack - 0xe8
  let mut v230: u64; // d1 | stack - 0xe0
  let mut v231: u64; // q1 | stack - 0xd8
  let mut v232: [u8; 7]; // stack - 0xa8 | stack - 0xc8
  let mut v233: u8; // stack - 0xa1 | stack - 0xc1
  let mut v234: [u8; 7]; // stack - 0xa0 | stack - 0xc0
  let mut v235: [u8; 7]; // stack - 0xa8
  let mut v236: u8; // stack - 0xa1
  let mut v237: [u8; 7]; // stack - 0xa0
  let mut v238: u64; // q0 | q1 | stack - 0x88
  let mut v239: u64; // stack - 0x80 | x8
  
  v153 = 0;
  v68 = 0;
  v49 = __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags6global(a1);
  if __RNvMNtCs5yj3heXl1W2_12delta_common13feature_flagsNtB2_12FeatureFlags13acp_available(v49) & 1 == 0 {
    v47 = *(*a0 as *mut i64);
    if v47 <= -1 {
      return;
    }
    if v47 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a0 as i64 + 8) as *mut i64),v47,1); // tail-call
    return;
  }
  v66 = v12 as *mut u32;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8activate(a1,1);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&mut v22,a1);
  v60 = v39;
  v61 = CONCAT44(v167,v22) as *mut [u8; 16];
  if v168 != 0 {
    v63 = -0x96d73f5;
    v55 = (*v39 as i64 + 4) as *mut [u8; 16];
    loop {
      v62 = *((v55[-1] as i64 + 0xc) as *mut u32);
      v64 = (v62 as u64) as *mut u32;
      if (*((v55[1] as i64 + 0xc) as *mut i64) == 0x7c53cbccb30b560 && *((v55[1] as i64 + 4) as *mut i64) == 0x11ef0301f6928c0b) && v62 != 0 {
        v12._0_16_ = *v55;
        v154 = *(v55[1] as *mut u32);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        if v55 != core::ptr::null_mut__ {
          v47 = *((*a0 as i64 + 8) as *mut i64);
          v5._0_16_ = a0[1];
          *(*v55 as *mut i64) = *(*a0 as *mut i64);
          *(&mut (*v55)[8] as *mut i64) = v47;
          v55[1] = v5._0_16_;
          *(v55[2] as *mut u32) = v62;
          *(&mut v55[2][4] as *mut [u8; 16]) = v12._0_16_;
          *(&mut v55[3][4] as *mut u32) = v154;
          *(&mut v55[3][8] as *mut u64) = 0x11ef0301f6928c0b;
          *(v55[4] as *mut u64) = 0x7c53cbccb30b560;
          v39 = v55;
          v168 = 0x10957d168;
          v22 = 4;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,&mut v22);
          if v61 == core::ptr::null_mut__ {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v61 as i64 * 0x28,8);
          return;
        }
        /* kuna: unstructured goto to label_1010cde08 */ panic!("kuna: unstructured goto to label_1010cde08");
      }
      v17 = &mut v55[2];
      v55 = (v55[2] as i64 + 8) as *mut [u8; 16];
      if !((*v17 as i64 + 4) as *mut u32 != (v39 as i64 + v168 * 0x28) as *mut u32) {
        break;
      }
    }
  }
  v65 = v23;
  if v61 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v61 as i64 * 0x28,8);
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v22,0x107bbeef7,7);
  v89 = CONCAT71(v89._1_7_,0xff);
  v94 = 0;
  v91 = 0;
  v170 = v93;
  v133 = ((v92 as u64) << 0x20) as *mut [u8; 16];
  v131 = v39;
  v132 = v168;
  v134 = v93;
  v61 = &mut v23;
  v169 = v133;
  __RNvMst_NtCsknDSj2gI8Pz_4gpui8platformNtB5_12WindowBounds8centered(v24,a1);
  v104 = 0xff;
  v105 = 0;
  v106 = 0;
  v118 = 2;
  v107 = 0;
  v108 = 0x1fc9f08;
  v95 = 0;
  v97 = 0xffffffffffffffff;
  v122 = 0xffffffff;
  v121 = 0;
  v123 = dat_107811c20;
  v120 = 0;
  v101 = 0xffffffffffffffff;
  v78 = ((v111 as u64) >> 0x20) as u32;
  v77 = v111 as u32;
  v80 = ((v112 as u64) >> 0x20) as u32;
  v79 = v112 as u32;
  v82 = ((v113 as u64) >> 0x20) as u32;
  v81 = v113 as u32;
  v84 = ((v114 as u64) >> 0x20) as u32;
  v83 = v114 as u32;
  v85 = v115;
  v87 = ((v116 as u64) >> 0x20) as u32;
  v86 = v116 as u32;
  v74 = ((v109 as u64) >> 0x20) as u32;
  v73 = v109 as u32;
  v76 = ((v110 as u64) >> 0x20) as u32;
  v75 = v110 as u32;
  v88 = CONCAT17(v119,CONCAT16(2,v117));
  v127 = CONCAT17(v99,v98);
  v126 = 0xffffffffffffffff;
  v128 = 0xffffffffffffffff;
  v129 = v102;
  v130 = v103;
  v148 = *(*a0 as *mut i64);
  v149 = *((*a0 as i64 + 8) as *mut i64);
  v150 = *(a0[1] as *mut i64);
  v151 = *((a0[1] as i64 + 8) as *mut i64);
  v15._8_8_ = 0;
  v15._0_8_ = v96;
  v23._0_16_ = v15._0_16_ << 0x40;
  v135 = 0;
  v136 = 0;
  v137 = 0x1fc9f08;
  v138 = CONCAT44(v73,v42);
  v139 = CONCAT44(v75,v74);
  v3._4_4_ = v77;
  v3._0_4_ = v76;
  v3._8_4_ = v78;
  v3._12_4_ = v79;
  v140 = CONCAT44(v81,v80);
  v141 = CONCAT44(v83,v82);
  v4._4_8_ = v115;
  v4._0_4_ = v84;
  v5._8_8_ = v88;
  v5._0_8_ = v116;
  v143._0_12_ = SUB1612(v5._0_16_,4);
  v142 = v86;
  v144 = 0;
  v145 = 1;
  v146 = dat_107bba520;
  v147 = dat_107811c20;
  *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
  v60 = *((a1 as i64 + 0x88) as *mut *mut [u8; 16]);
  v55 = (*((a1 as i64 + 0x90) as *mut u32) as u64) as *mut [u8; 16];
  if v60 <= v55 { // branch-flip
    if v60 <= (0xfffffffe as *mut [u8; 16]) {
      if v60 == *((a1 as i64 + 0x78) as *mut *mut [u8; 16]) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(a1 as i64 + 0x78);
      }
      v54 = (*((a1 as i64 + 0x80) as *mut i64) + v60 as i64 * 0x10) as *mut u64;
      *v54 = 0;
      v62 = 1;
      *(&mut v54[1] as *mut u32) = 1;
      *((a1 as i64 + 0x88) as *mut *mut u8) = (*v60 as i64 + 1) as *mut u8;
      *((a1 as i64 + 0x90) as *mut i32) = v60 as i32 + 1;
      /* kuna: unstructured goto to label_1010cd1e4 */ panic!("kuna: unstructured goto to label_1010cd1e4");
    }
// label_1010cde14:
    __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_full_,0xf,s_109554720);
    v58 = v57;
// label_1010cde2c:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v42,&mut v58[0x32]);
    v2 = *(&mut v64[0x38] as *mut u8);
// label_1010cde48:
    if v2 != 0xff { // branch-flip
      if v2 != 0x19 { // branch-flip
        v12._1_7_ = v192;
        v12[0] = v43;
        v12._8_8_ = v193 as u64;
        v155 = ((v194 as u64) >> 0x20) as u32;
        v154 = v194 as u32;
        v70 = v38;
        v16 = v237;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v12,&mut v43);
        v70 = v38;
        v16 = v237;
      }
      if v70 != core::ptr::null_mut__ {
        v56 = *v70;
        *v70 = v56 + 1;
        if 0xffffffffffffffff <= v56 {
          (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v68 = v195;
      }
      v1 = *(v66 as *mut u8);
      v5._0_16_ = *((v66 as i64 + 1) as *mut [u8; 16]);
      v236 = SUB161(v5._0_16_,0xf);
      v235 = SUB167(v5._0_16_,8);
      v33 = SUB168(v5._0_16_,0);
      *((v67 as i64 + 0xb7) as *mut u64) = CONCAT44(v155,v154);
      v237 = v16;
    }
    else {
      v1 = 0xff;
    }
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs5yj3heXl1W2_12delta_common10SuggestionENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&mut v25,v44);
    v18 = v183;
    v49 = v175;
    v17 = v169;
    v47 = v168;
    v55 = v39;
    v62 = v64[0x16];
    if v185 != core::ptr::null_mut__ {
      v56 = *v185;
      *v185 = v56 + 1;
      if 0xffffffffffffffff <= v56 {
        (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
        return;
      }
      v71 = v186;
    }
    v48 = *v183;
    *v183 = v48 + 1;
    if v48 < 0 {
      (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
      return;
    }
    v2 = *(&mut v64[0x1a] as *mut u8);
    if v2 != 0x2 {
      v23._0_16_ = *((v64 as i64 + 0x69) as *mut [u8; 16]);
      v126 = *((v64 as i64 + 0x79) as *mut u64);
      v127 = *((v64 as i64 + 0x81) as *mut u64);
      v69 = v177;
      *(&mut v65[0x1f] as *mut u64) = v182;
    }
    v50 = CONCAT44(v167,v22);
    v46 = CONCAT44(v171,v170) == 1;
    if v46 {
      __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,&mut v45);
    }
    v19 = v201;
    v48 = *v196;
    *v196 = v48 + 1;
    if (v48 < 0 || (v48 = *v197, *v197 = v48 + 1, v48 < 0)) {
      (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
      return;
    }
    v13 = CONCAT71(v199,v198);
    v56 = *v200;
    *v200 = v56 + 1;
    if 0xffffffffffffffff <= v56 {
      (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
      return;
    }
    v34 = CONCAT44(v73,v42);
    v238 = CONCAT44(v75,v74);
    v239 = CONCAT44(v77,v76);
    v36 = v33;
    v232 = v235;
    v234 = v237;
    v233 = v236;
    v89 = CONCAT44(v217,v25);
    v41 = CONCAT44(v218,v30) as *mut i64;
    v90 = v219;
    v95 = v23._0_8_;
    v96 = v23._8_8_;
    v97 = v126;
    v98 = v127 as [u8; 7];
    v100 = ((*(&mut v65[0x1f] as *mut u64) as u64) >> 8) as [u8; 7];
    v99 = *(&mut v65[0x1f] as *mut u64) as u8;
    v9._4_4_ = v155;
    v9._0_4_ = v154;
    v9._8_8_ = v156;
    v27._0_16_ = v12._0_16_;
    v152 = v157;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x160,0x10) as *mut u64;
    if v54 != core::ptr::null_mut__ {
      v54[5] = v27._0_8_;
      v54[6] = v27._8_8_;
      v54[7] = v9._0_8_;
      v54[8] = v9._8_8_;
      v54[0x11] = CONCAT71(v100,v99);
      v6._8_8_ = v96;
      v6._0_8_ = v95;
      *((v54 as i64 + 0x79) as *mut u64) = v97;
      *((v54 as i64 + 0x81) as *mut u64) = CONCAT17(v99,v98);
      *v54 = v50;
      v54[1] = v55 as u64;
      v54[2] = v47;
      v54[3] = v17 as u64;
      v54[4] = v46 as u64;
      v54[9] = v152;
      v54[10] = v49;
      *(&mut v54[0xb] as *mut u32) = v62;
      v54[0xc] = v69;
      *(&mut v54[0xd] as *mut u8) = v2;
      *((v54 as i64 + 0x69) as *mut [u8; 16]) = v6._0_16_;
      v54[0x12] = v18 as u64;
      v54[0x13] = v184;
      v54[0x14] = v185 as u64;
      v54[0x15] = v71;
      v54[0x16] = v89;
      v54[0x17] = v41 as u64;
      v54[0x18] = v90 as u64;
      v54[0x19] = v34;
      v54[0x1a] = v238;
      v54[0x1b] = v239;
      *(&mut v54[0x1c] as *mut u8) = v1;
      v54[0x1e] = CONCAT71(v234,v233);
      *((v54 as i64 + 0xe1) as *mut i64) = v36;
      *((v54 as i64 + 0xe9) as *mut u64) = CONCAT17(v233,v232);
      v54[0x1f] = v70 as u64;
      v54[0x20] = v68;
      v54[0x21] = v196 as u64;
      v54[0x22] = v197 as u64;
      v54[0x23] = v13;
      v54[0x24] = v200 as u64;
      *(&mut v54[0x25] as *mut u8) = v19;
      *(&mut v54[0x26] as *mut i32) = v63;
      *((v54 as i64 + 0x144) as *mut u32) = v125;
      *((v54 as i64 + 0x134) as *mut [u8; 16]) = v124._0_16_;
      v54[0x29] = v61 as u64;
      v54[0x2a] = v60 as u64;
      v12._8_8_ = v54 as u64;
      v155 = 1;
      v154 = 0x957d148;
      v12._0_4_ = 4;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,v12);
// label_1010ce174:
      if a0 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,a0 as i64 * 0x28,8);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8hsSsqM5tuH_9delta_app(&mut v22);
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v35);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x160);
  }
  else {
    v54 = (*((a1 as i64 + 0x80) as *mut i64) + v55 as i64 * 0x10) as *mut u64;
    v62 = *(&mut v54[1] as *mut u32) | 1;
    *((a1 as i64 + 0x90) as *mut u32) = *(v54 as *mut u32);
    *v54 = 0;
    *(&mut v54[1] as *mut u32) = v62;
    v60 = v55;
// label_1010cd1e4:
    v5._0_16_ = dat_10780c320;
    v67 = &mut v25;
    v54 = &mut v26;
    v63 = v54 as i32;
    v64 = &mut v22;
    *((a1 as i64 + 0x94) as *mut i32) = *((a1 as i64 + 0x94) as *mut i32) + 1;
    v59 = v60 as u32;
    v39 = 0x107bbba08 as *mut [u8; 16];
    v168 = 0x20;
    v72 = SUB168(dat_10780c320,0);
    v171 = SUB164(dat_10780c320,0xc);
    v170 = SUB164(dat_10780c320,8);
    v22 = v62;
    v167 = v59;
    v169 = v72;
    __RNvMst_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window3new(v27,&mut v22,v23,a1);
    v47 = v168;
    v168 = SUB168(v5._0_16_,8);
    v48 = v168;
    v168 = v47;
    if v27._0_8_ == 2 {
      v49 = v27._8_8_;
      if ((v60 as u64 & 0xffffffff < *((a1 as i64 + 0x88) as *mut u64) && (*((a1 as i64 + 0x80) as *mut i64) != 0)) && (v54 = (*((a1 as i64 + 0x80) as *mut i64) + (v60 as u64 & 0xffffffff) * 0x10) as *mut u64, *(&mut v54[1] as *mut u32) == v62)) {
        v50 = *v54;
        *(v54 as *mut u32) = *((a1 as i64 + 0x90) as *mut u32);
        *((a1 as i64 + 0x90) as *mut u32) = v59;
        *((a1 as i64 + 0x94) as *mut i32) = *((a1 as i64 + 0x94) as *mut i32) + -1;
        *(&mut v54[1] as *mut u32) = v62 + 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v50);
      }
      v35._0_8_ = v49;
      v26 = ((v26._4_4_ as u64) << 0x20) as *mut [u8; 16];
      if (0 <= v148 && (v148 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v149,v148,1);
      }
// label_1010cdc40:
      v67 = &mut v25;
      v66 = v12 as *mut u32;
      v65 = v23;
      v64 = &mut v22;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
      if ((v105 != 2 && (v104 != 0xff)) && (0x19 <= v104)) {
        v47 = *v40[0];
        *v40[0] = v47 + -1;
        LORelease();
        if v47 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v40);
        }
      }
      if (v89 as u8 != 0xff && (0x19 <= (v89 as u8))) {
        v47 = *v41;
        *v41 = v47 + -1;
        LORelease();
        if v47 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v41);
        }
      }
      if v26 as i32 != 0 {
        return;
      }
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&mut v22,0x107bbeefe,0x21,0x10957d130);
      __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v22,a1);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(v12,a1);
      v72 = v12._8_8_ as *mut [u8; 16];
      a0 = v12._0_8_ as *mut [u8; 16];
      if CONCAT44(v155,v154) != 0 {
        v60 = 0x445781ac92f280df as *mut [u8; 16];
        v61 = 0x53ebfa14d5568851 as *mut [u8; 16];
        v55 = &mut (v12._8_8_ as *mut u8)[4] as *mut [u8; 16];
        loop {
          v63 = *(&mut v55[-1][0xc] as *mut i32);
          if v63 == 0 {
            break;
          }
          if *(&mut v55[1][0xc] as *mut i64) == 0x445781ac92f280df && *(&mut v55[1][4] as *mut i64) == 0x53ebfa14d5568851 {
            v124._0_16_ = *v55;
            v125 = *(v55[1] as *mut u32);
            v58 = &mut v22;
            if v188 == 0x19 {
              /* kuna: unstructured goto to label_1010cde2c */ panic!("kuna: unstructured goto to label_1010cde2c");
            }
            v75 = ((v190 as u64) >> 0x20) as u32;
            v74 = v190 as u32;
            v73 = ((v189 as [u8; 7]) >> 0x18) as u32;
            v42 = CONCAT71(v189,v188) as u32;
            v77 = ((v191 as u64) >> 0x20) as u32;
            v76 = v191 as u32;
            v2 = v43;
            /* kuna: unstructured goto to label_1010cde48 */ panic!("kuna: unstructured goto to label_1010cde48");
          }
          v17 = &mut v55[2];
          v55 = &mut v55[2][8] as *mut [u8; 16];
          if !(&mut (*v17)[4] != (v12._8_8_ + CONCAT44(v155,v154) * 0x28) as *mut u8) {
            break;
          }
        }
      }
      /* kuna: unstructured goto to label_1010ce174 */ panic!("kuna: unstructured goto to label_1010ce174");
    }
    memcpy(v12,v27,0x22a0);
    v47 = *((a1 as i64 + 0x148) as *mut i64);
    if v47 == *((a1 as i64 + 0x138) as *mut i64) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCsknDSj2gI8Pz_4gpui8geometry5PointNtBP_6PixelsEE8grow_oneBR_(a1 as i64 + 0x138);
    }
    v66 = (*((a1 as i64 + 0x140) as *mut i64) + v47 * 8) as *mut u32;
    *v66 = v62;
    v66[1] = v59;
    *((a1 as i64 + 0x148) as *mut i64) = v47 + 1;
    v7._8_8_ = v149;
    v7._0_8_ = v148;
    v8._8_8_ = v151;
    v8._0_8_ = v150;
    v166 = 0x41900000;
    *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app7acp_log12AcpLogWindowEB1a_(v28,a1 as i64 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v29,v28);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v30,v28);
    v217 = ((a1 as u64) >> 0x20) as u32;
    v25 = a1 as u32;
    __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections6global(&mut v31,a1);
    __RNvMs_NtCskBvt0J3yUNa_11acp_harness15session_catalogNtB4_14SessionCatalog6global(&mut v32,a1);
    *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v33,a1 as i64 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut v33);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v35,&mut v33);
    v26 = a1;
    __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v22,&mut v26);
    if v35._8_8_ != -1 {
      v47 = *((v35._8_8_ + 8) as *mut i64);
      *((v35._8_8_ + 8) as *mut i64) = v47 + -1;
      LORelease();
      if v47 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35._8_8_,0x50,8);
      }
    }
    if *((a1 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
      v215._0_8_ = *((*((a1 as i64 + 0x140) as *mut i64) + *((a1 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v215._0_8_ = 0;
    }
    v216 = v238;
    v35._0_16_ = dat_106fed610;
    v215._8_8_ = v34;
    v26 = CONCAT44(v26._4_4_,5) as *mut [u8; 16];
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,&mut v26);
    a0 = &mut v36 as *mut [u8; 16];
    v55 = &mut v22 as *mut [u8; 16];
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v36,a1 as i64 + 0x28,&mut v33,&mut v22);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
    if (v219 != 0xffffffffffffffff as *mut [u8; 16] && (v47 = *(((*v219 as i64 + 8) as *mut u32) as *mut i64), *(((*v219 as i64 + 8) as *mut u32) as *mut i64) = v47 + 1, v47 < 0)) {
      (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
      return;
    }
    v66 = &mut v25;
    v169 = v221;
    v168 = v220;
    v167 = v218;
    v22 = v30;
    v39 = v219;
    v34 &= 0xffffffffffffff00;
    v35._8_8_ = &mut v34 as u64;
    v35._0_8_ = a0 as u64;
    v26 = v55;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v36,_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x15,&mut v26,0x109577c60);
    if v34 & 1 == 0 {
// label_1010cddd8:
      v63 = v54 as i32;
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109577ae0);
// label_1010cdde4:
      v60 = v55;
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_1010cddf0:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_1010cddfc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x22a0);
// label_1010cde08:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
      /* kuna: unstructured goto to label_1010cde14 */ panic!("kuna: unstructured goto to label_1010cde14");
    }
    if (v22 != 0 && (v39 != 0xffffffffffffffff as *mut [u8; 16])) {
      v47 = *(((*v39 as i64 + 8) as *mut u32) as *mut i64);
      *(((*v39 as i64 + 8) as *mut u32) as *mut i64) = v47 + -1;
      LORelease();
      if v47 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v51 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
    if v51 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010cdde4 */ panic!("kuna: unstructured goto to label_1010cdde4");
    }
    v61 = v219;
    v21 = v218;
    v20 = v30;
    v55 = (v30 as u64) as *mut [u8; 16];
    a0 = (v218 as u64) as *mut [u8; 16];
    if (v219 != 0xffffffffffffffff as *mut [u8; 16] && (v47 = *(((*v219 as i64 + 8) as *mut u32) as *mut i64), *(((*v219 as i64 + 8) as *mut u32) as *mut i64) = v47 + 1, v47 < 0)) {
      (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
      return;
    }
    v54 = CONCAT44(v217,v25) as *mut u64;
    v64 = (v31 as u64) as *mut u32;
    v65 = (v224 as u64) as *mut u8;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v22,&mut v31);
    v170 = v20;
    v171 = v21;
    v45 = v61;
    v172._8_8_ = v221 as u64;
    v172._0_8_ = v220;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
    if v52 == core::ptr::null_mut__ {
// label_1010cddcc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
      /* kuna: unstructured goto to label_1010cddd8 */ panic!("kuna: unstructured goto to label_1010cddd8");
    }
    *v52 = CONCAT44(v167,v22);
    v52[1] = v39 as u64;
    v52[2] = v168;
    v52[3] = v169 as u64;
    v10._4_4_ = v171;
    v10._0_4_ = v170;
    v10._8_8_ = v45 as u64;
    *(&mut v52[4] as *mut [u8; 16]) = v10._0_16_;
    *(&mut v52[6] as *mut [u8; 16]) = v172._0_16_;
    v15._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(v54,v64,v65,v52,0x1095555e0);
    v65 = SUB168(v15._0_16_,8);
    if (v61 != 0xffffffffffffffff as *mut [u8; 16] && (v47 = *(((*v61 as i64 + 8) as *mut u32) as *mut i64), *(((*v61 as i64 + 8) as *mut u32) as *mut i64) = v47 + 1, v47 < 0)) {
      (*(SoftwareBreakpoint(1,0x1010ce1cc) as *mut *const ()))();
      return;
    }
    v66 = (v32 as u64) as *mut u32;
    v67 = (v228 as u64) as *mut u32;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v22,&mut v32);
    v64 = &mut v22;
    v170 = v20;
    v171 = v21;
    v45 = v61;
    v172._8_8_ = v221 as u64;
    v172._0_8_ = v220;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
    if v52 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1010cddcc */ panic!("kuna: unstructured goto to label_1010cddcc");
    }
    *v52 = CONCAT44(v167,v22);
    v52[1] = v39 as u64;
    v52[2] = v168;
    v52[3] = v169 as u64;
    v11._4_4_ = v171;
    v11._0_4_ = v170;
    v11._8_8_ = v45 as u64;
    *(&mut v52[4] as *mut [u8; 16]) = v11._0_16_;
    *(&mut v52[6] as *mut [u8; 16]) = v172._0_16_;
    v10._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(v54,v66,v67,v52,0x1095555b8);
    *v51 = SUB168(v15._0_16_,0);
    v51[1] = v65 as u64;
    v51[2] = SUB168(v10._0_16_,0);
    v51[3] = SUB168(v10._0_16_,8);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v37,1,0);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v38,v54,0x10957c700);
    v49 = __RNvMNtNtCsknDSj2gI8Pz_4gpui8elements12uniform_listNtB2_23UniformListScrollHandle3new();
    v211 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
    v203 = v225;
    v204 = v226;
    v205 = v227;
    v206 = v229;
    v207 = v230;
    v208 = v231;
    v173 = 0;
    v174 = 0;
    v175 = 8;
    v177 = 0;
    v176 = 0;
    v178 = 8;
    v179 = 0;
    v180 = 0;
    v181 = 1;
    v182 = dat_106fe71c0;
    v183 = dat_106fe71c8;
    v187 = 0x200;
    v209 = v36;
    v167 = 0;
    v22 = 0;
    v168 = 0;
    v172._0_16_ = ZEXT816(8) << 0x40;
    v171 = 0;
    v170 = 0;
    v186 = 0xffffffffffffffff;
    v189 = 0;
    v188 = b'\0';
    v212 = 0;
    v213 = 0;
    v214 = 0;
    v210 = v49;
    v198 = 0xff;
    v201 = 0xff;
    v202 = 0xff;
    v192 = SUB167(dat_106fed4f0,9);
    v43 = SUB161(dat_106fed4f0,8);
    v191 = SUB168(dat_106fed4f0,0);
    v190 = 8;
    v193 = v51;
    v194 = 2;
    __RNvMs0_NtCs8hsSsqM5tuH_9delta_app7acp_logNtB5_12AcpLogWindow19refresh_connections(&mut v22,&mut v25);
    memcpy(&mut v26,&mut v22,0x1e8);
    v64 = &mut v22;
    if v61 != 0xffffffffffffffff as *mut [u8; 16] {
      v47 = *(((*v61 as i64 + 8) as *mut u32) as *mut i64);
      *(((*v61 as i64 + 8) as *mut u32) as *mut i64) = v47 + -1;
      LORelease();
      if v47 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,0x50,8);
      }
    }
    v65 = v23;
    v66 = v12 as *mut u32;
    v67 = &mut v25;
    v54 = &mut v26;
    v63 = v54 as i32;
    if *((a1 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
      v169 = *((*((a1 as i64 + 0x140) as *mut i64) + *((a1 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut *mut [u8; 16]);
    }
    else {
      v169 = core::ptr::null_mut__;
    }
    v171 = SUB84(v29._0_8_,4);
    v170 = SUB84(v29._0_8_,0);
    v45 = v222;
    v172._0_16_ = v223._0_16_;
    v22 = 5;
    a0 = &mut v22 as *mut [u8; 16];
    v39 = v72;
    v168 = v48;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,&mut v22);
    v55 = &mut v25 as *mut [u8; 16];
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app7acp_log12AcpLogWindowEB19_(&mut v25,a1 as i64 + 0x28,v28,&mut v26);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
    v39 = SUB168(v7._0_16_,8);
    v167 = SUB164(v7._0_16_,4);
    v22 = SUB164(v7._0_16_,0);
    v169 = SUB168(v8._0_16_,8);
    v168 = SUB168(v8._0_16_,0);
    v34 &= 0xffffffffffffff00;
    v35._8_8_ = &mut v34 as u64;
    v35._0_8_ = v55 as u64;
    v61 = 0x107bbba08 as *mut [u8; 16];
    v26 = a0;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v25,_delta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x20,&mut v26,0x109578048);
    if v34 & 1 == 0 {
      /* kuna: unstructured goto to label_1010cddd8 */ panic!("kuna: unstructured goto to label_1010cddd8");
    }
    v47 = CONCAT44(v167,v22);
    if ((v47 != -1 && (0 <= (v167 as i32))) && (v47 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v47,1);
    }
    v15._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 as i64 + 0x28,v25,v217);
    if SUB168(v15._0_16_,0) != 0 {
      a0 = &mut v22 as *mut [u8; 16];
      (**((SUB168(v15._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v22);
      if v39 != 0x7c53cbccb30b560 as *mut [u8; 16] || CONCAT44(v167,v22) != 0x11ef0301f6928c0b {
        /* kuna: unstructured goto to label_1010ce1d8 */ panic!("kuna: unstructured goto to label_1010ce1d8");
      }
      __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v22,SUB168(v15._0_16_,0) + 0xf8);
      __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window5focus(v12,&mut v22,a1);
      __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(v12);
      __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v22);
      v47 = *(*v39 as *mut i64);
      *(*v39 as *mut i64) = v47 + -1;
      LORelease();
      if v47 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v39);
      }
      if *((a1 as i64 + 0x148) as *mut i64) != 0 {
        *((a1 as i64 + 0x148) as *mut i64) = *((a1 as i64 + 0x148) as *mut i64) + -1;
      }
      v167 = SUB164(v14._0_16_,4);
      v22 = SUB164(v14._0_16_,0);
      v39 = v14._8_8_ as *mut [u8; 16];
      v168 = v161;
      v169 = v162;
      v171 = ((v163 as u64) >> 0x20) as u32;
      v170 = v163 as u32;
      v45 = v164;
      v14._4_4_ = v217;
      v14._0_4_ = v25;
      v14._8_4_ = v30;
      v14._12_4_ = v218;
      v172._0_8_ = v165;
      v163 = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs8hsSsqM5tuH_9delta_app7acp_log12AcpLogWindowEBO_;
      v164 = 0x107bbba08 as *mut [u8; 16];
      v165 = 0x20;
      if (v22 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v22), v39 != 0xffffffffffffffff as *mut [u8; 16])) {
        v47 = *(((*v39 as i64 + 8) as *mut u32) as *mut i64);
        *(((*v39 as i64 + 8) as *mut u32) as *mut i64) = v47 + -1;
        LORelease();
        if v47 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v55 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1010cddf0 */ panic!("kuna: unstructured goto to label_1010cddf0");
      }
      *v55 = v158._0_16_;
      v55[1] = v159._0_16_;
      *(v55[2] as *mut u64) = v160;
      v39 = v55;
      v168 = 0x109558850;
      v22 = 4;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,&mut v22);
      __RNvMs3_NtCsknDSj2gI8Pz_4gpui6windowNtB5_16ArenaClearNeeded5clear(__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window4draw(v12,a1),a1);
      v39 = SUB168(v158._0_16_,8);
      v167 = SUB164(v158._0_16_,4);
      v22 = SUB164(v158._0_16_,0);
      v169 = SUB168(v159._0_16_,8);
      v168 = SUB168(v159._0_16_,0);
      v171 = ((v160 as u64) >> 0x20) as u32;
      v170 = v160 as u32;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsknDSj2gI8Pz_4gpui6window8WindowIdNtBP_15AnyWindowHandleNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs8hsSsqM5tuH_9delta_app(&mut v26,a1 as i64 + 0x2e8,v62,v60,&mut v22);
      if (*((a1 as i64 + 0x88) as *mut u64) <= v60 as u64 & 0xffffffff || (a0 = (*((a1 as i64 + 0x80) as *mut i64) + (v60 as u64 & 0xffffffff) * 0x10) as *mut [u8; 16], *((*a0 as i64 + 8) as *mut u32) != v62)) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109579998); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      memcpy(&mut v22,v12,0x22a0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22a0,8) as *mut ();
      if v53 != core::ptr::null_mut__ {
        memcpy(v53,&mut v22,0x22a0);
        v47 = *(*a0 as *mut i64);
        *(*a0 as *mut *mut ()) = v53;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v47);
        v26 = CONCAT44(v59,v62) as *mut [u8; 16];
        v35._8_8_ = 0x20;
        v35._0_8_ = 0x107bbba08;
        v215._0_16_ = v5._0_16_;
        /* kuna: unstructured goto to label_1010cdc40 */ panic!("kuna: unstructured goto to label_1010cdc40");
      }
      /* kuna: unstructured goto to label_1010cddfc */ panic!("kuna: unstructured goto to label_1010cddfc");
    }
  }
// label_1010ce1d8:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,4,_delta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0x20,0x10956fe30);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109579998);
}