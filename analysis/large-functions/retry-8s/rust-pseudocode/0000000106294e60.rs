// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x106294e60; symbol: __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22install_timeline_infos

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22install_timeline_infos(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut u64)
{
  let mut v1: *mut *mut *mut *mut *mut *mut i64; // tmp
  let mut v2: *mut u32; // tmp
  let mut v3: *mut [u8; 16]; // tmp
  let mut v4: *mut u32; // x9
  let mut v5: *mut i64; // stack - 0x410 | x10
  let mut v6: *mut u64; // stack - 0x610 | x8
  let mut v7: *mut u64; // x8
  let mut v8: *mut i64; // stack - 0x428 | x9
  let mut v9: i32; // tmp
  let mut v10: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x310 | x21
  let mut v11: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2c8 | stack - 0x340 | x11
  let mut v12: *mut *mut *mut *mut *mut *mut *mut u64; // d2 | ram 0x109948810 | stack - 0x310 | stack - 0x600 | x11 | x8 | x9
  let mut v13: [u8; 16]; // q2 | stack - 0x450 | stack - 0x470 | x8
  let mut v14: [u8; 16]; // q0 | stack - 0x260 | stack - 0x377 | stack - 0x3e1 | stack - 0x3f0
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0x297 | stack - 0x298
  let mut v16: [u8; 16]; // d1 | q1 | stack - 0x140 | stack - 0x283 | stack - 0x287 | stack - 0x288 | stack - 0x28f | stack - 0x290
  let mut v17: [u8; 16]; // q0 | stack - 0x247 | stack - 0x248 | stack - 0x249 | stack - 0x250
  let mut v18: [u8; 16]; // q2 | stack - 0x1af | stack - 0xe1 | stack - 0xf0
  let mut v19: *mut i64; // q2 | ram 0x109948818 | stack - 0x5f8
  let mut v20: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x310 | x21
  let mut v21: [u8; 7]; // stack - 0x237 | stack - 0x5b8
  let mut v22: u8; // stack - 0x5b1
  let mut v23: u32; // stack - 0x27f
  let mut v24: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2a0 | stack - 0x4e0 | x10
  let mut v25: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x108 | stack - 0x120 | stack - 0x260 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x2f0 | stack - 0x308 | stack - 0x380 | stack - 0x5e0 | stack - 0x618 | stack - 0xa0 | x10 | x11 | x19 | x25 | x8 | x9
  let mut v26: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | ram 0x109948800 | stack - 0x5e0 | stack - 0x5f0 | x10 | x27 | x28 | x8
  let mut v27: u32; // stack - 0x100 | w9
  let mut v28: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x109948800 | stack - 0x380 | stack - 0x5c0 | stack - 0x5f0 | x12 | x19 | x25 | x9
  let mut v29: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x310 | stack - 0x550 | x21 | x9
  let mut v30: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x2c8 | stack - 0x508 | x11 | x8
  let mut v31: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x340 | stack - 0x580 | x11 | x8
  let mut v32: [u8; 24]; // stack - 0x4b8
  let mut v33: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x589 | stack - 0xb8 | stack - 0xc0 | stack - 0xe9 | x0 | x22 | x24
  let mut v34: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x109948800 | stack - 0x1c8 | stack - 0x2e8 | stack - 0x380 | stack - 0x5c0 | stack - 0x5f0 | x19 | x20 | x22 | x9
  let mut v35: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x380 | stack - 0x4a0 | x9
  let mut v36: [u8; 16]; // q1 | ram 0x109948808 | stack - 0x378 | stack - 0x460 | stack - 0x478 | stack - 0x480 | stack - 0x5e8 | x10 | x11 | x9
  let mut v37: [u8; 16]; // q1 | stack - 0x460 | stack - 0x480
  let mut v38: *mut i64; // stack - 0x440 | x8
  let mut v39: [u8; 15]; // stack - 0x3f0
  let mut v40: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2a8 | stack - 0x2c0 | stack - 0x320 | stack - 0x338 | stack - 0x569 | stack - 0xa0 | stack - 0xc9 | x10 | x19 | x28 | x8 | x9
  let mut v41: *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x581 | stack - 0xa8 | stack - 0xb8 | stack - 0xc0 | stack - 0xe1 | x22 | x26
  let mut v42: u64; // stack - 0x3a0 | x9
  let mut v43: *mut (); // d1 | stack - 0x128 | w10 | x0 | x24
  let mut v44: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x108 | stack - 0x120 | stack - 0x2f0 | stack - 0x308 | x10 | x19 | x8 | x9
  let mut v45: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x108 | stack - 0x120 | stack - 0x2f0 | stack - 0x308 | x10 | x19 | x8
  let mut v46: u32; // stack - 0x27c | stack - 0x27f | stack - 0x95 | stack - 0x98 | w8
  let mut v47: *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x348 | stack - 0x588
  let mut v48: u8; // stack - 0x270 | w8
  let mut v49: i64; // stack - 0x3d8 | x8
  let mut v50: *mut i64; // stack - 0x408 | stack - 0x5c8 | stack - 0x650 | x19 | x8
  let mut v51: *mut i64; // stack - 0x428 | stack - 0x440 | x10 | x8 | x9
  let mut v52: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x360 | stack - 0x5a0 | x8
  let mut v53: [u8; 17]; // stack - 0x71
  let mut v54: *mut (); // stack - 0x128 | x0 | x24
  let mut v55: u64; // d0 | stack - 0x251 | x0 | x10 | x23
  let mut v56: *mut u64; // stack - 0x3d0 | stack - 0x400 | stack - 0x648 | x0 | x26 | x8 | x9
  let mut v57: *mut i64; // stack - 0x240 | stack - 0x3f8 | stack - 0x408 | stack - 0x410 | stack - 0x430 | stack - 0x5c8 | stack - 0x650 | x0 | x11 | x19 | x21 | x8
  let mut v58: u64; // q1 | ram 0x109948808 | stack - 0x378 | stack - 0x5e8 | x1
  let mut v59: *mut i64; // x1
  let mut v60: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x330 | stack - 0x570 | x2
  let mut v61: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x1f8 | stack - 0x260 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x2f0 | stack - 0x318 | stack - 0x340 | stack - 0x580 | stack - 0x628 | stack - 0x640 | stack - 0xa0 | stack - 0xc9 | x10 | x11 | x19 | x20 | x25 | x28 | x8 | x9
  let mut v62: i64; // d0 | stack - 0x248 | stack - 0x3c8 | stack - 0x418 | stack - 0x478 | stack - 0x610 | x10 | x19 | x8 | x9
  let mut v63: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2e8 | stack - 0x338 | stack - 0x578 | stack - 0x5c0 | stack - 0x5f0 | x10 | x11 | x12 | x20 | x22
  let mut v64: u64; // d0 | x11 | x12 | x13 | x14 | x16
  let mut v65: u64; // stack - 0x258 | stack - 0x368 | stack - 0x420 | stack - 0x438 | x11 | x12 | x22 | x25 | x8 | x9
  let mut v66: i64; // q0 | stack - 0x608 | x12 | x21 | x9
  let mut v67: u8; // b0 | d0 | h0 | s0 | stack - 0x1c0 | stack - 0x258 | stack - 0x2e0 | stack - 0x378 | w12 | w13 | w24 | w25 | w26 | w28 | w8
  let mut v68: u8; // b0 | d0 | h0 | s0 | stack - 0x258 | stack - 0x378 | w13 | w21 | w9
  let mut v69: u64; // d0 | x15 | x16
  let mut v70: u64; // d0 | x14 | x15 | x17
  let mut v71: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2a8 | stack - 0x2c0 | stack - 0x2f0 | stack - 0x308 | stack - 0x320 | stack - 0x338 | stack - 0x380 | x12 | x13 | x19 | x20 | x25
  let mut v72: u64; // d0 | x10 | x13 | x15 | x22 | x23 | x28
  let mut v73: *mut [u8; 16]; // x24
  let mut v74: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | ram 0x109948800 | stack - 0x108 | stack - 0x120 | stack - 0x260 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x2f0 | stack - 0x308 | stack - 0x320 | stack - 0x338 | stack - 0x380 | stack - 0x5f0 | stack - 0x618 | stack - 0x640 | stack - 0xa0 | x10 | x11 | x19 | x25 | x28 | x8 | x9
  let mut v75: *mut *mut *mut *mut *mut *mut i64; // stack - 0xa8 | x22 | x26
  let mut v76: *mut i64; // stack - 0x3f8 | stack - 0x410 | stack - 0x428 | stack - 0x430 | stack - 0x440 | stack - 0x5c8 | x1 | x10 | x21 | x24 | x26 | x8 | x9
  let mut v77: *mut u64; // stack - 0x400 | stack - 0x648 | x0 | x26 | x8 | x9
  let mut v78: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5e0 | x27 | x28
  let mut v79: *mut u8; // x23 | x28
  let mut v80: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x370 | stack - 0x5b0
  let mut v81: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x360 | stack - 0x5a0
  let mut v82: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x350 | stack - 0x590
  let mut v83: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0xa8 | stack - 0xb8 | stack - 0xc0 | x0 | x22 | x24 | x26
  let mut v84: i64; // d0 | x1 | x11 | x15 | x16
  let mut v85: i64; // d0
  let mut v86: u8; // h0 | stack - 0x160 | stack - 0x280 | w13 | w20
  let mut v87: u8; // s0
  let mut v88: u8; // s0
  let mut v89: u8; // d0
  let mut v90: u8; // d0
  let mut v91: u8; // d0
  let mut v92: u8; // d0
  let mut v93: *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x328 | stack - 0x568
  let mut v94: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x378 | stack - 0x5b8
  let mut v95: *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x368 | stack - 0x5a8
  let mut v96: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x358 | stack - 0x598
  let mut v97: *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x348 | stack - 0x588
  let mut v98: [u8; 16]; // d1 | q1 | stack - 0x250
  let mut v99: [u8; 16]; // d1 | q1
  let mut v100: *mut i64; // stack - 0x408 | stack - 0x5c8 | stack - 0x650 | x19 | x8
  let mut v101: *mut u64; // stack - 0x400 | stack - 0x648 | x0 | x26 | x8 | x9
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x628 | x0 | x11 | x8
  let mut v103: u64; // stack - 0x620 | x2
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x260 | stack - 0x618 | x1 | x11 | x8 | x9
  let mut v105: *mut *mut *mut *mut *mut *mut *mut u64; // d2 | ram 0x109948810 | stack - 0x600 | x11 | x8
  let mut v106: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | ram 0x109948800 | stack - 0x1c8 | stack - 0x2e8 | stack - 0x5f0 | x20 | x9
  let mut v107: i64; // q1 | ram 0x109948808 | stack - 0x378 | stack - 0x5d8 | stack - 0x5e8 | x9
  let mut v108: *mut *mut *mut *mut *mut *mut *mut u64; // d2 | ram 0x109948810 | stack - 0x5d0 | stack - 0x600
  let mut v109: *mut i64; // q2 | ram 0x109948818 | stack - 0x408 | stack - 0x5c8 | stack - 0x5f8 | x1 | x19 | x26 | x8
  let mut v110: [u8; 7]; // stack - 0x36f | stack - 0x5b8
  let mut v111: u8; // stack - 0x368 | stack - 0x5b1
  let mut v112: [u8; 7]; // stack - 0x5b0
  let mut v113: u8; // stack - 0x5a9
  let mut v114: [u8; 7]; // stack - 0x5a8
  let mut v115: u8; // stack - 0x5a1
  let mut v116: [u8; 7]; // stack - 0x5a0
  let mut v117: u8; // stack - 0x599
  let mut v118: [u8; 7]; // stack - 0x598
  let mut v119: u8; // stack - 0x591
  let mut v120: [u8; 7]; // stack - 0x590
  let mut v121: u8; // stack - 0x589
  let mut v122: [u8; 7]; // stack - 0x588
  let mut v123: u8; // stack - 0x581
  let mut v124: [u8; 7]; // stack - 0x580
  let mut v125: u8; // stack - 0x579
  let mut v126: [u8; 7]; // stack - 0x578
  let mut v127: u8; // stack - 0x571
  let mut v128: [u8; 7]; // stack - 0x570
  let mut v129: u8; // stack - 0x569
  let mut v130: [u8; 7]; // stack - 0x568
  let mut v131: u8; // stack - 0x561
  let mut v132: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x320 | stack - 0x560
  let mut v133: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x318 | stack - 0x558
  let mut v134: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x310 | stack - 0x550
  let mut v135: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x308 | stack - 0x548
  let mut v136: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x300 | stack - 0x540
  let mut v137: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2f8 | stack - 0x538
  let mut v138: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x2f0 | stack - 0x530
  let mut v139: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x2e8 | stack - 0x528
  let mut v140: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2e0 | stack - 0x520
  let mut v141: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2d8 | stack - 0x518
  let mut v142: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x2d0 | stack - 0x510
  let mut v143: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x2c8 | stack - 0x508
  let mut v144: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2c0 | stack - 0x500
  let mut v145: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2b8 | stack - 0x4f8
  let mut v146: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x2b0 | stack - 0x4f0
  let mut v147: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x2a8 | stack - 0x4e8
  let mut v148: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2a0 | stack - 0x4e0
  let mut v149: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x298 | stack - 0x4d8
  let mut v150: u64; // d0 | d1 | stack - 0x290 | stack - 0x4d0
  let mut v151: *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x288 | stack - 0x4c8
  let mut v152: i64; // q0 | stack - 0x498 | x9
  let mut v153: u64; // d1 | stack - 0x490
  let mut v154: u64; // q1 | stack - 0x488
  let mut v155: [u8; 16]; // q2 | stack - 0x450 | stack - 0x470
  let mut v156: u64; // stack - 0x438 | x22
  let mut v157: *mut i64; // stack - 0x430 | x21
  let mut v158: u64; // stack - 0x420 | stack - 0x438 | x11 | x22
  let mut v159: i64; // stack - 0x418 | x10 | x8 | x9
  let mut v160: *mut i64; // stack - 0x3f8 | stack - 0x410 | stack - 0x430 | x10 | x21 | x8
  let mut v161: *mut u64; // stack - 0x400 | stack - 0x648 | x0 | x26 | x8 | x9
  let mut v162: *mut i64; // stack - 0x3f8 | x21 | x8
  let mut v163: u8; // stack - 0x3e1
  let mut v164: [u8; 7]; // stack - 0x3e0
  let mut v165: *mut u64; // stack - 0x3d0 | x0 | x8
  let mut v166: i64; // stack - 0x3c8 | x19 | x8
  let mut v167: u64; // d0 | stack - 0x3c0
  let mut v168: [u8; 7]; // stack - 0x3b8
  let mut v169: u8; // stack - 0x388 | stack - 0x3b1
  let mut v170: [u8; 7]; // stack - 0x387 | stack - 0x3b0
  let mut v171: u8; // stack - 0x398 | w8
  let mut v172: [u8; 15]; // stack - 0x397
  let mut v173: u8; // stack - 0x388 | stack - 0x3b1
  let mut v174: [u8; 7]; // stack - 0x387 | stack - 0x3b0
  let mut v175: u8; // stack - 0x258 | stack - 0x378 | w10 | w21 | w26 | w8
  let mut v176: [u8; 7]; // stack - 0x377
  let mut v177: u8; // stack - 0x370
  let mut v178: [u8; 7]; // stack - 0x36f | stack - 0x5b8
  let mut v179: u8; // stack - 0x251 | stack - 0x368 | stack - 0x5b1
  let mut v180: i32; // stack - 0x367 | w14
  let mut v181: [u8; 3]; // stack - 0x363
  let mut v182: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x358 | stack - 0x598
  let mut v183: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x350 | stack - 0x590 | x9
  let mut v184: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x338 | stack - 0x578 | x10 | x13
  let mut v185: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x330 | stack - 0x570
  let mut v186: *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x328 | stack - 0x568
  let mut v187: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x320 | stack - 0x560 | x12 | x8 | x9
  let mut v188: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x318 | stack - 0x558 | x12 | x8
  let mut v189: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x308 | stack - 0x548 | x10 | x12
  let mut v190: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x300 | stack - 0x540
  let mut v191: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2f8 | stack - 0x538
  let mut v192: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x2f0 | stack - 0x530 | x25 | x8
  let mut v193: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x2e8 | stack - 0x528 | stack - 0x5f0 | x11 | x20
  let mut v194: u8; // stack - 0x1c0 | stack - 0x2e0 | w25 | w28 | w8
  let mut v195: [u8; 7]; // stack - 0x2df
  let mut v196: u8; // stack - 0x2d8
  let mut v197: [u8; 7]; // stack - 0x2d7 | stack - 0xf8
  let mut v198: u8; // stack - 0x2d0 | stack - 0xf1
  let mut v199: i32; // stack - 0x2cf | w14
  let mut v200: [u8; 3]; // stack - 0x2cb
  let mut v201: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2c0 | stack - 0x500 | x10 | x13
  let mut v202: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2b8 | stack - 0x4f8
  let mut v203: *mut *mut *mut *mut *mut i64; // d0 | d1 | stack - 0x2b0 | stack - 0x4f0
  let mut v204: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | q1 | stack - 0x2a8 | stack - 0x4e8 | x12 | x8 | x9
  let mut v205: u8; // stack - 0x298 | w10
  let mut v206: [u8; 7]; // stack - 0x297
  let mut v207: u8; // stack - 0x290
  let mut v208: [u8; 7]; // stack - 0x28f
  let mut v209: u8; // stack - 0x288
  let mut v210: i32; // stack - 0x287 | w14
  let mut v211: [u8; 3]; // stack - 0x283
  let mut v212: u8; // stack - 0x160 | stack - 0x280 | w10 | w20 | w8
  let mut v213: [u8; 3]; // stack - 0x27b | stack - 0x94
  let mut v214: u8; // stack - 0x26f | w8
  let mut v215: u64; // stack - 0x268 | x8
  let mut v216: u32; // stack - 0x100 | stack - 0x128 | stack - 0x258 | w24 | w9
  let mut v217: u8; // stack - 0x254 | stack - 0xfd
  let mut v218: u16; // stack - 0x253
  let mut v219: u8; // stack - 0x251
  let mut v220: [u8; 7]; // stack - 0x250
  let mut v221: u8; // stack - 0x249
  let mut v222: u8; // stack - 0x248 | stack - 0x5b1
  let mut v223: [u8; 7]; // stack - 0x247 | stack - 0x5b0
  let mut v224: *mut i64; // stack - 0x240 | stack - 0x5c8 | x1 | x21 | x8
  let mut v225: u8; // stack - 0x238 | stack - 0x5a1
  let mut v226: [u8; 7]; // stack - 0x237 | stack - 0x5a0
  let mut v227: u8; // stack - 0x230 | stack - 0x599
  let mut v228: u64; // q0 | stack - 0x22f
  let mut v229: u64; // d1 | stack - 0x227
  let mut v230: u64; // q1 | stack - 0x21f
  let mut v231: u64; // d0 | stack - 0x217
  let mut v232: [u8; 7]; // stack - 0x20f | stack - 0x578
  let mut v233: u8; // stack - 0x208 | stack - 0x571
  let mut v234: [u8; 7]; // stack - 0x207 | stack - 0x570
  let mut v235: u64; // q0 | stack - 0x200
  let mut v236: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1f8 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x318 | stack - 0xa0 | stack - 0xc9 | x10 | x19 | x8 | x9
  let mut v237: *mut (); // d1 | stack - 0x128 | stack - 0x1f0 | x0 | x24
  let mut v238: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x108 | stack - 0x120 | stack - 0x1e8 | stack - 0x2f0 | stack - 0x308 | x10 | x19 | x8
  let mut v239: u64; // d2 | stack - 0x118 | stack - 0x1e0
  let mut v240: u64; // q2 | stack - 0x110 | stack - 0x1d8
  let mut v241: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x108 | stack - 0x120 | stack - 0x1d0 | stack - 0x2f0 | stack - 0x308 | x10 | x19 | x8 | x9
  let mut v242: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | ram 0x109948800 | stack - 0x1c8 | stack - 0x2e8 | stack - 0x5f0 | x20 | x9
  let mut v243: u8; // stack - 0x1c0 | stack - 0x2e0 | w25
  let mut v244: u64; // d1 | stack - 0x1bf
  let mut v245: u64; // q1 | stack - 0x1b7
  let mut v246: u64; // d1 | stack - 0x19f
  let mut v247: [u8; 7]; // stack - 0x197 | stack - 0xd8
  let mut v248: u8; // stack - 0x190 | stack - 0xd1
  let mut v249: [u8; 7]; // stack - 0x18f | stack - 0xd0
  let mut v250: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x188 | stack - 0x2a8 | stack - 0x2c0 | stack - 0xa0 | stack - 0xc9 | x10 | x19 | x8 | x9
  let mut v251: u64; // d0 | stack - 0x150 | stack - 0x180
  let mut v252: u64; // q0 | stack - 0x148 | stack - 0x178
  let mut v253: u64; // d1 | stack - 0x140 | stack - 0x170
  let mut v254: u64; // q1 | stack - 0x138 | stack - 0x168
  let mut v255: u8; // stack - 0x160 | stack - 0x280 | w20 | w8
  let mut v256: u64; // d2 | stack - 0x118
  let mut v257: u64; // q2 | stack - 0x110
  let mut v258: u32; // stack - 0xfc
  let mut v259: [u8; 7]; // stack - 0x2d7 | stack - 0xf8
  let mut v260: u8; // stack - 0x2d0 | stack - 0xf1
  let mut v261: [u8; 7]; // stack - 0xf0
  let mut v262: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0xc0 | stack - 0xe9 | x0 | x24
  let mut v263: u8; // stack - 0xe1
  let mut v264: [u8; 7]; // stack - 0xe0
  let mut v265: u8; // stack - 0xd9
  let mut v266: [u8; 7]; // stack - 0xd8
  let mut v267: u8; // stack - 0xd1
  let mut v268: [u8; 7]; // stack - 0xd0
  let mut v269: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x2a8 | stack - 0x2c0 | stack - 0xa0 | stack - 0xc9 | x10 | x19 | x8 | x9
  let mut v270: u64; // d1 | stack - 0x579 | stack - 0xb0 | x8
  let mut v271: *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x571 | stack - 0xa8 | x22 | x26
  let mut v272: u32; // stack - 0x94
  let mut v273: u64; // q0 | stack - 0x5a1 | stack - 0x90
  let mut v274: u64; // d1 | stack - 0x599 | stack - 0x88
  let mut v275: u64; // q1 | stack - 0x591 | stack - 0x80
  
  v19 = dat_109948818;
  v12 = dat_109948810;
  v58 = dat_109948808;
  v74 = dat_109948800;
  v100 = core::ptr::null_mut__;
  v26 = dat_109948800;
  v107 = dat_109948808;
  v108 = dat_109948810;
  v109 = dat_109948818;
  v270 = *a2;
  v83 = a2[1] as *mut *mut *mut *mut *mut *mut i64;
  v75 = &mut v83[a2[2] * 0x21];
  v105 = dat_109948810;
  v106 = dat_109948800;
  v33 = v83;
  v41 = v83;
  v271 = v75;
  if a2[2] != 0 {
    v78 = &mut v23 as *mut *mut *mut *mut *mut *mut *mut i64;
    v104 = &mut v24;
    loop {
      v144 = v83[0x18] as *mut *mut *mut *mut *mut *mut *mut i64;
      v145 = v83[0x19];
      v146 = v83[0x1a];
      v147 = v83[0x1b] as *mut *mut *mut *mut *mut *mut *mut i64;
      v148 = v83[0x1c] as *mut *mut *mut *mut *mut *mut i64;
      v149 = v83[0x1d];
      v3 = &mut v83[0x1e] as *mut [u8; 16];
      v150 = *(*v3 as *mut u64);
      v151 = v83[0x1f];
      v136 = v83[0x10];
      v137 = v83[0x11];
      v138 = v83[0x12] as *mut *mut *mut *mut *mut *mut *mut i64;
      v139 = v83[0x13] as *mut *mut *mut *mut *mut *mut *mut i64;
      v140 = v83[0x14];
      v141 = v83[0x15];
      v142 = v83[0x16];
      v143 = v83[0x17] as *mut *mut *mut *mut *mut *mut *mut i64;
      v61 = v83[8] as *mut *mut *mut *mut *mut *mut *mut i64;
      v63 = v83[9] as *mut *mut *mut *mut *mut *mut *mut i64;
      v125 = ((v61 as u64) >> 0x38) as u8;
      v124 = SUB87(v61,0);
      v127 = ((v63 as u64) >> 0x38) as u8;
      v126 = SUB87(v63,0);
      v60 = v83[10];
      v93 = v83[0xb];
      v129 = ((v60 as u64) >> 0x38) as u8;
      v128 = SUB87(v60,0);
      v131 = ((v93 as u64) >> 0x38) as u8;
      v130 = SUB87(v93,0);
      v132 = v83[0xc] as *mut *mut *mut *mut *mut *mut *mut i64;
      v133 = v83[0xd] as *mut *mut *mut *mut *mut *mut *mut i64;
      v134 = v83[0xe] as *mut *mut *mut *mut *mut *mut *mut u64;
      v135 = v83[0xf] as *mut *mut *mut *mut *mut *mut *mut i64;
      v34 = *v83 as *mut *mut *mut *mut *mut *mut *mut i64;
      v94 = v83[1];
      v111 = ((v94 as u64) >> 0x38) as u8;
      v110 = SUB87(v94,0);
      v80 = v83[2];
      v95 = v83[3];
      v113 = ((v80 as u64) >> 0x38) as u8;
      v112 = SUB87(v80,0);
      v115 = ((v95 as u64) >> 0x38) as u8;
      v114 = SUB87(v95,0);
      v81 = v83[4];
      v96 = v83[5];
      v117 = ((v81 as u64) >> 0x38) as u8;
      v116 = SUB87(v81,0);
      v119 = ((v96 as u64) >> 0x38) as u8;
      v118 = SUB87(v96,0);
      v82 = v83[6];
      v97 = v83[7];
      v1 = &mut v83[0x20];
      v4 = (v83 as i64 + 0x101) as *mut u32;
      v2 = (v83 as i64 + 0x104) as *mut u32;
      v83 = &mut v83[0x21];
      v121 = ((v82 as u64) >> 0x38) as u8;
      v120 = SUB87(v82,0);
      v123 = ((v97 as u64) >> 0x38) as u8;
      v122 = SUB87(v97,0);
      v272._0_3_ = ((*v2 as u32) >> 8) as [u8; 3];
      v46._0_3_ = *v4 as [u8; 3];
      v46._3_1_ = *v2 as u8;
      if *(v1 as *mut u8) == 0x2 {
        /* kuna: unstructured goto to label_10629570c */ panic!("kuna: unstructured goto to label_10629570c");
      }
      v206 = ((v149 as u64) >> 8) as [u8; 7];
      v205 = v149 as u8;
      v208 = (v150 >> 8) as [u8; 7];
      v207 = v150 as u8;
      v211 = ((v151 as u64) >> 0x28) as [u8; 3];
      v210 = ((v151 as u64) >> 8) as i32;
      v209 = SUB81(v151,0);
      v195 = ((v140 as u64) >> 8) as [u8; 7];
      v194 = v140 as u8;
      v197 = ((v141 as u64) >> 8) as [u8; 7];
      v196 = SUB81(v141,0);
      v200 = ((v142 as u64) >> 0x28) as [u8; 3];
      v199 = ((v142 as u64) >> 8) as i32;
      v198 = SUB81(v142,0);
      v176 = SUB87((v94 as u64) >> 8,0);
      v175 = v94 as u8;
      v178 = ((v80 as u64) >> 8) as [u8; 7];
      v177 = SUB81(v80,0);
      v181 = ((v95 as u64) >> 0x28) as [u8; 3];
      v180 = ((v95 as u64) >> 8) as i32;
      v179 = SUB81(v95,0);
      v213 = v272 as [u8; 3];
      v23 = CONCAT13(v46._3_1_,v46 as [u8; 3]);
      v260 = ((v149 as u64) >> 0x38) as u8;
      v259 = SUB87(v149,0);
      v258 = ((v148 as u64) >> 0x20) as u32;
      v27 = SUB84(v148,0);
      v263 = ((v151 as u64) >> 0x38) as u8;
      v262 = SUB168(*v3,7);
      v261 = v150 as [u8; 7];
      v28 = v34;
      v52 = v81;
      v182 = v96;
      v183 = v82;
      v47 = v97;
      v31 = v61;
      v184 = v63;
      v185 = v60;
      v186 = v93;
      v187 = v132;
      v188 = v133;
      v29 = v134;
      v189 = v135;
      v190 = v136;
      v191 = v137;
      v192 = v138;
      v193 = v139;
      v30 = v143;
      v201 = v144;
      v202 = v145;
      v203 = v146;
      v204 = v147;
      v24 = v148;
      v212 = *(v1 as *mut u8);
      __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB13_7history19HistoryTimelineInfoINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(&mut v25,&mut v26,&mut v27);
      v21 = v226;
      v67 = v216 as u8;
      v73 = ((v216 as u8) as u64) as *mut [u8; 16];
      if v216 as u8 != 2 { // branch-flip
        v57 = v224;
        v61 = v25;
        v43._0_7_ = CONCAT43(CONCAT13(v219,CONCAT21(v218,v217)),v216._1_3_);
        v62 = CONCAT17(v221,v220);
        v66 = CONCAT71(v223,v222);
        v72 = CONCAT71(v226,v225);
        memcpy(&mut v25,&mut v28,0x108);
        v76 = *v57 as *mut i64;
        v65 = v57[1];
        v72 = v65 & v72;
        v84 = *((v76 as i64 + v72) as *mut i64);
        v64 = CONCAT17(-(v84 < 0),CONCAT16(-((((v84 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v84 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v84 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v84 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v84 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v84 as u64) >> 8) as u8) < b'\0'),-((v84 as u8) < b'\0'))))))));
        if v64 == 0 {
          v84 = 8;
          loop {
            v72 = v72 + v84 & v65;
            v85 = *((v76 as i64 + v72) as *mut i64);
            v64 = CONCAT17(-(v85 < 0),CONCAT16(-((((v85 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v85 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v85 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v85 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v85 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v85 as u64) >> 8) as u8) < b'\0'),-((v85 as u8) < b'\0'))))))));
            v84 += 8;
            if !(v64 == 0) {
              break;
            }
          }
        }
        v64 = (v64 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v64 & 0x5555555555555555) << 1;
        v64 = (v64 & 0xcccccccccccccccc) >> 2 | (v64 & 0x3333333333333333) << 2;
        v64 = (v64 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v64 & 0xf0f0f0f0f0f0f0f) << 4;
        v64 = (v64 & 0xff00ff00ff00ff00) >> 8 | (v64 & 0xff00ff00ff00ff) << 8;
        v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
        v64 = v72 + ((LZCOUNT(v64 >> 0x20 | v64 << 0x20) as u64) >> 3) & v65;
        v72 = *((v76 as i64 + v64) as *mut u8) as u64;
        if b'\0' <= *((v76 as i64 + v64) as *mut u8) {
          v84 = *v76;
          v72 = CONCAT17(-(v84 < 0),CONCAT16(-((((v84 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v84 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v84 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v84 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v84 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v84 as u64) >> 8) as u8) < b'\0'),-((v84 as u8) < b'\0'))))))));
          v72 = (v72 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v72 & 0x5555555555555555) << 1;
          v72 = (v72 & 0xcccccccccccccccc) >> 2 | (v72 & 0x3333333333333333) << 2;
          v72 = (v72 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v72 & 0xf0f0f0f0f0f0f0f) << 4;
          v72 = (v72 & 0xff00ff00ff00ff00) >> 8 | (v72 & 0xff00ff00ff00ff) << 8;
          v72 = (v72 & 0xffff0000ffff0000) >> 0x10 | (v72 & 0xffff0000ffff) << 0x10;
          v64 = (LZCOUNT(v72 >> 0x20 | v72 << 0x20) as u64) >> 3;
          v72 = *((v76 as i64 + v64) as *mut u8) as u64;
        }
        v68 = ((v21 as [u8; 7]) >> 0x30) as u8;
        *((v76 as i64 + v64) as *mut u8) = v68 >> 1;
        *((v76 as i64 + (v64 - 8 & v65) + 8) as *mut u8) = v68 >> 1;
        v76[v64 * -0x25 + -0x25] = v61 as i64;
        *(&mut v76[v64 * -0x25 + -0x24] as *mut u8) = v67;
        *((v76 as i64 + v64 * -0x128 + -0x11f) as *mut u32) = v43 as u32;
        *((v76 as i64 + v64 * -0x128 + -0x11c) as *mut u32) = v43._3_4_;
        v76[v64 * -0x25 + -0x23] = v62;
        v76[v64 * -0x25 + -0x22] = v66;
        memcpy(&mut v76[v64 * -0x25 + -0x21],&mut v25,0x108);
        v57[2] = v57[2] - (v72 & 1);
        v57[3] = v57[3] + 1;
      }
      else {
        v67 = v194;
        v61 = v192;
        v20 = v29;
        v62 = CONCAT17(v221,v220);
        if ((*((v62 + -8) as *mut u8) != v212 || (*((v62 + -0x28) as *mut *mut *mut *mut *mut *mut *mut i64) != v24)) || (*((v62 + -0x20) as *mut u8) != v205)) {
// label_106295614:
          v219 = 0;
          v218 = 0;
          v217 = 1;
          v216 = 0x62b66e8;
          v25 = v104;
          v41 = v83;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v32,0x10943caf1,&mut v25);
          v55 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v32);
          *(*a0 as *mut u64) = 0xffffffffffffffff;
          *((*a0 as i64 + 8) as *mut u64) = v55;
          if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v192 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(v192 as i64) << 5,8);
          }
          if (v194 != 2 && ((0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v204)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v204 as i64) << 5,8);
          }
          if v175 != 2 {
            if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v187 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,(v187 as i64) << 5,8);
            }
            (*(v52[4] as *mut *const ()))(v47,v182,v183);
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v33);
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBT_7history19HistoryTimelineInfoEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&mut v26); // return-dupe
          return;
        }
        if *((v62 + -0x20) as *mut u8) != b'\0' { // branch-flip
          if *((v62 + -0x17) as *mut i64) != CONCAT17(v209,v208) || *((v62 + -0x1f) as *mut i64) != CONCAT17(v207,v206) {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
        }
        else if (*((v62 + -0x1f) as *mut i64) != CONCAT17(v207,v206) || *((v62 + -0x17) as *mut i64) != CONCAT17(v209,v208)) || *((v62 + -0xf) as *mut i32) != v210 {
          /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
        }
        v63 = *((v62 + -0x90) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
        v76 = *((v62 + -0x98) as *mut i64) as *mut i64;
        if *((v62 + -0x78) as *mut *mut *mut *mut *mut *mut *mut *mut i64) <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
          v63 = *((v62 + -0x78) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          v76 = (v62 + -0x98) as *mut i64;
        }
        v71 = v189;
        v10 = v29;
        if v192 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
          v71 = v192;
          v10 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut u64;
        }
        if v63 != v71 {
          /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
        }
        if v63 != core::ptr::null_mut__ {
          v66 = 0;
          loop {
            if (*((v76 as i64 + v66) as *mut i64) != *((v10 as i64 + v66) as *mut i64) || (v86 = *((v76 as i64 + v66 + 8) as *mut u8), v86 != *((v10 as i64 + v66 + 8) as *mut u8))) {
              /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
            }
            if v86 != b'\0' { // branch-flip
              if *((v76 as i64 + v66 + 0x11) as *mut i64) != *((v10 as i64 + v66 + 0x11) as *mut i64) || *((v76 as i64 + v66 + 9) as *mut i64) != *((v10 as i64 + v66 + 9) as *mut i64) {
                /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
              }
            }
            else if (*((v76 as i64 + v66 + 9) as *mut i64) != *((v10 as i64 + v66 + 9) as *mut i64) || *((v76 as i64 + v66 + 0x11) as *mut i64) != *((v10 as i64 + v66 + 0x11) as *mut i64)) || *((v76 as i64 + v66 + 0x19) as *mut i32) != *((v10 as i64 + v66 + 0x19) as *mut i32) {
              /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
            }
            v66 += 0x20;
            v63 = (v63 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut i64;
            if !(v63 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        v68 = *((v62 + -0x68) as *mut u8);
        if v68 != 2 { // branch-flip
          if ((v194 == 2 || (*((v62 + -0x70) as *mut *mut *mut *mut *mut *mut *mut *mut i64) != v193)) || (v68 != v194)) {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
          if v68 & 1 != 0 { // branch-flip
            if *((v62 + -0x5f) as *mut i64) != CONCAT17(v198,v197) || *((v62 + -0x67) as *mut i64) != CONCAT17(v196,v195) {
              /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
            }
          }
          else if (*((v62 + -0x67) as *mut i64) != CONCAT17(v196,v195) || *((v62 + -0x5f) as *mut i64) != CONCAT17(v198,v197)) || *((v62 + -0x57) as *mut i32) != v199 {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
          v63 = *((v62 + -0x48) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          v76 = *((v62 + -0x50) as *mut i64) as *mut i64;
          if *((v62 + -0x30) as *mut *mut *mut *mut *mut *mut *mut *mut i64) <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v63 = *((v62 + -0x30) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v76 = (v62 + -0x50) as *mut i64;
          }
          v71 = v201;
          v11 = v30;
          if v204 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v71 = v204;
            v11 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          if v63 != v71 {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
          if v63 != core::ptr::null_mut__ {
            v66 = 0;
            loop {
              if (*((v76 as i64 + v66) as *mut i64) != *((v11 as i64 + v66) as *mut i64) || (v86 = *((v76 as i64 + v66 + 8) as *mut u8), v86 != *((v11 as i64 + v66 + 8) as *mut u8))) {
                /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
              }
              if v86 != b'\0' { // branch-flip
                if *((v76 as i64 + v66 + 0x11) as *mut i64) != *((v11 as i64 + v66 + 0x11) as *mut i64) || *((v76 as i64 + v66 + 9) as *mut i64) != *((v11 as i64 + v66 + 9) as *mut i64) {
                  /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
                }
              }
              else if (*((v76 as i64 + v66 + 9) as *mut i64) != *((v11 as i64 + v66 + 9) as *mut i64) || *((v76 as i64 + v66 + 0x11) as *mut i64) != *((v11 as i64 + v66 + 0x11) as *mut i64)) || *((v76 as i64 + v66 + 0x19) as *mut i32) != *((v11 as i64 + v66 + 0x19) as *mut i32) {
                /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
              }
              v66 += 0x20;
              v63 = (v63 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut i64;
              if !(v63 != core::ptr::null_mut__) {
                break;
              }
            }
          }
        }
        else if v194 != 2 {
          /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
        }
        v68 = *((v62 + -0x100) as *mut u8);
        if (v68 != 2 && (v175 != 2)) {
          if ((*((v62 + -0xa0) as *mut *mut *mut *mut *mut *mut *mut *mut i64) != v188 || (*((v62 + -0x108) as *mut *mut *mut *mut *mut *mut *mut *mut i64) != v28)) || (v68 != v175)) {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
          if v68 & 1 != 0 { // branch-flip
            if *((v62 + -0xf7) as *mut i64) != CONCAT17(v179,v178) || *((v62 + -0xff) as *mut i64) != CONCAT17(v177,v176) {
              /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
            }
          }
          else if (*((v62 + -0xff) as *mut i64) != CONCAT17(v177,v176) || *((v62 + -0xf7) as *mut i64) != CONCAT17(v179,v178)) || *((v62 + -0xef) as *mut i32) != v180 {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
          v63 = *((v62 + -0xc0) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          v76 = *((v62 + -200) as *mut i64) as *mut i64;
          if *((v62 + -0xa8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v63 = *((v62 + -0xa8) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v76 = (v62 + -200) as *mut i64;
          }
          v71 = v184;
          v11 = v31;
          if v187 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
            v71 = v187;
            v11 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          if v63 != v71 {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
          if v63 != core::ptr::null_mut__ {
            v66 = 0;
            loop {
              if (*((v76 as i64 + v66) as *mut i64) != *((v11 as i64 + v66) as *mut i64) || (v86 = *((v76 as i64 + v66 + 8) as *mut u8), v86 != *((v11 as i64 + v66 + 8) as *mut u8))) {
                /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
              }
              if v86 != b'\0' { // branch-flip
                if *((v76 as i64 + v66 + 0x11) as *mut i64) != *((v11 as i64 + v66 + 0x11) as *mut i64) || *((v76 as i64 + v66 + 9) as *mut i64) != *((v11 as i64 + v66 + 9) as *mut i64) {
                  /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
                }
              }
              else if (*((v76 as i64 + v66 + 9) as *mut i64) != *((v11 as i64 + v66 + 9) as *mut i64) || *((v76 as i64 + v66 + 0x11) as *mut i64) != *((v11 as i64 + v66 + 0x11) as *mut i64)) || *((v76 as i64 + v66 + 0x19) as *mut i32) != *((v11 as i64 + v66 + 0x19) as *mut i32) {
                /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
              }
              v66 += 0x20;
              v63 = (v63 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut i64;
              if !(v63 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          v60 = *((v62 + -0xd8) as *mut *mut *mut *mut *mut *mut i64);
          if (v60 != v183 || (v54 = *((v62 + -0xe0) as *mut *mut ()), memcmp(v54,v182,v60 as u64) != 0)) {
            /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
          }
        }
        else if (v68 != 2 || (v175 != 2)) {
          /* kuna: unstructured goto to label_106295614 */ panic!("kuna: unstructured goto to label_106295614");
        }
        if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v61 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(v61 as i64) << 5,8);
          v67 = v194;
        }
        if (v67 != 2 && ((0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v204)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v204 as i64) << 5,8);
        }
        if v175 != 2 {
          if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v187 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,(v187 as i64) << 5,8);
          }
          (*(v52[4] as *mut *const ()))(v47,v182,v183);
        }
      }
      if !(v83 != v75) {
        break;
      }
    }
    v83 = v75;
// label_10629570c:
    v41 = v83;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v33);
  v83 = *v26;
  v62 = v26 as i64 + v107 + 1;
  v65 = CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080;
  v25 = v26;
  v219 = (v65 >> 0x38) as u8;
  v218 = (v65 >> 0x28) as u16;
  v217 = (v65 >> 0x20) as u8;
  v216 = v65 as u32;
  v221 = ((&mut v26[1] as u64) >> 0x38) as u8;
  v220 = SUB87(&mut v26[1],0);
  v223 = ((v62 as u64) >> 8) as [u8; 7];
  v222 = v62 as u8;
  v224 = v109;
  v28 = v74;
  v176 = SUB87(v58 >> 8,0);
  v175 = v58 as u8;
  v181 = ((v19 as u64) >> 0x28) as [u8; 3];
  v180 = ((v19 as u64) >> 8) as i32;
  v179 = SUB81(v19,0);
  v178 = ((v12 as u64) >> 8) as [u8; 7];
  v177 = SUB81(v12,0);
  v76 = v109;
  if v109 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1062965dc */ panic!("kuna: unstructured goto to label_1062965dc");
  }
// label_10629575c:
  v34 = &mut v28 as *mut *mut *mut *mut *mut *mut *mut i64;
  __RINvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_4IterNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBP_7history19HistoryTimelineInfoENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvXsJ_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB3e_4KeysBL_B1t_EB24_4folduNCINvNtNtB2a_8adapters6copied9copy_foldBL_uNCINvNtB4z_3map8map_foldBL_TBL_uEuNCINvXs8_NtB8_3setINtB5Q_7HashSetBL_INtNtB2c_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB28_7collect6ExtendBL_E6extendINtB4x_6CopiedB3Y_EE0NCINvNvB24_8for_each4callB5A_NCINvXs1i_B6_INtB6_7HashMapBL_uB6h_EIB7o_B5A_E6extendINtB5e_3MapB7W_B5H_EE0E0E0E0E0EBP_(&mut v25,&mut v34);
  v152 = CONCAT71(v176,v175);
  v153 = CONCAT71(v178,v177);
  v154 = CONCAT35(v181,CONCAT41(v180,v179));
  v35 = v28;
  v13._8_8_ = v19 as u64;
  v13._0_8_ = v105 as u64;
  v36._8_8_ = v58;
  v36._0_8_ = v106 as u64;
  v37._0_16_ = v36._0_16_; // branch-flip
  v155._0_16_ = v13._0_16_;
  if v109 != core::ptr::null_mut__ {
    v74 = &mut v26[1];
    v83 = *v26;
    v65 = CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080;
    v78 = v26;
    v76 = v109;
    loop {
      while v65 == 0 {
        v61 = &mut v74[1];
        v83 = *v74;
        v78 = &mut v78[-0x128];
        v65 = CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080;
        v74 = v61;
      }
      v72 = (v65 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v65 >> 7 & 0xff00ff00ff00ff) << 8;
      v72 = (v72 & 0xffff0000ffff0000) >> 0x10 | (v72 & 0xffff0000ffff) << 0x10;
      v9 = ((LZCOUNT(v72 >> 0x20 | v72 << 0x20) as u64) >> 3) as i32;
      v111 = (v58 >> 0x38) as u8;
      v110 = v58 as [u8; 7];
      v34 = v106;
      v115 = ((v19 as u64) >> 0x38) as u8;
      v114 = SUB87(v19,0);
      v113 = ((v105 as u64) >> 0x38) as u8;
      v112 = SUB87(v105,0);
      if *(&mut v78[-v9 as i64 * 0x25 + -0xd] as *mut u8) != 0x2 {
        if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut v35,&mut v78[-v9 as i64 * 0x25 + -0xe]) & 1 != 0 {
          v14._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -0xe] as *mut [u8; 16]);
          v98._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -0xc] as *mut [u8; 16]);
          v219 = SUB161(v14._0_16_,0xf);
          v218 = SUB162(v14._0_16_,0xd);
          v217 = SUB161(v14._0_16_,0xc);
          v216 = SUB164(v14._0_16_,8);
          v25 = SUB168(v14._0_16_,0);
          v223 = SUB167(v98._0_16_,9);
          v222 = SUB161(v98._0_16_,8);
          v221 = SUB161(v98._0_16_,7);
          v220 = SUB167(v98._0_16_,0);
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v34,&mut v25);
        }
      }
      if *(&mut v78[-v9 as i64 * 0x25 + -0x20] as *mut u8) != 0x2 {
        if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut v35,&mut v78[-v9 as i64 * 0x25 + -0x21]) & 1 != 0 {
          v14._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -0x21] as *mut [u8; 16]);
          v98._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -0x1f] as *mut [u8; 16]);
          v219 = SUB161(v14._0_16_,0xf);
          v218 = SUB162(v14._0_16_,0xd);
          v217 = SUB161(v14._0_16_,0xc);
          v216 = SUB164(v14._0_16_,8);
          v25 = SUB168(v14._0_16_,0);
          v223 = SUB167(v98._0_16_,9);
          v222 = SUB161(v98._0_16_,8);
          v221 = SUB161(v98._0_16_,7);
          v220 = SUB167(v98._0_16_,0);
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v34,&mut v25);
        }
      }
      v14._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -5] as *mut [u8; 16]);
      v98._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -3] as *mut [u8; 16]);
      v219 = SUB161(v14._0_16_,0xf);
      v218 = SUB162(v14._0_16_,0xd);
      v217 = SUB161(v14._0_16_,0xc);
      v216 = SUB164(v14._0_16_,8);
      v25 = SUB168(v14._0_16_,0);
      v223 = SUB167(v98._0_16_,9);
      v222 = SUB161(v98._0_16_,8);
      v221 = SUB161(v98._0_16_,7);
      v220 = SUB167(v98._0_16_,0);
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v36,&mut v25,CONCAT17(v115,v114));
      v62 = CONCAT17(v111,v110);
      v66 = CONCAT17(v115,v114);
      v83 = *v34;
      if v62 != 0 { // branch-flip
        v104 = (v62 * 0x21 + 0x29) as *mut *mut *mut *mut *mut *mut *mut i64;
        v102 = &mut v34[v62 * -4 + -4];
        v103 = 8;
      }
      else {
        v103 = 0;
      }
      if v66 != 0 {
        v73 = &mut v78[-v9 as i64 * 0x25 + -5] as *mut [u8; 16];
        v61 = &mut v34[1];
        v72 = CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080;
        v63 = v34;
        loop {
          while v72 == 0 {
            v71 = &mut v61[1];
            v83 = *v61;
            v63 = &mut v63[-0x20];
            v72 = CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080;
            v61 = v71;
          }
          v64 = (v72 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v72 >> 7 & 0xff00ff00ff00ff) << 8;
          v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
          v64 = LZCOUNT(v64 >> 0x20 | v64 << 0x20) & 0x78;
          v67 = *((v63 as i64 + v64 * -4 + -0x18) as *mut u8);
          v14._0_16_ = *((v63 as i64 + v64 * -4 + -0x17) as *mut [u8; 16]);
          v55 = *((v63 as i64 + v64 * -4 + -8) as *mut u64);
          v220 = ((v55 as u64) >> 8) as [u8; 7];
          v219 = SUB161(v14._0_16_,0xf);
          v218 = SUB162(v14._0_16_,0xd);
          v217 = SUB161(v14._0_16_,0xc);
          v216 = SUB164(v14._0_16_,8);
          v25 = SUB168(v14._0_16_,0);
          if v67 == 2 {
            break;
          }
          v178 = SUB167(v14._0_16_,8);
          v177 = SUB161(v14._0_16_,7);
          v176 = SUB167(v14._0_16_,0);
          v181 = ((v55 as u64) >> 0x28) as [u8; 3];
          v180 = ((v55 as u64) >> 8) as i32;
          v179 = v219;
          v28 = *((v63 as i64 + v64 * -4 + -0x20) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
          v175 = v67;
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetBZ_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB2F_E11rustc_entryB13_(&mut v25,v37,&mut v28);
          if v216 as u8 != 0x2 { // branch-flip
            v258._0_3_ = (CONCAT13(v219,CONCAT21(v218,v217)) >> 8) as [u8; 3];
            v27 = CONCAT13(v217,v216._1_3_);
            v57 = *v224 as *mut i64;
            v64 = v224[1];
            v70 = v64 & CONCAT71(v226,v225);
            v84 = *((v57 as i64 + v70) as *mut i64);
            v69 = CONCAT17(-(v84 < 0),CONCAT16(-((((v84 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v84 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v84 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v84 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v84 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v84 as u64) >> 8) as u8) < b'\0'),-((v84 as u8) < b'\0'))))))));
            if v69 == 0 {
              v84 = 8;
              loop {
                v70 = v70 + v84 & v64;
                v85 = *((v57 as i64 + v70) as *mut i64);
                v69 = CONCAT17(-(v85 < 0),CONCAT16(-((((v85 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v85 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v85 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v85 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v85 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v85 as u64) >> 8) as u8) < b'\0'),-((v85 as u8) < b'\0'))))))));
                v84 += 8;
                if !(v69 == 0) {
                  break;
                }
              }
            }
            v69 = (v69 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v69 & 0x5555555555555555) << 1;
            v69 = (v69 & 0xcccccccccccccccc) >> 2 | (v69 & 0x3333333333333333) << 2;
            v69 = (v69 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v69 & 0xf0f0f0f0f0f0f0f) << 4;
            v69 = (v69 & 0xff00ff00ff00ff00) >> 8 | (v69 & 0xff00ff00ff00ff) << 8;
            v69 = (v69 & 0xffff0000ffff0000) >> 0x10 | (v69 & 0xffff0000ffff) << 0x10;
            v69 = v70 + ((LZCOUNT(v69 >> 0x20 | v69 << 0x20) as u64) >> 3) & v64;
            v70 = *((v57 as i64 + v69) as *mut u8) as u64;
            if b'\0' <= *((v57 as i64 + v69) as *mut u8) {
              v84 = *v57;
              v70 = CONCAT17(-(v84 < 0),CONCAT16(-((((v84 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v84 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v84 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v84 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v84 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v84 as u64) >> 8) as u8) < b'\0'),-((v84 as u8) < b'\0'))))))));
              v70 = (v70 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v70 & 0x5555555555555555) << 1;
              v70 = (v70 & 0xcccccccccccccccc) >> 2 | (v70 & 0x3333333333333333) << 2;
              v70 = (v70 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v70 & 0xf0f0f0f0f0f0f0f) << 4;
              v70 = (v70 & 0xff00ff00ff00ff00) >> 8 | (v70 & 0xff00ff00ff00ff) << 8;
              v70 = (v70 & 0xffff0000ffff0000) >> 0x10 | (v70 & 0xffff0000ffff) << 0x10;
              v69 = (LZCOUNT(v70 >> 0x20 | v70 << 0x20) as u64) >> 3;
              v70 = *((v57 as i64 + v69) as *mut u8) as u64;
            }
            v67 = ((v226 as [u8; 7]) >> 0x30) as u8;
            *((v57 as i64 + v69) as *mut u8) = v67 >> 1;
            *((v57 as i64 + (v69 - 8 & v64) + 8) as *mut u8) = v67 >> 1;
            v57 = &mut v57[v69 * -8];
            v57[-8] = v25 as i64;
            *(&mut v57[-7] as *mut u8) = v216 as u8;
            *((v57 as i64 + -0x37) as *mut u32) = v27;
            *((v57 as i64 + -0x34) as *mut u32) = CONCAT31(v258 as [u8; 3],v217);
            v57[-6] = CONCAT17(v221,v220);
            v57[-5] = CONCAT71(v223,v222);
            v57[-4] = v106 as i64;
            v57[-3] = v58;
            v57[-2] = v105 as i64;
            v57[-1] = v19 as i64;
            v224[2] = v224[2] - (v70 & 1);
            v224[3] = v224[3] + 1;
          }
          else {
            v57 = CONCAT17(v221,v220) as *mut i64;
          }
          v72 = v72 - 1 & v72;
          v66 -= 1;
          v14._0_16_ = *v73;
          v98._0_16_ = *(&mut v78[-v9 as i64 * 0x25 + -3] as *mut [u8; 16]);
          v219 = SUB161(v14._0_16_,0xf);
          v218 = SUB162(v14._0_16_,0xd);
          v217 = SUB161(v14._0_16_,0xc);
          v216 = SUB164(v14._0_16_,8);
          v25 = SUB168(v14._0_16_,0);
          v223 = SUB167(v98._0_16_,9);
          v222 = SUB161(v98._0_16_,8);
          v221 = SUB161(v98._0_16_,7);
          v220 = SUB167(v98._0_16_,0);
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v57[-4],&mut v25);
          if !(v66 != 0) {
            break;
          }
        }
      }
      if (v62 != 0 && (v104 != core::ptr::null_mut__)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v102,v104,v103);
      }
      v65 = v65 - 1 & v65;
      v76 = (v76 as i64 + -1) as *mut i64;
      if !(v76 != core::ptr::null_mut__) {
        break;
      }
    }
    v224 = v13._8_8_ as *mut i64;
    v25 = v36._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
    v62 = v36._8_8_;
  }
  else {
    v224 = core::ptr::null_mut__;
    v62 = 0;
    v25 = 0x109217b28 as *mut *mut *mut *mut *mut *mut *mut i64;
  }
  v83 = *v25;
  v65 = CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080;
  v219 = (v65 >> 0x38) as u8;
  v218 = (v65 >> 0x28) as u16;
  v217 = (v65 >> 0x20) as u8;
  v216 = v65 as u32;
  v62 = v25 as i64 + v62 + 1;
  v221 = ((&mut v25[1] as u64) >> 0x38) as u8;
  v220 = SUB87(&mut v25[1],0);
  v223 = ((v62 as u64) >> 8) as [u8; 7];
  v222 = v62 as u8;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterB11_jENCNvMsj_NtNtB15_7history3dagNtB4m_10HistoryDag22install_timeline_infos0EE9from_iterB15_(&mut v38,&mut v25);
  v76 = v157;
  v65 = v156;
  if (0x2 as *mut i64) <= v157 {
    if (0x15 as *mut i64) <= v157 {
      /* kuna: unstructured goto to label_106296620 */ panic!("kuna: unstructured goto to label_106296620");
    }
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v156,v157,1,v53);
  }
// label_106295b00:
  v57 = v109;
  v55 = 0;
  v159 = 0;
  v51 = v38;
  v72 = v109 as i64 * 0x20;
  v158 = v65;
  v160 = v76;
  if ((v109 as u64) >> 0x3b != 0 || (0x7ffffffffffffff9 <= v72)) {
// label_10629600c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,v72);
// label_106296018:
    v50 = core::ptr::null_mut__;
    v161 = 0x8 as *mut u64;
    v56 = v161;
    v57 = v160;
  }
  else {
    if v72 == 0 {
      /* kuna: unstructured goto to label_106296018 */ panic!("kuna: unstructured goto to label_106296018");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v55 = 8;
    v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v72,8) as *mut u64;
    if v56 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10629600c */ panic!("kuna: unstructured goto to label_10629600c");
    }
    v161 = v56;
    v76 = v160;
    v50 = v57;
    v57 = v160;
  }
  v160 = v76;
  if v160 != core::ptr::null_mut__ {
    v162 = core::ptr::null_mut__;
    v79 = v39;
// label_106296050:
    v57 = v162;
    v76 = core::ptr::null_mut__;
    if v51 <= ((v159 + 1) as *mut i64) {
      v76 = v51;
    }
    v62 = ((v159 + 1) as *mut i64) as i64 - v76 as i64;
    v160 = (v160 as i64 + -1) as *mut i64;
    v7 = (v158 + v159 * 0x20) as *mut u64;
    v74 = *v7 as *mut *mut *mut *mut *mut *mut *mut i64;
    v67 = *(&mut v7[1] as *mut u8);
    v39._0_15_ = SUB1615(*((v7 as i64 + 9) as *mut [u8; 16]),0);
    v164 = (v7[3] >> 8) as [u8; 7];
    v163 = v7[3] as u8;
    v159 = v62;
    if v67 != 2 {
      v14._0_16_ = *((v7 as i64 + 9) as *mut [u8; 16]);
      v178 = SUB167(v14._0_16_,8);
      v177 = SUB161(v14._0_16_,7);
      v176 = SUB167(v14._0_16_,0);
      v65 = v7[3];
      v181 = (v65 >> 0x28) as [u8; 3];
      v180 = (v65 >> 8) as i32;
      v179 = v65 as u8;
      v28 = v74;
      v175 = v67;
      if v162 == v50 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v50);
      }
      v7 = &mut v161[v57 as i64 * 4];
      *v7 = v74 as u64;
      *(&mut v7[1] as *mut u8) = v67;
      v14[0xf] = v163;
      v14._0_15_ = v39._0_15_;
      *((v7 as i64 + 9) as *mut [u8; 16]) = v14._0_16_;
      v7[3] = CONCAT71(v164,v163);
      v162 = (v57 as i64 + 1) as *mut i64;
      v57 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetBO_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB2u_E3getBO_EBS_(v37,&mut v28) as *mut i64;
      v76 = core::ptr::null_mut__;
// label_106296108:
      if (v76 == core::ptr::null_mut__ || (v78 == core::ptr::null_mut__)) {
        if v57 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1062963e0 */ panic!("kuna: unstructured goto to label_1062963e0");
        }
        v76 = *v57 as *mut i64;
        v73 = &mut v76[1] as *mut [u8; 16];
        v62 = *v76;
        v79 = (CONCAT17(-(0 <= v62),CONCAT16(-(b'\0' <= (((v62 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v62 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v62 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v62 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v62 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v62 as u64) >> 8) as u8)),-(b'\0' <= (v62 as u8))))))))) & 0x8080808080808080) as *mut u8;
        v78 = v57[3] as *mut *mut *mut *mut *mut *mut *mut i64;
        if v78 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1062963e0 */ panic!("kuna: unstructured goto to label_1062963e0");
        }
        v57 = core::ptr::null_mut__;
      }
      while v79 == core::ptr::null_mut__ {
        v83 = *(*v73 as *mut *mut *mut *mut *mut *mut *mut i64);
        v76 = &mut v76[-0x20];
        v79 = (CONCAT17(-(0 <= (v83 as i64)),CONCAT16(-(b'\0' <= (((v83 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v83 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v83 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v83 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v83 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v83 as u64) >> 8) as u8)),-(b'\0' <= (v83 as u8))))))))) & 0x8080808080808080) as *mut u8;
        v73 = (*v73 as i64 + 8) as *mut [u8; 16];
      }
      if v13._8_8_ == 0 {
// label_10629642c:
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_every_batch_dependent_has_a_dependency_countevery_ordered_timeline_has_a_recordtimeline_record_dependencies_contain_a_cyclefork_metadata_requires_a_tracked_timelineno_entry_found_for_keydelta_payload_timestamp_overflowparent_snapshot_cut_count_exceeds_u32staged_delta_count_exceeds_u32staged_actor_count_exceeds_u32staged_actor_was_just_insertedstaged_delta_ids_are_unique_,0x2c,0x10994bbd0);
        /* kuna: unstructured goto to label_106296444 */ panic!("kuna: unstructured goto to label_106296444");
      }
      v65 = (v79 as u64 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v79 as u64 & 0x5555555555555555) << 1;
      v65 = (v65 & 0xcccccccccccccccc) >> 2 | (v65 & 0x3333333333333333) << 2;
      v65 = (v65 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v65 & 0xf0f0f0f0f0f0f0f) << 4;
      v65 = (v65 & 0xff00ff00ff00ff00) >> 8 | (v65 & 0xff00ff00ff00ff) << 8;
      v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
      v65 = LZCOUNT(v65 >> 0x20 | v65 << 0x20) & 0x78;
      v62 = *((v76 as i64 + v65 * -4 + -0x20) as *mut i64);
      v67 = *((v76 as i64 + v65 * -4 + -0x18) as *mut u8);
      v72 = v67 as u64 ^ (((v62 * 0x517cc1b727220a95) as u64) >> 0x3b | v62 * 0x2f9836e4e44152a0);
      if v67 != 1 { // branch-flip
        v72 = (v72 * 0x517cc1b727220a95 >> 0x3b | v72 * 0x2f9836e4e44152a0) ^ 0x14;
        v72 = *((v76 as i64 + v65 * -4 + -0x17) as *mut u64) ^ (v72 * 0x517cc1b727220a95 >> 0x3b | v72 * 0x2f9836e4e44152a0);
        v72 = *((v76 as i64 + v65 * -4 + -0xf) as *mut u64) ^ (v72 * 0x517cc1b727220a95 >> 0x3b | v72 * 0x2f9836e4e44152a0);
        v72 = (*((v76 as i64 + v65 * -4 + -7) as *mut u32) as u64 ^ (v72 * 0x517cc1b727220a95 >> 0x3b | v72 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v68 = (v72 >> 0x39) as u8;
        v55 = CONCAT17(v68,CONCAT16(v68,CONCAT15(v68,CONCAT14(v68,CONCAT13(v68,CONCAT12(v68,CONCAT11(v68,v68)))))));
        if v67 & 1 != 0 {
          /* kuna: unstructured goto to label_1062962a4 */ panic!("kuna: unstructured goto to label_1062962a4");
        }
        v66 = 0;
        v72 &= v36._8_8_;
        v98._0_8_ = *((v36._0_8_ + v72) as *mut u64);
        v98._8_8_ = 0;
        v64 = CONCAT17(-((v98._0_8_ >> 0x38) as u8 == v68),CONCAT16(-((v98._0_8_ >> 0x30) as u8 == v68),CONCAT15(-((v98._0_8_ >> 0x28) as u8 == v68),CONCAT14(-((v98._0_8_ >> 0x20) as u8 == v68),CONCAT13(-((v98._0_8_ >> 0x18) as u8 == v68),CONCAT12(-((v98._0_8_ >> 0x10) as u8 == v68),CONCAT11(-((v98._0_8_ >> 8) as u8 == v68),-(v98._0_8_ as u8 == v68)))))))) & 0x8080808080808080;
// label_1062961cc:
        if v64 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v98._0_16_,7) == 0xff),CONCAT16(-(SUB161(v98._0_16_,6) == 0xff),CONCAT15(-(SUB161(v98._0_16_,5) == 0xff),CONCAT14(-(SUB161(v98._0_16_,4) == 0xff),CONCAT13(-(SUB161(v98._0_16_,3) == 0xff),CONCAT12(-(SUB161(v98._0_16_,2) == 0xff),CONCAT11(-(SUB161(v98._0_16_,1) == 0xff),-(SUB161(v98._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
            v66 += 8;
            v72 = v72 + v66 & v36._8_8_;
            v98._0_8_ = *((v36._0_8_ + v72) as *mut u64);
            v98._8_8_ = 0;
            v64 = CONCAT17(-((v98._0_8_ >> 0x38) as u8 == v68),CONCAT16(-((v98._0_8_ >> 0x30) as u8 == v68),CONCAT15(-((v98._0_8_ >> 0x28) as u8 == v68),CONCAT14(-((v98._0_8_ >> 0x20) as u8 == v68),CONCAT13(-((v98._0_8_ >> 0x18) as u8 == v68),CONCAT12(-((v98._0_8_ >> 0x10) as u8 == v68),CONCAT11(-((v98._0_8_ >> 8) as u8 == v68),-(v98._0_8_ as u8 == v68)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1062961cc */ panic!("kuna: unstructured goto to label_1062961cc");
          }
          /* kuna: unstructured goto to label_10629642c */ panic!("kuna: unstructured goto to label_10629642c");
        }
        v70 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
        v70 = (v70 & 0xffff0000ffff0000) >> 0x10 | (v70 & 0xffff0000ffff) << 0x10;
        v70 = v72 + ((LZCOUNT(v70 >> 0x20 | v70 << 0x20) as u64) >> 3) & v36._8_8_;
        v84 = v36._0_8_ + v70 * -0x28;
        if ((v62 != *((v84 + -0x28) as *mut i64) || (*((v84 + -0x20) as *mut u8) & 1 != 0)) || ((*((v76 as i64 + v65 * -4 + -0x17) as *mut i64) != *((v84 + -0x1f) as *mut i64) || *((v76 as i64 + v65 * -4 + -0xf) as *mut i64) != *((v84 + -0x17) as *mut i64)) || *((v76 as i64 + v65 * -4 + -7) as *mut i32) != *((v84 + -0xf) as *mut i32))) {
          v64 = v64 - 1 & v64;
          /* kuna: unstructured goto to label_1062961cc */ panic!("kuna: unstructured goto to label_1062961cc");
        }
      }
      else {
        v72 = *((v76 as i64 + v65 * -4 + -0x17) as *mut u64) ^ (v72 * 0x517cc1b727220a95 >> 0x3b | v72 * 0x2f9836e4e44152a0);
        v72 = (*((v76 as i64 + v65 * -4 + -0xf) as *mut u64) ^ (v72 * 0x517cc1b727220a95 >> 0x3b | v72 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v67 = (v72 >> 0x39) as u8;
        v55 = CONCAT17(v67,CONCAT16(v67,CONCAT15(v67,CONCAT14(v67,CONCAT13(v67,CONCAT12(v67,CONCAT11(v67,v67)))))));
// label_1062962a4:
        v66 = 0;
        v72 &= v36._8_8_;
        v99._0_8_ = *((v36._0_8_ + v72) as *mut u64);
        v99._8_8_ = 0;
        v86 = ((v55 as u64) >> 8) as u8;
        v87 = ((v55 as u64) >> 0x10) as u8;
        v88 = ((v55 as u64) >> 0x18) as u8;
        v89 = ((v55 as u64) >> 0x20) as u8;
        v90 = ((v55 as u64) >> 0x28) as u8;
        v91 = ((v55 as u64) >> 0x30) as u8;
        v92 = ((v55 as u64) >> 0x38) as u8;
        v64 = CONCAT17(-((v99._0_8_ >> 0x38) as u8 == v92),CONCAT16(-((v99._0_8_ >> 0x30) as u8 == v91),CONCAT15(-((v99._0_8_ >> 0x28) as u8 == v90),CONCAT14(-((v99._0_8_ >> 0x20) as u8 == v89),CONCAT13(-((v99._0_8_ >> 0x18) as u8 == v88),CONCAT12(-((v99._0_8_ >> 0x10) as u8 == v87),CONCAT11(-((v99._0_8_ >> 8) as u8 == v86),-(v99._0_8_ as u8 == v55 as u8)))))))) & 0x8080808080808080;
// label_1062962c4:
        if v64 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v99._0_16_,7) == 0xff),CONCAT16(-(SUB161(v99._0_16_,6) == 0xff),CONCAT15(-(SUB161(v99._0_16_,5) == 0xff),CONCAT14(-(SUB161(v99._0_16_,4) == 0xff),CONCAT13(-(SUB161(v99._0_16_,3) == 0xff),CONCAT12(-(SUB161(v99._0_16_,2) == 0xff),CONCAT11(-(SUB161(v99._0_16_,1) == 0xff),-(SUB161(v99._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
            v66 += 8;
            v72 = v72 + v66 & v36._8_8_;
            v99._0_8_ = *((v36._0_8_ + v72) as *mut u64);
            v99._8_8_ = 0;
            v64 = CONCAT17(-((v99._0_8_ >> 0x38) as u8 == v92),CONCAT16(-((v99._0_8_ >> 0x30) as u8 == v91),CONCAT15(-((v99._0_8_ >> 0x28) as u8 == v90),CONCAT14(-((v99._0_8_ >> 0x20) as u8 == v89),CONCAT13(-((v99._0_8_ >> 0x18) as u8 == v88),CONCAT12(-((v99._0_8_ >> 0x10) as u8 == v87),CONCAT11(-((v99._0_8_ >> 8) as u8 == v86),-(v99._0_8_ as u8 == v55 as u8)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1062962c4 */ panic!("kuna: unstructured goto to label_1062962c4");
          }
          /* kuna: unstructured goto to label_10629642c */ panic!("kuna: unstructured goto to label_10629642c");
        }
        v70 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
        v70 = (v70 & 0xffff0000ffff0000) >> 0x10 | (v70 & 0xffff0000ffff) << 0x10;
        v70 = v72 + ((LZCOUNT(v70 >> 0x20 | v70 << 0x20) as u64) >> 3) & v36._8_8_;
        v84 = v36._0_8_ + v70 * -0x28;
        if ((v62 != *((v84 + -0x28) as *mut i64) || (*((v84 + -0x20) as *mut u8) == b'\0')) || (*((v76 as i64 + v65 * -4 + -0xf) as *mut i64) != *((v84 + -0x17) as *mut i64) || *((v76 as i64 + v65 * -4 + -0x17) as *mut i64) != *((v84 + -0x1f) as *mut i64))) {
          v64 = v64 - 1 & v64;
          /* kuna: unstructured goto to label_1062962c4 */ panic!("kuna: unstructured goto to label_1062962c4");
        }
      }
      v79 = (&mut v79[-1] as u64 & v79 as u64) as *mut u8;
      v78 = (v78 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut i64;
      v66 = v36._0_8_ + v70 * -0x28;
      v62 = *((v66 + -8) as *mut i64) + -1;
      *((v66 + -8) as *mut i64) = v62;
      if v62 == 0 {
        v14._0_16_ = *((v76 as i64 + v65 * -4 + -0x20) as *mut [u8; 16]);
        v98._0_16_ = *((v76 as i64 + v65 * -4 + -0x10) as *mut [u8; 16]);
        v219 = SUB161(v14._0_16_,0xf);
        v218 = SUB162(v14._0_16_,0xd);
        v217 = SUB161(v14._0_16_,0xc);
        v216 = SUB164(v14._0_16_,8);
        v25 = SUB168(v14._0_16_,0);
        v223 = SUB167(v98._0_16_,9);
        v222 = SUB161(v98._0_16_,8);
        v221 = SUB161(v98._0_16_,7);
        v220 = SUB167(v98._0_16_,0);
        if v160 == v51 {
          __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdE4growB19_(&mut v51);
        }
        v5 = (v160 as i64 + 1) as *mut i64;
        v8 = core::ptr::null_mut__;
        if v51 <= ((v159 + v160 as i64) as *mut i64) {
          v8 = v51;
        }
        v7 = (v158 + ((v159 + v160 as i64) - v8 as i64) * 0x20) as *mut u64;
        *v7 = v25 as u64;
        v7[1] = CONCAT17(v219,CONCAT25(v218,CONCAT14(v217,v216)));
        v17[7] = v221;
        v17._0_7_ = v220;
        v17[8] = v222;
        v17._9_7_ = v223;
        *(&mut v7[2] as *mut [u8; 16]) = v17._0_16_;
        v160 = v5;
      }
      /* kuna: unstructured goto to label_106296108 */ panic!("kuna: unstructured goto to label_106296108");
    }
    /* kuna: unstructured goto to label_1062963ec */ panic!("kuna: unstructured goto to label_1062963ec");
  }
  v162 = core::ptr::null_mut__;
  v76 = v160;
  v160 = v57;
  v161 = v56;
  if v109 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1062963fc */ panic!("kuna: unstructured goto to label_1062963fc");
  }
  /* kuna: unstructured goto to label_106295b74 */ panic!("kuna: unstructured goto to label_106295b74");
// label_1062963e0:
  if v160 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1062963ec */ panic!("kuna: unstructured goto to label_1062963ec");
  }
  /* kuna: unstructured goto to label_106296050 */ panic!("kuna: unstructured goto to label_106296050");
// label_1062963ec:
  v76 = v162;
  if v162 != v109 {
// label_1062963fc:
    v55 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_timeline_record_dependencies_contain_a_cyclefork_metadata_requires_a_tracked_timelineno_entry_found_for_keydelta_payload_timestamp_overflowparent_snapshot_cut_count_exceeds_u32staged_delta_count_exceeds_u32staged_actor_count_exceeds_u32staged_actor_was_just_insertedstaged_delta_ids_are_unique_,0x2c);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *((*a0 as i64 + 8) as *mut u64) = v55;
    if v50 != core::ptr::null_mut__ {
      v58 = (v50 as i64) << 5;
      v56 = v161;
// label_1062965b8:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v58,8);
    }
    /* kuna: unstructured goto to label_106296470 */ panic!("kuna: unstructured goto to label_106296470");
  }
// label_106295b74:
  v56 = v161;
  v57 = v50;
  v79 = v39;
  v49 = 0;
  v165 = 0x8 as *mut u64;
  v166 = 0;
  v100 = v50;
  v101 = v161;
  if v76 == core::ptr::null_mut__ {
// label_106296444:
    if v100 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,(v100 as i64) << 5,8);
    }
    *a0 = *(&mut v79[0x18] as *mut [u8; 16]);
    *(a0[1] as *mut i64) = v166;
// label_106296470:
    if v51 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v158,(v51 as i64) << 5,8);
    }
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetBP_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEENtNtNtB2A_3ops4drop4Drop4dropBT_(v37);
    if (v36._8_8_ != 0 && (v58 = v36._8_8_ * 0x29 + 0x31, v58 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36._0_8_ + v36._8_8_ * -0x28 + -0x28,v58,8);
    }
    if (v152 != 0 && (v58 = v152 * 0x21 + 0x29, v58 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v35[v152 * -4 + -4],v58,8);
    }
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBT_7history19HistoryTimelineInfoEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(&mut v26);
    return;
  }
  v105 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut u64;
  v104 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
  v102 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut i64;
  v78 = &mut v25 as *mut *mut *mut *mut *mut *mut *mut i64;
  v6 = &mut v161[v76 as i64 * 4];
  v77 = v161;
  loop {
    v79 = v39;
    v73 = &mut v28 as *mut [u8; 16];
    v167 = *(*((v77 as i64 + 9) as *mut [u8; 16]) as *mut u64);
    v168 = *((v77 as i64 + 0x11) as *mut u64) as [u8; 7];
    v170 = ((v77[3] as u64) >> 8) as [u8; 7];
    v169 = v77[3] as u8;
    if *(&mut v77[1] as *mut u8) == 0x2 {
      /* kuna: unstructured goto to label_106296444 */ panic!("kuna: unstructured goto to label_106296444");
    }
    v172._0_15_ = SUB1615(*((v77 as i64 + 9) as *mut [u8; 16]),0);
    v42 = *v77;
    v171 = *(&mut v77[1] as *mut u8);
    v173 = v169;
    v174 = v170;
    __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history19HistoryTimelineInfoINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(&mut v25,&mut v26,&mut v42);
    if v255 == 0x2 {
      break;
    }
    memcpy(&mut v28,&mut v25,0x108);
    v15[8] = v205;
    v15._0_8_ = v24 as u64;
    v15._9_7_ = v206;
    v16._1_7_ = v208;
    v16[0] = v207;
    v16[8] = v209;
    v16._9_4_ = v210;
    v16._13_3_ = v211;
    v74 = v189;
    v12 = v29;
    if v192 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
      v74 = v192;
      v12 = v105;
    }
    v65 = (v74 as i64) << 5;
    if 2 <= v74 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v65,8) as *mut ();
      if v54 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_106296614 */ panic!("kuna: unstructured goto to label_106296614");
      }
      memcpy(v54,v12,v65);
      v43 = v54;
      v61 = &mut v45 as *mut *mut *mut *mut *mut *mut *mut i64;
      v45 = v74;
      v63 = v193;
      v67 = v194;
    }
    else {
      memcpy(&mut v43,v12,v65);
      v61 = &mut v44 as *mut *mut *mut *mut *mut *mut *mut i64;
      v54 = v43;
      v63 = v193;
      v67 = v194;
    }
    v21 = v110;
    v22 = v111;
    v71 = v28;
    v68 = v175;
    v178 = v178;
    v179 = v179;
    v193 = v63;
    v194 = v67;
    v86 = v212;
    v44 = v74;
    if v67 != 2 {
      v258 = (CONCAT17(v196,v195) >> 0x20) as u32;
      v27 = v195 as u32;
      v261 = (CONCAT35(v200,CONCAT41(v199,v198)) >> 8) as [u8; 7];
      v61 = v201;
      v74 = v30;
      if v204 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
        v61 = v204;
        v74 = v104;
      }
      v65 = (v61 as i64) << 5;
      v106 = v63;
      v259 = v197;
      v260 = v198;
      if 2 <= v61 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v65,8) as *mut *mut *mut *mut *mut *mut i64;
        if v83 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_106296614 */ panic!("kuna: unstructured goto to label_106296614");
        }
        memcpy(v83,v74,v65);
        v33 = v83;
        v74 = &mut v41;
        v40 = v61;
      }
      else {
        memcpy(&mut v33,v74,v65);
        v74 = &mut v40 as *mut *mut *mut *mut *mut *mut *mut i64;
      }
      *v74 = v61 as *mut *mut *mut *mut *mut *mut i64;
      v264 = ((v41 as u64) >> 8) as [u8; 7];
      v263 = SUB81(v41,0);
      v268 = ((v271 as u64) >> 8) as [u8; 7];
      v267 = SUB81(v271,0);
      v266 = ((v270 as u64) >> 8) as [u8; 7];
      v265 = v270 as u8;
      v74 = v61;
      v262 = v33;
      v269 = v40;
      v21 = v110;
      v22 = v111;
      v71 = v28;
      v68 = v175;
      v86 = v212;
      v54 = v43;
      v61 = v40;
    }
    v43 = v54;
    v111 = v179;
    v110 = v178;
    v76 = (v68 as u64) as *mut i64;
    v28 = v71;
    v175 = v68;
    v178 = v110;
    v179 = v111;
    v212 = v86;
    if v68 != 2 {
      v34 = CONCAT17(v177,v176) as *mut *mut *mut *mut *mut *mut *mut i64;
      v112 = (CONCAT35(v181,CONCAT41(v180,v111)) >> 8) as [u8; 7];
      v74 = v184;
      v61 = v31;
      if v187 <= (0x1 as *mut *mut *mut *mut *mut *mut *mut i64) {
        v74 = v187;
        v61 = v102;
      }
      v65 = (v74 as i64) << 5;
      if 2 <= v74 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v65,8) as *mut *mut *mut *mut *mut *mut i64;
        if v83 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_106296614 */ panic!("kuna: unstructured goto to label_106296614");
        }
        memcpy(v83,v61,v65);
        v33 = v83;
        v61 = &mut v41;
        v40 = v74;
      }
      else {
        memcpy(&mut v33,v61,v65);
        v61 = &mut v40 as *mut *mut *mut *mut *mut *mut *mut i64;
      }
      *v61 = v74 as *mut *mut *mut *mut *mut *mut i64;
      (*(*v52 as *mut *const ()))(&mut v46,&mut v47,v182,v183);
      v122 = ((v33 as u64) >> 8) as [u8; 7];
      v121 = SUB81(v33,0);
      v124 = ((v41 as u64) >> 8) as [u8; 7];
      v123 = SUB81(v41,0);
      v126 = ((v270 as u64) >> 8) as [u8; 7];
      v125 = v270 as u8;
      v128 = ((v271 as u64) >> 8) as [u8; 7];
      v127 = SUB81(v271,0);
      v130 = ((v40 as u64) >> 8) as [u8; 7];
      v129 = SUB81(v40,0);
      v114 = (CONCAT44(v272,v46) >> 8) as [u8; 7];
      v113 = v46 as u8;
      v116 = ((v273 as u64) >> 8) as [u8; 7];
      v115 = v273 as u8;
      v118 = ((v274 as u64) >> 8) as [u8; 7];
      v117 = v274 as u8;
      v120 = ((v275 as u64) >> 8) as [u8; 7];
      v119 = v275 as u8;
      v61 = v188;
      v74 = v71;
      v21 = v110;
      v22 = v111;
    }
    v111 = v22;
    v110 = v21;
    v79 = v39;
    v251 = v15._0_8_;
    v252 = v15._8_8_;
    v253 = v16._0_8_;
    v254 = v16._8_8_;
    v237 = v43;
    v238 = v45;
    v239 = v256;
    v240 = v257;
    v244 = CONCAT44(v258,v27);
    v245 = CONCAT17(v260,v259);
    v18._7_8_ = v262 as u64;
    v18._0_7_ = v261;
    v18[0xf] = v263;
    v246 = CONCAT17(v265,v264);
    v247 = v266;
    v249 = v268;
    v248 = v267;
    v250 = v269;
    v228 = CONCAT17(v119,v118);
    v229 = CONCAT17(v121,v120);
    v230 = CONCAT17(v123,v122);
    v227 = v117;
    v226 = v116;
    v231 = CONCAT17(v125,v124);
    v232 = v126;
    v235 = CONCAT71(v130,v129);
    v234 = v128;
    v233 = v127;
    v222 = v111;
    v221 = ((v110 as [u8; 7]) >> 0x30) as u8;
    v220 = CONCAT61(v110 as [u8; 6],((v34 as u64) >> 0x38) as u8);
    v219 = ((v34 as u64) >> 0x30) as u8;
    v218 = ((v34 as u64) >> 0x20) as u16;
    v217 = ((v34 as u64) >> 0x18) as u8;
    v241 = v44;
    v216 = CONCAT31(v34 as [u8; 3],v68);
    v225 = v115;
    v224 = CONCAT71(v114,v113) as *mut i64;
    v223 = v112;
    v25 = v74;
    v236 = v61;
    v242 = v106;
    v243 = v67;
    v255 = v86;
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag21install_timeline_info(&mut v48,a1,&mut v25);
    if v48 & 1 != 0 {
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      *((*a0 as i64 + 8) as *mut u64) = v215;
      if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v192 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(v192 as i64) << 5,8);
      }
      if (v194 != 2 && ((0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v204)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v204 as i64) << 5,8);
      }
      if v175 != 2 {
        if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v187 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,(v187 as i64) << 5,8);
        }
        (*(v52[4] as *mut *const ()))(v47,v182,v183);
      }
      if v57 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,(v57 as i64) << 5,8);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v49);
      if v49 == 0 {
        /* kuna: unstructured goto to label_106296470 */ panic!("kuna: unstructured goto to label_106296470");
      }
      v58 = v49 * 0x108;
      v56 = v165;
      /* kuna: unstructured goto to label_1062965b8 */ panic!("kuna: unstructured goto to label_1062965b8");
    }
    if v214 & 1 != 0 { // branch-flip
      memcpy(&mut v25,&mut v28,0x108);
      v62 = v166;
      if v166 == v49 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoE8grow_oneBQ_(&mut v49);
      }
      memcpy(&mut v165[v62 * 0x21],&mut v25,0x108);
      v166 = v62 + 1;
    }
    else {
      if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v192 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(v192 as i64) << 5,8);
      }
      if (v194 != 2 && ((0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v204)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,(v204 as i64) << 5,8);
      }
      if v175 != 2 {
        if (0x2 as *mut *mut *mut *mut *mut *mut *mut i64) <= v187 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,(v187 as i64) << 5,8);
        }
        (*(v52[4] as *mut *const ()))(v47,v182,v183);
      }
    }
    v77 = &mut v77[4];
    if v77 == v6 {
      /* kuna: unstructured goto to label_106296444 */ panic!("kuna: unstructured goto to label_106296444");
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_every_ordered_timeline_has_a_recordtimeline_record_dependencies_contain_a_cyclefork_metadata_requires_a_tracked_timelineno_entry_found_for_keydelta_payload_timestamp_overflowparent_snapshot_cut_count_exceeds_u32staged_delta_count_exceeds_u32staged_actor_count_exceeds_u32staged_actor_was_just_insertedstaged_delta_ids_are_unique_,0x23,0x10994bbe8);
  v76 = v59;
// label_1062965dc:
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(&mut v28,v76,&mut v52,1);
  /* kuna: unstructured goto to label_10629575c */ panic!("kuna: unstructured goto to label_10629575c");
// label_106296614:
  v73 = &mut v28 as *mut [u8; 16];
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v65);
// label_106296620:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYBT_NtNtB8_3cmp10PartialOrd2ltEBX_(v65,v76,v53);
  /* kuna: unstructured goto to label_106295b00 */ panic!("kuna: unstructured goto to label_106295b00");
}