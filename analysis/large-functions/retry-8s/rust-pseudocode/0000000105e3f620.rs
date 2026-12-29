// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105e3f620; symbol: __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository21add_worktree_blocking

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository21add_worktree_blocking(mut a0: *mut *mut *mut *mut *mut *mut *mut i64, mut a1: *mut *mut *mut *mut *mut *mut *mut i64, mut a2: *mut *mut *mut *mut *mut *mut i64, mut a3: *mut *mut *mut *mut *mut *mut i64, mut a4: i64, mut a5: u64, mut a6: *mut i64, mut a7: u32, mut a8: u64, mut a9: i64) -> *mut *mut *mut *mut *mut *mut *mut i64
{
  let mut v1: *mut u8; // x0 | x22 | x27
  let mut v2: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x3c8 | x19 | x21 | x24 | x8 | x9
  let mut v3: [u8; 16]; // q0 | ram 0x1091f0bba | ram 0x1091f0bbb | ram 0x1091f0bbc | ram 0x1091f0bbd | ram 0x1091f0bbe | ram 0x1091f0bbf | ram 0x1091f0bc0 | ram 0x1091f0bc1 | ram 0x1091f0bc2 | ram 0x1091f0bc3 | ram 0x1091f0bc4 | ram 0x1091f0bc5 | ram 0x1091f0bc6 | ram 0x1091f0bc7 | ram 0x1091f0bc8 | ram 0x1091f0bc9
  let mut v4: i64; // x10 | x20 | x22
  let mut v5: [u8; 16]; // q0 | stack - 0x3df
  let mut v6: i64; // x9
  let mut v7: [u8; 16]; // q0 | stack - 0x110 | stack - 0x1e5 | stack - 0x1e6 | stack - 0x1e8 | stack - 0x3f0 | x1:x0
  let mut v8: [u8; 8]; // q1 | stack - 0x1e5 | stack - 0x1e6 | stack - 0x1e8 | stack - 0x3f0 | stack - 0x548 | stack - 0x580 | x1 | x10 | x19 | x23 | x8 | x9
  let mut v9: *mut *mut *mut *mut *mut *mut i64; // x22
  let mut v10: *mut *mut *mut *mut *mut *mut i64; // x28
  let mut v11: [u8; 16]; // tmp
  let mut v12: [u8; 8]; // stack - 0x1e8 | stack - 0x3f0 | stack - 0x548 | x23 | x8
  let mut v13: [u8; 8]; // stack - 0x1e8 | stack - 0x3f0 | stack - 0x580 | x1 | x8 | x9
  let mut v14: [u8; 8]; // stack - 0x3f0 | x10 | x9
  let mut v15: u8; // stack - 0x3e0
  let mut v16: [u8; 7]; // stack - 0x3df
  let mut v17: u8; // stack - 0x1e6 | stack - 0x3d0
  let mut v18: [u8; 7]; // stack - 0x3cf
  let mut v19: u32; // stack - 0x3bc
  let mut v20: u16; // stack - 0x1e8
  let mut v21: [u8; 5]; // stack - 0x1e5
  let mut v22: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b0 | stack - 0x1d8 | x20
  let mut v23: i64; // stack - 0x4e8 | x1
  let mut v24: i64; // stack - 0x4d0 | x1
  let mut v25: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x230 | x1 | x26 | x8
  let mut v26: u16; // stack - 0x1e8
  let mut v27: *mut u8; // stack - 0x1c8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x4b0 | stack - 0x538 | stack - 0x550 | stack - 0x588 | x0 | x1 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  let mut v28: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | ram 0x106fed5e0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1d8 | stack - 0x1e8 | stack - 0x3c8 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x4a8 | x10 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x8 | x9
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x2e0 | stack - 0x3e8 | stack - 0x518 | x19 | x20 | x8 | x9
  let mut v30: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x230 | stack - 0x3f0 | stack - 0x458 | x25 | x26 | x8 | x9
  let mut v31: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x120 | stack - 0x240 | stack - 0x2e0 | stack - 0x3e0 | stack - 0x4e0 | x1 | x19 | x25 | x8
  let mut v32: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x118 | stack - 0x1b8 | stack - 0x238 | stack - 0x3e8 | stack - 0x3f0 | x0 | x20 | x21 | x22 | x24 | x25 | x26 | x8
  let mut v33: i64; // stack - 0x4b8 | x8
  let mut v34: [u8; 17]; // stack - 0x81
  let mut v35: *mut *mut *mut *mut *mut *mut i64; // stack - 0x4a0 | x8
  let mut v36: u8; // stack - 0x3e0 | stack - 0x448 | w8
  let mut v37: *mut *mut *mut *mut *mut *mut i64; // stack - 0x208 | x9
  let mut v38: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x218 | x11 | x26 | x9
  let mut v39: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x270 | stack - 0x3e8 | stack - 0x588 | x1 | x25 | x26 | x8 | x9
  let mut v40: *mut u8; // stack - 0x1f8 | x9
  let mut v41: [u8; 16]; // d0 | q0 | stack - 0x298 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x2c7 | stack - 0x2c8 | stack - 0x2cf | x27 | x8 | x9
  let mut v42: [u8; 24]; // stack - 0x488
  let mut v43: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x188 | stack - 0x390
  let mut v44: *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x310 | stack - 0x440 | x1
  let mut v45: [u8; 24]; // stack - 0x2f8
  let mut v46: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x470
  let mut v47: *mut *mut *mut *mut *mut *mut i64; // stack - 0x248 | x1 | x9
  let mut v48: [u8; 24]; // stack - 0x328
  let mut v49: [u8; 16]; // q0 | stack - 0x410 | stack - 0x428
  let mut v50: bool; // tmpzr | w22 | zr
  let mut v51: i32; // stack - 0x3c0 | w0 | w22 | w23 | w26
  let mut v52: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e0 | stack - 0x228 | stack - 0x3e8 | stack - 0x4a8 | stack - 0x548 | stack - 0x588 | x0 | x19 | x20 | x21 | x22 | x25 | x26 | x8 | x9
  let mut v53: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x120 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1d8 | stack - 0x1e8 | stack - 0x228 | stack - 0x260 | stack - 0x268 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x458 | stack - 0x4a8 | stack - 0x4b0 | stack - 0x4e0 | stack - 0x4f0 | stack - 0x530 | stack - 0x550 | stack - 0x588 | x0 | x1 | x10 | x13 | x19 | x21 | x22 | x23 | x24 | x25 | x26 | x8 | x9
  let mut v54: i64; // stack - 0x3d0 | stack - 0x590 | x0 | x1 | x10 | x20 | x21 | x8 | x9
  let mut v55: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x118 | stack - 0x228 | x0 | x26
  let mut v56: i64; // stack - 0x560 | x1 | x10 | x8 | x9
  let mut v57: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x2e0 | stack - 0x3c8 | stack - 0x3d8 | stack - 0x3e8 | stack - 0x518 | stack - 0x578 | x0 | x1 | x19 | x20 | x21 | x24 | x25 | x8 | x9
  let mut v58: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x120 | stack - 0x1d8 | stack - 0x258 | stack - 0x260 | stack - 0x2d8 | stack - 0x530 | stack - 0x558 | x1 | x22 | x25 | x26 | x27 | x8 | x9
  let mut v59: u64; // stack - 0x4c0 | stack - 0x4c8 | stack - 0x568 | x1 | x21 | x25 | x3
  let mut v60: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b0 | stack - 0x1c0 | stack - 0x1d8 | x10 | x21 | x24 | x8
  let mut v61: i64; // stack + 0x8 | stack - 0x490 | stack - 0x4f0 | stack - 0x518 | stack - 0x528 | x1 | x19 | x20 | x21 | x8
  let mut v62: [u8; 8]; // stack - 0x3f0 | x19
  let mut v63: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1c8 | stack - 0x3e8 | stack - 0x418 | stack - 0x4b0 | stack - 0x4d8 | stack - 0x538 | x0 | x1 | x20 | x21 | x22 | x24 | x26 | x28
  let mut v64: *mut *mut *mut *mut *mut *mut i64; // stack - 0x1a8 | stack - 0x290 | x20 | x21
  let mut v65: bool; // tmpzr | w21 | w22 | zr
  let mut v66: u64; // stack + 0x0 | stack - 0x298 | stack - 0x4c8 | stack - 0x560 | stack - 0x568 | x0 | x2 | x21 | x23 | x26 | x27
  let mut v67: i64; // stack - 0x3d0 | stack - 0x460 | stack - 0x498 | stack - 0x550 | x0 | x1 | x10 | x21 | x23 | x24 | x28 | x8 | x9
  let mut v68: *mut u64; // x21 | x22 | x25 | x27
  let mut v69: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x1e8 | stack - 0x218 | stack - 0x230 | stack - 0x2e0 | stack - 0x3c8 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x4a8 | stack - 0x4f0 | x1 | x20 | x22 | x23 | x26 | x8
  let mut v70: *mut *mut *mut *mut *mut *mut i64; // stack - 0x1a8 | stack - 0x210 | stack - 0x220 | stack - 0x290 | stack - 0x3b0 | x21 | x24 | x27
  let mut v71: u64; // x0 | x22 | x26
  let mut v72: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x228 | stack - 0x578 | x23
  let mut v73: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x228 | stack - 0x570 | x0 | x8
  let mut v74: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x258 | stack - 0x268 | stack - 0x530 | stack - 0x558 | x10 | x8 | x9
  let mut v75: *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x448 | stack - 0x518 | x28 | x8 | x9
  let mut v76: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d8 | stack - 0x500 | x3 | x8
  let mut v77: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3e8 | stack - 0x4f8 | x2 | x8 | x9
  let mut v78: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x4e0 | stack - 0x4f0 | x19 | x26 | x8
  let mut v79: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x4d8 | x22 | x9
  let mut v80: u64; // stack - 0x4c8 | stack - 0x560 | x0 | x21 | x23
  let mut v81: u64; // stack - 0x4c0 | stack - 0x568 | x1 | x20 | x25
  let mut v82: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e8 | stack - 0x4b0 | x0 | x13 | x24 | x8
  let mut v83: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1e8 | stack - 0x4a8 | x19 | x22 | x23 | x9
  let mut v84: i64; // stack - 0x1e8 | stack - 0x498 | x0 | x8 | x9
  let mut v85: i64; // stack - 0x490 | x20 | x8 | x9
  let mut v86: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3e8 | stack - 0x468 | stack - 0x588 | x25 | x26 | x8 | x9
  let mut v87: i64; // stack - 0x460 | stack - 0x550 | x10 | x23 | x28
  let mut v88: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x3e8 | stack - 0x450 | x20
  let mut v89: u8; // stack - 0x448 | w8
  let mut v90: [u8; 7]; // stack - 0x447
  let mut v91: u8; // stack - 0x440
  let mut v92: [u8; 7]; // stack - 0x43f
  let mut v93: u8; // stack - 0x438
  let mut v94: [u8; 7]; // stack - 0x437
  let mut v95: u8; // stack - 0x430
  let mut v96: [u8; 7]; // stack - 0x42f
  let mut v97: u8; // stack - 0x428
  let mut v98: [u8; 7]; // stack - 0x427
  let mut v99: u8; // stack - 0x420 | w9
  let mut v100: u8; // stack - 0x41f | w8
  let mut v101: u8; // stack - 0x3b6 | stack - 0x41e | w10
  let mut v102: [u8; 5]; // stack - 0x41d
  let mut v103: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x260 | stack - 0x400 | stack - 0x418 | x21 | x24 | x8 | x9
  let mut v104: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x260 | stack - 0x400 | x8 | x9
  let mut v105: [u8; 7]; // stack - 0x3df
  let mut v106: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1d0 | stack - 0x1d8 | stack - 0x3c8 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | stack - 0x578 | x1 | x20 | x8 | x9
  let mut v107: u8; // stack - 0x3d0
  let mut v108: [u8; 7]; // stack - 0x3cf
  let mut v109: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x3c8 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x3e8 | x20 | x21 | x25
  let mut v110: i32; // stack - 0x3c0 | w22 | w26
  let mut v111: u32; // stack - 0x3bc
  let mut v112: u64; // q1 | stack - 0x1b0 | stack - 0x3b8
  let mut v113: *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x1a8 | stack - 0x3b0 | w10
  let mut v114: *mut *mut *mut *mut *mut *mut i64; // q1 | stack - 0x1a0 | stack - 0x3a8
  let mut v115: u64; // d0 | stack - 0x198 | stack - 0x3a0
  let mut v116: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x190 | stack - 0x398
  let mut v117: u64; // q0 | stack - 0x180 | stack - 0x388
  let mut v118: [u8; 16]; // q2 | stack - 0x178 | stack - 0x380
  let mut v119: u64; // d1 | stack - 0x168 | stack - 0x370
  let mut v120: u64; // q1 | stack - 0x160 | stack - 0x368
  let mut v121: u64; // d0 | stack - 0x158 | stack - 0x360
  let mut v122: u64; // q0 | stack - 0x150 | stack - 0x358
  let mut v123: u64; // d0 | stack - 0x148 | stack - 0x350
  let mut v124: u64; // q0 | stack - 0x140 | stack - 0x348
  let mut v125: u64; // d2 | stack - 0x138 | stack - 0x340
  let mut v126: u64; // q2 | stack - 0x130 | stack - 0x338
  let mut v127: u64; // stack - 0x128 | stack - 0x330 | x8
  let mut v128: u64; // q0 | stack - 0x298 | stack - 0x308 | stack - 0x438
  let mut v129: *mut *mut *mut *mut *mut *mut i64; // stack - 0x290 | stack - 0x300 | stack - 0x430 | x8
  let mut v130: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x2d8 | x21 | x26
  let mut v131: u8; // stack - 0x2d0 | w8
  let mut v132: [u8; 7]; // stack - 0x2cf
  let mut v133: u8; // stack - 0x2c8
  let mut v134: [u8; 7]; // stack - 0x2c7
  let mut v135: u8; // stack - 0x2c0
  let mut v136: [u8; 7]; // stack - 0x2bf
  let mut v137: u8; // stack - 0x2b8
  let mut v138: [u8; 7]; // stack - 0x2b7
  let mut v139: u8; // stack - 0x2b0
  let mut v140: [u8; 7]; // stack - 0x2af
  let mut v141: u16; // stack - 0x2a8 | w10 | w8
  let mut v142: u8; // stack - 0x2a6 | w9
  let mut v143: *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x290 | stack - 0xff | x21 | x24 | x8
  let mut v144: [u8; 7]; // stack - 0x288 | stack - 0x2b7
  let mut v145: u8; // stack - 0x281 | stack - 0x2b0
  let mut v146: [u8; 7]; // stack - 0x280 | stack - 0x2af
  let mut v147: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x268 | stack - 0x530 | x10 | x20 | x8 | x9
  let mut v148: *mut *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x260 | x25 | x27 | x8
  let mut v149: [u8; 7]; // stack - 0x258 | stack - 0x42f
  let mut v150: u8; // stack - 0x251 | stack - 0x428
  let mut v151: [u8; 7]; // stack - 0x250 | stack - 0x427
  let mut v152: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x120 | stack - 0x240
  let mut v153: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x238
  let mut v154: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x228 | stack - 0x548 | stack - 0x570 | x0 | x21 | x23 | x26 | x8
  let mut v155: *mut *mut *mut *mut *mut *mut i64; // stack - 0x220 | stack - 0x518 | x27 | x9
  let mut v156: *mut *mut *mut *mut *mut *mut i64; // stack - 0x210 | x10 | x21 | x8
  let mut v157: i64; // stack - 0x200 | x8
  let mut v158: i64; // stack - 0x1f0 | x8
  let mut v159: u8; // stack - 0x1e6
  let mut v160: [u8; 5]; // stack - 0x1e5
  let mut v161: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x1b8 | stack - 0x1c0 | stack - 0x1d0 | stack - 0x1e0 | stack - 0x550 | stack - 0x570 | x0 | x20 | x21 | x23 | x24 | x26 | x8 | x9
  let mut v162: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | ram 0x106fed5e8 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x260 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x508 | x0 | x19 | x20 | x22 | x25 | x8
  let mut v163: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x1c8 | stack - 0x3d0
  let mut v164: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | q0 | ram 0x106fe7020 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x500 | x19 | x24 | x25 | x3 | x8
  let mut v165: [u8; 16]; // q0 | q1 | ram 0x106fe7028 | stack - 0x10f | stack - 0x110 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1d8 | x20
  let mut v166: *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x1a8 | w10 | x8
  let mut v167: *mut *mut *mut *mut *mut *mut i64; // d0 | q1 | ram 0x1091fbaa0 | stack - 0x1a0 | x9
  let mut v168: u64; // d0 | stack - 0x198
  let mut v169: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x190 | x9
  let mut v170: *mut *mut *mut *mut *mut *mut *mut i64; // d0 | stack - 0x188 | x8
  let mut v171: u64; // q0 | stack - 0x180
  let mut v172: [u8; 16]; // q2 | stack - 0x178
  let mut v173: u64; // d1 | stack - 0x168
  let mut v174: u64; // q1 | stack - 0x160
  let mut v175: u64; // d0 | stack - 0x158
  let mut v176: u64; // q0 | stack - 0x150
  let mut v177: u64; // d0 | stack - 0x148
  let mut v178: u64; // q0 | stack - 0x140
  let mut v179: u64; // d2 | stack - 0x138
  let mut v180: u64; // q2 | stack - 0x130
  let mut v181: u64; // stack - 0x128 | x8
  let mut v182: u8; // stack - 0x110 | stack - 0x2d0 | w8
  let mut v183: [u8; 7]; // stack - 0x10f | stack - 0x2cf
  let mut v184: u8; // stack - 0x108 | stack - 0x2c8
  let mut v185: [u8; 7]; // stack - 0x107 | stack - 0x2c7
  let mut v186: u8; // stack - 0x100 | stack - 0x2c0
  let mut v187: [u8; 7]; // stack - 0x2bf | stack - 0xff
  let mut v188: u8; // stack - 0x2b8 | stack - 0xf8
  let mut v189: [u8; 7]; // stack - 0x288 | stack - 0x2b7 | stack - 0xf7
  let mut v190: u8; // stack - 0x281 | stack - 0x2b0 | stack - 0xf0
  let mut v191: [u8; 7]; // stack - 0x280 | stack - 0x2af | stack - 0xef
  let mut v192: u16; // stack - 0x2a8 | stack - 0xe8 | w10
  let mut v193: u8; // stack - 0x2a6 | stack - 0xe6 | w9
  let mut v194: u64; // stack - 0xc0
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v23,a0,a1,0x1091f07c7,7);
  if a4 != 0 { // branch-flip
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v24,a4,a5);
  }
  else {
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v24,a2,a3,__gitHEADETagNoneSome_,4);
  }
  v59 = v81;
  v66 = v80;
  v63 = v79;
  v53 = v78;
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v25,v80,v81,0x1091f07b0,0x17);
  v52 = v154;
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&mut v26,v154,v155);
  v61 = CONCAT53(v160,CONCAT12(v159,v26));
  if v61 != -1 { // branch-flip
    v57 = v28;
    v69 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
    __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(&mut v26,v53,v63);
    v67 = CONCAT53(v160,CONCAT12(v159,v26));
    if v67 != -1 { // branch-flip
      v76 = v28;
      v77 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
    }
    else if (2 <= (v161 as u64 & 3) - 2 && (v161 as u64 & 3 != 0)) {
      v27 = (v161 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
      v8[0] = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v27);
    }
    v160 = 0;
    v159 = 0;
    v26 = 0;
    v161 = v57 as *mut *const ();
    v28 = v69;
    v162 = v57;
    v163 = core::ptr::null_mut__;
    v164 = v57;
    v165[8] = 1;
    v165._0_8_ = 0xa0000000a;
    v166 = (v166 as u64 & 0xffffffffffff0000) as *mut *mut *mut *mut *mut *mut i64;
    loop {
      v57 = v28;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v8,&mut v28);
      v70 = v166;
      if v8._0_8_ != 1 {
        if v166 as u64 & 0x100 == 0 {
          v166._0_2_ = CONCAT11(1,v166 as u8);
          v57 = CONCAT53(v160,CONCAT12(v159,v26)) as *mut *mut *mut *mut *mut *mut *mut i64;
          if (v70 as u64 & 1 != 0 || (v161 as *mut *mut *mut *mut *mut *mut *mut i64 != v57)) {
            v56 = v161 as i64 - v57 as i64;
            v1 = (v28 as i64 + v57 as i64) as *mut u8;
            /* kuna: unstructured goto to label_105e3f88c */ panic!("kuna: unstructured goto to label_105e3f88c");
          }
        }
        v71 = 0;
        break;
      }
      v54 = CONCAT53(v160,CONCAT12(v159,v26));
      v56 = CONCAT71(v105,v36) - v54;
      v1 = (v57 as i64 + v54) as *mut u8;
      v160 = ((v105 as [u8; 7]) >> 0x10) as [u8; 5];
      v159 = ((v105 as [u8; 7]) >> 8) as u8;
      v26 = CONCAT71(v105,v36) as u16;
// label_105e3f88c:
      if (v56 != 0 && (v1[v56 + -1] == b'\n')) {
        v54 = v56 + -1;
        if v54 != 0 { // branch-flip
          if v1[v56 + -2] == b'\r' {
            v54 = v56 + -2;
          }
          v56 = v54;
        }
        else {
          v56 = v54;
        }
      }
      v7._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs3D23YHuNlAj_7deltadb(v1,v56);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v29,SUB168(v7._0_16_,0),SUB168(v7._0_16_,8));
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v30,v53,v63);
      v58 = v130;
      v2 = v29;
      v57 = v88 as *mut *mut *mut *mut *mut *mut *mut i64;
      if (((v130 == v88 as *mut *mut *mut *mut *mut *mut *mut i64 && (v141 as u8 == v99)) && (v141._1_1_ == 0x2)) && ((v100 == 0x2 && (memcmp(v29,v30,v130 as u64) == 0)))) {
        v71 = 1;
        break;
      }
      if v131 != 0xff {
        v41[7] = v133;
        v41._0_7_ = v132;
        v41[0xf] = v135;
        v41._8_7_ = v134;
        v143 = CONCAT17(v137,v136) as *mut *mut *mut *mut *mut *mut i64;
        v144 = v138;
        v146 = v140;
        v145 = v139;
      }
      v184 = SUB161(v41._0_16_,7);
      v183 = SUB167(v41._0_16_,0);
      v186 = SUB161(v41._0_16_,0xf);
      v185 = SUB167(v41._0_16_,8);
      v31 = v2;
      v32 = v58 as *mut *const ();
      v182 = v131;
      v188 = ((v143 as u64) >> 0x38) as u8;
      v187 = SUB87(v143,0);
      v189 = v144;
      v191 = v146;
      v190 = v145;
      v192 = v141;
      v193 = v142;
      if v89 != 0xff {
        v39 = CONCAT17(v91,v90) as *mut *mut *mut *mut *mut *mut *mut i64;
        v147 = CONCAT17(v93,v92) as *mut *mut *mut *mut *mut *mut *mut i64;
        v148 = CONCAT17(v95,v94) as *mut *mut *mut *mut *mut *mut *mut i64;
        v149 = v96;
        v151 = v98;
        v150 = v97;
      }
      v27 = v57;
      v8._0_8_ = v30 as [u8; 8];
      v36 = v89;
      v5._8_8_ = v147 as u64;
      v5._0_8_ = v39 as u64;
      v107 = ((v147 as u64) >> 0x38) as u8;
      v106 = SUB168(v5._0_16_,7);
      v105 = SUB87(v39,0);
      v109 = CONCAT71(v149,((v148 as u64) >> 0x38) as u8) as *mut *mut *mut *mut *mut *mut *mut i64;
      v108 = SUB87(v148,0);
      v111 = ((v151 as [u8; 7]) >> 0x18) as u32;
      v110 = CONCAT71(v151,v150) as i32;
      v112._0_3_ = CONCAT12(v101,CONCAT11(v100,v99));
      v71 = __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECs3D23YHuNlAj_7deltadb(&mut v31,v8);
      if v71 & 1 != 0 {
        break;
      }
      if v67 != -1 {
        __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(v8,SUB168(v7._0_16_,0),SUB168(v7._0_16_,8));
        v62 = v8._0_8_;
        v57 = v27;
        if v8._0_8_ != 0xffffffffffffffff { // branch-flip
          v51 = __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v27,CONCAT71(v105,v36),v77,v76);
          if v62 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v62,1);
          }
          if v51 != 0 {
            v71 = 1;
            /* kuna: unstructured goto to label_105e3fc98 */ panic!("kuna: unstructured goto to label_105e3fc98");
          }
        }
        else if (2 <= (v27 as u64 & 3) - 2 && (v27 as u64 & 3 != 0)) {
          v32 = (v27 as i64 - 1) as *mut *mut *mut *mut *mut *mut *mut i64;
          v31 = CONCAT71(v31._1_7_,3) as *mut *mut *mut *mut *mut *mut *mut i64;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v32);
        }
      }
      if !(v166 as u64 & 0x100 == 0) {
        break;
      }
    }
    if v67 != -1 {
// label_105e3fc98:
      if v67 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v67,1);
      }
    }
    if v61 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v61,1);
    }
    if v25 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v25,1);
    }
    if v71 & 1 != 0 {
      __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository17run_in_common_dir(&mut v26,v66,v59,0x10993db30,4);
      v61 = CONCAT53(v160,CONCAT12(v159,v26));
      v53 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
      if v61 != -1 {
        if v61 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v161,v61,1);
        }
        v53 = core::ptr::null_mut__;
      }
      if a4 != 0 {
        if v53 == core::ptr::null_mut__ {
          v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository25ensure_git_dir_configured(a2,a3,a4,a5) as *mut *mut *mut *mut *mut *mut *mut i64;
        }
      }
      /* kuna: unstructured goto to label_105e41c2c */ panic!("kuna: unstructured goto to label_105e41c2c");
    }
  }
  else {
    if (2 <= (v161 as u64 & 3) - 2 && (v161 as u64 & 3 != 0)) {
      v27 = (v161 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
      v8[0] = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v27);
    }
    if v25 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v25,1);
    }
  }
  __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository17run_in_common_dir(v8,a0,a1,0x10993d038,1);
  v62 = v8._0_8_;
  v53 = v27;
  if v8._0_8_ == 0xffffffffffffffff {
    /* kuna: unstructured goto to label_105e41c2c */ panic!("kuna: unstructured goto to label_105e41c2c");
  }
  v161 = CONCAT71(v105,v36) as *mut *mut *mut *mut *mut *mut *mut i64;
  v160 = 0;
  v159 = 0;
  v26 = 0;
  v28 = v27;
  v163 = core::ptr::null_mut__;
  v165[8] = 1;
  v165._0_8_ = 0xa0000000a;
  v166 = (v166 as u64 & 0xffffffffffff0000) as *mut *mut *mut *mut *mut *mut i64;
  v162 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
  v164 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapNtNtNtB20_3str4iter5LinesNvYeNtNtB6_6borrow7ToOwned8to_ownedEE9from_iterCs3D23YHuNlAj_7deltadb(&mut v33,&mut v26);
  if v62 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v62,1);
  }
  v53 = v83;
  v61 = v83 as i64 * 0x18;
  v63 = a1;
  if v83 <= (0x555555555555555 as *mut *mut *mut *mut *mut *mut *mut i64) {
    /* kuna: unstructured goto to label_105e3fbd0 */ panic!("kuna: unstructured goto to label_105e3fbd0");
  }
  v66 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v66,v61);
    v63 = a1;
// label_105e3fbd0:
    a1 = v82;
    if v61 == 0 {
      v52 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
      /* kuna: unstructured goto to label_105e3fca4 */ panic!("kuna: unstructured goto to label_105e3fca4");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v66 = 8;
    v52 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v61,8) as *mut *mut *mut *mut *mut *mut *mut i64;
    if !(v52 == core::ptr::null_mut__) {
      break;
    }
  }
  if v53 != core::ptr::null_mut__ {
    v67 = 0;
    v69 = v53;
    loop {
      if v61 - v67 == 0 {
        break;
      }
      v69 = (v69 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
      v57 = &mut a1[3];
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26,a1);
      v7[2] = v159;
      v7._0_2_ = v26;
      v7._3_5_ = v160;
      v7._8_8_ = v161 as u64;
      *((v52 as i64 + v67) as *mut [u8; 16]) = v7._0_16_;
      *(((v52 as i64 + v67) as *mut [u8; 16])[1] as *mut *mut *mut *mut *mut *mut *mut *mut i64) = v28;
      v67 += 0x18;
      a1 = v57;
      if !(v69 != core::ptr::null_mut__) {
        break;
      }
    }
  }
// label_105e3fca4:
  v61 = a9;
  v66 = a8;
  v160 = ((v53 as u64) >> 0x18) as [u8; 5];
  v159 = ((v53 as u64) >> 0x10) as u8;
  v26 = SUB82(v53,0);
  v28 = v53;
  v161 = v52 as *mut *const ();
  __RNvNtCs3D23YHuNlAj_7deltadb3git21select_default_remote(v8,&mut v26);
  if v8._0_8_ != 0xfffffffffffffffe { // branch-flip
    v76 = CONCAT71(v105,v36) as *mut *mut *mut *mut *mut *mut *mut i64;
    v77 = v27;
    v62 = v8._0_8_;
  }
  else {
    v29 = v27;
    if 2 <= dat_109a3e0f8 {
      v30 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut i64;
      v88 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v31 = core::ptr::null_mut__;
      v166 = 0xc as *mut *mut *mut *mut *mut *mut i64;
      v169 = &mut v30 as *mut *mut *mut *mut *mut *mut *mut i64;
      v168 = 0x1091f082d;
      v160 = 0;
      v159 = 0;
      v26 = 0;
      v161 = 0x1091df9d3 as *mut *const ();
      v28 = dat_106fed5e0;
      v162 = dat_106fed5e8;
      v163 = _crates_deltadb_src_git_rs_;
      v164 = dat_106fe7020;
      v165._8_8_ = 0x1091df9d3;
      v165._0_8_ = dat_106fe7028;
      v167 = dat_1091fbaa0;
      v170 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut i64;
      v171 = 0x10994cbb0;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v34,&mut v26);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v29);
    v62 = -1 as [u8; 8];
  }
  v67 = v83 as i64 * 0x18;
  v53 = v82;
  loop {
    if v67 == 0 {
      v35 = core::ptr::null_mut__;
      v84 = 8;
      v85 = 0;
      /* kuna: unstructured goto to label_105e3ff80 */ panic!("kuna: unstructured goto to label_105e3ff80");
    }
    if v53[2] != 0x5 as *mut *mut *mut *mut *mut *mut i64 {
      break;
    }
    v52 = &mut v53[1];
    v53 = &mut v53[3];
    v67 -= 0x18;
    if !(*(*v52 as *mut i32) == 0x61636f6c && *((*v52 as i64 + 4) as *mut u8) == b'l') {
      break;
    }
  }
  __RNvNtCs3D23YHuNlAj_7deltadb3git21git_directory_command(&mut v26,a0,v63);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,0x1091dee60,6);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,___null_remote___failed_to_read_source_remote_configurationGIT_DEFAULT_REF_FORMATfiles__separate_git_dirfailed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,6);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,0x1091dee66,0xc);
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,__remote___failed_to_read_source_remote_configurationGIT_DEFAULT_REF_FORMATfiles__separate_git_dirfailed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,9);
  __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(v8,&mut v26);
  v19 = v111;
  v18 = v108;
  v17 = v107;
  v16 = v105;
  v15 = v36;
  v7._0_16_ = v8._0_16_;
  v12 = v8._0_8_;
  v52 = v27;
  if v8._0_8_ != 0xffffffffffffffff { // branch-flip
    v51 = v110;
    v57 = v109;
    v69 = v106;
    v53 = CONCAT71(v105,v36) as *mut *mut *mut *mut *mut *mut *mut i64;
    v67 = CONCAT71(v108,v107);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(&mut v26);
    if v51 != 0 {
      v160 = ((v8 as u64) >> 0x18) as [u8; 5];
      v159 = ((v8 as u64) >> 0x10) as u8;
      v26 = SUB82(v8,0);
      v161 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v8._0_8_ = a0 as [u8; 8];
      v27 = v63;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v42,0x109436f34,&mut v26);
      v8._0_16_ = v7._0_16_;
      v36 = v15;
      v105 = v16;
      v106 = v69;
      v107 = v17;
      v108 = v18;
      v109 = v57;
      v110 = v51;
      v111 = v19;
      __RINvMs_NtCs3D23YHuNlAj_7deltadb3gitNtB5_15GitCommandError11from_outputNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(&mut v26,v42,v8);
      v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb3git15GitCommandErrorE4fromB1n_(&mut v26) as *mut *mut *mut *mut *mut *mut *mut i64;
      /* kuna: unstructured goto to label_105e400d0 */ panic!("kuna: unstructured goto to label_105e400d0");
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v26,v52,v53);
    v162 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
    if CONCAT53(v160,CONCAT12(v159,v26)) == 1 {
      v160 = SUB165(v7._0_16_,3);
      v159 = SUB161(v7._0_16_,2);
      v26 = SUB162(v7._0_16_,0);
      v161 = v52 as *mut *const ();
      v163 = v28 as *mut u8;
      v28 = v53;
      v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string13FromUtf8ErrorE4fromCs3D23YHuNlAj_7deltadb(&mut v26) as *mut *mut *mut *mut *mut *mut *mut i64;
// label_105e4089c:
      if v69 != core::ptr::null_mut__ {
        v66 = 1;
// label_105e400cc:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v69,v66);
      }
      /* kuna: unstructured goto to label_105e400d0 */ panic!("kuna: unstructured goto to label_105e400d0");
    }
    v30 = core::ptr::null_mut__;
    v160 = ((&mut v30 as u64) >> 0x18) as [u8; 5];
    v159 = ((&mut v30 as u64) >> 0x10) as u8;
    v26 = SUB82(&mut v30,0);
    v161 = core::ptr::null_mut__;
    v162 = v52;
    v164 = core::ptr::null_mut__;
    v165._8_8_ = 0;
    v165._0_8_ = v53 as u64;
    v166 = CONCAT71(v166._1_7_,1) as *mut *mut *mut *mut *mut *mut i64;
    v167 = (v167 as u64 & 0xffffffffffff0000) as *mut *mut *mut *mut *mut *mut i64;
    v28 = v53;
    v163 = v53 as *mut u8;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTReBV_EEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1s_3map3MapINtNtNtB1w_3str4iter15SplitTerminatorcENCNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB3j_18LocalGitRepository21add_worktree_blockings0_0EINtNtB1w_6result6ResultNtNtB1w_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterB3l_(&mut v31,&mut v26);
    v53 = v30;
    if v30 != core::ptr::null_mut__ {
      if v31 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,(v31 as i64) << 5,8);
      }
// label_105e3ffec:
      if v12 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v12,1);
      }
      /* kuna: unstructured goto to label_105e4089c */ panic!("kuna: unstructured goto to label_105e4089c");
    }
    v53 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
    if v31 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
      /* kuna: unstructured goto to label_105e3ffec */ panic!("kuna: unstructured goto to label_105e3ffec");
    }
    v106 = (v32 as i64 + CONCAT71(v183,v182) * 4 * 8) as *mut *mut *mut *mut *mut *mut *mut i64;
    v27 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
    v8._0_8_ = v32 as [u8; 8];
    v105 = ((v31 as u64) >> 8) as [u8; 7];
    v36 = v31 as u8;
    v108 = ((&mut v33 as u64) >> 8) as [u8; 7];
    v107 = SUB81(&mut v33,0);
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtNtB6_6string6StringB12_EEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB22_6filter6FilterINtNtB4_9into_iter8IntoIterTReB3A_EENCNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB3Q_18LocalGitRepository21add_worktree_blockings1_0ENCB3K_s2_0EE9from_iterB3S_(&mut v35,v8);
    if v12 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v12,1);
    }
    if v69 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v69,1);
    }
// label_105e3ff80:
    v31 = core::ptr::null_mut__;
    v161 = &mut v82[v83 as i64 * 3] as *mut *mut *mut *mut *mut *mut *mut i64;
    v160 = ((v82 as u64) >> 0x18) as [u8; 5];
    v159 = ((v82 as u64) >> 0x10) as u8;
    v26 = SUB82(v82,0);
    v28 = &mut v35;
    v164 = &mut v31 as *mut *mut *mut *mut *mut *mut *mut i64;
    v162 = a0;
    v163 = v63 as *mut u8;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtB6_6string6StringIBL_BV_EB1g_EEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1U_3map3MapINtNtB1U_6filter6FilterIB31_INtNtNtB1Y_5slice4iter4IterBV_ENCNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB45_18LocalGitRepository21add_worktree_blockings3_0ENCB3Z_s4_0ENCB3Z_s5_0EINtNtB1Y_6result6ResultNtNtB1Y_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterB47_(v8,&mut v26);
    v53 = v31;
    if v31 != core::ptr::null_mut__ {
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtB7_6string6StringIBw_BG_EB11_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v8);
      if v8._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v8._0_8_ as i64 * 0x48,8);
      }
// label_105e40068:
      if v85 != 0 {
        v68 = (v84 + 0x20) as *mut u64;
        v61 = v85;
        loop {
          if v68[-4] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68[-3],v68[-4],1);
          }
          if v68[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v68,v68[-1],1);
          }
          v68 = &mut v68[6];
          v61 -= 1;
          if !(v61 != 0) {
            break;
          }
        }
      }
      if v35 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105e400d0 */ panic!("kuna: unstructured goto to label_105e400d0");
      }
      v69 = (v35 as i64 * 0x30) as *mut *mut *mut *mut *mut *mut *mut i64;
      v66 = 8;
      v67 = v84;
      /* kuna: unstructured goto to label_105e400cc */ panic!("kuna: unstructured goto to label_105e400cc");
    }
    v12 = v8._0_8_;
    v52 = v27;
    v53 = v27;
    if v8._0_8_ == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_105e40068 */ panic!("kuna: unstructured goto to label_105e40068");
    }
    v67 = CONCAT71(v105,v36);
    v46 = v8._0_8_ as *mut *mut *mut *mut *mut *mut *mut i64;
    v86 = v27;
    v56 = *a6;
    v87 = v67;
    if v56 != -2 { // branch-flip
      __RNvNtCs3D23YHuNlAj_7deltadb3git21git_directory_command(&mut v26,a0,v63);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,0x1091df26e,0xc);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,___sort_refnamerefs_headsrefs_remotesrefs_tagsfailed_to_list_refs_in_source_repository__pack_refs_with__sorted_n_,0xe);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,___format___refname____objectname____symref___no_pagerFailed_to_run_git_check_ref_format___branchgit_merge_base_without_shallow_boundaries__porcelainFailed_to_run_git_push__is_shallow_repositoryFailed_to_check_whether_git_repository_is_shallow__unshallow_,0x2b);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,_refs_headsrefs_remotesrefs_tagsfailed_to_list_refs_in_source_repository__pack_refs_with__sorted_n_,10);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,_refs_remotesrefs_tagsfailed_to_list_refs_in_source_repository__pack_refs_with__sorted_n_,0xc);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v26,_refs_tagsfailed_to_list_refs_in_source_repository__pack_refs_with__sorted_n_,9);
      __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(v8,&mut v26);
      v19 = v111;
      v18 = v108;
      v17 = v107;
      v16 = v105;
      v15 = v36;
      v7._0_16_ = v8._0_16_;
      v13 = v8._0_8_;
      v53 = v27;
      if v8._0_8_ != 0xffffffffffffffff { // branch-flip
        v51 = v110;
        v2 = v109;
        v57 = v106;
        v69 = CONCAT71(v105,v36) as *mut *mut *mut *mut *mut *mut *mut i64;
        v54 = CONCAT71(v108,v107);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(&mut v26);
        if v51 != 0 { // branch-flip
          v160 = ((v8 as u64) >> 0x18) as [u8; 5];
          v159 = ((v8 as u64) >> 0x10) as u8;
          v26 = SUB82(v8,0);
          v161 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v8._0_8_ = a0 as [u8; 8];
          v27 = v63;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v47,0x109437088,&mut v26);
          v8._0_16_ = v7._0_16_;
          v36 = v15;
          v105 = v16;
          v106 = v57;
          v107 = v17;
          v108 = v18;
          v109 = v2;
          v110 = v51;
          v111 = v19;
          __RINvMs_NtCs3D23YHuNlAj_7deltadb3gitNtB5_15GitCommandError11from_outputNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(&mut v26,&mut v47,v8);
          v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb3git15GitCommandErrorE4fromB1n_(&mut v26) as *mut *mut *mut *mut *mut *mut *mut i64;
        }
        else {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v73 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v73 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          *v73 = s_1091f0b46._107_8_ as *mut *mut *mut *mut *mut *mut i64;
          v73[1] = CONCAT71(s_1091f0b46._116_7_,s_1091f0b46[0x73]) as *mut *mut *mut *mut *mut *mut i64;
          v3[7] = s_1091f0b46[0x7b];
          v3[8] = s_1091f0b46[0x7c];
          v3[9] = s_1091f0b46[0x7d];
          v3[10] = s_1091f0b46[0x7e];
          v3[0xb] = s_1091f0b46[0x7f];
          v3[0xc] = s_1091f0b46[0x80];
          v3[0xd] = s_1091f0b46[0x81];
          v3[0xe] = s_1091f0b46[0x82];
          v3[0xf] = s_1091f0b46[0x83];
          v3[0] = s_1091f0b46[0x74];
          v3[1] = s_1091f0b46[0x75];
          v3[2] = s_1091f0b46[0x76];
          v3[3] = s_1091f0b46[0x77];
          v3[4] = s_1091f0b46[0x78];
          v3[5] = s_1091f0b46[0x79];
          v3[6] = s_1091f0b46[0x7a];
          *((v73 as i64 + 9) as *mut [u8; 16]) = v3._0_16_;
          v25 = 0x19 as *mut *mut *mut *mut *mut *mut *mut i64;
          v154 = v73;
          v155 = 0x19 as *mut *mut *mut *mut *mut *mut i64;
          v41._0_16_ = ZEXT816(1) << 0x40;
          v143 = core::ptr::null_mut__;
          v39 = core::ptr::null_mut__;
          v147 = 0x8 as *mut *const ();
          v148 = core::ptr::null_mut__;
          __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v26,v53,v69);
          v2 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
          if CONCAT53(v160,CONCAT12(v159,v26)) != 1 {
            v11._8_8_ = 0;
            v11._0_8_ = v69 as u64;
            v8._0_16_ = v11._0_16_ << 0x40;
            v105 = SUB167(v7._0_16_,9);
            v36 = SUB161(v7._0_16_,8);
            v111 = 10;
            v110 = 10;
            v75 = 0x19 as *mut *mut *mut *mut *mut *mut i64;
            v108 = 0;
            v107 = 0;
            v112 = CONCAT71(v112._1_7_,1);
            v113 = (v113 as u64 & 0xffffffffffff0000) as *mut *mut *mut *mut *mut *mut i64;
            v106 = v69;
            v109 = v69;
            loop {
              v4 = CONCAT71(v105,v36);
              __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v26,&mut v36);
              v70 = v113;
              v14 = v8._0_8_;
              if CONCAT53(v160,CONCAT12(v159,v26)) != 1 { // branch-flip
                if v113 as u64 & 0x100 != 0 {
                  break;
                }
                v113._0_2_ = CONCAT11(1,v113 as u8);
                if (v70 as u64 & 1 == 0 && (v27 as [u8; 8] == v8._0_8_)) {
                  break;
                }
                v4 = CONCAT71(v105,v36);
                v161 = (v27 as i64 - v8._0_8_ as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
              }
              else {
                v161 = (v28 as i64 - v8._0_8_ as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
                v8._0_8_ = v28 as [u8; 8];
              }
              v69 = (v4 + v14 as i64) as *mut *mut *mut *mut *mut *mut *mut i64;
              if v161 as *mut *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                if ((v69 as i64 + v161 as i64) as *mut u8)[-1] == b'\n' {
                  v2 = (v161 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v2 != core::ptr::null_mut__ { // branch-flip
                    if ((v69 as i64 + v161 as i64) as *mut u8)[-2] == b'\r' {
                      v2 = (v161 as i64 + -2) as *mut *mut *mut *mut *mut *mut *mut i64;
                    }
                    v161 = v2 as *mut *const ();
                  }
                  else {
                    v161 = v2 as *mut *const ();
                  }
                }
              }
              v160 = 0;
              v159 = 0;
              v26 = 0;
              v163 = core::ptr::null_mut__;
              v165[8] = 1;
              v165._0_8_ = 0x2000000020;
              v166 = CONCAT62(v166._2_6_,1) as *mut *mut *mut *mut *mut *mut i64;
              v28 = v69;
              v162 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
              v164 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
              __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v31,&mut v28);
              if v31 as u64 & 1 != 0 {
                v58 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                v2 = v28;
                v4 = CONCAT53(v160,CONCAT12(v159,v26));
                v160 = ((v183 as [u8; 7]) >> 0x10) as [u8; 5];
                v159 = ((v183 as [u8; 7]) >> 8) as u8;
                v26 = CONCAT71(v183,v182) as u16;
                if v166 as u64 & 0x100 == 0 {
                  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v31,&mut v28);
                  v70 = v166;
                  v60 = v28;
                  if v31 != 0x1 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                    if v166 as u64 & 0x100 == 0 {
                      v166._0_2_ = CONCAT11(1,v166 as u8);
                      v2 = CONCAT53(v160,CONCAT12(v159,v26)) as *mut *mut *mut *mut *mut *mut *mut i64;
                      if (v70 as u64 & 1 != 0 || (v161 as *mut *mut *mut *mut *mut *mut *mut i64 != v2)) {
                        v157 = v161 as i64 - v2 as i64;
                        v37 = (v28 as i64 + v2 as i64) as *mut *mut *mut *mut *mut *mut i64;
                        /* kuna: unstructured goto to label_105e40464 */ panic!("kuna: unstructured goto to label_105e40464");
                      }
                    }
                  }
                  else {
                    v6 = CONCAT53(v160,CONCAT12(v159,v26));
                    v157 = v32 as i64 - v6;
                    v37 = (v2 as i64 + v6) as *mut *mut *mut *mut *mut *mut i64;
                    v160 = ((v183 as [u8; 7]) >> 0x10) as [u8; 5];
                    v159 = ((v183 as [u8; 7]) >> 8) as u8;
                    v26 = CONCAT71(v183,v182) as u16;
// label_105e40464:
                    v156 = (v58 as i64 - v4) as *mut *mut *mut *mut *mut *mut i64;
                    v38 = (v69 as i64 + v4) as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v166 as u64 & 0x100 == 0 {
                      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v31,&mut v28);
                      v64 = v166;
                      v70 = v156;
                      v69 = v38;
                      if v31 != 0x1 as *mut *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                        if v166 as u64 & 0x100 == 0 {
                          v166._0_2_ = CONCAT11(1,v166 as u8);
                          v2 = CONCAT53(v160,CONCAT12(v159,v26)) as *mut *mut *mut *mut *mut *mut *mut i64;
                          if (v64 as u64 & 1 != 0 || (v161 as *mut *mut *mut *mut *mut *mut *mut i64 != v2)) {
                            v64 = (v161 as i64 - v2 as i64) as *mut *mut *mut *mut *mut *mut i64;
                            v1 = (v28 as i64 + v2 as i64) as *mut u8;
                            /* kuna: unstructured goto to label_105e40794 */ panic!("kuna: unstructured goto to label_105e40794");
                          }
                        }
                      }
                      else {
                        v4 = CONCAT53(v160,CONCAT12(v159,v26));
                        v64 = (v32 as i64 - v4) as *mut *mut *mut *mut *mut *mut i64;
                        v1 = (v60 as i64 + v4) as *mut u8;
                        v160 = ((v183 as [u8; 7]) >> 0x10) as [u8; 5];
                        v159 = ((v183 as [u8; 7]) >> 8) as u8;
                        v26 = CONCAT71(v183,v182) as u16;
// label_105e40794:
                        if v64 != core::ptr::null_mut__ {
                          __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(&mut v31,v156,0,1,1);
                          v2 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                          if v31 as u64 & 1 != 0 { // branch-flip
                            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v32,CONCAT71(v183,v182));
                          }
                          else {
                            v9 = CONCAT71(v183,v182) as *mut *mut *mut *mut *mut *mut i64;
                            if v70 != core::ptr::null_mut__ {
                              memcpy(v9,v69,v70 as u64);
                            }
                            __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(&mut v31,v64,0,1,1);
                            v69 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                            if v31 as u64 & 1 == 0 {
                              v10 = CONCAT71(v183,v182) as *mut *mut *mut *mut *mut *mut i64;
                              memcpy(v10,v1,v64 as u64);
                              v58 = v148;
                              if v148 == v39 {
                                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTNtNtB7_6string6StringBN_EE8grow_oneCs4hXyCRhz8PL_8data_url(&mut v39);
                              }
                              v60 = (v147 as i64 + v58 as i64 * 6 * 8) as *mut *mut *mut *mut *mut *mut *mut i64;
                              *v60 = v2 as *mut *mut *mut *mut *mut *mut i64;
                              v60[1] = v9;
                              v60[2] = v70;
                              v60[3] = v69 as *mut *mut *mut *mut *mut *mut i64;
                              v60[4] = v10;
                              v60[5] = v64;
                              v148 = (v58 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
                              /* kuna: unstructured goto to label_105e40320 */ panic!("kuna: unstructured goto to label_105e40320");
                            }
                          }
                          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v69,CONCAT71(v183,v182));
                          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_commit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,0x2b,0x10993da98); // return-dupe
                          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19);
                        }
                      }
                    }
                    v31 = &mut v37;
                    v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                    v183 = ((&mut v38 as u64) >> 8) as [u8; 7];
                    v182 = &mut v38 as u8;
                    v185 = 0x1062ff8;
                    v184 = 0x4c;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v29,0x109437081,&mut v31);
                    v2 = v130;
                    v69 = v29;
                    v71 = CONCAT71(v132,v131);
                    if v71 <= ((v25 as i64 - v75 as i64) as u64) { // branch-flip
                      if v71 != 0 {
                        /* kuna: unstructured goto to label_105e404dc */ panic!("kuna: unstructured goto to label_105e404dc");
                      }
                    }
                    else {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&mut v25,v75,v71,1,1);
                      v73 = v154;
                      v75 = v155;
// label_105e404dc:
                      memcpy((v73 as i64 + v75 as i64) as *mut u8,v2,v71);
                    }
                    v75 = (v75 as i64 + v71) as *mut *mut *mut *mut *mut *mut i64;
                    v155 = v75;
                    if v69 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v69,1);
                    }
                    if ((0xb as *mut *mut *mut *mut *mut *mut i64) <= v156 && (*v38 == 0x6165682f73666572 as *mut *mut *mut *mut *mut *mut i64 && *((v38 as i64 + 3) as *mut i64) == 0x2f73646165682f73)) {
                      v40 = (v38 as i64 + 0xb) as *mut u8;
                      v31 = &mut v37;
                      v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                      v183 = ((&mut v40 as u64) >> 8) as [u8; 7];
                      v182 = &mut v40 as u8;
                      v185 = 0x1062ff8;
                      v184 = 0x4c;
                      v158 = v156 as i64 + -0xb;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v29,0x109437081,&mut v31);
                      v2 = v130;
                      v69 = v29;
                      v71 = CONCAT71(v132,v131);
                      if v71 <= ((v41._0_8_ - v143 as i64) as u64) { // branch-flip
                        v70 = v143;
                        if v71 != 0 {
                          /* kuna: unstructured goto to label_105e4071c */ panic!("kuna: unstructured goto to label_105e4071c");
                        }
                      }
                      else {
                        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(v41,v143,v71,1,1);
// label_105e4071c:
                        v70 = v143;
                        memcpy((v41._8_8_ + v143 as i64) as *mut (),v2,v71);
                      }
                      v143 = (v70 as i64 + v71) as *mut *mut *mut *mut *mut *mut i64;
                      if v69 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v69,1);
                      }
                    }
                  }
                }
              }
// label_105e40320:
              if !(v113 as u64 & 0x100 == 0) {
                break;
              }
            }
            if v13 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v13,1);
            }
            v53 = v154;
            v69 = v25;
            v44 = v41._0_8_ as *mut *mut *mut *mut *mut *mut i64;
            v128 = v41._8_8_;
            v129 = v143;
            v49._8_8_ = v147 as u64;
            v49._0_8_ = v39 as u64;
            v104 = v148;
            if v57 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v57,1);
            }
            if v69 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
              v92 = ((v44 as u64) >> 8) as [u8; 7];
              v91 = SUB81(v44,0);
              v94 = ((v128 as u64) >> 8) as [u8; 7];
              v93 = v128 as u8;
              v102 = SUB165(v49._0_16_,0xb);
              v101 = SUB161(v49._0_16_,10);
              v100 = SUB161(v49._0_16_,9);
              v99 = SUB161(v49._0_16_,8);
              v98 = SUB167(v49._0_16_,1);
              v97 = SUB161(v49._0_16_,0);
              v103 = v104;
              v30 = v69;
              v88 = v53 as *mut *const ();
              v72 = v53;
              v96 = ((v129 as u64) >> 8) as [u8; 7];
              v95 = SUB81(v129,0);
              v90 = ((v75 as u64) >> 8) as [u8; 7];
              v89 = v75 as u8;
              /* kuna: unstructured goto to label_105e40958 */ panic!("kuna: unstructured goto to label_105e40958");
            }
            /* kuna: unstructured goto to label_105e40c8c */ panic!("kuna: unstructured goto to label_105e40c8c");
          }
          v160 = SUB165(v7._0_16_,3);
          v159 = SUB161(v7._0_16_,2);
          v26 = SUB162(v7._0_16_,0);
          v161 = v53 as *mut *const ();
          v163 = v28 as *mut u8;
          v162 = v2;
          v28 = v69;
          v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string13FromUtf8ErrorE4fromCs3D23YHuNlAj_7deltadb(&mut v26) as *mut *mut *mut *mut *mut *mut *mut i64;
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtB7_6string6StringBG_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v39);
          if v39 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v147,v39 as i64 * 0x30,8);
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,0x19,1);
          if v57 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105e40c8c */ panic!("kuna: unstructured goto to label_105e40c8c");
          }
          v66 = 1;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v57,v66); // crossjump-dupe
        }
      }
      else {
        v53 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v27,_failed_to_list_refs_in_source_repository__pack_refs_with__sorted_n_,0x28) as *mut *mut *mut *mut *mut *mut *mut i64;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(&mut v26);
      }
// label_105e40c8c:
      v50 = 1;
// label_105e40f6c:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtB7_6string6StringIBw_BG_EB11_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v46);
      if v12 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v12 as i64 * 0x48,8);
      }
    }
    else {
      v69 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
      v30 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
// label_105e40958:
      if ((__RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository28path_has_content_to_preserve(a2,a3) & 1 != 0 && (v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository15move_path_aside(a2,a3) as *mut *mut *mut *mut *mut *mut *mut i64, v53 != core::ptr::null_mut__)) || ((a4 != 0 && ((__RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository28path_has_content_to_preserve(a4,a5) & 1 != 0 && (v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository15move_path_aside(a4,a5) as *mut *mut *mut *mut *mut *mut *mut i64, v53 != core::ptr::null_mut__)))))) {
// label_105e41118:
        if v69 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
          if v69 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v69,1);
          }
          if CONCAT71(v92,v91) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v94,v93),CONCAT71(v92,v91),1);
          }
          v54 = CONCAT53(v102,CONCAT12(v101,CONCAT11(v100,v99)));
          if v103 != core::ptr::null_mut__ {
            v68 = (v54 + 0x20) as *mut u64;
            v63 = v103;
            loop {
              if v68[-4] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68[-3],v68[-4],1);
              }
              if v68[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v68,v68[-1],1);
              }
              v68 = &mut v68[6];
              v63 = (v63 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
              if !(v63 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          if CONCAT71(v98,v97) != 0 {
            v57 = (CONCAT71(v98,v97) * 0x30) as *mut *mut *mut *mut *mut *mut *mut i64;
            v66 = 8;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v57,v66);
          }
        }
        /* kuna: unstructured goto to label_105e40c8c */ panic!("kuna: unstructured goto to label_105e40c8c");
      }
      v26 = 0x1ff;
      v159 = 1;
      if __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&mut v26,a2,a3) != 0 {
        v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb() as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_105e41118 */ panic!("kuna: unstructured goto to label_105e41118");
      }
      if dat_1099f7548 != 0 {
        v31 = 0x1099f7548 as *mut *mut *mut *mut *mut *mut *mut i64;
        v160 = ((&mut v31 as u64) >> 0x18) as [u8; 5];
        v159 = ((&mut v31 as u64) >> 0x10) as u8;
        v26 = SUB82(&mut v31,0);
        __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(0x1099f7548,1,&mut v26,0x10993c0d8,0x10993c100);
      }
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v26,dat_1099f7558,dat_1099f7560);
      v31 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i64;
      v32 = core::ptr::null_mut__;
      v189 = 0;
      v188 = 0;
      v194 = 0;
      __RINvMsi_NtCs82bWklYMk3w_3std7processNtB6_7Command4argsINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlattenINtNtBZ_6option8IntoIterARej2_EEB2b_ECs3D23YHuNlAj_7deltadb(&mut v26,&mut v31);
      v121 = v175;
      v122 = v176;
      v123 = v177;
      v124 = v178;
      v125 = v179;
      v126 = v180;
      v127 = v181;
      v43 = v170;
      v117 = v171;
      v118._0_16_ = v172._0_16_;
      v119 = v173;
      v120 = v174;
      v108 = ((v163 as u64) >> 8) as [u8; 7];
      v107 = SUB81(v163,0);
      v109 = v164;
      v111 = SUB164(v165._0_16_,4);
      v110 = SUB164(v165._0_16_,0);
      v112 = v165._8_8_;
      v113 = v166;
      v114 = v167;
      v115 = v168;
      v116 = v169;
      v8[2] = v159;
      v8._0_2_ = v26;
      v8._3_5_ = v160;
      v27 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
      v106 = v162;
      v105 = ((v28 as u64) >> 8) as [u8; 7];
      v36 = v28 as u8;
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(v8,a2,a3);
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v43,_GIT_DEFAULT_REF_FORMATfiles__separate_git_dirfailed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,0x16,_files__separate_git_dirfailed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,5);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,_initgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,___quietFailed_to_run_git_rev_parse_m_pFailed_to_run_git_commit_tree__allFailed_to_run_git_merge_basegit_merge_basesymbolic_ref__shortFailed_to_run_git_symbolic_reffailed_to_parse_git_rev_list___count_outputfetch_refspecs_requires_at_least_one_refspecFailed_to_run_git_fetchinit_defaultBranchFailed_to_read_git_init_defaultBranch__format___refname____objectname____symref___no_pagerFailed_to_run_git_check_ref_format___branchgit_merge_base_without_shallow_boundaries__porcelainFailed_to_run_git_push__is_shallow_repositoryFailed_to_check_whether_git_repository_is_shallow__unshallow_,7);
      if a4 != 0 {
        v7._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(a4,a5);
        if SUB168(v7._0_16_,0) == 0 {
// label_105e40bb8:
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,___separate_git_dirfailed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,0x12);
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,a4,a5);
          /* kuna: unstructured goto to label_105e40bdc */ panic!("kuna: unstructured goto to label_105e40bdc");
        }
        v26 = 0x1ff;
        v159 = 1;
        if __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&mut v26,SUB168(v7._0_16_,0),SUB168(v7._0_16_,8)) == 0 {
          /* kuna: unstructured goto to label_105e40bb8 */ panic!("kuna: unstructured goto to label_105e40bb8");
        }
        v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb() as *mut *mut *mut *mut *mut *mut *mut i64;
// label_105e411c0:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v8);
        /* kuna: unstructured goto to label_105e41118 */ panic!("kuna: unstructured goto to label_105e41118");
      }
// label_105e40bdc:
      __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command6output(&mut v26,v8);
      v2 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
      v57 = CONCAT53(v160,CONCAT12(v159,v26)) as *mut *mut *mut *mut *mut *mut *mut i64;
      if v57 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        v53 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v161,_failed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,0x2c) as *mut *mut *mut *mut *mut *mut *mut i64;
        /* kuna: unstructured goto to label_105e411c0 */ panic!("kuna: unstructured goto to label_105e411c0");
      }
      v59 = v80;
      v134 = ((v162 as u64) >> 8) as [u8; 7];
      v133 = SUB81(v162,0);
      v132 = ((v28 as u64) >> 8) as [u8; 7];
      v131 = v28 as u8;
      v138 = ((v164 as u64) >> 8) as [u8; 7];
      v137 = SUB81(v164,0);
      v136 = ((v163 as u64) >> 8) as [u8; 7];
      v135 = SUB81(v163,0);
      v140 = SUB167(v165._0_16_,1);
      v139 = SUB161(v165._0_16_,0);
      v130 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
      v29 = v57; // branch-flip
      if SUB164(v165._0_16_,0) != 0 {
        v160 = ((&mut v31 as u64) >> 0x18) as [u8; 5];
        v159 = ((&mut v31 as u64) >> 0x10) as u8;
        v26 = SUB82(&mut v31,0);
        v161 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v31 = a2 as *mut *mut *mut *mut *mut *mut *mut i64;
        v32 = a3 as *mut *const ();
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v48,0x109436f25,&mut v26);
        v31 = v29;
        v32 = v130 as *mut *const ();
        v185 = v134;
        v184 = v133;
        v183 = v132;
        v182 = v131;
        v189 = v138;
        v188 = v137;
        v187 = v136;
        v186 = v135;
        v191 = v140;
        v190 = v139;
        __RINvMs_NtCs3D23YHuNlAj_7deltadb3gitNtB5_15GitCommandError11from_outputNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(&mut v26,v48,&mut v31);
        v53 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb3git15GitCommandErrorE4fromB1n_(&mut v26) as *mut *mut *mut *mut *mut *mut *mut i64;
        v65 = 1;
        v50 = 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v8);
      }
      else {
        __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository17run_in_common_dir(&mut v26,v80,v81,0x10993db30,4);
        v54 = CONCAT53(v160,CONCAT12(v159,v26));
        if v54 != -1 { // branch-flip
          if v54 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v161,v54,1);
          }
// label_105e40c98:
          if (a4 != 0 && (v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository25ensure_git_dir_configured(a2,a3,a4,a5) as *mut *mut *mut *mut *mut *mut *mut i64, v53 != core::ptr::null_mut__)) {
            /* kuna: unstructured goto to label_105e40cb8 */ panic!("kuna: unstructured goto to label_105e40cb8");
          }
          __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v44,v59,v81,0x1091f07b0,0x17);
          v31 = v78;
          v32 = v79 as *mut *const ();
          v160 = ((&mut v31 as u64) >> 0x18) as [u8; 5];
          v159 = ((&mut v31 as u64) >> 0x10) as u8;
          v26 = SUB82(&mut v31,0);
          v161 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v45,0x10935a902,&mut v26);
          v53 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtNtBD_2io5error5ErrorEINtB5_7ContextuB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB2S_18LocalGitRepository21add_worktree_blockings6_0EB2U_(__RINvNtCs82bWklYMk3w_3std2fs5writeRNtNtB4_4path7PathBufNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&mut v44,v45),&mut v44) as *mut *mut *mut *mut *mut *mut *mut i64;
          if v53 != core::ptr::null_mut__ { // branch-flip
            v65 = 1;
            v50 = 1;
          }
          else {
            if v56 != -2 { // branch-flip
              __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtNtCs3D23YHuNlAj_7deltadb3git9CommitOidNtB5_12SpecToString14spec_to_stringBC_(&mut v31,&mut a6[3]);
              v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository17copy_shallow_file(a0,v63,v59,v81) as *mut *mut *mut *mut *mut *mut *mut i64;
              v58 = v31;
              if v53 == core::ptr::null_mut__ {
                v55 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                v60 = CONCAT71(v183,v182) as *mut *mut *mut *mut *mut *mut *mut i64;
                v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository31mark_shallow_if_parents_missing(v59,v81,v32,v60,v66,*((v61 + 0x98) as *mut u64)) as *mut *mut *mut *mut *mut *mut *mut i64;
                v58 = v31;
                if v53 == core::ptr::null_mut__ {
                  if v69 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_commit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,0x2b,0x10993da98);
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19);
                  }
                  v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository18copy_refs_blocking(&mut v30,a2,a3,v59,v81) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v58 = v31;
                  if v53 == core::ptr::null_mut__ {
                    if v56 != -1 { // branch-flip
                      v41._0_8_ = a6 as u64;
                      v39 = v41 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v147 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10936289f,&mut v39);
                      v58 = v28;
                      v22 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v61 = CONCAT53(v160,CONCAT12(v159,v26));
                      v160 = 0x109;
                      v159 = 0x1d;
                      v26 = 0xf655;
                      v161 = 0xa as *mut *const ();
                      v28 = v22;
                      v162 = v58;
                      v163 = v55 as *mut u8;
                      v164 = v60;
                      v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,3) as *mut *mut *mut *mut *mut *mut *mut i64;
                      if v53 == core::ptr::null_mut__ {
                        v160 = 0x109;
                        v159 = 0x1d;
                        v26 = 0xf7fa;
                        v161 = 0xc as *mut *const ();
                        v28 = 0x106fed404 as *mut *mut *mut *mut *mut *mut *mut i64;
                        v162 = 0x4 as *mut *mut *mut *mut *mut *mut *mut i64;
                        v163 = v22 as *mut u8;
                        v164 = v58;
                        v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,3) as *mut *mut *mut *mut *mut *mut *mut i64;
                        if v53 == core::ptr::null_mut__ {
                          if v61 != 0 {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v61,1);
                          }
                          /* kuna: unstructured goto to label_105e41b64 */ panic!("kuna: unstructured goto to label_105e41b64");
                        }
                      }
                      v58 = v31;
                      if v61 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v61,1);
                        v58 = v31;
                      }
                    }
                    else {
                      v160 = 0x109;
                      v159 = 0x1d;
                      v26 = 0xf655;
                      v161 = 0xa as *mut *const ();
                      v28 = 0x1091f0921 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v162 = 0xa as *mut *mut *mut *mut *mut *mut *mut i64;
                      v163 = _HEADETagNoneSome_;
                      v164 = 0x4 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v165._8_8_ = v60 as u64;
                      v165._0_8_ = v55 as u64;
                      v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,4) as *mut *mut *mut *mut *mut *mut *mut i64;
                      v58 = v31;
                      if v53 == core::ptr::null_mut__ {
// label_105e41b64:
                        if a7 & 1 != 0 { // branch-flip
                          v66 = 0x10993dae0;
                          v59 = 2;
                        }
                        else {
                          v66 = 0x10993dab0;
                          v59 = 3;
                        }
                        v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,v66,v59) as *mut *mut *mut *mut *mut *mut *mut i64;
                        v58 = v31;
                        if v53 == core::ptr::null_mut__ {
                          if v31 != core::ptr::null_mut__ {
                            /* kuna: unstructured goto to label_105e411ec */ panic!("kuna: unstructured goto to label_105e411ec");
                          }
                          /* kuna: unstructured goto to label_105e411f4 */ panic!("kuna: unstructured goto to label_105e411f4");
                        }
                      }
                    }
                  }
                }
              }
              v55 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
              v31 = v58;
              v32 = v55 as *mut *const ();
              if v58 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v58,1); // crossjump-dupe
              }
            }
            else {
              v39 = &mut a6[1] as *mut *mut *mut *mut *mut *mut *mut i64;
              v31 = &mut v39 as *mut *mut *mut *mut *mut *mut *mut i64;
              v32 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x10936289f,&mut v31);
              v164 = v28;
              v55 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
              v58 = CONCAT53(v160,CONCAT12(v159,v26)) as *mut *mut *mut *mut *mut *mut *mut i64;
              v160 = 0x109;
              v159 = 0x1d;
              v26 = 0xf7fa;
              v161 = 0xc as *mut *const ();
              v28 = 0x106fed404 as *mut *mut *mut *mut *mut *mut *mut i64;
              v162 = 0x4 as *mut *mut *mut *mut *mut *mut *mut i64;
              v163 = v55 as *mut u8;
              v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,3) as *mut *mut *mut *mut *mut *mut *mut i64;
              if (v53 == core::ptr::null_mut__ && (v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository28write_copy_baseline_blocking(v59,v81,1,0) as *mut *mut *mut *mut *mut *mut *mut i64, v53 == core::ptr::null_mut__)) {
                if v58 != core::ptr::null_mut__ {
// label_105e411ec:
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v58,1);
                }
// label_105e411f4:
                if v85 != 0 {
                  v61 = v85 * 0x30;
                  v68 = (v84 + 0x28) as *mut u64;
                  loop {
                    v165._0_16_ = *(&mut v68[-4] as *mut [u8; 16]);
                    v166 = v68[-1] as *mut *mut *mut *mut *mut *mut i64;
                    v167 = *v68 as *mut *mut *mut *mut *mut *mut i64;
                    v160 = 0x109;
                    v159 = 0x1d;
                    v26 = 0xee60;
                    v161 = 0x6 as *mut *const ();
                    v28 = 0x1091f0936 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v162 = 0x7 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v163 = ___addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_;
                    v164 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,5) as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v53 != core::ptr::null_mut__ {
                      v65 = 1;
                      /* kuna: unstructured goto to label_105e41874 */ panic!("kuna: unstructured goto to label_105e41874");
                    }
                    v68 = &mut v68[6];
                    v61 -= 0x30;
                    if !(v61 != 0) {
                      break;
                    }
                  }
                }
                v39 = v52;
                v147 = v52 as *mut *const ();
                v58 = &mut v52[v67 * 9];
                v148 = v12 as *mut *mut *mut *mut *mut *mut *mut i64;
                v150 = ((v58 as u64) >> 0x38) as u8;
                v149 = SUB87(v58,0);
                if v67 != 0 {
                  v53 = v52;
                  loop {
                    v74 = &mut v53[9];
                    v31 = v53[1] as *mut *mut *mut *mut *mut *mut *mut i64;
                    v32 = v53[2] as *mut *mut *mut *mut *mut *mut *mut i64;
                    v7._0_16_ = *(&mut v53[3] as *mut [u8; 16]);
                    v185 = SUB167(v7._0_16_,9);
                    v184 = SUB161(v7._0_16_,8);
                    v183 = SUB167(v7._0_16_,1);
                    v182 = SUB161(v7._0_16_,0);
                    v187 = ((v53[5] as u64) >> 8) as [u8; 7];
                    v186 = SUB81(v53[5],0);
                    if *v53 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
                      /* kuna: unstructured goto to label_105e41644 */ panic!("kuna: unstructured goto to label_105e41644");
                    }
                    v25 = v53[3] as *mut *mut *mut *mut *mut *mut *mut i64;
                    v154 = v53[4] as *mut *mut *mut *mut *mut *mut *mut i64;
                    v155 = v53[5];
                    v41._0_16_ = *(&mut v53[6] as *mut [u8; 16]);
                    v143 = v53[8];
                    v49._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
                    v49._0_8_ = &mut v47 as u64;
                    v47 = *v53;
                    v152 = v31;
                    v153 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x109436f03,v49);
                    v60 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v70 = v155;
                    v61 = CONCAT53(v160,CONCAT12(v159,v26));
                    if v155 != core::ptr::null_mut__ {
                      v22 = v28;
                      v55 = v154;
                      v166 = v154[1];
                      v167 = v154[2];
                      v160 = 0x109;
                      v159 = 0x1d;
                      v26 = 0xee60;
                      v161 = 0x6 as *mut *const ();
                      v28 = 0x1091f0936 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v162 = 0x7 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v163 = ___replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_;
                      v164 = 0xd as *mut *mut *mut *mut *mut *mut *mut i64;
                      v165._8_8_ = v22 as u64;
                      v165._0_8_ = v60 as u64;
                      v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,5) as *mut *mut *mut *mut *mut *mut *mut i64;
                      if v53 == core::ptr::null_mut__ {
                        v67 = v70 as i64 * 0x18 + -0x18;
                        if v67 != 0 {
                          v55 = &mut v55[5];
                          loop {
                            v166 = v55[-1];
                            v167 = *v55;
                            v160 = 0x109;
                            v159 = 0x1d;
                            v26 = 0xee60;
                            v161 = 0x6 as *mut *const ();
                            v28 = 0x1091f0936 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v162 = 0x7 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v163 = ___addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_;
                            v164 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,5) as *mut *mut *mut *mut *mut *mut *mut i64;
                            if v53 != core::ptr::null_mut__ {
                              /* kuna: unstructured goto to label_105e417c0 */ panic!("kuna: unstructured goto to label_105e417c0");
                            }
                            v55 = &mut v55[3];
                            v67 -= 0x18;
                            if !(v67 != 0) {
                              break;
                            }
                          }
                        }
                        /* kuna: unstructured goto to label_105e4142c */ panic!("kuna: unstructured goto to label_105e4142c");
                      }
// label_105e417c0:
                      v147 = v74 as *mut *const ();
// label_105e417f4:
                      if v61 != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v61,1);
                      }
                      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v41);
                      if v41._0_8_ as *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41._8_8_,v41._0_8_ * 0x18,8);
                      }
                      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v25);
                      if v25 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v154,v25 as i64 * 0x18,8);
                      }
                      if v47 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v152,v47,1);
                      }
                      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtB9_6string6StringINtB7_3VecBX_EB1i_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v39);
                      v65 = 0;
// label_105e41874:
                      v50 = 1;
                      /* kuna: unstructured goto to label_105e40e88 */ panic!("kuna: unstructured goto to label_105e40e88");
                    }
// label_105e4142c:
                    v49._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
                    v49._0_8_ = &mut v47 as u64;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v26,0x109436f12,v49);
                    v22 = v28;
                    v55 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v67 = CONCAT53(v160,CONCAT12(v159,v26));
                    v161 = (v84 + v85 * 0x30) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v160 = ((v84 as u64) >> 0x18) as [u8; 5];
                    v159 = ((v84 as u64) >> 0x10) as u8;
                    v26 = v84 as u16;
                    v71 = __RINvXs2J_NtNtCs8Mbv00yxnRz_4core5slice4iterINtB7_4IterTNtNtCshxvaOLs88l5_5alloc6string6StringBR_EENtNtNtNtBb_4iter6traits8iterator8Iterator3anyNCNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB2p_18LocalGitRepository21add_worktree_blockings7_0EB2r_(&mut v26,v55,v28);
                    v64 = v143;
                    if (v71 & 1 != 0 || (v143 != ((v70 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut *mut *mut i64)) {
// label_105e414c0:
                      if v64 != core::ptr::null_mut__ {
                        v66 = v41._8_8_;
                        v166 = *((v41._8_8_ + 8) as *mut *mut *mut *mut *mut *mut *mut i64);
                        v167 = *((v41._8_8_ + 0x10) as *mut *mut *mut *mut *mut *mut *mut i64);
                        v160 = 0x109;
                        v159 = 0x1d;
                        v26 = 0xee60;
                        v161 = 0x6 as *mut *const ();
                        v28 = 0x1091f0936 as *mut *mut *mut *mut *mut *mut *mut i64;
                        v162 = 0x7 as *mut *mut *mut *mut *mut *mut *mut i64;
                        v163 = ___replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_;
                        v164 = 0xd as *mut *mut *mut *mut *mut *mut *mut i64;
                        v165._8_8_ = v22 as u64;
                        v165._0_8_ = v55 as u64;
                        v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,5) as *mut *mut *mut *mut *mut *mut *mut i64;
                        if v53 != core::ptr::null_mut__ {
// label_105e417d0:
                          v147 = v74 as *mut *const ();
                          if v67 != 0 {
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v67,1);
                          }
                          /* kuna: unstructured goto to label_105e417f4 */ panic!("kuna: unstructured goto to label_105e417f4");
                        }
                        v54 = v64 as i64 * 0x18 + -0x18;
                        if v54 != 0 {
                          v68 = (v66 + 0x28) as *mut u64;
                          loop {
                            v166 = v68[-1] as *mut *mut *mut *mut *mut *mut i64;
                            v167 = *v68 as *mut *mut *mut *mut *mut *mut i64;
                            v160 = 0x109;
                            v159 = 0x1d;
                            v26 = 0xee60;
                            v161 = 0x6 as *mut *const ();
                            v28 = 0x1091f0936 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v162 = 0x7 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v163 = ___addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_;
                            v164 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
                            v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,5) as *mut *mut *mut *mut *mut *mut *mut i64;
                            if v53 != core::ptr::null_mut__ {
                              /* kuna: unstructured goto to label_105e417d0 */ panic!("kuna: unstructured goto to label_105e417d0");
                            }
                            v68 = &mut v68[3];
                            v54 -= 0x18;
                            if !(v54 != 0) {
                              break;
                            }
                          }
                        }
                      }
                    }
                    else {
                      v53 = v154;
                      if v70 == core::ptr::null_mut__ {
                        v53 = 0x8 as *mut *mut *mut *mut *mut *mut *mut i64;
                      }
                      v71 = __RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCshxvaOLs88l5_5alloc6string6StringINtB5_14SlicePartialEqBC_E17equal_same_lengthCs3D23YHuNlAj_7deltadb(v41._8_8_,v53,v143);
                      if v71 & 1 == 0 {
                        /* kuna: unstructured goto to label_105e414c0 */ panic!("kuna: unstructured goto to label_105e414c0");
                      }
                    }
                    if v67 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v67,1);
                    }
                    if v61 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v61,1);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v41);
                    if v41._0_8_ as *mut *mut *mut *mut *mut *mut i64 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41._8_8_,v41._0_8_ * 0x18,8);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v25);
                    if v25 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v154,v25 as i64 * 0x18,8);
                    }
                    if v47 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v152,v47,1);
                    }
                    v53 = v74;
                    if !(v74 != v58) {
                      break;
                    }
                  }
                  v74 = v58;
// label_105e41644:
                  v147 = v74 as *mut *const ();
                }
                __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtB9_6string6StringINtB7_3VecBX_EB1i_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v39);
                v50 = v62 == 0xffffffffffffffff;
                if !v50 {
                  if v56 == -2 {
                    v61 = 0x18;
                    v67 = 0x10;
// label_105e418e8:
                    v41._8_8_ = *((a6 as i64 + v61) as *mut u64);
                    v41._0_8_ = *((a6 as i64 + v67) as *mut u64);
                    v160 = ((v41 as u64) >> 0x18) as [u8; 5];
                    v159 = ((v41 as u64) >> 0x10) as u8;
                    v26 = SUB82(v41,0);
                    v161 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v31,0x109436ee0,&mut v26);
                    v58 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v162 = CONCAT71(v183,v182) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v160 = 0x109;
                    v159 = 0x1d;
                    v26 = 0xee60;
                    v161 = 0x6 as *mut *const ();
                    v28 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                    v163 = v77 as *mut u8;
                    v164 = v76;
                    v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,3) as *mut *mut *mut *mut *mut *mut *mut i64;
                    if v31 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v31,1);
                    }
                    if v53 == core::ptr::null_mut__ {
                      v160 = ((v41 as u64) >> 0x18) as [u8; 5];
                      v21 = v160;
                      v159 = ((v41 as u64) >> 0x10) as u8;
                      v17 = v159;
                      v26 = SUB82(v41,0);
                      v20 = v26;
                      v161 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v39,0x109436ef2,&mut v26);
                      v53 = v148;
                      v58 = v147 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v161 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                      v26 = v20;
                      v159 = v17;
                      v160 = v21;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v31,0x10936289f,&mut v26);
                      v60 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                      v164 = CONCAT71(v183,v182) as *mut *mut *mut *mut *mut *mut *mut i64;
                      v160 = 0x109;
                      v159 = 0x1d;
                      v26 = 0xee60;
                      v161 = 0x6 as *mut *const ();
                      v28 = v58;
                      v162 = v53;
                      v163 = v32 as *mut u8;
                      v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,3) as *mut *mut *mut *mut *mut *mut *mut i64;
                      if v31 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v31,1);
                      }
                      if v39 != core::ptr::null_mut__ {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v39,1);
                      }
                      if v53 == core::ptr::null_mut__ {
                        /* kuna: unstructured goto to label_105e41a50 */ panic!("kuna: unstructured goto to label_105e41a50");
                      }
                    }
                    if v62 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v62,1);
                    }
                    v65 = 0;
                    v50 = 0;
                    /* kuna: unstructured goto to label_105e40e88 */ panic!("kuna: unstructured goto to label_105e40e88");
                  }
                  if v56 != -1 {
                    v61 = 0x10;
                    v67 = 8;
                    /* kuna: unstructured goto to label_105e418e8 */ panic!("kuna: unstructured goto to label_105e418e8");
                  }
// label_105e41a50:
                  if v62 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v62,1);
                  }
                }
                __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v31,a0,v63);
                v63 = v32 as *mut *mut *mut *mut *mut *mut *mut i64;
                v165._9_7_ = v183;
                v165[8] = v182;
                v160 = 0x109;
                v159 = 0x1d;
                v26 = 0xf75b;
                v161 = 0x6 as *mut *const ();
                v28 = 0x1091f0942 as *mut *mut *mut *mut *mut *mut *mut i64;
                v162 = 0x3 as *mut *mut *mut *mut *mut *mut *mut i64;
                v163 = 0x1091dede9 as *mut u8;
                v164 = 0x5 as *mut *mut *mut *mut *mut *mut *mut i64;
                v165._0_8_ = v32 as u64;
                v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,&mut v26,4) as *mut *mut *mut *mut *mut *mut *mut i64;
                if 1 <= (v31 as i64) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v31,1);
                }
                if v53 != core::ptr::null_mut__ { // branch-flip
                  v65 = 0;
                }
                else {
                  v53 = __RNvMsC_NtCs3D23YHuNlAj_7deltadb3gitNtB5_18LocalGitRepository6run_in(a2,a3,0x10993db00,3) as *mut *mut *mut *mut *mut *mut *mut i64;
                  if v53 == core::ptr::null_mut__ {
                    if v44 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128,v44,1);
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process6OutputECs3D23YHuNlAj_7deltadb(&mut v29);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git18SourceRefsSnapshotEEB11_(&mut v30);
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtB7_6string6StringBG_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v35);
                    if v35 != core::ptr::null_mut__ {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v35 as i64 * 0x30,8);
                    }
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v33);
                    if v33 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v33 * 0x18,8);
                    }
                    v53 = core::ptr::null_mut__;
                    /* kuna: unstructured goto to label_105e41c2c */ panic!("kuna: unstructured goto to label_105e41c2c");
                  }
                  v65 = 0;
                }
                /* kuna: unstructured goto to label_105e40e88 */ panic!("kuna: unstructured goto to label_105e40e88");
              }
              if v58 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v58,1);
              }
            }
            v65 = 1;
            v50 = 1;
          }
// label_105e40e88:
          if v44 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128,v44,1);
          }
        }
        else {
          v53 = v161 as *mut *mut *mut *mut *mut *mut *mut i64;
          if v161 as *mut *mut *mut *mut *mut *mut *mut i64 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105e40c98 */ panic!("kuna: unstructured goto to label_105e40c98");
          }
// label_105e40cb8:
          v65 = 1;
          v50 = 1;
        }
        if v57 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v57,1);
        }
        if CONCAT71(v134,v133) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v136,v135),CONCAT71(v134,v133),1);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(v8);
      }
      if v69 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64 {
        if v69 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v69,1);
        }
        if CONCAT71(v92,v91) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v94,v93),CONCAT71(v92,v91),1);
        }
        v61 = CONCAT53(v102,CONCAT12(v101,CONCAT11(v100,v99)));
        if v103 != core::ptr::null_mut__ {
          v68 = (v61 + 0x20) as *mut u64;
          v63 = v103;
          loop {
            if v68[-4] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68[-3],v68[-4],1);
            }
            if v68[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v68,v68[-1],1);
            }
            v68 = &mut v68[6];
            v63 = (v63 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
            if !(v63 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if CONCAT71(v98,v97) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,CONCAT71(v98,v97) * 0x30,8);
        }
      }
      if v65 {
        /* kuna: unstructured goto to label_105e40f6c */ panic!("kuna: unstructured goto to label_105e40f6c");
      }
    }
    if v85 != 0 {
      v68 = (v84 + 0x20) as *mut u64;
      v61 = v85;
      loop {
        if v68[-4] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68[-3],v68[-4],1);
        }
        if v68[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v68,v68[-1],1);
        }
        v68 = &mut v68[6];
        v61 -= 1;
        if !(v61 != 0) {
          break;
        }
      }
    }
    if v35 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v35 as i64 * 0x30,8);
    }
    v65 = 0;
    if v62 != 0xffffffffffffffff {
      v65 = v50;
    }
    if v65 {
      /* kuna: unstructured goto to label_105e400dc */ panic!("kuna: unstructured goto to label_105e400dc");
    }
  }
  else {
    v53 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(v27,_failed_to_read_source_remote_configurationGIT_DEFAULT_REF_FORMATfiles__separate_git_dirfailed_to_initialize_checkout_Git_repositorycommit_based_worktrees_snapshot_source_refs__no_derefreset__hard__local__addaddremote_local_receivepackgit__c_receive_denyCurrentBranch_updateInstead_receive_pack__replace_allfailed_to_create_temp_git_index_dirindex10064410075512000040000160000_,0x2a) as *mut *mut *mut *mut *mut *mut *mut i64;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs3D23YHuNlAj_7deltadb(&mut v26);
// label_105e400d0:
    if v62 != 0xffffffffffffffff {
// label_105e400dc:
      if v62 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v62,1);
      }
    }
  }
  if v83 != core::ptr::null_mut__ {
    v63 = &mut v82[1];
    v52 = v83;
    loop {
      if v63[-1] != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v63,v63[-1],1);
      }
      v63 = &mut v63[3];
      v52 = (v52 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
      if !(v52 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v33 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v33 * 0x18,8);
  }
// label_105e41c2c:
  if v24 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v24,1);
  }
  if v23 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v23,1);
  }
  return v53;
}