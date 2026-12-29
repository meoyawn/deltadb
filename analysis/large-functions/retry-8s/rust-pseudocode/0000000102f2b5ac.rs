// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102f2b5ac; symbol: __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut ()) // return-dupe x2
{
  let mut v1: *mut u8; // x1
  let mut v2: u32; // stack - 0x5d5 | w8
  let mut v3: u64; // tmp
  let mut v4: *mut *mut *mut *mut *mut i64; // x9
  let mut v5: [u8; 16]; // d1 | q0 | q1 | q2 | ram 0x10967f208 | ram 0x10967f210 | stack - 0x1d0 | stack - 0x448 | stack - 0x5a8 | stack - 0x5b0 | stack - 0x5b7 | stack - 0x6f8 | stack - 0x700 | stack - 0x7b0 | x1 | x28 | x8
  let mut v6: [u8; 16]; // q0 | ram 0x10967f1f8 | stack - 0x658 | stack - 0x660 | stack - 0x6f0
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x270 | stack - 0x5b7 | stack - 0x5b8 | stack - 0x5bf | stack - 0x5c0
  let mut v8: [u8; 16]; // q0 | stack - 0x250 | stack - 0x5b7 | stack - 0x5b8 | stack - 0x5bf | stack - 0x5c0
  let mut v9: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x5a0 | stack - 0x5a7
  let mut v10: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x6b8 | stack - 0x738 | x21 | x22 | x24 | x25
  let mut v11: [u8; 15]; // stack - 0x474 | stack - 0x478 | stack - 0x47d | stack - 0x47f | stack - 0x5f0
  let mut v12: [u8; 16]; // q0 | q3 | stack - 0x610 | x1:x0
  let mut v13: [u8; 16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x39f
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x2a7 | stack - 0x38f | stack - 0xf8
  let mut v15: u32; // stack - 0x484 | stack - 0x5cc | w26 | w9
  let mut v16: u8; // stack - 0x5c8 | w9
  let mut v17: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x6c8 | x8 | x9
  let mut v18: u8; // stack - 0x480 | w23 | w28
  let mut v19: u32; // stack - 0x478
  let mut v20: u32; // stack - 0x478
  let mut v21: u64; // stack - 0x1d0 | stack - 0x448 | stack - 0x7b0 | x1 | x28
  let mut v22: [u8; 16]; // q0 | q1 | stack - 0x620 | stack - 0x650
  let mut v23: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x5d0 | stack - 0x6b8 | stack - 0x6c8 | stack - 0x708 | stack - 0x728 | stack - 0x818 | w8 | x1 | x11 | x2 | x20 | x23 | x24 | x25 | x8 | x9
  let mut v24: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x484 | stack - 0x488 | stack - 0x5cc | stack - 0x5d0 | stack - 0x6b8 | stack - 0x810 | w26 | w8 | w9 | x0 | x13 | x14 | x2 | x24 | x25 | x26 | x8
  let mut v25: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2f8 | stack - 0x740 | x23 | x9
  let mut v26: [u8; 17]; // stack - 0x224
  let mut v27: *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x1e0 | stack - 0x458 | stack - 0x6f0 | stack - 0x770 | x10 | x16 | x9
  let mut v28: [u8; 17]; // stack - 0x213
  let mut v29: [u8; 16]; // q0 | q1 | ram 0x10967f1f8 | stack - 0x670 | stack - 0x6f0 | x19 | x21 | x22 | x9
  let mut v30: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2e8 | stack - 0x488 | stack - 0x5d0 | stack - 0x6c8 | stack - 0x810 | w8 | x0 | x26 | x8 | x9
  let mut v31: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x628 | x23 | x8
  let mut v32: [u8; 16]; // q0 | stack - 0x610 | x10 | x8 | x9
  let mut v33: [u8; 17]; // stack - 0x202
  let mut v34: [u8; 17]; // stack - 0x1f1
  let mut v35: [u8; 17]; // stack - 0x163
  let mut v36: [u8; 17]; // stack - 0x152
  let mut v37: [u8; 17]; // stack - 0x141
  let mut v38: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x130 | x9
  let mut v39: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2c8 | stack - 0x600 | stack - 0x6a0 | x0 | x28 | x8 | x9
  let mut v40: *mut u8; // d0 | stack - 0xa0 | w8 | x8
  let mut v41: [u8; 16]; // q0 | q1 | stack - 0x2d5 | stack - 0x2d7 | stack - 0x2d8 | stack - 0x2dd | stack - 0x620 | stack - 0x641 | stack - 0x64d | stack - 0x650 | w8 | w9
  let mut v42: u8; // stack - 0x470
  let mut v43: u8; // stack - 0x470 | stack - 0x5b8
  let mut v44: *mut i64; // q0 | stack - 0x680 | x8
  let mut v45: *mut u8; // stack - 0x80
  let mut v46: *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e0 | stack - 0x7c0 | tmp_ldxn | x0 | x10 | x12 | x8
  let mut v47: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2c8 | stack - 0x600 | stack - 0x6a0 | x0 | x28 | x8 | x9
  let mut v48: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3c8 | stack - 0x5d0 | stack - 0x810 | x0 | x25 | x26 | x8
  let mut v49: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x488 | stack - 0x5b8 | stack - 0x5c8 | stack - 0x5d0 | stack - 0x628 | stack - 0x6b0 | stack - 0x708 | stack - 0x728 | stack - 0x768 | stack - 0x7b0 | x0 | x1 | x10 | x20 | x21 | x23 | x24 | x25 | x27 | x8
  let mut v50: u64; // d1 | ram 0x10967f208 | stack - 0x620 | stack - 0x668 | stack - 0x700 | x0 | x19 | x22
  let mut v51: u64; // stack - 0x349 | stack - 0x730 | x0 | x26 | x9
  let mut v52: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x2f8 | stack - 0x488 | stack - 0x5b8 | stack - 0x5d0 | stack - 0x7d0 | stack - 0x7f8 | stack - 0x800 | stack - 0x810 | stack - 0x820 | x0 | x14 | x19 | x25 | x26 | x8 | x9
  let mut v53: *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x128 | x1
  let mut v54: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x5d0 | stack - 0x818 | x11 | x2 | x20 | x25
  let mut v55: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2f8 | stack - 0x488 | stack - 0x628 | stack - 0x740 | x0 | x23 | x28 | x8
  let mut v56: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x428 | stack - 0x5d0 | stack - 0x768 | stack - 0x7d8 | x1 | x10 | x13 | x8
  let mut v57: *mut *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v58: *mut u16; // stack - 0x7a8 | x11 | x9
  let mut v59: *mut u32; // stack - 0x6d0 | x9
  let mut v60: i64; // d0 | stack - 0x688 | x0 | x1 | x26 | x9
  let mut v61: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2f8 | stack - 0x800 | x0 | x19 | x8 | x9
  let mut v62: i64; // d0 | q1 | ram 0x10967f210 | stack - 0x658 | stack - 0x6f8 | x1 | x20 | x9
  let mut v63: *mut i64; // x10 | x21
  let mut v64: *mut i64; // x11 | x22
  let mut v65: u32; // stack - 0x804 | w17 | w19 | w9
  let mut v66: u64; // stack - 0x2c0 | stack - 0x5f8 | stack - 0x6a8 | x1 | x19 | x24 | x26 | x8
  let mut v67: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x5c8 | stack - 0x6b0 | stack - 0x708 | x0 | x20 | x21 | x23 | x24
  let mut v68: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5c8 | stack - 0x6b0 | stack - 0x738 | x0 | x21 | x22 | x23 | x24
  let mut v69: *mut i64; // x22
  let mut v70: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x738 | x0 | x21 | x22
  let mut v71: *mut *const (); // pc | stack - 0x778 | x24
  let mut v72: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2f8 | stack - 0x410 | stack - 0x5d0 | x25 | x9
  let mut v73: i32; // w26
  let mut v74: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5d0 | stack - 0x818 | x11 | x2 | x20
  let mut v75: u32; // stack - 0x804 | w17 | w19 | w25 | w9
  let mut v76: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x800 | x0 | x19 | x26 | x8
  let mut v77: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x7f8 | x0 | x13 | x26 | x8
  let mut v78: u64; // stack - 0x7f0 | x12 | x8 | x9
  let mut v79: u64; // stack - 0x7e8 | x13 | x9
  let mut v80: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x7e0 | stack - 0x800 | x0 | x12 | x19 | x26 | x8
  let mut v81: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5d0 | stack - 0x7d8 | x1 | x13 | x24 | x28
  let mut v82: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x7d0 | x10 | x26 | x27 | x8
  let mut v83: u64; // stack - 0x7c8 | x10 | x11
  let mut v84: *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e0 | stack - 0x7c0 | x10 | x12 | x25 | x28
  let mut v85: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x7b8 | x23 | x24 | x25 | x9
  let mut v86: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x768 | stack - 0x7b0 | x23
  let mut v87: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x798 | stack - 0x800 | x13 | x8
  let mut v88: u64; // stack - 0x790 | stack - 0x7f0 | x12 | x8 | x9
  let mut v89: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x480 | stack - 0x788 | stack - 0x7f8 | x0 | x13 | x26 | x8
  let mut v90: *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e0 | stack - 0x458 | stack - 0x770 | x1 | x16
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x768 | stack - 0x7b0 | x10 | x23 | x8
  let mut v92: u64; // stack - 0x760 | stack - 0x7e8 | x12 | x13 | x8 | x9
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x758 | stack - 0x7e0 | x12 | x13 | x8 | x9
  let mut v94: u64; // stack - 0x750 | stack - 0x7c8 | x10 | x11 | x12 | x8
  let mut v95: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x748 | stack - 0x7d0 | x10 | x12 | x26 | x27 | x8 | x9
  let mut v96: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2f8 | stack - 0x740 | x23
  let mut v97: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x738 | x21 | x22
  let mut v98: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x728 | x1 | x25
  let mut v99: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x708 | x20 | x23
  let mut v100: *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x6f0
  let mut v101: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x6e8
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x488 | stack - 0x6b8 | x24 | x25
  let mut v103: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x5c8 | stack - 0x6b0 | x13 | x21 | x23 | x24 | x8 | x9
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x2c8 | stack - 0x600 | stack - 0x6a0 | x0 | x10 | x28 | x8 | x9
  let mut v105: i64; // stack - 0x468 | stack - 0x678 | x8
  let mut v106: u64; // d1 | ram 0x10967f208 | stack - 0x660 | stack - 0x700
  let mut v107: i64; // q1 | ram 0x10967f210 | stack - 0x658 | stack - 0x6f8 | x20
  let mut v108: i64; // d1 | stack - 0x610 | stack - 0x640 | x10
  let mut v109: *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x608 | stack - 0x638 | x9
  let mut v110: [u8; 16]; // q0 | q1 | stack - 0x620 | stack - 0x650 | x1 | x22 | x9
  let mut v111: u64; // stack - 0x2c0 | stack - 0x5f8 | stack - 0x6a8 | x1 | x26 | x8
  let mut v112: u8; // stack - 0x470 | stack - 0x5e1
  let mut v113: [u8; 7]; // stack - 0x46f | stack - 0x5e0
  let mut v114: u32; // stack - 0x350 | stack - 0x5d8 | w8
  let mut v115: [u8; 3]; // stack - 0x5d4
  let mut v116: u8; // stack - 0x480 | stack - 0x5c8 | w9
  let mut v117: [u8; 7]; // stack - 0x5c7
  let mut v118: u8; // stack - 0x5c0
  let mut v119: [u8; 7]; // stack - 0x5bf
  let mut v120: [u8; 7]; // stack - 0x46f | stack - 0x5b7
  let mut v121: i64; // d1 | stack - 0x468 | stack - 0x5b0 | x8 | x9
  let mut v122: u8; // stack - 0x5a8
  let mut v123: [u8; 7]; // stack - 0x5a7
  let mut v124: [u8; 9]; // stack - 0x5a0
  let mut v125: [u8; 16]; // q0 | stack - 0x597
  let mut v126: u64; // d1 | stack - 0x587
  let mut v127: u64; // q1 | stack - 0x57f
  let mut v128: u64; // d2 | stack - 0x577
  let mut v129: [u8; 7]; // stack - 0x56f
  let mut v130: u8; // stack - 0x568
  let mut v131: [u8; 7]; // stack - 0x567
  let mut v132: u64; // q1 | stack - 0x560
  let mut v133: u8; // stack - 0x480 | stack - 0x5c8 | w23 | w28
  let mut v134: u16; // stack - 0x47f
  let mut v135: [u8; 5]; // stack - 0x47d
  let mut v136: u32; // stack - 0x478
  let mut v137: u32; // stack - 0x474
  let mut v138: [u8; 7]; // stack - 0x46f
  let mut v139: i64; // stack - 0x260 | stack - 0x468 | stack - 0x5b0 | stack - 0xb0 | x12 | x13 | x8 | x9
  let mut v140: u64; // stack - 0x460 | stack - 0x790 | stack - 0x7f0 | x12 | x8 | x9
  let mut v141: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x450 | stack - 0x768 | stack - 0x7b0 | x23
  let mut v142: u64; // stack - 0x1d0 | stack - 0x448 | stack - 0x7b0 | x1 | x28
  let mut v143: *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e0 | stack - 0x440 | stack - 0x7c0 | x10 | x12 | x9
  let mut v144: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x438 | stack - 0x7b8 | x11 | x24 | x25 | x9
  let mut v145: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x430 | stack - 0x768 | x10 | x8
  let mut v146: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x428 | stack - 0x5d0 | stack - 0x7d8 | x1 | x10 | x13
  let mut v147: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x420 | stack - 0x748 | stack - 0x7d0 | x10 | x12 | x26 | x27 | x8 | x9
  let mut v148: u64; // stack - 0x418 | stack - 0x750 | stack - 0x7c8 | x10 | x11 | x12 | x8
  let mut v149: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x410 | stack - 0x5d0 | x25
  let mut v150: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x408 | stack - 0x798 | stack - 0x800 | x13 | x8
  let mut v151: *mut u8; // d0 | stack - 0x400 | stack - 0xa0
  let mut v152: *mut *const (); // q0 | stack - 0x3f8 | stack - 0x98
  let mut v153: i64; // d1 | stack - 0x240 | stack - 0x3f0 | stack - 0x5b0 | stack - 0x90
  let mut v154: u64; // q1 | stack - 0x238 | stack - 0x3e8 | stack - 0x88
  let mut v155: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3e0 | stack - 0x5d0 | stack - 0x820 | x12 | x14 | x8
  let mut v156: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3d8 | stack - 0x758 | stack - 0x7e0 | x12 | x13 | x8 | x9
  let mut v157: u64; // stack - 0x3d0 | stack - 0x760 | stack - 0x7e8 | x12 | x13 | x8 | x9
  let mut v158: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3c8 | stack - 0x5d0 | stack - 0x810 | x0 | x25 | x26 | x8
  let mut v159: u8; // stack - 0x3c0 | w17
  let mut v160: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x130 | stack - 0x3bf
  let mut v161: *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x128 | stack - 0x3b7
  let mut v162: u64; // d1 | stack - 0x120 | stack - 0x3af
  let mut v163: u64; // q1 | stack - 0x118 | stack - 0x3a7
  let mut v164: u64; // d0 | d1 | stack - 0x37f | stack - 0xf0
  let mut v165: u64; // q0 | q1 | stack - 0x377 | stack - 0xe8
  let mut v166: u64; // d0 | d1 | d2 | stack - 0x190 | stack - 0x28f | stack - 0x36f | stack - 0xe0
  let mut v167: [u8; 7]; // stack - 0x188 | stack - 0x287 | stack - 0x367 | stack - 0xd8
  let mut v168: u8; // stack - 0x181 | stack - 0x280 | stack - 0x360 | stack - 0xd1
  let mut v169: [u8; 7]; // stack - 0x180 | stack - 0x27f | stack - 0x35f | stack - 0xd0
  let mut v170: u64; // q0 | stack - 0x179 | stack - 0x278 | stack - 0x358 | stack - 0xc9
  let mut v171: u32; // stack - 0x350 | stack - 0x5d8 | w8
  let mut v172: [u8; 3]; // stack - 0x34c | stack - 0x5d4
  let mut v173: u64; // stack - 0x349 | stack - 0x730 | x26 | x9
  let mut v174: u8; // stack - 0x341
  let mut v175: i64; // stack - 0x2f0 | x8
  let mut v176: u8; // stack - 0x2e0 | stack - 0x480 | stack - 0x488 | stack - 0x5c8 | stack - 0x5d0 | w23 | w28 | w8 | w9
  let mut v177: u16; // stack - 0x2df
  let mut v178: [u8; 5]; // stack - 0x2dd
  let mut v179: u8; // stack - 0x2d8
  let mut v180: u16; // stack - 0x2d7
  let mut v181: u8; // stack - 0x2d5 | stack - 0x641 | w9
  let mut v182: u32; // stack - 0x2d4
  let mut v183: u8; // stack - 0x2d0 | stack - 0x5e1
  let mut v184: [u8; 7]; // stack - 0x2cf | stack - 0x5e0
  let mut v185: u8; // stack - 0x2c8
  let mut v186: [u8; 7]; // stack - 0x2c7
  let mut v187: u8; // stack - 0x2c0
  let mut v188: [u8; 7]; // stack - 0x2bf
  let mut v189: u8; // stack - 0x2b8
  let mut v190: [u8; 7]; // stack - 0x2b7
  let mut v191: u8; // stack - 0x2b0
  let mut v192: [u8; 7]; // stack - 0x2af
  let mut v193: u8; // stack - 0x2a8
  let mut v194: u64; // q0 | stack - 0x1a8 | stack - 0x2a7 | stack - 0xf8
  let mut v195: [u8; 7]; // stack - 0x29f
  let mut v196: u8; // stack - 0x298
  let mut v197: [u8; 7]; // stack - 0x297
  let mut v198: u8; // stack - 0x290
  let mut v199: u64; // d0 | d2 | stack - 0x190 | stack - 0x28f | stack - 0xe0
  let mut v200: [u8; 7]; // stack - 0x188 | stack - 0x287
  let mut v201: u8; // stack - 0x181 | stack - 0x280
  let mut v202: [u8; 7]; // stack - 0x180 | stack - 0x27f
  let mut v203: u64; // q0 | stack - 0x179 | stack - 0x278 | stack - 0xc9 | x8
  let mut v204: i64; // stack - 0x260 | stack - 0x5b0 | x12 | x9
  let mut v205: i64; // d1 | stack - 0x240 | stack - 0x5b0
  let mut v206: u64; // q1 | stack - 0x238
  let mut v207: *mut *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x1d8 | stack - 0x6e8 | stack - 0x768 | stack - 0x7b0 | x23 | x25 | x9
  let mut v208: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x597
  let mut v209: u64; // d0 | d1 | stack - 0x1a0 | stack - 0x29f | stack - 0x587
  let mut v210: u64; // q0 | q1 | stack - 0x198 | stack - 0x297 | stack - 0x57f
  let mut v211: u64; // d2 | stack - 0x190 | stack - 0x577
  let mut v212: [u8; 7]; // stack - 0x188 | stack - 0x56f
  let mut v213: u8; // stack - 0x181 | stack - 0x568
  let mut v214: [u8; 7]; // stack - 0x180 | stack - 0x567
  let mut v215: u64; // q0 | q1 | stack - 0x179 | stack - 0x560
  let mut v216: *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x128 | x1
  let mut v217: [u8; 16]; // d1 | q0 | q1 | stack - 0x120 | stack - 0x2c0 | stack - 0x2c7 | stack - 0x2c8 | stack - 0x2cf | stack - 0x470
  let mut v218: u64; // d0 | stack - 0x110
  let mut v219: u64; // q0 | stack - 0x108
  let mut v220: u64; // d0 | stack - 0x100
  let mut v221: u64; // q0 | stack - 0x1a8 | stack - 0x2a7 | stack - 0xf8
  let mut v222: u64; // d0 | d1 | stack - 0xf0
  let mut v223: u64; // q0 | q1 | stack - 0xe8
  let mut v224: u64; // d0 | d1 | d2 | stack - 0x190 | stack - 0x28f | stack - 0xe0
  let mut v225: [u8; 7]; // stack - 0x188 | stack - 0x287 | stack - 0xd8
  let mut v226: u8; // stack - 0x181 | stack - 0x280 | stack - 0xd1
  let mut v227: [u8; 7]; // stack - 0x180 | stack - 0x27f | stack - 0xd0
  let mut v228: u64; // q0 | stack - 0x179 | stack - 0x278 | stack - 0xc9
  let mut v229: u64; // d0 | stack - 0x270 | stack - 0x478 | stack - 0xc0
  let mut v230: u64; // q0 | stack - 0x268 | stack - 0x470 | stack - 0xb8
  let mut v231: i64; // stack - 0x260 | stack - 0x5b0 | stack - 0xb0 | x12 | x13 | x9
  let mut v232: *mut *const (); // q0 | stack - 0x98 | x0 | x8
  let mut v233: i64; // d1 | stack - 0x240 | stack - 0x5b0 | stack - 0x90
  let mut v234: u64; // q1 | stack - 0x238 | stack - 0x88
  let mut v235: u64; // stack - 0x78
  
  v71 = *((a2 as i64 + 0x18) as *mut *mut *const ());
  (*v71)(&mut v23,a1,0x107e6a5a3,0x55,8,0);
  v67 = v23;
  v62 = dat_10967f210;
  v50 = dat_10967f208;
  v6._0_16_ = dat_10967f1f8;
  v10 = CONCAT53(v135,CONCAT21(v134,v133)) as *mut *mut *mut *mut *mut *mut *mut i64;
  if v23 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
    *(*a0 as *mut u64) = 0;
    *((*a0 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v10;
    return;
  }
  v60 = CONCAT44(v137,v136);
  v44 = CONCAT71(v138,v42) as *mut i64;
  v105 = v139;
  v29._0_16_ = dat_10967f1f8;
  v106 = dat_10967f208;
  v107 = dat_10967f210;
  v103 = (v60 * 0x28) as *mut *mut *mut *mut *mut *mut *mut i64;
  v102 = &mut v10[v60 * 5];
  v70 = v10; // branch-flip
  if v60 != 0 {
    v58 = (&mut v23 as u64 | 1) as *mut u16;
    v99 = v23;
    v59 = (&mut v23 as u64 | 4) as *mut u32;
    v49 = v23;
    v68 = v10;
    loop {
      v68 = &mut v68[5];
      v103 = &mut v103[-5];
      v55 = *v70 as *mut *mut *mut *mut *mut *mut *mut i64;
      v41._0_16_ = *(&mut v70[1] as *mut [u8; 16]);
      v108 = *(*(&mut v70[3] as *mut [u8; 16]) as *mut i64);
      v109 = v70[4];
      v12._0_16_ = *(&mut v70[3] as *mut [u8; 16]);
      v70 = &mut v70[5];
      v97 = v10;
      if v55 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_102f2c550 */ panic!("kuna: unstructured goto to label_102f2c550");
      }
      v30 = 0x107e6a6b0 as *mut *mut *mut *mut *mut *mut *mut i64;
      v178 = 0;
      v177 = 0;
      v176 = 9;
      v31 = v55;
      v110._0_16_ = v41._0_16_;
      v32._0_16_ = v12._0_16_;
      if v109 == core::ptr::null_mut__ {
// label_102f2c398:
        v24 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
        v117 = 0x102f822;
        v116 = 0x50;
        v49 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a3cc7,&mut v24) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2c3c0:
        *(*a0 as *mut u64) = 0;
        *((*a0 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v49;
        v62 = *(v32._0_8_ as *mut i64) + -1;
        *(v32._0_8_ as *mut i64) = v62;
        /* kuna: unstructured goto to label_102f2c3dc */ panic!("kuna: unstructured goto to label_102f2c3dc");
      }
      v46 = core::ptr::null_mut__;
      v60 = v109 as i64 * 0x18;
      v63 = (v108 + 0x20) as *mut i64;
      while  {
        (*v63 != 9 || (*(v63[-1] as *mut i64) != 0x63617073656d616e || *(&mut (v63[-1] as *mut i64)[1] as *mut u8) != b'e'))
      } {
        v46 = (v46 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
        v63 = &mut v63[3];
        v60 -= 0x18;
        if v60 == 0 {
          /* kuna: unstructured goto to label_102f2c398 */ panic!("kuna: unstructured goto to label_102f2c398");
        }
      }
      v110._8_8_ = SUB168(v41._0_16_,8);
      v53 = v110._8_8_ as *mut *mut *mut *mut *mut *mut i64;
      v22 = v41._0_16_;
      if (v110._8_8_ as u64) <= v46 {
        /* kuna: unstructured goto to label_102f2d11c */ panic!("kuna: unstructured goto to label_102f2d11c");
      }
      v110._0_8_ = SUB168(v41._0_16_,0);
      v60 = v110._0_8_ + v46 as i64 * 0x20;
      __RNvXsr_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_12FromSqlValue14from_sql_value(&mut v23,v60);
      v19 = v136;
      v52 = v23;
      v49 = CONCAT53(v135,CONCAT21(v134,v133)) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v23 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_102f2c3c0 */ panic!("kuna: unstructured goto to label_102f2c3c0");
      }
      v66 = CONCAT44(v137,v136);
      v12._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v66);
      v60 = SUB168(v12._0_16_,8);
      v55 = SUB168(v12._0_16_,0);
      if v60 == 0 {
        v47 = v55;
        if v55 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102f2b7e0 */ panic!("kuna: unstructured goto to label_102f2b7e0");
        }
// label_102f2cf30:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v55,v60);
// label_102f2cf3c:
        v45 = _worktree_mount::StoredWorktreeMountRecordworktree_mount::MountNamespaceworktree_mount::MountRecordKey_directory_mount_;
        v235 = 0x29;
        v23 = &mut v45 as *mut *mut u8;
        v135 = 0x102;
        v134 = 0xf823;
        v133 = 0x18;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v24,0x1093a35d0,&mut v23);
        v120 = ((v52 as u64) >> 8) as [u8; 7];
        v43 = SUB81(v52,0);
        v23 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
        v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs22YO9kUvf1T_14worktree_mount(&mut v24,&mut v23) as *mut *mut *mut *mut *mut *mut *mut i64;
        v49 = v91;
// label_102f2cfcc:
        v65 = 0xff;
        v84 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64;
        v81 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
        v74 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2ccf8:
        v75 = v65;
        /* kuna: unstructured goto to label_102f2cd00 */ panic!("kuna: unstructured goto to label_102f2cd00");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v60,v55) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v47 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102f2cf30 */ panic!("kuna: unstructured goto to label_102f2cf30");
      }
// label_102f2b7e0:
      *v47 = 0x1 as *mut *mut *mut *mut *mut *mut i64;
      v47[1] = 0x1 as *mut *mut *mut *mut *mut *mut i64;
      memcpy(&mut v47[2],v49,v66);
      if v52 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
      }
      v38 = 0x107e6a6b9 as *mut *mut *mut *mut *mut *mut i64;
      v216 = 0xb as *mut *mut *mut *mut *mut *mut i64;
      v39 = v47;
      v111 = v66;
      v104 = v47;
      if v32._8_8_ == 0 {
// label_102f2c374:
        v30 = &mut v38;
        v178 = 0x102;
        v177 = 0xf822;
        v176 = 0x50;
        v49 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2c404:
        v55 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a3cc7,v49) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2c40c:
        *(*a0 as *mut u64) = 0;
        *((*a0 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v55;
        /* kuna: unstructured goto to label_102f2c418 */ panic!("kuna: unstructured goto to label_102f2c418");
      }
      v46 = core::ptr::null_mut__;
      v60 = v32._8_8_ * 0x18;
      v63 = (v32._0_8_ + 0x20) as *mut i64;
      while  {
        (*v63 != 0xb || (*(v63[-1] as *mut i64) != 0x656572746b726f77 || *((v63[-1] + 3) as *mut i64) != 0x64695f656572746b))
      } {
        v46 = (v46 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
        v63 = &mut v63[3];
        v60 -= 0x18;
        if v60 == 0 {
          /* kuna: unstructured goto to label_102f2c374 */ panic!("kuna: unstructured goto to label_102f2c374");
        }
      }
      v53 = v110._8_8_ as *mut *mut *mut *mut *mut *mut i64;
      v22 = v110._0_16_;
      if (v110._8_8_ as u64) <= v46 {
        /* kuna: unstructured goto to label_102f2d11c */ panic!("kuna: unstructured goto to label_102f2d11c");
      }
      __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v24,v110._0_8_ + v46 as i64 * 0x20);
      v49 = v24;
      v55 = CONCAT71(v117,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v24 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_102f2c40c */ panic!("kuna: unstructured goto to label_102f2c40c");
      }
      __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v23,v55,CONCAT71(v119,v118));
      v18 = v133;
      v17 = v23;
      if v133 == 2 {
        *(*a0 as *mut u64) = 0;
        *((*a0 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v23;
        /* kuna: unstructured goto to label_102f2c5e0 */ panic!("kuna: unstructured goto to label_102f2c5e0");
      }
      v11._2_5_ = v135;
      v11._0_2_ = v134;
      v11._7_4_ = v136;
      v11._11_4_ = v137;
      v113 = v138;
      v112 = v42;
      if v49 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v49,1);
      }
      v38 = 0x107e6a655 as *mut *mut *mut *mut *mut *mut i64;
      v216 = 0xd as *mut *mut *mut *mut *mut *mut i64;
      if v32._8_8_ == 0 {
        /* kuna: unstructured goto to label_102f2c374 */ panic!("kuna: unstructured goto to label_102f2c374");
      }
      v46 = core::ptr::null_mut__;
      v60 = v32._8_8_ * 0x18;
      v63 = (v32._0_8_ + 0x20) as *mut i64;
      while  {
        (*v63 != 0xd || (*(v63[-1] as *mut i64) != 0x6f7469736f706572 || *((v63[-1] + 5) as *mut i64) != 0x64695f79726f7469))
      } {
        v46 = (v46 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
        v63 = &mut v63[3];
        v60 -= 0x18;
        if v60 == 0 {
          /* kuna: unstructured goto to label_102f2c374 */ panic!("kuna: unstructured goto to label_102f2c374");
        }
      }
      v53 = v110._8_8_ as *mut *mut *mut *mut *mut *mut i64;
      v49 = v55;
      v22 = v110._0_16_;
      if (v110._8_8_ as u64) <= v46 {
        /* kuna: unstructured goto to label_102f2d11c */ panic!("kuna: unstructured goto to label_102f2d11c");
      }
      __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v24,v110._0_8_ + v46 as i64 * 0x20);
      v49 = v24;
      v55 = CONCAT71(v117,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v24 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_102f2c40c */ panic!("kuna: unstructured goto to label_102f2c40c");
      }
      __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v23,v55,CONCAT71(v119,v118));
      v20 = v136;
      if v23 as i32 != -1 {
        v50 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsghpBqRFaYSg_4uuid5error5ErrorNtB3_8StdError11ext_contextReECs22YO9kUvf1T_14worktree_mount(&mut v23,0x107e6a6c4,0x29);
        *(*a0 as *mut u64) = 0;
        *((*a0 as i64 + 8) as *mut u64) = v50;
        /* kuna: unstructured goto to label_102f2c5e0 */ panic!("kuna: unstructured goto to label_102f2c5e0");
      }
      v2 = *((v59 as i64 + 3) as *mut u32);
      v115 = ((v2 as u32) >> 8) as [u8; 3];
      v114._0_3_ = *v59 as [u8; 3];
      v114._3_1_ = v2 as u8;
      v51 = CONCAT35(v136 as [u8; 3],v135);
      if v49 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v49,1);
      }
      v30 = 0x107e6a6ed as *mut *mut *mut *mut *mut *mut *mut i64;
      v178 = 0;
      v177 = 0;
      v176 = 5;
      if v32._8_8_ == 0 {
// label_102f2c3e4:
        v24 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
        v117 = 0x102f822;
        v116 = 0x50;
        v49 = &mut v24 as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_102f2c404 */ panic!("kuna: unstructured goto to label_102f2c404");
      }
      v46 = core::ptr::null_mut__;
      v60 = v32._8_8_ * 0x18;
      v63 = (v32._0_8_ + 0x20) as *mut i64;
      while  {
        (*v63 != 5 || (*(v63[-1] as *mut i32) != 0x74617473 || *(&mut (v63[-1] as *mut i32)[1] as *mut u8) != b'e'))
      } {
        v46 = (v46 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
        v63 = &mut v63[3];
        v60 -= 0x18;
        if v60 == 0 {
          /* kuna: unstructured goto to label_102f2c3e4 */ panic!("kuna: unstructured goto to label_102f2c3e4");
        }
      }
      v53 = v110._8_8_ as *mut *mut *mut *mut *mut *mut i64;
      v49 = v55;
      v22 = v110._0_16_;
      if (v110._8_8_ as u64) <= v46 {
        /* kuna: unstructured goto to label_102f2d11c */ panic!("kuna: unstructured goto to label_102f2d11c");
      }
      __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v23,v110._0_8_ + v46 as i64 * 0x20);
      v98 = v23;
      v55 = CONCAT53(v135,CONCAT21(v134,v133)) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v23 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_102f2c40c */ panic!("kuna: unstructured goto to label_102f2c40c");
      }
      v175 = CONCAT44(v137,v136);
      v25 = v55;
      __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs22YO9kUvf1T_14worktree_mount(&mut v24,&mut v25);
      v15 = v24._4_4_;
      if v24 as u8 != 0xff {
        *v58 = *((&mut v24 as u64 | 1) as *mut u16);
        *(&mut v58[1] as *mut u8) = *(&mut ((&mut v24 as u64 | 1) as *mut u16)[1] as *mut u8);
        v23 = CONCAT71(v23._1_7_,v24 as u8) as u64;
        v23 = CONCAT44(v24._4_4_,v23 as u32) as u64;
        v135 = ((v117 as [u8; 7]) >> 0x10) as [u8; 5];
        v134 = v117 as u16;
        v133 = v116;
        v52 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs22YO9kUvf1T_14worktree_mount(&mut v23) as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_102f2ce98 */ panic!("kuna: unstructured goto to label_102f2ce98");
      }
      v176 = v24 as u8;
      if v24._4_4_ == 0 {
        v52 = __RNCINvXsJ_Cs22YO9kUvf1T_14worktree_mountNtB8_19WorktreeMountRecordNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEse_0B8_() as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_102f2ce98 */ panic!("kuna: unstructured goto to label_102f2ce98");
      }
      v26[0] = 0;
      __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v25,v26);
      v52 = v23;
      v49 = CONCAT53(v135,CONCAT21(v134,v133)) as *mut *mut *mut *mut *mut *mut *mut i64;
      v96 = v55;
      if v23 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
// label_102f2cc80:
        v45 = _worktree_mount::StoredWorktreeMountRecordworktree_mount::MountNamespaceworktree_mount::MountRecordKey_directory_mount_;
        v235 = 0x29;
        v23 = &mut v45 as *mut *mut u8;
        v135 = 0x102;
        v134 = 0xf823;
        v133 = 0x18;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v24,0x1093a3704,&mut v23);
        v120 = ((v49 as u64) >> 8) as [u8; 7];
        v43 = SUB81(v49,0);
        v90 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64;
        v23 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
        v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs22YO9kUvf1T_14worktree_mount(&mut v24,&mut v23) as *mut *mut *mut *mut *mut *mut *mut i64;
        v81 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
        v65 = 0xff;
        v74 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
        v84 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64;
        v49 = v86;
        /* kuna: unstructured goto to label_102f2ccf8 */ panic!("kuna: unstructured goto to label_102f2ccf8");
      }
      v48 = __RNvXsh_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBufINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(&mut v27,v49,CONCAT44(v137,v136)) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v52 != core::ptr::null_mut__ {
        v48 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1) as *mut *mut *mut *mut *mut *mut *mut i64;
      }
      v49 = v207;
      if v27 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_102f2cc80 */ panic!("kuna: unstructured goto to label_102f2cc80");
      }
      v21 = v5._0_8_;
      if v15 != 1 { // branch-flip
        v90 = v27;
        if v175 == 0 {
          v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_valueMessagePack_parser_read_beyond_the_available_inputinvalid_MessagePack_valueenum_variant_ID_exceeds_u8_,0x17) as *mut *mut *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_102f2cfcc */ panic!("kuna: unstructured goto to label_102f2cfcc");
        }
        v52 = (v25 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
        if *(v25 as *mut u8) != 0xc0 {
          v91 = v207;
          v28[0] = 0;
          v48 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb3git9CommitOidENtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&mut v27,&mut v25,v28) as *mut *mut *mut *mut *mut *mut *mut i64;
          v52 = v207;
          if v27 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
            /* kuna: unstructured goto to label_102f2cf3c */ panic!("kuna: unstructured goto to label_102f2cf3c");
          }
          v85 = v207;
          v91 = v5._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
          v56 = v5._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
          v46 = v27;
          if 3 <= v15 {
            /* kuna: unstructured goto to label_102f2bc14 */ panic!("kuna: unstructured goto to label_102f2bc14");
          }
// label_102f2bc3c:
          v145 = core::ptr::null_mut__;
          if v46 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
            v144 = v85;
            v145 = v56;
          }
          else {
            v144 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
          }
          v143 = core::ptr::null_mut__;
          if v46 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
            v143 = v46;
          }
          /* kuna: unstructured goto to label_102f2bc60 */ panic!("kuna: unstructured goto to label_102f2bc60");
        }
        v175 -= 1;
        v46 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64;
        v56 = v91;
        v25 = v52;
        if v15 <= 2 {
          /* kuna: unstructured goto to label_102f2bc3c */ panic!("kuna: unstructured goto to label_102f2bc3c");
        }
// label_102f2bc14:
        v84 = v46;
        v52 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs22YO9kUvf1T_14worktree_mount(&mut v25) as *mut *mut *mut *mut *mut *mut *mut i64;
        if v52 != core::ptr::null_mut__ {
// label_102f2d024:
          v81 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2d028:
          v65 = 0xff;
// label_102f2d02c:
          v54 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2d030:
          v74 = v54;
          /* kuna: unstructured goto to label_102f2ccf8 */ panic!("kuna: unstructured goto to label_102f2ccf8");
        }
        v48 = core::ptr::null_mut__;
        v56 = v91;
        v46 = v84;
        if v15 == 3 {
          /* kuna: unstructured goto to label_102f2bc3c */ panic!("kuna: unstructured goto to label_102f2bc3c");
        }
        if v175 == 0 {
          v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_valueMessagePack_parser_read_beyond_the_available_inputinvalid_MessagePack_valueenum_variant_ID_exceeds_u8_,0x17) as *mut *mut *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_102f2d024 */ panic!("kuna: unstructured goto to label_102f2d024");
        }
        v52 = (v25 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
        if *(v25 as *mut u8) != 0xc0 { // branch-flip
          v33[0] = 0;
          __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufENtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v25,v33);
          v48 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufENtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsR_Cs22YO9kUvf1T_14worktree_mountNtB3N_25StoredWorktreeMountRecordNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0EB3N_(&mut v24,&mut v23) as *mut *mut *mut *mut *mut *mut *mut i64;
          v52 = CONCAT71(v117,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v24 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
            /* kuna: unstructured goto to label_102f2d024 */ panic!("kuna: unstructured goto to label_102f2d024");
          }
          v83 = CONCAT71(v119,v118);
          v56 = v24;
          v82 = v52;
          if 5 <= v15 {
            /* kuna: unstructured goto to label_102f2bec8 */ panic!("kuna: unstructured goto to label_102f2bec8");
          }
// label_102f2bf50:
          v65 = 0xff;
// label_102f2bf5c:
          v72 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
          v52 = 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64;
          v54 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        else {
          v175 -= 1;
          v56 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
          v25 = v52;
          if v15 <= 4 {
            v48 = core::ptr::null_mut__;
            /* kuna: unstructured goto to label_102f2bf50 */ panic!("kuna: unstructured goto to label_102f2bf50");
          }
// label_102f2bec8:
          v81 = v56;
          v52 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs22YO9kUvf1T_14worktree_mount(&mut v25) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v52 != core::ptr::null_mut__ {
// label_102f2cfdc:
            v75 = 0xff;
// label_102f2cffc:
            v74 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
            /* kuna: unstructured goto to label_102f2cd00 */ panic!("kuna: unstructured goto to label_102f2cd00");
          }
          v56 = v81;
          if v15 == 5 {
            v65 = 0xff;
            v52 = 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64;
            v72 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
            v54 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
            v48 = core::ptr::null_mut__;
            /* kuna: unstructured goto to label_102f2bf60 */ panic!("kuna: unstructured goto to label_102f2bf60");
          }
          v52 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs22YO9kUvf1T_14worktree_mount(&mut v25) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v52 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102f2cfdc */ panic!("kuna: unstructured goto to label_102f2cfdc");
          }
          v48 = core::ptr::null_mut__;
          if v15 < 7 {
            /* kuna: unstructured goto to label_102f2bf50 */ panic!("kuna: unstructured goto to label_102f2bf50");
          }
          if v175 == 0 {
            v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_valueMessagePack_parser_read_beyond_the_available_inputinvalid_MessagePack_valueenum_variant_ID_exceeds_u8_,0x17) as *mut *mut *mut *mut *mut *mut *mut i64;
            /* kuna: unstructured goto to label_102f2d028 */ panic!("kuna: unstructured goto to label_102f2d028");
          }
          v52 = (v25 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
          if *(v25 as *mut u8) != 0xc0 { // branch-flip
            v34[0] = 0;
            __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtB1b_8worktree8WorktreeEENtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v25,v34);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtB1B_8worktree8WorktreeEENtB5_5ErrorEINtB5_7ContextB1a_B2z_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsR_Cs22YO9kUvf1T_14worktree_mountNtB47_25StoredWorktreeMountRecordNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB47_(&mut v24,&mut v23);
            v16 = v116;
            v48 = v24;
            v75 = v116 as u32;
            if v75 == 0xff {
              v74 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
              v52 = v24;
              /* kuna: unstructured goto to label_102f2cd00 */ panic!("kuna: unstructured goto to label_102f2cd00");
            }
            v209 = v126;
            v210 = v127;
            v211 = v128;
            v212 = v129;
            v214 = v131;
            v213 = v130;
            v215 = v132;
            v27 = CONCAT17(v118,v117) as *mut *mut *mut *mut *mut *mut i64;
            v207 = CONCAT17(v43,v119) as *mut *mut *mut *mut *mut *mut *mut i64;
            v5._7_8_ = v121;
            v5._0_7_ = v120;
            v5[0xf] = v122;
            v9._7_9_ = v124;
            v9._0_7_ = v123;
            v208._0_16_ = v125._0_16_;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionIBC_INtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtB16_8worktree8WorktreeEEEECs22YO9kUvf1T_14worktree_mount(&mut v30);
            v193 = SUB161(v208._0_16_,7);
            v192 = SUB167(v208._0_16_,0);
            v194 = v208._8_8_;
            v196 = ((v209 as u64) >> 0x38) as u8;
            v195 = v209 as [u8; 7];
            v198 = ((v210 as u64) >> 0x38) as u8;
            v197 = v210 as [u8; 7];
            v199 = v211;
            v200 = v212;
            v202 = v214;
            v201 = v213;
            v203 = v215;
            v183 = ((v207 as u64) >> 0x38) as u8;
            v182 = ((v207 as u64) >> 0x18) as u32;
            v181 = ((v207 as u64) >> 0x10) as u8;
            v180 = SUB82(v207,0);
            v179 = ((v27 as u64) >> 0x38) as u8;
            v178 = ((v27 as u64) >> 0x10) as [u8; 5];
            v177 = SUB82(v27,0);
            v185 = SUB161(v5._0_16_,7);
            v184 = SUB167(v5._0_16_,0);
            v187 = SUB161(v5._0_16_,0xf);
            v186 = SUB167(v5._0_16_,8);
            v30 = v48;
            v176 = v16;
            v189 = SUB161(v9._0_16_,7);
            v188 = SUB167(v9._0_16_,0);
            v191 = SUB161(v9._0_16_,0xf);
            v190 = SUB167(v9._0_16_,8);
            v65 = v75;
          }
          else {
            v175 -= 1;
            v48 = core::ptr::null_mut__;
            v65 = 0xff;
            v25 = v52;
          }
          if v15 == 7 {
            /* kuna: unstructured goto to label_102f2bf5c */ panic!("kuna: unstructured goto to label_102f2bf5c");
          }
          if v175 == 0 {
            v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_valueMessagePack_parser_read_beyond_the_available_inputinvalid_MessagePack_valueenum_variant_ID_exceeds_u8_,0x17) as *mut *mut *mut *mut *mut *mut *mut i64;
            /* kuna: unstructured goto to label_102f2d02c */ panic!("kuna: unstructured goto to label_102f2d02c");
          }
          v52 = (v25 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
          v75 = v65;
          if *(v25 as *mut u8) != 0xc0 { // branch-flip
            v35[0] = 0;
            __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtB6_9Versioned16decode_versionedRShECs22YO9kUvf1T_14worktree_mount(&mut v23,&mut v25,v35);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtB5_5ErrorEINtB5_7ContextB1a_B2l_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsR_Cs22YO9kUvf1T_14worktree_mountNtB3T_25StoredWorktreeMountRecordNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB3T_(&mut v24,&mut v23);
            v52 = CONCAT71(v117,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
            if v24 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
              /* kuna: unstructured goto to label_102f2cffc */ panic!("kuna: unstructured goto to label_102f2cffc");
            }
            v7._1_7_ = v119;
            v7[0] = v118;
            v7[8] = v43;
            v7._9_7_ = v120;
            v204 = v121;
            v78 = CONCAT71(v123,v122);
            v54 = v24;
            v77 = v52;
          }
          else {
            v175 -= 1;
            v54 = 0x2 as *mut *mut *mut *mut *mut *mut *mut i64;
            v25 = v52;
          }
          if 9 <= v15 { // branch-flip
            if v175 == 0 {
              v52 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_valueMessagePack_parser_read_beyond_the_available_inputinvalid_MessagePack_valueenum_variant_ID_exceeds_u8_,0x17) as *mut *mut *mut *mut *mut *mut *mut i64;
              /* kuna: unstructured goto to label_102f2d030 */ panic!("kuna: unstructured goto to label_102f2d030");
            }
            v72 = (v25 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
            v74 = v54;
            if *(v25 as *mut u8) != 0xc0 { // branch-flip
              v36[0] = 0;
              __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs22YO9kUvf1T_14worktree_mount16ManagedMountRootENtB6_9Versioned16decode_versionedRShEB18_(&mut v23,&mut v25,v36);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtCs22YO9kUvf1T_14worktree_mount16ManagedMountRootENtB5_5ErrorEINtB5_7ContextB1a_B2l_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsR_B1y_NtB1y_25StoredWorktreeMountRecordNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0EB1y_(&mut v24,&mut v23);
              v80 = CONCAT71(v117,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v24 == 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64 {
                /* kuna: unstructured goto to label_102f2d128 */ panic!("kuna: unstructured goto to label_102f2d128");
              }
              v79 = CONCAT71(v119,v118);
              v52 = v24;
            }
            else {
              v175 -= 1;
              v52 = 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64;
              v25 = v72;
            }
            if v15 != 9 { // branch-flip
              if v175 == 0 {
                v76 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount(_unexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_valueMessagePack_parser_read_beyond_the_available_inputinvalid_MessagePack_valueenum_variant_ID_exceeds_u8_,0x17) as *mut *mut *mut *mut *mut *mut *mut i64;
                v61 = v76;
// label_102f2d1b0:
                if 1 <= (v52 as i64) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v52,1);
                  v76 = v61;
                }
                v80 = v76;
                /* kuna: unstructured goto to label_102f2d0a8 */ panic!("kuna: unstructured goto to label_102f2d0a8");
              }
              v61 = (v25 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
              if *(v25 as *mut u8) != 0xc0 { // branch-flip
                v37[0] = 0;
                __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs22YO9kUvf1T_14worktree_mount15directory_mount20DirectoryMountRecordENtB6_9Versioned16decode_versionedRShEB1a_(&mut v23,&mut v25,v37);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCs22YO9kUvf1T_14worktree_mount15directory_mount20DirectoryMountRecordENtB5_5ErrorEINtB5_7ContextB1a_B2I_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsR_B1A_NtB1A_25StoredWorktreeMountRecordNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0EB1A_(&mut v24,&mut v23);
                v76 = CONCAT71(v117,v116) as *mut *mut *mut *mut *mut *mut *mut i64;
                v61 = v76;
                if v24 == 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 {
                  /* kuna: unstructured goto to label_102f2d1b0 */ panic!("kuna: unstructured goto to label_102f2d1b0");
                }
                v8._1_7_ = v119;
                v8[0] = v118;
                v8[8] = v43;
                v8._9_7_ = v120;
                v206 = CONCAT71(v123,v122);
                v205 = v121;
                v72 = v24;
              }
              else {
                v175 -= 1;
                v72 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
                v25 = v61;
              }
              if 0xb <= v15 {
                v73 = v15 - 10;
                loop {
                  v61 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs22YO9kUvf1T_14worktree_mount(&mut v25) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v61 != core::ptr::null_mut__ {
                    if 1 <= (v72 as i64) { // branch-flip
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v72,1);
                      v76 = v61;
                    }
                    else {
                      v76 = v61;
                      v61 = v76;
                    }
                    /* kuna: unstructured goto to label_102f2d1b0 */ panic!("kuna: unstructured goto to label_102f2d1b0");
                  }
                  v73 -= 1;
                  if !(v73 != 0) {
                    break;
                  }
                }
              }
            }
            else {
              v72 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
            }
          }
          else {
            v52 = 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64;
            v72 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
          }
        }
// label_102f2bf60:
        v159 = v65 as u8;
        v145 = core::ptr::null_mut__;
        if v84 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
          v144 = v85;
          v145 = v91;
        }
        else {
          v144 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        v143 = core::ptr::null_mut__;
        if v84 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
          v143 = v84;
        }
        if v56 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
          v94 = v83;
          v95 = v82;
        }
        else {
          v56 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        if v65 != 0xff { // branch-flip
          v220 = CONCAT17(v193,v192);
          v221 = v194;
          v222 = CONCAT17(v196,v195);
          v223 = CONCAT17(v198,v197);
          v224 = v199;
          v225 = v200;
          v228 = v203;
          v227 = v202;
          v226 = v201;
          v38 = CONCAT17(v179,CONCAT52(v178,v177)) as *mut *mut *mut *mut *mut *mut i64;
          v216 = CONCAT17(v183,CONCAT43(v182,CONCAT12(v181,v180))) as *mut *mut *mut *mut *mut *mut i64;
          v217[7] = v185;
          v217._0_7_ = v184;
          v217[0xf] = v187;
          v217._8_7_ = v186;
          v218 = CONCAT17(v189,v188);
          v219 = CONCAT17(v191,v190);
          if v54 != 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
            /* kuna: unstructured goto to label_102f2bfb4 */ panic!("kuna: unstructured goto to label_102f2bfb4");
          }
// label_102f2c01c:
          v54 = core::ptr::null_mut__;
        }
        else {
          v159 = 2;
          if v54 == 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 {
            /* kuna: unstructured goto to label_102f2c01c */ panic!("kuna: unstructured goto to label_102f2c01c");
          }
// label_102f2bfb4:
          v229 = v7._0_8_;
          v230 = v7._8_8_;
          v231 = v204;
          v88 = v78;
          v89 = v77;
        }
        if v52 != 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64 {
          v92 = v79;
          v93 = v80;
        }
        v155 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
        if v52 != 0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut *mut i64 {
          v155 = v52;
        }
        if v72 != 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
          v40 = v8._0_8_ as *mut u8;
          v232 = v8._8_8_ as *mut *const ();
          v233 = v205;
          v234 = v206;
          v87 = v76;
        }
        else {
          v72 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
        }
      }
      else {
        v143 = core::ptr::null_mut__;
        v145 = core::ptr::null_mut__;
        v144 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
// label_102f2bc60:
        v159 = 2;
        v155 = 0xfffffffffffffffe as *mut *mut *mut *mut *mut *mut *mut i64;
        v56 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
        v54 = core::ptr::null_mut__;
        v72 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
      }
      v86 = v49;
      v137 = ((v229 as u64) >> 0x20) as u32;
      v136 = v229 as u32;
      v138 = ((v230 as u64) >> 8) as [u8; 7];
      v42 = v230 as u8;
      v139 = v231;
      v151 = v40;
      v152 = v232;
      v153 = v233;
      v154 = v234;
      v164 = v222;
      v165 = v223;
      v166 = v224;
      v167 = v225;
      v169 = v227;
      v168 = v226;
      v170 = v228;
      v160 = v38;
      v161 = v216;
      v162 = v217._0_8_;
      v163 = v217._8_8_;
      v13._8_8_ = v219;
      v13._0_8_ = v218;
      v14._8_8_ = v221;
      v14._0_8_ = v220;
      v147 = v95;
      v148 = v94;
      v150 = v87;
      v156 = v93;
      v157 = v92;
      v141 = v49;
      v140 = v88;
      v142 = v21;
      v146 = v56;
      v149 = v72;
      v158 = v48;
      if v98 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v98,1);
      }
      v186 = ((v47 as u64) >> 8) as [u8; 7];
      v185 = SUB81(v47,0);
      v188 = (v66 >> 8) as [u8; 7];
      v187 = v19 as u8;
      v30 = v17;
      v176 = v18;
      v182 = SUB154(v11._0_15_,0xb);
      v181 = SUB151(v11._0_15_,10);
      v180 = SUB152(v11._0_15_,8);
      v179 = SUB151(v11._0_15_,7);
      v178 = SUB155(v11._0_15_,2);
      v177 = SUB152(v11._0_15_,0);
      v184 = v113;
      v183 = v112;
      v172 = v115;
      v171 = v114;
      v174 = ((v20 as u32) >> 0x18) as u8;
      v135 = ((v89 as u64) >> 0x18) as [u8; 5];
      v134 = ((v89 as u64) >> 8) as u16;
      v133 = v89 as u8;
      v23 = v54;
      v173 = v51;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBP_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(&mut v24,v29,&mut v30,&mut v23);
      if v24 != 0x2 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount19WorktreeMountRecordEBD_(&mut v24);
        v60 = *(v32._0_8_ as *mut i64);
        *(v32._0_8_ as *mut i64) = v60 + -1;
        if v60 + -1 != 0 {
          /* kuna: unstructured goto to label_102f2bdc4 */ panic!("kuna: unstructured goto to label_102f2bdc4");
        }
// label_102f2be20:
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v32);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v31);
      }
      else {
        v60 = *(v32._0_8_ as *mut i64);
        *(v32._0_8_ as *mut i64) = v60 + -1;
        if v60 + -1 == 0 {
          /* kuna: unstructured goto to label_102f2be20 */ panic!("kuna: unstructured goto to label_102f2be20");
        }
// label_102f2bdc4:
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v31);
      }
      if v31 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110._0_8_,(v31 as i64) << 5,8);
      }
      if !(v70 != v102) {
        break;
      }
    }
  }
  else {
// label_102f2c550:
    if v102 as i64 - v70 as i64 != 0 {
      v66 = (v102 as i64 - v70 as i64) as u64 / 0x28;
      loop {
        v46 = v70[3];
        v4 = (*v46 as i64 + -1) as *mut *mut *mut *mut *mut i64;
        *v46 = v4;
        if v4 != core::ptr::null_mut__ { // branch-flip
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v70);
          v46 = *v70;
        }
        else {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v70[3]);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v70);
          v46 = *v70;
        }
        if v46 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70[1],(v46 as i64) << 5,8);
        }
        v70 = &mut v70[5];
        v66 -= 1;
        if !(v66 != 0) {
          break;
        }
      }
    }
  }
  if v67 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v67 as i64 * 0x28,8);
  }
  (*v71)(&mut v23,a1,0x107e6a5f8,0x5d,8,0);
  v10 = v23;
  v103 = CONCAT53(v135,CONCAT21(v134,v133)) as *mut *mut *mut *mut *mut *mut *mut i64;
  if v23 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
    v119 = (CONCAT44(v137,v136) >> 8) as [u8; 7];
    v118 = v136 as u8;
    v120 = v138;
    v43 = v42;
    v121 = v139;
    v24 = v23;
    v117 = ((v103 as u64) >> 8) as [u8; 7];
    v116 = v133;
    v5._8_8_ = v62;
    v5._0_8_ = v50;
    v100 = SUB168(v6._0_16_,0);
    v101 = SUB168(v6._0_16_,8);
    v27 = v100;
    v207 = v101;
    v62 = CONCAT71(v119,v118);
    v66 = v62 * 0x28;
    v104 = &mut v103[v62 * 5];
    v68 = v103; // branch-flip
    if v62 != 0 {
      v102 = v23;
      v49 = v103;
      v67 = v103;
      loop {
        v66 -= 0x28;
        v67 = &mut v67[5];
        v70 = &mut v27;
        v55 = *v68 as *mut *mut *mut *mut *mut *mut *mut i64;
        v38 = v68[1];
        v53 = v68[2];
        v217._0_16_ = *(&mut v68[3] as *mut [u8; 16]);
        v68 = &mut v68[5];
        v216 = v53;
        if v55 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
          /* kuna: unstructured goto to label_102f2cbb8 */ panic!("kuna: unstructured goto to label_102f2cbb8");
        }
        v139 = SUB168(v217._0_16_,8);
        v138 = SUB167(v217._0_16_,1);
        v42 = SUB161(v217._0_16_,0);
        v137 = ((v53 as u64) >> 0x20) as u32;
        v136 = SUB84(v53,0);
        v135 = ((v38 as u64) >> 0x18) as [u8; 5];
        v134 = ((v38 as u64) >> 8) as u16;
        v133 = v38 as u8;
        v8._8_8_ = 0xd;
        v8._0_8_ = 0x107e6a655;
        v23 = v55;
        if v139 == 0 {
// label_102f2c940:
          v40 = v8;
          v232 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs22YO9kUvf1T_14worktree_mount;
          v50 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a3cc7,&mut v40);
// label_102f2c964:
          *(*a0 as *mut u64) = 0;
          *((*a0 as i64 + 8) as *mut u64) = v50;
// label_102f2c9ac:
          v62 = *(CONCAT71(v138,v42) as *mut i64) + -1;
          *(CONCAT71(v138,v42) as *mut i64) = v62;
          if v62 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v42);
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v23);
          if v23 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT53(v135,CONCAT21(v134,v133)),(v23 as i64) << 5,8);
          }
          if v104 != v68 {
            v66 /= 0x28;
            loop {
              v46 = v67[3];
              v4 = (*v46 as i64 + -1) as *mut *mut *mut *mut *mut i64;
              *v46 = v4;
              if v4 != core::ptr::null_mut__ { // branch-flip
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v67);
                v46 = *v67;
              }
              else {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v67[3]);
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v67);
                v46 = *v67;
              }
              if v46 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67[1],(v46 as i64) << 5,8);
              }
              v67 = &mut v67[5];
              v66 -= 1;
              if !(v66 != 0) {
                break;
              }
            }
          }
          if v10 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v103,v10 as i64 * 0x28,8);
          }
          if v207 != core::ptr::null_mut__ {
            v66 = v207 as i64 * 0x11 & 0xfffffffffffffff8;
            v1 = (v207 as i64 + v66 + 0x21) as *mut u8;
            if v1 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27 as i64 + (0xffffffffffffffe8 - v66),v1,8);
            }
          }
          v62 = *(CONCAT71(v120,v43) as *mut i64) + -1;
          *(CONCAT71(v120,v43) as *mut i64) = v62;
          if v62 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v43);
          }
          /* kuna: unstructured goto to label_102f2cad0 */ panic!("kuna: unstructured goto to label_102f2cad0");
        }
        v46 = core::ptr::null_mut__;
        v62 = v139 * 0x18;
        v63 = (SUB168(v217._0_16_,0) + 0x20) as *mut i64;
        while  {
          (*v63 != 0xd || (*(v63[-1] as *mut i64) != 0x6f7469736f706572 || *((v63[-1] + 5) as *mut i64) != 0x64695f79726f7469))
        } {
          v46 = (v46 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
          v63 = &mut v63[3];
          v62 -= 0x18;
          if v62 == 0 {
            /* kuna: unstructured goto to label_102f2c940 */ panic!("kuna: unstructured goto to label_102f2c940");
          }
        }
        v22 = v110._0_16_;
        if v53 <= v46 {
          /* kuna: unstructured goto to label_102f2d11c */ panic!("kuna: unstructured goto to label_102f2d11c");
        }
        __RNvXss_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_12FromSqlValue14from_sql_value(&mut v31,&mut v38[v46 as i64 * 4]);
        v49 = v31;
        v50 = v110._0_8_;
        if v31 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
          /* kuna: unstructured goto to label_102f2c964 */ panic!("kuna: unstructured goto to label_102f2c964");
        }
        __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v30,v110._0_8_,v110._8_8_);
        if v30 as i32 != -1 {
          v51 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsghpBqRFaYSg_4uuid5error5ErrorNtB3_8StdError11ext_contextReECs22YO9kUvf1T_14worktree_mount(&mut v30,0x107e6a662,0x39);
          *(*a0 as *mut u64) = 0;
          *((*a0 as i64 + 8) as *mut u64) = v51;
          if v49 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v49,1);
          }
          /* kuna: unstructured goto to label_102f2c9ac */ panic!("kuna: unstructured goto to label_102f2c9ac");
        }
        v41._0_3_ = SUB43(*((&mut v30 as u64 | 4) as *mut u32),0);
        v41._3_4_ = *((((&mut v30 as u64 | 4) as *mut u32) as i64 + 3) as *mut u32);
        v41[0xc] = v179;
        v41._7_5_ = v178;
        v41._13_2_ = v180;
        v41[0xf] = v181;
        if v49 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v49,1);
        }
        v31 = 0x107e6a69b as *mut *mut *mut *mut *mut *mut *mut i64;
        v110._0_8_ = 0x15;
        v70 = &mut v27;
        if v139 == 0 {
// label_102f2c974:
          v30 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut i64;
          v178 = 0x102;
          v177 = 0xf822;
          v176 = 0x50;
          v232 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093a3cc7,&mut v30) as *mut *const ();
// label_102f2c99c:
          *(*a0 as *mut u64) = 0;
          *((*a0 as i64 + 8) as *mut *mut *const ()) = v232;
          /* kuna: unstructured goto to label_102f2c9ac */ panic!("kuna: unstructured goto to label_102f2c9ac");
        }
        v46 = core::ptr::null_mut__;
        v62 = v139 * 0x18;
        v63 = (CONCAT71(v138,v42) + 0x20) as *mut i64;
        while  {
          (*v63 != 0x15 || (v64 = v63[-1] as *mut i64, (*v64 != 0x736978655f657375 || v64[1] != 0x6568635f676e6974) || *((v64 as i64 + 0xd) as *mut i64) != 0x74756f6b63656863))
        } {
          v46 = (v46 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
          v63 = &mut v63[3];
          v62 -= 0x18;
          if v62 == 0 {
            /* kuna: unstructured goto to label_102f2c974 */ panic!("kuna: unstructured goto to label_102f2c974");
          }
        }
        v53 = CONCAT44(v137,v136) as *mut *mut *mut *mut *mut *mut i64;
        v22 = v110._0_16_;
        if v53 <= v46 {
          /* kuna: unstructured goto to label_102f2d11c */ panic!("kuna: unstructured goto to label_102f2d11c");
        }
        __RNvXsv_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionbNtB5_12FromSqlValue14from_sql_value(&mut v40,CONCAT53(v135,CONCAT21(v134,v133)) + v46 as i64 * 0x20);
        if v40 as u8 == 0x1 {
          /* kuna: unstructured goto to label_102f2c99c */ panic!("kuna: unstructured goto to label_102f2c99c");
        }
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs22YO9kUvf1T_14worktree_mount(&mut v27,v41,v40._1_1_);
        v62 = *(CONCAT71(v138,v42) as *mut i64) + -1;
        *(CONCAT71(v138,v42) as *mut i64) = v62;
        if v62 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v42);
        }
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v23);
        if v23 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT53(v135,CONCAT21(v134,v133)),(v23 as i64) << 5,8);
        }
        if !(v68 != v104) {
          break;
        }
      }
    }
    else {
// label_102f2cbb8:
      if v104 as i64 - v68 as i64 != 0 {
        v66 = (v104 as i64 - v68 as i64) as u64 / 0x28;
        loop {
          v46 = v68[3];
          v4 = (*v46 as i64 + -1) as *mut *mut *mut *mut *mut i64;
          *v46 = v4;
          if v4 != core::ptr::null_mut__ { // branch-flip
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v68);
            v46 = *v68;
          }
          else {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v68[3]);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v68);
            v46 = *v68;
          }
          if v46 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68[1],(v46 as i64) << 5,8);
          }
          v68 = &mut v68[5];
          v66 -= 1;
          if !(v66 != 0) {
            break;
          }
        }
      }
    }
    if v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v103,v10 as i64 * 0x28,8);
    }
    v6._8_8_ = v107;
    v6._0_8_ = v106;
    v12._8_8_ = v207 as u64;
    v12._0_8_ = v27 as u64;
    *a0 = v29._0_16_;
    a0[1] = v6._0_16_;
    a0[2] = v12._0_16_;
    a0[3] = v5._0_16_;
    v62 = *(CONCAT71(v120,v43) as *mut i64) + -1;
    *(CONCAT71(v120,v43) as *mut i64) = v62;
    if v62 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v43);
    }
    /* kuna: unstructured goto to label_102f2cb70 */ panic!("kuna: unstructured goto to label_102f2cb70");
  }
  *(*a0 as *mut u64) = 0;
  *((*a0 as i64 + 8) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v103;
// label_102f2cad0:
  v50 = v29._8_8_;
  if v29._8_8_ != 0 {
    if v107 != 0 {
      v64 = (v29._0_8_ + 8) as *mut i64;
      v62 = *(v29._0_8_ as *mut i64);
      v66 = CONCAT17(-(0 <= v62),CONCAT16(-(b'\0' <= (((v62 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v62 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v62 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v62 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v62 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v62 as u64) >> 8) as u8)),-(b'\0' <= (v62 as u8))))))))) & 0x8080808080808080;
      v63 = v29._0_8_ as *mut i64;
      v62 = v107;
      loop {
        while v66 == 0 {
          v69 = &mut v64[1];
          v60 = *v64;
          v63 = &mut v63[-0x178];
          v66 = CONCAT17(-(0 <= v60),CONCAT16(-(b'\0' <= (((v60 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v60 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v60 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v60 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v60 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v60 as u64) >> 8) as u8)),-(b'\0' <= (v60 as u8))))))))) & 0x8080808080808080;
          v64 = v69;
        }
        v3 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        v66 = v66 - 1 & v66;
        v62 -= 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&mut v63[-(((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32) as i64 * 0x2f + -0x2f]);
        if !(v62 != 0) {
          break;
        }
      }
    }
    v62 = v50 * 0x179 + 0x181;
    if v62 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29._0_8_ + v50 * -0x178 + -0x178,v62,8);
    }
  }
// label_102f2cb70:
  v62 = *v44;
  *v44 = v62 + -1;
  if v62 + -1 != 0 {
    return;
  }
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v44);
  return;
// label_102f2d11c:
  v110._0_16_ = v22;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v53,0x109681328);
  v80 = v57;
// label_102f2d128:
// label_102f2d0a8:
  v67 = v99;
  v52 = v80;
// label_102f2cd00:
  if (v74 == 0x1 as *mut *mut *mut *mut *mut *mut *mut i64 && (2 <= v78)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v78 << 5,8);
  }
  if (v75 != 2 && (v75 != 0xff)) {
    if 2 <= v203 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v197,v196),v203 << 5,8);
    }
    (**((CONCAT71(v186,v185) + 0x20) as *mut *mut *const ()))(CONCAT71(v192,v191),CONCAT71(v188,v187),CONCAT71(v190,v189));
  }
  if 1 <= (v81 as i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v81,1);
  }
  if 1 <= (v84 as i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v84 as i64 * 0x14,1);
  }
  if 2 <= v90 as i64 + 1 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v90,1);
  }
  v55 = v96;
// label_102f2ce98:
  v30 = 0x107e6b774 as *mut *mut *mut *mut *mut *mut *mut i64;
  v178 = 0;
  v177 = 0;
  v176 = 0x29;
  v23 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
  v135 = 0x102;
  v134 = 0xf823;
  v133 = 0x18;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v24,0x1093a39e4,&mut v23);
  v120 = ((v52 as u64) >> 8) as [u8; 7];
  v43 = SUB81(v52,0);
  v23 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
  v50 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs22YO9kUvf1T_14worktree_mount(&mut v24,&mut v23);
  *(*a0 as *mut u64) = 0;
  *((*a0 as i64 + 8) as *mut u64) = v50;
  v49 = v98;
// label_102f2c5e0:
  if v49 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v49,1);
  }
// label_102f2c418:
  v46 = *v104;
  *v104 = (v46 as i64 + -1) as *mut *mut *mut *mut *mut *mut i64;
  LORelease();
  if v46 != 0x1 as *mut *mut *mut *mut *mut *mut i64 { // branch-flip
    v62 = *(v32._0_8_ as *mut i64) + -1;
    *(v32._0_8_ as *mut i64) = v62;
// label_102f2c3dc:
    if v62 == 0 {
      /* kuna: unstructured goto to label_102f2c450 */ panic!("kuna: unstructured goto to label_102f2c450");
    }
// label_102f2c484:
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v31);
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v39);
    v62 = *(v32._0_8_ as *mut i64);
    *(v32._0_8_ as *mut i64) = v62 + -1;
    if v62 + -1 != 0 {
      /* kuna: unstructured goto to label_102f2c484 */ panic!("kuna: unstructured goto to label_102f2c484");
    }
// label_102f2c450:
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v32);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&mut v31);
  }
  if v31 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110._0_8_,(v31 as i64) << 5,8);
  }
  if v102 != v70 {
    v66 = v103 as u64 / 0x28;
    loop {
      v46 = v68[3];
      v4 = (*v46 as i64 + -1) as *mut *mut *mut *mut *mut i64;
      *v46 = v4;
      if v4 != core::ptr::null_mut__ { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v68);
        v46 = *v68;
      }
      else {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v68[3]);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v68);
        v46 = *v68;
      }
      if v46 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68[1],(v46 as i64) << 5,8);
      }
      v68 = &mut v68[5];
      v66 -= 1;
      if !(v66 != 0) {
        break;
      }
    }
  }
  if v67 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v67 as i64 * 0x28,8);
  }
  /* kuna: unstructured goto to label_102f2cad0 */ panic!("kuna: unstructured goto to label_102f2cad0");
}