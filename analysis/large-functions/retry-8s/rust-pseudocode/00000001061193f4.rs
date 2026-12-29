// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1061193f4; symbol: __RNvMsq_NtCs3D23YHuNlAj_7deltadb8worktreeINtNtB7_6client7ReplicaNtB5_8WorktreeE11mount_inner

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsq_NtCs3D23YHuNlAj_7deltadb8worktreeINtNtB7_6client7ReplicaNtB5_8WorktreeE11mount_inner(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: *mut i64, mut a4: *mut i64, mut a5: u64, mut a6: *mut [u8; 16], mut a7: *mut [u8; 16], mut a8: u8) // return-dupe
{
  let mut v1: bool; // tmp
  let mut v2: u32; // w9
  let mut v3: u64; // tmp
  let mut v4: bool; // tmp
  let mut v5: [u8; 16]; // q0 | stack - 0x510 | stack - 0x620 | stack - 0x638 | stack - 0x710 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x5b0 | stack - 0x5b8 | stack - 0x5be
  let mut v7: [u8; 16]; // q1 | stack - 0x4eb | stack - 0x4f0 | stack - 0x4f7 | stack - 0x4f8
  let mut v8: [u8; 16]; // stack - 0xb8
  let mut v9: *mut [u8; 16]; // stack - 0x3d0 | stack - 0x720 | x11 | x8
  let mut v10: *mut [u8; 16]; // d0 | stack - 0x3d0 | stack - 0x588 | stack - 0x590 | x0 | x1 | x19 | x28 | x8
  let mut v11: *mut [u8; 16]; // d0 | stack - 0x3c0 | stack - 0x3d0 | stack - 0x628 | stack - 0x630 | stack - 0x6c0 | stack - 0x6e8 | stack - 0x720 | stack - 0x728 | x0 | x10 | x11 | x19 | x2 | x22 | x24 | x26 | x27 | x8 | x9
  let mut v12: u64; // d0 | stack - 0x638 | x1
  let mut v13: u64; // stack - 0x600 | x1
  let mut v14: *mut i64; // d0 | stack - 0x670 | x4 | x8
  let mut v15: *mut [u8; 16]; // stack - 0x5a8 | x22
  let mut v16: *mut [u8; 16]; // stack - 0x658 | x11 | x25 | x8
  let mut v17: *mut i64; // d1 | stack - 0x5d0 | x8
  let mut v18: *mut [u8; 16]; // d0 | stack - 0x590 | stack - 0x650 | x19 | x8
  let mut v19: *mut [u8; 16]; // stack - 0x5a0 | x24 | x27
  let mut v20: *mut [u8; 16]; // stack - 0x598 | stack - 0x6d0 | x0 | x19 | x21 | x27 | x9
  let mut v21: *mut [u8; 16]; // d0 | stack - 0x628 | stack - 0x678 | stack - 0xa8 | x20 | x21 | x9
  let mut v22: [*mut [u8; 16]; 2]; // d1 | q0 | q1 | stack - 0x378 | stack - 0x380 | stack - 0x628 | stack - 0x630 | x0 | x25 | x9
  let mut v23: [u8; 8]; // d0 | stack - 0x390 | stack - 0x410 | x10
  let mut v24: *mut [u8; 16]; // d0 | stack - 0x3d0 | stack - 0x450 | x8 | x9
  let mut v25: [u8; 16]; // d0 | q0 | stack - 0xc0
  let mut v26: [u8; 17]; // stack - 0x81
  let mut v27: u8; // stack - 0x4f8 | stack - 0x5bf | w9
  let mut v28: [u8; 16]; // q0 | stack - 0xd0
  let mut v29: [u8; 16]; // q0 | stack - 0x510 | stack - 0x710
  let mut v30: i64; // stack - 0x6b0 | tmp_ldxn | x0 | x1 | x10 | x12 | x19 | x22 | x24 | x25 | x8 | x9
  let mut v31: *mut [u8; 16]; // stack - 0x3d0 | stack - 0x688 | x0 | x11 | x19 | x24 | x8 | x9
  let mut v32: *mut [u8; 16]; // stack - 0x590 | stack - 0x5a8 | stack - 0x6a8 | stack - 0x6c0 | stack - 0x6d0 | x0 | x19 | x21 | x22 | x26 | x9
  let mut v33: *mut [u8; 16]; // stack - 0x158 | stack - 0x598 | stack - 0x628 | stack - 0x678 | stack - 0x6d0 | stack - 0x6e0 | stack - 0x718 | stack - 0xa8 | x0 | x11 | x19 | x21 | x23 | x24 | x25 | x7 | x9
  let mut v34: *mut [u8; 16]; // stack - 0x168 | stack - 0x3c8 | stack - 0x590 | stack - 0x5a8 | stack - 0x6a8 | stack - 0x6d0 | stack - 0x6f8 | x0 | x13 | x19 | x21 | x22 | x28
  let mut v35: *mut [u8; 16]; // stack - 0x3c0 | stack - 0x3d0 | stack - 0x628 | stack - 0x630 | stack - 0x6c0 | stack - 0x6e8 | x0 | x10 | x11 | x2 | x25 | x26 | x8 | x9
  let mut v36: *mut [u8; 16]; // x0 | x28
  let mut v37: *mut u64; // x0 | x24 | x9
  let mut v38: *mut i64; // stack - 0x6f0 | x0 | x11 | x21 | x23 | x26 | x9
  let mut v39: *mut [u8; 16]; // x0 | x19 | x27
  let mut v40: *mut [u8; 16]; // stack - 0x440 | stack - 0x698 | x0 | x10 | x11 | x8
  let mut v41: *mut u8; // x0
  let mut v42: *mut [u8; 16]; // stack - 0x158 | stack - 0x588 | stack - 0x590 | stack - 0x658 | stack - 0x688 | stack - 0x718 | x0 | x11 | x19 | x24 | x25 | x6 | x9
  let mut v43: *mut [u8; 16]; // stack - 0x588 | stack - 0x628 | stack - 0x630 | stack - 0x658 | tmp_ldxn | x0 | x19 | x20 | x21 | x8
  let mut v44: *mut [u8; 16]; // x8
  let mut v45: u64; // d0 | stack - 0x360 | x11 | x23 | x28 | x8 | x9
  let mut v46: *mut (); // stack - 0x6e8 | x0 | x23 | x25 | x8
  let mut v47: i64; // x1 | x8
  let mut v48: u8; // b8 | d8 | h8 | s8 | w9
  let mut v49: *mut [u8; 16]; // x10
  let mut v50: *mut [u8; 16]; // stack - 0x228 | stack - 0x598 | stack - 0x6c8 | stack - 0x6d0 | x0 | x10 | x19 | x21 | x27 | x9
  let mut v51: i64; // d0 | x10 | x19 | x20 | x8
  let mut v52: *mut [u8; 16]; // stack - 0x3c0 | stack - 0x3d0 | stack - 0x628 | stack - 0x630 | stack - 0x6c0 | tmp_ldxn | x0 | x22 | x26 | x27 | x28
  let mut v53: *mut [u8; 16]; // stack - 0x3d0 | stack - 0x5a8 | stack - 0x6a8 | stack - 0x6d0 | stack - 0x728 | x0 | x19 | x21 | x22 | x24 | x9
  let mut v54: *mut [u8; 16]; // stack - 0x628 | stack - 0x6e0 | x23 | x24 | x7
  let mut v55: *mut i64; // x21 | x23 | x26
  let mut v56: i64; // x24 | x25
  let mut v57: *mut [u8; 16]; // stack - 0x588 | stack - 0x628 | stack - 0x6b8 | x0 | x20 | x21 | x24
  let mut v58: *mut [u8; 16]; // stack - 0x588 | stack - 0x5a0 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x6e0 | x0 | x23 | x24 | x27 | x7
  let mut v59: u64; // d0 | x11 | x27
  let mut v60: u64; // d0 | d9 | q0 | x0 | x19 | x27 | x28 | x8
  let mut v61: u64; // stack - 0x678 | x10 | x28 | x8
  let mut v62: u8; // wzr
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: [u8; 16]; // d0 | q0 | q1 | stack - 0x610 | x1:x0
  let mut v65: [u8; 16]; // d0 | q0
  let mut v66: [u8; 16]; // d0 | q0
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: [u8; 16]; // d0 | q0
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: [u8; 16]; // d0 | q0
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: i64; // d0 | x0 | x27
  let mut v75: u64; // d0 | d1 | x2
  let mut v76: u64; // q1 | x3
  let mut v77: *mut [u8; 16]; // stack - 0x588 | stack - 0x738 | x13 | x24
  let mut v78: *mut [u8; 16]; // stack - 0x6e0 | x23 | x24 | x7
  let mut v79: *mut [u8; 16]; // stack - 0x5a0 | stack - 0x6b8 | stack - 0x6d8 | x21 | x24 | x27 | x28
  let mut v80: *mut [u8; 16]; // stack - 0x6d0 | x0 | x19 | x21 | x9
  let mut v81: *mut [u8; 16]; // stack - 0x228 | stack - 0x598 | stack - 0x6c8 | stack - 0x6d0 | x0 | x10 | x19 | x21 | x9
  let mut v82: *mut [u8; 16]; // stack - 0x6c0 | x26 | x8
  let mut v83: *mut [u8; 16]; // stack - 0x6b8 | x24 | x8
  let mut v84: *mut [u8; 16]; // stack - 0x6b0 | x8 | x9
  let mut v85: *mut [u8; 16]; // stack - 0x6a8 | x0 | x22 | x8
  let mut v86: i64; // stack - 0x6a0 | x10 | x13 | x8 | x9
  let mut v87: *mut [u8; 16]; // stack - 0x688 | x0 | x11 | x24 | x25 | x6 | x9
  let mut v88: *mut (); // stack - 0x680 | x12 | x8 | x9
  let mut v89: u64; // q0 | stack - 0x668 | x5
  let mut v90: *mut [u8; 16]; // q0 | stack - 0x588 | stack - 0x648 | x20
  let mut v91: *mut [u8; 16]; // q0 | stack - 0x630 | x19 | x25 | x26
  let mut v92: *mut [u8; 16]; // stack - 0x628 | x20 | x21 | x23 | x26 | x8 | x9
  let mut v93: i64; // d0 | stack - 0x620 | x9
  let mut v94: u8; // stack - 0x618 | w9
  let mut v95: [u8; 7]; // stack - 0x617
  let mut v96: u8; // stack - 0x610
  let mut v97: [u8; 7]; // stack - 0x60f
  let mut v98: u8; // stack - 0x608
  let mut v99: i32; // stack - 0x607 | w13
  let mut v100: [u8; 3]; // stack - 0x603
  let mut v101: u64; // stack - 0x5f8
  let mut v102: u64; // stack - 0x5f0
  let mut v103: i64; // stack - 0x5e8 | x1
  let mut v104: u64; // d0 | stack - 0x5e0
  let mut v105: u64; // q0 | stack - 0x5d8
  let mut v106: u64; // q1 | stack - 0x5c8
  let mut v107: u8; // stack - 0x5c0
  let mut v108: u8; // stack - 0x5bf | w9
  let mut v109: [u8; 6]; // stack - 0x5be
  let mut v110: u64; // q0 | stack - 0x5b8
  let mut v111: u16; // stack - 0x5b0
  let mut v112: u32; // stack - 0x5ae | w10
  let mut v113: u16; // stack - 0x5aa
  let mut v114: *mut [u8; 16]; // q0 | stack - 0x3c8 | stack - 0x588 | x19 | x20 | x24
  let mut v115: *mut [u8; 16]; // d1 | stack - 0x3c0 | stack - 0x580 | x9
  let mut v116: *mut [u8; 16]; // q1 | stack - 0x3b8 | stack - 0x578
  let mut v117: [u8; 16]; // d0 | d2 | q0 | q2 | ram 0x106fe7070 | stack - 0x568 | stack - 0x570
  let mut v118: [u8; 16]; // d3 | q0 | q1 | q3 | ram 0x106fe7078 | stack - 0x398 | stack - 0x560 | stack - 0x90
  let mut v119: u64; // d0 | stack - 0x390 | stack - 0x550
  let mut v120: u64; // d0 | q0 | ram 0x107bba518 | stack - 0x388 | stack - 0x548
  let mut v121: *mut [u8; 16]; // d1 | stack - 0x380 | stack - 0x540 | x0 | x25
  let mut v122: *mut [u8; 16]; // q1 | stack - 0x378 | stack - 0x538 | x9
  let mut v123: *mut u8; // d2 | stack - 0x530 | x8
  let mut v124: u64; // q0 | q2 | stack - 0x368 | stack - 0x528
  let mut v125: u64; // stack - 0x360 | stack - 0x520 | x10 | x8
  let mut v126: [u8; 7]; // stack - 0x4f7
  let mut v127: [u8; 5]; // stack - 0x4f0
  let mut v128: [u8; 3]; // stack - 0x4eb
  let mut v129: [u8; 5]; // stack - 0x4e8
  let mut v130: [u8; 16]; // d0 | q0 | stack - 0x4e0
  let mut v131: *mut [u8; 16]; // stack - 0x3b8 | stack - 0x4d0 | x8 | x9
  let mut v132: *mut [u8; 16]; // d0 | d1 | stack - 0x3d0 | stack - 0x4c0
  let mut v133: *mut [u8; 16]; // q0 | q1 | stack - 0x3c8 | stack - 0x4b8
  let mut v134: [u8; 16]; // d0 | q0 | q1 | stack - 0x4b0
  let mut v135: *mut [u8; 16]; // stack - 0x3b0 | stack - 0x4a0 | x10 | x8
  let mut v136: [u8; 16]; // d0 | q0 | stack - 0x490
  let mut v137: u64; // stack - 0x398 | stack - 0x480 | x11 | x9
  let mut v138: [u8; 16]; // d0 | q0 | stack - 0x470
  let mut v139: *mut [u8; 16]; // stack - 0x3b8 | stack - 0x460 | x11 | x8
  let mut v140: *mut [u8; 16]; // q0 | stack - 0x448
  let mut v141: *mut [u8; 16]; // d1 | stack - 0x3c0 | stack - 0x440 | stack - 0x698 | x10 | x8
  let mut v142: *mut [u8; 16]; // q1 | stack - 0x438
  let mut v143: *mut [u8; 16]; // d0 | d1 | stack - 0x3b0 | stack - 0x430 | stack - 0x6a8 | x0 | x22 | x27 | x8
  let mut v144: [u8; 16]; // d1 | q0 | ram 0x1099441e0 | stack - 0x428
  let mut v145: [u8; 16]; // d0 | q0 | q1 | ram 0x1099441f0 | stack - 0x390 | stack - 0x398 | stack - 0x410 | stack - 0x418
  let mut v146: u64; // q0 | stack - 0x388 | stack - 0x408 | x9
  let mut v147: *mut [u8; 16]; // d1 | d2 | stack - 0x380 | stack - 0x400
  let mut v148: *mut [u8; 16]; // q1 | q2 | stack - 0x378 | stack - 0x3f8
  let mut v149: i64; // stack - 0x370 | stack - 0x3f0 | x13 | x8
  let mut v150: [u8; 16]; // d0 | q0 | stack - 0x368 | stack - 0x3e0
  let mut v151: *mut [u8; 16]; // q0 | stack - 0x3c8 | x0 | x27 | x28
  let mut v152: *mut [u8; 16]; // d1 | stack - 0x3c0 | stack - 0x3d0 | stack - 0x628 | stack - 0x630 | stack - 0x6c0 | stack - 0x6e8 | x0 | x10 | x11 | x2 | x22 | x26 | x27 | x8 | x9
  let mut v153: *mut [u8; 16]; // q1 | stack - 0x3b8 | x8
  let mut v154: *mut [u8; 16]; // d0 | d1 | stack - 0x3b0 | stack - 0xa8 | x8
  let mut v155: *mut [u8; 16]; // q0 | q1 | stack - 0x3a8 | stack - 0x428 | stack - 0xa0
  let mut v156: *mut [u8; 16]; // d0 | stack - 0x3a0 | stack - 0x420 | stack - 0x98
  let mut v157: u64; // q0 | stack - 0x398 | stack - 0x418 | stack - 0x90 | x9
  let mut v158: u64; // d0 | q0 | stack - 0x388 | stack - 0x638
  let mut v159: i64; // d0 | stack - 0x370 | x8
  let mut v160: [u8; 16]; // q0 | stack - 0x360 | stack - 0x368 | x11 | x28 | x8 | x9
  let mut v161: *mut [u8; 16]; // d0 | stack - 0x358 | stack - 0x450
  let mut v162: *mut [u8; 16]; // stack - 0x350
  let mut v163: *mut [u8; 16]; // d1 | stack - 0x348 | stack - 0x440
  let mut v164: *mut [u8; 16]; // stack - 0x340
  let mut v165: *mut [u8; 16]; // d0 | stack - 0x338 | stack - 0x430
  let mut v166: u64; // q0 | stack - 0x330 | stack - 0x428
  let mut v167: u64; // d1 | stack - 0x328 | stack - 0x420
  let mut v168: u64; // q1 | stack - 0x320 | stack - 0x418
  let mut v169: u64; // d0 | stack - 0x318 | stack - 0x410
  let mut v170: u64; // q0 | stack - 0x310 | stack - 0x408
  let mut v171: *mut [u8; 16]; // d2 | stack - 0x308 | stack - 0x400
  let mut v172: *mut [u8; 16]; // q2 | stack - 0x300 | stack - 0x3f8
  let mut v173: i64; // stack - 0x2f8 | stack - 0x3f0 | x13
  let mut v174: i64; // d0 | stack - 0x2f0 | stack - 0x620
  let mut v175: u64; // q0 | stack - 0x2e8
  let mut v176: u64; // d1 | stack - 0x2e0
  let mut v177: u64; // q1 | stack - 0x2d8
  let mut v178: u64; // d0 | stack - 0x2d0
  let mut v179: u64; // q0 | stack - 0x2c8
  let mut v180: u64; // d1 | stack - 0x2c0
  let mut v181: u64; // q1 | stack - 0x2b8
  let mut v182: *mut [u8; 16]; // d0 | stack - 0x2b0 | stack - 0x590
  let mut v183: *mut [u8; 16]; // q0 | stack - 0x2a8 | stack - 0x588
  let mut v184: *mut [u8; 16]; // d1 | stack - 0x2a0 | stack - 0x580
  let mut v185: *mut [u8; 16]; // q1 | stack - 0x298 | stack - 0x578
  let mut v186: u64; // d2 | stack - 0x290 | stack - 0x570
  let mut v187: u64; // q2 | stack - 0x288 | stack - 0x568
  let mut v188: u64; // d3 | stack - 0x280 | stack - 0x560
  let mut v189: u64; // q3 | stack - 0x278 | stack - 0x558
  let mut v190: u64; // d0 | stack - 0x270 | stack - 0x550
  let mut v191: u64; // q0 | stack - 0x268 | stack - 0x548
  let mut v192: *mut [u8; 16]; // d1 | stack - 0x260 | stack - 0x540
  let mut v193: *mut [u8; 16]; // q1 | stack - 0x258 | stack - 0x538
  let mut v194: i64; // stack - 0x250
  let mut v195: u64; // q2 | stack - 0x248 | stack - 0x528
  let mut v196: u64; // stack - 0x240 | stack - 0x520 | x10
  let mut v197: *mut [u8; 16]; // stack - 0x238 | x0 | x24
  let mut v198: *mut [u8; 16]; // stack - 0x230 | x0 | x19 | x27
  let mut v199: *mut [u8; 16]; // stack - 0x228 | stack - 0x598 | stack - 0x6c8 | stack - 0x6d0 | x0 | x10 | x19 | x21 | x9
  let mut v200: *mut [u8; 16]; // stack - 0x220 | stack - 0x658 | x11
  let mut v201: *mut [u8; 16]; // d0 | stack - 0x218 | stack - 0x650
  let mut v202: *mut [u8; 16]; // q0 | stack - 0x210 | stack - 0x648
  let mut v203: *mut [u8; 16]; // stack - 0x208 | stack - 0x698 | x0 | x11
  let mut v204: *mut [u8; 16]; // stack - 0x200 | stack - 0x6e8 | x0 | x11 | x26 | x9
  let mut v205: *mut [u8; 16]; // stack - 0x1f8 | stack - 0x688 | x0 | x11 | x24 | x9
  let mut v206: *mut [u8; 16]; // stack - 0x1f0 | x0 | x28
  let mut v207: *mut [u8; 16]; // stack - 0x1e8 | stack - 0x3d0 | stack - 0x720 | x11 | x8
  let mut v208: u64; // d0 | stack - 0x1e0 | stack - 0x490
  let mut v209: u64; // q0 | stack - 0x1d8 | stack - 0x488
  let mut v210: u64; // stack - 0x1d0 | stack - 0x480 | x11
  let mut v211: u64; // d0 | stack - 0x1c8 | stack - 0x470
  let mut v212: u64; // q0 | stack - 0x1c0 | stack - 0x468
  let mut v213: *mut [u8; 16]; // stack - 0x1b8 | stack - 0x460 | x11
  let mut v214: *mut [u8; 16]; // stack - 0x1b0 | x0 | x26
  let mut v215: u64; // stack - 0x1a8
  let mut v216: *mut [u8; 16]; // stack - 0x1a0 | x0 | x25
  let mut v217: *mut (); // stack - 0x198 | stack - 0x680 | x12 | x8 | x9
  let mut v218: i64; // stack - 0x190 | stack - 0x6a0 | x10 | x13 | x8 | x9
  let mut v219: u64; // d0 | stack - 0x188 | stack - 0x3e0
  let mut v220: u64; // q0 | stack - 0x180 | stack - 0x3d8
  let mut v221: *mut i64; // d0 | stack - 0x178 | stack - 0x670
  let mut v222: u64; // q0 | stack - 0x170 | stack - 0x668
  let mut v223: *mut [u8; 16]; // stack - 0x168 | stack - 0x590 | stack - 0x6f8 | x13 | x28
  let mut v224: *mut [u8; 16]; // stack - 0x160 | stack - 0x588 | stack - 0x738 | x13 | x24
  let mut v225: *mut [u8; 16]; // stack - 0x158 | stack - 0x718 | x0 | x11 | x25
  let mut v226: *mut i64; // stack - 0x150 | stack - 0x6f0 | x0 | x11 | x9
  let mut v227: u64; // d0 | stack - 0x148
  let mut v228: [u8; 5]; // stack - 0x140 | stack - 0x4f0
  let mut v229: [u8; 3]; // stack - 0x13b | stack - 0x4eb
  let mut v230: [u8; 5]; // stack - 0x138 | stack - 0x4e8
  let mut v231: u8; // stack + 0x0 | stack - 0x133 | w8
  let mut v232: u64; // d0 | stack - 0x130 | stack - 0x600
  let mut v233: u64; // q0 | stack - 0x128 | stack - 0x5f8
  let mut v234: u64; // d1 | stack - 0x120 | stack - 0x5f0
  let mut v235: i64; // q1 | stack - 0x118 | stack - 0x5e8
  let mut v236: u64; // d0 | stack - 0x110 | stack - 0x5e0
  let mut v237: u64; // q0 | stack - 0x108 | stack - 0x5d8
  let mut v238: *mut i64; // d1 | stack - 0x100 | stack - 0x5d0
  let mut v239: u64; // q1 | stack - 0x5c8 | stack - 0xf8
  let mut v240: u64; // d0 | stack - 0xf0
  let mut v241: u64; // q0 | stack - 0x5b8 | stack - 0xe8
  let mut v242: u64; // stack - 0xe0 | x8 | x9
  let mut v243: u64; // stack - 0x90 | stack - 0xb0 | x10 | x8
  let mut v244: *mut [u8; 16]; // q0 | stack - 0x6a8 | stack - 0xa0 | x0 | x8
  let mut v245: *mut [u8; 16]; // stack - 0x628 | stack - 0x98 | x20 | x21
  let mut v246: u64; // stack - 0x90 | x8
  
  v40 = &mut a1[2];
  v43 = *(*v40 as *mut *mut [u8; 16]);
  v30 = *(*v43 as *mut i64);
  *(*v43 as *mut i64) = v30 + 1;
  v14 = a4;
  v89 = a5;
  if v30 < 0 {
    (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v52 = *(a2[1] as *mut *mut [u8; 16]);
  v42 = a6;
  v33 = a7;
  v16 = v43;
  if 0 <= (v52 as i64) {
    /* kuna: unstructured goto to label_106119458 */ panic!("kuna: unstructured goto to label_106119458");
  }
  v60 = 0;
  loop {
    v5._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,v52);
    a1 = SUB168(v5._0_16_,8);
    a0 = SUB168(v5._0_16_,0);
    v42 = a6;
    v33 = a7;
    v43 = v44;
// label_106119458:
    v30 = *(v43[0x30] as *mut i64);
    v51 = *(&mut v43[0x30][8] as *mut i64);
    v56 = *((v51 + 0x10) as *mut i64);
    v88 = *(&mut (*a2)[8] as *mut *mut ());
    if v52 == core::ptr::null_mut__ {
      v151 = 0x1 as *mut [u8; 16];
      /* kuna: unstructured goto to label_1061194b4 */ panic!("kuna: unstructured goto to label_1061194b4");
    }
    a6 = v42;
    a7 = v33;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v60 = 1;
    v151 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1) as *mut [u8; 16];
    if !(v151 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v151,v88,v52 as u64);
// label_1061194b4:
  v11 = v52;
  v152 = v52;
  (**((v51 + 0x30) as *mut *mut *const ()))(&mut v10,v30 + (v56 - 1 & 0xfffffffffffffff0) + 0x10,&mut v11);
  v43 = v114;
  v32 = v10;
  v87 = v42;
  if v10 != core::ptr::null_mut__ {
    if *(*a2 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,*(*a2 as *mut i64),1);
    }
    v18 = v32;
    v90 = v43;
    (**(&mut v43[1][8] as *mut *mut *const ()))(&mut v32[1][*(v43[1] as *mut i64) - 1 & 0xfffffffffffffff0]);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v12);
    v32 = &mut a1[2][8] as *mut [u8; 16];
    v43 = *(*v32 as *mut *mut [u8; 16]);
    v52 = v32;
    if *(v43[1] as *mut i64) != 0 {
      /* kuna: unstructured goto to label_10611accc */ panic!("kuna: unstructured goto to label_10611accc");
    }
    *(v43[1] as *mut u64) = 0xffffffffffffffff;
    v34 = &mut a1[3];
    v57 = *(*v34 as *mut *mut [u8; 16]);
    v11 = 0x109214228 as *mut [u8; 16];
    v151 = core::ptr::null_mut__;
    v152 = core::ptr::null_mut__;
    v153 = core::ptr::null_mut__;
    __RINvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB6_8Timeline21emit_worktree_changesINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB8_7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB8_(&mut v43[1][8],&mut v11);
    v45 = *(v43[1] as *mut i64) + 1;
    *(v43[1] as *mut u64) = v45;
    v50 = 0x7fffffffffffffff as *mut [u8; 16];
    v54 = v33;
    if 0x7fffffffffffffff <= v45 { // branch-flip
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109946590);
// label_106119d40:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1099466b0);
      v53 = v34;
      v58 = v57;
      v35 = v32;
    }
    else {
      v86 = *(&mut v43[0x46][8] as *mut i64);
      v88 = *(v43[0x46] as *mut *mut ());
      v5._0_16_ = *(&mut v43[10][8] as *mut [u8; 16]);
      v64._0_16_ = *(&mut v43[0xb][8] as *mut [u8; 16]);
      v95 = SUB167(v5._0_16_,9);
      v94 = SUB161(v5._0_16_,8);
      v93 = SUB168(v5._0_16_,0);
      v100 = SUB163(v64._0_16_,0xd);
      v99 = SUB164(v64._0_16_,9);
      v98 = SUB161(v64._0_16_,8);
      v97 = SUB167(v64._0_16_,1);
      v96 = SUB161(v64._0_16_,0);
      __RNvMsj_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_26WorktreeMountConfiguration3new(&mut v13,a3,&mut v14,v42,v33);
      if 0x7fffffffffffffff <= *(v43[1] as *mut u64) {
        /* kuna: unstructured goto to label_106119d40 */ panic!("kuna: unstructured goto to label_106119d40");
      }
      v52 = v92;
      v35 = v91;
      v84 = &mut v43[1][8] as *mut [u8; 16];
      *(v43[1] as *mut u64) = *(v43[1] as *mut u64) + 1;
      v53 = *(v43[0x41] as *mut *mut [u8; 16]);
      v58 = *(&mut v43[0x41][8] as *mut *mut [u8; 16]);
      v45 = *(*v53 as *mut u64);
      *(*v53 as *mut u64) = v45 + 1;
      if (0xffffffffffffffff <= v45 || (v45 = *(*v58 as *mut u64), *(*v58 as *mut u64) = v45 + 1, 0xffffffffffffffff <= v45)) {
        (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
        return;
      }
      *(v43[1] as *mut i64) = *(v43[1] as *mut i64) + -1;
      v50 = &mut v15 as *mut [u8; 16];
      v15 = v53;
      v19 = v58;
      v31 = __RNvMs16_NtCs3D23YHuNlAj_7deltadb6clientNtB6_18WorktreeMountCache11get_running(v53,v91,v92) as *mut [u8; 16];
      if v31 != core::ptr::null_mut__ {
        v43 = 0x8000000000000006 as *mut [u8; 16];
        v11 = v31;
        if (*(v31[8] as *mut i64) == *(*a1 as *mut i64) && (v31[8][8] == (*a1)[8])) {
          if v31[8][8] != b'\0' { // branch-flip
            if !(*(&mut v31[9][1] as *mut i64) != *(&mut a1[1][1] as *mut i64) || *(&mut v31[8][9] as *mut i64) != *(&mut (*a1)[9] as *mut i64)) {
// label_1061199e8:
              if ((!(*(v31[0x18] as *mut i64) != v86 || *(&mut v31[0x17][8] as *mut *mut ()) != v88) && (*(v31[10] as *mut i64) == v93)) && (v31[10][8] == v94)) {
                if v31[10][8] != b'\0' { // branch-flip
                  if !(*(&mut v31[0xb][1] as *mut i64) != CONCAT17(v98,v97) || *(&mut v31[10][9] as *mut i64) != CONCAT17(v96,v95)) {
// label_106119c3c:
                    if __RNvMsj_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_26WorktreeMountConfiguration7matches(&mut v31[2][8],&mut v13) != 0 {
                      if *(v31[0x1d] as *mut i64) != 0 {
// label_10611ad84:
                        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109937f48);
// label_10611ad90:
                        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109946268);
// label_10611ad9c:
                        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109946250);
// label_10611ada8:
                        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_a_newly_constructed_mount_owns_its_error_streamrepository_index_exceeds_SQLite_integer_rangeINSERT_OR_REPLACE_INTO_app_repositories_n__________id__repository_index__state__n_________VALUES__________SELECT_id__repository_index__state_n_________FROM_app_repositories_n_________ORDER_BY_repository_indexidinvalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x2f,0x1099469e0);
                        v35 = v52;
// label_10611adc0:
                        v42 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35) as *mut [u8; 16];
// label_10611adcc:
                        if v10 != core::ptr::null_mut__ {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v10,1);
                        }
// label_10611ade4:
                        v10 = v42;
                        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_serializing_a_stub_s_state_cannot_failmanaged_git_repositories_are_unavailablean_attached_user_checkout_must_be_registeredmanaged_repositorieshistory_checkpoint_blob_does_not_match_its_content_addressclient_clock_actor_id_should_be_a_UUIDhistory_deltas_must_contain_at_least_one_payloadhistory_delta_serialization_failedcoalescible_unsaved_delta_existsbuffer_space_exhausted__sending_this_messages_would_overflow_the_stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finisheda_newly_constructed_mount_owns_its_error_streamrepository_index_exceeds_SQLite_integer_rangeINSERT_OR_REPLACE_INTO_app_repositories_n__________id__repository_index__state__n_________VALUES__________SELECT_id__repository_index__state_n_________FROM_app_repositories_n_________ORDER_BY_repository_indexidinvalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x26,&mut v10,0x109945f08,0x109946650);
                        v57 = v43;
                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v58); // return-dupe
                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v57); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                      }
                      v2 = *(&mut v31[0x1d][8] as *mut u32);
                      v60 = *(v31[0x1e] as *mut u64);
                      *(v31[0x1d] as *mut u64) = 0;
                      *(&mut v31[0x1d][8] as *mut u64) = 0;
                      if v2 & 1 == 0 {
                        v60 = __RNvNtCs3D23YHuNlAj_7deltadb8worktree19closed_mount_errors();
                      }
                      *((*a0 as i64 + 8) as *mut *mut [u8; 16]) = v31;
                      *(a0[1] as *mut u64) = v60;
                      *(*a0 as *mut u64) = 0xffffffffffffffff;
                      v30 = *(*v53 as *mut i64) + -1;
                      *(*v53 as *mut i64) = v30;
                      if v30 != 0 { // branch-flip
                        v30 = *(*v58 as *mut i64) + -1;
                        *(*v58 as *mut i64) = v30;
                      }
                      else {
                        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufINtB5_4WeakNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountEINtNtBI_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB36_(&mut v15);
                        v30 = *(*v58 as *mut i64) + -1;
                        *(*v58 as *mut i64) = v30;
                      }
                      if v30 == 0 {
                        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs5msrwDcjMdD_5watch8snapshot6SenderuEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v19);
                      }
                      if v13 != 0xffffffffffffffff {
                        if v13 != 0 {
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v13,1);
                        }
                      }
                      if v17 != core::ptr::null_mut__ {
                        v30 = *v17;
                        *v17 = v30 + -1;
                        LORelease();
                        if v30 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&mut v17);
                        }
                      }
                      v4 = 1;
                      /* kuna: unstructured goto to label_106119fec */ panic!("kuna: unstructured goto to label_106119fec");
                    }
                    v43 = 0x8000000000000008 as *mut [u8; 16];
                    v50 = &mut v15 as *mut [u8; 16];
                  }
                }
                else if (*(&mut v31[10][9] as *mut i64) == CONCAT17(v96,v95) && *(&mut v31[0xb][1] as *mut i64) == CONCAT17(v98,v97)) && *(&mut v31[0xb][9] as *mut i32) == v99 {
                  /* kuna: unstructured goto to label_106119c3c */ panic!("kuna: unstructured goto to label_106119c3c");
                }
              }
            }
          }
          else if (*(&mut v31[8][9] as *mut i64) == *(&mut (*a1)[9] as *mut i64) && *(&mut v31[9][1] as *mut i64) == *(&mut a1[1][1] as *mut i64)) && *(&mut v31[9][9] as *mut i32) == *(&mut a1[1][9] as *mut i32) {
            /* kuna: unstructured goto to label_1061199e8 */ panic!("kuna: unstructured goto to label_1061199e8");
          }
        }
// label_10611974c:
        v5._8_8_ = v91 as u64;
        v5._0_8_ = v12;
        a0[1] = v5._0_16_;
        *(a0[2] as *mut *mut [u8; 16]) = v92;
        *(*a0 as *mut u64) = 2;
        *((*a0 as i64 + 8) as *mut *mut [u8; 16]) = v43;
        v30 = *(*v31 as *mut i64) + -1;
        *(*v31 as *mut i64) = v30;
        if v30 != 0 { // branch-flip
          v30 = *(*v53 as *mut i64) + -1;
          *(*v53 as *mut i64) = v30;
          if v30 != 0 {
            /* kuna: unstructured goto to label_106119788 */ panic!("kuna: unstructured goto to label_106119788");
          }
// label_1061197c0:
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufINtB5_4WeakNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountEINtNtBI_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB36_(&mut v15);
          v30 = *(*v58 as *mut i64) + -1;
          *(*v58 as *mut i64) = v30;
        }
        else {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&mut v11);
          v30 = *(*v53 as *mut i64) + -1;
          *(*v53 as *mut i64) = v30;
          if v30 == 0 {
            /* kuna: unstructured goto to label_1061197c0 */ panic!("kuna: unstructured goto to label_1061197c0");
          }
// label_106119788:
          v30 = *(*v58 as *mut i64) + -1;
          *(*v58 as *mut i64) = v30;
        }
        if v30 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs5msrwDcjMdD_5watch8snapshot6SenderuEEE9drop_slowCs3D23YHuNlAj_7deltadb((*v50 as i64 + 8) as *mut *mut [u8; 16]);
        }
        if v13 != 0xffffffffffffffff {
          if v13 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v13,1);
          }
        }
        if v17 != core::ptr::null_mut__ {
          v30 = *v17;
          *v17 = v30 + -1;
          LORelease();
          if v30 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&mut v17);
          }
        }
        if (v103 != -1 && (v103 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v103,1);
        }
        v4 = 1;
        /* kuna: unstructured goto to label_106119844 */ panic!("kuna: unstructured goto to label_106119844");
      }
      if (v52 as i64) <= -1 {
        v60 = 0;
// label_10611973c:
        v31 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,v52) as *mut [u8; 16];
        /* kuna: unstructured goto to label_10611974c */ panic!("kuna: unstructured goto to label_10611974c");
      }
      v50 = 0x1 as *mut [u8; 16];
      if v52 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v60 = 1;
        v81 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1) as *mut [u8; 16];
        if v81 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611973c */ panic!("kuna: unstructured goto to label_10611973c");
        }
        memcpy(v81,v35,v52 as u64);
      }
      else {
        v81 = 0x1 as *mut [u8; 16];
      }
      v42 = v16;
      v35 = v52;
      v82 = v32;
      v83 = v57;
      v85 = v34;
      if v16[0x50][8] == b'\0' {
        v16[0x50][8] = 0x1;
        v30 = *(&mut v16[0x52][8] as *mut i64);
        /* kuna: unstructured goto to label_106119a74 */ panic!("kuna: unstructured goto to label_106119a74");
      }
    }
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v42[0x50][8]);
    v30 = *(&mut v42[0x52][8] as *mut i64);
// label_106119a74:
    v32 = v53;
    v79 = v58;
    v80 = a0;
    if v30 == 0 {
      v52 = *(v42[0x53] as *mut *mut [u8; 16]);
      *(v42[0x53] as *mut *mut u8) = &mut (*v52)[1];
      /* kuna: unstructured goto to label_106119d70 */ panic!("kuna: unstructured goto to label_106119d70");
    }
    v11 = core::ptr::null_mut__;
    __RINvXs1h_NtCs82bWklYMk3w_3std4pathNtB7_4PathNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECs3D23YHuNlAj_7deltadb(v81,v35,&mut v11);
    v50 = core::ptr::null_mut__;
    v59 = *(&mut v42[0x51][8] as *mut u64);
    v30 = *(v42[0x51] as *mut i64);
    v48 = ((v11 as u64) >> 0x39) as u8;
    v61 = v11 as u64 & v59;
    v60 = *((v30 + v61) as *mut u64);
    v45 = CONCAT17(-(((v60 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v60 as u64) >> 8) as u8 == v48),-(v60 as u8 == v48))))))));
    v34 = a0;
    loop {
      v45 &= 0x8080808080808080;
      if v45 != 0 {
        loop {
          v3 = (v45 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v45 >> 7 & 0xff00ff00ff00ff) << 8;
          v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
          v51 = v30 + (v61 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v59) * -0x20;
          v75 = *((v51 + -0x18) as *mut u64);
          v76 = *((v51 + -0x10) as *mut u64);
          v78 = v33;
          if __RNvXsn_NtCsbDOmPPY3Dh7_4path8abs_pathNtB5_10AbsPathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v81,v35,v75,v76) & 1 != 0 {
            v41 = &mut v42[0x50][8];
            if *v41 != 0x1 {
              /* kuna: unstructured goto to label_10611ad20 */ panic!("kuna: unstructured goto to label_10611ad20");
            }
            *v41 = v62;
            v50 = a0;
            if v35 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_106119b78 */ panic!("kuna: unstructured goto to label_106119b78");
            }
            /* kuna: unstructured goto to label_106119b6c */ panic!("kuna: unstructured goto to label_106119b6c");
          }
          v45 = v45 - 1 & v45;
          v34 = v53;
          if !(v45 != 0) {
            break;
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(((v60 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v60 as u64) >> 8) as u8 == 0xff),-(v60 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v50 = (*v50 as i64 + 8) as *mut [u8; 16];
      v61 = *v50 as i64 + v61 & v59;
      v60 = *((v30 + v61) as *mut u64);
      v45 = CONCAT17(-(((v60 as u64) >> 0x38) as u8 == v48),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == v48),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == v48),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == v48),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == v48),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == v48),CONCAT11(-(((v60 as u64) >> 8) as u8 == v48),-(v60 as u8 == v48))))))));
    }
    loop {
      v52 = *(v42[0x53] as *mut *mut [u8; 16]);
      *(v42[0x53] as *mut *mut u8) = &mut (*v52)[1];
      a0 = v34;
      v54 = v33;
// label_106119d70:
      if v35 != core::ptr::null_mut__ { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,1) as *mut [u8; 16];
        if v33 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611adc0 */ panic!("kuna: unstructured goto to label_10611adc0");
        }
        v151 = v33;
        v11 = v35;
        memcpy(v33,v81,v35 as u64);
        v152 = v35;
      }
      else {
        v11 = core::ptr::null_mut__;
        v151 = 0x1 as *mut [u8; 16];
        v152 = core::ptr::null_mut__;
      }
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufNtNtCs3D23YHuNlAj_7deltadb6client23MountedDirectoryClaimIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1z_(&mut v42[0x51],&mut v11,v52);
      v30 = *(*v42 as *mut i64);
      *(*v42 as *mut i64) = v30 + 1;
      if v30 < 0 {
        (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
      if v33 == core::ptr::null_mut__ {
        v41 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40) as *mut u8;
// label_10611a028:
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v41,0);
        a2 = *(*v87 as *mut *mut [u8; 16]);
        v33 = v50;
        if a2 == 0xffffffffffffffff as *mut [u8; 16] {
          /* kuna: unstructured goto to label_10611a044 */ panic!("kuna: unstructured goto to label_10611a044");
        }
// label_106119e2c:
        v52 = *(v87[1] as *mut *mut [u8; 16]);
        v50 = v33;
        v42 = v87;
        v20 = v33;
        if 0 <= (v52 as i64) {
          /* kuna: unstructured goto to label_106119e44 */ panic!("kuna: unstructured goto to label_106119e44");
        }
        v42 = core::ptr::null_mut__;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v52);
          v50 = v33;
// label_106119e44:
          v46 = *(&mut (*v42)[8] as *mut *mut ());
          v33 = *(v16[0x30] as *mut *mut [u8; 16]);
          a0 = *(&mut v16[0x30][8] as *mut *mut [u8; 16]);
          v30 = *(a0[1] as *mut i64);
          if v52 == core::ptr::null_mut__ {
            v34 = 0x1 as *mut [u8; 16];
            /* kuna: unstructured goto to label_106119e98 */ panic!("kuna: unstructured goto to label_106119e98");
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v42 = 0x1 as *mut [u8; 16];
          v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1) as *mut [u8; 16];
          if !(v34 == core::ptr::null_mut__) {
            break;
          }
        }
        memcpy(v34,v46,v52 as u64);
        v42 = v87;
// label_106119e98:
        v11 = v52;
        v151 = v34;
        v152 = v52;
        (**(a0[3] as *mut *mut *const ()))(&mut v10,v33[1] as i64 + (v30 - 1 & 0xfffffffffffffff0),&mut v11);
        v58 = v114;
        v34 = v10;
        if v10 != core::ptr::null_mut__ {
          v77 = v114;
          if a2 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,a2,1);
          }
          v52 = a2;
          /* kuna: unstructured goto to label_10611a048 */ panic!("kuna: unstructured goto to label_10611a048");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        v81 = v50;
        if v33 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611acd8 */ panic!("kuna: unstructured goto to label_10611acd8");
        }
        v65._8_8_ = 1;
        v65._0_8_ = 1;
        *v33 = v65._0_16_;
        *(v33[1] as *mut *mut [u8; 16]) = v58;
        *(*v80 as *mut u64) = 2;
        *((*v80 as i64 + 8) as *mut *mut [u8; 16]) = a2;
        *(v80[1] as *mut *mut ()) = v46;
        *(&mut v80[1][8] as *mut *mut [u8; 16]) = v52;
        *(v80[2] as *mut *mut [u8; 16]) = v33;
        v43 = *(*v50 as *mut *mut [u8; 16]);
        *(*v50 as *mut *mut [u8; 16]) = &mut v43[-1][0xf] as *mut [u8; 16];
        LORelease();
        if v43 == 0x1 as *mut [u8; 16] {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client26MountedDirectoryClaimInnerE9drop_slowBK_(&mut v20);
        }
        v4 = 0;
        /* kuna: unstructured goto to label_106119f54 */ panic!("kuna: unstructured goto to label_106119f54");
      }
      v64._8_8_ = 1;
      v64._0_8_ = 1;
      *v33 = v64._0_16_;
      *(v33[1] as *mut *mut [u8; 16]) = v35;
      *((v33[1] as i64 + 8) as *mut *mut [u8; 16]) = v81;
      *(v33[2] as *mut *mut [u8; 16]) = v35;
      *((v33[2] as i64 + 8) as *mut *mut [u8; 16]) = v42;
      *(v33[3] as *mut *mut [u8; 16]) = v52;
      *((v33[3] as i64 + 8) as *mut u8) = 0;
      v41 = &mut v42[0x50][8];
      v50 = v33;
      if *v41 != 0x1 {
        /* kuna: unstructured goto to label_10611a028 */ panic!("kuna: unstructured goto to label_10611a028");
      }
      *v41 = v62;
      a2 = *(*v87 as *mut *mut [u8; 16]);
      if a2 != 0xffffffffffffffff as *mut [u8; 16] {
        /* kuna: unstructured goto to label_106119e2c */ panic!("kuna: unstructured goto to label_106119e2c");
      }
// label_10611a044:
      v34 = core::ptr::null_mut__;
      v52 = a2;
      v20 = v50;
// label_10611a048:
      if *(v43[1] as *mut i64) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109946668);
// label_10611ad48:
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_worktree_should_exist_in_snapshot__empty_path_,0x21,0x109937e88);
// label_10611ad60:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_10611ad6c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
        v57 = v43;
// label_10611ad78:
        v43 = v57;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x228);
        /* kuna: unstructured goto to label_10611ad84 */ panic!("kuna: unstructured goto to label_10611ad84");
      }
      *(v43[1] as *mut u64) = 0xffffffffffffffff;
      v151 = SUB168(*a1,8);
      v11 = SUB168(*a1,0);
      v153 = SUB168(a1[1],8);
      v152 = SUB168(a1[1],0);
      v10 = core::ptr::null_mut__;
      v114 = 0x1 as *mut [u8; 16];
      v115 = core::ptr::null_mut__;
      v42 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(&mut v11,&mut v10) as *mut [u8; 16];
      if v42 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10611adcc */ panic!("kuna: unstructured goto to label_10611adcc");
      }
      v42 = v114;
      if v10 == 0xffffffffffffffff as *mut [u8; 16] {
        /* kuna: unstructured goto to label_10611ade4 */ panic!("kuna: unstructured goto to label_10611ade4");
      }
      __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v21,&mut v10);
      v23._0_8_ = *(v43[0x46] as *mut [u8; 8]);
      v158 = *(&mut v43[0x46][8] as *mut u64);
      v151 = SUB168(*(&mut v43[10][8] as *mut [u8; 16]),8);
      v11 = SUB168(*(&mut v43[10][8] as *mut [u8; 16]),0);
      v153 = SUB168(*(&mut v43[0xb][8] as *mut [u8; 16]),8);
      v152 = SUB168(*(&mut v43[0xb][8] as *mut [u8; 16]),0);
      v45 = *(&mut v43[0x28][8] as *mut u64);
      a2 = *(v43[0x28] as *mut *mut [u8; 16]);
      if *(v43[0x2a] as *mut u64) <= 1 {
        v45 = *(v43[0x2a] as *mut u64);
        a2 = &mut v43[0x28];
      }
      v58 = (v45 << 5) as *mut [u8; 16];
      if 2 <= v45 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,8) as *mut [u8; 16];
        v57 = v43;
        if v42 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v58);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v57);
        }
        memcpy(v42,a2,v58 as u64);
        v160._8_8_ = v45;
        v22[0] = v42;
        v30 = 8;
      }
      else {
        memcpy(v22,a2,v58 as u64);
        v30 = 0x20;
      }
      *((*(v22 as *mut [u8; 16]) as i64 + v30) as *mut u64) = v45;
      v154 = v21;
      v155 = v244;
      v157 = v246;
      v156 = v245;
      if 4 <= dat_109a3e0f8 {
        v24 = v23 as *mut [u8; 16];
        v140 = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v141 = &mut v11 as *mut [u8; 16];
        v142 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v144._0_8_ = __RNvXs1w_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
        v8._8_8_ = 0;
        v8._0_8_ = v25._8_8_;
        v25._0_16_ = v8._0_16_ << 0x40;
        v119 = 0xf;
        v122 = &mut v24 as *mut *mut [u8; 16];
        v121 = 0x10938433a as *mut [u8; 16];
        v10 = core::ptr::null_mut__;
        v114 = 0x109214bec as *mut [u8; 16];
        v115 = dat_106fe7060 as *mut [u8; 16];
        v116 = dat_106fe7068 as *mut [u8; 16];
        v117._8_8_ = dat_106fe7070;
        v117._0_8_ = _crates_deltadb_src_client_rs_ as u64;
        v118._8_8_ = 0x109214bec;
        v118._0_8_ = dat_106fe7078;
        v120 = dat_107bba518;
        v123 = v25;
        v124 = 0x10994cbb0;
        v143 = v22 as *mut [u8; 16];
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v26,&mut v10);
      }
      v119 = v23._0_8_;
      v120 = v158;
      v121 = v22[0];
      v122 = v22[1];
      v123 = v159 as *mut u8;
      v124 = v160._0_8_;
      v125 = v160._8_8_;
      v10 = v11;
      v114 = v151;
      v115 = v152;
      v116 = v153;
      v117._8_8_ = v155 as u64;
      v117._0_8_ = v154 as u64;
      v118._8_8_ = v157;
      v118._0_8_ = v156 as u64;
      *(v43[1] as *mut i64) = *(v43[1] as *mut i64) + 1;
      v30 = **(v16[0x2e] as *mut *mut i64);
      **(v16[0x2e] as *mut *mut i64) = v30 + 1;
      if v30 < 0 {
        (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
        return;
      }
      v5._0_16_ = v16[0x2e];
      v29._0_16_ = v5._0_16_;
      if v108 != 0x2 { // branch-flip
        v6._6_8_ = v110;
        v6._0_6_ = v109;
        v6._14_2_ = v111;
        *((&mut v27 as u64 | 1) as *mut [u8; 16]) = v6._0_16_;
        *(((&mut v27 as u64 | 1) as *mut [u8; 16])[1] as *mut u32) = v112;
        v27 = v108;
      }
      else {
        __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4();
        v27 = 0x1;
      }
      v64._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtNtCs3D23YHuNlAj_7deltadb8worktree18WorktreeMountErrorEBS_();
      v33 = SUB168(v64._0_16_,0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x90,8) as *mut [u8; 16];
      v42 = v33;
      v81 = v50;
      if v35 != core::ptr::null_mut__ {
        v66._8_8_ = 1;
        v66._0_8_ = 1;
        *v35 = v66._0_16_;
        v35[1] = dat_10776b530;
        *(v35[6] as *mut u64) = 0;
        *(&mut v35[7][8] as *mut u64) = 0;
        *(v35[8] as *mut u64) = 0;
        *(v35[7] as *mut u64) = 0;
        v35[8][8] = 0;
        v30 = *(*v35 as *mut i64);
        *(*v35 as *mut i64) = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut [u8; 16];
        if v31 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611acfc */ panic!("kuna: unstructured goto to label_10611acfc");
        }
        v67._8_8_ = 1;
        v67._0_8_ = 1;
        *v31 = v67._0_16_;
        *(&mut v31[3][8] as *mut u64) = 0;
        *(v31[4] as *mut u64) = 0;
        *(v31[3] as *mut u64) = 0;
        v31[4][8] = 0;
        *(&mut v31[1][8] as *mut u64) = 0;
        *(v31[2] as *mut u64) = 0;
        *(v31[1] as *mut u64) = 0;
        v30 = *(*v31 as *mut i64);
        *(*v31 as *mut i64) = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut [u8; 16];
        if v36 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ad08 */ panic!("kuna: unstructured goto to label_10611ad08");
        }
        v87 = v31;
        v68._8_8_ = 1;
        v68._0_8_ = 1;
        *v36 = v68._0_16_;
        *(&mut v36[4][8] as *mut u64) = 0;
        *(v36[6] as *mut u64) = 0;
        *(&mut v36[6][8] as *mut u64) = 0;
        *(&mut v36[5][8] as *mut u64) = 0;
        v36[7][0] = 0;
        *(v36[1] as *mut u64) = 0;
        *(&mut v36[1][8] as *mut u64) = 0;
        v30 = *(*v36 as *mut i64);
        *(*v36 as *mut i64) = v30 + 1;
        if 0 > v30 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        v42 = &mut v11 as *mut [u8; 16];
        __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v11);
        v9 = v11;
        v130._8_8_ = v152 as u64;
        v130._0_8_ = v151 as u64;
        v131 = v153;
        __RNvNtCs3D23YHuNlAj_7deltadb8worktree13fence_channel(&mut v11);
        v134._8_8_ = v153 as u64;
        v134._0_8_ = v152 as u64;
        v132 = v11;
        v133 = v151;
        v135 = v154;
        v136._8_8_ = v156 as u64;
        v136._0_8_ = v155 as u64;
        v137 = v157;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
        v53 = a0;
        if v37 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ad14 */ panic!("kuna: unstructured goto to label_10611ad14");
        }
        *v37 = 0;
        v37[6] = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
        a2 = v35;
        if v38 == core::ptr::null_mut__ {
// label_10611ace4:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
          /* kuna: unstructured goto to label_10611acf0 */ panic!("kuna: unstructured goto to label_10611acf0");
        }
        *v38 = 1;
        v38[1] = 1;
        v38[2] = v37 as i64;
        v38[3] = v37 as i64;
        *(&mut v38[4] as *mut [u8; 16]) = dat_10774e610;
        v38[6] = 0;
        v38[8] = 0;
        v30 = *v38;
        *v38 = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        v24 = 0xffffffffffffffff as *mut [u8; 16];
        __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(&mut v11,&mut v24);
        v53 = v11;
        v138._8_8_ = v152 as u64;
        v138._0_8_ = v151 as u64;
        v139 = v153;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        if v52 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ace4 */ panic!("kuna: unstructured goto to label_10611ace4");
        }
        v69._8_8_ = 1;
        v69._0_8_ = 1;
        *v52 = v69._0_16_;
        *(v52[1] as *mut u64) = 0;
        *(&mut v52[1][8] as *mut u64) = 0;
        *(v52[3] as *mut u64) = 0;
        *(&mut v52[3][8] as *mut u64) = 0;
        *(&mut v52[2][8] as *mut u64) = 0;
        *(v52[4] as *mut u16) = 0;
        v30 = *(*v52 as *mut i64);
        *(*v52 as *mut i64) = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        a2 = v52;
        if v58 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ace4 */ panic!("kuna: unstructured goto to label_10611ace4");
        }
        v70._8_8_ = 1;
        v70._0_8_ = 1;
        *v58 = v70._0_16_;
        *(v58[1] as *mut u64) = 0;
        *(&mut v58[1][8] as *mut u64) = 0;
        *(v58[3] as *mut u64) = 0;
        *(&mut v58[3][8] as *mut u64) = 0;
        *(&mut v58[2][8] as *mut u64) = 0;
        v58[4][0] = 0;
        v30 = *(*v58 as *mut i64);
        *(*v58 as *mut i64) = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        if *(v43[1] as *mut i64) != 0 {
// label_10611accc:
          __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109944200);
          a2 = v52;
// label_10611acd8:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
          /* kuna: unstructured goto to label_10611ace4 */ panic!("kuna: unstructured goto to label_10611ace4");
        }
        v24 = &mut v83[1];
        *(v43[1] as *mut u64) = 0xffffffffffffffff;
        v146 = *(&mut v43[5][8] as *mut u64);
        v140 = v84 as *mut *const ();
        v142 = v82 as *mut *const ();
        v144._0_16_ = dat_1099441e0;
        v145._0_16_ = dat_1099441f0;
        v143 = v85;
        v147 = core::ptr::null_mut__;
        v141 = v40;
        __RNvMs6_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8Worktree8git_head(&mut v11,a1,&mut v24);
        v30 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1d_16WorktreeSnapshotNtNtB8_9allocator12ArcAllocatorNtB1d_12WorktreeFileEB2k_E3getB1b_EB1f_(*(&mut v43[0x27][8] as *mut u64),a1);
        if v30 == 0 {
          /* kuna: unstructured goto to label_10611ad48 */ panic!("kuna: unstructured goto to label_10611ad48");
        }
        v160._0_16_ = *((v30 + 0x1b0) as *mut [u8; 16]);
        v21 = 0x109214228 as *mut [u8; 16];
        v244 = core::ptr::null_mut__;
        v245 = core::ptr::null_mut__;
        v246 = 0;
        __RINvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB6_8Timeline21emit_worktree_changesINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtB8_7history10WorktreeIdINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEB8_(&mut v43[1][8],&mut v21);
        v57 = v92;
        v60 = 0;
        *(v43[1] as *mut i64) = *(v43[1] as *mut i64) + 1;
        v146 = v158;
        v147 = v22[0];
        v148 = v22[1];
        v149 = v159;
        v24 = v11;
        v140 = v151 as *mut *const ();
        v141 = v152;
        v142 = v153 as *mut *const ();
        v143 = v154;
        v144._8_8_ = v156 as u64;
        v144._0_8_ = v155 as u64;
        v145._8_8_ = v23._0_8_;
        v145._0_8_ = v157;
        v150._0_16_ = v160._0_16_;
        if 0 <= (v92 as i64) {
          /* kuna: unstructured goto to label_10611a5c0 */ panic!("kuna: unstructured goto to label_10611a5c0");
        }
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,v57);
// label_10611a5c0:
          v43 = v91;
          if v57 == core::ptr::null_mut__ {
            v85 = 0x1 as *mut [u8; 16];
            /* kuna: unstructured goto to label_10611a5fc */ panic!("kuna: unstructured goto to label_10611a5fc");
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v60 = 1;
          v85 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut [u8; 16];
          if !(v85 == core::ptr::null_mut__) {
            break;
          }
        }
        memcpy(v85,v43,v57 as u64);
// label_10611a5fc:
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        v43 = v57;
        if v39 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611acd8 */ panic!("kuna: unstructured goto to label_10611acd8");
        }
        v71._8_8_ = 1;
        v71._0_8_ = 1;
        *v39 = v71._0_16_;
        v39[1][0] = 1;
        v30 = *(*v39 as *mut i64);
        *(*v39 as *mut i64) = v30 + 1;
        if (v30 < 0 || (v30 = *(*v50 as *mut i64), *(*v50 as *mut i64) = v30 + 1, v30 < 0)) {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
        if v40 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ad60 */ panic!("kuna: unstructured goto to label_10611ad60");
        }
        v72._8_8_ = 1;
        v72._0_8_ = 1;
        *v40 = v72._0_16_;
        v40[1][0] = 0;
        *(&mut v40[1][8] as *mut u64) = 0;
        *(v40[2] as *mut u64) = 8;
        *(&mut v40[2][8] as *mut u64) = 0;
        v30 = *(*v40 as *mut i64);
        *(*v40 as *mut i64) = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
        if v42 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ad6c */ panic!("kuna: unstructured goto to label_10611ad6c");
        }
        v73._8_8_ = 1;
        v73._0_8_ = 1;
        *v42 = v73._0_16_;
        *(v42[1] as *mut u64) = 0;
        *(&mut v42[1][8] as *mut u64) = 0;
        v30 = *(*v42 as *mut i64);
        *(*v42 as *mut i64) = v30 + 1;
        if v30 < 0 {
          (*(SoftwareBreakpoint(1,0x10611accc) as *mut *const ()))();
          return;
        }
        v30 = *(*v54 as *mut i64);
        v198 = v39;
        v219 = v150._0_8_;
        v220 = v150._8_8_;
        v201 = v18;
        v202 = v90;
        v217 = v88;
        v218 = v86;
        v175 = CONCAT71(v95,v94);
        v176 = CONCAT71(v97,v96);
        v177 = CONCAT35(v100,CONCAT41(v99,v98));
        v174 = v93;
        v178 = *(*a1 as *mut u64);
        v179 = *(&mut (*a1)[8] as *mut u64);
        v180 = *(a1[1] as *mut u64);
        v181 = *(&mut a1[1][8] as *mut u64);
        v158 = v12;
        v22[0] = v91;
        v221 = v14;
        v222 = v89;
        v159 = *a3;
        v160._0_16_ = *(&mut a3[1] as *mut [u8; 16]);
        v224 = v77;
        v161 = v24;
        v162 = v140 as *mut [u8; 16];
        v163 = v141;
        v164 = v142 as *mut [u8; 16];
        v165 = v143;
        v166 = v144._0_8_;
        v173 = v149;
        v171 = v147;
        v172 = v148;
        v169 = v145._8_8_;
        v170 = v146;
        v167 = v144._8_8_;
        v168 = v145._0_8_;
        v227 = CONCAT71(v126,v27);
        v230 = v129;
        v229 = v128;
        v228 = v127;
        v200 = v16;
        v203 = v40;
        v204 = v35;
        v205 = v31;
        v206 = v36;
        v207 = v9;
        v210 = v137;
        v208 = v136._0_8_;
        v209 = v136._8_8_;
        v226 = v38;
        v211 = v138._0_8_;
        v212 = v138._8_8_;
        v213 = v139;
        v214 = v52;
        v215 = 0;
        v188 = v118._0_8_;
        v189 = v118._8_8_;
        v186 = v117._0_8_;
        v187 = v117._8_8_;
        v184 = v115;
        v185 = v116;
        v182 = v10;
        v183 = v114;
        v197 = v58;
        v196 = v125;
        v194 = v123 as i64;
        v195 = v124;
        v192 = v121;
        v193 = v122;
        v190 = v119;
        v191 = v120;
        v23._0_8_ = *(v54[4] as *mut [u8; 8]);
        v22[1] = v92;
        v155 = SUB168(v54[2],8);
        v154 = SUB168(v54[2],0);
        v157 = SUB168(v54[3],8);
        v156 = SUB168(v54[3],0);
        v151 = SUB168(*v54,8);
        v11 = SUB168(*v54,0);
        v153 = SUB168(v54[1],8);
        v152 = SUB168(v54[1],0);
        v231 = a8;
        v216 = v42;
        v199 = v50;
        v223 = v34;
        v225 = v33;
        __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor15spawn_dedicatedNCNvMsq_NtCs3D23YHuNlAj_7deltadb8worktreeINtNtB1u_6client7ReplicaNtB1s_8WorktreeE11mount_inners4_0NCNCB1m_s4_00EB1u_(v28,v29,&mut v11,0x1099469c8);
        __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v21);
        v33 = v21;
        v25._8_8_ = v245 as u64;
        v25._0_8_ = v244 as u64;
        v243 = v246;
        if v57 != core::ptr::null_mut__ { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v57,1) as *mut ();
          if v46 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v57);
          }
          memcpy(v46,v85,v57 as u64);
        }
        else {
          v46 = 0x1 as *mut ();
        }
        v50 = v20;
        v236 = v104;
        v237 = v105;
        v238 = v17;
        v239 = v106;
        v240 = CONCAT62(v109,CONCAT11(v108,v107));
        v241 = v110;
        v242 = CONCAT26(v113,CONCAT42(v112,v111));
        v232 = v13;
        v233 = v101;
        v234 = v102;
        v235 = v103;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x228,8) as *mut [u8; 16];
        if v43 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10611ad78 */ panic!("kuna: unstructured goto to label_10611ad78");
        }
        *(*v43 as *mut u64) = 1;
        *((*v43 as i64 + 8) as *mut u64) = 1;
        *(v43[1] as *mut *mut [u8; 16]) = v57;
        *(&mut v43[1][8] as *mut *mut ()) = v46;
        *(v43[2] as *mut *mut [u8; 16]) = v57;
        *(&mut v43[4][8] as *mut u64) = v236;
        *(v43[5] as *mut u64) = v237;
        *(&mut v43[5][8] as *mut *mut i64) = v238;
        *(v43[6] as *mut u64) = v239;
        *(&mut v43[6][8] as *mut u64) = v240;
        *(v43[7] as *mut u64) = v241;
        *(&mut v43[7][8] as *mut u64) = v242;
        *(&mut v43[2][8] as *mut u64) = v232;
        *(v43[3] as *mut u64) = v233;
        *(&mut v43[3][8] as *mut u64) = v234;
        *(v43[4] as *mut i64) = v235;
        v60 = *(&mut (*a1)[8] as *mut u64);
        v75 = *(a1[1] as *mut u64);
        v76 = *(&mut a1[1][8] as *mut u64);
        *(v43[8] as *mut u64) = *(*a1 as *mut u64);
        *(&mut v43[8][8] as *mut u64) = v60;
        *(v43[9] as *mut u64) = v75;
        *(&mut v43[9][8] as *mut u64) = v76;
        *(v43[10] as *mut i64) = v93;
        *(&mut v43[10][8] as *mut u64) = CONCAT71(v95,v94);
        *(v43[0xb] as *mut u64) = CONCAT71(v97,v96);
        *(&mut v43[0xb][8] as *mut u64) = CONCAT35(v100,CONCAT41(v99,v98));
        *(v43[0xc] as *mut *mut [u8; 16]) = v39;
        *(&mut v43[0xc][8] as *mut *mut [u8; 16]) = v42;
        *(v43[0xd] as *mut *mut [u8; 16]) = v35;
        *(&mut v43[0xd][8] as *mut u64) = 0;
        *(v43[0xe] as *mut *mut [u8; 16]) = v31;
        *(&mut v43[0xe][8] as *mut u64) = 0;
        *(v43[0xf] as *mut *mut [u8; 16]) = v36;
        *(&mut v43[0xf][8] as *mut u64) = 0;
        *(v43[0x10] as *mut u64) = v130._0_8_;
        *(&mut v43[0x10][8] as *mut u64) = v130._8_8_;
        *(v43[0x11] as *mut *mut [u8; 16]) = v131;
        *(&mut v43[0x12][8] as *mut u64) = v243;
        *(&mut v43[0x11][8] as *mut u64) = v25._0_8_;
        *(v43[0x12] as *mut u64) = v25._8_8_;
        *(v43[0x13] as *mut *mut [u8; 16]) = v132;
        *(&mut v43[0x13][8] as *mut *mut [u8; 16]) = v133;
        *(v43[0x14] as *mut u64) = v134._0_8_;
        *(&mut v43[0x14][8] as *mut u64) = v134._8_8_;
        *(v43[0x15] as *mut *mut [u8; 16]) = v135;
        *(&mut v43[0x15][8] as *mut *mut [u8; 16]) = v40;
        *(v43[0x16] as *mut *mut [u8; 16]) = v50;
        *(&mut v43[0x16][8] as *mut *mut [u8; 16]) = v58;
        *(v43[0x18] as *mut i64) = v86;
        *(v43[0x17] as *mut u64) = 0;
        *(&mut v43[0x17][8] as *mut *mut ()) = v88;
        *(&mut v43[0x18][8] as *mut u64) = v150._0_8_;
        *(v43[0x19] as *mut u64) = v150._8_8_;
        *(&mut v43[0x19][8] as *mut u64) = 0;
        *(v43[0x1a] as *mut u64) = 0;
        *(&mut v43[0x1a][8] as *mut u64) = 0;
        *(v43[0x1b] as *mut *mut [u8; 16]) = v33;
        *(&mut v43[0x1b][8] as *mut *mut i64) = v38;
        *(v43[0x1c] as *mut u64) = 0;
        *(&mut v43[0x1c][8] as *mut *mut [u8; 16]) = v53;
        *(v43[0x1d] as *mut u64) = dat_106fe7050;
        *(&mut v43[0x1d][8] as *mut u64) = dat_106fe7058;
        *(v43[0x1e] as *mut i64) = SUB168(v64._0_16_,8);
        *(&mut v43[0x1e][8] as *mut u64) = 0;
        *(v43[0x1f] as *mut *mut [u8; 16]) = v52;
        *(&mut v43[0x1f][8] as *mut u64) = 0;
        v7._1_7_ = v126;
        v7[0] = v27;
        v7._8_5_ = v127;
        v7._13_3_ = v128;
        *(&mut v43[0x21][0xd] as *mut u64) = CONCAT53(v129,v128);
        v43[0x20] = v28._0_16_;
        v43[0x21] = v7._0_16_;
        v43[0x22][5] = v30 == 4;
        v21 = v57;
        v244 = v85;
        v245 = v57;
        if *(v32[1] as *mut i64) == 0 {
          v38 = *(&mut v32[1][8] as *mut *mut i64);
          *(v32[1] as *mut u64) = 0xffffffffffffffff;
          v30 = *(v32[3] as *mut i64);
          if v30 != 0 {
            v61 = *(v32[2] as *mut u64);
            v52 = &mut v38[1] as *mut [u8; 16];
            v51 = *v38;
            v45 = CONCAT17(-(0 <= v51),CONCAT16(-(b'\0' <= (((v51 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v51 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v51 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v51 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v51 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v51 as u64) >> 8) as u8)),-(b'\0' <= (v51 as u8))))))))) & 0x8080808080808080;
            v51 = *(&mut v32[2][8] as *mut i64);
            v55 = v38;
            v56 = v30;
            loop {
              while v45 == 0 {
                v74 = *(*v52 as *mut i64);
                v55 = &mut v55[-0x20];
                v45 = CONCAT17(-(0 <= v74),CONCAT16(-(b'\0' <= (((v74 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v74 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v74 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v74 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v74 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v74 as u64) >> 8) as u8)),-(b'\0' <= (v74 as u8))))))))) & 0x8080808080808080;
                v52 = (*v52 as i64 + 8) as *mut [u8; 16];
              }
              v59 = (v45 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v45 >> 7 & 0xff00ff00ff00ff) << 8;
              v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
              v74 = v55 as i64 + (LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78) * -4;
              if (*((v74 + -8) as *mut *mut i64) == 0xffffffffffffffff as *mut i64 || (**((v74 + -8) as *mut *mut i64) == 0)) {
                v47 = v38 as i64 - v74 >> 5;
                v37 = (v38 as i64 + (v47 - 8 & v61)) as *mut u64;
                v60 = *v37;
                v75 = *((v38 as i64 + v47) as *mut u64);
                v59 = CONCAT17(-(((v75 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v75 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v75 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v75 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v75 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v75 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v75 as u64) >> 8) as u8 == 0xff),-(v75 as u8 == 0xff))))))));
                v59 = (v59 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v59 & 0x5555555555555555) << 1;
                v59 = (v59 & 0xcccccccccccccccc) >> 2 | (v59 & 0x3333333333333333) << 2;
                v59 = (v59 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v59 & 0xf0f0f0f0f0f0f0f) << 4;
                v59 = (v59 & 0xff00ff00ff00ff00) >> 8 | (v59 & 0xff00ff00ff00ff) << 8;
                v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
                if 8 <= ((LZCOUNT(v59 >> 0x20 | v59 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v60 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v60 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v60 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v60 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v60 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v60 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v60 as u64) >> 8) as u8 == 0xff),-(v60 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
                  *((v38 as i64 + v47) as *mut u8) = 0x80;
                  *(&mut v37[1] as *mut u8) = 0x80;
                  *(v32[3] as *mut i64) = v30 + -1;
                  v47 = *((v74 + -0x20) as *mut i64);
                }
                else {
                  v51 += 1;
                  *(&mut v32[2][8] as *mut i64) = v51;
                  *((v38 as i64 + v47) as *mut u8) = 0xff;
                  *(&mut v37[1] as *mut u8) = 0xff;
                  *(v32[3] as *mut i64) = v30 + -1;
                  v47 = *((v74 + -0x20) as *mut i64);
                }
                if v47 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v74 + -0x18) as *mut u64),v47,1);
                }
                v30 -= 1;
                v74 = *((v74 + -8) as *mut i64);
                if (v74 != -1 && (v47 = *((v74 + 8) as *mut i64) + -1, *((v74 + 8) as *mut i64) = v47, v47 == 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,0x228,8);
                }
              }
              v45 = v45 - 1 & v45;
              v56 -= 1;
              if !(v56 != 0) {
                break;
              }
            }
          }
          v58 = core::ptr::null_mut__;
          *((*v43 as i64 + 8) as *mut u64) = 2;
          v30 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufINtNtCshxvaOLs88l5_5alloc2rc4WeakNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB26_(&mut v32[1][8],&mut v21,v43);
          if (((v30 - 1) as u64) <= 0xfffffffffffffffd && (v51 = *((v30 + 8) as *mut i64) + -1, *((v30 + 8) as *mut i64) = v51, v51 == 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x228,8);
          }
          *(v32[1] as *mut i64) = *(v32[1] as *mut i64) + 1;
          if *(v79[1] as *mut i64) != 0 {
            /* kuna: unstructured goto to label_10611ad9c */ panic!("kuna: unstructured goto to label_10611ad9c");
          }
          *(v79[1] as *mut u64) = 0xffffffffffffffff;
          __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb(&mut v79[1][8]);
          *(v79[1] as *mut i64) = *(v79[1] as *mut i64) + 1;
          if *(v43[0x1d] as *mut i64) != 0 {
            /* kuna: unstructured goto to label_10611ad84 */ panic!("kuna: unstructured goto to label_10611ad84");
          }
          v2 = *(&mut v43[0x1d][8] as *mut u32);
          v60 = *(v43[0x1e] as *mut u64);
          *(v43[0x1d] as *mut u64) = 0;
          *(&mut v43[0x1d][8] as *mut u64) = 0;
          if v2 & 1 != 0 {
            *((*v80 as i64 + 8) as *mut *mut [u8; 16]) = v43;
            *(v80[1] as *mut u64) = v60;
            *(*v80 as *mut u64) = 0xffffffffffffffff;
            v30 = *SUB168(v5._0_16_,0);
            *SUB168(v5._0_16_,0) = v30 + -1;
            LORelease();
            if v30 != 1 { // branch-flip
              v30 = *(*v32 as *mut i64) + -1;
              *(*v32 as *mut i64) = v30;
            }
            else {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v29);
              v30 = *(*v32 as *mut i64) + -1;
              *(*v32 as *mut i64) = v30;
            }
            if v30 != 0 { // branch-flip
              v30 = *(*v79 as *mut i64) + -1;
              *(*v79 as *mut i64) = v30;
            }
            else {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufINtB5_4WeakNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountEINtNtBI_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB36_(&mut v15);
              v30 = *(*v79 as *mut i64) + -1;
              *(*v79 as *mut i64) = v30;
            }
            if v30 != 0 {
              return;
            }
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs5msrwDcjMdD_5watch8snapshot6SenderuEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v19);
            return;
          }
          /* kuna: unstructured goto to label_10611ada8 */ panic!("kuna: unstructured goto to label_10611ada8");
        }
        /* kuna: unstructured goto to label_10611ad90 */ panic!("kuna: unstructured goto to label_10611ad90");
      }
// label_10611acf0:
      v35 = a2;
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x90);
// label_10611acfc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
// label_10611ad08:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
      v53 = a0;
// label_10611ad14:
      v41 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38) as *mut u8;
// label_10611ad20:
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v41,0);
      v50 = v80;
      v32 = v53;
      v54 = v78;
      if v35 != core::ptr::null_mut__ {
// label_106119b6c:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v35,1);
        v50 = v80;
        v32 = v53;
        v54 = v78;
      }
// label_106119b78:
      v33 = v92;
      v52 = v91;
      if 0 <= (v92 as i64) { // branch-flip
        if v92 == core::ptr::null_mut__ {
          v46 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_106119bdc */ panic!("kuna: unstructured goto to label_106119bdc");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v60 = 1;
        v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v33,1) as *mut ();
        v35 = v52;
        if v46 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_106119bc4 */ panic!("kuna: unstructured goto to label_106119bc4");
        }
      }
      else {
        v60 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,v33);
      v34 = v53;
      v58 = v54;
    }
  }
  v60 = *(*a2 as *mut u64);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
  if v32 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_10611acd8 */ panic!("kuna: unstructured goto to label_10611acd8");
  }
  v63._8_8_ = 1;
  v63._0_8_ = 1;
  *v32 = v63._0_16_;
  *(v32[1] as *mut *mut [u8; 16]) = v43;
  *(*a0 as *mut u64) = 2;
  *((*a0 as i64 + 8) as *mut u64) = v60;
  *(a0[1] as *mut *mut ()) = v88;
  *(&mut a0[1][8] as *mut *mut [u8; 16]) = v52;
  *(a0[2] as *mut *mut [u8; 16]) = v32;
  v30 = *(*v16 as *mut i64);
  *(*v16 as *mut i64) = v30 + -1;
  LORelease();
  if v30 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v16);
  }
  v45 = *(*v33 as *mut u64);
  v30 = v45 - 2;
  if v45 <= 1 {
    v30 = 3;
  }
  if (v30 != 0 && (((v30 == 1 || ((v30 != 2 && (v45 != 0)))) && (2 <= *(&mut v33[2][8] as *mut u64))))) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*v33 as i64 + 8) as *mut u64),*(&mut v33[2][8] as *mut u64) << 5,8);
  }
  v30 = *(*v42 as *mut i64);
  if v30 == -1 {
    /* kuna: unstructured goto to label_106119914 */ panic!("kuna: unstructured goto to label_106119914");
  }
  /* kuna: unstructured goto to label_106119904 */ panic!("kuna: unstructured goto to label_106119904");
// label_106119bc4:
  memcpy(v46,v52,v33 as u64);
// label_106119bdc:
  *(v50[1] as *mut *mut [u8; 16]) = v33;
  *(&mut v50[1][8] as *mut *mut ()) = v46;
  *(v50[2] as *mut *mut [u8; 16]) = v33;
  v4 = 1;
  *(*v50 as *mut u64) = 2;
  *((*v50 as i64 + 8) as *mut u64) = 0x8000000000000007;
  v42 = v87;
// label_106119f54:
  v30 = *(*v32 as *mut i64) + -1;
  *(*v32 as *mut i64) = v30;
  if v30 != 0 { // branch-flip
    v30 = *(*v79 as *mut i64) + -1;
    *(*v79 as *mut i64) = v30;
  }
  else {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufINtB5_4WeakNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountEINtNtBI_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB36_(&mut v15);
    v30 = *(*v79 as *mut i64) + -1;
    *(*v79 as *mut i64) = v30;
  }
  if v30 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs5msrwDcjMdD_5watch8snapshot6SenderuEEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v19);
  }
  if v13 != 0xffffffffffffffff {
    if v13 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v13,1);
    }
  }
  if v17 != core::ptr::null_mut__ {
    v30 = *v17;
    *v17 = v30 + -1;
    LORelease();
    if v30 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&mut v17);
    }
  }
// label_106119fec:
  if (v103 != -1 && (v103 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v103,1);
  }
  v33 = v54;
  if v12 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v12,1);
  }
// label_106119844:
  v30 = *(*v18 as *mut i64);
  *(*v18 as *mut i64) = v30 + -1;
  LORelease();
  if v30 != 1 { // branch-flip
    v30 = *(*v16 as *mut i64);
    *(*v16 as *mut i64) = v30 + -1;
    LORelease();
    if v30 != 1 {
      /* kuna: unstructured goto to label_106119868 */ panic!("kuna: unstructured goto to label_106119868");
    }
// label_1061198a0:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v16);
    v45 = *(*v33 as *mut u64);
    v30 = v45 - 2;
    if v45 <= 1 {
      v30 = 3;
    }
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&mut v18);
    v30 = *(*v16 as *mut i64);
    *(*v16 as *mut i64) = v30 + -1;
    LORelease();
    if v30 == 1 {
      /* kuna: unstructured goto to label_1061198a0 */ panic!("kuna: unstructured goto to label_1061198a0");
    }
// label_106119868:
    v45 = *(*v33 as *mut u64);
    v30 = v45 - 2;
    if v45 <= 1 {
      v30 = 3;
    }
  }
  if v30 != 0 {
    if ((v30 == 1 || ((v30 != 2 && (v45 != 0)))) && (2 <= *(&mut v33[2][8] as *mut u64))) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*v33 as i64 + 8) as *mut u64),*(&mut v33[2][8] as *mut u64) << 5,8);
    }
  }
  v30 = *(*v42 as *mut i64);
  v1 = 0;
  if v30 != -1 {
    v1 = v4;
  }
  if !v1 {
    /* kuna: unstructured goto to label_106119914 */ panic!("kuna: unstructured goto to label_106119914");
  }
// label_106119904:
  if v30 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v42)[8] as *mut u64),v30,1);
  }
// label_106119914:
  if v14 != core::ptr::null_mut__ {
    v30 = *v14;
    *v14 = v30 + -1;
    LORelease();
    if v30 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(&mut v14);
    }
  }
  v30 = *a3;
  if v30 == -1 {
    return;
  }
  if v30 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[1],v30,1);
  return;
}