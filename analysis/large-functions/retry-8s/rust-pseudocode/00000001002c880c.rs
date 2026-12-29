// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1002c880c; symbol: __RNvNtCs8hsSsqM5tuH_9delta_app3app4main

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app3app4main()
{
  let mut v1: *mut i32; // x8
  let mut v2: u8; // stack - 0x1ae | stack - 0x400 | stack - 0xf0
  let mut v3: u64; // stack - 0x1e8 | stack - 0x2e8 | stack - 0x728 | stack - 0xcb0 | stack - 0xe0 | x8
  let mut v4: u64; // d0 | stack - 0x288 | stack - 0x2d8 | stack - 0x710
  let mut v5: u64; // d0 | stack - 0x268 | stack - 0x2d0 | stack - 0x6c8
  let mut v6: [u8; 16]; // q0 | stack - 0xc70 | stack - 0xc7f | stack - 0xf7
  let mut v7: u64; // d1 | stack - 0x258 | stack - 0x2c8 | stack - 0x388
  let mut v8: [u8; 16]; // q0 | stack - 0x110 | stack - 0xd0
  let mut v9: [u8; 16]; // q0
  let mut v10: [u8; 16]; // q0 | stack - 0x110 | stack - 0x208 | stack - 0x328 | stack - 0xa70 | stack - 0xf0
  let mut v11: [u8; 16]; // q0 | stack - 0x110 | stack - 0x130 | stack - 0x7a0
  let mut v12: [u8; 16]; // q1 | stack - 0x130 | stack - 0x1f8 | stack - 0x7a0
  let mut v13: [u8; 16]; // q1 | stack - 0xae0 | x8
  let mut v14: *mut i64; // stack - 0x298 | x19 | x20
  let mut v15: [u8; 16]; // q0 | stack - 0x130 | stack - 0x43c | stack - 0x440
  let mut v16: [u8; 16]; // q0 | stack - 0x43c | stack - 0x440 | stack - 0xd0
  let mut v17: [u8; 16]; // q0 | stack - 0x1f8 | stack - 0x208 | stack - 0x7a0
  let mut v18: [u8; 16]; // q1 | stack - 0xbc8
  let mut v19: [u8; 16]; // q0 | stack - 0x110 | stack - 0x470 | stack - 0xd0
  let mut v20: [u8; 16]; // q0 | stack - 0x460 | stack - 0x470
  let mut v21: [u8; 16]; // q0 | stack - 0xbb8
  let mut v22: [u8; 16]; // q1 | stack - 0x130 | stack - 0x3ff | stack - 0x400 | stack - 0x450 | stack - 0x460
  let mut v23: [u8; 16]; // stack - 0x470 | stack - 0x7a0 | stack - 0xa98 | x1:x0
  let mut v24: *mut *const (); // stack - 0x768 | stack - 0x770 | stack - 0x778 | stack - 0x780
  let mut v25: *mut *const (); // stack - 0x760 | stack - 0x768 | stack - 0x770 | stack - 0x778
  let mut v26: *mut *const (); // stack - 0x758 | stack - 0x760 | stack - 0x768 | stack - 0x770
  let mut v27: *mut *const (); // stack - 0x750 | stack - 0x758 | stack - 0x760 | stack - 0x768
  let mut v28: u32; // stack - 0x43c | stack - 0x740 | stack - 0xc9c | w19
  let mut v29: i64; // stack - 0x230 | stack - 0x708
  let mut v30: *mut *const (); // stack - 0x700 | stack - 0x750 | stack - 0x758 | stack - 0x760
  let mut v31: *mut *const (); // stack - 0x490 | stack - 0x6f8 | stack - 0x750 | stack - 0x758
  let mut v32: *mut *const (); // stack - 0x488 | stack - 0x490 | stack - 0x6f0 | stack - 0x750
  let mut v33: *mut *const (); // stack - 0x480 | stack - 0x488 | stack - 0x490 | stack - 0x6e8
  let mut v34: *mut *const (); // stack - 0x478 | stack - 0x480 | stack - 0x488 | stack - 0x6e0
  let mut v35: *mut *const (); // stack - 0x438 | stack - 0x478 | stack - 0x480 | stack - 0x6d8
  let mut v36: *mut *const (); // stack - 0x430 | stack - 0x438 | stack - 0x478 | stack - 0x6d0
  let mut v37: *mut *const (); // stack - 0x428 | stack - 0x430 | stack - 0x438 | stack - 0x6c0
  let mut v38: *mut *const (); // stack - 0x420 | stack - 0x428 | stack - 0x430 | stack - 0x6b8
  let mut v39: *mut *const (); // stack - 0x418 | stack - 0x420 | stack - 0x428 | stack - 0x6b0
  let mut v40: *mut *const (); // stack - 0x410 | stack - 0x418 | stack - 0x420 | stack - 0x6a8
  let mut v41: *mut *const (); // stack - 0x408 | stack - 0x410 | stack - 0x418 | stack - 0x6a0
  let mut v42: *mut *const (); // stack - 0x3f8 | stack - 0x408 | stack - 0x410 | stack - 0x698
  let mut v43: u8; // stack - 0x68d
  let mut v44: u8; // stack - 0x68c
  let mut v45: *mut *const (); // stack - 0x3f0 | stack - 0x3f8 | stack - 0x408 | stack - 0x490
  let mut v46: *mut *const (); // stack - 0x3e8 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x488
  let mut v47: *mut *const (); // stack - 0x3e0 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x480
  let mut v48: *mut *const (); // stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x478
  let mut v49: u32; // stack - 0x440 | w8
  let mut v50: u32; // stack - 0x43c
  let mut v51: *mut *const (); // stack - 0x3d0 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x438
  let mut v52: *mut *const (); // stack - 0x3c8 | stack - 0x3d0 | stack - 0x3d8 | stack - 0x430 | x19
  let mut v53: *mut *const (); // stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x428
  let mut v54: *mut *const (); // stack - 0x3b0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x420
  let mut v55: *mut *const (); // stack - 0x3a0 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x418
  let mut v56: *mut *const (); // stack - 0x398 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x410
  let mut v57: *mut *const (); // stack - 0x390 | stack - 0x398 | stack - 0x3a0 | stack - 0x408
  let mut v58: [u8; 7]; // stack - 0x3ff
  let mut v59: *mut *const (); // stack - 0x380 | stack - 0x390 | stack - 0x398 | stack - 0x3f8
  let mut v60: *mut *const (); // stack - 0x2a0 | stack - 0x380 | stack - 0x390 | stack - 0x3f0
  let mut v61: *mut *const (); // stack - 0x120 | stack - 0x280 | stack - 0x380 | stack - 0x3e8
  let mut v62: *mut *const (); // stack - 0x100 | stack - 0x278 | stack - 0x2a0 | stack - 0x3e0
  let mut v63: *mut *const (); // stack - 0x270 | stack - 0x280 | stack - 0x3d8 | stack - 0xb0
  let mut v64: *mut *const (); // stack - 0x260 | stack - 0x278 | stack - 0x3d0
  let mut v65: *mut *const (); // stack - 0x250 | stack - 0x270 | stack - 0x3c8
  let mut v66: i64; // stack - 0x3c0
  let mut v67: *mut *const (); // stack - 0x248 | stack - 0x260 | stack - 0x3b8
  let mut v68: *mut *const (); // stack - 0x228 | stack - 0x250 | stack - 0x3b0
  let mut v69: *mut *const (); // stack - 0x220 | stack - 0x248 | stack - 0x3a0
  let mut v70: *mut *const (); // stack - 0x218 | stack - 0x228 | stack - 0x398
  let mut v71: *mut *const (); // stack - 0x210 | stack - 0x220 | stack - 0x390
  let mut v72: *mut *const (); // stack - 0x1e0 | stack - 0x218 | stack - 0x380
  let mut v73: u8; // stack - 0x318 | stack - 0xf8
  let mut v74: [u8; 7]; // stack - 0x1c7 | stack - 0x317 | stack - 0xf7
  let mut v75: u64; // stack - 0x2b0 | stack - 0x2e8
  let mut v76: u64; // stack - 0x2a8 | stack - 0x2e0
  let mut v77: u64; // stack - 0x288 | stack - 0x2d8
  let mut v78: u64; // stack - 0x268 | stack - 0x2d0
  let mut v79: u64; // stack - 0x258 | stack - 0x2c8
  let mut v80: u64; // stack - 0x240 | stack - 0x2c0
  let mut v81: u64; // stack - 0x238 | stack - 0x2b8
  let mut v82: u64; // stack - 0x1e8 | stack - 0x2b0
  let mut v83: u64; // stack - 0x1d8 | stack - 0x2a8
  let mut v84: *mut *const (); // stack - 0x1d0 | stack - 0x210 | stack - 0x2a0
  let mut v85: u64; // stack - 0x1bf | stack - 0x288
  let mut v86: *mut *const (); // stack - 0x120 | stack - 0x1e0 | stack - 0x280
  let mut v87: *mut *const (); // stack - 0x100 | stack - 0x1d0 | stack - 0x278
  let mut v88: *mut *const (); // stack - 0x120 | stack - 0x270 | stack - 0xc0
  let mut v89: u64; // stack - 0x268 | stack - 0xef
  let mut v90: *mut *const (); // stack - 0x100 | stack - 0x260 | stack - 0xb0
  let mut v91: u64; // stack - 0x258 | stack - 0xe0
  let mut v92: *mut *const (); // stack - 0x250 | stack - 0x88 | stack - 0xc0
  let mut v93: *mut *const (); // stack - 0x248 | stack - 0x80 | stack - 0xb0
  let mut v94: u64; // stack - 0x240
  let mut v95: u64; // stack - 0x238
  let mut v96: i64; // stack - 0x230
  let mut v97: *mut *const (); // stack - 0x228 | stack - 0x78 | stack - 0x88
  let mut v98: *mut *const (); // stack - 0x220 | stack - 0x80
  let mut v99: *mut *const (); // stack - 0x218 | stack - 0x78
  let mut v100: *mut *const (); // stack - 0x210
  let mut v101: u64; // stack - 0x1e8
  let mut v102: *mut *const (); // stack - 0x1e0
  let mut v103: u64; // stack - 0x1d8
  let mut v104: *mut *const (); // stack - 0x1d0
  let mut v105: u8; // stack - 0x1c8 | stack - 0xf0
  let mut v106: [u8; 7]; // stack - 0x1c7 | stack - 0xe7 | stack - 0xf7
  let mut v107: u8; // stack - 0x1c0
  let mut v108: u64; // stack - 0x1bf
  let mut v109: u32; // stack - 0x1b6
  let mut v110: u16; // stack - 0x1b2
  let mut v111: u8; // stack - 0x1ae
  let mut v112: *mut *const (); // stack - 0x120
  let mut v113: *mut *const (); // stack - 0x100 | x8
  let mut v114: u8; // stack - 0xf8
  let mut v115: [u8; 7]; // stack - 0xe7 | stack - 0xf7
  let mut v116: u8; // stack - 0xf0
  let mut v117: u64; // stack - 0xef
  let mut v118: [u8; 7]; // stack - 0xe7
  let mut v119: u64; // stack - 0xe0
  let mut v120: *mut *const (); // stack - 0xc0
  let mut v121: *mut *const (); // stack - 0xb0
  let mut v122: *mut *const (); // stack - 0xa8
  let mut v123: *mut *const (); // stack - 0xa0
  let mut v124: *mut *const (); // stack - 0x98
  let mut v125: *mut *const (); // stack - 0x88
  let mut v126: *mut *const (); // stack - 0x80
  let mut v127: *mut *const (); // stack - 0x78
  let mut v128: [u8; 16]; // d0 | q0 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x7a0 | stack - 0xab0 | x8 | x9
  let mut v129: u32; // stack - 0x440 | stack - 0xca0 | w8
  let mut v130: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0xa98 | x10 | x8
  let mut v131: *mut *const (); // d0 | d1 | stack - 0x438 | stack - 0x490 | stack - 0x7a0 | stack - 0xca0 | x0 | x19 | x8
  let mut v132: [u8; 16]; // q0 | q1 | stack - 0x438 | stack - 0x440 | stack - 0x798 | stack - 0x7a0 | stack - 0xc20 | stack - 0xcb0 | stack - 0xcd0 | w20 | w23 | w26 | w27 | w28 | x1 | x11 | x12 | x22 | x8 | x9
  let mut v133: *mut *const (); // d0 | stack - 0x490 | stack - 0xaf0 | x1 | x8
  let mut v134: *mut *mut u8; // stack - 0xb8 | x8
  let mut v135: *mut *const (); // d0 | d1 | d2 | stack - 0x410 | stack - 0x430 | stack - 0x480 | stack - 0x6f0 | stack - 0x790 | stack - 0x7a0 | stack - 0x8b8 | stack - 0x8c8 | stack - 0xaa0 | stack - 0xca8 | x0 | x13 | x19 | x25 | x8
  let mut v136: *mut *const (); // d1 | q0 | stack - 0x108 | stack - 0x430 | stack - 0x490 | stack - 0x788 | stack - 0xaa0 | stack - 0xc90 | x22 | x24
  let mut v137: u32; // stack - 0xca0 | w8
  let mut v138: [u8; 24]; // stack - 0xb88
  let mut v139: u64; // stack - 0xb70 | x2
  let mut v140: *mut *const (); // stack - 0xb48 | x1
  let mut v141: *mut u8; // d0 | stack - 0x440 | stack - 0x90 | x0
  let mut v142: *mut *const (); // stack - 0xb10 | stack - 0xcb8 | x0 | x20
  let mut v143: [u8; 16]; // stack - 0xb00
  let mut v144: u8; // stack - 0x400
  let mut v145: *mut *const (); // d0 | q0 | q1 | stack - 0x438 | stack - 0x700 | stack - 0x798 | stack - 0x88 | stack - 0xab0 | stack - 0xb0 | stack - 0xc98 | stack - 0xca0 | stack - 0xcb0 | x1 | x11 | x19 | x20 | x21 | x8 | x9
  let mut v146: [u8; 16]; // d0 | q0 | stack - 0x328 | stack - 0xb30
  let mut v147: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0xab0 | x1 | x9
  let mut v148: [u8; 16]; // d0 | q0 | stack - 0xd0
  let mut v149: i64; // stack - 0x440 | stack - 0x708 | stack - 0x738 | stack - 0xab0 | stack - 0xca0 | tmp_ldxn | x0 | x1 | x21 | x22 | x8
  let mut v150: u64; // stack - 0x2f0 | stack - 0x330 | stack - 0x388 | stack - 0x440 | stack - 0x748 | stack - 0xb70 | stack - 0xcd8 | x0 | x19 | x2 | x23 | x9
  let mut v151: *mut *const (); // stack - 0x408 | stack - 0x418 | stack - 0x430 | stack - 0x438 | stack - 0x780 | stack - 0x788 | stack - 0xa8 | stack - 0xa98 | stack - 0xab0 | stack - 0xb0 | stack - 0xb40 | stack - 0xc00 | stack - 0xcc8 | x0 | x1 | x20 | x21 | x23 | x8 | x9
  let mut v152: *mut (); // stack - 0x8c0 | x0 | x20
  let mut v153: u64; // stack - 0x2f0 | stack - 0x730 | stack - 0xb68 | stack - 0xce0 | stack - 0xef | x0 | x1 | x28 | x3 | x9
  let mut v154: *mut u8; // stack - 0x90 | x0 | x8
  let mut v155: *mut [u8; 16]; // stack - 0x290 | x0 | x22
  let mut v156: *mut u32; // x0 | x23
  let mut v157: *mut u32; // x0 | x28
  let mut v158: *mut u64; // x0 | x19 | x20
  let mut v159: *mut u64; // x0
  let mut v160: u64; // stack - 0x2c0 | stack - 0x2d0 | stack - 0x330 | x0 | x19
  let mut v161: i64; // x1
  let mut v162: *mut u32; // x0 | x1 | x26
  let mut v163: u64; // stack - 0x2b8 | stack - 0x2e0 | stack - 0x718 | stack - 0xce8 | x1 | x19 | x8
  let mut v164: u64; // stack - 0x2b8 | stack - 0x2c8 | stack - 0x2f0 | x1 | x26
  let mut v165: *mut *const (); // d0 | d1 | q0 | stack - 0x100 | stack - 0x110 | stack - 0x400 | stack - 0x420 | stack - 0x430 | stack - 0x438 | stack - 0x488 | stack - 0x768 | stack - 0x780 | stack - 0x790 | stack - 0x80 | stack - 0xb48 | stack - 0xca0 | stack - 0xcb0 | x0 | x1 | x11 | x19 | x2 | x21 | x23 | x8
  let mut v166: i64; // x8
  let mut v167: *mut *mut u8; // stack - 0xb8 | x9
  let mut v168: *mut *const (); // x10
  let mut v169: *mut *const (); // stack - 0x770 | stack - 0x778 | stack - 0x780 | stack - 0x788 | x10
  let mut v170: *mut *const (); // stack - 0x430 | stack - 0x778 | stack - 0x780 | stack - 0x788 | stack - 0x790 | stack - 0xc18 | stack - 0xca8 | stack - 0xcd8 | x10 | x13 | x8
  let mut v171: *mut *const (); // d1 | q1 | stack - 0x410 | stack - 0x420 | stack - 0x430 | stack - 0x438 | stack - 0x490 | stack - 0x760 | stack - 0x788 | stack - 0x790 | stack - 0x7a0 | stack - 0x8b8 | stack - 0x8c8 | stack - 0xab0 | stack - 0xae8 | stack - 0xb48 | stack - 0xca0 | stack - 0xcc0 | x0 | x1 | x19 | x22 | x9
  let mut v172: u8; // w20
  let mut v173: u8; // stack - 0x68e | stack - 0x798 | stack - 0xb8e | w20
  let mut v174: *mut *const (); // stack - 0x438 | stack - 0x440 | stack - 0x788 | stack - 0x790 | stack - 0x798 | stack - 0xaa8 | stack - 0xab0 | stack - 0xb10 | stack - 0xb40 | stack - 0xc98 | stack - 0xcb8 | x0 | x10 | x20 | x21 | x8
  let mut v175: *mut *const (); // stack - 0x438 | x21
  let mut v176: *mut *const (); // x22
  let mut v177: u8; // stack - 0x68f | stack - 0x798 | stack - 0xb8c | w23
  let mut v178: *mut *const (); // stack - 0x428 | stack - 0x788 | stack - 0xa98 | x2 | x23
  let mut v179: *mut *const (); // stack - 0x788 | stack - 0xc90 | x22 | x24 | x25
  let mut v180: u64; // stack - 0x3a8 | stack - 0xc08 | x24
  let mut v181: *mut *const (); // stack - 0x790 | stack - 0xc30 | x0 | x25
  let mut v182: i64; // stack - 0x230 | stack - 0x3c0 | stack - 0x720 | stack - 0xcd0 | x25 | x8
  let mut v183: u8; // w26
  let mut v184: u8; // stack - 0x1b0 | stack - 0x798 | stack - 0xb8f | w26
  let mut v185: u8; // w27
  let mut v186: u8; // stack - 0x1b0 | stack - 0x690 | stack - 0x798 | stack - 0xb8d | w27
  let mut v187: u8; // w28
  let mut v188: u8; // stack - 0x1b0 | stack - 0x690 | stack - 0x798 | stack - 0xb90 | w28
  let mut v189: *mut *const (); // stack - 0x428 | stack - 0xa0 | stack - 0xbf0 | stack - 0xce8 | x10 | x8
  let mut v190: *mut i32; // stack - 0xce0
  let mut v191: *mut *const (); // stack - 0x790 | stack - 0xcd8 | x0 | x13
  let mut v192: i64; // stack - 0x798 | stack - 0xcd0 | x1 | x12 | x8
  let mut v193: *mut *const (); // stack - 0x430 | stack - 0xa8 | stack - 0xcc8 | x21 | x8 | x9
  let mut v194: *mut *const (); // stack - 0x430 | stack - 0x490 | stack - 0xaa0 | stack - 0xc90 | stack - 0xcc0 | x1 | x11 | x22 | x8
  let mut v195: *mut *const (); // stack - 0x788 | stack - 0xcb8 | x23 | x9
  let mut v196: *mut *const (); // stack - 0x7a0 | stack - 0xcb0 | x1 | x11 | x8
  let mut v197: *mut *const (); // stack - 0x790 | stack - 0x798 | stack - 0xab0 | stack - 0xca8 | x0 | x21 | x8 | x9
  let mut v198: u32; // stack - 0xc9c | w19
  let mut v199: *mut *const (); // d0 | q0 | q1 | stack - 0x110 | stack - 0x438 | stack - 0x760 | stack - 0x790 | stack - 0x798 | stack - 0xaa8 | stack - 0xab0 | stack - 0xc98 | stack - 0xca8 | x19 | x20 | x21 | x8 | x9
  let mut v200: *mut *const (); // d1 | q1 | stack - 0x490 | stack - 0x7a0 | stack - 0xc88 | x9
  let mut v201: u8; // stack - 0xc80
  let mut v202: [u8; 7]; // stack - 0xc7f
  let mut v203: *mut *const (); // d0 | q0 | stack - 0x480 | stack - 0x790 | stack - 0xc78
  let mut v204: u8; // stack - 0xc70
  let mut v205: u8; // stack - 0xc6f
  let mut v206: u32; // stack - 0xc6e | w8
  let mut v207: u16; // stack - 0xc6a | w8
  let mut v208: *mut *const (); // q1 | stack - 0xc68
  let mut v209: *mut *const (); // d0 | d1 | stack - 0x400 | stack - 0xc60
  let mut v210: [u8; 16]; // d0 | q0 | q1 | q2 | stack - 0x460 | stack - 0xc58 | x8 | x9
  let mut v211: *mut *const (); // q0 | stack - 0xc48
  let mut v212: *mut *const (); // d0 | stack - 0xc40
  let mut v213: *mut *const (); // q0 | stack - 0xc38 | stack - 0xcc0 | x11
  let mut v214: *mut *const (); // d1 | stack - 0x790 | stack - 0xc30 | x0 | x25
  let mut v215: *mut *const (); // q1 | stack - 0x788 | stack - 0xc28 | stack - 0xcb8 | x23 | x9
  let mut v216: i64; // d1 | stack - 0x798 | stack - 0xc20 | stack - 0xcd0 | x12
  let mut v217: *mut *const (); // q1 | stack - 0x790 | stack - 0xc18 | stack - 0xcd8 | x13
  let mut v218: *mut *const (); // d0 | stack - 0x430 | stack - 0x788 | stack - 0x790 | stack - 0x7a0 | stack - 0x8b8 | stack - 0x8c8 | stack - 0xc10 | x19
  let mut v219: u64; // q0 | stack - 0xc08 | x24
  let mut v220: *mut *const (); // d0 | stack - 0x438 | stack - 0xa8 | stack - 0xb0 | stack - 0xc00 | x21 | x8
  let mut v221: *mut *const (); // q0 | stack - 0x430 | stack - 0xa8 | stack - 0xbf8 | stack - 0xcc8 | x21 | x8 | x9
  let mut v222: *mut *const (); // d1 | stack - 0x428 | stack - 0xa0 | stack - 0xbf0 | stack - 0xce8 | x10 | x8
  let mut v223: u64; // d1 | q1 | stack - 0xbe8
  let mut v224: *mut *const (); // q1 | stack - 0x438 | stack - 0xbe0 | x8
  let mut v225: *mut *const (); // d0 | d1 | stack - 0x430 | stack - 0x790 | stack - 0xbd8
  let mut v226: *mut *const (); // q0 | q1 | stack - 0x428 | stack - 0x788 | stack - 0xbd0
  let mut v227: u64; // d0 | stack - 0xba8
  let mut v228: *mut *const (); // q0 | stack - 0x3f8 | stack - 0x758 | stack - 0xba0
  let mut v229: *mut *const (); // stack - 0x3f0 | stack - 0x750 | stack - 0xb98 | x8 | x9
  let mut v230: u8; // stack - 0x798 | stack - 0xb90 | w28
  let mut v231: u8; // stack - 0x798 | stack - 0xb8f | w26
  let mut v232: u8; // stack - 0x798 | stack - 0xb8e | w20
  let mut v233: u8; // stack - 0x798 | stack - 0xb8d | w27
  let mut v234: u8; // stack - 0x798 | stack - 0xb8c | w23
  let mut v235: u64; // stack - 0xb68 | x3
  let mut v236: *mut *const (); // stack - 0xb40 | x0 | x1
  let mut v237: u64; // stack - 0xb38 | x1 | x2
  let mut v238: u64; // stack - 0xb20 | x8
  let mut v239: u32; // stack - 0xb08 | stack - 0xc6e | w8 | w9
  let mut v240: u16; // stack - 0xb04 | stack - 0xc6a | w8
  let mut v241: *mut *const (); // q0 | stack - 0x110 | stack - 0x488 | stack - 0xae8 | x19 | x8
  let mut v242: [u8; 16]; // q0 | stack - 0x470 | stack - 0xad0
  let mut v243: i64; // stack - 0x460 | stack - 0xac0 | x8 | x9
  let mut v244: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0xaa0 | x1 | x8
  let mut v245: *mut *const (); // d1 | q0 | stack - 0x108 | stack - 0x768 | stack - 0xa90
  let mut v246: *mut *const (); // q1 | stack - 0x760 | stack - 0xa88
  let mut v247: *mut *const (); // stack - 0x758 | stack - 0xa80
  let mut v248: *mut *const (); // stack - 0x750 | stack - 0xa78
  let mut v249: u64; // d1 | stack - 0x748 | stack - 0xa70
  let mut v250: u64; // stack - 0xa68 | x10
  let mut v251: *mut *const (); // stack - 0x430 | stack - 0x8b8 | stack - 0x8c8 | x1 | x19 | x8
  let mut v252: *mut (); // stack - 0x8c0 | x0 | x20
  let mut v253: u32; // stack - 0x7b4 | w19
  let mut v254: *mut *const (); // q0 | q1 | stack - 0x408 | stack - 0x428 | stack - 0x478 | stack - 0x788 | stack - 0xc70 | x19 | x22 | x23 | x24
  let mut v255: *mut *const (); // d0 | stack - 0x420 | stack - 0x780 | x8
  let mut v256: *mut *const (); // q0 | stack - 0x3f8 | stack - 0x778
  let mut v257: *mut *const (); // d1 | stack - 0x3f0 | stack - 0x770 | x9
  let mut v258: *mut *const (); // d1 | q1 | stack - 0x3e8 | stack - 0x768
  let mut v259: *mut *const (); // d0 | q1 | stack - 0x3e0 | stack - 0x400 | stack - 0x760 | x19
  let mut v260: *mut *const (); // q0 | stack - 0x3d8 | stack - 0x758 | x8
  let mut v261: *mut *const (); // stack - 0x3d0 | stack - 0x750 | x8
  let mut v262: u64; // d1 | stack - 0x748
  let mut v263: u32; // stack - 0x740
  let mut v264: i64; // stack - 0x738 | x8
  let mut v265: u64; // stack - 0x730 | x19
  let mut v266: u64; // stack - 0x728 | x20
  let mut v267: i64; // stack - 0x720 | x8
  let mut v268: u64; // stack - 0x718
  let mut v269: u64; // stack - 0x710
  let mut v270: i64; // stack - 0x440 | stack - 0x708 | x8
  let mut v271: *mut *const (); // d0 | stack - 0x700
  let mut v272: *mut *const (); // q0 | stack - 0x6f8
  let mut v273: *mut *const (); // d2 | stack - 0x6f0 | x8
  let mut v274: *mut *const (); // q2 | stack - 0x6e8
  let mut v275: *mut *const (); // d1 | stack - 0x6e0
  let mut v276: *mut *const (); // q1 | stack - 0x6d8
  let mut v277: *mut *const (); // d0 | stack - 0x6d0
  let mut v278: u64; // q0 | stack - 0x400 | stack - 0x6c8
  let mut v279: *mut *const (); // d0 | stack - 0x6c0
  let mut v280: *mut *const (); // q0 | stack - 0x6b8
  let mut v281: *mut *const (); // d2 | stack - 0x6b0
  let mut v282: *mut *const (); // q2 | stack - 0x6a8
  let mut v283: *mut *const (); // d0 | stack - 0x6a0
  let mut v284: *mut *const (); // q0 | stack - 0x698
  let mut v285: u8; // stack - 0x690 | w27
  let mut v286: u8; // stack - 0x68f | w8
  let mut v287: u8; // stack - 0x68e | stack - 0xca8 | w10 | w26 | w8
  let mut v288: u8; // stack - 0x68d | w24
  let mut v289: u8; // stack - 0x68c | w8
  let mut v290: *mut *const (); // q0 | q1 | stack - 0x110 | stack - 0x430 | stack - 0x438 | stack - 0x488 | stack - 0x798 | stack - 0xc80 | x19 | x21
  let mut v291: *mut *const (); // d0 | d1 | stack - 0x428 | stack - 0x430 | stack - 0x480 | stack - 0x790
  let mut v292: *mut *const (); // q0 | q1 | stack - 0x420 | stack - 0x428 | stack - 0x478 | stack - 0x788 | stack - 0xc70 | x1
  let mut v293: [u8; 16]; // d0 | q0 | stack - 0x470 | stack - 0x778 | stack - 0x780
  let mut v294: [u8; 16]; // d1 | q1 | stack - 0x3ff | stack - 0x400 | stack - 0x460 | stack - 0x768 | stack - 0x770 | x1 | x8
  let mut v295: [u8; 16]; // d0 | q0 | stack - 0x450 | stack - 0x758 | stack - 0x760
  let mut v296: u32; // stack - 0x43c | stack - 0xc9c
  let mut v297: *mut *const (); // d0 | d1 | q0 | stack - 0x430 | stack - 0x6f8 | stack - 0x790 | stack - 0x80 | stack - 0x8b8 | stack - 0x8c8 | stack - 0xa8 | stack - 0xc90 | x19 | x20 | x21 | x22 | x8
  let mut v298: *mut *const (); // d1 | d2 | q0 | q1 | stack - 0x428 | stack - 0x6f0 | stack - 0x78 | stack - 0x788 | stack - 0xa0 | stack - 0xaa0 | stack - 0xc88 | x23 | x8
  let mut v299: *mut *const (); // d0 | d1 | q1 | q2 | stack - 0x420 | stack - 0x470 | stack - 0x6e8 | stack - 0x780 | stack - 0x98 | x8
  let mut v300: *mut *const (); // d1 | q0 | q1 | stack - 0x418 | stack - 0x468 | stack - 0x6e0 | stack - 0x778 | stack - 0xc78
  let mut v301: *mut *const (); // d1 | q1 | stack - 0x400 | stack - 0x410 | stack - 0x6d8 | stack - 0x770 | x0 | x21
  let mut v302: *mut *const (); // d0 | d1 | q1 | stack - 0x408 | stack - 0x460 | stack - 0x6d0 | stack - 0x768 | stack - 0xc68
  let mut v303: [u8; 7]; // stack - 0x3ff
  let mut v304: *mut *const (); // d0 | q0 | stack - 0x3f8 | stack - 0x6c0 | stack - 0x758
  let mut v305: *mut *const (); // d1 | q0 | stack - 0x3f0 | stack - 0x6b8 | stack - 0x750 | stack - 0xae8 | x19 | x8 | x9
  let mut v306: *mut *const (); // d2 | q0 | q1 | stack - 0x3e8 | stack - 0x6b0 | stack - 0xc48
  let mut v307: *mut *const (); // d0 | q2 | stack - 0x3e0 | stack - 0x6a8 | stack - 0xc40
  let mut v308: *mut *const (); // d0 | q0 | stack - 0x3d8 | stack - 0x6a0 | stack - 0xc38
  let mut v309: *mut *const (); // d1 | q0 | stack - 0x3d0 | stack - 0x698 | stack - 0xc30 | x8
  let mut v310: *mut *const (); // q1 | stack - 0x3c8 | stack - 0xc28
  let mut v311: i64; // d1 | stack - 0x3c0 | stack - 0xc20
  let mut v312: *mut *const (); // q1 | stack - 0x3b8 | stack - 0xc18
  let mut v313: *mut *const (); // d0 | stack - 0x3b0 | stack - 0xc10
  let mut v314: u64; // q0 | stack - 0x3a8 | stack - 0xc08
  let mut v315: *mut *const (); // d0 | stack - 0x3a0 | stack - 0xc00
  let mut v316: *mut *const (); // q0 | stack - 0x398 | stack - 0xbf8
  let mut v317: *mut *const (); // d1 | stack - 0x390 | stack - 0xbf0
  let mut v318: u64; // q1 | stack - 0x388 | stack - 0xbe8
  let mut v319: *mut *const (); // stack - 0x380 | stack - 0xbe0 | x8
  let mut v320: u64; // stack - 0x330 | x23
  let mut v321: [u8; 16]; // q0 | stack - 0x328
  let mut v322: u8; // stack - 0x318
  let mut v323: [u8; 7]; // stack - 0x317
  let mut v324: u64; // stack - 0x2f0
  let mut v325: u64; // d0 | stack - 0x2e8 | stack - 0xb30
  let mut v326: u64; // q0 | stack - 0x2e0 | stack - 0xb28
  let mut v327: u64; // stack - 0x2d8 | stack - 0xb20 | x8
  let mut v328: u64; // stack - 0x2d0
  let mut v329: u64; // stack - 0x2c8
  let mut v330: u64; // stack - 0x2c0 | stack - 0xce0 | x0 | x28 | x9
  let mut v331: u64; // stack - 0x2b8
  let mut v332: u64; // d0 | stack - 0x130 | stack - 0x2b0
  let mut v333: u64; // q0 | stack - 0x128 | stack - 0x2a8
  let mut v334: *mut *const (); // stack - 0x120 | stack - 0x2a0 | x8
  let mut v335: *mut i64; // stack - 0x298
  let mut v336: *mut [u8; 16]; // stack - 0x290 | x0 | x22
  let mut v337: u64; // stack - 0x288
  let mut v338: *mut *const (); // q0 | stack - 0x280 | stack - 0xc98
  let mut v339: *mut *const (); // d1 | stack - 0x278 | stack - 0xc90
  let mut v340: *mut *const (); // q1 | stack - 0x270 | stack - 0xc88
  let mut v341: u64; // stack - 0x268
  let mut v342: *mut *const (); // q0 | stack - 0x260 | stack - 0xc78
  let mut v343: u64; // stack - 0x258
  let mut v344: *mut *const (); // q1 | stack - 0x250 | stack - 0xc68
  let mut v345: *mut *const (); // d0 | stack - 0x248 | stack - 0xc60
  let mut v346: u64; // q0 | stack - 0x240 | stack - 0xc58
  let mut v347: u64; // stack - 0x238 | stack - 0xc50 | x8
  let mut v348: i64; // stack - 0x230
  let mut v349: *mut *const (); // d0 | stack - 0x228 | stack - 0x490
  let mut v350: *mut *const (); // q0 | stack - 0x220 | stack - 0x488
  let mut v351: *mut *const (); // d1 | stack - 0x218 | stack - 0x480
  let mut v352: *mut *const (); // q1 | stack - 0x210 | stack - 0x478
  let mut v353: [u8; 16]; // q0 | stack - 0x208 | stack - 0x470
  let mut v354: [u8; 16]; // q1 | stack - 0x1f8 | stack - 0x460
  let mut v355: u64; // stack - 0x1e8
  let mut v356: *mut *const (); // stack - 0x1e0
  let mut v357: u64; // q0 | stack - 0x108 | stack - 0x1d8
  let mut v358: *mut *const (); // d1 | stack - 0x100 | stack - 0x1d0
  let mut v359: u8; // stack - 0x1c8 | stack - 0xf8
  let mut v360: [u8; 7]; // stack - 0x1c7 | stack - 0xf7
  let mut v361: u8; // stack - 0x1c0 | stack - 0xf0
  let mut v362: u64; // q2 | stack - 0x1bf | stack - 0xef
  let mut v363: u32; // stack - 0x1b6 | stack - 0xb08 | w9
  let mut v364: u16; // stack - 0x1b2 | stack - 0xb04 | w8
  let mut v365: u8; // stack - 0x1b0
  let mut v366: u8; // stack - 0x1ae
  let mut v367: *mut *const (); // stack - 0x120 | stack - 0x430 | x8
  let mut v368: *mut *const (); // d1 | stack - 0x100 | stack - 0xa88 | stack - 0xc88 | x19 | x8
  let mut v369: u8; // stack - 0xc80 | stack - 0xf8
  let mut v370: [u8; 7]; // stack - 0xc7f | stack - 0xf7
  let mut v371: u8; // stack - 0xf0
  let mut v372: u64; // q2 | stack - 0xef
  let mut v373: [u8; 7]; // stack - 0xe7
  let mut v374: u64; // stack - 0xa68 | stack - 0xe0 | x10
  let mut v375: *mut *const (); // stack - 0x430 | stack - 0xc0 | x8
  let mut v376: *mut *const (); // stack - 0xb0 | x21
  let mut v377: *mut *const (); // stack - 0xa8 | x21 | x8
  let mut v378: *mut *const (); // stack - 0xa0 | x8
  let mut v379: *mut *const (); // stack - 0x98 | x8
  let mut v380: *mut *const (); // q0 | stack - 0x88
  let mut v381: *mut *const (); // d1 | stack - 0x80
  let mut v382: *mut *const (); // q1 | stack - 0x3c5 | stack - 0x78 | w9
  
  if dat_1099e8100 != 0 {
    __RINvMNtNtCs82bWklYMk3w_3std4sync9once_lockINtB3_8OnceLockNtNtB7_4time7InstantE10initializeNCINvB2_11get_or_initNvMBV_BT_3nowE0zECs8hsSsqM5tuH_9delta_app(0x1099e80f0);
  }
  __RNvXs6_NtCs8hsSsqM5tuH_9delta_app3appNtB5_14StartupOptionsNtNtCs8oSmXJFo3OY_12clap_builder6derive14CommandFactory7command(v128);
  __RNvNtCs82bWklYMk3w_3std3env7args_os(&mut v129);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapNtNtB10_3env6ArgsOsNCNvXs_Cs4RG1YscUlhY_8clap_lexNtB3e_7RawArgsINtNtB29_7convert4FromB2O_E4from0EE9from_iterCs8hsSsqM5tuH_9delta_app(v130,&mut v129);
  if v253 >> 0xb & 1 != 0 {
    if v368 == core::ptr::null_mut__ {
// label_1002c8898:
      v165 = 0x1 as *mut *const ();
      /* kuna: unstructured goto to label_1002c889c */ panic!("kuna: unstructured goto to label_1002c889c");
    }
    v150 = *((v130._8_8_ + 8) as *mut u64);
    v153 = *((v130._8_8_ + 0x10) as *mut u64);
    if (__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_stem(v150,v153) == 0 || (__RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v129), v129 & 1 != 0)) {
      /* kuna: unstructured goto to label_1002c8898 */ panic!("kuna: unstructured goto to label_1002c8898");
    }
    v171 = v297;
    if (v297 as i64) <= -1 {
      v176 = core::ptr::null_mut__;
// label_1002c8d10:
      v177 = v178 as u8;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v176,v171);
// label_1002c8d1c:
      v190 = v147._8_8_ as *mut i32;
      if (*(v147._8_8_ as *mut i16) != 0x7572 || *((v147._8_8_ + 2) as *mut u8) != b'n' || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(v130,1,0) & 1 != 0)) {
// label_1002ca0fc:
        v296 = ((v147 as u64) >> 0x20) as u32;
        v129 = v147 as u32;
        v145 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v148,0x10934f490,&mut v129);
        v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(2,v148) as *mut *const ();
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(v130);
        if v147._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v147._8_8_,v147._0_8_,1);
        }
// label_1002ca1b0:
        if ((v192 - 1) as u64) <= 0xfffffffffffffffd {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v191,v192,1);
        }
        if &mut v194[-1] <= (0xfffffffffffffffd as *mut *const ()) {
// label_1002ca1e4:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v181,v194,1);
        }
        /* kuna: unstructured goto to label_1002ca1ec */ panic!("kuna: unstructured goto to label_1002ca1ec");
      }
      __RNvXs3_NtCs8hsSsqM5tuH_9delta_app8eval_runNtB5_7RunArgsNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(&mut v129,v130);
      v180 = CONCAT44(v296,v129);
      v151 = v145;
      if v180 != 0xffffffffffffffff { // branch-flip
        v193 = v297;
        v189 = v298;
        v165 = CONCAT71(v303,v144) as *mut *const ();
        v256 = v304;
        v257 = v305;
        v258 = v306;
        v259 = v307;
        v260 = v308;
        v261 = v309;
        v17._8_8_ = v300 as u64;
        v17._0_8_ = v299 as u64;
        v135 = v301;
        v254 = v302;
      }
      else {
        v180 = 0xfffffffffffffffe;
      }
// label_1002c8e2c:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(v130);
      if v147._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,v147._0_8_,1);
      }
      if v180 == 0xfffffffffffffffe {
        /* kuna: unstructured goto to label_1002ca1b0 */ panic!("kuna: unstructured goto to label_1002ca1b0");
      }
      v299 = v255;
      v300 = v256;
      v301 = v257;
      v302 = v258;
      v303 = ((v259 as u64) >> 8) as [u8; 7];
      v144 = SUB81(v259,0);
      v304 = v260;
      v305 = v261;
      v296 = SUB164(v132._0_16_,4);
      v129 = SUB164(v132._0_16_,0);
      v145 = v132._8_8_ as *mut *const ();
      v297 = v135;
      v298 = v254;
      v165 = v196;
      v132._8_8_ = v192;
      v170 = v191;
      v218 = v171;
// label_1002c8e8c:
      v255 = v293._0_8_ as *mut *const ();
      v256 = v293._8_8_ as *mut *const ();
      v257 = v294._0_8_ as *mut *const ();
      v258 = v294._8_8_ as *mut *const ();
      v259 = v295._0_8_ as *mut *const ();
      v260 = v295._8_8_ as *mut *const ();
      v12._8_8_ = v290 as u64;
      v12._0_8_ = v131 as u64;
      v254 = v292;
      v135 = v291;
      if v165 == 0xfffffffffffffffe as *mut *const () {
        v132._0_16_ = v12._0_16_;
        __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBV_(v197);
        v128._0_8_ = v197 as *mut *mut *const ();
        __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs8hsSsqM5tuH_9delta_app(v128);
        /* kuna: unstructured goto to label_1002ca0fc */ panic!("kuna: unstructured goto to label_1002ca0fc");
      }
      v203 = v291;
      v207 = ((v292 as u64) >> 0x30) as u16;
      v206 = ((v292 as u64) >> 0x10) as u32;
      v205 = ((v292 as u64) >> 8) as u8;
      v204 = SUB81(v292,0);
      v210._0_16_ = v294._0_16_;
      v208 = v293._0_8_ as *mut *const ();
      v209 = v293._8_8_ as *mut *const ();
      v211 = v295._0_8_ as *mut *const ();
      v212 = v295._8_8_ as *mut *const ();
      v200 = v131;
      v202 = ((v290 as u64) >> 8) as [u8; 7];
      v201 = SUB81(v290,0);
      v223 = CONCAT44(v296,v129);
      v225 = v297;
      v226 = v298;
      v224 = v145;
      v227 = CONCAT71(v303,v144);
      v228 = v304;
      v21._8_8_ = v302 as u64;
      v21._0_8_ = v301 as u64;
      v18._8_8_ = v300 as u64;
      v18._0_8_ = v299 as u64;
      v198 = ((v165 as u64) >> 0x20) as u32;
      v137 = v165 as u32;
      v199 = v197;
      v213 = v194;
      v215 = v195;
      v221 = v193;
      v229 = v305;
      v136 = v179;
      v214 = v181;
      v216 = v132._8_8_;
      v217 = v170;
      v219 = v180;
      v220 = v151;
      v222 = v189;
      v230 = v188;
      v231 = v184;
      v232 = v173;
      v233 = v186;
      v234 = v177;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs8hsSsqM5tuH_9delta_app(&mut v133);
      if 0xfffffffffffffffe <= v180 {
        v149 = CONCAT26(v207,CONCAT42(v206,CONCAT11(v205,v204)));
        if (((((v212 as u64 & 1 != 0 || (v212 as u64 & 0x100 != 0)) || ((v212 as u64 & 0x10000 != 0 || ((v200 != 0xffffffffffffffff as *mut *const () || (v149 != -1)))))) || (v212 as u64 & 0x1000000 != 0)) || (v210._0_8_ != -1)) && ((v149 == -1 || (v210._0_8_ != -1)))) {
          __RNvXs6_NtCs8hsSsqM5tuH_9delta_app3appNtB5_14StartupOptionsNtNtCs8oSmXJFo3OY_12clap_builder6derive14CommandFactory7command(&mut v129);
          v150 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(10,0x1073946ff,0x2e);
          __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error6formatCs8hsSsqM5tuH_9delta_app(v150,&mut v129);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs8oSmXJFo3OY_12clap_builder7builder7command7CommandECs8hsSsqM5tuH_9delta_app(&mut v129);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(&mut v137);
          v296 = ((v150 as u64) >> 0x20) as u32;
          v129 = v150 as u32;
          __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs8hsSsqM5tuH_9delta_app(&mut v129);
// label_1002ca198:
          v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(10,0x107395d5d,0x31) as *mut *const ();
          /* kuna: unstructured goto to label_1002ca1b0 */ panic!("kuna: unstructured goto to label_1002ca1b0");
        }
      }
      memcpy(&mut v135,&mut v136,0x108);
      v149 = v270;
      v132._8_8_ = v197 as i64;
      v132._0_8_ = v196 as u64;
      v270 = -2;
      if v149 != -2 {
        if v149 != -1 {
          v296 = ((v149 as u64) >> 0x20) as u32;
          v129 = v149 as u32;
          v302 = v277;
          v303 = ((v278 as u64) >> 8) as [u8; 7];
          v144 = v278 as u8;
          v304 = v279;
          v305 = v280;
          v306 = v281;
          v307 = v282;
          v308 = v283;
          v309 = v284;
          v145 = v271;
          v297 = v272;
          v298 = v273;
          v299 = v274;
          v300 = v275;
          v301 = v276;
          v244._8_8_ = v257 as u64;
          v244._0_8_ = v256 as u64;
          v245 = v258;
          v246 = v259;
          v248 = v261;
          v247 = v260;
          v249 = v262;
          v128._8_8_ = v255 as u64;
          v128._0_8_ = v254 as *mut *mut *const ();
          v254 = 0xffffffffffffffff as *mut *const ();
          v257 = 0xffffffffffffffff as *mut *const ();
          v260 = 0xffffffffffffffff as *mut *const ();
          v263 = 0;
          __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run3run(v128,&mut v129);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132); // return-dupe
          return;
        }
        if &mut v196[-1] <= (0xfffffffffffffffd as *mut *const ()) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v197,v196,1);
        }
        v11._8_8_ = v272 as u64;
        v11._0_8_ = v271 as u64;
        v135 = v273;
      }
      v171 = v259;
      v165 = core::ptr::null_mut__;
      if v260 == 0xffffffffffffffff as *mut *const () && v257 != 0xffffffffffffffff as *mut *const () {
        v165 = v258;
      }
      if (v257 != 0xffffffffffffffff as *mut *const () && (v260 == 0xffffffffffffffff as *mut *const ())) {
        if v259 != core::ptr::null_mut__ { // branch-flip
          __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&mut v129,v258,v259);
          v174 = v145;
          v28 = v296;
          v49 = v129;
          v149 = CONCAT44(v296,v129);
          if v149 == -1 {
            /* kuna: unstructured goto to label_1002c924c */ panic!("kuna: unstructured goto to label_1002c924c");
          }
          v151 = v297;
          __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v129,v145,v297);
          if CONCAT44(v296,v129) != 0 {
            __RNvNtCsf6Ugp14WWaS_9delta_app5paths31set_database_directory_argument(&mut v129);
            /* kuna: unstructured goto to label_1002c90a4 */ panic!("kuna: unstructured goto to label_1002c90a4");
          }
          v151 = v145;
          if v149 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v174,v149,1);
          }
        }
        else {
          v174 = 0x109561b60 as *mut *const ();
// label_1002c924c:
          v151 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v174) as *mut *const ();
        }
        v198 = ((v165 as u64) >> 0x20) as u32;
        v137 = v165 as u32;
        v199 = v171;
        v296 = ((&mut v137 as u64) >> 0x20) as u32;
        v129 = &mut v137 as u32;
        v145 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v128,0x10934f3c4,&mut v129);
        v244._8_8_ = v151 as u64;
        v296 = 0xffffffff;
        v129 = 0xffffffff;
        v150 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs8hsSsqM5tuH_9delta_app(v128,&mut v129);
        v296 = ((v150 as u64) >> 0x20) as u32;
        v129 = v150 as u32;
        __RNvNtCs8hsSsqM5tuH_9delta_app3app20report_startup_error(&mut v129);
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v129);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
        return;
      }
// label_1002c90a4:
      if v286 & 1 != 0 {
        __RNvNtCsNn12BVW0uK_4util9shell_env9print_env();
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
        return;
      }
      if v267 != -1 {
        __RNvCskcXK4d23cXF_7askpass4main(v268,v269);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
        return;
      }
      __RNvCsf6Ugp14WWaS_9delta_app21register_global_types();
      v165 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize() as *mut *const ();
      if v165 != core::ptr::null_mut__ {
        v131 = v165;
        __RNvNtCs8hsSsqM5tuH_9delta_app3app20report_startup_error(&mut v131);
        if (v264 != -1 || (v287 & 1 != 0)) {
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v131);
        }
        else {
          v198 = ((v165 as u64) >> 0x20) as u32;
          v137 = v165 as u32;
          v296 = ((&mut v137 as u64) >> 0x20) as u32;
          v129 = &mut v137 as u32;
          v145 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v128,0x107394748,&mut v129);
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v129,v128,0x109505050);
          v322 = 0;
          __RNvCs1sY6uTK8Jlt_13gpui_platform16current_platform(0);
          v150 = __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application16new_inaccessible();
          __RINvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB6_11Application3runNCNvNtCs8hsSsqM5tuH_9delta_app3app25show_tenant_startup_error0EBX_(__RINvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB6_11Application11with_assetsNtCs5m9Q77V1JaH_6assets6AssetsECs8hsSsqM5tuH_9delta_app(v150),&mut v129);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v137);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
        return;
      }
      if v264 != -1 {
        v23._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v265,v266);
        if SUB168(v23._0_16_,0) != 0 { // branch-flip
          __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(v138,SUB168(v23._0_16_,0),SUB168(v23._0_16_,8));
        }
        else {
          __RNCNvNtCs8hsSsqM5tuH_9delta_app3app4mains_0B5_(v138);
        }
        __RNvCshsjn5NEHUWB_7crashes12crash_server(v265,v266,v138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
        return;
      }
      if v289 & 1 == 0 {
        __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&mut v129,_JOINleftopen__,4);
        if v129 & 1 != 0 { // branch-flip
          if (v145 != 0xffffffffffffffff as *mut *const () && (v145 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v297,v145,1);
          }
          v139 = 0;
          v235 = 0;
          v150 = 0;
          v153 = 0;
        }
        else {
          v128._8_8_ = v297 as u64;
          v128._0_8_ = v145 as *mut *mut *const ();
          v244._0_8_ = v298 as u64;
          __RNCNvNtCs8hsSsqM5tuH_9delta_app3app4mains0_0B5_(&mut v139,v128);
          v150 = v139;
          v153 = v235;
        }
        v128._0_16_ = v132._0_16_;
        v244._0_8_ = v135 as u64;
        v132._0_8_ = 0xffffffffffffffff;
        __RNvNtCs8hsSsqM5tuH_9delta_app3app25open_request_from_startup(&mut v129,v128,v150,v153);
        v171 = CONCAT44(v296,v129) as *mut *const ();
        if v171 == 0xfffffffffffffffe as *mut *const () {
          v128._0_8_ = v145 as *mut *mut *const ();
          __RNvNtCs8hsSsqM5tuH_9delta_app3app20report_startup_error(v128);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v128);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
          return;
        }
        v178 = v298;
        v194 = v297;
        v174 = v145;
        __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&mut v140);
        v179 = (v288 as u64) as *mut *const ();
        v186 = v285;
        if v288 & 1 != 0 {
          __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v129,0x10739486c as *mut u8,0xf);
          v149 = CONCAT44(v296,v129);
          if 1 <= v149 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v145,v149,1);
            /* kuna: unstructured goto to label_1002c959c */ panic!("kuna: unstructured goto to label_1002c959c");
          }
          /* kuna: unstructured goto to label_1002c9594 */ panic!("kuna: unstructured goto to label_1002c9594");
        }
        /* kuna: unstructured goto to label_1002c959c */ panic!("kuna: unstructured goto to label_1002c959c");
      }
      __RNvNtCs15iMtICOo7S_15inline_terminal12pty_watchdog4main();
      /* kuna: unstructured goto to label_1002ca22c */ panic!("kuna: unstructured goto to label_1002ca22c");
    }
// label_1002c8de0:
    v165 = v145;
    if v171 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v176 = 0x1 as *mut *const ();
      v174 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v171,1) as *mut *const ();
      if v174 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1002c8d10 */ panic!("kuna: unstructured goto to label_1002c8d10");
      }
      memcpy(v174,v165,v171 as u64);
      v175 = v165;
    }
    else {
      v174 = 0x1 as *mut *const ();
    }
    v165 = v368;
    v132._8_8_ = v174 as i64;
    v132._0_8_ = v171 as u64;
    if v368 != core::ptr::null_mut__ {
      v368 = 0x1 as *mut *const ();
      v174 = (v130._8_8_ + 0x18) as *mut *const ();
      v165 = &mut v165[-1];
      v296 = ((v174 as u64) >> 0x20) as u32;
      v129 = v174 as u32;
      v170 = v130 as *mut *const ();
      v298 = 0x1 as *mut *const ();
      v301 = SUB168(dat_106fe7050,8);
      v300 = SUB168(dat_106fe7050,0);
      v151 = v132 as *mut *const ();
      __RNvXs1_NtNtCshxvaOLs88l5_5alloc3vec6spliceINtB5_6SpliceINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB10_5array4iter8IntoIterRNtNtB9_6string6StringKj1_ENvYB2a_INtNtB10_7convert4IntoNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringE4intoEENtNtNtB10_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v129);
      __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v129);
      if (v128._0_8_ != core::ptr::null_mut__ && (v244._0_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128._8_8_,v244._0_8_,1);
      }
      v128._0_16_ = ZEXT816(1) << 0x40;
      v23._8_8_ = 0;
      v23._0_8_ = v244._8_8_;
      v244._0_16_ = v23._0_16_ << 0x40;
      if (v251 != 0xffffffffffffffff as *mut *const () && (v251 != core::ptr::null_mut__)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v252,v251,1);
      }
      v251 = 0xffffffffffffffff as *mut *const ();
      __RNvMs3_NtNtCs8oSmXJFo3OY_12clap_builder7builder7commandNtB5_7Command9__do_parse(&mut v131,v128,v130,1);
      v194 = v176;
      if v132._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132._8_8_,v132._0_8_,1);
      }
      /* kuna: unstructured goto to label_1002c88f8 */ panic!("kuna: unstructured goto to label_1002c88f8");
    }
// label_1002c9f38:
    v149 = __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,1,0,0x10953b758);
// label_1002c9f50:
    v198 = ((v149 as u64) >> 0x20) as u32;
    v137 = v149 as u32;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107394889 as *mut u8,0x1f,&mut v137,0x109503cb0,0x109505240);
// label_1002c9f78:
    v150 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(0x1073948a8 as *mut u8,0x26);
    v296 = ((v150 as u64) >> 0x20) as u32;
    v129 = v150 as u32;
    __RNvNtCs8hsSsqM5tuH_9delta_app3app20report_startup_error(&mut v129);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v129);
// label_1002c9e24:
    if v165 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v151,v165,1);
    }
    if (v171 as i64) < 1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
      return;
    }
// label_1002c9da0:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v174,v171,1);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
    return;
  }
  v165 = core::ptr::null_mut__;
// label_1002c889c:
  if v253 >> 0x1a & 1 == 0 {
    if v113 <= v165 { // branch-flip
      v165 = &mut v165[1];
    }
    else {
      v130._8_8_ = SUB168(v19._0_16_,8);
      v166 = v130._8_8_ + v165 as i64 * 0x18;
      v165 = &mut v165[1];
      v23._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_name(*((v166 + 8) as *mut u64),*((v166 + 0x10) as *mut u64));
      v178 = v165;
      if (SUB168(v23._0_16_,0) != 0 && (__RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v129), CONCAT44(v296,v129) != 1)) {
        v171 = v297;
        v174 = v145;
        if v251 == 0xffffffffffffffff as *mut *const () {
          if (v297 as i64) <= -1 {
            v176 = core::ptr::null_mut__;
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v297);
            /* kuna: unstructured goto to label_1002c8de0 */ panic!("kuna: unstructured goto to label_1002c8de0");
          }
          if v297 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(SUB168(v23._0_16_,0),SUB168(v23._0_16_,8),v165);
            v176 = 0x1 as *mut *const ();
            v152 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v171,1) as *mut ();
            if v152 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1002c8d10 */ panic!("kuna: unstructured goto to label_1002c8d10");
            }
            memcpy(v152,v174,v171 as u64);
            v175 = v174;
          }
          else {
            v152 = 0x1 as *mut ();
          }
          v251 = v171;
          v252 = v152;
        }
      }
      else {
      }
    }
  }
  __RNvMs3_NtNtCs8oSmXJFo3OY_12clap_builder7builder7commandNtB5_7Command9__do_parse(&mut v131,v128,v130,v165);
  v194 = v176;
// label_1002c88f8:
  if v368 != core::ptr::null_mut__ {
    v158 = (v130._8_8_ + 8) as *mut u64;
    v165 = v368;
    loop {
      if v158[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v158,v158[-1],1);
      }
      v158 = &mut v158[3];
      v165 = &mut v165[-1];
      if !(v165 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v130._0_8_ as *mut *const () != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130._8_8_,v130._0_8_ * 0x18,8);
  }
  memcpy(v132,v128,0x308);
  if v131 == 0xffffffffffffffff as *mut *const () {
    v165 = v290;
    memcpy(&mut v129,v128,0x308);
    v130._0_8_ = v165 as u64;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs8oSmXJFo3OY_12clap_builder7builder7command7CommandECs8hsSsqM5tuH_9delta_app(&mut v129);
    __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs8hsSsqM5tuH_9delta_app(v130);
// label_1002c9fd0:
    v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x10739556d,0x3d) as *mut *const ();
    /* kuna: unstructured goto to label_1002c9fec */ panic!("kuna: unstructured goto to label_1002c9fec");
  }
  v13._8_8_ = v292 as u64;
  v13._0_8_ = v291 as u64;
  v133 = v131;
  v241 = v290;
  v242._0_16_ = v293._0_16_;
  v243 = v294._0_8_;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs8oSmXJFo3OY_12clap_builder7builder7command7CommandECs8hsSsqM5tuH_9delta_app(v132);
  v171 = 0x107395555 as *mut *const ();
  v174 = 0xd as *mut *const ();
  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x107395555,0xd);
  v131 = 0x107395555 as *mut *const ();
  v290 = 0xd as *mut *const ();
  v165 = v132._8_8_ as *mut *const ();
  if v132._0_8_ == 2 {
    v179 = v254;
    v170 = v135;
    v196 = v132._8_8_ as *mut *const ();
    v197 = v135;
    __RNvXs0_NtCs8hsSsqM5tuH_9delta_app8eval_runNtB5_17DatabaseSelectionNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(&mut v129,&mut v133);
    v175 = v145;
    v194 = CONCAT44(v296,v129) as *mut *const ();
    v151 = v145;
    if v194 != 0xfffffffffffffffe as *mut *const () {
      v291 = v297;
      v292 = v298;
      v293._8_8_ = v300 as u64;
      v293._0_8_ = v299 as u64;
      v20._8_8_ = v302 as u64;
      v20._0_8_ = v301 as u64;
      v22._1_7_ = v303;
      v22[0] = v144;
      v22._8_8_ = v304 as u64;
      v290 = v145;
      v178 = 0x107395562 as *mut *const ();
      v171 = 0xb as *mut *const ();
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x107395562,0xb);
      v130._8_8_ = 0xb;
      v130._0_8_ = 0x107395562;
      if v132._0_8_ != 2 {
        /* kuna: unstructured goto to label_1002c953c */ panic!("kuna: unstructured goto to label_1002c953c");
      }
      v188 = v132[8];
      if v132[8] == 0x2 {
        /* kuna: unstructured goto to label_1002c9fd0 */ panic!("kuna: unstructured goto to label_1002c9fd0");
      }
      v178 = 0x106fee0f0 as *mut *const ();
      v171 = 0x8 as *mut *const ();
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x106fee0f0,8);
      v130._8_8_ = 8;
      v130._0_8_ = 0x106fee0f0;
      if v132._0_8_ != 2 {
        /* kuna: unstructured goto to label_1002c953c */ panic!("kuna: unstructured goto to label_1002c953c");
      }
      v184 = v132[8];
      if v132[8] == 0x2 {
        v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x1073955aa,0x3a) as *mut *const ();
// label_1002c9fec:
        if 1 <= (v171 as i64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v165,v171,1);
        }
        if (v292 != 0xffffffffffffffff as *mut *const () && (v292 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v293._0_8_,v292,1);
        }
        if (v294._0_8_ != -1 && (v294._0_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v294._8_8_,v294._0_8_,1);
        }
        /* kuna: unstructured goto to label_1002ca1fc */ panic!("kuna: unstructured goto to label_1002ca1fc");
      }
      v178 = 0x1073955e4 as *mut *const ();
      v171 = 0x9 as *mut *const ();
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x1073955e4,9);
      v130._8_8_ = 9;
      v130._0_8_ = 0x1073955e4;
      if v132._0_8_ != 2 {
        /* kuna: unstructured goto to label_1002c953c */ panic!("kuna: unstructured goto to label_1002c953c");
      }
      v173 = v132[8];
      v174 = (v132[8] as u64) as *mut *const ();
      if v132[8] == 2 {
        v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x1073955ed,0x3b) as *mut *const ();
        /* kuna: unstructured goto to label_1002c9fec */ panic!("kuna: unstructured goto to label_1002c9fec");
      }
      v178 = 0x107395628 as *mut *const ();
      v171 = 0xb as *mut *const ();
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x107395628,0xb);
      v130._8_8_ = 0xb;
      v130._0_8_ = 0x107395628;
      if v132._0_8_ != 2 {
        /* kuna: unstructured goto to label_1002c953c */ panic!("kuna: unstructured goto to label_1002c953c");
      }
      v186 = v132[8];
      if v132[8] == 0x2 {
        v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x107395633,0x3d) as *mut *const ();
        /* kuna: unstructured goto to label_1002c9fec */ panic!("kuna: unstructured goto to label_1002c9fec");
      }
      v171 = 0xd as *mut *const ();
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x107395670,0xd);
      v130._8_8_ = 0xd;
      v130._0_8_ = 0x107395670;
      if v132._0_8_ != 2 {
// label_1002c953c:
        v145 = SUB168(v132._0_16_,8);
        v296 = SUB164(v132._0_16_,4);
        v129 = SUB164(v132._0_16_,0);
        v128._0_8_ = v130 as *mut *mut *const ();
        /* kuna: unstructured goto to label_1002c9558 */ panic!("kuna: unstructured goto to label_1002c9558");
      }
      v178 = v254;
      v181 = v135;
      v194 = v132._8_8_ as *mut *const ();
      v171 = 0xc as *mut *const ();
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x10739567d,0xc);
      v130._8_8_ = 0xc;
      v130._0_8_ = 0x10739567d;
      if v132._0_8_ != 2 {
        /* kuna: unstructured goto to label_1002c953c */ panic!("kuna: unstructured goto to label_1002c953c");
      }
      v195 = v178;
      v177 = v132[8];
      v178 = (v132[8] as u64) as *mut *const ();
      if v132[8] != 2 {
        v151 = 0x1073956c7 as *mut *const ();
        v171 = 0x7 as *mut *const ();
        __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v132,&mut v133,0x1073956c7,7);
        v130._8_8_ = 7;
        v130._0_8_ = 0x1073956c7;
        if v132._0_8_ == 2 {
          v171 = v254;
          v170 = v135;
          v218 = v254;
          if v243 == 0 {
            v180 = 0xfffffffffffffffe;
            v189 = v168;
            /* kuna: unstructured goto to label_1002c8e8c */ panic!("kuna: unstructured goto to label_1002c8e8c");
          }
          v1 = *((v243 + 8) as *mut *mut i32);
          if *((v243 + 0x10) as *mut i64) != 4 { // branch-flip
            if (*((v243 + 0x10) as *mut i64) != 3 || (v169 = 0x7572 as *mut *const (), *(v1 as *mut i16) != 0x7572 || *((v1 as i64 + 2) as *mut u8) != b'n')) {
// label_1002c8bfc:
              v180 = 0xfffffffffffffffe;
              v189 = v169;
              /* kuna: unstructured goto to label_1002c8e8c */ panic!("kuna: unstructured goto to label_1002c8e8c");
            }
          }
          else if *v1 != 0x6e65706f {
            /* kuna: unstructured goto to label_1002c8bfc */ panic!("kuna: unstructured goto to label_1002c8bfc");
          }
          v191 = v135;
          v192 = v132._8_8_;
          __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v128,&mut v133);
          if v128._0_8_ != 0xffffffffffffffff as *mut *mut *const () {
            v147._0_16_ = v128._0_16_;
            v367 = v244._0_8_ as *mut *const ();
            v130._8_8_ = v245 as u64;
            v130._0_8_ = v244._8_8_;
            v370 = ((v247 as u64) >> 8) as [u8; 7];
            v369 = SUB81(v247,0);
            v368 = v246;
            v10._8_8_ = v249;
            v10._0_8_ = v248 as u64;
            v373 = ((v249 as u64) >> 8) as [u8; 7];
            v372 = SUB168(v10._0_16_,1);
            v371 = SUB81(v248,0);
            v374 = v250;
            if v244._0_8_ as *mut *const () == 0x3 as *mut *const () {
              /* kuna: unstructured goto to label_1002c8d1c */ panic!("kuna: unstructured goto to label_1002c8d1c");
            }
            if ((v244._0_8_ as *mut *const () == 0x4 as *mut *const () && (v190 = v128._8_8_ as *mut i32, *(v128._8_8_ as *mut i32) == 0x6e65706f)) && (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(v130,1,0) & 1 == 0)) {
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs8hsSsqM5tuH_9delta_app(&mut v134,v130,0x107395df6,6);
              v146._8_8_ = 6;
              v146._0_8_ = 0x107395df6;
              if v134 != 0x2 as *mut *mut u8 {
                v145 = v376;
                v296 = ((v134 as u64) >> 0x20) as u32;
                v129 = v134 as u32;
                v298 = v378;
                v297 = v377;
                v299 = v379;
                v154 = v146;
                v380 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
                v165 = &mut v129 as *mut *const ();
                v382 = __RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109363862,&mut v141,0x109554470);
                /* kuna: unstructured goto to label_1002c9f38 */ panic!("kuna: unstructured goto to label_1002c9f38");
              }
              if v376 != 0xfffffffffffffffe as *mut *const () { // branch-flip
                v193 = v377;
                v189 = v378;
                v180 = 0xffffffffffffffff;
                v151 = v376;
              }
              else {
                v180 = 0xfffffffffffffffe;
                v151 = v377;
              }
              /* kuna: unstructured goto to label_1002c8e2c */ panic!("kuna: unstructured goto to label_1002c8e2c");
            }
            /* kuna: unstructured goto to label_1002ca0fc */ panic!("kuna: unstructured goto to label_1002ca0fc");
          }
          /* kuna: unstructured goto to label_1002ca198 */ panic!("kuna: unstructured goto to label_1002ca198");
        }
        /* kuna: unstructured goto to label_1002c953c */ panic!("kuna: unstructured goto to label_1002c953c");
      }
      v151 = __RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs8hsSsqM5tuH_9delta_app(9,0x107395689,0x3e) as *mut *const ();
      if (&mut (v194 as u64)[-1] as *mut *const ()) <= (0xfffffffffffffffd as *mut *const ()) {
        /* kuna: unstructured goto to label_1002ca1e4 */ panic!("kuna: unstructured goto to label_1002ca1e4");
      }
// label_1002ca1ec:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app8eval_run17DatabaseSelectionEBF_(&mut v131);
    }
// label_1002ca1fc:
    if &mut v196[-1] <= (0xfffffffffffffffd as *mut *const ()) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v197,v196,1);
    }
    __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBV_(v151);
    v128._0_8_ = v151 as *mut *mut *const ();
    __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs8hsSsqM5tuH_9delta_app(v128);
    (*(SoftwareBreakpoint(1,0x1002ca228) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v296 = SUB164(v132._0_16_,4);
  v129 = SUB164(v132._0_16_,0);
  v128._0_8_ = &mut v131;
// label_1002c9558:
  v128._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app as u64;
  v244._8_8_ = __RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
  v244._0_8_ = &mut v129 as u64;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109363862,v128,0x109554470);
  v149 = v161;
// label_1002c9594:
  if v149 == -1 {
    /* kuna: unstructured goto to label_1002c9f78 */ panic!("kuna: unstructured goto to label_1002c9f78");
  }
// label_1002c959c:
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v129,0x10739486c as *mut u8,0xf);
  v149 = CONCAT44(v296,v129);
  if 1 <= v149 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v145,v149,1);
  }
  if (v149 == -1 || (v179 as u64 & 1 != 0)) {
    __RNvMNtCs8hsSsqM5tuH_9delta_app10ipc_serverNtB2_9IpcServer4bind(&mut v129,v236,v237);
    v182 = CONCAT44(v296,v129);
    if v182 != -1 {
      v131 = v145;
      v290 = v297;
      v291 = v298;
      v292 = v299;
      v19._8_8_ = v301 as u64;
      v19._0_8_ = v300 as u64;
      v294._9_7_ = v303;
      v294[8] = v144;
      v294._0_8_ = v302 as u64;
      /* kuna: unstructured goto to label_1002c961c */ panic!("kuna: unstructured goto to label_1002c961c");
    }
    if v179 as u64 & 1 != 0 {
// label_1002c9e2c:
      v128._0_8_ = v145 as *mut *mut *const ();
      __RNvNtCs8hsSsqM5tuH_9delta_app3app20report_startup_error(v128);
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v128);
      /* kuna: unstructured goto to label_1002c9e24 */ panic!("kuna: unstructured goto to label_1002c9e24");
    }
    v23._0_16_ = __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error10root_cause(&mut v145);
    (**((SUB168(v23._0_16_,8) + 0x38) as *mut *mut *const ()))(v128);
    if (v128._8_8_ != 0xc457902494c4254 || v128._0_8_ != 0x9521499ea92ebba7 as *mut *mut *const () || (v150 = *SUB168(v23._0_16_,0), __RNCNvNtCs8hsSsqM5tuH_9delta_app3app4mains1_0B5_(v150) == 0)) {
      /* kuna: unstructured goto to label_1002c9e2c */ panic!("kuna: unstructured goto to label_1002c9e2c");
    }
    v198 = ((v145 as u64) >> 0x20) as u32;
    v137 = v145 as u32;
    if v287 & 1 != 0 {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v137);
      /* kuna: unstructured goto to label_1002c9e24 */ panic!("kuna: unstructured goto to label_1002c9e24");
    }
    v128._8_8_ = v174 as u64;
    v128._0_8_ = v171 as *mut *mut *const ();
    v244._8_8_ = v178 as u64;
    v244._0_8_ = v194 as u64;
    v149 = __RNvNtCs8hsSsqM5tuH_9delta_app10ipc_server12forward_open(v236,v237,v128);
    if v149 != 0 {
      v128._0_8_ = v149 as *mut *mut *const ();
      __RNvNtCs8hsSsqM5tuH_9delta_app3app20report_startup_error(v128);
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v128);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v137);
// label_1002c9edc:
    if v171 == core::ptr::null_mut__ {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8hsSsqM5tuH_9delta_app3app14StartupOptionsEBF_(v132);
      return;
    }
    /* kuna: unstructured goto to label_1002c9da0 */ panic!("kuna: unstructured goto to label_1002c9da0");
  }
  v182 = -1;
// label_1002c961c:
  if v171 != 0xffffffffffffffff as *mut *const () { // branch-flip
    v198 = ((v171 as u64) >> 0x20) as u32;
    v137 = v171 as u32;
    v199 = v174;
    v136 = v194;
    __RNvNtCs8hsSsqM5tuH_9delta_app3app20parse_startup_target(&mut v129,&mut v137);
    memcpy(v128,&mut v129,0x110);
    v146._0_16_ = v321._0_16_;
    v238 = CONCAT71(v323,v322);
    v150 = v320;
  }
  else {
    v150 = 0xfffffffffffffffe;
  }
  __RNvNtCs8hsSsqM5tuH_9delta_app3app16open_session_log(&mut v137,v236,v237);
  if v137 != 1 { // branch-flip
    v28 = v198;
    v162 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(4,4) as *mut u32;
    *v162 = v28;
  }
  else {
    v130._0_8_ = v199 as u64;
    v296 = ((&mut v140 as u64) >> 0x20) as u32;
    v129 = &mut v140 as u32;
    v145 = __RNvXsa_NtCsbDOmPPY3Dh7_4path8abs_pathNtB5_10AbsPathBufNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v165 = v130 as *mut *const ();
    v298 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
    __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10934f3de,&mut v129);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v130);
    v162 = core::ptr::null_mut__;
  }
  v153 = __RNvNtCsfLEkePThmz9_10log_viewer6logger4init(3,v162,0x109505110);
  __RNvNtCs82bWklYMk3w_3std3env11current_exe(&mut v133);
  if v133 != 0xffffffffffffffff as *mut *const () { // branch-flip
    v8._8_8_ = v241 as u64;
    v8._0_8_ = v133 as u64;
    v368 = v13._0_8_ as *mut *const ();
    __RINvMsi_NtCs82bWklYMk3w_3std7processNtB6_7Command3newNtNtB8_4path7PathBufECs8hsSsqM5tuH_9delta_app(&mut v137,v130);
    __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v137,0x10739487b as *mut u8,0xe);
    v315 = v220;
    v316 = v221;
    v317 = v222;
    v318 = v223;
    v319 = v224;
    v307 = v212;
    v308 = v213;
    v309 = v214;
    v310 = v215;
    v313 = v218;
    v314 = v219;
    v311 = v216;
    v312 = v217;
    v165 = CONCAT71(v202,v201) as *mut *const ();
    v171 = CONCAT26(v207,CONCAT42(v206,CONCAT11(v205,v204))) as *mut *const ();
    v300 = v203;
    v302 = v208;
    v305 = v210._8_8_ as *mut *const ();
    v306 = v211;
    v303 = ((v209 as u64) >> 8) as [u8; 7];
    v144 = SUB81(v209,0);
    v304 = v210._0_8_ as *mut *const ();
    v298 = v200;
    v297 = v136;
    v145 = v199;
    v296 = v198;
    v129 = v137;
    v154 = __RNvNtCs15iMtICOo7S_15inline_terminal12pty_watchdog4init(&mut v129) as *mut u8;
    if v154 != core::ptr::null_mut__ {
      v141 = v154;
      if 2 <= dat_109a3e0f8 {
        v167 = &mut v141;
        v376 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
        v296 = 1;
        v129 = 0x6fee706;
        v145 = 0xe as *mut *const ();
        v297 = 0x106fee706 as *mut *const ();
        v298 = 0xe as *mut *const ();
        v299 = 0x109505160 as *mut *const ();
        __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs8hsSsqM5tuH_9delta_app(0x10934f413,&mut v134,2,&mut v129,0);
      }
      v149 = -0x80;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs8hsSsqM5tuH_9delta_app(&mut (&mut Stackfffffffffffffff0)[v149]); // crossjump-dupe
    }
  }
  else {
    v130._0_8_ = v241 as u64;
    if 2 <= dat_109a3e0f8 {
      v198 = ((v130 as u64) >> 0x20) as u32;
      v137 = v130 as u32;
      v199 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      v296 = 1;
      v129 = 0x6fee706;
      v145 = 0xe as *mut *const ();
      v297 = 0x106fee706 as *mut *const ();
      v298 = 0xe as *mut *const ();
      v299 = 0x109505178 as *mut *const ();
      __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs8hsSsqM5tuH_9delta_app(0x10934f43d,&mut v137,2,&mut v129,0);
    }
    v149 = -0x100;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs8hsSsqM5tuH_9delta_app(&mut (&mut Stackfffffffffffffff0)[v149]);
  }
  __RNvCs1sY6uTK8Jlt_13gpui_platform16current_platform(0);
  v174 = __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application16new_inaccessible() as *mut *const ();
  __RINvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB6_11Application11with_assetsNtCs5m9Q77V1JaH_6assets6AssetsECs8hsSsqM5tuH_9delta_app(v174);
  if v287 & 1 != 0 {
    v174 = __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application14with_windowing(v174,0) as *mut *const ();
  }
  v142 = v174;
  __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application19background_executor(&mut v129,&mut v142);
  v165 = v145;
  v14 = CONCAT44(v296,v129) as *mut i64;
  v149 = *v14;
  *v14 = v149 + 1;
  if v149 < 0 {
    (*(SoftwareBreakpoint(1,0x1002ca228) as *mut *const ()))();
    return;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui8executor18BackgroundExecutorECs8hsSsqM5tuH_9delta_app(&mut v129);
  v165 = __RNvMNtCsljYkpZbVMBP_8delta_fs7real_fsNtB2_6RealFs3new(v14,v165) as *mut *const ();
  __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&mut v129);
  v171 = v145;
  __RNvXs_NtCsljYkpZbVMBP_8delta_fs7real_fsNtB4_6RealFsNtB6_2Fs14create_dir_all(&mut v137,&mut v165[0x10],v145,v297);
  v149 = __RINvNtCs2J3pRSDNvAu_16futures_executor10local_pool8block_onINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtNtB1H_2io5error5ErrorEEECs8hsSsqM5tuH_9delta_app(&mut v137);
  if v149 != 0 {
    /* kuna: unstructured goto to label_1002c9f50 */ panic!("kuna: unstructured goto to label_1002c9f50");
  }
  if CONCAT44(v296,v129) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v171,CONCAT44(v296,v129),1);
  }
  __RNvNtCsf6Ugp14WWaS_9delta_app9system_id14load_or_create(&mut v141);
  v149 = *(v165 as *mut i64);
  *(v165 as *mut i64) = v149 + 1;
  if v149 < 0 {
    (*(SoftwareBreakpoint(1,0x1002ca228) as *mut *const ()))();
    return;
  }
  __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&mut v133);
  v171 = v241;
  v303 = ((v165 as u64) >> 8) as [u8; 7];
  v144 = SUB81(v165,0);
  v304 = 0x109505190 as *mut *const ();
  v305 = v241;
  v306 = v13._0_8_ as *mut *const ();
  v310._0_4_ = CONCAT13(v382._0_1_,v310 as [u8; 3]);
  v310 = (CONCAT53(v310._3_5_,v310 as [u8; 3]) & 0xffffffffff00ffff) as *mut *const ();
  __RINvNtCs2J3pRSDNvAu_16futures_executor10local_pool8block_onNCNvMs_NtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycleNtB12_19OnboardingLifecycle4load0ECs8hsSsqM5tuH_9delta_app(&mut v137,&mut v129);
  v3 = CONCAT44(v198,v137);
  v130._8_8_ = v136 as u64;
  v130._0_8_ = v199 as u64;
  v369 = v201;
  v368 = v200;
  v6._7_8_ = v203 as u64;
  v6._0_7_ = v202;
  v6[0xf] = v204;
  v372 = SUB168(v6._0_16_,8);
  v2 = SUB81(v203,0);
  v370 = v202;
  v239 = v206;
  v240 = v207;
  if v133 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v171,v133,1);
  }
  v296 = ((&mut v165[0x10] as u64) >> 0x20) as u32;
  v129 = &mut v165[0x10] as u32;
  v145 = 0x109505190 as *mut *const ();
  v144 = 0;
  __RINvNtCs2J3pRSDNvAu_16futures_executor10local_pool8block_onNCNvMs_NtCs8hsSsqM5tuH_9delta_app13window_boundsNtB12_23WindowBoundsPersistence7preload0EB14_(&mut v137,&mut v129);
  __RNvMs3_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiveruE8constantCs8hsSsqM5tuH_9delta_app(&mut v129);
  v14 = CONCAT44(v296,v129) as *mut i64;
  v149 = *v14;
  *v14 = v149 + 1;
  if v149 < 0 {
    (*(SoftwareBreakpoint(1,0x1002ca228) as *mut *const ()))();
    return;
  }
  v15._4_4_ = v296;
  v15._0_4_ = v129;
  v15._8_8_ = v145 as u64;
  v367 = v297;
  v23._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBT_6string6StringEECs8hsSsqM5tuH_9delta_app();
  v163 = SUB168(v23._0_16_,8);
  __RINvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB6_11Application12on_open_urlsNCNvNtCs8hsSsqM5tuH_9delta_app3app4mains2_0EB17_(&mut v142,SUB168(v23._0_16_,0));
  v155 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x20) as *mut [u8; 16];
  *(v155[1] as *mut u64) = 0;
  *(&mut v155[1][8] as *mut u64) = 0;
  *v155 = dat_106fe7120;
  __RINvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB6_11Application9on_reopenNCNvNtCs8hsSsqM5tuH_9delta_app3app4mains3_0EB13_(&mut v142,v155);
  __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application19background_executor(&mut v133,&mut v142);
  v149 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x608);
  *((v149 + 0x600) as *mut u8) = 0;
  __RINvMs_NtCsknDSj2gI8Pz_4gpui8executorNtB5_18BackgroundExecutor19spawn_with_priorityTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB21_6option6OptionNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtNtB1o_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEINtNtB21_3pin3PinINtNtB1o_5boxed3BoxDNtNtNtB21_6future6future6Futurep6OutputB1j_NtNtB21_6marker4SendEL_EEECs8hsSsqM5tuH_9delta_app(&mut v129,&mut v133,2,v149,0x109505258,0x109505278);
  v23._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskNtCsd3o7nXBhynO_6thread8ThreadIdEE3newCs8hsSsqM5tuH_9delta_app(&mut v129);
  v151 = SUB168(v23._0_16_,8);
  v171 = SUB168(v23._0_16_,0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui8executor18BackgroundExecutorECs8hsSsqM5tuH_9delta_app(&mut v133);
  __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application19background_executor(&mut v134,&mut v142);
  __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(v143);
  __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCsghpBqRFaYSg_4uuid4UuidNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(&mut v129,v143);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v162 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
  if v162 != core::ptr::null_mut__ { // branch-flip
    *(&mut v162[1] as *mut u16) = 0x312e;
    *v162 = 0x30322e30;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v156 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
    if v156 != core::ptr::null_mut__ {
      *(&mut v156[1] as *mut u8) = 0x61;
      *v156 = 0x746c6564;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v157 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
      if v157 != core::ptr::null_mut__ {
        *(&mut v157[1] as *mut u16) = 0x656c;
        *v157 = 0x62617473;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v158 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1) as *mut u64;
        if v158 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *v158 = dat_106fef3ec;
        v158[1] = dat_106fef3f4;
        *(&mut v158[2] as *mut [u8; 16]) = dat_106fef3fc;
        v158[4] = dat_106fef40c;
        v16._4_4_ = v296;
        v16._0_4_ = v129;
        v16._8_8_ = v145 as u64;
        v375 = v297;
        __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application19background_executor(&mut v133,&mut v142);
        __RNvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB5_11Application19background_executor(&mut v129,&mut v142);
        v159 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x210) as *mut u64;
        *v159 = v148._0_8_;
        v159[1] = v148._8_8_;
        v159[5] = dat_106fed530;
        v159[6] = dat_106fed538;
        v159[8] = dat_106fed540;
        v159[9] = dat_106fed548;
        v159[0xb] = dat_106fe7140;
        v159[0xc] = dat_106fe7148;
        v159[0xf] = CONCAT44(v296,v129);
        v159[0x10] = v145 as u64;
        v159[0x11] = v297 as u64;
        v159[0x12] = v298 as u64;
        v9._8_8_ = v241 as u64;
        v9._0_8_ = v133 as u64;
        *(&mut v159[0x13] as *mut [u8; 16]) = v9._0_16_;
        v159[2] = v375 as u64;
        v159[3] = 6;
        v159[4] = v162 as u64;
        v159[7] = v156 as u64;
        v159[10] = v157 as u64;
        v159[0xd] = v158 as u64;
        v159[0xe] = 0x28;
        *(&mut v159[0x15] as *mut [u8; 16]) = v13._0_16_;
        *(&mut v159[0x41] as *mut u8) = 0;
        v23._0_16_ = __RINvMs_NtCsknDSj2gI8Pz_4gpui8executorNtB5_18BackgroundExecutor19spawn_with_priorityINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtNtCsbsGshrb5f6t_10minidumper3ipc6client6ClientEINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtB1o_5boxed3BoxDNtNtNtB2L_6future6future6Futurep6OutputB1j_NtNtB2L_6marker4SendEL_EEECs8hsSsqM5tuH_9delta_app(&mut v134,2,v159,0x109505290,0x1095052b0);
        v164 = SUB168(v23._0_16_,8);
        v160 = SUB168(v23._0_16_,0);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui8executor18BackgroundExecutorECs8hsSsqM5tuH_9delta_app(&mut v134);
        v301 = v165;
        v302 = 0x109505190 as *mut *const ();
        v2 = SUB81(v179,0);
        v296 = ((v141 as u64) >> 0x20) as u32;
        v129 = v141 as u32;
        v145 = v380;
        v297 = v381;
        v298 = v382;
        v361 = v371;
        v362 = v372;
        v358 = v368;
        v360 = v370;
        v359 = v369;
        v356 = v130._0_8_ as *mut *const ();
        v357 = v130._8_8_;
        v363 = v239;
        v364 = v240;
        v5 = CONCAT71(v202,v201);
        v7 = CONCAT26(v207,CONCAT42(v206,CONCAT11(v205,v204)));
        v342 = v203;
        v344 = v208;
        v345 = v209;
        v346 = v210._0_8_;
        v4 = CONCAT44(v198,v137);
        v338 = v199;
        v339 = v136;
        v340 = v200;
        v347 = v210._8_8_;
        v334 = v367;
        v332 = v147._0_8_;
        v333 = v147._8_8_;
        v330 = v153;
        memcpy(&mut v144,v128,0x110);
        v325 = v146._0_8_;
        v326 = v146._8_8_;
        v327 = v238;
        v349 = v131;
        v350 = v290;
        v351 = v291;
        v352 = v292;
        v353._0_16_ = v293._0_16_;
        v354._0_16_ = v294._0_16_;
        v336 = v155;
        __RINvMs2_NtCsknDSj2gI8Pz_4gpui3appNtB6_11Application3runNCNvNtCs8hsSsqM5tuH_9delta_app3app4mains8_0EBX_(v174,&mut v129);
        /* kuna: unstructured goto to label_1002c9edc */ panic!("kuna: unstructured goto to label_1002c9edc");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // crossjump-dupe
    }
  }
  else {
// label_1002ca22c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28);
}