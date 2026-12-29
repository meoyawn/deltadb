// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105e5448c; symbol: __RNvNtCs3D23YHuNlAj_7deltadb3git21load_local_eol_config

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb3git21load_local_eol_config(mut a0: *mut u64, mut a1: *mut *const (), mut a2: *mut *const (), mut a3: *mut *const (), mut a4: *mut u64) // return-dupe x3
{
  let mut v1: *mut *const (); // stack - 0x158 | stack - 0x3f0 | x19 | x20 | x24
  let mut v2: *mut *const (); // x24 | x8
  let mut v3: u64; // stack - 0x558 | x0 | x1 | x8
  let mut v4: u64; // x1
  let mut v5: i64; // x1 | x10 | x20 | x22 | x8
  let mut v6: [u8; 16]; // q0 | x1:x0
  let mut v7: [u8; 16]; // q0 | stack - 0x3c8 | stack - 0x3d0 | x8
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x147 | stack - 0x21f | stack - 0x338 | stack - 0x340
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x147 | stack - 0x21f | stack - 0x338 | stack - 0x340
  let mut v10: [u8; 8]; // q0 | q1 | stack - 0x22f | stack - 0x230 | stack - 0x300 | x1 | x19 | x20 | x22 | x8
  let mut v11: [u8; 16]; // q0 | stack - 0x22f | stack - 0x230
  let mut v12: [u8; 16]; // d0 | q0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x428 | stack - 0x430
  let mut v13: [u8; 16]; // d1 | q1 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x418 | stack - 0x420
  let mut v14: [u8; 16]; // q2 | stack - 0x1d0 | stack - 0x410 | x8
  let mut v15: [u8; 16]; // q3
  let mut v16: *mut *const (); // stack - 0x230 | stack - 0x468 | stack - 0x530 | x19
  let mut v17: *mut (); // stack - 0x300 | stack - 0x3a0 | x23
  let mut v18: u8; // stack - 0x370
  let mut v19: u8; // stack - 0x370 | stack - 0x378 | stack - 0x388
  let mut v20: [u8; 7]; // stack - 0x36f
  let mut v21: [u8; 7]; // stack - 0x36f | stack - 0x377 | stack - 0x387
  let mut v22: [u8; 8]; // stack - 0x300 | x20
  let mut v23: u8; // stack - 0x220 | stack - 0x390
  let mut v24: [u8; 7]; // stack - 0x21f | stack - 0x38f
  let mut v25: u8; // stack - 0x230 | stack - 0x2f0
  let mut v26: *mut *const (); // stack - 0x160 | stack - 0x230 | x0 | x1 | x22 | x9
  let mut v27: *mut *const (); // d0 | stack - 0x230 | stack - 0x470 | stack - 0x538 | x20 | x21 | x8
  let mut v28: i64; // stack - 0x488 | x8
  let mut v29: u8; // stack - 0x130 | stack - 0x200 | stack - 0x321
  let mut v30: i64; // d0 | stack - 0x340 | x1 | x24
  let mut v31: *mut *const (); // q0 | stack - 0x158 | stack - 0x228 | stack - 0x330 | stack - 0x468 | x0 | x19 | x20 | x21 | x22 | x24 | x8 | x9
  let mut v32: u8; // stack - 0x150 | stack - 0x220 | stack - 0x390 | w8
  let mut v33: *mut (); // stack - 0x300 | stack - 0x3a0 | x1 | x23 | x28 | x8
  let mut v34: *mut *const (); // d0 | stack - 0x1c8 | stack - 0x400 | x8
  let mut v35: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x3d8 | stack - 0x3e8 | x1 | x21 | x22 | x8
  let mut v36: i64; // stack - 0x3d0 | x8
  let mut v37: *mut *const (); // stack - 0x3b8 | x8
  let mut v38: *mut *const (); // stack - 0x228 | stack - 0x2f8 | stack - 0x300 | stack - 0x398 | stack - 0x4e0 | x0 | x20 | x22 | x23 | x8
  let mut v39: i64; // stack - 0xc8 | x1
  let mut v40: [u8; 24]; // stack - 0x4a0
  let mut v41: *mut *const (); // stack - 0x470 | stack - 0x4d8 | stack - 0x538 | x20 | x21
  let mut v42: bool; // tmpzr | zr
  let mut v43: *mut i64; // x0 | x10 | x19 | x8
  let mut v44: i64; // stack - 0x340 | x0 | x19 | x20 | x21 | x23 | x24 | x28
  let mut v45: *mut (); // stack - 0x300 | stack - 0x3a0 | stack - 0x560 | stack - 0xc0 | x0 | x20 | x23
  let mut v46: *mut *const (); // stack - 0x158 | stack - 0x228 | stack - 0x2f8 | stack - 0x300 | stack - 0x398 | stack - 0x3e0 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x4e8 | stack - 0x520 | stack - 0x558 | stack - 0xb8 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x23 | x24 | x27 | x28 | x8 | x9
  let mut v47: *mut (); // x0 | x21
  let mut v48: *mut *const (); // stack - 0x228 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x4e0 | stack - 0x4e8 | stack - 0xb8 | x0 | x1 | x19 | x23 | x24 | x25 | x28 | x8
  let mut v49: *mut *const (); // stack - 0x160 | stack - 0x228 | stack - 0x470 | stack - 0x538 | x0 | x19 | x20 | x21
  let mut v50: u64; // stack - 0x338 | stack - 0x560 | x0 | x1 | x20 | x22 | x8 | x9
  let mut v51: [u8; 8]; // stack - 0x300 | stack - 0x3e8 | stack - 0x518 | stack - 0x520 | x1 | x19 | x20 | x21 | x22 | x27 | x8 | x9
  let mut v52: *mut *const (); // stack - 0x158 | stack - 0x398 | stack - 0x3e0 | stack - 0x478 | stack - 0x4e8 | stack - 0x508 | stack - 0x520 | stack - 0xb8 | x0 | x1 | x20 | x22 | x23 | x24 | x25 | x27 | x28 | x8
  let mut v53: u64; // stack - 0x220 | stack - 0x2f0 | stack - 0x338 | stack - 0x500 | x1 | x20 | x22 | x8 | x9
  let mut v54: *mut *const (); // stack - 0x158 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x518 | stack - 0x558 | x20 | x24 | x27 | x8 | x9
  let mut v55: *mut *const (); // stack - 0x3f8 | stack - 0x558 | x24 | x8 | x9
  let mut v56: u8; // w10 | w9
  let mut v57: *mut i32; // x9
  let mut v58: u8; // w10 | w9
  let mut v59: u64; // x0 | x19 | x20 | x21 | x23 | x24
  let mut v60: *mut *const (); // stack - 0x158 | stack - 0x300 | stack - 0x330 | stack - 0x470 | stack - 0x538 | stack - 0x540 | x1 | x19 | x20 | x21 | x23 | x27 | x8
  let mut v61: *mut *const (); // q0 | ram 0x106fe71c8 | stack - 0x158 | stack - 0x228 | stack - 0x2f8 | stack - 0x398 | stack - 0x3e0 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x460 | stack - 0x4e8 | stack - 0x4f8 | stack - 0x508 | stack - 0x520 | stack - 0x540 | stack - 0x558 | stack - 0x588 | stack - 0xb8 | x0 | x1 | x19 | x2 | x20 | x21 | x22 | x23 | x24 | x25 | x27 | x28 | x8 | x9
  let mut v62: *mut u64; // stack - 0x528 | x20 | x8 | x9
  let mut v63: *mut u8; // x20
  let mut v64: *mut *const (); // stack - 0x160 | stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x4e0 | stack - 0x570 | x1 | x19 | x2 | x20 | x22 | x25 | x27 | x28 | x8
  let mut v65: *mut *const (); // stack - 0x158 | stack - 0x160 | stack - 0x228 | stack - 0x2f8 | stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x520 | stack - 0x558 | stack - 0x588 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x24 | x25 | x27 | x28 | x8 | x9
  let mut v66: i64; // stack - 0x2e8 | stack - 0x2f8 | x10 | x22 | x8
  let mut v67: [u8; 8]; // stack - 0x300 | stack - 0x518 | x22
  let mut v68: i64; // stack - 0x540 | x1 | x24 | x27 | x8
  let mut v69: *mut *const (); // stack - 0x158 | stack - 0x160 | stack - 0x228 | stack - 0x2f8 | stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x3d8 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x3f8 | stack - 0x478 | stack - 0x4e0 | stack - 0x558 | x0 | x1 | x10 | x20 | x21 | x22 | x24 | x25 | x28 | x8 | x9
  let mut v70: *mut u8; // stack - 0x550 | x22 | x25 | x9
  let mut v71: *mut u64; // stack - 0x480 | x28
  let mut v72: *mut u64; // stack - 0x480 | x28 | x9
  let mut v73: *mut (); // stack - 0x2f8 | stack - 0x3a0 | stack - 0x510 | x20 | x21 | x23 | x28 | x8
  let mut v74: *mut *const (); // stack - 0x588 | x0 | x2 | x20 | x21 | x23
  let mut v75: *mut *const (); // stack - 0x350 | stack - 0x380 | stack - 0x580 | x0 | x23 | x8
  let mut v76: *mut *const (); // stack - 0x368 | stack - 0x380 | stack - 0x578 | x0 | x11 | x23
  let mut v77: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x570 | x1 | x20 | x22 | x28 | x8
  let mut v78: *mut (); // stack - 0x568 | x10
  let mut v79: *mut u8; // stack - 0x550 | x22 | x25 | x9
  let mut v80: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x548 | x1 | x19 | x22 | x8
  let mut v81: i64; // stack - 0x500 | x1 | x8
  let mut v82: *mut *const (); // stack - 0x230 | stack - 0x468 | stack - 0x4d0 | stack - 0x530 | x19
  let mut v83: [u8; 16]; // q0 | stack - 0x4c8 | x1 | x8
  let mut v84: [u8; 16]; // q1 | stack - 0x450 | stack - 0x4b8 | x0 | x1
  let mut v85: u64; // stack - 0x440 | stack - 0x4a8 | w8 | x8
  let mut v86: *mut u64; // stack - 0x480 | x25 | x28
  let mut v87: *mut *const (); // stack - 0x478 | x25 | x27
  let mut v88: *mut *const (); // q0 | stack - 0x228 | stack - 0x230 | stack - 0x468 | stack - 0x530 | x19 | x8
  let mut v89: *mut *const (); // d1 | stack - 0x220 | stack - 0x460 | x24 | x8
  let mut v90: *mut *const (); // q0 | q1 | ram 0x106fe71c8 | stack - 0x218 | stack - 0x3b8 | stack - 0x458 | stack - 0x4f8 | x1 | x8
  let mut v91: u64; // d1 | d2 | stack - 0x210 | stack - 0x3b0 | stack - 0x450 | x8
  let mut v92: *mut *const (); // q1 | q2 | stack - 0x208 | stack - 0x3a8 | stack - 0x448 | x8
  let mut v93: u64; // d0 | d3 | stack - 0x200 | stack - 0x440 | x8
  let mut v94: u64; // q0 | q3 | ram 0x10993c140 | stack - 0x1f8 | stack - 0x438
  let mut v95: u64; // d0 | stack - 0x1f0 | stack - 0x430
  let mut v96: u64; // q0 | q1 | ram 0x10993c150 | stack - 0x1e8 | stack - 0x428
  let mut v97: i64; // d1 | stack - 0x1e0 | stack - 0x420 | x0
  let mut v98: i64; // q1 | stack - 0x1d8 | stack - 0x418 | x1
  let mut v99: u64; // stack - 0x1d0 | stack - 0x410 | x8
  let mut v100: *mut *const (); // q0 | stack - 0x1c0 | stack - 0x3f8 | stack - 0x520 | stack - 0x558 | x10 | x20 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v101: *mut *const (); // stack - 0x1b8 | stack - 0x3f0 | stack - 0x518 | stack - 0x520 | x19 | x21 | x22 | x24 | x25 | x8 | x9
  let mut v102: *mut *const (); // stack - 0x158 | stack - 0x3e0 | stack - 0x4e8 | stack - 0x520 | stack - 0xb8 | x0 | x1 | x20 | x22 | x23 | x24 | x28
  let mut v103: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x3d8 | stack - 0x3e8 | stack - 0x588 | x0 | x1 | x2 | x20 | x21 | x22 | x23 | x9
  let mut v104: u64; // stack - 0x3c8 | x8
  let mut v105: u64; // stack - 0x3c0 | x9
  let mut v106: u64; // stack - 0x3b0 | x8
  let mut v107: *mut *const (); // stack - 0x3a8 | x8
  let mut v108: *mut *const (); // stack - 0x2f8 | stack - 0x398 | x22 | x27 | x8
  let mut v109: u8; // stack - 0x220 | stack - 0x2f0 | stack - 0x390 | w8
  let mut v110: [u8; 7]; // stack - 0x21f | stack - 0x38f
  let mut v111: u8; // stack - 0x370 | stack - 0x378 | stack - 0x388
  let mut v112: [u8; 7]; // stack - 0x36f | stack - 0x377 | stack - 0x387
  let mut v113: u8; // stack - 0x380
  let mut v114: [u8; 7]; // stack - 0x37f
  let mut v115: u8; // stack - 0x370 | stack - 0x378 | stack - 0x388
  let mut v116: [u8; 7]; // stack - 0x36f | stack - 0x377 | stack - 0x387
  let mut v117: u8; // stack - 0x370 | stack - 0x378 | stack - 0x388
  let mut v118: [u8; 7]; // stack - 0x36f | stack - 0x377 | stack - 0x387
  let mut v119: *mut *const (); // stack - 0x368 | stack - 0x380 | w10 | w8 | x0 | x11 | x23
  let mut v120: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | x1 | x21 | x22
  let mut v121: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | x1 | x22 | x8
  let mut v122: *mut *const (); // stack - 0x350 | stack - 0x380 | x0 | x23 | x8
  let mut v123: *mut *const (); // stack - 0x348 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x378 | stack - 0x388 | x1 | x22 | x8
  let mut v124: u64; // q0 | stack - 0x147 | stack - 0x220 | stack - 0x338 | stack - 0x500 | stack - 0x560 | x20 | x8 | x9
  let mut v125: *mut *const (); // d1 | stack - 0x330 | x21 | x8
  let mut v126: [u8; 7]; // stack - 0x137 | stack - 0x328
  let mut v127: u8; // stack - 0x130 | stack - 0x321
  let mut v128: [u8; 7]; // stack - 0x12f | stack - 0x320
  let mut v129: u8; // stack - 0x319
  let mut v130: u8; // stack - 0x220 | stack - 0x230 | stack - 0x2f0 | stack - 0x390 | w8
  let mut v131: [u8; 7]; // stack - 0x21f | stack - 0x22f | stack - 0x2ef
  let mut v132: u8; // stack - 0x2e8
  let mut v133: [u8; 7]; // stack - 0x2e7
  let mut v134: u8; // stack - 0x210 | stack - 0x2e0
  let mut v135: [u8; 7]; // stack - 0x20f | stack - 0x2df
  let mut v136: u8; // stack - 0x2d8
  let mut v137: [u8; 7]; // stack - 0x2d7 | stack - 0x377 | stack - 0x98
  let mut v138: u8; // stack - 0x200 | stack - 0x2d0 | stack - 0x370 | stack - 0x91
  let mut v139: [u8; 7]; // stack - 0x1ff | stack - 0x2cf | stack - 0x36f | stack - 0x90
  let mut v140: u64; // q1 | stack - 0x1f8 | stack - 0x2c8
  let mut v141: u64; // d1 | stack - 0x2c0
  let mut v142: u64; // q1 | stack - 0x1e8 | stack - 0x2b8
  let mut v143: i64; // d0 | stack - 0x1e0 | stack - 0x2b0
  let mut v144: i64; // q0 | stack - 0x1d8 | stack - 0x2a8
  let mut v145: u64; // d0 | stack - 0x2a0
  let mut v146: u64; // stack - 0x298
  let mut v147: u64; // stack - 0x290
  let mut v148: u64; // stack - 0x288
  let mut v149: u64; // d1 | stack - 0x1b0 | stack - 0x280
  let mut v150: u64; // q1 | stack - 0x1a8 | stack - 0x278
  let mut v151: u64; // d0 | stack - 0x1a0 | stack - 0x270
  let mut v152: u64; // q0 | stack - 0x198 | stack - 0x268
  let mut v153: u64; // d0 | stack - 0x190 | stack - 0x260
  let mut v154: u64; // q0 | stack - 0x188 | stack - 0x258
  let mut v155: u64; // d1 | stack - 0x180 | stack - 0x250
  let mut v156: u64; // q1 | stack - 0x178 | stack - 0x248
  let mut v157: u64; // stack - 0x170 | stack - 0x240 | x8
  let mut v158: [u8; 7]; // stack - 0x22f | stack - 0x2ef
  let mut v159: [u8; 7]; // stack - 0x21f | stack - 0x38f
  let mut v160: *mut *const (); // q0 | q1 | ram 0x106fe71c8 | stack - 0x218 | stack - 0x330 | stack - 0x3b8 | stack - 0x458 | stack - 0x4f8 | x1 | x8
  let mut v161: u8; // stack - 0x210
  let mut v162: [u8; 7]; // stack - 0x20f
  let mut v163: *mut *const (); // q0 | q1 | q2 | stack - 0x208 | stack - 0x2d8 | stack - 0x330 | stack - 0x3a8 | stack - 0x448 | x8
  let mut v164: [u8; 7]; // stack - 0x12f | stack - 0x1ff | stack - 0x320
  let mut v165: u64; // q0 | q1 | q3 | ram 0x10993c140 | stack - 0x1f8 | stack - 0x438
  let mut v166: u8; // stack - 0x1f0 | w10
  let mut v167: u8; // stack - 0x1ef | w8
  let mut v168: [u8; 6]; // stack - 0x1ee
  let mut v169: u64; // q0 | q1 | ram 0x10993c150 | stack - 0x1e8 | stack - 0x428
  let mut v170: i64; // d0 | d1 | stack - 0x1e0 | stack - 0x420 | x0
  let mut v171: i64; // q0 | q1 | stack - 0x1d8 | stack - 0x418 | x1
  let mut v172: u8; // stack - 0x1d0 | tmpzr | w8 | zr
  let mut v173: u8; // stack - 0x1cf
  let mut v174: u8; // stack - 0x1ce
  let mut v175: u8; // stack - 0x1cd
  let mut v176: u32; // stack - 0x1cc
  let mut v177: *mut *const (); // d0 | q0 | stack - 0x1c8 | stack - 0x400 | x8
  let mut v178: *mut *const (); // d1 | q0 | stack - 0x1c0 | stack - 0x3f8 | stack - 0x520 | stack - 0x558 | x10 | x20 | x22 | x23 | x24 | x27 | x8 | x9
  let mut v179: *mut *const (); // q1 | stack - 0x1b8 | stack - 0x3f0 | x8 | x9
  let mut v180: u64; // d1 | stack - 0x1b0
  let mut v181: u64; // q1 | stack - 0x1a8
  let mut v182: u64; // d0 | stack - 0x1a0
  let mut v183: u64; // q0 | stack - 0x198
  let mut v184: u64; // d0 | stack - 0x190
  let mut v185: u64; // q0 | stack - 0x188
  let mut v186: u64; // d1 | stack - 0x180
  let mut v187: u64; // q1 | stack - 0x178
  let mut v188: u64; // stack - 0x170 | x8
  let mut v189: *mut *const (); // stack - 0x158 | stack - 0x228 | x1 | x20 | x21 | x23 | x24
  let mut v190: u8; // stack - 0x150 | stack - 0x220 | w8
  let mut v191: [u8; 7]; // stack - 0x14f | stack - 0x21f
  let mut v192: u8; // stack - 0x148
  let mut v193: u64; // stack - 0x147
  let mut v194: [u8; 7]; // stack - 0x13f
  let mut v195: u8; // stack - 0x138
  let mut v196: [u8; 7]; // stack - 0x137
  let mut v197: u8; // stack - 0x130
  let mut v198: [u8; 7]; // stack - 0x12f
  let mut v199: u16; // stack - 0x128 | stack - 0x1f8 | w11 | w9
  let mut v200: u8; // stack - 0x126 | stack - 0x1f6 | w10
  let mut v201: u64; // stack - 0x100
  let mut v202: *mut (); // stack - 0x560 | stack - 0xc0 | x20
  let mut v203: *mut *const (); // stack - 0xb8 | x23 | x28
  let mut v204: u64; // d0 | stack - 0x2ef | stack - 0xb0
  let mut v205: u64; // q0 | stack - 0x2e7 | stack - 0xa8
  let mut v206: u64; // d1 | stack - 0x2df | stack - 0xa0
  let mut v207: [u8; 7]; // stack - 0x377 | stack - 0x98
  let mut v208: u8; // stack - 0x370 | stack - 0x91
  let mut v209: [u8; 7]; // stack - 0x36f | stack - 0x90
  
  v49 = 0x1099f7548 as *mut *const ();
  v62 = a0;
  v64 = a2;
  v48 = a1;
  if dat_1099f7548 != 0 {
    /* kuna: unstructured goto to label_105e5664c */ panic!("kuna: unstructured goto to label_105e5664c");
  }
// label_105e544dc:
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v25,dat_1099f7558,dat_1099f7560);
  v26 = 0x1 as *mut *const ();
  v189 = core::ptr::null_mut__;
  v196 = 0;
  v195 = 0;
  v201 = 0;
  __RINvMsi_NtCs82bWklYMk3w_3std7processNtB6_7Command4argsINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlattenINtNtBZ_6option8IntoIterARej2_EEB2b_ECs3D23YHuNlAj_7deltadb(&mut v25,&mut v26);
  v153 = v184;
  v154 = v185;
  v155 = v186;
  v156 = v187;
  v157 = v188;
  v145 = CONCAT44(v176,CONCAT13(v175,CONCAT12(v174,CONCAT11(v173,v172))));
  v146 = v177 as u64;
  v147 = v178 as u64;
  v148 = v179 as u64;
  v149 = v180;
  v150 = v181;
  v151 = v182;
  v152 = v183;
  v135 = v162;
  v134 = v161;
  v137 = ((v163 as u64) >> 8) as [u8; 7];
  v136 = SUB81(v163,0);
  v139 = v164;
  v138 = v29;
  v140 = v165;
  v141 = CONCAT62(v168,CONCAT11(v167,v166));
  v142 = v169;
  v143 = v170;
  v144 = v171;
  v10._1_7_ = v158;
  v10[0] = v25;
  v38 = v31;
  v133 = ((v160 as u64) >> 8) as [u8; 7];
  v132 = SUB81(v160,0);
  v131 = v159;
  v130 = v32;
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(v10,v48,v64);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v10,0x1091dee60,6);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v10,___list__show_originFailed_to_run_git_config___listGIT_ATTR_NOSYSTEMattributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,6);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v10,___show_originFailed_to_run_git_config___listGIT_ATTR_NOSYSTEMattributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,0xd);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v10,__zFailed_to_run_git_merge_treegit_merge_tree_produced_no_outputnon_utf8_git_merge_tree_tree_idnon_utf8_conflicted_path_from_git_merge_treeusage_unknown_optionremoteget_urlFailed_to_run_git_remote_get_url__quietFailed_to_run_git_rev_parse_m_pFailed_to_run_git_commit_tree__allFailed_to_run_git_merge_basegit_merge_basesymbolic_ref__shortFailed_to_run_git_symbolic_reffailed_to_parse_git_rev_list___count_outputfetch_refspecs_requires_at_least_one_refspecFailed_to_run_git_fetchinit_defaultBranchFailed_to_read_git_init_defaultBranch__format___refname____objectname____symref___no_pagerFailed_to_run_git_check_ref_format___branchgit_merge_base_without_shallow_boundaries__porcelainFailed_to_run_git_push__is_shallow_repositoryFailed_to_check_whether_git_repository_is_shallow__unshallow_,2);
  __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(&mut v27,v10);
  v16 = v88;
  v49 = v27;
  if v27 == 0xffffffffffffffff as *mut *const () {
    v59 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v88,_Failed_to_run_git_config___listGIT_ATTR_NOSYSTEMattributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,0x1f);
    *v62 = 0xffffffffffffffff;
    v62[1] = v59;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v10);
    return;
  }
  v83._8_8_ = v90 as u64;
  v83._0_8_ = v89 as u64;
  v84._8_8_ = v92 as u64;
  v84._0_8_ = v91;
  v85 = v93;
  v41 = v27;
  v82 = v88;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v10);
  if v85 as i32 != 0 {
    __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v25,v84._0_8_,v84._8_8_);
    v49 = v31;
    v6._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(v31,CONCAT71(v159,v32));
    v189 = SUB168(v6._0_16_,8);
    v26 = SUB168(v6._0_16_,0);
    v38 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v10._0_8_ = &mut v26 as [u8; 8];
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v40,0x10943733b,v10);
    if 1 <= CONCAT71(v158,v25) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,CONCAT71(v158,v25),1);
    }
    v59 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v40);
    *v62 = 0xffffffffffffffff;
    v62[1] = v59;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process6OutputECs3D23YHuNlAj_7deltadb(&mut v41);
    return;
  }
  v158 = ((v16 as u64) >> 8) as [u8; 7];
  v25 = v16 as u8;
  v31 = v83._0_8_ as *mut *const ();
  v32 = b'\0';
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecRShEINtB2_18SpecFromIterNestedB11_INtNtNtCs8Mbv00yxnRz_4core5slice4iter5SplithNCNvNtCs3D23YHuNlAj_7deltadb3git21load_local_eol_config0EE9from_iterB2n_(&mut v28,&mut v25);
  v69 = v87;
  v71 = v86;
  v43 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v43[2] as *mut u8) != 0x1 { // branch-flip
    v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v171 = SUB168(v6._0_16_,8);
    v170 = SUB168(v6._0_16_,0);
    v43[1] = v171;
    *(&mut v43[2] as *mut u8) = 1;
  }
  else {
    v170 = *v43;
    v171 = v43[1];
  }
  v61 = dat_106fe71c8;
  *v43 = v170 + 1;
  v175 = 0;
  v174 = 0;
  v173 = 0;
  v172 = 0;
  v164 = ((dat_10993c138 as u64) >> 8) as [u8; 7];
  v29 = dat_10993c138 as u8;
  v165 = dat_10993c140;
  v168 = ((dat_10993c148 as u64) >> 0x10) as [u8; 6];
  v167 = ((dat_10993c148 as u64) >> 8) as u8;
  v166 = dat_10993c148 as u8;
  v169 = dat_10993c150;
  v158 = 0;
  v25 = b'\0';
  v31 = 0x8 as *mut *const ();
  v59 = 2;
  v159 = ((dat_106fe71c0 as u64) >> 8) as [u8; 7];
  v24 = v159;
  v32 = dat_106fe71c0 as u8;
  v23 = v32;
  v160 = dat_106fe71c8;
  v60 = v49;
  v65 = 0xffffffffffffffff as *mut *const ();
  v52 = v48;
// label_105e5468c:
  loop {
    v46 = v52;
    v51 = v65 as [u8; 8];
    v52 = v69;
    loop {
      v72 = v71;
      if v52 == core::ptr::null_mut__ {
        v95 = CONCAT62(v168,CONCAT11(v167,v166));
        v96 = v169;
        v97 = v170;
        v98 = v171;
        v99 = CONCAT44(v176,CONCAT13(v175,CONCAT12(v174,CONCAT11(v173,v172))));
        v27 = CONCAT71(v158,v25) as *mut *const ();
        v89 = CONCAT71(v159,v32) as *mut *const ();
        v88 = v31;
        v90 = v160;
        v91 = CONCAT71(v162,v161);
        v93 = CONCAT71(v164,v29);
        v92 = v163;
        v94 = v165;
        v118 = 0xffffffffffffff;
        v117 = 0xff;
        v121 = 0xffffffffffffffff as *mut *const ();
        v33 = core::ptr::null_mut__;
        v108 = 0x8 as *mut *const ();
        v112 = ((v61 as u64) >> 8) as [u8; 7];
        v111 = SUB81(v61,0);
        v109 = v23;
        v110 = v24;
        if dat_1099f7548 != 0 {
          v26 = 0x1099f7548 as *mut *const ();
          v158 = ((&mut v26 as u64) >> 8) as [u8; 7];
          v25 = &mut v26 as u8;
          __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(0x1099f7548,1,&mut v25,0x10993c0d8,0x10993c100);
        }
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v25,dat_1099f7558,dat_1099f7560);
        v69 = 0x1 as *mut *const ();
        v26 = 0x1 as *mut *const ();
        v189 = core::ptr::null_mut__;
        v196 = 0;
        v195 = 0;
        v201 = 0;
        __RINvMsi_NtCs82bWklYMk3w_3std7processNtB6_7Command4argsINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlattenINtNtBZ_6option8IntoIterARej2_EEB2b_ECs3D23YHuNlAj_7deltadb(&mut v25,&mut v26);
        v153 = v184;
        v154 = v185;
        v155 = v186;
        v156 = v187;
        v157 = v188;
        v145 = CONCAT44(v176,CONCAT13(v175,CONCAT12(v174,CONCAT11(v173,v172))));
        v146 = v177 as u64;
        v147 = v178 as u64;
        v148 = v179 as u64;
        v149 = v180;
        v150 = v181;
        v151 = v182;
        v152 = v183;
        v135 = v162;
        v134 = v161;
        v137 = ((v163 as u64) >> 8) as [u8; 7];
        v136 = SUB81(v163,0);
        v139 = v164;
        v138 = v29;
        v140 = v165;
        v141 = CONCAT62(v168,CONCAT11(v167,v166));
        v142 = v169;
        v143 = v170;
        v144 = v171;
        v10._1_7_ = v158;
        v10[0] = v25;
        v38 = v31;
        v133 = ((v160 as u64) >> 8) as [u8; 7];
        v132 = SUB81(v160,0);
        v131 = v159;
        v130 = v32;
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(v10,v48,v64);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v10,_var_l_,3);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v10,__l_,2);
        __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(&mut v30,v10);
        v44 = v30;
        a1 = v46;
        if v30 != -1 {
          v60 = v125;
          v50 = v124;
          v68 = CONCAT17(v127,v126);
          v3 = CONCAT17(v129,v128);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v10);
          __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v30,v50,v60);
          v53 = v124;
          v158 = 0;
          v25 = b'\0';
          v31 = v125;
          v159 = (v124 >> 8) as [u8; 7];
          v32 = v124 as u8;
          v160 = v125;
          v162 = 0;
          v161 = 0;
          v163 = v125;
          v164 = 0xa000000;
          v29 = 10;
          v165 = CONCAT71(v165._1_7_,1);
          v59 = 0x525454415f544947;
          v167 = 0;
          v166 = 0;
          /* kuna: unstructured goto to label_105e54ddc */ panic!("kuna: unstructured goto to label_105e54ddc");
        }
        if (2 <= (v124 & 3) - 2 && (v124 & 3 != 0)) {
          v31 = (v124 - 1) as *mut *const ();
          v25 = 0x3;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v31);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v10);
        v79 = CONCAT71(v110,v109) as *mut u8;
        v60 = CONCAT71(v112,v111) as *mut *const ();
        v78 = CONCAT71(v114,v113) as *mut ();
        v67 = CONCAT71(v116,v115) as *mut *const ();
        v81 = CONCAT71(v118,v117);
        v80 = v121;
        v75 = v122;
        v76 = v119;
        v77 = v123;
        v69 = v120;
        v52 = v108;
        v73 = v33;
        /* kuna: unstructured goto to label_105e55124 */ panic!("kuna: unstructured goto to label_105e55124");
      }
      v69 = v52;
      if (0x2 as *mut *const ()) <= v52 {
        v69 = 0x2 as *mut *const ();
      }
      v71 = &mut v72[v69 as i64 * 2];
      v69 = &mut v52[-(v69 as i64)];
      v42 = v52 == 0x1 as *mut *const ();
      v52 = v69;
      if !(v42) {
        break;
      }
    }
    v50 = v72[3];
    v65 = v51 as *mut *const ();
    v52 = v46;
    if !(v50 == 0) {
      break;
    }
  }
  v53 = 0;
  v44 = v72[2];
  loop {
    if *((v44 + v53) as *mut u8) == b'\n' {
      v60 = (!v53 + v50) as *mut *const ();
      v63 = (v44 + v53 + 1) as *mut u8;
      __RNvMNtCs8Mbv00yxnRz_4core3stre9from_utf8(v10,v44,v53);
      /* kuna: unstructured goto to label_105e54724 */ panic!("kuna: unstructured goto to label_105e54724");
    }
    v53 += 1;
    if !(v50 != v53) {
      break;
    }
  }
  v63 = core::ptr::null_mut__;
  __RNvMNtCs8Mbv00yxnRz_4core3stre9from_utf8(v10);
// label_105e54724:
  if v10._0_8_ != 1 {
    v50 = CONCAT71(v131,v130);
    if 0xe < (v50 as i64) {
      if v50 == 0xf {
        if *(v38 as *mut i64) != 0x6e67692e65726f63 || *(&mut v38[7] as *mut i64) != 0x6573616365726f6e {
          /* kuna: unstructured goto to label_105e54968 */ panic!("kuna: unstructured goto to label_105e54968");
        }
        v174 = __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool(v63,v60) & 0xfd;
        /* kuna: unstructured goto to label_105e54728 */ panic!("kuna: unstructured goto to label_105e54728");
      }
      if v50 != 0x13 {
        /* kuna: unstructured goto to label_105e54874 */ panic!("kuna: unstructured goto to label_105e54874");
      }
      if (*(v38 as *mut i64) != 0x7474612e65726f63 || *(&mut v38[8] as *mut i64) != 0x6673657475626972) || *(&mut v38[0xb] as *mut i64) != 0x656c696673657475 {
        /* kuna: unstructured goto to label_105e54968 */ panic!("kuna: unstructured goto to label_105e54968");
      }
      if v63 != core::ptr::null_mut__ {
        __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v26,v63,v60);
        v60 = v189;
        v74 = CONCAT71(v191,v190) as *mut *const ();
        if v26 != 0xffffffffffffffff as *mut *const () { // branch-flip
          v65 = v26;
          v52 = v189;
        }
        else {
          __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(v10,v74,0,1,1);
          v65 = v38;
          a2 = v38;
          if v10._0_8_ == 1 {
// label_105e56740:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,CONCAT71(v131,v130));
            /* kuna: unstructured goto to label_105e5674c */ panic!("kuna: unstructured goto to label_105e5674c");
          }
          v52 = CONCAT71(v131,v130) as *mut *const ();
          if v74 != core::ptr::null_mut__ { // branch-flip
            memcpy(v52,v60,v74 as u64);
          }
          else {
            v74 = core::ptr::null_mut__;
          }
        }
        v60 = v51 as *mut *const ();
        if ((v51 as i64 + -1) as *mut *const ()) <= (0xfffffffffffffffd as *mut *const ()) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v51,1);
        }
      }
      /* kuna: unstructured goto to label_105e5468c */ panic!("kuna: unstructured goto to label_105e5468c");
    }
    if v50 != 8 { // branch-flip
      if v50 == 0xd {
        if *(v38 as *mut i64) != 0x7475612e65726f63 || *(&mut v38[5] as *mut i64) != 0x666c72636f747561 { // branch-flip
          if *(v38 as *mut i64) != 0x6d79732e65726f63 || *(&mut v38[5] as *mut i64) != 0x736b6e696c6d7973 {
            /* kuna: unstructured goto to label_105e54968 */ panic!("kuna: unstructured goto to label_105e54968");
          }
          v173 = __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool(v63,v60) & 0xfd ^ 1;
        }
        else {
          if (v63 != core::ptr::null_mut__ && (v60 == 0x5 as *mut *const ())) {
            v56 = 0x20;
            if 0x1a <= *v63 as u32 - 0x41 {
              v56 = 0;
            }
            if v56 | *v63 == 0x69 {
              v56 = 0x20;
              if 0x1a <= v63[1] as u32 - 0x41 {
                v56 = 0;
              }
              if v56 | v63[1] == 0x6e {
                v56 = 0x20;
                if 0x1a <= v63[2] as u32 - 0x41 {
                  v56 = 0;
                }
                if v56 | v63[2] == 0x70 {
                  v56 = 0x20;
                  if 0x1a <= v63[3] as u32 - 0x41 {
                    v56 = 0;
                  }
                  if v56 | v63[3] == 0x75 {
                    v56 = 0x20;
                    if 0x1a <= v63[4] as u32 - 0x41 {
                      v56 = 0;
                    }
                    if v56 | v63[4] == 0x74 {
                      v175 = 2;
                      /* kuna: unstructured goto to label_105e54728 */ panic!("kuna: unstructured goto to label_105e54728");
                    }
                  }
                }
              }
            }
          }
          v175 = __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool(v63,v60) & 0xfd;
        }
        /* kuna: unstructured goto to label_105e54728 */ panic!("kuna: unstructured goto to label_105e54728");
      }
// label_105e54874:
      if 7 > v50 {
        /* kuna: unstructured goto to label_105e5468c */ panic!("kuna: unstructured goto to label_105e5468c");
      }
// label_105e54968:
      if !(*(v38 as *mut i32) == 0x746c6966 && *(&mut v38[3] as *mut i32) == 0x2e726574) {
        /* kuna: unstructured goto to label_105e5468c */ panic!("kuna: unstructured goto to label_105e5468c");
      }
      v50 -= 7;
      v60 = &mut v38[7];
      v53 = v50;
      loop {
        v6._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr7memrchr(0x2e,v60,v53);
        v53 = SUB168(v6._0_16_,8);
        if SUB168(v6._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_105e54728 */ panic!("kuna: unstructured goto to label_105e54728");
        }
        if (v53 < v50 && (v60[v53] == 0x2e)) {
          __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(v10,v53,0,1,1);
          v46 = v38;
          a2 = v38;
          if v10._0_8_ == 1 {
            /* kuna: unstructured goto to label_105e56740 */ panic!("kuna: unstructured goto to label_105e56740");
          }
          v73 = CONCAT71(v131,v130) as *mut ();
          if v53 != 0 {
            memcpy(v73,v60,v53);
          }
          v38 = v73;
          v10._0_8_ = v46 as [u8; 8];
          v131 = SUB167(v6._0_16_,9);
          v130 = SUB161(v6._0_16_,8);
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs3D23YHuNlAj_7deltadb(&mut v29,v10);
          /* kuna: unstructured goto to label_105e54728 */ panic!("kuna: unstructured goto to label_105e54728");
        }
        if !(v53 <= v50) {
          break;
        }
      }
    }
    else {
      if *(v38 as *mut i64) != 0x6c6f652e65726f63 {
        /* kuna: unstructured goto to label_105e54968 */ panic!("kuna: unstructured goto to label_105e54968");
      }
      if v63 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105e5468c */ panic!("kuna: unstructured goto to label_105e5468c");
      }
      if v60 == 0x4 as *mut *const () {
        v58 = 0x20;
        v56 = v58;
        if 0x1a <= *v63 as u32 - 0x41 {
          v56 = 0;
        }
        if v56 | *v63 == 99 {
          if 0x1a <= v63[1] as u32 - 0x41 {
            v58 = 0;
          }
          if v58 | v63[1] == 0x72 {
            v58 = 0x20;
            v56 = v58;
            if 0x1a <= v63[2] as u32 - 0x41 {
              v56 = 0;
            }
            if v56 | v63[2] == 0x6c {
              if 0x1a <= v63[3] as u32 - 0x41 {
                v58 = 0;
              }
              v172 = v58 | v63[3] == 0x66;
              /* kuna: unstructured goto to label_105e54728 */ panic!("kuna: unstructured goto to label_105e54728");
            }
          }
        }
      }
      v172 = 0;
    }
  }
// label_105e54728:
  /* kuna: unstructured goto to label_105e5468c */ panic!("kuna: unstructured goto to label_105e5468c");
// label_105e5663c:
  v49 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v74) as *mut *const ();
// label_105e5664c:
  v158 = ((&mut v26 as u64) >> 8) as [u8; 7];
  v25 = &mut v26 as u8;
  v26 = v49;
  __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(v49,1,&mut v25,0x10993c0d8,0x10993c100);
  v62 = a0;
  v64 = a2;
  v48 = a1;
  /* kuna: unstructured goto to label_105e544dc */ panic!("kuna: unstructured goto to label_105e544dc");
  loop {
    v2 = &mut v55[0x18];
    v59 = *(&mut v55[8] as *mut u64);
    v3 = *(&mut v55[0x10] as *mut u64);
    v44 -= 0x18;
    v55 = v2;
    if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v59,v3,v61,v46) & 1 != 0 {
      break;
    }
// label_105e55d3c:
    a1 = v46;
    if v44 == 0 {
      if v1 == v34 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
        v54 = v100;
      }
      v54 = &mut v54[v1 as i64 * 0x18];
      *(v54 as *mut [u8; 8]) = v51;
      *(&mut v54[8] as *mut *mut *const ()) = v61;
      *(&mut v54[0x10] as *mut *mut *const ()) = v46;
      v101 = &mut v1[1];
      /* kuna: unstructured goto to label_105e55d8c */ panic!("kuna: unstructured goto to label_105e55d8c");
    }
  }
  if v51 != 0 {
// label_105e55d84:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v51,1);
    a1 = v46;
  }
// label_105e55d8c:
  if v69 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v69,1);
  }
  /* kuna: unstructured goto to label_105e55df0 */ panic!("kuna: unstructured goto to label_105e55df0");
  loop {
    v1 = &mut v54[0x18];
    v59 = *(&mut v54[8] as *mut u64);
    v3 = *(&mut v54[0x10] as *mut u64);
    a1 = &mut a1[-0x18];
    v54 = v1;
    if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v59,v3,v65,a2) & 1 != 0 {
      break;
    }
// label_105e55c4c:
    if a1 == core::ptr::null_mut__ {
      if v46 == v34 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
        v61 = v100;
      }
      v61 = &mut v61[v46 as i64 * 0x18];
      *(v61 as *mut *mut *const ()) = v69;
      *(&mut v61[8] as *mut *mut *const ()) = v65;
      *(&mut v61[0x10] as *mut *mut *const ()) = a2;
      v101 = &mut v46[1];
      a1 = core::ptr::null_mut__;
      /* kuna: unstructured goto to label_105e55df0 */ panic!("kuna: unstructured goto to label_105e55df0");
    }
  }
  if v69 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v69,1);
  }
// label_105e55df0:
  if v39 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v202,v39,1);
  }
// label_105e557c8:
  v69 = 0x656c6966 as *mut *const ();
  a4 = &mut a4[v67 as i64 * 2];
  a3 = &mut a3[-(v67 as i64)];
  if a3 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_105e55e0c */ panic!("kuna: unstructured goto to label_105e55e0c");
  }
  /* kuna: unstructured goto to label_105e557d4 */ panic!("kuna: unstructured goto to label_105e557d4");
  while v167 & 1 == 0 {
// label_105e54ddc:
    v5 = CONCAT71(v159,v32);
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v10,&mut v32);
    if v10._0_8_ != 1 { // branch-flip
      if v167 & 1 != 0 {
        break;
      }
      v167 = 1;
      v60 = CONCAT71(v158,v25) as *mut *const ();
      if (v166 & 1 == 0 && (v31 == v60)) {
        break;
      }
      v66 = v31 as i64 - v60 as i64;
      v60 = &mut v60[CONCAT71(v159,v32)];
    }
    else {
      v66 = CONCAT71(v131,v130) - CONCAT71(v158,v25);
      v60 = (v5 + CONCAT71(v158,v25)) as *mut *const ();
      v25 = v130;
      v158 = v131;
    }
    if (v66 != 0 && (v60[v66 + -1] == 10)) {
      v5 = v66 + -1;
      if v5 != 0 { // branch-flip
        if v60[v66 + -2] == 0xd {
          v5 = v66 + -2;
        }
        v66 = v5;
      }
      else {
        v66 = v5;
      }
    }
    v38 = v66 as *mut *const ();
    v10._0_8_ = v60 as [u8; 8];
    v131 = 0;
    v130 = b'\0';
    v133 = ((v66 as u64) >> 8) as [u8; 7];
    v132 = v66 as u8;
    v136 = 1;
    v135 = 0x3d000000;
    v134 = 0x3d;
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v26,v10);
    if v26 as u64 & 1 != 0 {
      v52 = v189;
      v6._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(&mut v60[CONCAT71(v191,v190)],v66 - CONCAT71(v191,v190));
      a2 = SUB168(v6._0_16_,8);
      if a2 != core::ptr::null_mut__ {
        if (a2 as i64) < 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,a1);
          break;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        a1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut *const ();
        if a1 == core::ptr::null_mut__ {
// label_105e5674c:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v69,a2);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,a2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(a1,SUB168(v6._0_16_,0),a2 as u64);
        v20 = v118;
        v18 = v117;
        if v52 != 0x11 as *mut *const () { // branch-flip
          if v52 != 0xf as *mut *const () { // branch-flip
// label_105e54dc4:
            v117 = v18;
            v118 = v20;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,a2,1);
          }
          else {
            v117 = SUB161(v6._0_16_,8);
            v19 = v117;
            v118 = SUB167(v6._0_16_,9);
            v21 = v118;
            if *(v60 as *mut i64) != 0x525454415f544947 || *(&mut v60[7] as *mut i64) != 0x4d45545359535f52 { // branch-flip
              if *(v60 as *mut i64) != 0x525454415f544947 || *(&mut v60[7] as *mut i64) != 0x4c41424f4c475f52 {
                /* kuna: unstructured goto to label_105e54dc4 */ panic!("kuna: unstructured goto to label_105e54dc4");
              }
              v5 = CONCAT71(v20,v18);
              if (v5 != -1 && (v5 != 0)) {
                v117 = v18;
                v118 = v20;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v119,v5,1);
              }
              v119 = a1;
              v117 = v19;
              v118 = v21;
              v120 = a2;
            }
            else {
              v5 = CONCAT71(v112,v111);
              v117 = v18;
              v118 = v20;
              if v5 != -1 {
                if v5 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v114,v113),v5,1);
                }
              }
              v114 = ((a1 as u64) >> 8) as [u8; 7];
              v113 = SUB81(a1,0);
              v111 = v19;
              v112 = v21;
              v115 = v19;
              v116 = v21;
            }
          }
        }
        else if (*(v60 as *mut i64) != 0x464e4f435f544947 || *(&mut v60[8] as *mut i64) != 0x45545359535f4749) || v60[0x10] != 0x4d { // branch-flip
          if (*(v60 as *mut i64) != 0x464e4f435f544947 || *(&mut v60[8] as *mut i64) != 0x41424f4c475f4749) || v60[0x10] != 0x4c {
            /* kuna: unstructured goto to label_105e54dc4 */ panic!("kuna: unstructured goto to label_105e54dc4");
          }
          v73 = CONCAT71(v110,v109) as *mut ();
          if v73 == v33 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v33);
          }
          v60 = &mut v108[v73 as i64 * 0x18];
          *(v60 as *mut *mut *const ()) = a2;
          *(&mut v60[8] as *mut *mut *const ()) = a1;
          *(&mut v60[0x10] as *mut *mut *const ()) = a2;
          v110 = (((v73 as i64 + 1) as u64) >> 8) as [u8; 7];
          v109 = (v73 as i64 + 1) as u8;
        }
        else {
          if (v121 != 0xffffffffffffffff as *mut *const () && (v121 != core::ptr::null_mut__)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122,v121,1);
          }
          v122 = a1;
          v121 = a2;
          v123 = a2;
        }
      }
    }
  }
  if ((v30 - 1) as u64) <= 0xfffffffffffffffd {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v30,1);
  }
  v69 = v120;
  v52 = v108;
  v73 = v33;
  v79 = CONCAT71(v110,v109) as *mut u8;
  v60 = CONCAT71(v112,v111) as *mut *const ();
  v78 = CONCAT71(v114,v113) as *mut ();
  v67 = CONCAT71(v116,v115) as *mut *const ();
  v81 = CONCAT71(v118,v117);
  v80 = v121;
  v75 = v122;
  v76 = v119;
  v77 = v123;
  if v44 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v44,1);
  }
  if v68 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v68,1);
  }
// label_105e55124:
  v34 = core::ptr::null_mut__;
  v100 = 0x8 as *mut *const ();
  v101 = core::ptr::null_mut__;
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(v10,_GIT_ATTR_NOSYSTEMattributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,0x11);
  v22 = v10._0_8_;
  v61 = v60;
  if v10._0_8_ == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_105e551cc */ panic!("kuna: unstructured goto to label_105e551cc");
  }
  a1 = v38;
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v25,v38,CONCAT71(v131,v130));
  v65 = v31;
  v50 = __RNvNtCs3D23YHuNlAj_7deltadb14git_attributes17parse_config_bool(v31,CONCAT71(v159,v32));
  v61 = ((v50 as u32 & 0xff) as u64) as *mut *const ();
  if 1 <= CONCAT71(v158,v25) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,CONCAT71(v158,v25),1);
  }
  if v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v22,1);
  }
  if v50 & 0xff != 0 {
    /* kuna: unstructured goto to label_105e551d4 */ panic!("kuna: unstructured goto to label_105e551d4");
  }
  if v60 == 0xffffffffffffffff as *mut *const () {
    /* kuna: unstructured goto to label_105e551d4 */ panic!("kuna: unstructured goto to label_105e551d4");
  }
  loop {
    if 0 <= (v67 as i64) {
      /* kuna: unstructured goto to label_105e551f4 */ panic!("kuna: unstructured goto to label_105e551f4");
    }
    a1 = core::ptr::null_mut__;
// label_105e551c0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,v67);
// label_105e551cc:
    if !(v61 != 0xffffffffffffffff as *mut *const ()) {
      break;
    }
  }
// label_105e551d4:
  if v81 != -1 {
    loop {
      if 0 <= (v69 as i64) {
        if v69 != core::ptr::null_mut__ { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v67 = 1;
          v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v69,1) as *mut *const ();
          if v65 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105e551e8 */ panic!("kuna: unstructured goto to label_105e551e8");
          }
          memcpy(v65,v76,v69 as u64);
          v102 = v65;
          v61 = v102;
        }
        else {
          v102 = 0x1 as *mut *const ();
          v61 = v102;
        }
        v35 = v69;
        v103 = v69;
        if (0xfffffffffffffffd as *mut *const ()) < ((v51 as i64 + -1) as *mut *const ()) {
          /* kuna: unstructured goto to label_105e554b0 */ panic!("kuna: unstructured goto to label_105e554b0");
        }
        v65 = v69;
        /* kuna: unstructured goto to label_105e5549c */ panic!("kuna: unstructured goto to label_105e5549c");
      }
      v67 = 0;
// label_105e551e8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v67,v69);
// label_105e551f4:
      if v67 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        a1 = 0x1 as *mut *const ();
        v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v67,1) as *mut ();
        if v45 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105e551c0 */ panic!("kuna: unstructured goto to label_105e551c0");
        }
        memcpy(v45,v78,v67 as u64);
        if v101 == v34 {
// label_105e55230:
          v61 = v101;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
          v101 = v61;
        }
      }
      else {
        v45 = 0x1 as *mut ();
        if v101 == v34 {
          /* kuna: unstructured goto to label_105e55230 */ panic!("kuna: unstructured goto to label_105e55230");
        }
      }
      v61 = &mut v100[v101 as i64 * 0x18];
      *(v61 as *mut [u8; 8]) = v67;
      *(&mut v61[8] as *mut *mut ()) = v45;
      *(&mut v61[0x10] as *mut [u8; 8]) = v67;
      v65 = &mut v101[1];
      v61 = v101;
      v101 = v65;
      if v81 == -1 {
        break;
      }
    }
  }
  if v51 != 0xffffffffffffffff { // branch-flip
    v6._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path13__strip_prefix(v46,v74,0x1091f0778,1);
    v65 = SUB168(v6._0_16_,8);
    a1 = v74; // branch-flip
    if SUB168(v6._0_16_,0) != 0 {
      __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,0x1077665d0,4);
      if CONCAT71(v158,v25) != -1 { // branch-flip
        v67 = CONCAT71(v158,v25) as *mut *const ();
        v38 = v31;
        v10._0_8_ = v67;
        v131 = v159;
        v130 = v32;
        if v67 == 0xffffffffffffffff {
          /* kuna: unstructured goto to label_105e55488 */ panic!("kuna: unstructured goto to label_105e55488");
        }
// label_105e5543c:
        a1 = v38;
        if CONCAT71(v131,v130) == 0 {
          if v67 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v67,1);
          }
          /* kuna: unstructured goto to label_105e55488 */ panic!("kuna: unstructured goto to label_105e55488");
        }
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v35,v38,CONCAT71(v131,v130),SUB168(v6._0_16_,0),v65);
        if v67 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1,v67,1);
        }
      }
      else {
        __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(v10,_USERPROFILE__format___refname__00__objectname__00__upstream__00__authorname__00__committerdate_unix__00__contents_subject_Failed_to_run_git_for_each_ref_,0xb);
        v67 = v10._0_8_;
        if v10._0_8_ != 0xffffffffffffffff {
          /* kuna: unstructured goto to label_105e5543c */ panic!("kuna: unstructured goto to label_105e5543c");
        }
// label_105e55488:
        v35 = 0xffffffffffffffff as *mut *const ();
      }
      if v51 != 0 {
// label_105e5549c:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v51,1); // crossjump-dupe
      }
// label_105e554a4:
      v69 = v65;
      v61 = v102;
      if v35 == 0xffffffffffffffff as *mut *const () {
        /* kuna: unstructured goto to label_105e55600 */ panic!("kuna: unstructured goto to label_105e55600");
      }
    }
    else {
      v103 = v74;
      v67 = v46 as [u8; 8];
      v35 = v51 as *mut *const ();
      v61 = v46;
    }
// label_105e554b0:
    v102 = v61;
    v61 = v101;
    if v101 == v34 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
    }
    v6._8_8_ = v102 as u64;
    v6._0_8_ = v35 as u64;
    *(&mut v100[v61 as i64 * 0x18] as *mut [u8; 16]) = v6._0_16_;
    *((&mut v100[v61 as i64 * 0x18] as *mut [u8; 16])[1] as *mut *mut *const ()) = v103;
    v101 = &mut v61[1];
  }
  else {
    __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,_XDG_CONFIG_HOME_config_,0xf);
    v51 = CONCAT71(v158,v25) as *mut *const ();
    if v51 != 0xffffffffffffffff {
      v46 = v31;
      if CONCAT71(v159,v32) == 0 {
        if v51 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v51,1);
        }
        /* kuna: unstructured goto to label_105e5550c */ panic!("kuna: unstructured goto to label_105e5550c");
      }
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,v31,CONCAT71(v159,v32),0x1091dedf5,3);
      v65 = v31;
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v35,v31,CONCAT71(v159,v32),_attributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,10);
      v69 = CONCAT71(v158,v25) as *mut *const ();
// label_105e553cc:
      if v69 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v69,1);
      }
      if v51 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v51,1);
      }
      /* kuna: unstructured goto to label_105e554a4 */ panic!("kuna: unstructured goto to label_105e554a4");
    }
// label_105e5550c:
    __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,0x1077665d0,4);
    if CONCAT71(v158,v25) != -1 { // branch-flip
      v10._1_7_ = v158;
      v10[0] = v25;
      v38 = v31;
      v131 = v159;
      v130 = v32;
    }
    else {
      __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(v10,_USERPROFILE__format___refname__00__objectname__00__upstream__00__authorname__00__committerdate_unix__00__contents_subject_Failed_to_run_git_for_each_ref_,0xb);
    }
    v51 = v10._0_8_;
    if v10._0_8_ != 0xffffffffffffffff {
      v46 = v38;
      if CONCAT71(v131,v130) != 0 {
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v26,v38,CONCAT71(v131,v130),__config_,7);
        v65 = v189;
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v33,v189,CONCAT71(v191,v190),0x1091dedf5,3);
        v67 = v108 as [u8; 8];
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v35,v108,CONCAT71(v110,v109),_attributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,10);
        v69 = v26;
        if v33 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v33,1);
          v69 = v26;
        }
        /* kuna: unstructured goto to label_105e553cc */ panic!("kuna: unstructured goto to label_105e553cc");
      }
      if v10._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v10._0_8_,1);
      }
    }
    v35 = 0xffffffffffffffff as *mut *const ();
  }
// label_105e55600:
  if v101 != core::ptr::null_mut__ {
    v44 = v101 as i64 * 0x18;
    v69 = &mut v100[0x10];
    v67 = 3;
    a1 = 0x18 as *mut *const ();
    loop {
      __RNvNvNtCs82bWklYMk3w_3std2fs4read5inner(&mut v36,*(&mut v69[-8] as *mut u64),*(v69 as *mut u64));
      if v36 != -1 { // branch-flip
        v61 = v89;
        if v89 == v27 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VechEE8grow_oneCsgkJz9PRBogS_12aho_corasick(&mut v27);
        }
        v7._8_8_ = v104;
        v7._0_8_ = v36;
        *(&mut v88[v61 as i64 * 0x18] as *mut [u8; 16]) = v7._0_16_;
        *((&mut v88[v61 as i64 * 0x18] as *mut [u8; 16])[1] as *mut u64) = v105;
        v89 = &mut v61[1];
      }
      else if 2 <= (v104 & 3) - 2 && v104 & 3 != 0 {
        v31 = (v104 - 1) as *mut *const ();
        v25 = 0x3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v31);
      }
      v69 = &mut v69[0x18];
      v44 -= 0x18;
      if !(v44 != 0) {
        break;
      }
    }
  }
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,a3,a4,0x107dc9d04,4);
  v65 = v31;
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v10,v31,CONCAT71(v159,v32),_attributesGit_metadata_path_has_no_parent_gitconfigXDG_CONFIG_HOME_config_,10);
  v61 = v38;
  __RNvNvNtCs82bWklYMk3w_3std2fs4read5inner(&mut v37,v38,CONCAT71(v131,v130));
  if v10._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v10._0_8_,1);
  }
  if v37 != 0xffffffffffffffff as *mut *const () { // branch-flip
    if (v90 != 0xffffffffffffffff as *mut *const () && (v90 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v90,1);
    }
    v91 = v106;
    v90 = v37;
    v92 = v107;
  }
  else if (2 <= (v106 & 3) - 2 && (v106 & 3 != 0)) {
    v38 = (v106 - 1) as *mut *const ();
    v10[0] = 3;
    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v38);
  }
  if CONCAT71(v158,v25) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,CONCAT71(v158,v25),1);
  }
  v70 = v79;
  if v87 != core::ptr::null_mut__ {
    a4 = v86;
    a3 = v87;
// label_105e557d4:
    v69 = 0x656c6966 as *mut *const ();
    v59 = 1;
    v67 = a3 as [u8; 8];
    if (0x2 as *mut *const ()) <= a3 {
      v67 = 2;
    }
    if ((a3 == 0x1 as *mut *const () || ((a4[1] as u64) <= 4)) || (v57 = *a4 as *mut i32, *v57 != 0x656c6966 || *(&mut v57[1] as *mut u8) != b':')) {
      /* kuna: unstructured goto to label_105e557c8 */ panic!("kuna: unstructured goto to label_105e557c8");
    }
    __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v25,v57 as i64 + 5,a4[1] - 5);
    v61 = v31;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v39,v48,v64,v31,CONCAT71(v159,v32));
    if 1 <= CONCAT71(v158,v25) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,CONCAT71(v158,v25),1);
    }
    a1 = v203;
    v45 = v202;
    if (v203 as i64) < 0 {
      /* kuna: unstructured goto to label_105e55e38 */ panic!("kuna: unstructured goto to label_105e55e38");
    }
    if v203 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1) as *mut ();
      if v47 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105e55e3c */ panic!("kuna: unstructured goto to label_105e55e3c");
      }
      memcpy(v47,v45,a1 as u64);
    }
    else {
      v47 = 0x1 as *mut ();
    }
    v65 = v101;
    v61 = v100;
    v44 = v101 as i64 * 0x18;
    v69 = v100;
    loop {
      if v44 == 0 {
        if v65 == v34 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
          v61 = v100;
        }
        v61 = &mut v61[v65 as i64 * 0x18];
        *(v61 as *mut *mut *const ()) = a1;
        *(&mut v61[8] as *mut *mut ()) = v47;
        *(&mut v61[0x10] as *mut *mut *const ()) = a1;
        v101 = &mut v65[1];
        /* kuna: unstructured goto to label_105e55a50 */ panic!("kuna: unstructured goto to label_105e55a50");
      }
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v33,*(&mut v69[8] as *mut u64),*(&mut v69[0x10] as *mut u64));
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v26,v47,a1);
      v54 = v189;
      v46 = v108;
      v17 = v33;
      if v108 == v189 {
        if ((v119 as u8 == v199 as u8 && v119._1_1_ == 0x2) && v199._1_1_ == 0x2 && (memcmp(v33,v26,v108 as u64) == 0)) {
          break;
        }
      }
      v130 = v109;
      if v109 != 0xff {
        v204 = CONCAT17(v111,v110);
        v205 = CONCAT17(v113,v112);
        v206 = CONCAT17(v115,v114);
        v207 = v116;
        v209 = v118;
        v208 = v117;
      }
      v132 = ((v204 as u64) >> 0x38) as u8;
      v131 = v204 as [u8; 7];
      v134 = ((v205 as u64) >> 0x38) as u8;
      v133 = v205 as [u8; 7];
      v38 = v46;
      v10._0_8_ = v17 as [u8; 8];
      v136 = ((v206 as u64) >> 0x38) as u8;
      v135 = v206 as [u8; 7];
      v137 = v207;
      v139 = v209;
      v138 = v208;
      v140._0_3_ = SUB83(v119,0);
      if v190 != 0xff {
        v30 = CONCAT17(v192,v191);
        v124 = v193;
        v125 = CONCAT17(v195,v194) as *mut *const ();
        v126 = v196;
        v128 = v198;
        v127 = v197;
      }
      v8._8_8_ = v124;
      v8._0_8_ = v30;
      v161 = (v124 >> 0x38) as u8;
      v160 = SUB168(v8._0_16_,7);
      v159 = v30 as [u8; 7];
      v69 = &mut v69[0x18];
      v158 = ((v26 as u64) >> 8) as [u8; 7];
      v25 = v26 as u8;
      v31 = v54;
      v32 = v190;
      v163 = CONCAT71(v126,((v125 as u64) >> 0x38) as u8) as *mut *const ();
      v162 = SUB87(v125,0);
      v164 = v128;
      v29 = v127;
      v165._0_3_ = CONCAT12(v200,v199);
      v44 -= 0x18;
      if !(__RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECs3D23YHuNlAj_7deltadb(v10,&mut v25) & 1 == 0) {
        break;
      }
    }
    if a1 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,a1,1);
    }
// label_105e55a50:
    v59 = 1;
    v50 = a4[3];
    if v50 == 0 {
      /* kuna: unstructured goto to label_105e55df0 */ panic!("kuna: unstructured goto to label_105e55df0");
    }
    v53 = 0;
    v43 = a4[2] as *mut i64;
    a0 = 0x2 as *mut u64;
    while *((v43 as i64 + v53) as *mut u8) != b'\n' {
      v53 += 1;
      if v50 == v53 {
        /* kuna: unstructured goto to label_105e55df0 */ panic!("kuna: unstructured goto to label_105e55df0");
      }
    }
    if v53 != 0xc { // branch-flip
      if v53 <= 9 {
        /* kuna: unstructured goto to label_105e55df0 */ panic!("kuna: unstructured goto to label_105e55df0");
      }
// label_105e55ac8:
      if (*v43 != 0x696564756c636e69 || *(&mut v43[1] as *mut i16) != 0x2e66 || (*((v43 as i64 + (v53 - 5)) as *mut i32) != 0x7461702e || *((v43 as i64 + (v53 - 1)) as *mut u8) != b'h')) {
        /* kuna: unstructured goto to label_105e55df0 */ panic!("kuna: unstructured goto to label_105e55df0");
      }
    }
    else if *(&mut v43[1] as *mut i32) != 0x68746170 || *v43 != 0x2e6564756c636e69 {
      /* kuna: unstructured goto to label_105e55ac8 */ panic!("kuna: unstructured goto to label_105e55ac8");
    }
    __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v25,v43 as i64 + v53 + 1,!v53 + v50);
    v65 = v31;
    v69 = CONCAT71(v158,v25) as *mut *const ();
    a2 = CONCAT71(v159,v32) as *mut *const ();
    v61 = v74;
    if v69 != 0xffffffffffffffff as *mut *const () { // branch-flip
// label_105e55bd4:
      if (0x2 as *mut *const ()) <= a2 {
        v46 = &mut a2[-2];
        v74 = v61;
        if *(v65 as *mut i16) == 0x2f7e {
          __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,0x1077665d0,4);
          if CONCAT71(v158,v25) != -1 { // branch-flip
            v10._1_7_ = v158;
            v10[0] = v25;
            v38 = v31;
            v131 = v159;
            v130 = v32;
          }
          else {
            __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(v10,_USERPROFILE__format___refname__00__objectname__00__upstream__00__authorname__00__committerdate_unix__00__contents_subject_Failed_to_run_git_for_each_ref_,0xb);
          }
          v51 = v10._0_8_;
          a1 = v46;
          if v10._0_8_ == 0xffffffffffffffff {
            /* kuna: unstructured goto to label_105e55d8c */ panic!("kuna: unstructured goto to label_105e55d8c");
          }
          v61 = v38;
          if CONCAT71(v131,v130) == 0 {
            if v10._0_8_ == 0 {
              /* kuna: unstructured goto to label_105e55d8c */ panic!("kuna: unstructured goto to label_105e55d8c");
            }
            /* kuna: unstructured goto to label_105e55d84 */ panic!("kuna: unstructured goto to label_105e55d84");
          }
          __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,v38,CONCAT71(v131,v130),&mut v65[2],v46);
          if v51 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v51,1);
          }
          v61 = v31;
          v1 = v101;
          v54 = v100;
          v51 = CONCAT71(v158,v25) as i64;
          v46 = CONCAT71(v159,v32) as *mut *const ();
          v44 = v101 as i64 * 0x18;
          v55 = v100;
          /* kuna: unstructured goto to label_105e55d3c */ panic!("kuna: unstructured goto to label_105e55d3c");
        }
      }
    }
    else {
      if v159 < 0 {
        /* kuna: unstructured goto to label_105e5663c */ panic!("kuna: unstructured goto to label_105e5663c");
      }
      if a2 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v74 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut *const ();
        if v74 != core::ptr::null_mut__ {
          memcpy(v74,v65,a2 as u64);
          v61 = v74;
          v65 = v74;
          v69 = a2;
          /* kuna: unstructured goto to label_105e55bd4 */ panic!("kuna: unstructured goto to label_105e55bd4");
        }
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,a2);
      }
      v69 = core::ptr::null_mut__;
      v65 = 0x1 as *mut *const ();
      v74 = 0x1 as *mut *const ();
    }
    if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11is_absolute(v65,a2) & 1 == 0 {
      v6._0_16_ = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v45,a1);
      if SUB168(v6._0_16_,0) == 0 {
        /* kuna: unstructured goto to label_105e55d8c */ panic!("kuna: unstructured goto to label_105e55d8c");
      }
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,SUB168(v6._0_16_,0),SUB168(v6._0_16_,8),v65,a2);
      if v69 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v69,1);
      }
      v69 = CONCAT71(v158,v25) as *mut *const ();
      a2 = CONCAT71(v159,v32) as *mut *const ();
      v65 = v31;
    }
    v46 = v101;
    v61 = v100;
    a1 = (v101 as i64 * 0x18) as *mut *const ();
    v54 = v100;
    /* kuna: unstructured goto to label_105e55c4c */ panic!("kuna: unstructured goto to label_105e55c4c");
  }
// label_105e55e0c:
  if v80 != 0xffffffffffffffff as *mut *const () { // branch-flip
    if (v77 as i64) <= -1 {
      v59 = 0;
// label_105e55e2c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,v77);
// label_105e55e38:
      v59 = 0;
// label_105e55e3c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,a1);
      /* kuna: unstructured goto to label_105e55e48 */ panic!("kuna: unstructured goto to label_105e55e48");
    }
    if v77 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = 1;
      v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v77,1) as *mut *const ();
      if v48 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105e55e2c */ panic!("kuna: unstructured goto to label_105e55e2c");
      }
      memcpy(v48,v75,v77 as u64);
      v64 = v77;
    }
    else {
      v64 = core::ptr::null_mut__;
      v48 = 0x1 as *mut *const ();
    }
  }
  else {
// label_105e55e48:
    __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,_GIT_CONFIG_SYSTEM_,0x11);
    v64 = CONCAT71(v158,v25) as *mut *const ();
    if v64 == 0xffffffffffffffff as *mut *const () {
      /* kuna: unstructured goto to label_105e55f04 */ panic!("kuna: unstructured goto to label_105e55f04");
    }
    v77 = CONCAT71(v159,v32) as *mut *const ();
    v48 = v31;
    if v77 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105e55ef0 */ panic!("kuna: unstructured goto to label_105e55ef0");
    }
  }
  v69 = v101;
  v67 = v100 as [u8; 8];
  v44 = v101 as i64 * 0x18;
  v61 = v100;
  loop {
    if v44 == 0 {
      /* kuna: unstructured goto to label_105e56154 */ panic!("kuna: unstructured goto to label_105e56154");
    }
    v65 = &mut v61[0x18];
    v59 = *(&mut v61[8] as *mut u64);
    v3 = *(&mut v61[0x10] as *mut u64);
    v44 -= 0x18;
    v61 = v65;
    if !(__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v59,v3,v48,v77) & 1 == 0) {
      break;
    }
  }
// label_105e55ef0:
  if v64 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v64,1);
  }
// label_105e55f04:
  while v70 != core::ptr::null_mut__ {
    v48 = &mut v52[v70 as i64 * 0x18];
    v77 = v10 as *mut *const ();
    v61 = v52;
    while  {
      v64 = *(&mut v61[0x10] as *mut *mut *const ());
      0 <= (v64 as i64)
    } {
      if v64 != core::ptr::null_mut__ { // branch-flip
        v67 = *(&mut v61[8] as *mut [u8; 8]);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v69 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v64,1) as *mut *const ();
        v59 = 1;
        if v69 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105e5614c */ panic!("kuna: unstructured goto to label_105e5614c");
        }
        memcpy(v69,v67 as *mut (),v64 as u64);
      }
      else {
        v69 = 0x1 as *mut *const ();
      }
      v54 = v101;
      v46 = v100;
      v61 = &mut v61[0x18];
      v44 = v101 as i64 * 0x18;
      v65 = v100;
      loop {
        if v44 == 0 {
          if v54 == v34 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
            v46 = v100;
          }
          v46 = &mut v46[v54 as i64 * 0x18];
          *(v46 as *mut *mut *const ()) = v64;
          *(&mut v46[8] as *mut *mut *const ()) = v69;
          *(&mut v46[0x10] as *mut *mut *const ()) = v64;
          v101 = &mut v54[1];
          /* kuna: unstructured goto to label_105e56140 */ panic!("kuna: unstructured goto to label_105e56140");
        }
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v33,*(&mut v65[8] as *mut u64),*(&mut v65[0x10] as *mut u64));
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v26,v69,v64);
        v1 = v189;
        v67 = v108 as [u8; 8];
        v45 = v33;
        if v108 == v189 {
          if ((v119 as u8 == v199 as u8 && v119._1_1_ == 0x2) && v199._1_1_ == 0x2 && (memcmp(v33,v26,v108 as u64) == 0)) {
            break;
          }
        }
        v130 = v109;
        if v109 != 0xff {
          v204 = CONCAT17(v111,v110);
          v205 = CONCAT17(v113,v112);
          v206 = CONCAT17(v115,v114);
          v207 = v116;
          v209 = v118;
          v208 = v117;
        }
        v132 = ((v204 as u64) >> 0x38) as u8;
        v131 = v204 as [u8; 7];
        v134 = ((v205 as u64) >> 0x38) as u8;
        v133 = v205 as [u8; 7];
        v38 = v67 as *mut *const ();
        v10._0_8_ = v45 as [u8; 8];
        v136 = ((v206 as u64) >> 0x38) as u8;
        v135 = v206 as [u8; 7];
        v137 = v207;
        v139 = v209;
        v138 = v208;
        v140._0_3_ = SUB83(v119,0);
        if v190 != 0xff {
          v30 = CONCAT17(v192,v191);
          v124 = v193;
          v125 = CONCAT17(v195,v194) as *mut *const ();
          v126 = v196;
          v128 = v198;
          v127 = v197;
        }
        v9._8_8_ = v124;
        v9._0_8_ = v30;
        v161 = (v124 >> 0x38) as u8;
        v160 = SUB168(v9._0_16_,7);
        v159 = v30 as [u8; 7];
        v65 = &mut v65[0x18];
        v158 = ((v26 as u64) >> 8) as [u8; 7];
        v25 = v26 as u8;
        v31 = v1;
        v32 = v190;
        v163 = CONCAT71(v126,((v125 as u64) >> 0x38) as u8) as *mut *const ();
        v162 = SUB87(v125,0);
        v164 = v128;
        v29 = v127;
        v165._0_3_ = CONCAT12(v200,v199);
        v44 -= 0x18;
        if !(__RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECs3D23YHuNlAj_7deltadb(v10,&mut v25) & 1 == 0) {
          break;
        }
      }
      if v64 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v64,1);
      }
// label_105e56140:
      if v61 == v48 {
        /* kuna: unstructured goto to label_105e564bc */ panic!("kuna: unstructured goto to label_105e564bc");
      }
    }
    v59 = 0;
// label_105e5614c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,v64);
    v70 = &mut v25;
// label_105e56154:
    if v69 == v34 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
      v67 = v100 as [u8; 8];
    }
    v61 = (v67 as i64 + v69 as i64 * 0x18) as *mut *const ();
    *(v61 as *mut *mut *const ()) = v64;
    *(&mut v61[8] as *mut *mut *const ()) = v48;
    *(&mut v61[0x10] as *mut *mut *const ()) = v77;
    v101 = &mut v69[1];
  }
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,_GIT_CONFIG_GLOBALMERGE_HEADMERGE_MSGyou_have_not_agreed_to_the_xcode_license_agreementsyou_have_not_agreed_to_the_xcode_and_apple_sdks_licenseagreeing_to_the_xcode_ios_license_requires_admin_privilegesSELECT_end_timestamp__batch_count__byte_count__replication_archive_pack_sequence_n_____________FROM_history_run_segments_n_____________WHERE_history_key___AND_actor___AND_run___AND_offset_0missing_payload_groupbatch_countbyte_countSELECT_offset__length_deltas__AS_size_FROM_history_run_segments_n_________________WHERE_history_key___AND_actor___AND_run___AND_deltas_IS_NOT_NULL_ORDER_BY_offsetpayload_group_timestamp_mismatchpayload_group_byte_count_mismatchpayload_group_batch_count_mismatchnoncontiguous_group_bytesmore_than_65k_node_typesmore_than_4B_referencesnode_blob_larger_than_4_GiB_,0x11);
  v64 = v101;
  v51 = CONCAT71(v158,v25) as i64;
  if v51 != 0xffffffffffffffff { // branch-flip
    v69 = v31;
    v48 = v100;
    v44 = CONCAT71(v159,v32);
    if v44 == 0 {
      if v51 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v51,1);
      }
      /* kuna: unstructured goto to label_105e56200 */ panic!("kuna: unstructured goto to label_105e56200");
    }
    v68 = v101 as i64 * 0x18;
    v61 = v100;
    loop {
      if v68 == 0 {
        if v64 == v34 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
          v48 = v100;
        }
        v48 = &mut v48[v64 as i64 * 0x18];
        *(v48 as *mut [u8; 8]) = v51;
        *(&mut v48[8] as *mut *mut *const ()) = v69;
        *(&mut v48[0x10] as *mut i64) = v44;
        v101 = &mut v64[1];
        /* kuna: unstructured goto to label_105e564bc */ panic!("kuna: unstructured goto to label_105e564bc");
      }
      v65 = &mut v61[0x18];
      v59 = *(&mut v61[8] as *mut u64);
      v3 = *(&mut v61[0x10] as *mut u64);
      v68 -= 0x18;
      v61 = v65;
      if !(__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v59,v3,v69,v44) & 1 == 0) {
        break;
      }
    }
  }
  else {
// label_105e56200:
    __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,0x1077665d0,4);
    if CONCAT71(v158,v25) != -1 { // branch-flip
      v10._1_7_ = v158;
      v10[0] = v25;
      v38 = v31;
      v131 = v159;
      v130 = v32;
    }
    else {
      __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(v10,_USERPROFILE__format___refname__00__objectname__00__upstream__00__authorname__00__committerdate_unix__00__contents_subject_Failed_to_run_git_for_each_ref_,0xb);
    }
    v51 = v10._0_8_;
    if v10._0_8_ == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_105e564bc */ panic!("kuna: unstructured goto to label_105e564bc");
    }
    v69 = v38;
    v44 = CONCAT71(v131,v130);
    if v44 == 0 {
      /* kuna: unstructured goto to label_105e564a8 */ panic!("kuna: unstructured goto to label_105e564a8");
    }
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,v38,v44,__gitconfigXDG_CONFIG_HOME_config_,10);
    v61 = v31;
    v48 = v101;
    v64 = v100;
    v59 = CONCAT71(v159,v32);
    v68 = v101 as i64 * 0x18;
    v65 = v100;
    loop {
      if v68 == 0 {
        if v48 == v34 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
          v64 = v100;
        }
        v11._1_7_ = v158;
        v11[0] = v25;
        v11._8_8_ = v31 as u64;
        *(&mut v64[v48 as i64 * 0x18] as *mut [u8; 16]) = v11._0_16_;
        *((&mut v64[v48 as i64 * 0x18] as *mut [u8; 16])[1] as *mut u64) = CONCAT71(v159,v32);
        v101 = &mut v48[1];
        /* kuna: unstructured goto to label_105e5633c */ panic!("kuna: unstructured goto to label_105e5633c");
      }
      v46 = &mut v65[0x18];
      v3 = *(&mut v65[8] as *mut u64);
      v4 = *(&mut v65[0x10] as *mut u64);
      v68 -= 0x18;
      v65 = v46;
      if !(__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v3,v4,v61,v59) & 1 == 0) {
        break;
      }
    }
    if CONCAT71(v158,v25) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,CONCAT71(v158,v25),1);
    }
// label_105e5633c:
    __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v25,_XDG_CONFIG_HOME_config_,0xf);
    v64 = CONCAT71(v158,v25) as *mut *const ();
    if v64 != 0xffffffffffffffff as *mut *const () { // branch-flip
      if CONCAT71(v159,v32) == 0 {
        if v64 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v64,1);
        }
        /* kuna: unstructured goto to label_105e56390 */ panic!("kuna: unstructured goto to label_105e56390");
      }
      v191 = v159;
      v190 = v32;
      v189 = v31;
      v26 = v64;
    }
    else {
// label_105e56390:
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v26,v69,v44,__config_,7);
    }
    v46 = v189;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,v189,CONCAT71(v191,v190),0x1091dedf5,3);
    v65 = v31;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v10,v31,CONCAT71(v159,v32),0x1091dee60,6);
    v48 = v101;
    v64 = v100;
    v61 = v38;
    v59 = CONCAT71(v131,v130);
    v44 = v101 as i64 * 0x18;
    v54 = v100;
    loop {
      if v44 == 0 {
        if v48 == v34 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v34);
          v64 = v100;
        }
        *(&mut v64[v48 as i64 * 0x18] as *mut [u8; 16]) = v10._0_16_;
        *((&mut v64[v48 as i64 * 0x18] as *mut [u8; 16])[1] as *mut u64) = CONCAT71(v131,v130);
        v101 = &mut v48[1];
        /* kuna: unstructured goto to label_105e56478 */ panic!("kuna: unstructured goto to label_105e56478");
      }
      v1 = &mut v54[0x18];
      v3 = *(&mut v54[8] as *mut u64);
      v4 = *(&mut v54[0x10] as *mut u64);
      v44 -= 0x18;
      v54 = v1;
      if !(__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v3,v4,v61,v59) & 1 == 0) {
        break;
      }
    }
    if v10._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v10._0_8_,1);
    }
// label_105e56478:
    if CONCAT71(v158,v25) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,CONCAT71(v158,v25),1);
    }
    if v26 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v26,1);
    }
  }
// label_105e564a8:
  if v51 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v51,1);
  }
// label_105e564bc:
  v168 = ((v95 as u64) >> 0x10) as [u8; 6];
  v167 = ((v95 as u64) >> 8) as u8;
  v166 = v95 as u8;
  v169 = v96;
  v170 = v97;
  v171 = v98;
  v158 = ((v27 as u64) >> 8) as [u8; 7];
  v25 = v27 as u8;
  v31 = v88;
  v159 = ((v89 as u64) >> 8) as [u8; 7];
  v32 = v89 as u8;
  v160 = v90;
  v162 = (v91 >> 8) as [u8; 7];
  v161 = v91 as u8;
  v163 = v92;
  v164 = ((v93 as u64) >> 8) as [u8; 7];
  v29 = v93 as u8;
  v165 = v94;
  v177 = v34;
  v178 = v100;
  v176 = ((v99 as u64) >> 0x20) as u32;
  v175 = ((v99 as u64) >> 0x18) as u8;
  v174 = ((v99 as u64) >> 0x10) as u8;
  v173 = ((v99 as u64) >> 8) as u8;
  v172 = v99 as u8;
  v179 = v101;
  v62[4] = v91;
  v62[5] = v92 as u64;
  v62[6] = v93;
  v62[7] = v94;
  *v62 = v27 as u64;
  v62[1] = v88 as u64;
  v62[2] = v89 as u64;
  v62[3] = v90 as u64;
  v12._8_8_ = v96;
  v12._0_8_ = v95;
  v13._8_8_ = v98;
  v13._0_8_ = v97;
  v14._8_8_ = v34 as u64;
  v14._0_8_ = v99;
  v15._8_8_ = v101 as u64;
  v15._0_8_ = v100 as u64;
  *(&mut v62[0xc] as *mut [u8; 16]) = v14._0_16_;
  *(&mut v62[0xe] as *mut [u8; 16]) = v15._0_16_;
  *(&mut v62[8] as *mut [u8; 16]) = v12._0_16_;
  *(&mut v62[10] as *mut [u8; 16]) = v13._0_16_;
  if &mut v60[-1] <= (0xfffffffffffffffd as *mut *const ()) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v60,1);
  }
  if ((v81 - 1) as u64) <= 0xfffffffffffffffd {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v81,1);
  }
  if &mut v80[-1] <= (0xfffffffffffffffd as *mut *const ()) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v80,1);
  }
  if v79 != core::ptr::null_mut__ {
    v64 = &mut v52[8];
    loop {
      if *(&mut v64[-8] as *mut i64) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v64 as *mut u64),*(&mut v64[-8] as *mut i64),1);
      }
      v64 = &mut v64[0x18];
      v79 = &mut v79[-1];
      if !(v79 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v73 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v73 as i64 * 0x18,8);
  }
  if v28 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v28 << 4,8);
  }
  if v49 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v49,1);
  }
  if v83._8_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84._0_8_,v83._8_8_,1);
    return;
  }
  return;
}