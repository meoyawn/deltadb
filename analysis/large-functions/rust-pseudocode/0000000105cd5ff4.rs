// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105cd5ff4
// Symbol: __RNvNtCs3D23YHuNlAj_7deltadb8worktree20collect_disk_changes
// Demangled: deltadb::worktree::collect_disk_changes

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb8worktree20collect_disk_changes(mut a0: *mut i64, mut a1: u64, mut a2: *mut (), mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut (), mut a6: *mut u64, mut a7: u64, mut a8: u64, mut a9: u64, mut a10: *mut *mut *mut *mut *mut *mut i64)
{
  let mut v1: *mut *mut *mut *mut *mut i64; // x20
  let mut v2: u64; // d8 | ram 0x1091d7800 | x23
  let mut v3: *mut *mut *mut *mut *mut i64; // x22
  let mut v4: i64; // x2
  let mut v5: u8; // stack - 0x148 | stack - 0xd8 | w8
  let mut v6: *mut u8; // stack - 0x368 | x19 | x21 | x25 | x8
  let mut v7: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x1099371d0 | ram 0x1099371d8 | stack - 0x1e0 | stack - 0x458 | stack - 0x460 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x210 | stack - 0x388
  let mut v9: [u8; 16]; // q0 | ram 0x1073976d0 | stack - 0x150 | stack - 0x178 | stack - 0x180 | stack - 0x4a0 | stack - 0xc8 | stack - 0xe0
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x140 | stack - 0x178 | stack - 0x180 | stack - 0xd0 | x1:x0
  let mut v11: [u8; 16]; // q1 | stack - 0x168 | stack - 0x170
  let mut v12: [u8; 8]; // q0 | stack - 0x1a0 | stack - 0xe0 | stack - 0xf8 | x8
  let mut v13: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x1099371c0 | ram 0x1099371c8 | stack - 0x120 | stack - 0x147 | stack - 0x148 | stack - 0x448 | stack - 0x450 | stack - 0xd7 | stack - 0xd8 | stack - 0xe0 | x19 | x1:x0 | x21 | x22 | x9
  let mut v14: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x1099371d0 | ram 0x1099371d8 | stack - 0x110 | stack - 0x137 | stack - 0x138 | stack - 0x458 | stack - 0x460 | stack - 0xc7 | stack - 0xc8 | stack - 0xcf | stack - 0xd0 | x20
  let mut v15: *mut u8; // d0 | ram 0x106fe70f0 | stack - 0x490
  let mut v16: u64; // d0 | d1 | ram 0x1099371d0 | stack - 0x460
  let mut v17: u64; // q0 | q1 | ram 0x1099371d8 | stack - 0x458
  let mut v18: [u8; 8]; // stack - 0x3a0 | x25
  let mut v19: *mut u8; // stack - 0x368 | x19 | x21
  let mut v20: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x340 | stack - 0x420 | x25 | x8
  let mut v21: *mut (); // stack - 0x1c8 | x19 | x8
  let mut v22: u8; // stack - 0x148 | stack - 0xd8
  let mut v23: [u8; 7]; // stack - 0x147 | stack - 0xd7
  let mut v24: u8; // stack - 0x140 | stack - 0xd0
  let mut v25: [u8; 7]; // stack - 0x13f | stack - 0xcf
  let mut v26: u8; // stack - 0x138 | stack - 0xc8
  let mut v27: [u8; 7]; // stack - 0x137 | stack - 0xc7
  let mut v28: [u8; 8]; // d0 | q0 | stack - 0x3a0 | x25 | x26
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x1099371c0 | stack - 0x150 | stack - 0x450 | stack - 0xe0 | x8 | x9
  let mut v30: *mut i64; // d0 | d1 | stack - 0x410 | x10 | x9
  let mut v31: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x1099371c0 | stack - 0x150 | stack - 0x450 | stack - 0xe0 | x1 | x12 | x13 | x21 | x22 | x8 | x9
  let mut v32: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x1099371c0 | stack - 0x1f0 | stack - 0x450 | stack - 0xc8 | stack - 0xe0 | x8 | x9
  let mut v33: [u8; 17]; // stack - 0x81
  let mut v34: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x1099371c0 | stack - 0x3f0 | stack - 0x450 | stack - 0xe0
  let mut v35: u64; // d0 | stack - 0x3d0
  let mut v36: *mut i64; // d0 | stack - 0x290 | stack - 0x300 | x21 | x23 | x24
  let mut v37: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x270 | stack - 0x2e0 | x9
  let mut v38: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x250 | stack - 0x2c0 | x9
  let mut v39: i64; // stack - 0xf8 | x26 | x8
  let mut v40: i64; // stack - 0x1b8 | x20 | x8
  let mut v41: *mut i64; // stack - 0x198 | x8
  let mut v42: u64; // stack - 0x1d0 | x22 | x8
  let mut v43: i64; // d0 | stack - 0x230 | x8
  let mut v44: u64; // q0 | stack - 0x130 | stack - 0xc0 | x14 | x8
  let mut v45: u32; // w0 | w23
  let mut v46: i32; // w0
  let mut v47: i32; // w0
  let mut v48: i64; // d0 | tmp_ldxn | x0 | x8
  let mut v49: *mut u64; // stack - 0x1b0 | stack - 0x350 | stack - 0x470 | x0 | x10 | x19 | x20 | x21 | x25 | x8
  let mut v50: u64; // stack - 0x1c0 | x0 | x20 | x8
  let mut v51: *mut u64; // stack - 0x1b0 | stack - 0x350 | stack - 0x470 | x0 | x10 | x19 | x20 | x21 | x22 | x25 | x8
  let mut v52: u64; // q0 | ram 0x106fe70f8 | stack + 0x0 | stack - 0x118 | stack - 0x370 | stack - 0x3a0 | stack - 0x488 | x0 | x19 | x2 | x28
  let mut v53: *mut u8; // stack - 0x390 | stack - 0x398 | stack - 0x3a0 | x0 | x2 | x20 | x23 | x3
  let mut v54: u64; // x1 | x2 | x28
  let mut v55: *mut u8; // stack - 0x398 | x19 | x2
  let mut v56: u64; // stack - 0x470 | x1 | x3 | x8
  let mut v57: u64; // stack - 0x478 | x8
  let mut v58: u64; // stack - 0x430 | stack - 0x4e0 | x8
  let mut v59: *mut i64; // x10 | x21 | x22 | x23 | x27 | x8
  let mut v60: i64; // stack - 0x338 | stack - 0x428 | stack - 0x4a8 | stack - 0xa0 | x10 | x26
  let mut v61: i64; // x11
  let mut v62: i64; // x11
  let mut v63: i64; // x11
  let mut v64: i64; // x11
  let mut v65: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v66: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v67: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x348 | stack - 0x468 | stack - 0xd8 | x11 | x22 | x25
  let mut v68: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v69: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v70: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v71: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v72: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v73: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v74: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v75: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v76: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v77: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v78: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v79: *mut *mut *mut *mut *mut *mut *mut i64; // x11
  let mut v80: u64; // stack - 0x1d0 | x12 | x20 | x21 | x22 | x24 | x25 | x8
  let mut v81: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v82: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v83: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xd0 | x12 | x22
  let mut v84: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v85: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v86: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v87: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v88: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v89: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v90: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v91: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v92: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v93: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v94: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v95: *mut *mut *mut *mut *mut *mut *mut i64; // x12
  let mut v96: *mut i64; // x13
  let mut v97: *mut i64; // x13
  let mut v98: *mut i64; // x13
  let mut v99: *mut i64; // x13
  let mut v100: i64; // d0 | q0 | q1 | ram 0x1099371c8 | stack - 0x108 | stack - 0x220 | stack - 0x448 | stack - 0xf8 | x1 | x19 | x20 | x21 | x26
  let mut v101: *mut u8; // stack - 0x368 | x19 | x21 | x25 | x8
  let mut v102: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x1099371c0 | stack - 0x450 | stack - 0xe0 | x21 | x22
  let mut v103: *mut i64; // d0 | stack - 0x290 | stack - 0x300 | stack - 0xc8 | x10 | x21 | x22 | x23 | x24 | x27 | x9
  let mut v104: *mut u64; // x20 | x22
  let mut v105: *mut *mut *mut *mut *mut i64; // stack - 0x4d8 | x23
  let mut v106: *mut i64; // d0 | d1 | stack - 0x290 | stack - 0x300 | stack - 0x410 | stack - 0xd0 | x1 | x10 | x13 | x21 | x22 | x23 | x24 | x27 | x8 | x9
  let mut v107: i64; // d0 | q1 | stack - 0x278 | stack - 0x2e8 | stack - 0xd8 | tmp_ldxn | x1 | x11 | x20 | x22 | x25 | x27 | x8
  let mut v108: [u8; 8]; // stack - 0x3a0 | x26
  let mut v109: *mut [u8; 16]; // x28 | x8
  let mut v110: *mut u64; // x28
  let mut v111: i64; // d0 | q0 | stack - 0x1a8 | stack - 0x1b8 | stack - 0x360 | stack - 0x3f8 | tmp_ldxn | x10 | x19 | x20 | x8
  let mut v112: i64; // d0 | stack - 0x358 | stack - 0x438 | stack - 0x468 | stack - 0xf0 | tmp_ldxn | x21 | x8 | x9
  let mut v113: i64; // d0 | stack - 0x330 | stack - 0x3a0 | stack - 0x430 | x0 | x19 | x27 | x8
  let mut v114: *mut *mut *mut *mut *mut *mut i64; // d0 | stack + 0x8 | stack - 0x440 | x17 | x8 | x9
  let mut v115: i64; // stack - 0x338 | stack - 0x428 | stack - 0xa0 | x10 | x26
  let mut v116: u64; // q0 | q1 | stack - 0x408
  let mut v117: u64; // d0 | d1 | stack - 0x400
  let mut v118: i64; // q0 | q1 | stack - 0x3f8 | x8
  let mut v119: i64; // q0 | q1 | ram 0x1099371c8 | stack - 0x3e8 | stack - 0x448
  let mut v120: u64; // d0 | d1 | ram 0x1099371d0 | stack - 0x3e0 | stack - 0x460
  let mut v121: u64; // q0 | q1 | ram 0x1099371d8 | stack - 0x3d8 | stack - 0x458
  let mut v122: u64; // q0 | stack - 0x3c8
  let mut v123: u64; // d1 | stack - 0x3c0
  let mut v124: u64; // q1 | stack - 0x3b8
  let mut v125: u64; // stack - 0x3b0 | x8
  let mut v126: i64; // q0 | stack - 0x398 | x2 | x23
  let mut v127: *mut u8; // d0 | ram 0x106fe70f0 | stack - 0x390 | stack - 0x490 | x2 | x23 | x3 | x8
  let mut v128: u64; // q0 | ram 0x106fe70f8 | stack - 0x388 | stack - 0x488
  let mut v129: *mut u8; // stack - 0x380 | x8
  let mut v130: [u8; 16]; // q0 | ram 0x1073976d0 | stack - 0x378 | stack - 0x4a0 | x28 | x9
  let mut v131: *mut u8; // stack - 0x368 | x19 | x21
  let mut v132: i64; // stack - 0x360 | x20
  let mut v133: i64; // d8 | ram 0x1091d7800 | stack - 0x358 | stack - 0x438 | x8 | x9
  let mut v134: *mut u64; // stack - 0x350 | stack - 0x470 | x10 | x20 | x21
  let mut v135: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x348 | stack - 0x468 | x11 | x25 | x8
  let mut v136: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x340 | stack - 0x420 | x25 | x8
  let mut v137: i64; // stack - 0x338 | stack - 0x428 | stack - 0xa0 | x10 | x26
  let mut v138: i64; // stack - 0x330 | stack - 0x430 | x27 | x8
  let mut v139: u64; // stack - 0x328 | stack - 0x420 | x0 | x8
  let mut v140: *mut (); // stack - 0x320 | stack - 0x428 | x1 | x2 | x8
  let mut v141: *mut i64; // stack - 0x318 | stack - 0x4d0 | x2 | x24 | x9
  let mut v142: *mut i64; // stack - 0x310 | stack - 0x4c8 | x22 | x3 | x8
  let mut v143: *mut (); // stack - 0x140 | stack - 0x308 | stack - 0x418 | stack - 0x90 | x20 | x27 | x4
  let mut v144: *mut i64; // d0 | stack - 0x290 | stack - 0x300 | stack - 0x410 | x21 | x23 | x24
  let mut v145: u64; // q0 | stack - 0x2f8 | stack - 0x408
  let mut v146: u64; // d1 | stack - 0x2f0 | stack - 0x400
  let mut v147: i64; // q1 | stack - 0x278 | stack - 0x2e8 | stack - 0x3f8 | x22
  let mut v148: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2e0 | stack - 0x3f0
  let mut v149: i64; // q0 | stack - 0x2d8 | stack - 0x3e8
  let mut v150: u64; // d1 | stack - 0x2d0 | stack - 0x3e0
  let mut v151: u64; // q1 | stack - 0x2c8 | stack - 0x3d8
  let mut v152: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | d1 | ram 0x1099371c0 | stack - 0x2c0 | stack - 0x450 | stack - 0xe0
  let mut v153: i64; // q0 | q1 | ram 0x1099371c8 | stack - 0x2b8 | stack - 0x448
  let mut v154: u64; // d0 | d1 | ram 0x1099371d0 | stack - 0x2b0 | stack - 0x460
  let mut v155: u64; // q0 | q1 | ram 0x1099371d8 | stack - 0x2a8 | stack - 0x458
  let mut v156: *mut *mut *mut *mut *mut *mut i64; // stack + 0x8 | stack - 0x2a0 | stack - 0x440 | x17 | x8 | x9
  let mut v157: *mut u64; // stack - 0x298 | stack - 0x4c0 | x21 | x26 | x5 | x8
  let mut v158: u64; // q0 | stack - 0x288 | stack - 0x2f8
  let mut v159: u64; // d1 | stack - 0x280 | stack - 0x2f0
  let mut v160: i64; // q1 | stack - 0x278 | stack - 0x2e8 | x22
  let mut v161: i64; // q0 | stack - 0x268 | stack - 0x2d8 | x9
  let mut v162: u64; // d1 | stack - 0x260 | stack - 0x2d0
  let mut v163: u64; // q1 | stack - 0x258 | stack - 0x2c8
  let mut v164: i64; // q0 | stack - 0x248 | stack - 0x2b8 | x9
  let mut v165: u64; // d1 | stack - 0x240 | stack - 0x2b0
  let mut v166: u64; // q1 | stack - 0x238 | stack - 0x2a8
  let mut v167: i64; // q0 | stack - 0x228 | x8
  let mut v168: i64; // stack - 0x220 | x21 | x8
  let mut v169: i64; // stack - 0x200 | stack - 0x378 | x8 | x9
  let mut v170: i64; // q0 | q1 | ram 0x1099371c8 | stack - 0x1e8 | stack - 0x448 | x10
  let mut v171: *mut (); // stack - 0x1c8 | x19 | x8
  let mut v172: u64; // stack - 0x1c0 | x20 | x8
  let mut v173: *mut u64; // stack - 0x1b0 | x19 | x25 | x8
  let mut v174: i64; // stack - 0x1a8 | x20 | x8
  let mut v175: i64; // stack - 0x190 | stack - 0xd0 | stack - 0xe8 | x8 | x9
  let mut v176: i64; // d0 | stack - 0x180
  let mut v177: i64; // q0 | stack - 0x178
  let mut v178: i64; // d1 | stack - 0x170
  let mut v179: i64; // q1 | stack - 0x168
  let mut v180: i64; // stack - 0x160 | x8 | x9
  let mut v181: u8; // stack - 0x148 | stack - 0xd8 | w8
  let mut v182: [u8; 7]; // stack - 0x147 | stack - 0xd7
  let mut v183: u8; // stack - 0x140 | stack - 0xd0
  let mut v184: [u8; 7]; // stack - 0x13f | stack - 0xcf
  let mut v185: u8; // stack - 0x138 | stack - 0xc8
  let mut v186: [u8; 7]; // stack - 0x137 | stack - 0xc7
  let mut v187: u64; // q0 | stack - 0x130 | stack - 0xc0 | x8
  let mut v188: i64; // stack - 0x198 | stack - 0xf0 | x21 | x8
  let mut v189: i64; // stack - 0x190 | stack - 0xe8 | x8 | x9
  let mut v190: u8; // stack - 0x148 | stack - 0xd8 | w8
  let mut v191: [u8; 7]; // stack - 0x147 | stack - 0xd7
  let mut v192: u8; // stack - 0x140 | stack - 0xd0
  let mut v193: [u8; 7]; // stack - 0x13f | stack - 0xcf
  let mut v194: u8; // stack - 0x138 | stack - 0xc8
  let mut v195: [u8; 7]; // stack - 0x137 | stack - 0xc7
  let mut v196: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xb8 | x15
  let mut v197: i64; // stack - 0xb0 | x10
  let mut v198: u64; // stack - 0x1d8 | stack - 0xa8 | x8
  let mut v199: *mut *mut *mut *mut *mut *mut i64; // stack + 0x8 | stack - 0x440 | stack - 0xa0 | x17 | x8 | x9
  let mut v200: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x148 | stack - 0x98 | x11 | x16
  let mut v201: *mut (); // stack - 0x140 | stack - 0x308 | stack - 0x418 | stack - 0x90 | x20 | x27 | x4
  
  v114 = a10;
  v17 = dat_1099371d8;
  v16 = dat_1099371d0;
  v100 = dat_1099371c8;
  v102 = dat_1099371c0;
  v2 = dat_1091d7800;
  v9._0_16_ = dat_1073976d0;
  v52 = dat_106fe70f8;
  v15 = dat_106fe70f0;
  v105 = *a10;
  if v105 == 0x1 as *mut *mut *mut *mut *mut i64 && a10[3] == core::ptr::null_mut__ {
    *a0 = 0;
    a0[1] = 8;
    a0[2] = 0;
    a0[3] = 0;
    a0[4] = 8;
    a0[5] = 0;
    a0[6] = 0;
    a0[7] = 8;
    a0[8] = 0;
    return;
  }
  v30 = *((a5 as i64 + 0x140) as *mut *mut i64);
  v116 = *((a5 as i64 + 0x148) as *mut u64);
  v117 = *((a5 as i64 + 0x150) as *mut u64);
  v118 = *((a5 as i64 + 0x158) as *mut i64);
  *((a5 as i64 + 0x140) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = dat_1099371c0;
  *((a5 as i64 + 0x148) as *mut i64) = v100;
  *((a5 as i64 + 0x150) as *mut u64) = v16;
  *((a5 as i64 + 0x158) as *mut u64) = v17;
  if v118 != 0 {
    v103 = &mut v30[1];
    v111 = *v30;
    v80 = CONCAT17(-(0 <= v111),CONCAT16(-(b'\0' <= (((v111 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v111 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v111 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v111 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v111 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v111 as u64) >> 8) as u8)),-(b'\0' <= (v111 as u8))))))))) & 0x8080808080808080;
    v106 = v30;
    v111 = v118;
    loop {
      while v80 == 0 {
        v59 = &mut v103[1];
        v112 = *v103;
        v106 = &mut v106[-0x30];
        v80 = CONCAT17(-(0 <= v112),CONCAT16(-(b'\0' <= (((v112 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v112 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v112 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v112 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v112 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v112 as u64) >> 8) as u8)),-(b'\0' <= (v112 as u8))))))))) & 0x8080808080808080;
        v103 = v59;
      }
      v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
      v80 = v80 - 1 & v80;
      *((v106 as i64 + -(((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) as i32) as i64 * 0x30 + -7) as *mut u8) = 0;
      v111 -= 1;
      if !(v111 != 0) {
        break;
      }
    }
  }
  if ((a8 & 1 != 0 && (*a3 != 0)) && (v111 = a4[3], v111 != 0)) {
    v60 = a3[1];
    v112 = *a3 + (*((v60 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0);
    v106 = *a4 as *mut i64;
    v103 = &mut v106[1];
    v113 = *v106;
    v80 = CONCAT17(-(0 <= v113),CONCAT16(-(b'\0' <= (((v113 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v113 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v113 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v113 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v113 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v113 as u64) >> 8) as u8)),-(b'\0' <= (v113 as u8))))))))) & 0x8080808080808080;
    v56 = *((a2 as i64 + 0x90) as *mut u64);
    v57 = *((v60 + 0x90) as *mut u64);
    v58 = *a6;
    loop {
      while v80 == 0 {
        v59 = &mut v103[1];
        v113 = *v103;
        v106 = &mut v106[-0x10];
        v80 = CONCAT17(-(0 <= v113),CONCAT16(-(b'\0' <= (((v113 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v113 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v113 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v113 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v113 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v113 as u64) >> 8) as u8)),-(b'\0' <= (v113 as u8))))))))) & 0x8080808080808080;
        v103 = v59;
      }
      v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
      v50 = LZCOUNT(v50 >> 0x20 | v50 << 0x20) & 0x78;
      v32 = (v106 as i64 + v50 * -2 + -0x10) as *mut *mut *mut *mut *mut *mut i64;
      v45 = __RNvNtCs3D23YHuNlAj_7deltadb8worktree16linked_path_kind(a1,v56,v112 + 0x10,v57,*((v106 as i64 + v50 * -2 + -0x10) as *mut i64) + 0x10,*((v106 as i64 + v50 * -2 + -8) as *mut u64));
      v1 = *v32 as *mut *mut *mut *mut *mut i64;
      v3 = v32[1] as *mut *mut *mut *mut *mut i64;
      v29 = core::ptr::null_mut__;
      v182 = 0;
      v181 = 0x8;
      v184 = 0;
      v183 = 0;
      v31 = core::ptr::null_mut__;
      v191 = 0;
      v190 = 1;
      v193 = 0;
      v192 = 0;
      v35 = 0x1091d5a8d;
      v122 = 10;
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(v28,0x1091d5a8d,10,0,0x109938158);
      v53 = v126;
      v108 = v28._0_8_;
      if v28._0_8_ == 0xfffffffffffffffe {
        /* kuna: unstructured goto to label_105cd71c4 */ panic!("kuna: unstructured goto to label_105cd71c4");
      }
      v55 = v126;
      if v28._0_8_ != 0xffffffffffffffff {
        /* kuna: unstructured goto to label_105cd7184 */ panic!("kuna: unstructured goto to label_105cd7184");
      }
      if v126 == core::ptr::null_mut__ {
        v53 = v127;
        /* kuna: unstructured goto to label_105cd71c4 */ panic!("kuna: unstructured goto to label_105cd71c4");
      }
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath4join(v28,1,0,v126,v127);
      v10._0_16_ = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(v28);
      __RNvMsy_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_15DiskIgnoreStack21add_gitignore_if_file(&mut v29,a1,a2,1,0,SUB168(v10._0_16_,0),SUB168(v10._0_16_,8),&mut v30,v58);
      v10._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v1[2],v3);
      if SUB168(v10._0_16_,0) != 0 { // branch-flip
        v13._0_16_ = v10._0_16_;
        v10._0_16_ = __RNvXso_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_17RelPathComponentsNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v13);
        v54 = SUB168(v10._0_16_,8);
        v113 = SUB168(v10._0_16_,0);
        if v113 != 0 {
          loop {
            v113 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v31,v113,v54);
            v28._0_8_ = v113 as [u8; 8];
            if v113 != 0 {
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28);
              break;
            }
            v54 = CONCAT71(v191,v190);
            v108 = CONCAT71(v193,v192) as i64;
            v35 = 0x1091d5a8d;
            v122 = 10;
            __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3new(v28,0x1091d5a8d,10,0,0x109938158);
            v18 = v28._0_8_;
            v113 = v126 as i64;
            v53 = v126;
            if v28._0_8_ == 0xfffffffffffffffe {
// label_105cd728c:
              v28._0_8_ = v53 as [u8; 8];
              /* kuna: unstructured goto to label_105cd7160 */ panic!("kuna: unstructured goto to label_105cd7160");
            }
            if v28._0_8_ != 0xffffffffffffffff {
              v126 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
              v28._0_8_ = &mut v35 as [u8; 8];
              v52 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109435c05,v28);
              if v18 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v113,v18,1);
              }
              v28._0_8_ = v52 as [u8; 8];
// label_105cd7160:
              loop {
                v55 = v28;
                __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valuerepository_delta_should_apply_to_parent_worktree_snapshotdeltadb::worktreefile_path_can_t_be_emptyworktree_should_exist_in_snapshot__empty_path_,0x2b,v55,0x109937c40,0x109938170);
// label_105cd7184:
                v126 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
                v28._0_8_ = &mut v35 as [u8; 8];
                v53 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109435c05,v28) as *mut u8;
                if v108 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v108,1);
                }
// label_105cd71c4:
                v28._0_8_ = v53 as [u8; 8];
              }
            }
            if v126 == core::ptr::null_mut__ {
              v53 = v127;
              /* kuna: unstructured goto to label_105cd728c */ panic!("kuna: unstructured goto to label_105cd728c");
            }
            __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath4join(v28,v54,v108,v126,v127);
            v10._0_16_ = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(v28);
            __RNvMsy_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_15DiskIgnoreStack21add_gitignore_if_file(&mut v29,a1,a2,v54,v108,SUB168(v10._0_16_,0),SUB168(v10._0_16_,8),&mut v30,v58);
            v10._0_16_ = __RNvXso_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_17RelPathComponentsNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v13);
            v54 = SUB168(v10._0_16_,8);
            v113 = SUB168(v10._0_16_,0);
            if !(v113 != 0) {
              break;
            }
          }
        }
        v113 = CONCAT71(v182,v181);
        v107 = CONCAT71(v184,v183) << 3;
        loop {
          if v107 == 0 {
            /* kuna: unstructured goto to label_105cd6490 */ panic!("kuna: unstructured goto to label_105cd6490");
          }
          v48 = __RINvMs_NtCs8EAXO0pmA5V_6ignore9gitignoreNtB5_9Gitignore27matched_path_or_any_parentsRNtNtCs82bWklYMk3w_3std4path4PathECs3D23YHuNlAj_7deltadb(*((v113 + -8 + v107) as *mut i64) + 0x10,&mut v1[2],v3,v45 & 0xff == 0);
          v107 -= 8;
          if !(v48 == 0) {
            break;
          }
        }
      }
      else {
        v113 = CONCAT71(v182,v181);
        v107 = CONCAT71(v184,v183) << 3;
        loop {
          if v107 == 0 {
            /* kuna: unstructured goto to label_105cd6490 */ panic!("kuna: unstructured goto to label_105cd6490");
          }
          v48 = __RINvMs_NtCs8EAXO0pmA5V_6ignore9gitignoreNtB5_9Gitignore27matched_path_or_any_parentsRNtNtCs82bWklYMk3w_3std4path4PathECs3D23YHuNlAj_7deltadb(*((v113 + -8 + v107) as *mut i64) + 0x10,&mut v1[2],v3,v45 & 0xff == 0);
          v107 -= 8;
          if !(v48 == 0) {
            break;
          }
        }
      }
      if v48 != 1 { // branch-flip
// label_105cd6490:
        if v31 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v191,v190),v31,1);
        }
        v113 = CONCAT71(v184,v183);
        if v113 != 0 {
          v51 = CONCAT71(v182,v181) as *mut u64;
          loop {
            v107 = *(*v51 as *mut i64);
            *(*v51 as *mut i64) = v107 + -1;
            LORelease();
            if v107 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs8EAXO0pmA5V_6ignore9gitignore9GitignoreE9drop_slowBK_(v51);
            }
            v51 = &mut v51[1];
            v113 -= 1;
            if !(v113 != 0) {
              break;
            }
          }
        }
        if v29 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v182,v181),(v29 as i64) << 3,8);
        }
        if 2 <= dat_109a3e0f8 {
          v31 = &mut v32 as *mut *mut *mut *mut *mut *mut *mut i64;
          v191 = 0x10606cc;
          v190 = 8;
          v193 = ((&mut a4[4] as u64) >> 8) as [u8; 7];
          v192 = SUB81(&mut a4[4],0);
          v195 = 0x1062ff8;
          v194 = 0x4c;
          v29 = core::ptr::null_mut__;
          v132 = 0x11;
          v135 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut i64;
          v134 = 0x109434e88 as *mut u64;
          v28._0_16_ = ZEXT816(0x1091d5c90) << 0x40;
          v128 = v52;
          v127 = v15;
          v131 = _deltadb::worktreefile_path_can_t_be_emptyworktree_should_exist_in_snapshot__empty_path_;
          v129 = _crates_deltadb_src_worktree_rs_;
          v130._0_16_ = v9._0_16_;
          v133 = v2;
          v136 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
          v137 = 0x10994cbb0;
          __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v33,v28);
        }
      }
      else {
        if v31 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v191,v190),v31,1);
        }
        v113 = CONCAT71(v184,v183);
        if v113 != 0 {
          v51 = CONCAT71(v182,v181) as *mut u64;
          loop {
            v107 = *(*v51 as *mut i64);
            *(*v51 as *mut i64) = v107 + -1;
            LORelease();
            if v107 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs8EAXO0pmA5V_6ignore9gitignore9GitignoreE9drop_slowBK_(v51);
            }
            v51 = &mut v51[1];
            v113 -= 1;
            if !(v113 != 0) {
              break;
            }
          }
        }
        if v29 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v182,v181),(v29 as i64) << 3,8);
        }
        __RNvNtCs3D23YHuNlAj_7deltadb8worktree21reconcile_linked_file(a1,a2,v112 + 0x10,v60,&mut (*v32)[2],v32[1],v58);
      }
      v80 = v80 - 1 & v80;
      v111 -= 1;
      if !(v111 != 0) {
        break;
      }
    }
  }
  v52 = a9;
  v34 = v102;
  v119 = v100;
  v120 = v16;
  v121 = v17;
  v28._0_16_ = *((a5 as i64 + 0x98) as *mut [u8; 16]);
  v128 = SUB168(*((a5 as i64 + 0xa8) as *mut [u8; 16]),8);
  v127 = SUB168(*((a5 as i64 + 0xa8) as *mut [u8; 16]),0);
  v129 = *((a5 as i64 + 0xb8) as *mut *mut u8);
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v34,v28);
  v35 = *((a5 as i64 + 0x98) as *mut u64);
  v122 = *((a5 as i64 + 0xa0) as *mut u64);
  v123 = *((a5 as i64 + 0xa8) as *mut u64);
  v124 = *((a5 as i64 + 0xb0) as *mut u64);
  v125 = *((a5 as i64 + 0xb8) as *mut u64);
  v144 = v30;
  v145 = v116;
  v146 = v117;
  v147 = v118;
  v148 = v34;
  v149 = v119;
  v150 = v120;
  v151 = v121;
  v154 = v16;
  v155 = v17;
  v152 = v102;
  v153 = v100;
  v28._0_8_ = 0;
  v126 = 0x8 as *mut *const ();
  v127 = core::ptr::null_mut__;
  v128 = 0;
  v129 = 0x8 as *mut u8;
  v130._0_16_ = ZEXT816(0);
  v131 = 0x8 as *mut u8;
  v132 = 0;
  v133 = 0;
  v134 = 0x8 as *mut u64;
  v135 = core::ptr::null_mut__;
  v136 = core::ptr::null_mut__;
  v137 = 8;
  v138 = 0;
  v156 = v114;
  v139 = a1;
  v140 = a2;
  v141 = a3;
  v142 = a4;
  v143 = a5;
  v157 = a6;
  __RNvMsC_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8DiskScan11refresh_dir(v28,&mut v35,1,0,v52);
  v113 = v138;
  v60 = v137;
  v20 = v136;
  v67 = v135;
  v51 = v134;
  v112 = v133;
  v111 = v132;
  v19 = v131;
  v36 = v144;
  v158 = v145;
  v159 = v146;
  v160 = v147;
  v37 = v148;
  v161 = v149;
  v162 = v150;
  v163 = v151;
  v38 = v152;
  v164 = v153;
  v165 = v154;
  v166 = v155;
  v43 = v28._0_8_ as i64;
  v167 = v126 as i64;
  v52 = v130._8_8_;
  v168 = v127 as i64;
  v8._8_8_ = v129 as u64;
  v8._0_8_ = v128;
  v169 = v130._0_8_;
  v115 = v137;
  if v105 != core::ptr::null_mut__ { // branch-flip
    if v147 != 0 {
      v106 = &mut v144[1];
      v107 = *v144;
      v80 = CONCAT17(-(0 <= v107),CONCAT16(-(b'\0' <= (((v107 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v107 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v107 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v107 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v107 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v107 as u64) >> 8) as u8)),-(b'\0' <= (v107 as u8))))))))) & 0x8080808080808080;
      v103 = v144;
      v107 = v147;
      loop {
        while v80 == 0 {
          v59 = &mut v106[1];
          v48 = *v106;
          v103 = &mut v103[-0x30];
          v80 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
          v106 = v59;
        }
        v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
        v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
        v59 = &mut v103[-(((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) as i32) as i64 * 6];
        if (*((v59 as i64 + -7) as *mut u8) & 1 == 0 && (v48 = v59[-6], v4 = v59[-5], __RNvMsB_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_18DiskReconcileScope16directly_affects(v114,v48 + 0x10,v4) != 0)) {
          __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree15CachedGitignoreEE5eraseB26_(&mut v36,v59);
        }
        v80 = v80 - 1 & v80;
        v107 -= 1;
        if !(v107 != 0) {
          break;
        }
      }
    }
  }
  else if v147 != 0 {
    v103 = &mut v144[1];
    v107 = *v144;
    v80 = CONCAT17(-(0 <= v107),CONCAT16(-(b'\0' <= (((v107 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v107 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v107 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v107 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v107 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v107 as u64) >> 8) as u8)),-(b'\0' <= (v107 as u8))))))))) & 0x8080808080808080;
    v106 = v144;
    v107 = v147;
    loop {
      while v80 == 0 {
        v59 = &mut v103[1];
        v48 = *v103;
        v106 = &mut v106[-0x30];
        v80 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
        v103 = v59;
      }
      v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
      if *((&mut v106[-(((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) as i32) as i64 * 6] as i64 + -7) as *mut u8) & 1 == 0 {
        __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree15CachedGitignoreEE5eraseB26_(&mut v36,&mut v106[-(((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) as i32) as i64 * 6]);
      }
      v80 = v80 - 1 & v80;
      v107 -= 1;
      if !(v107 != 0) {
        break;
      }
    }
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree15CachedGitignoreEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB26_(a5 as i64 + 0x140);
  *((a5 as i64 + 0x140) as *mut *mut i64) = v36;
  *((a5 as i64 + 0x148) as *mut u64) = v158;
  *((a5 as i64 + 0x150) as *mut u64) = v159;
  *((a5 as i64 + 0x158) as *mut i64) = v160;
  v7._8_8_ = v17;
  v7._0_8_ = v16;
  v32 = v102;
  v170 = v100;
  v107 = v61; // branch-flip
  v106 = v96;
  v101 = v19;
  v6 = v19;
  if v111 != 0 {
    loop {
      v101 = (v6 as i64 + 0x18) as *mut u64;
      v103 = *(v6 as *mut *mut i64);
      if v103 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105cd6870 */ panic!("kuna: unstructured goto to label_105cd6870");
      }
      v2 = *((v6 as i64 + 8) as *mut u64);
      v56 = *((v6 as i64 + 0x10) as *mut u64);
      v107 = *v103;
      *v103 = v107 + 1;
      if v107 < 0 {
        (*(SoftwareBreakpoint(1,0x105cd7288) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree21report_oversized_file(a5,v103,v2,v56,a6);
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(&mut v32,v103,v2);
      v107 = v62;
      v106 = v97;
      v6 = v101;
      if !(v101 != (v19 as i64 + v111 * 3 * 8) as *mut u8) {
        break;
      }
    }
  }
  else {
// label_105cd6870:
    v80 = (v19 as i64 + v111 * 3 * 8) - v101 as i64;
    if v80 != 0 {
      v80 /= 0x18;
      loop {
        v111 = **(v101 as *mut *mut i64);
        **(v101 as *mut *mut i64) = v111 + -1;
        LORelease();
        if v111 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v101);
          v107 = v63;
          v106 = v98;
        }
        v101 = (v101 as i64 + 0x18) as *mut u64;
        v80 -= 1;
        if !(v80 != 0) {
          break;
        }
      }
    }
  }
  if v52 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v52 * 0x18,8);
    v107 = v64;
    v106 = v99;
  }
  v103 = *((a5 as i64 + 0x180) as *mut *mut i64);
  v111 = *((a5 as i64 + 0x188) as *mut i64);
  v198 = *((a5 as i64 + 0x198) as *mut u64);
  *((a5 as i64 + 0x180) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v102;
  *((a5 as i64 + 0x188) as *mut i64) = v100;
  *((a5 as i64 + 400) as *mut u64) = v16;
  *((a5 as i64 + 0x198) as *mut u64) = v17;
  v48 = *v103;
  if v111 != 0 { // branch-flip
    v107 = v111 * 0x11 + 0x19;
    v106 = &mut v103[v111 * -2 + -2];
    v31 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
  }
  else {
    v31 = core::ptr::null_mut__;
  }
  v44 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
  v14._8_8_ = v17;
  v14._0_8_ = v16;
  v13._8_8_ = v100;
  v13._0_8_ = v102 as u64;
  v196 = &mut v103[1] as *mut i64;
  v197 = v103 as i64 + v111 + 1;
  v200 = &mut v32 as *mut *mut *mut *mut *mut *mut *mut i64;
  v199 = v114;
  v191 = ((v107 as u64) >> 8) as [u8; 7];
  v190 = v107 as u8;
  v193 = ((v106 as u64) >> 8) as [u8; 7];
  v192 = SUB81(v106,0);
  v195 = ((v103 as u64) >> 8) as [u8; 7];
  v194 = SUB81(v103,0);
  v29 = v114 as *mut *mut *mut *mut *mut *mut *mut i64;
  v182 = ((v200 as u64) >> 8) as [u8; 7];
  v181 = v200 as u8;
  v184 = ((a5 as u64) >> 8) as [u8; 7];
  v183 = SUB81(a5,0);
  v186 = ((v13 as u64) >> 8) as [u8; 7];
  v185 = SUB81(v13,0);
  v201 = a5;
  __RINvXss_NtCs3fRkGY2FHAU_9hashbrown3setINtB6_8IntoIterINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB29_8adapters6filter11filter_foldBP_uNCNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB3W_6FsTree23prune_oversized_reports0NCINvNtB3b_3map8map_foldBP_TBP_uEuNCINvXs8_B6_INtB6_7HashSetBP_INtNtB2b_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB27_7collect6ExtendBP_E6extendINtB39_6FilterINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set8IntoIterBP_EB3O_EE0NCINvNvB23_8for_each4callB5x_NCINvXs1i_NtB8_3mapINtB9K_7HashMapBP_uB67_EIB7e_B5x_E6extendINtB5b_3MapB7M_B5E_EE0E0E0E0EB3Y_(&mut v31,&mut v29);
  v191 = SUB167(v13._0_16_,9);
  v190 = SUB161(v13._0_16_,8);
  v31 = SUB168(v13._0_16_,0);
  v193 = SUB167(v14._0_16_,1);
  v192 = SUB161(v14._0_16_,0);
  v195 = SUB167(v14._0_16_,9);
  v194 = SUB161(v14._0_16_,8);
  v111 = *((a5 as i64 + 0x188) as *mut i64);
  if v111 != 0 {
    v107 = *((a5 as i64 + 0x198) as *mut i64);
    if v107 != 0 {
      v106 = *((a5 as i64 + 0x180) as *mut *mut i64);
      v103 = &mut v106[1];
      v48 = *v106;
      v80 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
      loop {
        while v80 == 0 {
          v59 = &mut v103[1];
          v48 = *v103;
          v106 = &mut v106[-0x10];
          v80 = CONCAT17(-(0 <= v48),CONCAT16(-(b'\0' <= (((v48 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v48 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v48 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v48 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v48 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v48 as u64) >> 8) as u8)),-(b'\0' <= (v48 as u8))))))))) & 0x8080808080808080;
          v103 = v59;
        }
        v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
        v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
        v49 = (v106 as i64 + (LZCOUNT(v50 >> 0x20 | v50 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
        v59 = *v49 as *mut i64;
        v48 = *v59;
        *v59 = v48 + -1;
        LORelease();
        if v48 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v49);
        }
        v80 = v80 - 1 & v80;
        v107 -= 1;
        if !(v107 != 0) {
          break;
        }
      }
    }
    v107 = v111 * 0x11 + 0x19;
    if v107 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a5 as i64 + 0x180) as *mut i64) + v111 * -0x10 + -0x10,v107,8);
    }
  }
  *((a5 as i64 + 0x180) as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v31;
  *((a5 as i64 + 0x188) as *mut u64) = CONCAT71(v191,v190);
  *((a5 as i64 + 400) as *mut u64) = CONCAT71(v193,v192);
  *((a5 as i64 + 0x198) as *mut u64) = CONCAT71(v195,v194);
  v191 = ((v100 as u64) >> 8) as [u8; 7];
  v23 = v191;
  v190 = v100 as u8;
  v22 = v190;
  v31 = v102;
  v195 = ((v17 as u64) >> 8) as [u8; 7];
  v27 = v195;
  v194 = v17 as u8;
  v26 = v194;
  v193 = ((v16 as u64) >> 8) as [u8; 7];
  v25 = v193;
  v192 = v16 as u8;
  v24 = v192;
  if v67 != core::ptr::null_mut__ { // branch-flip
    v100 = v67 as i64 * 2;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs3D23YHuNlAj_7deltadb(&mut v31,v67,&mut v44,1);
    v49 = &mut v51[1];
    loop {
      v106 = v49[-1] as *mut i64;
      v52 = *v49;
      v111 = *v106;
      *v106 = v111 + 1;
      if v111 < 0 {
        (*(SoftwareBreakpoint(1,0x105cd7288) as *mut *const ()))();
        return;
      }
      v49 = &mut v49[2];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(&mut v31,v106,v52);
      v67 = (v67 as i64 + -1) as i64;
      if !(v67 != core::ptr::null_mut__) {
        break;
      }
    }
    v13[8] = v190;
    v13._0_8_ = v31 as u64;
    v13._9_7_ = v191;
    v14._1_7_ = v193;
    v14[0] = v192;
    v14[8] = v194;
    v14._9_7_ = v195;
    v31 = v114 as *mut *mut *mut *mut *mut *mut *mut i64;
    v191 = ((v13 as u64) >> 8) as [u8; 7];
    v190 = v13 as u8;
    __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6retainNCINvMs_NtB8_3setINtB3C_7HashSetBO_B22_E6retainNCNvNtCs3D23YHuNlAj_7deltadb8worktree20collect_disk_changes0E0EB4l_(a5 as i64 + 0x1a0,&mut v31);
    v49 = v51;
    loop {
      v104 = &mut v49[2];
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree26report_untracked_directory(a5,*v49,v49[1],a6,a7);
      v67 = v79;
      v83 = v95;
      v49 = v104;
      if !(v104 != &mut v51[v100]) {
        break;
      }
    }
  }
  else {
    v13[8] = v190;
    v13._9_7_ = v191;
    v14[8] = v194;
    v14._9_7_ = v195;
    v31 = v114 as *mut *mut *mut *mut *mut *mut *mut i64;
    v191 = ((v13 as u64) >> 8) as [u8; 7];
    v190 = v13 as u8;
    __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6retainNCINvMs_NtB8_3setINtB3C_7HashSetBO_B22_E6retainNCNvNtCs3D23YHuNlAj_7deltadb8worktree20collect_disk_changes0E0EB4l_(a5 as i64 + 0x1a0,&mut v31);
    v67 = v65;
    v83 = v81;
  }
  if v112 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v112 << 4,8);
    v67 = v66;
    v83 = v82;
  }
  v42 = 0;
  v171 = 0x8 as *mut ();
  v172 = 0;
  v40 = 0;
  v173 = 0x8 as *mut u64;
  v174 = 0;
  v100 = *((a5 as i64 + 0xd8) as *mut i64);
  if v100 != 0 {
    v106 = *((a5 as i64 + 0xc0) as *mut *mut i64);
    v103 = &mut v106[1];
    v111 = *v106;
    v80 = CONCAT17(-(0 <= v111),CONCAT16(-(b'\0' <= (((v111 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v111 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v111 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v111 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v111 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v111 as u64) >> 8) as u8)),-(b'\0' <= (v111 as u8))))))))) & 0x8080808080808080;
    loop {
      while v80 == 0 {
        v59 = &mut v103[1];
        v111 = *v103;
        v106 = &mut v106[-0x130];
        v80 = CONCAT17(-(0 <= v111),CONCAT16(-(b'\0' <= (((v111 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v111 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v111 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v111 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v111 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v111 as u64) >> 8) as u8)),-(b'\0' <= (v111 as u8))))))))) & 0x8080808080808080;
        v103 = v59;
      }
      v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
      v47 = ((LZCOUNT(v50 >> 0x20 | v50 << 0x20) as u64) >> 3) as i32;
      v109 = &mut v106[-v47 as i64 * 0x26 + -0x26] as *mut [u8; 16];
      if ((*(&mut v106[-v47 as i64 * 0x26 + -0x22] as *mut i32) != *((a5 as i64 + 0xb8) as *mut i32) || (*(*v109 as *mut i64) != *((a5 as i64 + 0x98) as *mut i64))) || (*(&mut v106[-v47 as i64 * 0x26 + -0x25] as *mut u8) != *((a5 as i64 + 0xa0) as *mut u8))) {
// label_105cd6bb8:
        v50 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut v37,&mut v106[-v47 as i64 * 0x26 + -0x26]);
        v67 = v68;
        v83 = v84;
        if (v50 & 1 == 0 && (*(&mut v106[-v47 as i64 * 0x26 + -7] as *mut u8) != 0x2)) {
          v9._0_16_ = *(&mut v106[-v47 as i64 * 0x26 + -8] as *mut [u8; 16]);
          v10._0_16_ = *(&mut v106[-v47 as i64 * 0x26 + -6] as *mut [u8; 16]);
          v187 = v106[-v47 as i64 * 0x26 + -4];
          v182 = SUB167(v9._0_16_,9);
          v181 = SUB161(v9._0_16_,8);
          v29 = SUB168(v9._0_16_,0);
          v186 = SUB167(v10._0_16_,9);
          v185 = SUB161(v10._0_16_,8);
          v184 = SUB167(v10._0_16_,1);
          v183 = SUB161(v10._0_16_,0);
          v46 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut v38,&mut v29);
          v67 = v69;
          v83 = v85;
          if v46 != 0 {
            v176 = *(*v109 as *mut i64);
            v177 = v106[-v47 as i64 * 0x26 + -0x25];
            v178 = v106[-v47 as i64 * 0x26 + -0x24];
            v179 = v106[-v47 as i64 * 0x26 + -0x23];
            v180 = v106[-v47 as i64 * 0x26 + -0x22];
            v9._0_16_ = *v109;
            v10._0_16_ = *(&mut v106[-v47 as i64 * 0x26 + -0x24] as *mut [u8; 16]);
            v44 = v106[-v47 as i64 * 0x26 + -0x22];
            v191 = SUB167(v9._0_16_,9);
            v190 = SUB161(v9._0_16_,8);
            v31 = SUB168(v9._0_16_,0);
            v195 = SUB167(v10._0_16_,9);
            v194 = SUB161(v10._0_16_,8);
            v193 = SUB167(v10._0_16_,1);
            v192 = SUB161(v10._0_16_,0);
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree13entry_path_of(&mut v39,a5,&mut v31);
            v67 = v70;
            v83 = v86;
            if v39 != -1 {
              v41 = v188 as *mut i64;
              v12._0_8_ = v39;
              v175 = v189;
              if v106[-v47 as i64 * 0x26 + -0x21] == 0 {
                v47 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyB1m_ECs3D23YHuNlAj_7deltadb(v13,v188 + 0x10,v189);
                v67 = v71;
                v83 = v87;
                if v47 != 0 {
                  v111 = v174;
                  if v174 == v40 {
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(&mut v40);
                    v67 = v72;
                    v83 = v88;
                  }
                  v109 = &mut v173[v111 * 5] as *mut [u8; 16];
                  v10._8_8_ = v177;
                  v10._0_8_ = v176;
                  v11._8_8_ = v179;
                  v11._0_8_ = v178;
                  *v109 = v10._0_16_;
                  v109[1] = v11._0_16_;
                  *(v109[2] as *mut i64) = v180;
                  v174 = v111 + 1;
                  v111 = *v41;
                  *v41 = v111 + -1;
                  LORelease();
                  if v111 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v41);
                    v67 = v73;
                    v83 = v89;
                  }
                  /* kuna: unstructured goto to label_105cd6af4 */ panic!("kuna: unstructured goto to label_105cd6af4");
                }
              }
              v50 = v172;
              v191 = SUB167(v12._0_16_,9);
              v190 = SUB161(v12._0_16_,8);
              v31 = SUB168(v12._0_16_,0);
              v193 = ((v175 as u64) >> 8) as [u8; 7];
              v192 = v175 as u8;
              if v172 == v42 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefE8grow_oneBQ_(&mut v42);
                v67 = v74;
                v83 = v90;
              }
              v51 = (v171 as i64 + v50 * 0xe0) as *mut u64;
              *v51 = 5;
              v51[1] = v31 as u64;
              v51[2] = CONCAT71(v191,v190);
              v51[3] = CONCAT71(v193,v192);
              v9._8_8_ = v177;
              v9._0_8_ = v176;
              *(&mut v51[4] as *mut [u8; 16]) = v9._0_16_;
              v51[6] = v178;
              v51[7] = v179;
              v51[8] = v180;
              v172 = v50 + 1;
            }
          }
        }
      }
      else if *(&mut v106[-v47 as i64 * 0x26 + -0x25] as *mut u8) & 1 != 0 { // branch-flip
        v67 = *((a5 as i64 + 0xa9) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
        if *((v106 as i64 + -v47 as i64 * 0x130 + -0x11f) as *mut *mut *mut *mut *mut *mut *mut *mut i64) != v67 || *((v106 as i64 + -v47 as i64 * 0x130 + -0x127) as *mut i64) != *((a5 as i64 + 0xa1) as *mut i64) {
          /* kuna: unstructured goto to label_105cd6bb8 */ panic!("kuna: unstructured goto to label_105cd6bb8");
        }
      }
      else {
        v67 = *((v106 as i64 + -v47 as i64 * 0x130 + -0x11f) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
        v83 = *((a5 as i64 + 0xa9) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
        if (*((v106 as i64 + -v47 as i64 * 0x130 + -0x127) as *mut i64) != *((a5 as i64 + 0xa1) as *mut i64) || v67 != v83) || *((v106 as i64 + -v47 as i64 * 0x130 + -0x117) as *mut i32) != *((a5 as i64 + 0xb1) as *mut i32) {
          /* kuna: unstructured goto to label_105cd6bb8 */ panic!("kuna: unstructured goto to label_105cd6bb8");
        }
      }
// label_105cd6af4:
      v51 = v173;
      v111 = v40;
      v80 = v80 - 1 & v80;
      v100 -= 1;
      if !(v100 != 0) {
        break;
      }
    }
    if v174 != 0 {
      v104 = &mut v173[v174 * 5];
      v49 = v173;
      loop {
        v5 = *(&mut v49[1] as *mut u8);
        if v5 == 0x2 {
          break;
        }
        v29 = *v49 as *mut *mut *mut *mut *mut *mut i64;
        v183 = ((*((v49 as i64 + 9) as *mut u64) as u64) >> 0x38) as u8;
        v182 = *((v49 as i64 + 9) as *mut u64) as [u8; 7];
        v184 = *((v49 as i64 + 0x11) as *mut u64) as [u8; 7];
        v187 = v49[4];
        v186 = ((v49[3] as u64) >> 8) as [u8; 7];
        v185 = v49[3] as u8;
        v191 = v182;
        v195 = v186;
        v194 = v185;
        v193 = v184;
        v192 = v183;
        v181 = v5;
        v31 = v29;
        v190 = v5;
        v44 = v187;
        __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v39,a5,&mut v31);
        v112 = v188;
        v100 = v39;
        if v189 != 0 {
          v107 = v189 * 0x28;
          v110 = (v188 + 9) as *mut u64;
          loop {
            if *((v110 as i64 + -1) as *mut u8) == 0x2 {
              break;
            }
            v31 = *((v110 as i64 + -9) as *mut *mut *mut *mut *mut *mut *mut *mut i64);
            v192 = ((*v110 as u64) >> 0x38) as u8;
            v191 = *v110 as [u8; 7];
            v193 = v110[1] as [u8; 7];
            v9._0_16_ = *((v110 as i64 + 0xf) as *mut [u8; 16]);
            v44 = SUB168(v9._0_16_,8);
            v195 = SUB167(v9._0_16_,1);
            v194 = SUB161(v9._0_16_,0);
            v190 = *((v110 as i64 + -1) as *mut u8);
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a5,&mut v31);
            v110 = &mut v110[5];
            v107 -= 0x28;
            if !(v107 != 0) {
              break;
            }
          }
        }
        if v100 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v112,v100 * 0x28,8);
        }
        v49 = &mut v49[5];
        __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a5,&mut v29);
        v67 = v75;
        v83 = v91;
        if !(v49 != v104) {
          break;
        }
      }
    }
    if v111 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v111 * 0x28,8);
      v67 = v76;
      v83 = v92;
    }
  }
  v50 = v172;
  v21 = v171;
  v80 = v42;
  if v172 <= ((v43 - v168) as u64) { // branch-flip
    v100 = v168;
    if v172 != 0 {
      /* kuna: unstructured goto to label_105cd6e44 */ panic!("kuna: unstructured goto to label_105cd6e44");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v43,v168,v172,8,0xe0);
// label_105cd6e44:
    v100 = v168;
    memcpy((v167 + v168 * 0xe0) as *mut (),v21,v50 * 0xe0);
    v67 = v77;
    v83 = v93;
  }
  v168 = v100 + v50;
  if v80 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v80 * 0xe0,8);
    v67 = v78;
    v83 = v94;
  }
  v114 = *v32;
  if v170 != 0 { // branch-flip
    v67 = (v170 * 0x11 + 0x19) as *mut *mut *mut *mut *mut *mut *mut i64;
    v83 = &mut v32[v170 * -2 + -2];
    v31 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
  }
  else {
    v31 = core::ptr::null_mut__;
  }
  v44 = CONCAT17(-(0 <= (v114 as i64)),CONCAT16(-(b'\0' <= (((v114 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v114 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v114 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v114 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v114 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v114 as u64) >> 8) as u8)),-(b'\0' <= (v114 as u8))))))))) & 0x8080808080808080;
  v196 = &mut v32[1];
  v197 = v32 as i64 + v170 + 1;
  v29 = v102;
  v191 = ((v67 as u64) >> 8) as [u8; 7];
  v190 = v67 as u8;
  v200 = (v60 + v113 * 0x18) as i64;
  v193 = ((v83 as u64) >> 8) as [u8; 7];
  v192 = SUB81(v83,0);
  v195 = ((v32 as u64) >> 8) as [u8; 7];
  v194 = SUB81(v32,0);
  v198 = v7._8_8_;
  v181 = v22;
  v182 = v23;
  v183 = v24;
  v184 = v25;
  v185 = v26;
  v186 = v27;
  v199 = v115 as *mut *mut *mut *mut *mut *mut i64;
  __RINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB28_4iter6traits7collect6ExtendTBP_uEE6extendINtNtNtB3v_8adapters3map3MapINtNtB4l_5chain5ChainINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set8IntoIterBP_EIB4h_INtNtNtB28_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb8worktree9FsOpErrorENCNvB6B_20collect_disk_changess_0EENCINvXs8_NtB9_3setINtB81_7HashSetBP_B23_EIB3p_BP_E6extendB4I_E0EEB6D_(&mut v29,&mut v31);
  v191 = v182;
  v190 = v181;
  v31 = v29;
  v195 = v186;
  v194 = v185;
  v193 = v184;
  v192 = v183;
  v100 = CONCAT71(v186,v185);
  if v100 != 0 { // branch-flip
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb8worktree10DiskChangeE6retainNCINvBH_36discard_failed_replacement_deletionsINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2r_5slice4iter4IterNtBH_9FsOpErrorENCNCNvBH_26capture_disk_file_contents0s0_0EE0EBJ_(&mut v43,&mut v31);
    v111 = CONCAT71(v191,v190);
    if v111 == 0 {
      /* kuna: unstructured goto to label_105cd6fc8 */ panic!("kuna: unstructured goto to label_105cd6fc8");
    }
    v67 = &mut v31[1];
    v114 = *v31;
    v80 = CONCAT17(-(0 <= (v114 as i64)),CONCAT16(-(b'\0' <= (((v114 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v114 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v114 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v114 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v114 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v114 as u64) >> 8) as u8)),-(b'\0' <= (v114 as u8))))))))) & 0x8080808080808080;
    v102 = v31;
    loop {
      while v80 == 0 {
        v83 = &mut v67[1];
        v114 = *v67;
        v102 = &mut v102[-0x10];
        v80 = CONCAT17(-(0 <= (v114 as i64)),CONCAT16(-(b'\0' <= (((v114 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v114 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v114 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v114 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v114 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v114 as u64) >> 8) as u8)),-(b'\0' <= (v114 as u8))))))))) & 0x8080808080808080;
        v67 = v83;
      }
      v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
      v51 = (v102 as i64 + (LZCOUNT(v50 >> 0x20 | v50 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
      v106 = *v51 as *mut i64;
      v112 = *v106;
      *v106 = v112 + -1;
      LORelease();
      if v112 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v51);
      }
      v80 = v80 - 1 & v80;
      v100 -= 1;
      if !(v100 != 0) {
        break;
      }
    }
  }
  else {
    v111 = CONCAT71(v182,v181);
    if v111 == 0 {
      /* kuna: unstructured goto to label_105cd6fc8 */ panic!("kuna: unstructured goto to label_105cd6fc8");
    }
  }
  v100 = v111 * 0x11 + 0x19;
  if v100 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v31[v111 * -2 + -2],v100,8);
  }
// label_105cd6fc8:
  *a0 = v43;
  a0[1] = v167;
  a0[2] = v168;
  *(&mut a0[3] as *mut [u8; 16]) = v8._0_16_;
  a0[5] = v169;
  a0[6] = v20 as i64;
  a0[7] = v60;
  a0[8] = v113;
  v52 = v13._8_8_;
  if v13._8_8_ != 0 {
    if v14._8_8_ != 0 {
      v103 = (v13._0_8_ + 8) as *mut i64;
      v100 = *(v13._0_8_ as *mut i64);
      v80 = CONCAT17(-(0 <= v100),CONCAT16(-(b'\0' <= (((v100 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v100 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v100 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v100 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v100 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v100 as u64) >> 8) as u8)),-(b'\0' <= (v100 as u8))))))))) & 0x8080808080808080;
      v106 = v13._0_8_ as *mut i64;
      v100 = v14._8_8_;
      loop {
        while v80 == 0 {
          v59 = &mut v103[1];
          v111 = *v103;
          v106 = &mut v106[-0x10];
          v80 = CONCAT17(-(0 <= v111),CONCAT16(-(b'\0' <= (((v111 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v111 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v111 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v111 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v111 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v111 as u64) >> 8) as u8)),-(b'\0' <= (v111 as u8))))))))) & 0x8080808080808080;
          v103 = v59;
        }
        v50 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
        v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
        v51 = (v106 as i64 + (LZCOUNT(v50 >> 0x20 | v50 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
        v59 = *v51 as *mut i64;
        v111 = *v59;
        *v59 = v111 + -1;
        LORelease();
        if v111 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v51);
        }
        v80 = v80 - 1 & v80;
        v100 -= 1;
        if !(v100 != 0) {
          break;
        }
      }
    }
    v100 = v52 * 0x11 + 0x19;
    if v100 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._0_8_ + v52 * -0x10 + -0x10,v100,8);
    }
  }
  if (v164 != 0 && (v100 = v164 * 0x29 + 0x31, v100 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v38[v164 * -5 + -5],v100,8);
  }
  if (v161 != 0 && (v100 = v161 * 0x29 + 0x31, v100 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v37[v161 * -5 + -5],v100,8);
  }
  return;
}