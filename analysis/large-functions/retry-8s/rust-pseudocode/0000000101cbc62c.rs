// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101cbc62c; symbol: __RNvMs7_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB5_12CloudSession3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB5_12CloudSession3new(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut u64, mut a6: *mut i64, mut a7: *mut u32, mut a8: i64, mut a9: *mut [u8; 16], mut a10: *mut [u8; 16], mut a11: *mut [u8; 16]) // return-dupe x2
{
  let mut v1: u32; // stack - 0x3e0 | w13
  let mut v2: u32; // stack - 0x3e4 | w12
  let mut v3: u32; // stack - 0x3dc | w14
  let mut v4: u32; // stack - 0x3c4 | w10
  let mut v5: u16; // stack - 0x3d8 | w8
  let mut v6: u16; // stack - 0x3d6 | w9
  let mut v7: u8; // w11
  let mut v8: u8; // w10 | w13
  let mut v9: u64; // tmp
  let mut v10: [u8; 16]; // q2 | stack - 0x440 | stack - 0x6b4 | stack - 0x6b8 | stack - 0x6c0
  let mut v11: [u8; 16]; // q1 | stack - 0x51e | stack - 0x520
  let mut v12: [u8; 16]; // q0 | stack - 0x4e8
  let mut v13: [u8; 16]; // q0 | stack - 0x400 | stack - 0x461 | stack - 0x468
  let mut v14: [u8; 16]; // q1 | stack - 0x3f0 | stack - 0x451 | stack - 0x458
  let mut v15: [u8; 16]; // q1 | stack - 0x451 | stack - 0x458 | stack - 0x459 | stack - 0x460
  let mut v16: [u8; 16]; // q1 | stack - 0x441 | stack - 0x448 | stack - 0x449 | stack - 0x450 | stack - 0xf0
  let mut v17: [u8; 16]; // q0 | stack - 0x431 | stack - 0x438 | stack - 0x439 | stack - 0x440 | stack - 0xe0
  let mut v18: [u8; 16]; // q0 | stack - 0x3f7 | stack - 0x3f8
  let mut v19: [u8; 16]; // q0 | stack - 0x3f7 | stack - 0x3f8
  let mut v20: [u8; 16]; // q0 | stack - 0x3f7 | stack - 0x3f8
  let mut v21: [u8; 16]; // q0 | stack - 0x3f7 | stack - 0x3f8 | stack - 0x470
  let mut v22: [u8; 16]; // d0 | q0 | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8 | stack - 0x7d0
  let mut v23: [u8; 16]; // q0 | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8 | stack - 0x510
  let mut v24: [u8; 16]; // q1 | stack - 0x3e4 | stack - 0x3e8 | stack - 0x3f0
  let mut v25: [u8; 16]; // q3 | stack - 0x3e4 | stack - 0x3e8 | stack - 0x3f0
  let mut v26: [u8; 16]; // q1 | stack - 0x3e4 | stack - 0x3e8 | stack - 0x3f0 | w11 | w12
  let mut v27: [u8; 16]; // q1 | stack - 0x3e4 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x460 | stack - 0x6b4 | stack - 0x6b8 | w11 | w12
  let mut v28: [u8; 16]; // q2 | stack - 0x3e4 | stack - 0x3e8 | stack - 0x3f0
  let mut v29: [u8; 16]; // q0 | q1 | q2 | ram 0x106fe71c0 | stack - 0x3d4 | stack - 0x3d6 | stack - 0x3d8 | stack - 0x3dc | stack - 0x3e0 | stack - 0x400 | stack - 0x460 | stack - 0x800 | x1:x0
  let mut v30: [u8; 16]; // q3 | stack - 0x3d4 | stack - 0x3d6 | stack - 0x3d8 | stack - 0x3dc | stack - 0x3e0
  let mut v31: [u8; 16]; // q0 | q1 | stack - 0x3c4 | stack - 0x3c8 | stack - 0x3cc | stack - 0x3d0 | stack - 0x3f0 | stack - 0x470
  let mut v32: [u8; 16]; // q4 | stack - 0x3c4 | stack - 0x3c8 | stack - 0x3cc | stack - 0x3d0
  let mut v33: *mut [u8; 16]; // stack + 0x0 | stack - 0x860 | x10
  let mut v34: *mut [u8; 16]; // stack + 0x8 | stack - 0x858 | x9
  let mut v35: u32; // stack - 0x470
  let mut v36: u32; // stack - 0x46c
  let mut v37: [u64; 2]; // d1 | q1 | stack - 0x448 | stack - 0x450 | stack - 0x6c8 | stack - 0x6d0
  let mut v38: *mut [u8; 16]; // d0 | d1 | d2 | stack - 0x3f8 | stack - 0x400 | stack - 0x8b0 | x0 | x19 | x21 | x25 | x26 | x27 | x8
  let mut v39: u32; // stack - 0x470
  let mut v40: u64; // d1 | stack - 0x7c0
  let mut v41: [u8; 16]; // q0 | stack - 0xa0
  let mut v42: [u8; 7]; // stack - 0x468
  let mut v43: u64; // d2 | stack - 0x7a8
  let mut v44: u64; // d0 | stack - 0x788
  let mut v45: u64; // d0 | stack - 0x469 | stack - 0x768
  let mut v46: [i64; 8]; // stack - 0x710 | stack - 0x890 | x8 | x9
  let mut v47: *mut i64; // stack - 0x4f0 | x8
  let mut v48: [u8; 336]; // stack - 0x670
  let mut v49: [u8; 16]; // q0 | stack - 0x4d8
  let mut v50: u16; // stack - 0x520
  let mut v51: u8; // stack - 0x3f8
  let mut v52: *mut [u8; 16]; // stack - 0x7d8 | x0 | x26 | x9
  let mut v53: *mut [u8; 16]; // stack + 0x0 | stack - 0x7e8 | stack - 0x860 | x10 | x19 | x21 | x8
  let mut v54: i64; // d1 | stack - 0x470 | stack - 0x878 | tmp_ldxn | x1 | x12 | x22 | x7 | x8
  let mut v55: i64; // q1 | stack - 0x3f0 | stack - 0x468 | tmp_ldxn | x0 | x10 | x23 | x8 | x9
  let mut v56: i64; // stack - 0x3f0 | stack - 0x710 | stack - 0x890 | tmp_ldxn | x0 | x10 | x19 | x8 | x9
  let mut v57: *mut (); // x0 | x22
  let mut v58: *mut [u8; 16]; // stack + 0x10 | stack - 0x7d8 | stack - 0x830 | stack - 0x840 | x0 | x1 | x23 | x9
  let mut v59: *mut [u8; 16]; // stack - 0x800 | x0 | x12 | x25 | x8 | x9
  let mut v60: *mut [u8; 16]; // stack - 0x400 | stack - 0x7e8 | stack - 0x800 | stack - 0x810 | stack - 0x838 | stack - 0x850 | x0 | x10 | x11 | x12 | x19 | x2 | x21 | x25 | x28 | x3 | x8 | x9
  let mut v61: *mut [u8; 16]; // stack - 0x810 | x0 | x10 | x11 | x9
  let mut v62: *mut [u8; 16]; // stack - 0x7e8 | stack - 0x8e0 | x0 | x19 | x21
  let mut v63: *mut u64; // stack - 0x3a0 | x0
  let mut v64: *mut *const (); // stack - 0x3f8 | stack - 0x470 | x0 | x19
  let mut v65: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x400 | stack - 0x7b8 | stack - 0x7d8 | stack - 0x7e0 | stack - 0x8e0 | x0 | x19 | x21 | x26 | x27
  let mut v66: *mut [u8; 16]; // stack + 0x10 | stack - 0x468 | stack - 0x830 | x0 | x23 | x28
  let mut v67: *mut (); // ram 0x1099eb500 | x0 | x21 | x23
  let mut v68: u64; // ram 0x1099eb508 | tmp_ldxn | x10 | x11 | x12 | x21 | x8
  let mut v69: i32; // w9
  let mut v70: u64; // x9
  let mut v71: *mut u8; // x10 | x12
  let mut v72: u32; // w11 | w13
  let mut v73: u64; // x11
  let mut v74: i64; // tmp_ldxn | x13 | x8
  let mut v75: u32; // stack - 0x3e8 | w11 | w23
  let mut v76: *mut u32; // stack - 0x880 | x13 | x24 | x6
  let mut v77: *mut [u8; 16]; // stack - 0x400 | stack - 0x800 | stack - 0x850 | x0 | x12 | x2 | x25 | x28 | x8 | x9
  let mut v78: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x400 | stack - 0x7e0 | x0 | x26
  let mut v79: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x400 | stack - 0x470 | x0 | x21 | x27
  let mut v80: u8; // stack - 0x3b0 | stack - 0x8c8 | w28 | w8
  let mut v81: *mut [u8; 16]; // stack - 0x400 | stack - 0x800 | stack - 0x818 | stack - 0x850 | x0 | x12 | x2 | x21 | x25 | x28 | x3 | x8 | x9
  let mut v82: *mut [u8; 16]; // stack - 0x400 | stack - 0x800 | stack - 0x850 | x0 | x12 | x2 | x25 | x28 | x8 | x9
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: u64; // d0 | d1 | d8 | q0 | q1 | stack - 0x3c0 | stack - 0x3d8 | stack - 0x430 | stack - 0x458 | stack - 0x680 | x21 | x8
  let mut v85: [u8; 16]; // d0 | q0
  let mut v86: [u8; 16]; // d0 | q0
  let mut v87: [u8; 16]; // d0 | q0
  let mut v88: [u8; 16]; // d0 | q0
  let mut v89: [u8; 16]; // d0 | q0
  let mut v90: u64; // d0 | d2 | q1 | stack - 0x3c0 | stack - 0x3d4
  let mut v91: *mut i64; // d0 | stack - 0x470 | x21 | x8
  let mut v92: [u8; 16]; // d0 | q0
  let mut v93: [u8; 16]; // d0 | q0
  let mut v94: [u8; 16]; // d0 | q0
  let mut v95: u64; // d2 | q0 | q2 | stack - 0x3b8 | stack - 0x3cc
  let mut v96: u64; // q0 | q2
  let mut v97: [u8; 16]; // d1 | q1
  let mut v98: [u8; 16]; // d2 | q2
  let mut v99: u64; // d4
  let mut v100: u64; // q4
  let mut v101: *mut [u8; 16]; // stack - 0x400 | stack - 0x8b0 | x0 | x21 | x8 | x9
  let mut v102: u64; // stack - 0x8a8 | x1 | x9
  let mut v103: u64; // stack - 0x8a0 | x0 | x10
  let mut v104: i64; // stack - 0x898 | x21 | x8
  let mut v105: *mut u64; // stack - 0x888 | x0 | x11
  let mut v106: *mut [u8; 16]; // d0 | stack - 0x400 | stack - 0x800 | stack - 0x850 | stack - 0x870 | x0 | x12 | x2 | x25 | x28 | x3 | x8 | x9
  let mut v107: u64; // stack - 0x848 | x11 | x8
  let mut v108: *mut [u8; 16]; // stack - 0x810 | stack - 0x838 | x0 | x10 | x11 | x21 | x9
  let mut v109: *mut [u8; 16]; // stack + 0x10 | stack - 0x830 | x1 | x23 | x9
  let mut v110: *mut [u8; 16]; // stack + 0x8 | stack - 0x7e0 | stack - 0x858 | x26 | x8 | x9
  let mut v111: *mut [u8; 16]; // q1 | stack - 0x7b8 | x0
  let mut v112: u64; // stack - 0x7b0 | x13
  let mut v113: u64; // q2 | stack - 0x7a0
  let mut v114: u64; // d1 | stack - 0x798
  let mut v115: u64; // q1 | stack - 0x790
  let mut v116: u64; // q0 | stack - 0x780
  let mut v117: u64; // d1 | stack - 0x778
  let mut v118: u64; // q1 | stack - 0x770
  let mut v119: u64; // q0 | stack - 0x461 | stack - 0x760
  let mut v120: u64; // d1 | stack - 0x459 | stack - 0x758
  let mut v121: u64; // q1 | stack - 0x451 | stack - 0x750
  let mut v122: u64; // d1 | stack - 0x449 | stack - 0x748
  let mut v123: u64; // q1 | stack - 0x441 | stack - 0x740
  let mut v124: u64; // d0 | stack - 0x439 | stack - 0x738
  let mut v125: u64; // q0 | stack - 0x431 | stack - 0x730
  let mut v126: u64; // d0 | stack - 0x429 | stack - 0x728
  let mut v127: u64; // d0 | q0 | stack - 0x3b1 | stack - 0x421 | stack - 0x720
  let mut v128: u64; // q0 | stack - 0x3a9 | stack - 0x419 | stack - 0x718 | x8
  let mut v129: u64; // stack - 0x6c0
  let mut v130: u32; // stack - 0x3e8 | stack - 0x6b8 | w11
  let mut v131: u32; // stack - 0x3e4 | stack - 0x6b4 | w12
  let mut v132: u32; // stack - 0x3e0 | stack - 0x6b0 | w13
  let mut v133: u32; // stack - 0x3dc | stack - 0x6ac | w14
  let mut v134: u16; // stack - 0x3d8 | stack - 0x6a8 | w8
  let mut v135: u16; // stack - 0x3d6 | stack - 0x6a6 | w9
  let mut v136: u32; // stack - 0x3c4 | stack - 0x694 | w10
  let mut v137: u64; // stack - 0x3b0 | stack - 0x680 | w8 | x8 | x9
  let mut v138: [u8; 14]; // stack - 0x51e
  let mut v139: u64; // stack - 0x500 | x8
  let mut v140: u64; // stack - 0x4e8
  let mut v141: [u8; 16]; // q2 | stack - 0x4c8
  let mut v142: [u8; 16]; // q1 | stack - 0x4b8
  let mut v143: u64; // d0 | stack - 0x4a8
  let mut v144: u64; // q0 | stack - 0x4a0
  let mut v145: u64; // d0 | stack - 0x498
  let mut v146: u64; // q0 | stack - 0x490
  let mut v147: u64; // d2 | stack - 0x488
  let mut v148: u64; // q2 | stack - 0x480
  let mut v149: u64; // stack - 0x478 | x8
  let mut v150: u32; // stack - 0x46c
  let mut v151: u8; // stack - 0x461
  let mut v152: [u8; 7]; // stack - 0x460
  let mut v153: u8; // stack - 0x459
  let mut v154: [u8; 7]; // stack - 0x458
  let mut v155: u8; // stack - 0x451
  let mut v156: [u8; 7]; // stack - 0x450
  let mut v157: u8; // stack - 0x449
  let mut v158: [u8; 7]; // stack - 0x448
  let mut v159: u8; // stack - 0x441
  let mut v160: [u8; 7]; // stack - 0x440
  let mut v161: u8; // stack - 0x439
  let mut v162: [u8; 7]; // stack - 0x438
  let mut v163: u8; // stack - 0x431
  let mut v164: [u8; 7]; // stack - 0x430
  let mut v165: u8; // stack - 0x429
  let mut v166: [u8; 7]; // stack - 0x3b8 | stack - 0x428
  let mut v167: u8; // stack - 0x3b1 | stack - 0x421
  let mut v168: [u8; 7]; // stack - 0x420
  let mut v169: u8; // stack - 0x3a9 | stack - 0x419
  let mut v170: [u8; 7]; // stack - 0x3a8 | stack - 0x418
  let mut v171: u8; // stack - 0x411
  let mut v172: *mut u64; // stack - 0x3a0 | stack - 0x410 | x8
  let mut v173: [u8; 7]; // stack - 0x3f7
  let mut v174: i64; // d1 | stack - 0x3f0 | x10 | x8
  let mut v175: u32; // stack - 0x3c8 | stack - 0x3e8 | stack - 0x6b8 | w11
  let mut v176: u32; // stack - 0x3c4 | stack - 0x3e4 | stack - 0x6b4 | w12
  let mut v177: u32; // stack - 0x3e0 | stack - 0x6b0 | w13
  let mut v178: u32; // stack - 0x3dc | stack - 0x6ac | w14
  let mut v179: u16; // stack - 0x3d8 | stack - 0x6a8 | w8
  let mut v180: u16; // stack - 0x3d6 | stack - 0x6a6 | w9
  let mut v181: u32; // stack - 0x3d4
  let mut v182: u32; // stack - 0x3d0
  let mut v183: u32; // stack - 0x3cc
  let mut v184: u32; // stack - 0x3c8 | stack - 0x3e8
  let mut v185: u32; // stack - 0x3c4 | stack - 0x3e4 | stack - 0x694 | w10
  let mut v186: u64; // d0 | d3 | stack - 0x3c0 | stack - 0x430
  let mut v187: [u8; 7]; // stack - 0x3b8 | stack - 0x428
  let mut v188: u8; // stack - 0x3b1 | stack - 0x421
  let mut v189: u8; // stack - 0x3b0 | stack - 0x680 | w8
  let mut v190: [u8; 6]; // stack - 0x3af
  let mut v191: u8; // stack - 0x3a9 | stack - 0x419
  let mut v192: [u8; 7]; // stack - 0x3a8 | stack - 0x418
  let mut v193: u8; // stack - 0x3a1
  let mut v194: *mut u64; // stack - 0x3a0 | x0 | x8
  let mut v195: u64; // stack - 0x398
  let mut v196: u64; // stack - 0x390
  let mut v197: u64; // stack - 0x388
  let mut v198: u64; // stack - 0x380
  let mut v199: u64; // stack - 0x378
  let mut v200: [u8; 16]; // q0 | stack - 0x360 | stack - 0x370
  let mut v201: [u8; 16]; // q0 | stack - 0x360 | stack - 0x370
  let mut v202: u64; // stack - 0x350
  let mut v203: u8; // stack - 0x348
  let mut v204: u64; // d0 | stack - 0x110
  let mut v205: u64; // q0 | stack - 0x108
  let mut v206: u64; // d1 | stack - 0x100
  let mut v207: u64; // q1 | stack - 0xf8
  let mut v208: u64; // d0 | stack - 0xd0
  let mut v209: u64; // q0 | stack - 0xc8
  let mut v210: u64; // d1 | stack - 0xc0
  let mut v211: u64; // q1 | stack - 0xb8
  let mut v212: *mut u64; // stack - 0x410 | stack - 0xb0 | x8
  let mut v213: u8; // stack - 0x90 | w8
  
  v34 = a10;
  v33 = a9;
  v53 = a9;
  v110 = a10;
  v54 = *(*a9 as *mut i64);
  *(*a9 as *mut i64) = v54 + 1;
  if v54 > -1 {
    v54 = *(*a3 as *mut i64);
    *(*a3 as *mut i64) = v54 + 1;
    if v54 > -1 {
      v79 = v37 as *mut [u8; 16];
      v64 = CLOUD_URL;
      v54 = a8;
      v76 = a7;
      if dat_1099eb4f0 != 0 {
        /* kuna: unstructured goto to label_101cbdd24 */ panic!("kuna: unstructured goto to label_101cbdd24");
      }
      loop {
        v68 = dat_1099eb508;
        v67 = dat_1099eb500;
        v65 = 0x1099eb500 as *mut [u8; 16];
        v37[0] = 0xffffffffffffffff;
        *(&mut (*v79)[8] as *mut [u8; 16]) = v22._0_16_;
        v60 = a4;
        __RNvMs2_Cscl3pExGUeai_11http_clientNtB5_19HttpClientWithProxy3new(&mut v38,a3,a4,v37);
        v77 = a3;
        v81 = a4;
        if 0 <= (v68 as i64) {
          /* kuna: unstructured goto to label_101cbc6f0 */ panic!("kuna: unstructured goto to label_101cbc6f0");
        }
        a3 = core::ptr::null_mut__;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a3,v68);
          v77 = a3;
          v81 = a4;
// label_101cbc6f0:
          if v68 == 0 {
            v57 = 0x1 as *mut ();
            a3 = v77;
            /* kuna: unstructured goto to label_101cbc738 */ panic!("kuna: unstructured goto to label_101cbc738");
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a3 = 0x1 as *mut [u8; 16];
          v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v68,1) as *mut ();
          a4 = v77;
          if !(v57 == core::ptr::null_mut__) {
            break;
          }
        }
        memcpy(v57,v67,v68);
// label_101cbc738:
        a7 = &mut v39;
        *(v79[0x2a] as *mut u64) = v186;
        *(&mut v79[0x2a][8] as *mut u64) = CONCAT17(v188,v187);
        *(v79[0x2b] as *mut u64) = CONCAT17(v191,CONCAT61(v190,v189));
        *(&mut v79[0x2b][8] as *mut u64) = CONCAT17(v193,v192);
        v172 = v194;
        *(v79[0x26] as *mut *mut [u8; 16]) = v38;
        *(&mut v79[0x26][8] as *mut u64) = CONCAT71(v173,v51);
        *(v79[0x27] as *mut i64) = v174;
        *(&mut v79[0x27][8] as *mut u64) = CONCAT44(v176,v175);
        v29._4_4_ = v178;
        v29._0_4_ = v177;
        v29._8_2_ = v179;
        v29._10_2_ = v180;
        v29._12_4_ = v181;
        v31._4_4_ = v183;
        v31._0_4_ = v182;
        v31._8_4_ = v184;
        v31._12_4_ = v185;
        v79[0x28] = v29._0_16_;
        v79[0x29] = v31._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x98,8) as *mut [u8; 16];
        v82 = v77;
        if v58 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x98);
          v60 = a3;
          /* kuna: unstructured goto to label_101cbdd68 */ panic!("kuna: unstructured goto to label_101cbdd68");
        }
        v83._8_8_ = 1;
        v83._0_8_ = 1;
        v84 = *(v79[0x2a] as *mut u64);
        v90 = *(&mut v79[0x2a][8] as *mut u64);
        v95 = *(v79[0x2b] as *mut u64);
        v96 = *(&mut v79[0x2b][8] as *mut u64);
        v99 = *(v79[0x28] as *mut u64);
        v100 = *(&mut v79[0x28][8] as *mut u64);
        v58[4] = v79[0x29];
        *(v58[5] as *mut u64) = v84;
        *(&mut v58[5][8] as *mut u64) = v90;
        *(v58[6] as *mut u64) = v95;
        *(&mut v58[6][8] as *mut u64) = v96;
        v84 = *(v79[0x26] as *mut u64);
        v90 = *(&mut v79[0x26][8] as *mut u64);
        v95 = *(v79[0x27] as *mut u64);
        v96 = *(&mut v79[0x27][8] as *mut u64);
        *v58 = v83._0_16_;
        *(v58[1] as *mut u64) = v84;
        *(&mut v58[1][8] as *mut u64) = v90;
        *(v58[7] as *mut *mut u64) = v172;
        *(v58[2] as *mut u64) = v95;
        *(&mut v58[2][8] as *mut u64) = v96;
        *(v58[3] as *mut u64) = v99;
        *(&mut v58[3][8] as *mut u64) = v100;
        v58[7][8] = 0;
        *(v58[8] as *mut u64) = v68;
        *(&mut v58[8][8] as *mut *mut ()) = v57;
        *(v58[9] as *mut u64) = v68;
        v52 = v58;
        if *(*(v64 as *mut [u8; 16]) as *mut i64) != 0 {
          /* kuna: unstructured goto to label_101cbdd98 */ panic!("kuna: unstructured goto to label_101cbdd98");
        }
// label_101cbc7b4:
        v157 = 0;
        v156 = 0;
        v150 = 0;
        v39 = 0;
        v153 = 0;
        v152 = 0;
        __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v38,&mut v39,*(*v65 as *mut u64),*(&mut (*v65)[8] as *mut u64));
        v64 = v38 as *mut *const ();
        v58 = a11;
        if v38 == 0xffffffffffffffff as *mut [u8; 16] {
// label_101cbde54:
          __RNCNvNtCsf6Ugp14WWaS_9delta_app13cloud_session9cloud_url0B5_(v51);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v91 = CONCAT71(v173,v51) as *mut i64;
        v56 = v174;
        loop {
          v55 = v56;
          v39 = SUB84(v91,0);
          v150 = SUB74((v173 as [u8; 7]) >> 0x18,0);
          if v55 == 0 {
            v151 = 0;
            v42 = 0;
            /* kuna: unstructured goto to label_101cbc8cc */ panic!("kuna: unstructured goto to label_101cbc8cc");
          }
          v71 = (v91 as i64 + v55 + -1) as *mut u8;
          v69 = (*v71 as u8) as u32;
          if v69 <= -1 {
            v71 = (v91 as i64 + v55 + -2) as *mut u8;
            v7 = *v71;
            if -0x40 <= v7 as u8 { // branch-flip
              v72 = (v7 as u8) as i32 & 0x1f;
            }
            else {
              v71 = (v91 as i64 + v55 + -3) as *mut u8;
              v8 = *v71;
              if 0xc0 <= (v8 as u8) { // branch-flip
                v72 = (v8 as u8) as i32 & 0xf;
              }
              else {
                v71 = (v91 as i64 + v55 + -4) as *mut u8;
                v72 = v8 & 0x3f | (*v71 & 7) << 6;
              }
              v72 = v7 & 0x3f | v72 << 6;
            }
            v69 = v69 & 0x3f | v72 << 6;
          }
          v56 = v71 as i64 - v91 as i64;
          if !(v69 == 0x2f) {
            break;
          }
        }
        v151 = ((v55 as u64) >> 0x38) as u8;
        v42 = SUB87(v55,0);
        if (v55 != 0x15 || ((*v91 != 0x2f2f3a7370747468 || v91[1] != 0x657a2e64756f6c63) || *((v91 as i64 + 0xd) as *mut i64) != 0x7665642e64657a2e)) {
// label_101cbc8cc:
          v38 = &mut v39 as *mut [u8; 16];
          v173 = 0x101ceb5;
          v51 = 0x94;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v40,0x1093829b0,&mut v38);
          a4 = v60;
          v65 = v111;
        }
        else {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut [u8; 16];
          if v65 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
          }
          v65[1][0] = 0x76;
          *v65 = dat_107dd3e2f;
          v40 = 0x11;
          v111 = v65;
          v112 = 0x11;
          a4 = v60;
          v65 = v111;
        }
        if v64 as *mut [u8; 16] != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v64,1);
          v65 = v111;
        }
        v111 = v65;
        a8 = *(*v58 as *mut i64);
        *((a8 + 0x568) as *mut i64) = *((a8 + 0x568) as *mut i64) + 1;
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common20cloud_model_provider18CloudModelProviderECsf6Ugp14WWaS_9delta_app(v41,a8 + 0x28);
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v37,v41);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v42,v41);
        v150 = SUB84((a8 as u64) >> 0x20,0);
        v36 = v150;
        v39 = SUB84(a8,0);
        v35 = v39;
        __RNvMs_NtCs5yj3heXl1W2_12delta_common20cloud_model_providerNtB4_18CloudModelProvider3new(&mut v38,&mut v39);
        v56 = CONCAT17(v153,v152);
        if v56 != -1 {
          v55 = *((v56 + 8) as *mut i64);
          *((v56 + 8) as *mut i64) = v55 + -1;
          LORelease();
          if v55 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,0x50,8);
          }
        }
        if *((a8 + 0x148) as *mut i64) != 0 { // branch-flip
          v84 = *((*((a8 + 0x140) as *mut i64) + *((a8 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
        }
        else {
          v84 = 0;
        }
        v90 = *(&mut (*v79)[8] as *mut u64);
        v29._0_16_ = v79[1];
        *(v79[0x28] as *mut u64) = *(*v79 as *mut u64);
        *(&mut v79[0x28][8] as *mut u64) = v90;
        v79[0x29] = v29._0_16_;
        v153 = SUB161(dat_107dd5470,0xf);
        v152 = SUB167(dat_107dd5470,8);
        v151 = SUB161(dat_107dd5470,7);
        v42 = SUB167(dat_107dd5470,0);
        v155 = ((v84 as u64) >> 0x38) as u8;
        v154 = v84 as [u8; 7];
        v39 = 5;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a8,&mut v39);
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common20cloud_model_provider18CloudModelProviderECsf6Ugp14WWaS_9delta_app(&mut v43,a8 + 0x28,v41,&mut v38);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a8);
        v65 = v52;
        v56 = *(*v52 as *mut i64);
        *(*v52 as *mut i64) = v56 + 1;
        if v56 < 0 {
          break;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        v29._0_16_ = dat_106fe71c0;
        if v59 != core::ptr::null_mut__ {
          *(*v59 as *mut u64) = 1;
          *(&mut (*v59)[8] as *mut u64) = 1;
          *(v59[1] as *mut *mut [u8; 16]) = v65;
          *(&mut v59[1][8] as *mut [u8; 16]) = dat_106fe71c0;
          v59[4][0] = 0;
          v56 = *(*v65 as *mut i64);
          *(*v65 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          v56 = *(*v59 as *mut i64);
          *(*v59 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
          a3 = v59;
          if v60 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdce8 */ panic!("kuna: unstructured goto to label_101cbdce8");
          }
          v97._8_8_ = 1;
          v97._0_8_ = 1;
          *v60 = v97._0_16_;
          v60[1] = v29._0_16_;
          *(v60[4] as *mut u64) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
          v64 = v60 as *mut *const ();
          if v61 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdd00 */ panic!("kuna: unstructured goto to label_101cbdd00");
          }
          v85._8_8_ = 1;
          v85._0_8_ = 1;
          *v61 = v85._0_16_;
          *(v61[1] as *mut *mut [u8; 16]) = v65;
          *(&mut v61[1][8] as *mut *mut [u8; 16]) = v59;
          *(v61[2] as *mut *mut [u8; 16]) = v60;
          v56 = *(*v82 as *mut i64);
          *(*v82 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          v56 = *(*v61 as *mut i64);
          *(*v61 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
          if v62 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdcf4 */ panic!("kuna: unstructured goto to label_101cbdcf4");
          }
          v86._8_8_ = 1;
          v86._0_8_ = 1;
          *v62 = v86._0_16_;
          *(v62[1] as *mut *mut [u8; 16]) = v82;
          *(&mut v62[1][8] as *mut *mut [u8; 16]) = v81;
          *(v62[2] as *mut *mut [u8; 16]) = v61;
          *(&mut v62[2][8] as *mut u64) = 0x1095ed908;
          v56 = *(*v62 as *mut i64);
          *(*v62 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          __RNvMNtCs9gzNNEMJy83_12delta_runner12mcp_protocolNtB2_17McpProtocolClient3new(&mut v38,v62,0x1095ee6a8);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
          v64 = v62 as *mut *const ();
          if v63 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdcf4 */ panic!("kuna: unstructured goto to label_101cbdcf4");
          }
          *v63 = 1;
          v63[1] = 1;
          v63[2] = v62 as u64;
          v18[8] = v51;
          v18._0_8_ = v38 as u64;
          v18._9_7_ = v173;
          *(&mut v63[3] as *mut [u8; 16]) = v18._0_16_;
          v63[5] = v174;
          __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache3new(&mut v44,v63,0x1095ee6c8);
          v56 = *(*v65 as *mut i64);
          *(*v65 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          v56 = *(*v59 as *mut i64);
          *(*v59 as *mut i64) = v56 + 1;
          if v56 < 0 {
            break;
          }
          if *a6 == -1 {
            a3 = 0xffffffffffffffff as *mut [u8; 16];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
            v60 = a3;
            if v64 as *mut [u8; 16] != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_101cbcbb8 */ panic!("kuna: unstructured goto to label_101cbcbb8");
            }
            /* kuna: unstructured goto to label_101cbdd0c */ panic!("kuna: unstructured goto to label_101cbdd0c");
          }
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,a6);
          a3 = v38;
          v22._1_7_ = v173;
          v22[0] = v51;
          v22._8_8_ = v174;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
          v60 = a3;
          if v64 as *mut [u8; 16] == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdd0c */ panic!("kuna: unstructured goto to label_101cbdd0c");
          }
// label_101cbcbb8:
          v87._8_8_ = 1;
          v87._0_8_ = 1;
          *((v64 as i64 + 0x10) as *mut [u8; 16]) = ZEXT816(0);
          *((v64 as i64 + 0x20) as *mut [u8; 16]) = ZEXT816(0);
          *(v64 as *mut [u8; 16]) = v87._0_16_;
          *(*((v64 as i64 + 0x30) as *mut [u8; 16]) as *mut u64) = 0;
          *(&mut (*((v64 as i64 + 0x30) as *mut [u8; 16]))[8] as *mut u64) = 0xffffffffffffffff;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
          a3 = v60;
          if v62 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdd00 */ panic!("kuna: unstructured goto to label_101cbdd00");
          }
          v88._8_8_ = 1;
          v88._0_8_ = 1;
          *v62 = v88._0_16_;
          *(v62[1] as *mut u64) = 0;
          *(&mut v62[1][8] as *mut u64) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v105 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
          if v105 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_101cbdce8 */ panic!("kuna: unstructured goto to label_101cbdce8");
          }
          v109 = v58;
          *v105 = 1;
          v105[1] = 1;
          v105[2] = v60 as u64;
          v105[3] = v22._0_8_;
          v105[4] = v22._8_8_;
          v105[5] = v65 as u64;
          v105[6] = v59 as u64;
          v105[7] = v64 as u64;
          v105[8] = v62 as u64;
          if *((a8 + 0x408) as *mut i64) != 0 {
            v56 = 0;
            v70 = *((a8 + 0x3f8) as *mut u64);
            v55 = *((a8 + 0x3f0) as *mut i64);
            v29._0_16_ = ZEXT816(0x6363636363636363);
            v73 = v70 & 0xc71ac4e68ddd59f2;
            v98._0_8_ = *((v55 + v73) as *mut u64);
            v98._8_8_ = 0;
            v68 = CONCAT17(-((v98._0_8_ >> 0x38) as u8 == SUB161(v29._0_16_,7)),CONCAT16(-((v98._0_8_ >> 0x30) as u8 == SUB161(v29._0_16_,6)),CONCAT15(-((v98._0_8_ >> 0x28) as u8 == SUB161(v29._0_16_,5)),CONCAT14(-((v98._0_8_ >> 0x20) as u8 == SUB161(v29._0_16_,4)),CONCAT13(-((v98._0_8_ >> 0x18) as u8 == SUB161(v29._0_16_,3)),CONCAT12(-((v98._0_8_ >> 0x10) as u8 == SUB161(v29._0_16_,2)),CONCAT11(-((v98._0_8_ >> 8) as u8 == SUB161(v29._0_16_,1)),-(v98._0_8_ as u8 == SUB161(v29._0_16_,0))))))))) & 0x8080808080808080;
            loop {
              if v68 != 0 {
                v9 = (v68 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v68 >> 7 & 0xff00ff00ff00ff) << 8;
                v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
                v74 = v55 + (v73 + ((LZCOUNT(v9 >> 0x20 | v9 << 0x20) as u64) >> 3) & v70) * -0x20;
                if !(*((v74 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v74 + -0x20) as *mut i64) == -0x2d620ed814110a65) {
                  v68 = v68 - 1 & v68;
                  continue;
                }
                v56 = *((v74 + -0x10) as *mut i64);
                (**((*((v74 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v38,v56);
                if !(CONCAT71(v173,v51) != -0x38e53b197222a60e || v38 != 0xd29df127ebeef59b as *mut [u8; 16]) {
                  __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings9proxy_url(&mut v45,v56 + 0x1e0);
                  /* kuna: unstructured goto to label_101cbcd38 */ panic!("kuna: unstructured goto to label_101cbcd38");
                }
                __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095f6c60);
                /* kuna: unstructured goto to label_101cbde30 */ panic!("kuna: unstructured goto to label_101cbde30");
              }
              if NEON_umaxv(CONCAT17(-(SUB161(v98._0_16_,7) == 0xff),CONCAT16(-(SUB161(v98._0_16_,6) == 0xff),CONCAT15(-(SUB161(v98._0_16_,5) == 0xff),CONCAT14(-(SUB161(v98._0_16_,4) == 0xff),CONCAT13(-(SUB161(v98._0_16_,3) == 0xff),CONCAT12(-(SUB161(v98._0_16_,2) == 0xff),CONCAT11(-(SUB161(v98._0_16_,1) == 0xff),-(SUB161(v98._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v56 += 8;
              v73 = v73 + v56 & v70;
              v98._0_8_ = *((v55 + v73) as *mut u64);
              v98._8_8_ = 0;
              v68 = CONCAT17(-((v98._0_8_ >> 0x38) as u8 == SUB161(v29._0_16_,7)),CONCAT16(-((v98._0_8_ >> 0x30) as u8 == SUB161(v29._0_16_,6)),CONCAT15(-((v98._0_8_ >> 0x28) as u8 == SUB161(v29._0_16_,5)),CONCAT14(-((v98._0_8_ >> 0x20) as u8 == SUB161(v29._0_16_,4)),CONCAT13(-((v98._0_8_ >> 0x18) as u8 == SUB161(v29._0_16_,3)),CONCAT12(-((v98._0_8_ >> 0x10) as u8 == SUB161(v29._0_16_,2)),CONCAT11(-((v98._0_8_ >> 8) as u8 == SUB161(v29._0_16_,1)),-(v98._0_8_ as u8 == SUB161(v29._0_16_,0))))))))) & 0x8080808080808080;
            }
          }
          v45 = 0xffffffffffffffff;
// label_101cbcd38:
          v42 = SUB87((v45 as u64) >> 8,0);
          v150._3_1_ = v45 as u8;
          v152 = ((v119 as u64) >> 8) as [u8; 7];
          v151 = v119 as u8;
          v154 = ((v120 as u64) >> 8) as [u8; 7];
          v153 = v120 as u8;
          v156 = ((v121 as u64) >> 8) as [u8; 7];
          v155 = v121 as u8;
          v170 = ((v128 as u64) >> 8) as [u8; 7];
          v169 = v128 as u8;
          v166 = ((v126 as u64) >> 8) as [u8; 7];
          v165 = v126 as u8;
          v168 = ((v127 as u64) >> 8) as [u8; 7];
          v167 = v127 as u8;
          v162 = ((v124 as u64) >> 8) as [u8; 7];
          v161 = v124 as u8;
          v164 = ((v125 as u64) >> 8) as [u8; 7];
          v163 = v125 as u8;
          v158 = ((v122 as u64) >> 8) as [u8; 7];
          v157 = v122 as u8;
          v160 = ((v123 as u64) >> 8) as [u8; 7];
          v159 = v123 as u8;
          v178 = (CONCAT17(v157,v156) >> 0x20) as u32;
          v177 = ((v121 as u64) >> 8) as u32;
          v181 = (CONCAT17(v159,v158) >> 0x20) as u32;
          v180 = ((v122 as u64) >> 0x18) as u16;
          v179 = ((v122 as u64) >> 8) as u16;
          v183 = (CONCAT17(v161,v160) >> 0x20) as u32;
          v182 = ((v123 as u64) >> 8) as u32;
          v185 = (CONCAT17(v163,v162) >> 0x20) as u32;
          v184 = ((v124 as u64) >> 8) as u32;
          v186 = CONCAT17(v165,v164);
          v187 = v166;
          v190 = ((v127 as u64) >> 0x10) as [u8; 6];
          v189 = ((v127 as u64) >> 8) as u8;
          v38 = CONCAT44(v150,v39) as *mut [u8; 16];
          v13._8_7_ = v42;
          v13._0_8_ = v38 as u64;
          v13[0xf] = v151;
          v174 = CONCAT17(v153,v152);
          v14._8_7_ = v154;
          v14._0_8_ = v174;
          v14[0xf] = v155;
          v173 = SUB167(v13._0_16_,9);
          v51 = ((v45 as u64) >> 8) as u8;
          v176 = SUB164(v14._0_16_,0xc);
          v175 = ((v120 as u64) >> 8) as u32;
          v188 = v167;
          v191 = v169;
          v192 = v170;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
          v64 = a1 as *mut *const (); // branch-flip
          if a3 != core::ptr::null_mut__ {
            *(*a3 as *mut u64) = 1;
            *(&mut (*a3)[8] as *mut u64) = 1;
            *(&mut a3[3][1] as *mut u64) = CONCAT44(v178,v177);
            *(&mut a3[3][9] as *mut u64) = CONCAT44(v181,CONCAT22(v180,v179));
            *(&mut a3[4][1] as *mut u64) = CONCAT44(v183,v182);
            *(&mut a3[4][9] as *mut u64) = CONCAT44(v185,v184);
            *(&mut a3[5][1] as *mut u64) = v186;
            *(&mut a3[5][9] as *mut u64) = CONCAT17(v188,v187);
            *(a3[6] as *mut u64) = CONCAT62(v190,CONCAT11(v189,v188));
            *(&mut a3[6][8] as *mut u64) = CONCAT71(v192,v191);
            v19[8] = v51;
            v19._0_8_ = v38 as u64;
            v19._9_7_ = v173;
            v24._8_4_ = v175;
            v24._0_8_ = v174;
            v24._12_4_ = v176;
            *(&mut a3[1][1] as *mut [u8; 16]) = v19._0_16_;
            a3[1][0] = 0;
            *(&mut a3[2][1] as *mut [u8; 16]) = v24._0_16_;
            v56 = *(*a3 as *mut i64);
            *(*a3 as *mut i64) = v56 + 1;
            if v56 < 0 {
              break;
            }
            __RNvNtCs9gzNNEMJy83_12delta_runner11runner_auth18runner_environment(v46);
            v56 = v46[0];
            if v46[0] == 2 {
              v55 = *(*v61 as *mut i64);
              *(*v61 as *mut i64) = v55 + 1;
              if v55 < 0 {
                break;
              }
              v107 = 0x1095ed908;
              v108 = v61;
// label_101cbce8c:
              v29._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionE7observeNtNtCs5yj3heXl1W2_12delta_common20cloud_model_provider18CloudModelProviderNCNvMs7_BV_BT_3news_0EBX_(v58,&mut v43);
              v102 = SUB168(v29._0_16_,8);
              v103 = SUB168(v29._0_16_,0);
              v104 = *(*a1 as *mut i64);
              if v104 != -1 { // branch-flip
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,a1);
                v62 = v53;
                v90 = *(a1[4] as *mut u64);
                v95 = *(&mut a1[4][8] as *mut u64);
                v188 = ((v95 as u64) >> 0x38) as u8;
                v187 = v95 as [u8; 7];
                v80 = a1[5][0];
                v5 = *(&mut a1[2][8] as *mut u16);
                v6 = *(&mut a1[2][10] as *mut u16);
                v4 = *(&mut a1[3][0xc] as *mut u32);
                v75 = *(&mut a1[1][8] as *mut u32);
                v2 = *(&mut a1[1][0xc] as *mut u32);
                v1 = *(a1[2] as *mut u32);
                v3 = *(&mut a1[2][4] as *mut u32);
                v84 = *(&mut a1[2][8] as *mut u64);
                v182 = ((*(&mut a1[2][0xc] as *mut u64) as u64) >> 0x20) as u32;
                v181 = *(&mut a1[2][0xc] as *mut u64) as u32;
                v184 = ((*(&mut a1[3][4] as *mut u64) as u64) >> 0x20) as u32;
                v183 = *(&mut a1[3][4] as *mut u64) as u32;
                *(v79[2] as *mut u64) = *(a1[2] as *mut u64);
                *(&mut v79[2][8] as *mut u64) = v84;
                *(v79[3] as *mut u64) = CONCAT44(v183,v182);
                *(&mut v79[3][8] as *mut u64) = CONCAT44(v4,v184);
                *(v79[4] as *mut u64) = v90;
                *(&mut v79[4][8] as *mut u64) = v95;
                v84 = CONCAT17(v191,CONCAT61(v190,v80));
                v20[8] = v51;
                v20._0_8_ = v38 as u64;
                v20._9_7_ = v173;
                v26._8_4_ = v75;
                v26._0_8_ = v174;
                v26._12_4_ = v2;
                *v79 = v20._0_16_;
                v79[1] = v26._0_16_;
                v68 = *(v53[1] as *mut u64);
                v137 = v84;
                v175 = v75;
                v176 = v2;
                v177 = v1;
                v178 = v3;
                v179 = v5;
                v180 = v6;
                v185 = v4;
                v186 = v90;
                v189 = v80;
                if (0xfffffffffffffff0 <= v68 || ((v68 as u32) >> 3 & 1 != 0)) {
// label_101cbcf4c:
                  a4 = 0xffffffff as *mut [u8; 16];
                  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v53[1],0);
                }
                else {
                  if *(v53[1] as *mut u64) != v68 {
                    /* kuna: unstructured goto to label_101cbcf4c */ panic!("kuna: unstructured goto to label_101cbcf4c");
                  }
                  *(v53[1] as *mut u64) = v68 + 0x10;
                }
                v110 = *(&mut v62[3][8] as *mut *mut [u8; 16]);
                v41._0_16_ = v62[4];
                v213 = v62[5][0];
                v65 = &mut v62[1];
                v68 = *(*v65 as *mut u64);
                *(*v65 as *mut u64) = v68 - 0x10;
                LORelease();
                if v68 & 0xfffffffffffffff2 == 0x12 {
                  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v65);
                }
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,v37);
                v84 = *(v79[4] as *mut u64);
                v186 = v84;
                v188 = ((*(&mut v79[4][8] as *mut u64) as u64) >> 0x38) as u8;
                v187 = *(&mut v79[4][8] as *mut u64) as [u8; 7];
                v189 = v137 as u8;
                v90 = *(&mut v79[2][0xc] as *mut u64);
                v95 = *(&mut v79[3][4] as *mut u64);
                v182 = ((v90 as u64) >> 0x20) as u32;
                v181 = v90 as u32;
                v184 = ((v95 as u64) >> 0x20) as u32;
                v183 = v95 as u32;
                v179 = v134;
                v180 = v135;
                v185 = v136;
                v175 = v130;
                v176 = v131;
                v177 = v132;
                v178 = v133;
                v55 = *(*v82 as *mut i64);
                *(*v82 as *mut i64) = v55 + 1;
                if v55 < 0 {
                  break;
                }
                v55 = *(*v108 as *mut i64);
                *(*v108 as *mut i64) = v55 + 1;
                if v55 < 0 {
                  break;
                }
                v55 = **((a8 + 0x278) as *mut *mut i64);
                **((a8 + 0x278) as *mut *mut i64) = v55 + 1;
                if v55 < 0 {
                  break;
                }
                v78 = (a8 + 0x278) as *mut [u8; 16];
                v91 = *(*v78 as *mut *mut i64);
                v96 = *((a8 + 0x280) as *mut u64);
                *(v79[0x1e] as *mut *mut i64) = v91;
                *(&mut v79[0x1e][8] as *mut u64) = v96;
                v55 = *v91;
                *v91 = v55 + 1;
                if v55 < 0 {
                  break;
                }
                v106 = *(v79[0x1e] as *mut *mut [u8; 16]);
                v29._0_16_ = v79[0x1e];
                v157 = ((v133 as u32) >> 0x18) as u8;
                v156 = CONCAT44(v133,v132) as [u8; 7];
                v159 = ((v90 as u64) >> 0x18) as u8;
                v158 = CONCAT44(v181,CONCAT22(v135,v134)) as [u8; 7];
                v161 = ((v95 as u64) >> 0x18) as u8;
                v160 = CONCAT44(v183,v182) as [u8; 7];
                v163 = ((v136 as u32) >> 0x18) as u8;
                v162 = CONCAT44(v136,v184) as [u8; 7];
                v165 = ((v84 as u64) >> 0x38) as u8;
                v164 = v84 as [u8; 7];
                v168 = CONCAT61(v190,v137 as u8);
                v169 = v191;
                v21[8] = v51;
                v21._0_8_ = v38 as u64;
                v21._9_7_ = v173;
                v27._8_4_ = v130;
                v27._0_8_ = v174;
                v27._12_4_ = v131;
                v151 = ((v173 as [u8; 7]) >> 0x30) as u8;
                v42 = SUB167(v21._0_16_,8);
                v150 = SUB84((v38 as u64) >> 0x20,0);
                v39 = SUB84(v38,0);
                v155 = ((v131 as u32) >> 0x18) as u8;
                v154 = SUB167(v27._0_16_,8);
                v153 = ((v174 as u64) >> 0x38) as u8;
                v152 = v174 as [u8; 7];
                v166 = v187;
                v167 = v188;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut [u8; 16];
                if v65 != core::ptr::null_mut__ { // branch-flip
                  *(v65[2] as *mut u64) = CONCAT17(v157,v156);
                  *(&mut v65[2][8] as *mut u64) = CONCAT17(v159,v158);
                  *(v65[3] as *mut u64) = CONCAT17(v161,v160);
                  *(&mut v65[3][8] as *mut u64) = CONCAT17(v163,v162);
                  *(v65[4] as *mut u64) = CONCAT17(v165,v164);
                  *(&mut v65[4][8] as *mut u64) = CONCAT17(v167,v166);
                  v15[7] = v153;
                  v15._0_7_ = v152;
                  v15._8_7_ = v154;
                  v15[0xf] = v155;
                  *(*v65 as *mut u64) = CONCAT44(v150,v39);
                  *(&mut (*v65)[8] as *mut u64) = CONCAT17(v151,v42);
                  v65[1] = v15._0_16_;
                  *(v65[5] as *mut u64) = CONCAT17(v169,v168);
                  *(&mut v65[5][8] as *mut *mut [u8; 16]) = v82;
                  *(v65[6] as *mut *mut [u8; 16]) = v81;
                  *(&mut v65[6][8] as *mut *mut [u8; 16]) = v108;
                  *(v65[7] as *mut u64) = v107;
                  *(&mut v65[7][8] as *mut [u8; 16]) = v29._0_16_;
                  v55 = *v47;
                  *v47 = v55 + -1;
                  LORelease();
                  if v55 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v47);
                  }
                  v55 = *(*a3 as *mut i64);
                  *(*a3 as *mut i64) = v55 + 1;
                  if v55 < 0 {
                    break;
                  }
                  v55 = *(*v82 as *mut i64);
                  *(*v82 as *mut i64) = v55 + 1;
                  if v55 < 0 {
                    break;
                  }
                  v157 = ((*(a2[2] as *mut u64) as u64) >> 0x38) as u8;
                  v156 = *(a2[2] as *mut u64) as [u8; 7];
                  v159 = ((*(&mut a2[2][8] as *mut u64) as u64) >> 0x38) as u8;
                  v158 = *(&mut a2[2][8] as *mut u64) as [u8; 7];
                  v161 = ((*(a2[3] as *mut u64) as u64) >> 0x38) as u8;
                  v160 = *(a2[3] as *mut u64) as [u8; 7];
                  v163 = ((*(&mut a2[3][8] as *mut u64) as u64) >> 0x38) as u8;
                  v162 = *(&mut a2[3][8] as *mut u64) as [u8; 7];
                  v165 = ((*(a2[4] as *mut u64) as u64) >> 0x38) as u8;
                  v164 = *(a2[4] as *mut u64) as [u8; 7];
                  v31._0_16_ = *a2;
                  v29._0_16_ = a2[1];
                  v151 = SUB161(v31._0_16_,0xf);
                  v42 = SUB167(v31._0_16_,8);
                  v150 = SUB164(v31._0_16_,4);
                  v39 = SUB164(v31._0_16_,0);
                  v155 = SUB161(v29._0_16_,0xf);
                  v154 = SUB167(v29._0_16_,8);
                  v153 = SUB161(v29._0_16_,7);
                  v152 = SUB167(v29._0_16_,0);
                  v55 = *(*v108 as *mut i64);
                  *(*v108 as *mut i64) = v55 + 1;
                  if v55 < 0 {
                    break;
                  }
                  v29._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a8 + 0x28,*(a5 as *mut u32),*((a5 as i64 + 4) as *mut u32));
                  v60 = SUB168(v29._0_16_,0);
                  if (v60 == core::ptr::null_mut__ || ((**((SUB168(v29._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v38), CONCAT71(v173,v51) != 0x6c066616908bed93 || v38 != 0xeca2814598f89b06 as *mut [u8; 16])) {
// label_101cbde30:
                    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::network_status::NetworkStatusdelta_common::cloud_model_provider::CloudModelProviderdelta_app::cloud_session::CloudSessionentity_releasedfailed_to_decryptinternal_error__entered_unreachable_codegithub_login_,0x2b,s_1095ea058);
                    /* kuna: unstructured goto to label_101cbde54 */ panic!("kuna: unstructured goto to label_101cbde54");
                  }
                  v80 = v60[3][0];
                  v55 = **(*v78 as *mut *mut i64);
                  **(*v78 as *mut *mut i64) = v55 + 1;
                  if v55 < 0 {
                    break;
                  }
                  v84 = *((a8 + 0x280) as *mut u64);
                  *(v79[0x1e] as *mut u64) = *(*v78 as *mut u64);
                  *(&mut v79[0x1e][8] as *mut u64) = v84;
                  v84 = *(&mut v79[2][8] as *mut u64);
                  v178 = ((*(v79[2] as *mut u64) as u64) >> 0x20) as u32;
                  v177 = *(v79[2] as *mut u64) as u32;
                  v181 = ((v84 as u64) >> 0x20) as u32;
                  v180 = ((v84 as u64) >> 0x10) as u16;
                  v179 = v84 as u16;
                  v183 = ((*(v79[3] as *mut u64) as u64) >> 0x20) as u32;
                  v182 = *(v79[3] as *mut u64) as u32;
                  v185 = ((*(&mut v79[3][8] as *mut u64) as u64) >> 0x20) as u32;
                  v184 = *(&mut v79[3][8] as *mut u64) as u32;
                  v186 = *(v79[4] as *mut u64);
                  v188 = ((*(&mut v79[4][8] as *mut u64) as u64) >> 0x38) as u8;
                  v187 = *(&mut v79[4][8] as *mut u64) as [u8; 7];
                  v191 = ((v137 as u64) >> 0x38) as u8;
                  v190 = ((v137 as u64) >> 8) as [u8; 6];
                  v189 = v137 as u8;
                  v29._0_16_ = *v79;
                  v31._0_16_ = v79[1];
                  v173 = SUB167(v29._0_16_,9);
                  v51 = SUB161(v29._0_16_,8);
                  v38 = SUB168(v29._0_16_,0);
                  v176 = SUB164(v31._0_16_,0xc);
                  v175 = SUB164(v31._0_16_,8);
                  v174 = SUB168(v31._0_16_,0);
                  a4 = v82;
                  __RNvMse_NtCselsIFnXOfRf_12delta_remote6remoteNtB5_16CloudDeltaRemote3new(v48,&mut v38,a3,0x1095ee538,v82,v81,&mut v39,v108,v107,v65,0x1095ee588,v41,v80,&mut v47);
                  v55 = *v47;
                  *v47 = v55 + -1;
                  LORelease();
                  if v55 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v47);
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x160,8) as *mut [u8; 16];
                  v62 = v65;
                  if v66 == core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_101cbddd4 */ panic!("kuna: unstructured goto to label_101cbddd4");
                  }
                  v62 = 0x1 as *mut [u8; 16];
                  *(*v66 as *mut u64) = 1;
                  *(&mut (*v66)[8] as *mut u64) = 1;
                  memcpy(&mut v66[1],v48,0x150);
                  v78 = v110;
                  v60 = v53;
                  v55 = *(*v66 as *mut i64);
                  *(*v66 as *mut i64) = v55 + 1;
                  if v55 < 0 {
                    break;
                  }
                  v84 = *((*v58 as i64 + 8) as *mut u64);
                  v79 = *(v58[1] as *mut *mut [u8; 16]);
                  if v79 != 0xffffffffffffffff as *mut [u8; 16] {
                    v55 = *(&mut (*v79)[8] as *mut i64);
                    *(&mut (*v79)[8] as *mut i64) = v55 + 1;
                    if v55 < 0 {
                      break;
                    }
                  }
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v49,a8,0x1095ee5a8);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a8,8) as *mut [u8; 16];
                  v82 = v66;
                  if v64 as *mut [u8; 16] != core::ptr::null_mut__ {
                    *(&mut (*((v64 as i64 + 0x10) as *mut [u8; 16]))[8] as *mut u64) = v84;
                    v84 = *(v58[2] as *mut u64);
                    *(&mut (*((v64 as i64 + 0x20) as *mut [u8; 16]))[8] as *mut u64) = *(&mut v58[1][8] as *mut u64);
                    *(*((v64 as i64 + 0x30) as *mut [u8; 16]) as *mut u64) = v84;
                    *(&mut (*((v64 as i64 + 0x60) as *mut [u8; 16]))[8] as *mut u64) = v143;
                    *(*((v64 as i64 + 0x70) as *mut [u8; 16]) as *mut u64) = v144;
                    *(&mut (*((v64 as i64 + 0x70) as *mut [u8; 16]))[8] as *mut u64) = v145;
                    *(*((v64 as i64 + 0x80) as *mut [u8; 16]) as *mut u64) = v146;
                    *(&mut (*((v64 as i64 + 0x80) as *mut [u8; 16]))[8] as *mut u64) = v147;
                    *(*((v64 as i64 + 0x90) as *mut [u8; 16]) as *mut u64) = v148;
                    *(&mut (*((v64 as i64 + 0x30) as *mut [u8; 16]))[8] as *mut [u8; 16]) = v49._0_16_;
                    *(&mut (*((v64 as i64 + 0x40) as *mut [u8; 16]))[8] as *mut [u8; 16]) = v141._0_16_;
                    *(*(v64 as *mut [u8; 16]) as *mut *mut [u8; 16]) = v66;
                    *(&mut (*(v64 as *mut [u8; 16]))[8] as *mut *mut [u8; 16]) = v60;
                    *(*((v64 as i64 + 0x10) as *mut [u8; 16]) as *mut *mut [u8; 16]) = v78;
                    *(*((v64 as i64 + 0x20) as *mut [u8; 16]) as *mut *mut [u8; 16]) = v79;
                    *(&mut (*((v64 as i64 + 0x90) as *mut [u8; 16]))[8] as *mut u64) = v149;
                    *(&mut (*((v64 as i64 + 0x50) as *mut [u8; 16]))[8] as *mut [u8; 16]) = v142._0_16_;
                    (*((v64 as i64 + 0x1a0) as *mut [u8; 16]))[0] = 0;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
                    if v63 != core::ptr::null_mut__ {
                      *v63 = v64 as u64;
                      v63[1] = 0x1095ea420;
                      a4 = 0x1095ee5a8 as *mut [u8; 16];
                      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&mut v50,a8 + 0x298,v63,0x1095e9f08);
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,0x10) as *mut [u8; 16];
                      v65 = v78;
                      /* kuna: unstructured goto to label_101cbd964 */ panic!("kuna: unstructured goto to label_101cbd964");
                    }
                    /* kuna: unstructured goto to label_101cbdd18 */ panic!("kuna: unstructured goto to label_101cbdd18");
                  }
                }
                else {
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
                  v60 = v108;
// label_101cbddd4:
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x160);
                }
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1a8);
                v66 = v58;
// label_101cbddec:
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v60);
                v55 = *(*v79 as *mut i64);
                *(*v79 as *mut i64) = v55 + 1;
                v106 = v82;
                v65 = v78;
              }
              else {
                v50 = 0x100;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v82 = core::ptr::null_mut__;
                v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,0x10) as *mut [u8; 16];
// label_101cbd964:
                v78 = v60;
                if v78 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_101cbd968 */ panic!("kuna: unstructured goto to label_101cbd968");
                }
                v92._8_8_ = 1;
                v92._0_8_ = 1;
                *v78 = v92._0_16_;
                *(v78[1] as *mut u64) = 0;
                *(v78[2] as *mut u64) = 0;
                *(&mut v78[2][8] as *mut u64) = 0;
                *(v78[4] as *mut u64) = 0;
                *(&mut v78[5][8] as *mut u64) = 0;
                *(v78[6] as *mut u64) = 0;
                *(v78[5] as *mut u64) = 0;
                v78[6][8] = 0;
                v55 = *(*v78 as *mut i64);
                *(*v78 as *mut i64) = v55 + 1;
                if v55 < 0 {
                  break;
                }
                v173 = ((v78 as u64) >> 8) as [u8; 7];
                v51 = SUB81(v78,0);
                v174 = 0;
                v55 = *(*v78 as *mut i64);
                *(*v78 as *mut i64) = v55 + -1;
                LORelease();
                v38 = v78;
                if v55 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCselsIFnXOfRf_12delta_remote6remote9AuthPhaseEEE9drop_slowCsf6Ugp14WWaS_9delta_app(&mut v51);
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
                if v65 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_101cbdce8 */ panic!("kuna: unstructured goto to label_101cbdce8");
                }
                v93._8_8_ = 1;
                v93._0_8_ = 1;
                *v65 = v93._0_16_;
                v60 = &mut v65[1];
                *(*v60 as *mut u64) = 0;
                *(&mut v65[1][8] as *mut u64) = 0;
                *(v65[3] as *mut u64) = 0;
                *(&mut v65[3][8] as *mut u64) = 0;
                *(&mut v65[2][8] as *mut u64) = 0;
                *(v65[4] as *mut u16) = 0;
                v55 = *(*v65 as *mut i64);
                *(*v65 as *mut i64) = v55 + 1;
                if v55 < 0 {
                  break;
                }
                v38 = v65;
                v173 = ((v65 as u64) >> 8) as [u8; 7];
                v51 = SUB81(v65,0);
                v174 = 0;
                v55 = *(*v65 as *mut i64);
                *(*v65 as *mut i64) = v55 + -1;
                LORelease();
                if v55 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StatebEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v51);
                }
                v29._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a8 + 0x28,*(a5 as *mut u32),*((a5 as i64 + 4) as *mut u32));
                if (SUB168(v29._0_16_,0) == 0 || ((**((SUB168(v29._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v38), CONCAT71(v173,v51) != 0x6c066616908bed93 || v38 != 0xeca2814598f89b06 as *mut [u8; 16])) {
                  /* kuna: unstructured goto to label_101cbde30 */ panic!("kuna: unstructured goto to label_101cbde30");
                }
                v62 = (*((SUB168(v29._0_16_,0) + 0x30) as *mut u8) as u64) as *mut [u8; 16];
                __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelbECsf6Ugp14WWaS_9delta_app(&mut v38,v62);
                v101 = v38;
                v23._1_7_ = v173;
                v23[0] = v51;
                v23._8_8_ = v174;
                v139 = CONCAT44(v176,v175);
                v68 = *(*v60 as *mut u64);
                if ((0xfffffffffffffff0 <= v68 || ((v68 as u32) >> 3 & 1 != 0)) || (*(*v60 as *mut u64) != v68)) {
                  a4 = 0xffffffff as *mut [u8; 16];
                  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(v60,0);
                }
                else {
                  *(*v60 as *mut u64) = v68 + 0x10;
                }
                v66 = *(&mut v65[3][8] as *mut *mut [u8; 16]);
                v68 = *(v65[1] as *mut u64);
                *(v65[1] as *mut u64) = v68 - 0x10;
                LORelease();
                v79 = v65;
                if v68 & 0xfffffffffffffff2 == 0x12 {
                  /* kuna: unstructured goto to label_101cbddec */ panic!("kuna: unstructured goto to label_101cbddec");
                }
                v55 = *(*v65 as *mut i64);
                *(*v65 as *mut i64) = v55 + 1;
                v106 = v82;
                v65 = v78;
              }
              if v55 <= -1 {
                break;
              }
              v150 = SUB84((v79 as u64) >> 0x20,0);
              v39 = SUB84(v79,0);
              v151 = ((v66 as u64) >> 0x38) as u8;
              v42 = SUB87(v66,0);
              v68 = *(v79[1] as *mut u64);
              if ((0xfffffffffffffff0 <= v68 || ((v68 as u32) >> 3 & 1 != 0)) || (*(*v60 as *mut u64) != v68)) {
                a4 = 0xffffffff as *mut [u8; 16];
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(v60,0);
                v151 = ((*(&mut v79[3][8] as *mut u64) as u64) >> 0x38) as u8;
                v42 = SUB87(*(&mut v79[3][8] as *mut u64),0);
                if v62 as i32 == 0 {
                  /* kuna: unstructured goto to label_101cbd588 */ panic!("kuna: unstructured goto to label_101cbd588");
                }
// label_101cbd54c:
                v75 = 0x3b9aca02;
                v80 = 0;
                if v79[4][0] != b'\0' {
                  v75 = 0xffffffff;
                }
              }
              else {
                *(*v60 as *mut u64) = v68 + 0x10;
                v151 = ((*(&mut v79[3][8] as *mut u64) as u64) >> 0x38) as u8;
                v42 = SUB87(*(&mut v79[3][8] as *mut u64),0);
                if v62 as i32 != 0 {
                  /* kuna: unstructured goto to label_101cbd54c */ panic!("kuna: unstructured goto to label_101cbd54c");
                }
// label_101cbd588:
                v75 = 0x3b9aca02;
                v80 = 1;
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
              if v64 as *mut [u8; 16] == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_101cbdd0c */ panic!("kuna: unstructured goto to label_101cbdd0c");
              }
              v94._8_8_ = 1;
              v94._0_8_ = 1;
              *(v64 as *mut [u8; 16]) = v94._0_16_;
              *(*((v64 as i64 + 0x10) as *mut [u8; 16]) as *mut u64) = 0;
              (*((v64 as i64 + 0x10) as *mut [u8; 16]))[8] = v80;
              *(*((v64 as i64 + 0x20) as *mut [u8; 16]) as *mut u32) = v75;
              (*((v64 as i64 + 0x20) as *mut [u8; 16]))[8] = 0;
              *(*((v64 as i64 + 0x30) as *mut [u8; 16]) as *mut u64) = 0;
              *(&mut (*((v64 as i64 + 0x40) as *mut [u8; 16]))[8] as *mut u64) = 0;
              *(*((v64 as i64 + 0x50) as *mut [u8; 16]) as *mut u64) = 0;
              *(*((v64 as i64 + 0x40) as *mut [u8; 16]) as *mut u64) = 0;
              (*((v64 as i64 + 0x50) as *mut [u8; 16]))[8] = 0;
              v55 = *(*(v64 as *mut [u8; 16]) as *mut i64);
              *(*(v64 as *mut [u8; 16]) as *mut i64) = v55 + 1;
              if v55 < 0 {
                break;
              }
              v38 = v64 as *mut [u8; 16];
              v173 = ((v64 as u64) >> 8) as [u8; 7];
              v51 = SUB81(v64,0);
              v174 = 0;
              v55 = *(*(v64 as *mut [u8; 16]) as *mut i64);
              *(*(v64 as *mut [u8; 16]) as *mut i64) = v55 + -1;
              LORelease();
              if v55 != 1 { // branch-flip
                v68 = *(*v60 as *mut u64);
                *(*v60 as *mut u64) = v68 - 0x10;
                LORelease();
                if v68 & 0xfffffffffffffff2 == 0x12 {
                  /* kuna: unstructured goto to label_101cbd65c */ panic!("kuna: unstructured goto to label_101cbd65c");
                }
// label_101cbd610:
                v55 = *(CONCAT44(v150,v39) as *mut i64);
                *(CONCAT44(v150,v39) as *mut i64) = v55 + -1;
                LORelease();
                if v55 == 1 {
                  /* kuna: unstructured goto to label_101cbd678 */ panic!("kuna: unstructured goto to label_101cbd678");
                }
// label_101cbd624:
                v68 = *(*v60 as *mut u64);
                if 0xfffffffffffffff0 <= v68 {
                  /* kuna: unstructured goto to label_101cbd6a8 */ panic!("kuna: unstructured goto to label_101cbd6a8");
                }
// label_101cbd690:
                if ((v68 as u32) >> 3 & 1 != 0 || (*(*v60 as *mut u64) != v68)) {
                  /* kuna: unstructured goto to label_101cbd6a8 */ panic!("kuna: unstructured goto to label_101cbd6a8");
                }
                *(*v60 as *mut u64) = v68 + 0x10;
              }
              else {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCsf6Ugp14WWaS_9delta_app13cloud_session24CloudUpdatesConnectivityEEE9drop_slowB2K_(&mut v51);
                v68 = *(*v60 as *mut u64);
                *(*v60 as *mut u64) = v68 - 0x10;
                LORelease();
                if v68 & 0xfffffffffffffff2 != 0x12 {
                  /* kuna: unstructured goto to label_101cbd610 */ panic!("kuna: unstructured goto to label_101cbd610");
                }
// label_101cbd65c:
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v60);
                v55 = *(CONCAT44(v150,v39) as *mut i64);
                *(CONCAT44(v150,v39) as *mut i64) = v55 + -1;
                LORelease();
                if v55 != 1 {
                  /* kuna: unstructured goto to label_101cbd624 */ panic!("kuna: unstructured goto to label_101cbd624");
                }
// label_101cbd678:
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StatebEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v39);
                v68 = *(*v60 as *mut u64);
                if v68 <= 0xffffffffffffffef {
                  /* kuna: unstructured goto to label_101cbd690 */ panic!("kuna: unstructured goto to label_101cbd690");
                }
// label_101cbd6a8:
                a4 = 0xffffffff as *mut [u8; 16];
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(v60,0);
              }
              v82 = *(&mut v79[3][8] as *mut *mut [u8; 16]);
              v68 = *(v79[1] as *mut u64);
              *(v79[1] as *mut u64) = v68 - 0x10;
              LORelease();
              if v68 & 0xfffffffffffffff2 != 0x12 { // branch-flip
                v55 = *(*v79 as *mut i64);
                *(*v79 as *mut i64) = v55 + 1;
              }
              else {
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v60);
                v55 = *(*v79 as *mut i64);
                *(*v79 as *mut i64) = v55 + 1;
              }
              if v55 <= -1 {
                break;
              }
              v55 = *(*v59 as *mut i64);
              *(*v59 as *mut i64) = v55 + 1;
              if v55 < 0 {
                break;
              }
              v84 = *((*v58 as i64 + 8) as *mut u64);
              v55 = *(v58[1] as *mut i64);
              if v55 != -1 {
                v74 = *((v55 + 8) as *mut i64);
                *((v55 + 8) as *mut i64) = v74 + 1;
                if v74 < 0 {
                  break;
                }
              }
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v39,a8,0x1095ee5c0);
              v208 = CONCAT17(v165,v164);
              v209 = CONCAT17(v167,v166);
              v210 = CONCAT17(v169,v168);
              v211 = CONCAT17(v171,v170);
              v212 = v172;
              v204 = CONCAT44(v150,v39);
              v205 = CONCAT17(v151,v42);
              v206 = CONCAT17(v153,v152);
              v207 = CONCAT17(v155,v154);
              v16[7] = v157;
              v16._0_7_ = v156;
              v16._8_7_ = v158;
              v16[0xf] = v159;
              v17[7] = v161;
              v17._0_7_ = v160;
              v17._8_7_ = v162;
              v17[0xf] = v163;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v67 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3b8,8) as *mut ();
              if v67 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_101cbdd74 */ panic!("kuna: unstructured goto to label_101cbdd74");
              }
              memcpy(v67,&mut v38,0x358);
              *((v67 as i64 + 0x358) as *mut u64) = v84;
              *((v67 as i64 + 0x360) as *mut i64) = v55;
              v84 = *(v58[2] as *mut u64);
              *((v67 as i64 + 0x368) as *mut u64) = *(&mut v58[1][8] as *mut u64);
              *((v67 as i64 + 0x370) as *mut u64) = v84;
              *((v67 as i64 + 0x378) as *mut *mut [u8; 16]) = v59;
              *((v67 as i64 + 0x380) as *mut *mut [u8; 16]) = v79;
              *((v67 as i64 + 0x388) as *mut *mut [u8; 16]) = v82;
              *((v67 as i64 + 0x390) as *mut [u8; 16]) = v23._0_16_;
              *((v67 as i64 + 0x3a0) as *mut u64) = v139;
              *((v67 as i64 + 0x3a8) as *mut u8) = 1;
              *((v67 as i64 + 0x3b0) as *mut u8) = 0;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
              if v63 != core::ptr::null_mut__ {
                *v63 = v67 as u64;
                v63[1] = 0x1095ea440;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&mut v47,a8 + 0x298,v63,0x1095e9f08,0x1095ee5c0);
                if v106 != core::ptr::null_mut__ {
                  v55 = *(*v106 as *mut i64);
                  *(*v106 as *mut i64) = v55 + 1;
                  if 0 > v55 {
                    break;
                  }
                }
                v29._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionE7observeNtNtCs5yj3heXl1W2_12delta_common14network_status13NetworkStatusNCNvMs7_BV_BT_3news2_0EBX_(v58,a5,v101);
                v109 = SUB168(v29._0_16_,8);
                v101 = SUB168(v29._0_16_,0);
                *((a8 + 0x568) as *mut i64) = *((a8 + 0x568) as *mut i64) + 1;
                __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common13notifications13NotificationsECsf6Ugp14WWaS_9delta_app(v41,a8 + 0x28);
                __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v37,v41);
                __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v42,v41);
                v55 = *(*v59 as *mut i64);
                *(*v59 as *mut i64) = v55 + 1;
                v39 = v35;
                v150 = v36;
                if (0 <= v55 && (v55 = **(v61[1] as *mut *mut i64), **(v61[1] as *mut *mut i64) = v55 + 1, 0 <= v55)) {
                  v84 = *(v61[1] as *mut u64);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
                  v82 = v77;
                  if v63 != core::ptr::null_mut__ {
                    *v63 = 1;
                    v63[1] = 1;
                    v63[2] = v59 as u64;
                    v63[3] = v84;
                    v203 = 0;
                    v195 = 0x1095ee750;
                    v196 = 0;
                    v173 = 0;
                    v51 = 0;
                    v38 = core::ptr::null_mut__;
                    v197 = 0x10;
                    v198 = 0;
                    v194 = v63;
                    v186 = 2;
                    v178 = 0;
                    v177 = 0;
                    v183 = 0;
                    v182 = 0;
                    v200._0_16_ = ZEXT816(0);
                    v199 = 0;
                    v202 = 0;
                    v55 = CONCAT17(v153,v152);
                    v201._0_16_ = v200._0_16_;
                    if v55 != -1 {
                      v74 = *((v55 + 8) as *mut i64);
                      *((v55 + 8) as *mut i64) = v74 + -1;
                      LORelease();
                      if v74 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
                      }
                    }
                    v58 = a2;
                    if *((a8 + 0x148) as *mut i64) == 0 {
                      /* kuna: unstructured goto to label_101cbd974 */ panic!("kuna: unstructured goto to label_101cbd974");
                    }
                    v84 = *((*((a8 + 0x140) as *mut i64) + *((a8 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
                    /* kuna: unstructured goto to label_101cbd978 */ panic!("kuna: unstructured goto to label_101cbd978");
                  }
                  /* kuna: unstructured goto to label_101cbdd80 */ panic!("kuna: unstructured goto to label_101cbdd80");
                }
                break;
              }
              /* kuna: unstructured goto to label_101cbdd18 */ panic!("kuna: unstructured goto to label_101cbdd18");
            }
            __RNvMs0_NtCs9gzNNEMJy83_12delta_runner11runner_authNtB5_19RunnerTokenProvider3new(&mut v38,v65,v46);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,0x10) as *mut [u8; 16];
            if v60 != core::ptr::null_mut__ {
              v89._8_8_ = 1;
              v89._0_8_ = 1;
              *(v60[4] as *mut u64) = CONCAT44(v183,v182);
              *(&mut v60[4][8] as *mut u64) = CONCAT44(v185,v184);
              *(v60[5] as *mut u64) = v186;
              *(&mut v60[5][8] as *mut u64) = CONCAT17(v188,v187);
              *(v60[6] as *mut u64) = CONCAT17(v191,CONCAT61(v190,v189));
              *(&mut v60[6][8] as *mut u64) = CONCAT17(v193,v192);
              v25._8_4_ = v175;
              v25._0_8_ = v174;
              v25._12_4_ = v176;
              *v60 = v89._0_16_;
              *(v60[1] as *mut *mut [u8; 16]) = v38;
              *(&mut v60[1][8] as *mut u64) = CONCAT71(v173,v51);
              v60[2] = v25._0_16_;
              *(v60[3] as *mut u64) = CONCAT44(v178,v177);
              *(&mut v60[3][8] as *mut u64) = CONCAT44(v181,CONCAT22(v180,v179));
              v108 = v60;
              v107 = 0x1095ee560;
              /* kuna: unstructured goto to label_101cbce8c */ panic!("kuna: unstructured goto to label_101cbce8c");
            }
// label_101cbd968:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x70);
// label_101cbd974:
            v84 = 0;
// label_101cbd978:
            v10._8_4_ = v130;
            v10._0_8_ = v129;
            v10._12_4_ = v131;
            v157 = SUB81(v37[0],7);
            v156 = v37[0] as [u8; 7];
            v159 = SUB81(v37[1],7);
            v158 = v37[1] as [u8; 7];
            v163 = ((v131 as u32) >> 0x18) as u8;
            v162 = SUB167(v10._0_16_,8);
            v161 = ((v129 as u64) >> 0x38) as u8;
            v160 = v129 as [u8; 7];
            v153 = SUB161(dat_107dd5480,0xf);
            v152 = SUB167(dat_107dd5480,8);
            v151 = SUB161(dat_107dd5480,7);
            v42 = SUB167(dat_107dd5480,0);
            v155 = ((v84 as u64) >> 0x38) as u8;
            v154 = v84 as [u8; 7];
            v39 = 5;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a8,&mut v39);
            __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common13notifications13NotificationsECsf6Ugp14WWaS_9delta_app(&mut v39,a8 + 0x28,v41,&mut v38);
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a8);
            v173 = SUB167(dat_1095ea560,9);
            v51 = SUB161(dat_1095ea560,8);
            v38 = SUB168(dat_1095ea560,0);
            v176 = SUB164(dat_1095ea570,0xc);
            v175 = SUB164(dat_1095ea570,8);
            v174 = SUB168(dat_1095ea570,0);
            v181 = SUB164(dat_1095ea560,0xc);
            v180 = SUB162(dat_1095ea560,10);
            v179 = SUB162(dat_1095ea560,8);
            v178 = SUB164(dat_1095ea560,4);
            v177 = SUB164(dat_1095ea560,0);
            v183 = SUB164(dat_1095ea570,4);
            v182 = SUB164(dat_1095ea570,0);
            v184 = v175;
            v185 = v176;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut u64;
            if v63 != core::ptr::null_mut__ {
              *v63 = 1;
              v63[1] = 1;
              v63[2] = 0;
              v63[3] = 0;
              *(&mut v63[4] as *mut u8) = 0;
              v63[5] = 0;
              v63[6] = 8;
              v63[7] = 0;
              v63[8] = 0;
              v63[9] = 0;
              a0[2] = 0;
              a0[0x86] = v65 as u64;
              a0[0x87] = v79 as u64;
              a0[0x3a] = v33 as u64;
              a0[0x3b] = v34 as u64;
              a0[0x88] = v64 as u64;
              *(&mut a0[0x28] as *mut u8) = 2;
              *(&mut a0[0x80] as *mut u8) = 0xff;
              *(&mut a0[0x83] as *mut u8) = 0xff;
              *(&mut a0[0x92] as *mut u16) = 0;
              v84 = a5[1];
              v90 = a5[2];
              v95 = a5[3];
              a0[0x3c] = *a5;
              a0[0x3d] = v84;
              a0[0x3e] = v90;
              a0[0x3f] = v95;
              a0[0x40] = v82 as u64;
              a0[0x41] = v81 as u64;
              v84 = *(&mut a1[2][8] as *mut u64);
              v90 = *(a1[3] as *mut u64);
              v95 = *(&mut a1[3][8] as *mut u64);
              a0[0x6d] = *(a1[2] as *mut u64);
              a0[0x6e] = v84;
              a0[0x6f] = v90;
              a0[0x70] = v95;
              v84 = *(&mut a1[4][8] as *mut u64);
              a0[0x71] = *(a1[4] as *mut u64);
              a0[0x72] = v84;
              a0[0x73] = *(a1[5] as *mut u64);
              v84 = *(&mut (*a1)[8] as *mut u64);
              v90 = *(a1[1] as *mut u64);
              v95 = *(&mut a1[1][8] as *mut u64);
              a0[0x69] = *(*a1 as *mut u64);
              a0[0x6a] = v84;
              a0[0x6b] = v90;
              a0[0x6c] = v95;
              a0[0x42] = v76 as u64;
              a0[0x43] = v54;
              a0[0x5f] = v112;
              a0[0x5d] = v40;
              a0[0x5e] = v111 as u64;
              a0[0x89] = v59 as u64;
              a0[0x44] = v43;
              a0[0x45] = v113;
              a0[0x46] = v114;
              a0[0x47] = v115;
              a0[0x8d] = v106 as u64;
              a0[0x5a] = 6;
              *(&mut a0[0x5b] as *mut u8) = 0;
              a0[0x48] = a3 as u64;
              a0[0x49] = 0x1095ee538;
              a0[0x8e] = a3 as u64;
              a0[0x8a] = v61 as u64;
              a0[0x4a] = v108 as u64;
              a0[0x4b] = v107;
              a0[0x8b] = v105 as u64;
              v54 = *a6;
              v55 = a6[1];
              a0[0x76] = a6[2];
              a0[0x74] = v54;
              a0[0x75] = v55;
              a0[0x12] = 0x8000000000000000;
              a0[0x54] = 0;
              a0[0x60] = 0;
              a0[0x61] = 8;
              a0[0x8f] = 0;
              a0[0x90] = 0;
              v28._8_4_ = v175;
              v28._0_8_ = v174;
              v28._12_4_ = v176;
              v30._4_4_ = v178;
              v30._0_4_ = v177;
              v30._8_2_ = v179;
              v30._10_2_ = v180;
              v30._12_4_ = v181;
              v32._4_4_ = v183;
              v32._0_4_ = v182;
              v32._8_4_ = v184;
              v32._12_4_ = v185;
              *(&mut a0[0x7b] as *mut [u8; 16]) = v30._0_16_;
              *(&mut a0[0x7d] as *mut [u8; 16]) = v32._0_16_;
              a0[0x77] = v38 as u64;
              a0[0x78] = CONCAT71(v173,v51);
              *(&mut a0[0x79] as *mut [u8; 16]) = v28._0_16_;
              *(&mut a0[0x7f] as *mut u16) = 0xff;
              *(&mut a0[0x1f] as *mut u8) = 2;
              a0[0x62] = 0;
              a0[99] = 0;
              a0[100] = 0x10;
              a0[0x65] = 0;
              a0[0x4c] = CONCAT44(v150,v39);
              a0[0x4d] = CONCAT17(v151,v42);
              a0[0x4e] = CONCAT17(v153,v152);
              a0[0x4f] = CONCAT17(v155,v154);
              *(&mut a0[0x2a] as *mut u16) = 0x100;
              *(&mut a0[0x2c] as *mut u16) = 0x100;
              *(&mut a0[0x2e] as *mut u16) = 0x100;
              *(&mut a0[0x30] as *mut u16) = 0x100;
              *(&mut a0[0x32] as *mut u16) = 0x100;
              a0[0x50] = v44;
              a0[0x51] = v116;
              a0[0x52] = v117;
              a0[0x53] = v118;
              *(&mut a0[0x34] as *mut u16) = 0x100;
              v12._8_8_ = v140;
              v12._0_8_ = v47 as u64;
              a0[0x66] = 0;
              a0[0x67] = 8;
              a0[0x68] = 0;
              a0[0x91] = 0;
              *a0 = 0;
              a0[10] = 0xffffffffffffffff;
              a0[0x8c] = v63 as u64;
              a0[0x56] = v103;
              a0[0x57] = v102;
              a0[0x58] = v101 as u64;
              a0[0x59] = v109 as u64;
              v11._2_14_ = v138._0_14_;
              v11._0_2_ = v50;
              *(&mut a0[0x36] as *mut [u8; 16]) = v12._0_16_;
              *(&mut a0[0x38] as *mut [u8; 16]) = v11._0_16_;
              if v56 == 2 {
                v54 = *(*v52 as *mut i64);
                *(*v52 as *mut i64) = v54 + -1;
                LORelease();
                if v54 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCscl3pExGUeai_11http_client17HttpClientWithUrlE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v52);
                }
              }
              if v104 != -1 {
                return;
              }
              v54 = *(*v53 as *mut i64);
              *(*v53 as *mut i64) = v54 + -1;
              LORelease();
              if v54 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCselsIFnXOfRf_12delta_remote6remote8IdentityEEE9drop_slowCsf6Ugp14WWaS_9delta_app(&mut v53);
              }
              v54 = *(&mut v58[1][8] as *mut i64);
              if (v54 != -1 && (v54 != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v58[2] as *mut u64),v54,1);
              }
              v54 = *(v58[3] as *mut i64);
              if (v54 != -1 && (v54 != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v58[3][8] as *mut u64),v54,1);
              }
              if *(*v58 as *mut i64) == 0 {
                return;
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*v58 as i64 + 8) as *mut u64),*(*v58 as *mut i64),1);
              return;
            }
          }
          else {
// label_101cbdd68:
            a3 = v60;
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_101cbdd74:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3b8);
// label_101cbdd80:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
          }
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
// label_101cbdd98:
          v150 = SUB84((v64 as u64) >> 0x20,0);
          v39 = SUB84(v64,0);
          v38 = &mut v39 as *mut [u8; 16];
          v60 = 0x1095e9e78 as *mut [u8; 16];
          __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(v64,1,&mut v38,0x1095e9e78,0x1095e9ea0);
          /* kuna: unstructured goto to label_101cbc7b4 */ panic!("kuna: unstructured goto to label_101cbc7b4");
        }
// label_101cbdce8:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_101cbdcf4:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_101cbdd00:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
        v62 = v64 as *mut [u8; 16];
// label_101cbdd0c:
        v64 = v62 as *mut *const ();
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
// label_101cbdd18:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_101cbdd24:
        v150 = SUB84((v64 as u64) >> 0x20,0);
        v39 = SUB84(v64,0);
        v38 = &mut v39 as *mut [u8; 16];
        __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(v64,1,&mut v38,0x1095e9e78,0x1095e9ea0);
        v54 = a8;
        v76 = a7;
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x101cbde1c) as *mut *const ()))(); // jump-as-call
  return;
}