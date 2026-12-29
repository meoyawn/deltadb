// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1053bdac0; symbol: __RNvMs2_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_26SubthreadMergeTrackerState17update_projection

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCsd3o7nXBhynO_6thread10subthreadsNtB5_26SubthreadMergeTrackerState17update_projection(mut a0: *mut [u8; 16], mut a1: *mut i64) -> u64 // return-dupe
{
  let mut v1: *mut u64; // x15
  let mut v2: *mut u64; // x17
  let mut v3: u32; // s0 | w10 | w26
  let mut v4: u32; // w9
  let mut v5: u32; // w8
  let mut v6: *mut *mut *mut [u8; 16]; // tmp
  let mut v7: [u8; 5]; // tmp
  let mut v8: *mut u64; // x12 | x13
  let mut v9: *mut u8; // x8 | x9
  let mut v10: [u8; 16]; // d0 | q0 | q4 | stack - 0x33f | stack - 0x340 | stack - 0x496 | stack - 0x497 | stack - 0x498 | stack - 0x53c | w22 | w23 | w8 | w9 | x27
  let mut v11: [u8; 16]; // q0 | q6 | stack - 0x320 | stack - 0x470
  let mut v12: [u8; 16]; // q2
  let mut v13: [u8; 16]; // d0 | q0 | q2 | stack - 0x1e0 | stack - 0x381 | stack - 0x388 | stack - 0x390 | stack - 0xe0
  let mut v14: [u8; 16]; // q0 | stack - 0x371 | stack - 0x378 | stack - 0x379 | stack - 0x380
  let mut v15: [u8; 16]; // d0 | d3 | q0 | q1 | q3 | stack - 0x1d0 | stack - 0x371 | stack - 0x378 | stack - 0x379 | stack - 0x380 | stack - 0xd0
  let mut v16: [u8; 16]; // q1
  let mut v17: [u8; 16]; // q2 | stack - 0xc0
  let mut v18: [u8; 16]; // q3 | stack - 0xb0
  let mut v19: [u8; 16]; // q1 | q2 | stack - 0x390
  let mut v20: [u8; 16]; // q0 | stack - 0x218
  let mut v21: [u8; 16]; // q0 | stack - 0x218
  let mut v22: [u8; 16]; // q1 | stack - 0x208 | stack - 0x210
  let mut v23: [u8; 16]; // q1 | stack - 0x208 | stack - 0x210
  let mut v24: u32; // stack - 0x4b0 | w22
  let mut v25: *mut *const (); // pc
  let mut v26: u8; // stack - 0x498
  let mut v27: *mut [u8; 16]; // d2 | stack - 0x220 | x8 | x9
  let mut v28: *mut [u8; 16]; // d0 | stack - 0x418 | x0
  let mut v29: *mut [u8; 16]; // d0 | stack - 0x1c0 | stack - 0x2c0 | stack - 0x3f0 | stack - 0x4b0 | stack - 0x4f0 | w23 | w26 | x0 | x23 | x8 | x9
  let mut v30: *mut [u8; 16]; // q0 | stack - 0x490
  let mut v31: *mut *mut [u8; 16]; // stack - 0x530 | x11
  let mut v32: *mut *mut [u8; 16]; // stack - 0x538 | x10
  let mut v33: [*mut [u8; 16]; 2]; // d0 | q0 | stack - 0x238 | stack - 0x240 | x11 | x24 | x26 | x8 | x9
  let mut v34: *mut [u8; 16]; // d0 | d3 | stack - 0x140 | stack - 0x1c0 | stack - 0x3f0 | w8
  let mut v35: *mut u64; // stack - 0x4a8 | x19 | x21 | x8
  let mut v36: *mut u64; // stack - 0x4a0 | x20 | x8
  let mut v37: *mut [u8; 16]; // d0 | stack - 0x1c0 | stack - 0x2bf | stack - 0x2c0 | w20 | w8
  let mut v38: *mut [u8; 16]; // q0 | stack - 0x1b8 | stack - 0x2b8
  let mut v39: u64; // d0 | stack - 0x90 | x27
  let mut v40: [*mut [u8; 16]; 3]; // stack - 0x88 | x10 | x26 | x27 | x8
  let mut v41: u32; // stack - 0x1c0 | stack - 0x4b0 | w0 | w23 | w26 | w8 | w9
  let mut v42: *mut u8; // x0 | x22 | x8 | x9
  let mut v43: *mut i64; // stack - 0x4b8 | stack - 0x4c0 | stack - 0x500 | x0 | x10 | x11 | x21 | x25 | x26 | x3 | x4 | x9
  let mut v44: *mut [u8; 16]; // stack - 0x3f8 | stack - 0x410 | stack - 0x418 | x0 | x11 | x12 | x20 | x8
  let mut v45: *mut [u8; 16]; // stack - 0x1c0 | stack - 0x220 | stack - 0x238 | stack - 0x88 | x0 | x10 | x11 | x12 | x19 | x24 | x26 | x27 | x8 | x9
  let mut v46: u64; // x13 | x15 | x16 | x4 | x5 | x6
  let mut v47: *mut [u8; 16]; // stack - 0x240 | x10 | x11 | x12 | x24 | x26 | x8
  let mut v48: *mut u64; // stack - 0x4a0 | x14 | x15 | x17 | x20 | x8
  let mut v49: *mut [u8; 16]; // stack - 0x238 | stack - 0x3f8 | x8 | x9
  let mut v50: *mut i64; // stack - 0x4b8 | stack - 0x4c0 | x10 | x11 | x8
  let mut v51: u8; // b8 | d8 | h8 | s8 | stack - 0x248 | stack - 0x33f | stack - 0x53c | w11 | w23 | w8 | w9
  let mut v52: u32; // stack - 0x4f8 | w25 | w26 | w27 | w8 | w9
  let mut v53: u64; // d0 | stack - 0x340 | stack - 0x90 | x10 | x11 | x12 | x13 | x15 | x16 | x23 | x27 | x5 | x9
  let mut v54: *mut *mut [u8; 16]; // x10
  let mut v55: u8; // b0 | d0 | h0 | h9 | s0 | stack - 0x2c8 | w17 | w22 | w8
  let mut v56: u64; // x10 | x17 | x22 | x24
  let mut v57: *mut i64; // x11 | x19
  let mut v58: *mut u8; // x20 | x23
  let mut v59: *mut i64; // stack - 0x4b0 | stack - 0x4f8 | stack - 0x500 | x10 | x20 | x22 | x24 | x25 | x27 | x8
  let mut v60: *mut u64; // stack - 0x4a8 | x12 | x14 | x19 | x21 | x8
  let mut v61: *mut [u8; 16]; // stack - 0x418 | stack - 0x510 | x0 | x11 | x21
  let mut v62: i64; // x20 | x23 | x27
  let mut v63: *mut u8; // x20 | x23
  let mut v64: *mut i64; // stack - 0x4b0 | stack - 0x4c0 | stack - 0x4c8 | x12 | x21 | x22 | x24 | x27 | x9
  let mut v65: u64; // x2 | x25
  let mut v66: u64; // d0 | x12 | x13 | x16 | x25 | x27 | x8
  let mut v67: i64; // x21 | x23 | x25 | x4
  let mut v68: *mut i64; // stack - 0x4f8 | stack - 0x500 | x10 | x20 | x25 | x27 | x8
  let mut v69: i64; // d0 | d3 | stack - 0x250 | stack - 0x508 | x10 | x15 | x20 | x22 | x23 | x24 | x9
  let mut v70: [u8; 16]; // d0 | q0
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0
  let mut v73: u8; // h0 | stack - 0x2c0 | stack - 0x340 | w20 | w22 | w23 | w27 | w6 | w9
  let mut v74: u8; // s0
  let mut v75: u8; // s0
  let mut v76: u8; // h1 | s9
  let mut v77: u8; // s1 | s9
  let mut v78: u8; // d9 | s1
  let mut v79: u8; // d1 | d9
  let mut v80: u8; // d1 | d9
  let mut v81: u8; // d1 | d9
  let mut v82: u8; // d1
  let mut v83: u64; // d1 | d9
  let mut v84: *mut i64; // stack - 0x2f0 | stack - 0x528 | w9 | x8 | x9
  let mut v85: *mut i64; // stack - 0x270 | stack - 0x520 | x8 | x9
  let mut v86: *mut i64; // stack - 0x518 | x10 | x11
  let mut v87: *mut [u8; 16]; // stack - 0x510 | x11 | x8 | x9
  let mut v88: i64; // stack - 0x508 | x10 | x8 | x9
  let mut v89: *mut i64; // stack - 0x500 | w9 | x10 | x20 | x25 | x26 | x9
  let mut v90: *mut i64; // stack - 0x2f0 | stack - 0x4f8 | w10 | w9 | x10 | x20 | x8 | x9
  let mut v91: *mut [u8; 16]; // stack - 0x4f0 | x0 | x23
  let mut v92: *mut i64; // stack - 0x270 | stack - 0x2e8 | stack - 0x4e8 | w9 | x10 | x27 | x8 | x9
  let mut v93: *mut i64; // stack - 0x4e0 | x11
  let mut v94: u64; // stack - 0x4d8 | x10
  let mut v95: i64; // stack - 0x4d0 | x9
  let mut v96: *mut i64; // stack - 0x268 | stack - 0x4c8 | x10 | x24 | x8 | x9
  let mut v97: *mut i64; // stack - 0x4c0 | w9 | x10 | x11 | x17 | x24 | x3 | x8 | x9
  let mut v98: *mut i64; // stack - 0x2e8 | stack - 0x4b8 | w9 | x10 | x11 | x8 | x9
  let mut v99: *mut i64; // stack - 0x268 | stack - 0x4b0 | w22 | w23 | w9 | x10 | x24 | x8 | x9
  let mut v100: u8; // stack - 0x497 | w10
  let mut v101: [u8; 6]; // stack - 0x496
  let mut v102: *mut *mut [u8; 16]; // d6 | stack - 0x488
  let mut v103: *mut *const (); // q6 | stack - 0x480
  let mut v104: *mut [u8; 16]; // d0 | stack - 0x478
  let mut v105: u64; // q0 | stack - 0x470
  let mut v106: u64; // d16 | d17 | stack - 0x468
  let mut v107: u64; // q16 | q17 | stack - 0x460
  let mut v108: u64; // d2 | d3 | stack - 0x3b0 | stack - 0x458
  let mut v109: u64; // q2 | q3 | stack - 0x3a8 | stack - 0x450
  let mut v110: *mut i64; // d0 | d1 | stack - 0x3a0 | stack - 0x448 | x10
  let mut v111: *mut i64; // q0 | q1 | stack - 0x398 | stack - 0x440 | x10
  let mut v112: u8; // stack - 0x438 | w10
  let mut v113: [u8; 7]; // stack - 0x437
  let mut v114: u8; // stack - 0x430
  let mut v115: [u8; 7]; // stack - 0x42f
  let mut v116: u8; // stack - 0x428
  let mut v117: i32; // stack - 0x427 | w14
  let mut v118: [u8; 3]; // stack - 0x423
  let mut v119: u8; // stack - 0x420 | w10
  let mut v120: [u8; 7]; // stack - 0x41f
  let mut v121: *mut [u8; 16]; // q0 | stack - 0x410 | x12
  let mut v122: *mut *mut [u8; 16]; // d1 | stack - 0x408
  let mut v123: *mut *const (); // q1 | stack - 0x400
  let mut v124: *mut [u8; 16]; // stack - 0x3f8 | x8
  let mut v125: *mut [u8; 16]; // q0 | q3 | stack - 0x138 | stack - 0x1b8 | stack - 0x3e8 | stack - 0x490
  let mut v126: *mut *mut [u8; 16]; // d1 | d6 | stack - 0x130 | stack - 0x1b0 | stack - 0x3e0 | stack - 0x488
  let mut v127: *mut *const (); // q1 | q6 | stack - 0x128 | stack - 0x1a8 | stack - 0x3d8 | stack - 0x480
  let mut v128: *mut [u8; 16]; // d0 | d2 | d4 | stack - 0x120 | stack - 0x1a0 | stack - 0x3d0 | stack - 0x478
  let mut v129: u64; // q0 | q2 | q4 | stack - 0x118 | stack - 0x198 | stack - 0x3c8 | stack - 0x470
  let mut v130: u64; // d1 | d16 | d17 | d3 | stack - 0x110 | stack - 0x190 | stack - 0x3c0 | stack - 0x468
  let mut v131: u64; // q1 | q16 | q17 | q3 | stack - 0x108 | stack - 0x188 | stack - 0x3b8 | stack - 0x460
  let mut v132: [u8; 16]; // d0 | d2 | d3 | q0 | q2 | q3 | stack - 0x178 | stack - 0x180 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x450 | stack - 0x458
  let mut v133: [u8; 16]; // d1 | d2 | q1 | q2 | stack - 0x168 | stack - 0x170 | stack - 0x3a0
  let mut v134: u64; // d0 | d1 | d3 | d4 | stack - 0x160 | stack - 0x390
  let mut v135: [u8; 7]; // stack - 0x158 | stack - 0x388
  let mut v136: u8; // stack - 0x151 | stack - 0x381
  let mut v137: [u8; 7]; // stack - 0x150 | stack - 0x380
  let mut v138: u8; // stack - 0x149 | stack - 0x379
  let mut v139: [u8; 7]; // stack - 0x148 | stack - 0x378
  let mut v140: u8; // stack - 0x371
  let mut v141: *mut [u8; 16]; // d0 | stack - 0x370 | stack - 0x418
  let mut v142: *mut [u8; 16]; // q0 | stack - 0x368 | stack - 0x410
  let mut v143: *mut *mut [u8; 16]; // d1 | d5 | stack - 0x360 | stack - 0x408
  let mut v144: *mut *const (); // q1 | q5 | stack - 0x358 | stack - 0x400
  let mut v145: *mut [u8; 16]; // stack - 0x350 | stack - 0x3f8 | stack - 0xa0 | x10 | x8 | x9
  let mut v146: [u8; 16]; // d1 | q1 | q7 | stack - 0x330
  let mut v147: u64; // d1 | d16 | d17 | stack - 0x190 | stack - 0x310 | stack - 0x468
  let mut v148: u64; // q1 | q16 | q17 | stack - 0x188 | stack - 0x308 | stack - 0x460
  let mut v149: u64; // d0 | d2 | d3 | stack - 0x300 | stack - 0x3b0 | stack - 0x458
  let mut v150: u64; // q0 | q2 | q3 | stack - 0x2f8 | stack - 0x3a8 | stack - 0x450
  let mut v151: *mut i64; // d0 | d1 | stack - 0x2f0 | stack - 0x3a0 | stack - 0x448 | x8
  let mut v152: *mut i64; // q0 | q1 | stack - 0x2e8 | stack - 0x398 | stack - 0x440 | x8
  let mut v153: u8; // stack - 0x2e0 | stack - 0x438 | w8
  let mut v154: [u8; 7]; // stack - 0x2df | stack - 0x437
  let mut v155: u8; // stack - 0x2d8 | stack - 0x430
  let mut v156: [u8; 7]; // stack - 0x2d7 | stack - 0x42f
  let mut v157: u8; // stack - 0x2d0 | stack - 0x428
  let mut v158: i32; // stack - 0x2cf | stack - 0x427 | w13
  let mut v159: [u8; 3]; // stack - 0x2cb | stack - 0x423
  let mut v160: u64; // q1 | q2 | stack - 0x148 | stack - 0x2c8 | w22 | w8
  let mut v161: *mut *mut [u8; 16]; // d1 | stack - 0x1b0 | stack - 0x2b0
  let mut v162: *mut *const (); // q1 | stack - 0x1a8 | stack - 0x2a8
  let mut v163: i64; // d0 | d2 | stack - 0x1a0 | stack - 0x2a0
  let mut v164: i64; // q0 | q2 | stack - 0x198 | stack - 0x298
  let mut v165: i64; // d1 | d3 | stack - 0x190 | stack - 0x290
  let mut v166: i64; // q1 | q3 | stack - 0x188 | stack - 0x288
  let mut v167: u64; // d0 | stack - 0x180 | stack - 0x280
  let mut v168: u64; // q0 | stack - 0x178 | stack - 0x278
  let mut v169: *mut i64; // d1 | stack - 0x170 | stack - 0x270 | x8
  let mut v170: *mut i64; // q1 | stack - 0x168 | stack - 0x268 | x8
  let mut v171: u8; // stack - 0x260 | w8
  let mut v172: [u8; 7]; // stack - 0x25f
  let mut v173: u8; // stack - 0x258
  let mut v174: [u8; 7]; // stack - 0x257
  let mut v175: u8; // stack - 0x250
  let mut v176: i32; // stack - 0x24f | w13
  let mut v177: [u8; 3]; // stack - 0x24b
  let mut v178: i64; // q1 | q3 | stack - 0x148 | stack - 0x248 | w23 | w8
  let mut v179: *mut *mut [u8; 16]; // d1 | stack - 0x230
  let mut v180: *mut *const (); // q1 | stack - 0x228
  let mut v181: u64; // q2 | stack - 0x218
  let mut v182: u64; // d3 | stack - 0x210
  let mut v183: u64; // q3 | stack - 0x208
  let mut v184: [u8; 16]; // d0 | q0 | stack - 0x200
  let mut v185: [u8; 16]; // d1 | q1 | stack - 0x1f0
  let mut v186: [u8; 16]; // d0 | q0 | q2 | stack - 0x1e0
  let mut v187: [u8; 16]; // d1 | q1 | q3 | stack - 0x1d0
  let mut v188: *mut [u8; 16]; // q0 | stack - 0x1b8
  let mut v189: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x1b0 | stack - 0x2b0 | stack - 0x3e0 | x9
  let mut v190: *mut *const (); // q0 | q1 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3d8
  let mut v191: [u8; 16]; // d0 | d2 | q0 | q1 | q2 | stack - 0x198 | stack - 0x1a0 | stack - 0x298 | stack - 0x2a0 | stack - 0x320 | stack - 0x3c8
  let mut v192: [u8; 16]; // d1 | d3 | q0 | q1 | q3 | stack - 0x188 | stack - 0x190 | stack - 0x288 | stack - 0x290 | stack - 0x308 | stack - 0x310 | stack - 0x3b8 | stack - 0x3c0
  let mut v193: u64; // d0 | stack - 0x180 | stack - 0x280 | stack - 0x300 | stack - 0x3b0
  let mut v194: u64; // q0 | stack - 0x178 | stack - 0x278 | stack - 0x2f8 | stack - 0x3a8
  let mut v195: *mut i64; // d0 | d1 | stack - 0x170 | stack - 0x270 | stack - 0x2f0 | x8
  let mut v196: *mut i64; // q0 | q1 | stack - 0x168 | stack - 0x268 | stack - 0x2e8 | x8
  let mut v197: u64; // d0 | d1 | d2 | stack - 0x160 | stack - 0x390
  let mut v198: [u8; 7]; // stack - 0x158 | stack - 0x388
  let mut v199: u8; // stack - 0x151 | stack - 0x381
  let mut v200: [u8; 7]; // stack - 0x150 | stack - 0x380
  let mut v201: u8; // stack - 0x149 | stack - 0x379
  let mut v202: [u8; 7]; // stack - 0x148 | stack - 0x378
  let mut v203: u8; // stack - 0x141 | stack - 0x371
  let mut v204: *mut [u8; 16]; // d0 | stack - 0x140 | stack - 0x240 | stack - 0x370 | stack - 0x3f0
  let mut v205: *mut [u8; 16]; // q0 | stack - 0x138 | stack - 0x238 | stack - 0x368 | stack - 0x3e8
  let mut v206: *mut *mut [u8; 16]; // d0 | d1 | stack - 0x130 | stack - 0x230 | stack - 0x360 | stack - 0x3e0
  let mut v207: *mut *const (); // q0 | q1 | stack - 0x128 | stack - 0x228 | stack - 0x358 | stack - 0x3d8
  let mut v208: *mut [u8; 16]; // d0 | d2 | stack - 0x120 | stack - 0x220 | stack - 0x350 | stack - 0x3d0 | x8
  let mut v209: u64; // q0 | q2 | stack - 0x118 | stack - 0x218 | stack - 0x3c8
  let mut v210: u64; // d0 | d1 | d3 | stack - 0x110 | stack - 0x210 | stack - 0x3c0
  let mut v211: u64; // q0 | q1 | q3 | stack - 0x108 | stack - 0x208 | stack - 0x3b8
  let mut v212: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x200 | stack - 0x3b0
  let mut v213: [u8; 16]; // d0 | q0 | q1 | stack - 0x1f0 | stack - 0x3a0 | stack - 0xf0
  let mut v214: *mut [u8; 16]; // stack - 0x350 | stack - 0xa0 | x8 | x9
  
  v35 = core::ptr::null_mut__;
  if a1[3] == 0 {
    return 0;
  }
  v31 = &mut v27;
  v32 = &mut v33[1];
  v86 = (&mut v26 as u64 | 1) as *mut i64;
  v87 = &mut v28 as *mut [u8; 16];
  v57 = *a1 as *mut i64;
  v93 = &mut v57[1];
  v69 = *v57;
  v53 = CONCAT17(-(0 <= v69),CONCAT16(-(b'\0' <= (((v69 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v69 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v69 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v69 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v69 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v69 as u64) >> 8) as u8)),-(b'\0' <= (v69 as u8))))))))) & 0x8080808080808080;
  v91 = a0;
  v69 = a1[3];
// label_1053bdb94:
  while  {
    v95 = v69;
    v94 = v53;
    v94 == 0
  } {
    v43 = &mut v93[1];
    v69 = *v93;
    v57 = &mut v57[-0x80];
    v53 = CONCAT17(-(0 <= v69),CONCAT16(-(b'\0' <= (((v69 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v69 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v69 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v69 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v69 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v69 as u64) >> 8) as u8)),-(b'\0' <= (v69 as u8))))))))) & 0x8080808080808080;
    v93 = v43;
    v69 = v95;
  }
  v53 = (v94 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v94 & 0x5555555555555555) << 1;
  v53 = (v53 & 0xcccccccccccccccc) >> 2 | (v53 & 0x3333333333333333) << 2;
  v53 = (v53 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v53 & 0xf0f0f0f0f0f0f0f) << 4;
  v53 = (v53 & 0xff00ff00ff00ff00) >> 8 | (v53 & 0xff00ff00ff00ff) << 8;
  v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
  v53 = LZCOUNT(v53 >> 0x20 | v53 << 0x20) & 0x78;
  v43 = &mut v57[v53 * -2 + -0x10];
  v27 = core::ptr::null_mut__;
  if *(&mut a0[3][8] as *mut i64) != 0 {
    v43 = &mut v57[v53 * -2 + -0x10];
    v29 = core::ptr::null_mut__;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(&mut v57[v53 * -2 + -0x10],&mut v29);
    v64 = core::ptr::null_mut__;
    v69 = *(a0[2] as *mut i64);
    v56 = *(&mut a0[2][8] as *mut u64);
    v51 = ((v29 as u64) >> 0x39) as u8;
    v65 = v29 as u64 & v56;
    v83 = *((v69 + v65) as *mut u64);
    v66 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v51),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v51),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v51),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v51),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v51),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v51),CONCAT11(-(((v83 as u64) >> 8) as u8 == v51),-(v83 as u8 == v51))))))));
    v59 = v99;
    loop {
      v66 &= 0x8080808080808080;
      v99 = v59;
      if v66 != 0 {
        v73 = *(v43 as *mut u8);
        v99 = v64;
        if v73 != 0x2 { // branch-flip
          loop {
            v46 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
            v46 = (v46 & 0xffff0000ffff0000) >> 0x10 | (v46 & 0xffff0000ffff) << 0x10;
            v67 = v69 + (v65 + ((LZCOUNT(v46 >> 0x20 | v46 << 0x20) as u64) >> 3) & v56) * -0x98;
            if (v73 == *((v67 + -0x98) as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v57[v53 * -2 + -0xf],v67 + -0x90) & 1 != 0)) {
              /* kuna: unstructured goto to label_1053bdd9c */ panic!("kuna: unstructured goto to label_1053bdd9c");
            }
            v66 = v66 - 1 & v66;
            v64 = v99;
            if !(v66 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v99 = v59;
            v46 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
            v46 = (v46 & 0xffff0000ffff0000) >> 0x10 | (v46 & 0xffff0000ffff) << 0x10;
            v67 = v69 + (v65 + ((LZCOUNT(v46 >> 0x20 | v46 << 0x20) as u64) >> 3) & v56) * -0x98;
            if (((*((v67 + -0x98) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v57[v53 * -2 + -0xf],v67 + -0x90) != 0)) && (*(&mut v57[v53 * -2 + -1] as *mut u8) == *((v67 + -0x20) as *mut u8))) && ((v57[v53 * -2 + -5] == *((v67 + -0x40) as *mut i64) && (*(&mut v57[v53 * -2 + -4] as *mut u8) == *((v67 + -0x38) as *mut u8))))) {
              if *(&mut v57[v53 * -2 + -4] as *mut u8) != b'\0' { // branch-flip
                if *((v57 as i64 + v53 * -0x10 + -0x17) as *mut i64) == *((v67 + -0x2f) as *mut i64) && *((v57 as i64 + v53 * -0x10 + -0x1f) as *mut i64) == *((v67 + -0x37) as *mut i64) {
// label_1053bdcdc:
                  if (v57[v53 * -2 + -6] == *((v67 + -0x48) as *mut i64) && (*((v57 as i64 + v53 * -0x10 + -0x7f) as *mut u8) == *((v67 + -0x97) as *mut u8))) {
                    /* kuna: unstructured goto to label_1053bdd9c */ panic!("kuna: unstructured goto to label_1053bdd9c");
                  }
                }
              }
              else if (*((v57 as i64 + v53 * -0x10 + -0x1f) as *mut i64) == *((v67 + -0x37) as *mut i64) && *((v57 as i64 + v53 * -0x10 + -0x17) as *mut i64) == *((v67 + -0x2f) as *mut i64)) && *((v57 as i64 + v53 * -0x10 + -0xf) as *mut i32) == *((v67 + -0x27) as *mut i32) {
                /* kuna: unstructured goto to label_1053bdcdc */ panic!("kuna: unstructured goto to label_1053bdcdc");
              }
            }
            v66 = v66 - 1 & v66;
            v59 = v99;
            if !(v66 != 0) {
              break;
            }
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(((v83 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v83 as u64) >> 8) as u8 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_1053bde04 */ panic!("kuna: unstructured goto to label_1053bde04");
      }
      v64 = &mut v64[1];
      v65 = v65 + v64 as i64 & v56;
      v83 = *((v69 + v65) as *mut u64);
      v66 = CONCAT17(-(((v83 as u64) >> 0x38) as u8 == v51),CONCAT16(-(((v83 as u64) >> 0x30) as u8 == v51),CONCAT15(-(((v83 as u64) >> 0x28) as u8 == v51),CONCAT14(-(((v83 as u64) >> 0x20) as u8 == v51),CONCAT13(-(((v83 as u64) >> 0x18) as u8 == v51),CONCAT12(-(((v83 as u64) >> 0x10) as u8 == v51),CONCAT11(-(((v83 as u64) >> 8) as u8 == v51),-(v83 as u8 == v51))))))));
      v59 = v99;
    }
  }
  v45 = 0xff as *mut [u8; 16];
  /* kuna: unstructured goto to label_1053bdde4 */ panic!("kuna: unstructured goto to label_1053bdde4");
// label_1053bdd9c:
  if (*((v67 + -8) as *mut i64) != 0 && (*(&mut v91[1][8] as *mut i64) != 0)) {
    v96 = &mut (*((v67 + -0x10) as *mut *mut i64))[*((v67 + -8) as *mut i64) * 0x10];
    v98 = *(*v91 as *mut *mut i64);
    v99 = *((*v91 as i64 + 8) as *mut *mut i64);
    v88 = *(&mut v91[5][8] as *mut i64);
    v97 = *(v91[4] as *mut *mut i64);
    v92 = *(&mut v91[4][8] as *mut *mut i64);
    v90 = CONCAT44(v90._4_4_,0xff) as *mut i64;
    v69 = v88;
    v64 = *((v67 + -0x10) as *mut *mut i64);
    v89 = v43;
    /* kuna: unstructured goto to label_1053bdf98 */ panic!("kuna: unstructured goto to label_1053bdf98");
  }
// label_1053bde04:
  v26 = 0xff;
  v45 = 0xff as *mut [u8; 16];
  a0 = v91;
  /* kuna: unstructured goto to label_1053bde0c */ panic!("kuna: unstructured goto to label_1053bde0c");
// label_1053bdf98:
  if v69 != 0 {
// label_1053be49c:
    v59 = &mut v64[0x10];
    v29 = core::ptr::null_mut__;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v64,&mut v29);
    v69 = 0;
    v51 = ((v29 as u64) >> 0x39) as u8;
    v45 = v29;
    loop {
      v66 = v45 as u64 & v99 as u64;
      v83 = *((v98 as i64 + v66) as *mut u64);
      v55 = ((v83 as u64) >> 8) as u8;
      v76 = ((v83 as u64) >> 0x10) as u8;
      v77 = ((v83 as u64) >> 0x18) as u8;
      v78 = ((v83 as u64) >> 0x20) as u8;
      v79 = ((v83 as u64) >> 0x28) as u8;
      v80 = ((v83 as u64) >> 0x30) as u8;
      v81 = ((v83 as u64) >> 0x38) as u8;
      v53 = CONCAT17(-(v81 == v51),CONCAT16(-(v80 == v51),CONCAT15(-(v79 == v51),CONCAT14(-(v78 == v51),CONCAT13(-(v77 == v51),CONCAT12(-(v76 == v51),CONCAT11(-(v55 == v51),-(v83 as u8 == v51)))))))) & 0x8080808080808080;
      if v53 != 0 {
        v73 = *(v64 as *mut u8);
        if v73 != 0x2 { // branch-flip
          loop {
            v56 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
            v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
            v68 = &mut v98[(v66 + ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) & v99 as u64) * -0x39];
            if (v73 == *(&mut v68[-0x39] as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v64[1],&mut v68[-0x38]) & 1 != 0)) {
              /* kuna: unstructured goto to label_1053be674 */ panic!("kuna: unstructured goto to label_1053be674");
            }
            v53 = v53 - 1 & v53;
            if !(v53 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v56 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
            v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
            v68 = &mut v98[(v66 + ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) & v99 as u64) * -0x39];
            if (((*(&mut v68[-0x39] as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v64[1],&mut v68[-0x38]) != 0)) && (*(&mut v64[0xf] as *mut u8) == *(&mut v68[-0x2a] as *mut u8))) && ((v64[0xb] == v68[-0x2e] && (*(&mut v64[0xc] as *mut u8) == *(&mut v68[-0x2d] as *mut u8))))) {
              if *(&mut v64[0xc] as *mut u8) != b'\0' { // branch-flip
                if *((v64 as i64 + 0x69) as *mut i64) == *((v68 as i64 + -0x15f) as *mut i64) && *((v64 as i64 + 0x61) as *mut i64) == *((v68 as i64 + -0x167) as *mut i64) {
// label_1053be5bc:
                  if (v64[10] == v68[-0x2f] && (*((v64 as i64 + 1) as *mut u8) == *((v68 as i64 + -0x1c7) as *mut u8))) {
                    /* kuna: unstructured goto to label_1053be674 */ panic!("kuna: unstructured goto to label_1053be674");
                  }
                }
              }
              else if (*((v64 as i64 + 0x61) as *mut i64) == *((v68 as i64 + -0x167) as *mut i64) && *((v64 as i64 + 0x69) as *mut i64) == *((v68 as i64 + -0x15f) as *mut i64)) && *((v64 as i64 + 0x71) as *mut i32) == *((v68 as i64 + -0x157) as *mut i32) {
                /* kuna: unstructured goto to label_1053be5bc */ panic!("kuna: unstructured goto to label_1053be5bc");
              }
            }
            v53 = v53 - 1 & v53;
            if !(v53 != 0) {
              break;
            }
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(v81 == 0xff),CONCAT16(-(v80 == 0xff),CONCAT15(-(v79 == 0xff),CONCAT14(-(v78 == 0xff),CONCAT13(-(v77 == 0xff),CONCAT12(-(v76 == 0xff),CONCAT11(-(v55 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_1053be664 */ panic!("kuna: unstructured goto to label_1053be664");
      }
      v69 += 8;
      v45 = (v66 + v69) as *mut [u8; 16];
    }
  }
// label_1053be158:
  v59 = &mut v64[0x10];
  v29 = core::ptr::null_mut__;
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v64,&mut v29);
  v69 = 0;
  v51 = ((v29 as u64) >> 0x39) as u8;
  v45 = v29;
  loop {
    v66 = v45 as u64 & v99 as u64;
    v83 = *((v98 as i64 + v66) as *mut u64);
    v55 = ((v83 as u64) >> 8) as u8;
    v76 = ((v83 as u64) >> 0x10) as u8;
    v77 = ((v83 as u64) >> 0x18) as u8;
    v78 = ((v83 as u64) >> 0x20) as u8;
    v79 = ((v83 as u64) >> 0x28) as u8;
    v80 = ((v83 as u64) >> 0x30) as u8;
    v81 = ((v83 as u64) >> 0x38) as u8;
    v53 = CONCAT17(-(v81 == v51),CONCAT16(-(v80 == v51),CONCAT15(-(v79 == v51),CONCAT14(-(v78 == v51),CONCAT13(-(v77 == v51),CONCAT12(-(v76 == v51),CONCAT11(-(v55 == v51),-(v83 as u8 == v51)))))))) & 0x8080808080808080;
    if v53 != 0 {
      v73 = *(v64 as *mut u8);
      if v73 != 0x2 { // branch-flip
        loop {
          v56 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
          v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
          v68 = &mut v98[(v66 + ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) & v99 as u64) * -0x39];
          if (v73 == *(&mut v68[-0x39] as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v64[1],&mut v68[-0x38]) & 1 != 0)) {
            /* kuna: unstructured goto to label_1053be140 */ panic!("kuna: unstructured goto to label_1053be140");
          }
          v53 = v53 - 1 & v53;
          if !(v53 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v56 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
          v56 = (v56 & 0xffff0000ffff0000) >> 0x10 | (v56 & 0xffff0000ffff) << 0x10;
          v68 = &mut v98[(v66 + ((LZCOUNT(v56 >> 0x20 | v56 << 0x20) as u64) >> 3) & v99 as u64) * -0x39];
          if (((*(&mut v68[-0x39] as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v64[1],&mut v68[-0x38]) != 0)) && (*(&mut v64[0xf] as *mut u8) == *(&mut v68[-0x2a] as *mut u8))) && ((v64[0xb] == v68[-0x2e] && (*(&mut v64[0xc] as *mut u8) == *(&mut v68[-0x2d] as *mut u8))))) {
            if *(&mut v64[0xc] as *mut u8) != b'\0' { // branch-flip
              if *((v64 as i64 + 0x69) as *mut i64) == *((v68 as i64 + -0x15f) as *mut i64) && *((v64 as i64 + 0x61) as *mut i64) == *((v68 as i64 + -0x167) as *mut i64) {
// label_1053be098:
                if (v64[10] == v68[-0x2f] && (*((v64 as i64 + 1) as *mut u8) == *((v68 as i64 + -0x1c7) as *mut u8))) {
                  /* kuna: unstructured goto to label_1053be140 */ panic!("kuna: unstructured goto to label_1053be140");
                }
              }
            }
            else if (*((v64 as i64 + 0x61) as *mut i64) == *((v68 as i64 + -0x167) as *mut i64) && *((v64 as i64 + 0x69) as *mut i64) == *((v68 as i64 + -0x15f) as *mut i64)) && *((v64 as i64 + 0x71) as *mut i32) == *((v68 as i64 + -0x157) as *mut i32) {
              /* kuna: unstructured goto to label_1053be098 */ panic!("kuna: unstructured goto to label_1053be098");
            }
          }
          v53 = v53 - 1 & v53;
          if !(v53 != 0) {
            break;
          }
        }
      }
    }
    if NEON_umaxv(CONCAT17(-(v81 == 0xff),CONCAT16(-(v80 == 0xff),CONCAT15(-(v79 == 0xff),CONCAT14(-(v78 == 0xff),CONCAT13(-(v77 == 0xff),CONCAT12(-(v76 == 0xff),CONCAT11(-(v55 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 != 0 {
      /* kuna: unstructured goto to label_1053be14c */ panic!("kuna: unstructured goto to label_1053be14c");
    }
    v69 += 8;
    v45 = (v66 + v69) as *mut [u8; 16];
  }
// label_1053be674:
  v60 = v68[-0x28] as *mut u64;
// label_1053be194:
  if v60 != &mut (v68[-0x28] as *mut u64)[v68[-0x27] * 0xd] {
    v53 = v60[5] ^ (v60[4] * 0x517cc1b727220a95 >> 0x3b | v60[4] * 0x2f9836e4e44152a0);
    v53 = v60[6] ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
    v53 = v60[7] ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
    v53 = *v60 ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
    v51 = *(&mut v60[1] as *mut u8);
    v53 = v51 as u64 ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
    if v51 != 1 { // branch-flip
      v53 = (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0) ^ 0x14;
      v53 = *((v60 as i64 + 9) as *mut u64) ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
      v53 = *((v60 as i64 + 0x11) as *mut u64) ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
      v66 = *((v60 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v53 = *((v60 as i64 + 9) as *mut u64) ^ (v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0);
      v66 = *((v60 as i64 + 0x11) as *mut u64);
    }
    v66 ^= v53 * 0x517cc1b727220a95 >> 0x3b | v53 * 0x2f9836e4e44152a0;
    v53 = v60[9];
    v8 = v60[8] as *mut u64;
    if v60[0xc] <= 1 {
      v53 = v60[0xc];
      v8 = &mut v60[8];
    }
    v66 = (v53 ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    if v53 != 0 {
      v48 = (v8 as i64 + 0x11) as *mut u64;
      loop {
        loop {
          v66 = *((v48 as i64 + -0x11) as *mut u64) ^ (v66 >> 0x3b | v66 << 5);
          v66 = *((v48 as i64 + -9) as *mut u8) as u64 ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0);
          if *((v48 as i64 + -9) as *mut u8) != 1 {
            break;
          }
          v66 = v48[-1] ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0);
          v66 = (*v48 ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v1 = &mut v48[4];
          v2 = (v48 as i64 + 0xf) as *mut u64;
          v48 = v1;
          if v2 == &mut v8[v53 * 4] {
            /* kuna: unstructured goto to label_1053be2d8 */ panic!("kuna: unstructured goto to label_1053be2d8");
          }
        }
        v66 = (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0) ^ 0x14;
        v66 = v48[-1] ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0);
        v66 = *v48 ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0);
        v66 = (*(&mut v48[1] as *mut u32) as u64 ^ (v66 * 0x517cc1b727220a95 >> 0x3b | v66 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v1 = &mut v48[4];
        v2 = (v48 as i64 + 0xf) as *mut u64;
        v48 = v1;
        if !(v2 != &mut v8[v53 * 4]) {
          break;
        }
      }
    }
// label_1053be2d8:
    v69 = 0;
    v48 = &mut v60[0xd];
    v55 = (v66 >> 0x39) as u8;
    loop {
      v66 &= v92 as u64;
      v83 = *((v97 as i64 + v66) as *mut u64);
      v76 = ((v83 as u64) >> 8) as u8;
      v77 = ((v83 as u64) >> 0x10) as u8;
      v78 = ((v83 as u64) >> 0x18) as u8;
      v79 = ((v83 as u64) >> 0x20) as u8;
      v80 = ((v83 as u64) >> 0x28) as u8;
      v81 = ((v83 as u64) >> 0x30) as u8;
      v82 = ((v83 as u64) >> 0x38) as u8;
      v56 = CONCAT17(-(v82 == v55),CONCAT16(-(v81 == v55),CONCAT15(-(v80 == v55),CONCAT14(-(v79 == v55),CONCAT13(-(v78 == v55),CONCAT12(-(v77 == v55),CONCAT11(-(v76 == v55),-(v83 as u8 == v55)))))))) & 0x8080808080808080;
      if v56 != 0 {
        loop {
          v65 = (v56 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v56 >> 7 & 0xff00ff00ff00ff) << 8;
          v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
          v65 = v66 + ((LZCOUNT(v65 >> 0x20 | v65 << 0x20) as u64) >> 3) & v92 as u64;
          if (((v60[5] == v97[v65 * -0x14 + -0xf] && v60[4] == v97[v65 * -0x14 + -0x10] && (v60[7] == v97[v65 * -0x14 + -0xd] && v60[6] == v97[v65 * -0x14 + -0xe])) && (*v60 == v97[v65 * -0x14 + -0x14])) && (v51 == *(&mut v97[v65 * -0x14 + -0x13] as *mut u8))) {
            if v51 != 0 { // branch-flip
              if *((v60 as i64 + 0x11) as *mut i64) == *((v97 as i64 + v65 * -0xa0 + -0x8f) as *mut i64) && *((v60 as i64 + 9) as *mut i64) == *((v97 as i64 + v65 * -0xa0 + -0x97) as *mut i64) {
// label_1053be3b0:
                v46 = v97[v65 * -0x14 + -0xb];
                v43 = v97[v65 * -0x14 + -0xc] as *mut i64;
                if (v97[v65 * -0x14 + -8] as u64) <= 1 {
                  v46 = v97[v65 * -0x14 + -8];
                  v43 = &mut v97[v65 * -0x14 + -0xc];
                }
                if v53 == v46 {
                  if v53 == 0 {
// label_1053be184:
                    v60 = v48;
                    if 2 <= (v97[v65 * -0x14 + -7] as u64) {
                      /* kuna: unstructured goto to label_1053be194 */ panic!("kuna: unstructured goto to label_1053be194");
                    }
                    /* kuna: unstructured goto to label_1053be664 */ panic!("kuna: unstructured goto to label_1053be664");
                  }
                  v67 = 0;
                  v46 = v53;
                  while  {
                    (*((v8 as i64 + v67) as *mut i64) == *((v43 as i64 + v67) as *mut i64) && (v73 = *((v8 as i64 + v67 + 8) as *mut u8), v73 == *((v43 as i64 + v67 + 8) as *mut u8)))
                  } {
                    if v73 != b'\0' { // branch-flip
                      if *((v8 as i64 + v67 + 0x11) as *mut i64) != *((v43 as i64 + v67 + 0x11) as *mut i64) || *((v8 as i64 + v67 + 9) as *mut i64) != *((v43 as i64 + v67 + 9) as *mut i64) {
                        break;
                      }
                    }
                    else if (*((v8 as i64 + v67 + 9) as *mut i64) != *((v43 as i64 + v67 + 9) as *mut i64) || *((v8 as i64 + v67 + 0x11) as *mut i64) != *((v43 as i64 + v67 + 0x11) as *mut i64)) || *((v8 as i64 + v67 + 0x19) as *mut i32) != *((v43 as i64 + v67 + 0x19) as *mut i32) {
                      break;
                    }
                    v67 += 0x20;
                    v46 -= 1;
                    if v46 == 0 {
                      /* kuna: unstructured goto to label_1053be184 */ panic!("kuna: unstructured goto to label_1053be184");
                    }
                  }
                }
              }
            }
            else if (*((v60 as i64 + 9) as *mut i64) == *((v97 as i64 + v65 * -0xa0 + -0x97) as *mut i64) && *((v60 as i64 + 0x11) as *mut i64) == *((v97 as i64 + v65 * -0xa0 + -0x8f) as *mut i64)) && *((v60 as i64 + 0x19) as *mut i32) == *((v97 as i64 + v65 * -0xa0 + -0x87) as *mut i32) {
              /* kuna: unstructured goto to label_1053be3b0 */ panic!("kuna: unstructured goto to label_1053be3b0");
            }
          }
          v56 = v56 - 1 & v56;
          if !(v56 != 0) {
            break;
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(v82 == 0xff),CONCAT16(-(v81 == 0xff),CONCAT15(-(v80 == 0xff),CONCAT14(-(v79 == 0xff),CONCAT13(-(v78 == 0xff),CONCAT12(-(v77 == 0xff),CONCAT11(-(v76 == 0xff),-(v83 as u8 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_1053be664 */ panic!("kuna: unstructured goto to label_1053be664");
      }
      v69 += 8;
      v66 += v69;
    }
  }
// label_1053be694:
  a0 = v91;
  v43 = v89;
  v52 = v90 as u32;
  if v90 as u32 == 0xff {
    v52 = *(&mut v68[-0x23] as *mut u8) as u32;
    v130 = *((v68 as i64 + -0xe7) as *mut u64);
    v131 = *((v68 as i64 + -0xdf) as *mut u64);
    v128 = *((v68 as i64 + -0xf7) as *mut *mut [u8; 16]);
    v129 = *((v68 as i64 + -0xef) as *mut u64);
    v126 = *((v68 as i64 + -0x107) as *mut *mut *mut [u8; 16]);
    v127 = *((v68 as i64 + -0xff) as *mut *mut *const ());
    v34 = *((v68 as i64 + -0x117) as *mut *mut [u8; 16]);
    v125 = *((v68 as i64 + -0x10f) as *mut *mut [u8; 16]);
    v19._0_16_ = *((v68 as i64 + -0xb7) as *mut [u8; 16]);
    v137 = ((v68[-0x15] as u64) >> 8) as [u8; 7];
    v139 = ((v68[-0x14] as u64) >> 8) as [u8; 7];
    v138 = v68[-0x14] as u8;
    v133._0_16_ = *((v68 as i64 + -199) as *mut [u8; 16]);
    v136 = SUB161(v19._0_16_,0xf);
    v135 = SUB167(v19._0_16_,8);
    v134 = SUB168(v19._0_16_,0);
    v132._0_16_ = *((v68 as i64 + -0xd7) as *mut [u8; 16]);
  }
  v90 = CONCAT44(v90._4_4_,v52) as *mut i64;
  if *(&mut v68[-3] as *mut u8) & 1 != 0 {
    v69 = 0;
    v61 = *((v68 as i64 + -0xf) as *mut *mut [u8; 16]);
    v44 = *((v68 as i64 + -0x17) as *mut *mut [u8; 16]);
    v45 = v33[1];
    v47 = v33[0];
    if v27 <= (0x2 as *mut [u8; 16]) {
      v45 = v27;
      v47 = v33 as *mut [u8; 16];
    }
    loop {
      if v45 as i64 * 0x10 - v69 == 0 {
        v69 = 8;
        v6 = &mut v32;
        if v27 <= (0x2 as *mut [u8; 16]) {
          v69 = 0x20;
          v6 = &mut v31;
        }
        v54 = *v6;
        v45 = v27;
        if v27 <= (0x2 as *mut [u8; 16]) {
          v45 = 0x2 as *mut [u8; 16];
        }
        v49 = *((v33 as i64 + v69) as *mut *mut [u8; 16]);
        if *((v33 as i64 + v69) as *mut *mut [u8; 16]) == v45 {
          __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidj2_E21reserve_one_uncheckedCsd3o7nXBhynO_6thread(v33);
          v54 = &mut v33[1];
          v47 = v33[0];
          v49 = v33[1];
        }
        *(v47[v49 as i64] as *mut *mut [u8; 16]) = v44;
        *((v47[v49 as i64] as i64 + 8) as *mut *mut [u8; 16]) = v61;
        *v54 = &mut (**v54)[1] as *mut [u8; 16];
        break;
      }
      v64 = (*v47 as i64 + v69) as *mut i64;
      v69 += 0x10;
      if !(v64[1] as *mut [u8; 16] != v61 || *v64 as *mut [u8; 16] != v44) {
        break;
      }
    }
  }
  v69 = v88;
  v64 = v59;
  if v59 == v96 {
    /* kuna: unstructured goto to label_1053be7dc */ panic!("kuna: unstructured goto to label_1053be7dc");
  }
  /* kuna: unstructured goto to label_1053bdf98 */ panic!("kuna: unstructured goto to label_1053bdf98");
// label_1053be664:
  v64 = v59;
  if v59 == v96 {
    /* kuna: unstructured goto to label_1053be76c */ panic!("kuna: unstructured goto to label_1053be76c");
  }
  /* kuna: unstructured goto to label_1053be49c */ panic!("kuna: unstructured goto to label_1053be49c");
// label_1053be140:
  if v68[-0x27] == 0 {
    /* kuna: unstructured goto to label_1053be694 */ panic!("kuna: unstructured goto to label_1053be694");
  }
// label_1053be14c:
  v64 = v59;
  if v59 == v96 {
    /* kuna: unstructured goto to label_1053be76c */ panic!("kuna: unstructured goto to label_1053be76c");
  }
  /* kuna: unstructured goto to label_1053be158 */ panic!("kuna: unstructured goto to label_1053be158");
// label_1053be7dc:
  v193 = v132._0_8_;
  v194 = v132._8_8_;
  v195 = v133._0_8_ as *mut i64;
  v196 = v133._8_8_ as *mut i64;
  v191._8_8_ = v129;
  v191._0_8_ = v128 as u64;
  v192._8_8_ = v131;
  v192._0_8_ = v130;
  v45 = (v90 as u64 & 0xffffffff) as *mut [u8; 16];
// label_1053be814:
  v86[8] = v193;
  v86[9] = v194;
  v86[10] = v195 as i64;
  v86[0xb] = v196 as i64;
  v86[0xc] = v134;
  v86[0xd] = CONCAT17(v136,v135);
  *((v86 as i64 + 0x6f) as *mut u64) = CONCAT71(v137,v136);
  *((v86 as i64 + 0x77) as *mut u64) = CONCAT71(v139,v138);
  *v86 = v34 as i64;
  v86[1] = v125 as i64;
  v86[2] = v126 as i64;
  v86[3] = v127 as i64;
  v86[4] = v191._0_8_;
  v86[5] = v191._8_8_;
  v86[6] = v192._0_8_;
  v86[7] = v192._8_8_;
  v19._8_8_ = v180 as u64;
  v19._0_8_ = v179 as u64;
  *(*v87 as *mut *mut [u8; 16]) = v33[0];
  *((*v87 as i64 + 8) as *mut *mut [u8; 16]) = v33[1];
  v87[1] = v19._0_16_;
  *(v87[2] as *mut *mut [u8; 16]) = v27;
  v29 = v34;
  v188 = v125 as *mut *const ();
  v189 = v126;
  v190 = v127;
  v197 = v134;
  v198 = v135;
  v199 = v136;
  v200 = v137;
  v201 = v138;
  v202 = v139;
// label_1053bdde4:
  v26 = SUB81(v45,0);
// label_1053bde0c:
  v69 = *(a0[10] as *mut i64);
  v60 = *((v69 + 0x10) as *mut *mut u64);
  v42 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationNtNtB8_9allocator11RcAllocatorE3getB1b_EB28_(v60,v43) as *mut u8;
  v52 = v45 as u32;
  if v52 != 0xff { // branch-flip
    if (v42 != core::ptr::null_mut__ && (*v42 == v52)) {
      v41 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v42[8],&mut v30);
      if (v52 != 2 || (v41 == 0)) {
        v41 ^= 1;
        if v52 == 2 {
          v41 = 1;
        }
        if v41 & 1 == 0 {
// label_1053bdee8:
          v47 = *(&mut v42[0x88] as *mut *mut [u8; 16]);
          v9 = *(&mut v42[0x80] as *mut *mut u8);
          if *(&mut v42[0xa0] as *mut *mut [u8; 16]) <= (0x2 as *mut [u8; 16]) {
            v47 = *(&mut v42[0xa0] as *mut *mut [u8; 16]);
            v9 = &mut v42[0x80];
          }
          v44 = v124;
          v61 = v87;
          if (0x3 as *mut [u8; 16]) <= v124 {
            v44 = v121;
            v61 = v28;
          }
          if v47 == v44 {
            while  {
              v44 = v28;
              v49 = v124;
              v47 != core::ptr::null_mut__
            } {
              v42 = &mut v9[0x10];
              v44 = &mut v61[1];
              if *(&mut v9[8] as *mut *mut [u8; 16]) != *((*v61 as i64 + 8) as *mut *mut [u8; 16]) || *(v9 as *mut *mut [u8; 16]) != *(*v61 as *mut *mut [u8; 16]) {
                /* kuna: unstructured goto to label_1053be8a8 */ panic!("kuna: unstructured goto to label_1053be8a8");
              }
              v47 = &mut v47[-1][0xf] as *mut [u8; 16];
              v9 = v42;
              v61 = v44;
            }
// label_1053bf308:
            if (0x3 as *mut [u8; 16]) <= v49 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,(v49 as i64) << 4,1);
            }
            /* kuna: unstructured goto to label_1053bdb78 */ panic!("kuna: unstructured goto to label_1053bdb78");
          }
        }
      }
      else if ((v42[0x78] == v119 && (*(&mut v42[0x58] as *mut *mut i64) == v111)) && (v42[0x60] == v112)) {
        if v42[0x60] != 0 { // branch-flip
          if *(&mut v42[0x69] as *mut i64) == CONCAT17(v116,v115) && *(&mut v42[0x61] as *mut i64) == CONCAT17(v114,v113) {
// label_1053be888:
            if (*(&mut v42[0x50] as *mut *mut i64) == v110 && (v42[1] == v100)) {
              /* kuna: unstructured goto to label_1053bdee8 */ panic!("kuna: unstructured goto to label_1053bdee8");
            }
          }
        }
        else if (*(&mut v42[0x61] as *mut i64) == CONCAT17(v114,v113) && *(&mut v42[0x69] as *mut i64) == CONCAT17(v116,v115)) && *(&mut v42[0x71] as *mut i32) == v117 {
          /* kuna: unstructured goto to label_1053be888 */ panic!("kuna: unstructured goto to label_1053be888");
        }
      }
    }
  }
  else if v42 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1053bdb78 */ panic!("kuna: unstructured goto to label_1053bdb78");
  }
// label_1053be8a8:
  if v35 == core::ptr::null_mut__ {
    v48 = *((v69 + 0x18) as *mut *mut u64);
    v53 = *v60;
    *v60 = v53 + 1;
    if (0xffffffffffffffff <= v53 || (v53 = *v48, *v48 = v53 + 1, 0xffffffffffffffff <= v53)) {
      v25 = SoftwareBreakpoint(1,0x1053bf780) as *mut *const (); // jump-as-call, return-dupe
      return (*v25)();
    }
    v35 = v60;
    v36 = v48;
  }
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationNtNtB7_9allocator11RcAllocatorE6removeB27_(&mut v34,&mut v35,v43);
  if v34 as u8 != 0xff {
    v204 = v141;
    v205 = v142;
    v206 = v143;
    v207 = v144;
    v208 = v145;
    v193 = v132._0_8_;
    v194 = v132._8_8_;
    v195 = v133._0_8_ as *mut i64;
    v196 = v133._8_8_ as *mut i64;
    v197 = v134;
    v199 = v136;
    v198 = v135;
    v201 = v138;
    v200 = v137;
    v203 = v140;
    v202 = v139;
    v29 = v34;
    v188 = v125 as *mut *const ();
    v189 = v126;
    v190 = v127;
    v191._8_8_ = v129;
    v191._0_8_ = v128 as u64;
    v192._8_8_ = v131;
    v192._0_8_ = v130;
    __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1a_NtNtB7_9allocator11RcAllocatorE6removeCsd3o7nXBhynO_6thread(v33,&mut v36,&mut v29);
    if (0x3 as *mut [u8; 16]) <= v208 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v204,(v208 as i64) << 4,1);
    }
  }
  if v52 == 0xff {
    /* kuna: unstructured goto to label_1053bdb78 */ panic!("kuna: unstructured goto to label_1053bdb78");
  }
  v141 = v28;
  v142 = v121;
  v143 = v122;
  v144 = v123;
  v132._8_8_ = v109;
  v132._0_8_ = v108;
  v133._8_8_ = v111 as u64;
  v133._0_8_ = v110 as u64;
  v160 = CONCAT71(v120,v119);
  v134 = CONCAT71(v113,v112);
  v136 = ((v115 as [u8; 7]) >> 0x30) as u8;
  v135 = CONCAT71(v115,v114) as [u8; 7];
  v138 = ((v118 as [u8; 3]) >> 0x10) as u8;
  v137 = CONCAT35(v118,CONCAT41(v117,v116)) as [u8; 7];
  v140 = ((v120 as [u8; 7]) >> 0x30) as u8;
  v139 = CONCAT71(v120,v119) as [u8; 7];
  v34 = CONCAT62(v101,CONCAT11(v100,v26)) as *mut [u8; 16];
  v10[1] = v100;
  v10[0] = v26;
  v10._2_6_ = v101;
  v10._8_8_ = v30 as u64;
  v146._8_8_ = v103 as u64;
  v146._0_8_ = v102 as u64;
  v125 = v30;
  v126 = v102;
  v127 = v103;
  v11._8_8_ = v105;
  v11._0_8_ = v104 as u64;
  v128 = v104;
  v129 = v105;
  v130 = v106;
  v131 = v107;
  v147 = v106;
  v148 = v107;
  v145 = v124;
  v156 = v115;
  v155 = v114;
  v154 = v113;
  v153 = v112;
  v159 = v118;
  v158 = v117;
  v157 = v116;
  v149 = v108;
  v150 = v109;
  v151 = v110;
  v152 = v111;
  v37 = *v43 as *mut [u8; 16];
  v38 = v43[1] as *mut [u8; 16];
  v161 = v43[2] as *mut *mut [u8; 16];
  v162 = v43[3] as *mut *const ();
  v163 = v43[4];
  v164 = v43[5];
  v165 = v43[6];
  v166 = v43[7];
  v167 = v43[8];
  v168 = v43[9];
  v169 = v43[10] as *mut i64;
  v170 = v43[0xb] as *mut i64;
  v69 = v43[0xe];
  v178 = v43[0xf];
  v172 = ((v43[0xc] as u64) >> 8) as [u8; 7];
  v171 = v43[0xc] as u8;
  v174 = ((v43[0xd] as u64) >> 8) as [u8; 7];
  v173 = v43[0xd] as u8;
  v177 = ((v69 as u64) >> 0x28) as [u8; 3];
  v176 = ((v69 as u64) >> 8) as i32;
  v175 = v69 as u8;
  v33[0] = *v43 as *mut [u8; 16];
  v33[1] = v43[1] as *mut [u8; 16];
  v179 = v43[2] as *mut *mut [u8; 16];
  v180 = v43[3] as *mut *const ();
  v27 = v43[4] as *mut [u8; 16];
  v181 = v43[5];
  v182 = v43[6];
  v183 = v43[7];
  v184._0_16_ = *(&mut v43[8] as *mut [u8; 16]);
  v185._0_16_ = *(&mut v43[10] as *mut [u8; 16]);
  v186._0_16_ = *(&mut v43[0xc] as *mut [u8; 16]);
  v187._0_16_ = *(&mut v43[0xe] as *mut [u8; 16]);
  v29 = (v29 as u64 & 0xffffffff00000000) as *mut [u8; 16];
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher32ECsd3o7nXBhynO_6thread(&mut v26,&mut v29);
  v41 = v29 as u32;
  v43 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1D_NtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCsd3o7nXBhynO_6thread(&mut v36) as *mut i64;
  v52 = 0;
  v69 = 0;
  v99 = CONCAT44(v99._4_4_,v41) as *mut i64;
  while *v43 == 0 {
    v5 = 1 << ((v41 >> ((v52 & 0x1f) as u64) & 0x1f) as u64);
    v4 = *(&mut v43[0x22] as *mut u32);
    v3 = v4 & v5 - 1;
    v73 = POPCOUNT((v3 >> 8) as u8);
    v74 = POPCOUNT((v3 >> 0x10) as u8);
    v75 = POPCOUNT((v3 >> 0x18) as u8);
    v7 = CONCAT41(CONCAT13(v75,CONCAT12(v74,CONCAT11(v73,POPCOUNT(v3 as u8)))) >> 8,POPCOUNT(v3 as u8) + v73 + v74 + v75);
    v53 = v7 as u64;
    if v4 & v5 == 0 {
      *(&mut v43[0x22] as *mut u32) = v4 | v5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x440,8) as *mut [u8; 16];
      if a0 != core::ptr::null_mut__ { // branch-flip
        v70._8_8_ = 1;
        v70._0_8_ = 1;
        *a0 = v70._0_16_;
        *(a0[1] as *mut u64) = 1;
        *(&mut a0[0x43][8] as *mut u64) = 0;
        v41 = *(&mut v43[1] as *mut u32);
        v45 = (v41 as u64) as *mut [u8; 16];
        v39 = v53;
        if (v7 as u32) <= v41 {
          if v41 != 0x20 {
            memmove(&mut v43[v53 + 3],&mut v43[v53 + 2],(v45 as i64 - v53) * 8);
            v43[v53 + 2] = a0 as i64;
            *(&mut v43[1] as *mut u32) = v41 + 1;
            v41 = v99 as u32;
            /* kuna: unstructured goto to label_1053bea68 */ panic!("kuna: unstructured goto to label_1053bea68");
          }
          v29 = a0; // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1090f93e5,0x2b,&mut v29,0x1098b6758,s_1098b6ec0);
          v29 = a0; // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1090f93e5,0x2b,&mut v29,0x1098b6778,s_1098b6ec0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x440);
      }
      v29 = &mut v39 as *mut [u8; 16];
      v189 = v40;
      v40[0] = v45;
      /* kuna: unstructured goto to label_1053bf75c */ panic!("kuna: unstructured goto to label_1053bf75c");
    }
// label_1053bea68:
    v43 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1D_NtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCsd3o7nXBhynO_6thread(&mut v43[v53 + 2]) as *mut i64;
    v69 += 1;
    v52 += 5;
  }
  v73 = v10[0];
  v51 = v10[1];
  v55 = v160 as u8;
  if *v43 != 1 { // branch-flip
    v63 = v43[2] as *mut u8;
    v69 = v43[3];
    if v69 != 0 {
      v67 = v69 * 0x108;
      v58 = v63;
      if v10[0] != 0x2 { // branch-flip
        loop {
          if (*v58 == v73 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v58[8],&mut v10[8]) & 1 != 0)) {
            /* kuna: unstructured goto to label_1053becb0 */ panic!("kuna: unstructured goto to label_1053becb0");
          }
          v58 = &mut v58[0x108];
          v67 -= 0x108;
          if !(v67 != 0) {
            break;
          }
        }
      }
      else {
        v62 = 0;
        v97 = CONCAT44(v97._4_4_,v153 as u32) as *mut i64;
        v96 = CONCAT17(v157,v156) as *mut i64;
        v92 = CONCAT17(v155,v154) as *mut i64;
        v98 = v152;
        v90 = v151;
        v89 = CONCAT44(v89._4_4_,v10[1] as u32) as *mut i64;
        loop {
          if (((v63[v62] == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v63[v62 + 8],&mut v10[8]) != 0)) && (v63[v62 + 0x78] as u8 == v55)) && ((*(&mut v63[v62 + 0x58] as *mut *mut i64) == v98 && (v63[v62 + 0x60] as u8 == v97 as u32)))) {
            if v97 as u64 & 1 != 0 { // branch-flip
              if *(&mut v63[v62 + 0x69] as *mut *mut i64) == v96 && *(&mut v63[v62 + 0x61] as *mut *mut i64) == v92 {
// label_1053bef4c:
                if *(&mut v63[v62 + 0x50] as *mut *mut i64) == v90 {
                  v58 = &mut v63[v62];
                  if v58[1] as u8 == v89 as u32 {
                    /* kuna: unstructured goto to label_1053becb0 */ panic!("kuna: unstructured goto to label_1053becb0");
                  }
                }
              }
            }
            else if (*(&mut v63[v62 + 0x61] as *mut i64) == CONCAT17(v155,v154) && *(&mut v63[v62 + 0x69] as *mut i64) == CONCAT17(v157,v156)) && *(&mut v63[v62 + 0x71] as *mut i32) == v158 {
              /* kuna: unstructured goto to label_1053bef4c */ panic!("kuna: unstructured goto to label_1053bef4c");
            }
          }
          v62 += 0x108;
          if !(v67 - v62 != 0) {
            break;
          }
        }
      }
    }
    v193 = v149;
    v194 = v150;
    v195 = v151;
    v196 = v152;
    v197 = CONCAT71(v154,v153);
    v199 = ((v156 as [u8; 7]) >> 0x30) as u8;
    v198 = CONCAT71(v156,v155) as [u8; 7];
    v201 = ((v159 as [u8; 3]) >> 0x10) as u8;
    v200 = CONCAT35(v159,CONCAT41(v158,v157)) as [u8; 7];
    v203 = ((v160 as u64) >> 0x38) as u8;
    v202 = v160 as [u8; 7];
    v29 = v10._0_8_ as *mut [u8; 16];
    v188 = v10._8_8_ as *mut *const ();
    v189 = v146._0_8_ as *mut *mut [u8; 16];
    v190 = v146._8_8_ as *mut *const ();
    v191._0_16_ = v11._0_16_;
    v192._8_8_ = v148;
    v192._0_8_ = v147;
    v208 = v27;
    v209 = v181;
    v210 = v182;
    v211 = v183;
    v204 = v33[0];
    v205 = v33[1];
    v206 = v179;
    v207 = v180;
    v13._0_16_ = v186._0_16_;
    v15._0_16_ = v187._0_16_;
    v212._0_16_ = v184._0_16_;
    v213._0_16_ = v185._0_16_;
    if v69 == v43[1] {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1Q_EE8grow_oneCsd3o7nXBhynO_6thread(&mut v43[1]);
      v63 = v43[2] as *mut u8;
    }
    v60 = &mut v63[v69 * 0x108] as *mut u64;
    v60[0x18] = v212._0_8_;
    v60[0x19] = v212._8_8_;
    v60[0x1a] = v213._0_8_;
    v60[0x1b] = v213._8_8_;
    v60[0x1c] = v13._0_8_;
    v60[0x1d] = v13._8_8_;
    v60[0x1e] = v15._0_8_;
    v60[0x1f] = v15._8_8_;
    v60[0x10] = v204 as u64;
    v60[0x11] = v205 as u64;
    v60[0x12] = v206 as u64;
    v60[0x13] = v207 as u64;
    v60[0x14] = v208 as u64;
    v60[0x15] = v209;
    v60[0x16] = v210;
    v60[0x17] = v211;
    v60[8] = v193;
    v60[9] = v194;
    v60[10] = v195 as u64;
    v60[0xb] = v196 as u64;
    v60[0xc] = v197;
    v60[0xd] = CONCAT17(v199,v198);
    v60[0xe] = CONCAT17(v201,v200);
    v60[0xf] = CONCAT17(v203,v202);
    *v60 = v29 as u64;
    v60[1] = v188 as u64;
    v60[2] = v189 as u64;
    v60[3] = v190 as u64;
    v60[4] = v191._0_8_;
    v60[5] = v191._8_8_;
    *(&mut v60[6] as *mut [u8; 16]) = v192._0_16_;
    *(&mut v60[0x20] as *mut u32) = v99._0_4_;
    v43[3] = v69 + 1;
  }
  else {
    v89 = &mut v43[1];
    v97 = v43[0x85] as *mut i64;
    v64 = &mut v43[2];
    v59 = v89;
    if (0x5 as *mut i64) <= v97 {
      v59 = *v89 as *mut i64;
    }
    v67 = 0x428;
    v96 = &mut v43[0x85];
    if (0x5 as *mut i64) <= v97 {
      v67 = 0x10;
      v96 = v64;
    }
    if *((v43 as i64 + v67) as *mut i64) != 0 {
      v67 = *((v43 as i64 + v67) as *mut i64) * 0x108;
      v68 = v59;
      if v10[0] != 0x2 { // branch-flip
        loop {
          if (*(v68 as *mut u8) == v73 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v68[1],&mut v10[8]) & 1 != 0)) {
            /* kuna: unstructured goto to label_1053bebf8 */ panic!("kuna: unstructured goto to label_1053bebf8");
          }
          v68 = &mut v68[0x21];
          v67 -= 0x108;
          if !(v67 != 0) {
            break;
          }
        }
      }
      else {
        v62 = 0;
        v98 = CONCAT44(v98._4_4_,(v160 as u8) as u32) as *mut i64;
        v90 = CONCAT44(v90._4_4_,v153 as u32) as *mut i64;
        v88 = CONCAT17(v157,v156);
        v85 = CONCAT17(v155,v154) as *mut i64;
        v92 = v152;
        v84 = v151;
        loop {
          if (((*((v59 as i64 + v62) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v59 as i64 + v62 + 8,&mut v10[8]) != 0)) && (*((v59 as i64 + v62 + 0x78) as *mut u8) == v98 as u32)) && ((*((v59 as i64 + v62 + 0x58) as *mut *mut i64) == v92 && (*((v59 as i64 + v62 + 0x60) as *mut u8) == v90 as u32)))) {
            if v90 as u64 & 1 != 0 { // branch-flip
              if *((v59 as i64 + v62 + 0x69) as *mut i64) == v88 && *((v59 as i64 + v62 + 0x61) as *mut *mut i64) == v85 {
// label_1053bed90:
                if (*((v59 as i64 + v62 + 0x50) as *mut *mut i64) == v84 && (v68 = (v59 as i64 + v62) as *mut i64, *((v68 as i64 + 1) as *mut u8) == v51)) {
                  /* kuna: unstructured goto to label_1053bebf8 */ panic!("kuna: unstructured goto to label_1053bebf8");
                }
              }
            }
            else if (*((v59 as i64 + v62 + 0x61) as *mut i64) == CONCAT17(v155,v154) && *((v59 as i64 + v62 + 0x69) as *mut i64) == CONCAT17(v157,v156)) && *((v59 as i64 + v62 + 0x71) as *mut i32) == v158 {
              /* kuna: unstructured goto to label_1053bed90 */ panic!("kuna: unstructured goto to label_1053bed90");
            }
          }
          v62 += 0x108;
          if !(v67 - v62 != 0) {
            break;
          }
        }
      }
    }
    v68 = v89;
    v24 = v99._0_4_;
    if (5 <= v97 && (0x20 <= (*v64 as *mut i64))) {
      __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1a_NtNtB7_9allocator11RcAllocatorE15split_leaf_nodeCsd3o7nXBhynO_6thread(v43,v10,v33,v99 as u64 & 0xffffffff,v69);
    }
    else {
      v193 = v149;
      v194 = v150;
      v195 = v151;
      v196 = v152;
      v197 = CONCAT71(v154,v153);
      v199 = ((v156 as [u8; 7]) >> 0x30) as u8;
      v198 = CONCAT71(v156,v155) as [u8; 7];
      v201 = ((v159 as [u8; 3]) >> 0x10) as u8;
      v200 = CONCAT35(v159,CONCAT41(v158,v157)) as [u8; 7];
      v203 = ((v160 as u64) >> 0x38) as u8;
      v202 = v160 as [u8; 7];
      v29 = v10._0_8_ as *mut [u8; 16];
      v188 = v10._8_8_ as *mut *const ();
      v189 = v146._0_8_ as *mut *mut [u8; 16];
      v190 = v146._8_8_ as *mut *const ();
      v191._0_16_ = v11._0_16_;
      v192._8_8_ = v148;
      v192._0_8_ = v147;
      v208 = v27;
      v209 = v181;
      v210 = v182;
      v211 = v183;
      v204 = v33[0];
      v205 = v33[1];
      v206 = v179;
      v207 = v180;
      v13._0_16_ = v186._0_16_;
      v15._0_16_ = v187._0_16_;
      if 5 <= v97 { // branch-flip
        v43 = v97;
        v50 = *v64 as *mut i64;
      }
      else {
        v43 = 0x4 as *mut i64;
        v50 = v97;
      }
      v212._0_16_ = v184._0_16_;
      v213._0_16_ = v185._0_16_;
      if v50 != v43 { // branch-flip
        v64 = v96;
      }
      else {
        __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1M_Ej4_E21reserve_one_uncheckedCsd3o7nXBhynO_6thread(v89);
        v59 = *v68 as *mut i64;
        v50 = *v64 as *mut i64;
      }
      v60 = &mut v59[v50 as i64 * 0x21] as *mut u64;
      v60[4] = v191._0_8_;
      v60[5] = v191._8_8_;
      v60[6] = v192._0_8_;
      v60[7] = v192._8_8_;
      *v60 = v29 as u64;
      v60[1] = v188 as u64;
      v60[2] = v189 as u64;
      v60[3] = v190 as u64;
      v60[0xc] = v197;
      v60[0xd] = CONCAT17(v199,v198);
      v60[0xe] = CONCAT17(v201,v200);
      v60[0xf] = CONCAT17(v203,v202);
      v60[8] = v193;
      v60[9] = v194;
      v60[10] = v195 as u64;
      v60[0xb] = v196 as u64;
      v60[0x14] = v208 as u64;
      v60[0x15] = v209;
      v60[0x16] = v210;
      v60[0x17] = v211;
      v60[0x10] = v204 as u64;
      v60[0x11] = v205 as u64;
      v60[0x12] = v206 as u64;
      v60[0x13] = v207 as u64;
      *(&mut v60[0x1c] as *mut [u8; 16]) = v13._0_16_;
      v60[0x1e] = v15._0_8_;
      v60[0x1f] = v15._8_8_;
      *(&mut v60[0x18] as *mut [u8; 16]) = v212._0_16_;
      *(&mut v60[0x1a] as *mut [u8; 16]) = v213._0_16_;
      *(&mut v60[0x20] as *mut u32) = v24;
      *v64 = *v64 + 1;
    }
  }
// label_1053bf06c:
  v29 = (v29 as u64 & 0xffffffff00000000) as *mut [u8; 16];
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher32ECsd3o7nXBhynO_6thread(&mut v37,&mut v29);
  v41 = v29 as u32;
  v45 = (v29 as u64 & 0xffffffff) as *mut [u8; 16];
  v43 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationNtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutB2A_(&mut v35) as *mut i64;
  v52 = 0;
  v69 = 0;
  while *v43 == 0 {
    v5 = 1 << ((v41 >> ((v52 & 0x1f) as u64) & 0x1f) as u64);
    v4 = *(&mut v43[0x22] as *mut u32);
    v3 = v4 & v5 - 1;
    v73 = POPCOUNT((v3 >> 8) as u8);
    v74 = POPCOUNT((v3 >> 0x10) as u8);
    v75 = POPCOUNT((v3 >> 0x18) as u8);
    v7 = CONCAT41(CONCAT13(v75,CONCAT12(v74,CONCAT11(v73,POPCOUNT(v3 as u8)))) >> 8,POPCOUNT(v3 as u8) + v73 + v74 + v75);
    v53 = CONCAT35(0,v7);
    if v4 & v5 == 0 {
      *(&mut v43[0x22] as *mut u32) = v4 | v5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a0 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4e0,8) as *mut [u8; 16];
      if a0 != core::ptr::null_mut__ { // branch-flip
        v71._8_8_ = 1;
        v71._0_8_ = 1;
        *a0 = v71._0_16_;
        *(a0[1] as *mut u64) = 1;
        *(&mut a0[0x4d][8] as *mut u64) = 0;
        v10._0_8_ = v53;
        v3 = *(&mut v43[1] as *mut u32);
        v47 = (v3 as u64) as *mut [u8; 16];
        if (v7 as u32) <= v3 {
          if v3 != 0x20 {
            memmove(&mut v43[v53 + 3],&mut v43[v53 + 2],(((v3 as u64) as *mut [u8; 16]) as i64 - v53) * 8);
            v43[v53 + 2] = a0 as i64;
            *(&mut v43[1] as *mut u32) = v3 + 1;
            /* kuna: unstructured goto to label_1053bf0bc */ panic!("kuna: unstructured goto to label_1053bf0bc");
          }
          v29 = a0;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1090f93e5,0x2b,&mut v29,0x1098b6778,s_1098b6ec0);
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4e0);
        v47 = v45;
      }
      v29 = &mut v10;
      v189 = v33;
      v33[0] = v47;
// label_1053bf75c:
      v188 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v190 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10940d7f2,&mut v29,0x1098b57d8);
      v25 = SoftwareBreakpoint(1,0x1053bf780) as *mut *const ();
      return (*v25)();
    }
// label_1053bf0bc:
    v43 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationNtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutB2A_(&mut v43[v53 + 2]) as *mut i64;
    v69 += 1;
    v52 += 5;
  }
  v73 = v37 as u8;
  v51 = v178 as u8;
  if *v43 != 1 { // branch-flip
    v64 = v43[2] as *mut i64;
    v69 = v43[3];
    if v69 != 0 {
      v67 = v69 * 0x130;
      v59 = v64;
      if v37 as u8 != 0x2 { // branch-flip
        loop {
          if (*(v59 as *mut u8) == v73 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v59[1],&mut v38) & 1 != 0)) {
            /* kuna: unstructured goto to label_1053bf2b4 */ panic!("kuna: unstructured goto to label_1053bf2b4");
          }
          v59 = &mut v59[0x26];
          v67 -= 0x130;
          if !(v67 != 0) {
            break;
          }
        }
      }
      else {
        v62 = 0;
        v98 = CONCAT44(v98._4_4_,v171 as u32) as *mut i64;
        v97 = CONCAT17(v175,v174) as *mut i64;
        v96 = CONCAT17(v173,v172) as *mut i64;
        v99 = v170;
        v92 = v169;
        v90 = CONCAT44(v90._4_4_,v37._1_1_ as u32) as *mut i64;
        loop {
          if (((*((v64 as i64 + v62) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v64 as i64 + v62 + 8,&mut v38) != 0)) && (*((v64 as i64 + v62 + 0x78) as *mut u8) == v51)) && ((*((v64 as i64 + v62 + 0x58) as *mut *mut i64) == v99 && (*((v64 as i64 + v62 + 0x60) as *mut u8) == v98 as u32)))) {
            if v98 as u64 & 1 != 0 { // branch-flip
              if *((v64 as i64 + v62 + 0x69) as *mut *mut i64) == v97 && *((v64 as i64 + v62 + 0x61) as *mut *mut i64) == v96 {
// label_1053bf578:
                if *((v64 as i64 + v62 + 0x50) as *mut *mut i64) == v92 {
                  v59 = (v64 as i64 + v62) as *mut i64;
                  if *((v59 as i64 + 1) as *mut u8) == v90 as u32 {
                    /* kuna: unstructured goto to label_1053bf2b4 */ panic!("kuna: unstructured goto to label_1053bf2b4");
                  }
                }
              }
            }
            else if (*((v64 as i64 + v62 + 0x61) as *mut i64) == CONCAT17(v173,v172) && *((v64 as i64 + v62 + 0x69) as *mut i64) == CONCAT17(v175,v174)) && *((v64 as i64 + v62 + 0x71) as *mut i32) == v176 {
              /* kuna: unstructured goto to label_1053bf578 */ panic!("kuna: unstructured goto to label_1053bf578");
            }
          }
          v62 += 0x130;
          if !(v67 - v62 != 0) {
            break;
          }
        }
      }
    }
    v193 = v167;
    v194 = v168;
    v195 = v169;
    v196 = v170;
    v197 = CONCAT71(v172,v171);
    v199 = ((v174 as [u8; 7]) >> 0x30) as u8;
    v198 = CONCAT71(v174,v173) as [u8; 7];
    v201 = ((v177 as [u8; 3]) >> 0x10) as u8;
    v200 = CONCAT35(v177,CONCAT41(v176,v175)) as [u8; 7];
    v203 = ((v178 as u64) >> 0x38) as u8;
    v202 = v178 as [u8; 7];
    v29 = v37;
    v188 = v38 as *mut *const ();
    v189 = v161;
    v190 = v162;
    v191._8_8_ = v164;
    v191._0_8_ = v163;
    v192._8_8_ = v166;
    v192._0_8_ = v165;
    v204 = v34;
    v205 = v125;
    v206 = v126;
    v207 = v127;
    v208 = v128;
    v209 = v129;
    v210 = v130;
    v211 = v131;
    v212._0_16_ = v132._0_16_;
    v213._0_16_ = v133._0_16_;
    v13._8_7_ = v135;
    v13._0_8_ = v134;
    v13[0xf] = v136;
    v15[7] = v138;
    v15._0_7_ = v137;
    v15._8_7_ = v139;
    v15[0xf] = v140;
    v17._8_8_ = v142 as u64;
    v17._0_8_ = v141 as u64;
    v18._8_8_ = v144 as u64;
    v18._0_8_ = v143 as u64;
    v214 = v145;
    if v69 == v43[1] {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationEE8grow_oneB2N_(&mut v43[1]);
      v64 = v43[2] as *mut i64;
    }
    memcpy(&mut v64[v69 * 0x26],&mut v29,0x128);
    *(&mut (&mut v64[v69 * 0x26])[0x25] as *mut u32) = v41;
    v43[3] = v69 + 1;
  }
  else {
    v90 = &mut v43[1];
    v98 = v43[0x99] as *mut i64;
    v64 = &mut v43[2];
    v68 = v90;
    if (0x5 as *mut i64) <= v98 {
      v68 = *v90 as *mut i64;
    }
    v67 = 0x4c8;
    v97 = &mut v43[0x99];
    if (0x5 as *mut i64) <= v98 {
      v67 = 0x10;
      v97 = v64;
    }
    if *((v43 as i64 + v67) as *mut i64) != 0 {
      v67 = *((v43 as i64 + v67) as *mut i64) * 0x130;
      v59 = v68;
      if v37 as u8 != 0x2 { // branch-flip
        loop {
          if (*(v59 as *mut u8) == v73 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v59[1],&mut v38) & 1 != 0)) {
            /* kuna: unstructured goto to label_1053bf2b4 */ panic!("kuna: unstructured goto to label_1053bf2b4");
          }
          v59 = &mut v59[0x26];
          v67 -= 0x130;
          if !(v67 != 0) {
            break;
          }
        }
      }
      else {
        v62 = 0;
        v99 = CONCAT44(v99._4_4_,(v178 as u8) as u32) as *mut i64;
        v92 = CONCAT44(v92._4_4_,v171 as u32) as *mut i64;
        v89 = CONCAT17(v175,v174) as *mut i64;
        v88 = CONCAT17(v173,v172);
        v96 = v170;
        v85 = v169;
        v84 = CONCAT44(v84._4_4_,v37._1_1_ as u32) as *mut i64;
        loop {
          if ((*((v68 as i64 + v62) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v68 as i64 + v62 + 8,&mut v38) != 0)) && ((*((v68 as i64 + v62 + 0x78) as *mut u8) == v99 as u32 && ((*((v68 as i64 + v62 + 0x58) as *mut *mut i64) == v96 && (*((v68 as i64 + v62 + 0x60) as *mut u8) == v92 as u32)))))) {
            if v92 as u64 & 1 != 0 { // branch-flip
              if *((v68 as i64 + v62 + 0x69) as *mut *mut i64) == v89 && *((v68 as i64 + v62 + 0x61) as *mut i64) == v88 {
// label_1053bf3d8:
                if *((v68 as i64 + v62 + 0x50) as *mut *mut i64) == v85 {
                  v59 = (v68 as i64 + v62) as *mut i64;
                  if *((v59 as i64 + 1) as *mut u8) == v84 as u32 {
                    /* kuna: unstructured goto to label_1053bf2b4 */ panic!("kuna: unstructured goto to label_1053bf2b4");
                  }
                }
              }
            }
            else if (*((v68 as i64 + v62 + 0x61) as *mut i64) == CONCAT17(v173,v172) && *((v68 as i64 + v62 + 0x69) as *mut i64) == CONCAT17(v175,v174)) && *((v68 as i64 + v62 + 0x71) as *mut i32) == v176 {
              /* kuna: unstructured goto to label_1053bf3d8 */ panic!("kuna: unstructured goto to label_1053bf3d8");
            }
          }
          v62 += 0x130;
          if !(v67 - v62 != 0) {
            break;
          }
        }
      }
    }
    v59 = v90;
    if (v98 <= (0x4 as *mut i64) || ((*v64 as *mut i64) <= (0x1f as *mut i64))) {
      v193 = v167;
      v194 = v168;
      v195 = v169;
      v196 = v170;
      v197 = CONCAT71(v172,v171);
      v199 = ((v174 as [u8; 7]) >> 0x30) as u8;
      v198 = CONCAT71(v174,v173) as [u8; 7];
      v201 = ((v177 as [u8; 3]) >> 0x10) as u8;
      v200 = CONCAT35(v177,CONCAT41(v176,v175)) as [u8; 7];
      v203 = ((v178 as u64) >> 0x38) as u8;
      v202 = v178 as [u8; 7];
      v29 = v37;
      v188 = v38 as *mut *const ();
      v189 = v161;
      v190 = v162;
      v191._8_8_ = v164;
      v191._0_8_ = v163;
      v192._8_8_ = v166;
      v192._0_8_ = v165;
      v204 = v34;
      v205 = v125;
      v206 = v126;
      v207 = v127;
      v212._0_16_ = v132._0_16_;
      v213._0_16_ = v133._0_16_;
      v208 = v128;
      v209 = v129;
      v210 = v130;
      v211 = v131;
      v13._8_7_ = v135;
      v13._0_8_ = v134;
      v13[0xf] = v136;
      v15[7] = v138;
      v15._0_7_ = v137;
      v15._8_7_ = v139;
      v15[0xf] = v140;
      v17._8_8_ = v142 as u64;
      v17._0_8_ = v141 as u64;
      v18._8_8_ = v144 as u64;
      v18._0_8_ = v143 as u64;
      v214 = v145;
      if 5 <= v98 { // branch-flip
        v43 = v98;
        v50 = *v64 as *mut i64;
      }
      else {
        v43 = 0x4 as *mut i64;
        v50 = v98;
      }
      if v50 != v43 { // branch-flip
        v64 = v97;
      }
      else {
        __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationEj4_E21reserve_one_uncheckedB2J_(v90);
        v68 = *v59 as *mut i64;
        v50 = *v64 as *mut i64;
      }
      memcpy(&mut v68[v50 as i64 * 0x26],&mut v29,0x128);
      *(&mut (&mut v68[v50 as i64 * 0x26])[0x25] as *mut u32) = v41;
      *v64 = *v64 + 1;
      a0 = v91;
      /* kuna: unstructured goto to label_1053bdb78 */ panic!("kuna: unstructured goto to label_1053bdb78");
    }
    __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread10subthreads26SubthreadMergePresentationNtNtB7_9allocator11RcAllocatorE15split_leaf_nodeB27_(v43,&mut v37,&mut v34,v45,v69);
  }
  a0 = v91;
// label_1053bdb78:
  v48 = v36;
  v60 = v35;
  v53 = v94 - 1 & v94;
  v69 = v95 + -1;
  if v95 + -1 == 0 {
    if v35 == core::ptr::null_mut__ {
      return 0;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
    if v45 != core::ptr::null_mut__ {
      v72._8_8_ = 1;
      v72._0_8_ = 1;
      *v45 = v72._0_16_;
      *(v45[1] as *mut *mut u64) = v60;
      *(&mut v45[1][8] as *mut *mut u64) = v48;
      v69 = **(a0[10] as *mut *mut i64) + -1;
      **(a0[10] as *mut *mut i64) = v69;
      if v69 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsd3o7nXBhynO_6thread10subthreads24SubthreadMergeProjectionE9drop_slowBH_(&mut a0[10]);
      }
      *(a0[10] as *mut *mut [u8; 16]) = v45;
      return 1;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
    v29 = a0;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1090f93e5,0x2b,&mut v29,0x1098b6758,s_1098b6ec0);
    v29 = a0;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1090f93e5,0x2b,&mut v29,0x1098b6778,s_1098b6ec0);
  }
  /* kuna: unstructured goto to label_1053bdb94 */ panic!("kuna: unstructured goto to label_1053bdb94");
// label_1053be76c:
  a0 = v91;
  v43 = v89;
  v193 = v132._0_8_;
  v194 = v132._8_8_;
  v195 = v133._0_8_ as *mut i64;
  v196 = v133._8_8_ as *mut i64;
  v197 = v134;
  v198 = v135;
  v200 = v137;
  v199 = v136;
  v202 = v139;
  v201 = v138;
  v29 = v34;
  v188 = v125 as *mut *const ();
  v189 = v126;
  v190 = v127;
  v191._8_8_ = v129;
  v191._0_8_ = v128 as u64;
  v192._8_8_ = v131;
  v192._0_8_ = v130;
  v45 = (v90 as u64 & 0xffffffff) as *mut [u8; 16];
  if v90 as i32 != 0xff {
    /* kuna: unstructured goto to label_1053be814 */ panic!("kuna: unstructured goto to label_1053be814");
  }
  v26 = 0xff;
  if (0x3 as *mut [u8; 16]) <= v27 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33[0],(v27 as i64) << 4,1);
    v45 = 0xff as *mut [u8; 16];
  }
  /* kuna: unstructured goto to label_1053bde0c */ panic!("kuna: unstructured goto to label_1053bde0c");
// label_1053becb0:
  *(&mut v58[0xc0] as *mut u64) = v184._0_8_;
  *(&mut v58[200] as *mut u64) = v184._8_8_;
  *(&mut v58[0xd0] as *mut u64) = v185._0_8_;
  *(&mut v58[0xd8] as *mut u64) = v185._8_8_;
  *(&mut v58[0xe0] as *mut u64) = v186._0_8_;
  *(&mut v58[0xe8] as *mut u64) = v186._8_8_;
  *(&mut v58[0xf0] as *mut u64) = v187._0_8_;
  *(&mut v58[0xf8] as *mut u64) = v187._8_8_;
  *(&mut v58[0x80] as *mut *mut [u8; 16]) = v33[0];
  *(&mut v58[0x88] as *mut *mut [u8; 16]) = v33[1];
  *(&mut v58[0x90] as *mut *mut *mut [u8; 16]) = v179;
  *(&mut v58[0x98] as *mut *mut *const ()) = v180;
  v21._8_8_ = v181;
  v21._0_8_ = v27 as u64;
  v23._8_8_ = v183;
  v23._0_8_ = v182;
  *(&mut v58[0xa0] as *mut [u8; 16]) = v21._0_16_;
  *(&mut v58[0xb0] as *mut [u8; 16]) = v23._0_16_;
  /* kuna: unstructured goto to label_1053bf06c */ panic!("kuna: unstructured goto to label_1053bf06c");
// label_1053bebf8:
  v68[0x18] = v184._0_8_;
  v68[0x19] = v184._8_8_;
  v68[0x1a] = v185._0_8_;
  v68[0x1b] = v185._8_8_;
  v68[0x1c] = v186._0_8_;
  v68[0x1d] = v186._8_8_;
  v68[0x1e] = v187._0_8_;
  v68[0x1f] = v187._8_8_;
  v68[0x10] = v33[0] as i64;
  v68[0x11] = v33[1] as i64;
  v68[0x12] = v179 as i64;
  v68[0x13] = v180 as i64;
  v20._8_8_ = v181;
  v20._0_8_ = v27 as u64;
  v22._8_8_ = v183;
  v22._0_8_ = v182;
  *(&mut v68[0x14] as *mut [u8; 16]) = v20._0_16_;
  *(&mut v68[0x16] as *mut [u8; 16]) = v22._0_16_;
  /* kuna: unstructured goto to label_1053bf06c */ panic!("kuna: unstructured goto to label_1053bf06c");
// label_1053bf2b4:
  v16._8_8_ = v142 as u64;
  v16._0_8_ = v141 as u64;
  v59[0x16] = v130;
  v59[0x17] = v131;
  v59[0x18] = v132._0_8_;
  v59[0x19] = v132._8_8_;
  v14[7] = v138;
  v14._0_7_ = v137;
  v14._8_7_ = v139;
  v14[0xf] = v140;
  v59[0x1a] = v133._0_8_;
  v59[0x1b] = v133._8_8_;
  v59[0x1c] = v134;
  v59[0x1d] = CONCAT17(v136,v135);
  v12._8_8_ = v127 as u64;
  v12._0_8_ = v126 as u64;
  *(&mut v59[0x12] as *mut [u8; 16]) = v12._0_16_;
  v59[0x14] = v128 as i64;
  v59[0x15] = v129;
  v44 = v59[0x20] as *mut [u8; 16];
  *(&mut v59[0x1e] as *mut [u8; 16]) = v14._0_16_;
  *(&mut v59[0x20] as *mut [u8; 16]) = v16._0_16_;
  v59[0x22] = v143 as i64;
  v59[0x23] = v144 as i64;
  v73 = *(&mut v59[0x10] as *mut u8);
  v49 = v59[0x24] as *mut [u8; 16];
  v59[0x24] = v145 as i64;
  v59[0x10] = v34 as i64;
  v59[0x11] = v125 as i64;
  a0 = v91;
  if v73 == 0xff {
    /* kuna: unstructured goto to label_1053bdb78 */ panic!("kuna: unstructured goto to label_1053bdb78");
  }
  /* kuna: unstructured goto to label_1053bf308 */ panic!("kuna: unstructured goto to label_1053bf308");
}