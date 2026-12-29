// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105cd7da4; symbol: __RNvNtCs3D23YHuNlAj_7deltadb8worktree21apply_reset_to_shadow

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb8worktree21apply_reset_to_shadow(mut a0: *mut u64, mut a1: *mut u8, mut a2: *mut i64, mut a3: *mut [u8; 16], mut a4: *mut *const (), mut a5: i64, mut a6: *mut (), mut a7: *mut u64, mut a8: *mut u8) // return-dupe
{
  let mut v1: u64; // stack - 0xc0 | stack - 0xe8 | x9
  let mut v2: u64; // stack - 0x178 | stack - 0x89 | stack - 0xc0 | stack - 0xe8 | x10 | x11 | x8
  let mut v3: bool; // tmp
  let mut v4: u32; // stack - 0x1cc | stack - 0x1d0 | stack - 0xa0 | w8
  let mut v5: u8; // w0 | w10 | w24 | w27 | w9
  let mut v6: u8; // w22
  let mut v7: u32; // w10
  let mut v8: *mut u8; // x11
  let mut v9: [u8; 16]; // q0
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x151 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x1e0 | stack - 0x231 | stack - 0x297 | stack - 0x2a0 | stack - 0x340 | stack - 0x341 | stack - 0xf0 | x1:x0
  let mut v11: [u8; 16]; // q0 | stack - 0x320 | stack - 0x321
  let mut v12: [u8; 7]; // stack - 0x228 | stack - 0x90
  let mut v13: [u8; 7]; // stack - 0x148 | stack - 0x228 | stack - 0x230 | stack - 0x90
  let mut v14: [u8; 16]; // q0 | stack - 0x1d1 | stack - 0x1d7 | stack - 0x1d8 | stack - 0x1d9 | stack - 0x1df | stack - 0x1e0 | stack - 0x298
  let mut v15: [u8; 16]; // q0 | stack - 0x1c1 | stack - 0x1c7 | stack - 0x1c8 | stack - 0x1cc | stack - 0x1d0
  let mut v16: [u8; 16]; // q1 | stack - 0x1c1 | stack - 0x1c7 | stack - 0x1c8 | stack - 0x1cc | stack - 0x1d0 | w8
  let mut v17: [u8; 16]; // q1 | stack - 0x1c1 | stack - 0x1c7 | stack - 0x1c8 | stack - 0x1cc | stack - 0x1d0
  let mut v18: [u8; 16]; // q0 | stack - 0x1b7 | stack - 0x1b8 | stack - 0x1b9 | stack - 0x1bf | stack - 0x1c0 | stack - 0x1c1
  let mut v19: [u8; 16]; // q0 | stack - 0x100 | stack - 0x160 | stack - 0xff
  let mut v20: [u8; 16]; // q1 | stack - 0x150 | stack - 0xef | stack - 0xf0
  let mut v21: [u8; 16]; // q0 | stack - 0x270 | stack - 0xa1 | stack - 0xa7 | stack - 0xa8 | stack - 0xa9 | stack - 0xaf | stack - 0xb0
  let mut v22: [u8; 7]; // stack - 0x158 | stack - 0x238
  let mut v23: [u8; 16]; // q1 | stack - 0x260 | stack - 0x91 | stack - 0x97 | stack - 0x98 | stack - 0x99 | stack - 0x9b | stack - 0x9c | stack - 0xa0
  let mut v24: [u8; 16]; // q0 | stack - 0x1b9 | stack - 0x1c1 | stack - 0x88 | stack - 0x89 | stack - 0x90 | stack - 0x91 | stack - 0x98
  let mut v25: u64; // stack - 0x1f0 | stack - 0x1f8 | stack - 0x208 | x8
  let mut v26: [u8; 16]; // stack - 0x258
  let mut v27: [u8; 6]; // stack - 0x1df | stack - 0xaf
  let mut v28: u8; // stack - 0x1d8 | stack - 0x1e0 | stack - 0xb0
  let mut v29: [u8; 6]; // stack - 0x1d7
  let mut v30: u8; // stack - 0x1d9 | stack - 0xa9
  let mut v31: u16; // stack - 0x9b
  let mut v32: u8; // stack - 0x1c0 | stack - 0x99
  let mut v33: [u8; 9]; // tmp
  let mut v34: u64; // stack - 0x1f0 | stack - 0x200
  let mut v35: u8; // stack - 0x1d8
  let mut v36: u8; // stack - 0x1d1
  let mut v37: u8; // stack - 0x1c8
  let mut v38: [u8; 6]; // stack - 0x1bf | stack - 0x1c7
  let mut v39: u8; // stack - 0x1c1
  let mut v40: [u8; 6]; // stack - 0x1bf | stack - 0x1c7
  let mut v41: u8; // stack - 0x1b9
  let mut v42: u8; // stack - 0x1b8
  let mut v43: [u8; 6]; // stack - 0x1b7
  let mut v44: u8; // stack - 0x1b1
  let mut v45: u8; // stack - 0x1b0
  let mut v46: [u8; 7]; // stack - 0x1af
  let mut v47: u8; // stack - 0x1a8
  let mut v48: [u8; 7]; // stack - 0x1a7
  let mut v49: u64; // stack - 0x1a0 | stack - 0x1f8
  let mut v50: u64; // stack - 0x190 | stack - 0x1f0
  let mut v51: u64; // stack - 0x188 | stack - 0x1a0
  let mut v52: u64; // stack - 0x180 | stack - 0x190
  let mut v53: u8; // stack - 0x170
  let mut v54: [u8; 7]; // stack - 0x158
  let mut v55: u8; // stack - 0x151 | stack - 0xf0
  let mut v56: [u8; 7]; // stack - 0x148
  let mut v57: u8; // stack - 0x141
  let mut v58: [u8; 7]; // stack - 0x140
  let mut v59: u8; // stack - 0x139
  let mut v60: [u8; 7]; // stack - 0x138
  let mut v61: *mut (); // stack - 0x130 | stack - 0x160
  let mut v62: u64; // stack - 0x128 | stack - 0x188
  let mut v63: u64; // stack - 0x120 | stack - 0x180
  let mut v64: u64; // stack - 0x118 | stack - 0x128
  let mut v65: u64; // stack - 0x110 | stack - 0x120
  let mut v66: *mut (); // stack - 0x108 | stack - 0x130
  let mut v67: u8; // stack - 0x100
  let mut v68: [u8; 7]; // stack - 0xff
  let mut v69: u8; // stack - 0xf8
  let mut v70: [u8; 7]; // stack - 0xf7
  let mut v71: u8; // stack - 0xf0
  let mut v72: [u8; 7]; // stack - 0xef
  let mut v73: *mut (); // stack - 0x108 | stack - 0xe0
  let mut v74: i64; // stack - 0x80 | stack - 0xd0
  let mut v75: u64; // stack - 0x118 | stack - 0xc8
  let mut v76: u8; // stack - 0xb0
  let mut v77: [u8; 6]; // stack - 0xaf
  let mut v78: u8; // stack - 0xa9
  let mut v79: u8; // stack - 0xa8
  let mut v80: [u8; 6]; // stack - 0xa7
  let mut v81: u8; // stack - 0xa1
  let mut v82: u32; // stack - 0x1cc | stack - 0xa0
  let mut v83: u8; // stack - 0x9c
  let mut v84: u8; // stack - 0x99
  let mut v85: u8; // stack - 0x98
  let mut v86: [u8; 6]; // stack - 0x97
  let mut v87: u8; // stack - 0x91
  let mut v88: [u8; 7]; // stack - 0x90
  let mut v89: u8; // stack - 0x89
  let mut v90: [u8; 7]; // stack - 0x88
  let mut v91: u8; // stack - 0x81
  let mut v92: i64; // stack - 0x80 | x10 | x8
  let mut v93: *mut (); // stack - 0xe0
  let mut v94: u64; // stack - 0xc0
  let mut v95: u32; // stack - 0xa0
  let mut v96: u64; // stack - 0x110
  let mut v97: u64; // stack - 0xc8
  let mut v98: u8; // stack - 0x1e0 | stack - 0xb0 | w8
  let mut v99: u8; // stack - 0x1e0
  let mut v100: *mut (); // d0 | d1 | stack - 0x108 | stack - 0x160 | stack - 0x1c7 | stack - 0x1d9 | stack - 0x240 | stack - 0xa9 | stack - 0xff | x24 | x8
  let mut v101: u64; // stack - 0x368 | stack - 0x3f8 | x8
  let mut v102: [u8; 7]; // stack - 0x158 | stack - 0x238
  let mut v103: [u8; 17]; // stack - 0x71
  let mut v104: *mut i64; // stack - 0x1d8 | stack - 0x2e8 | x8 | x9
  let mut v105: i64; // d0 | stack - 0x2a0 | x10 | x8
  let mut v106: *mut (); // d1 | stack - 0x160 | stack - 0x1d9 | stack - 0xa9 | stack - 0xe0 | x0 | x19 | x21
  let mut v107: u8; // stack - 0x100 | stack - 0x1d8 | stack - 0x298
  let mut v108: *mut (); // d0 | stack - 0x240 | stack - 0xff | x8
  let mut v109: *mut (); // d0 | stack - 0x108 | x0 | x21
  let mut v110: u64; // stack - 0x140 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x90 | stack - 0xe8 | x10 | x12 | x19 | x8
  let mut v111: u8; // stack - 0x1c8 | stack - 0x231 | stack - 0xf0
  let mut v112: u8; // stack - 0x100
  let mut v113: u64; // stack - 0x210
  let mut v114: [u8; 7]; // stack - 0x158 | stack - 0x238 | stack - 0xf7
  let mut v115: *mut (); // d1 | stack - 0x130 | stack - 0x160 | x8
  let mut v116: [u8; 16]; // q0 | stack - 0x390 | x10 | x9
  let mut v117: [u8; 16]; // d0 | q0 | stack - 0x160 | stack - 0x1e0 | stack - 0x240 | stack - 0x2d0 | stack - 0x3b0 | stack - 0x3b8 | stack - 0xb0 | x26 | x8 | x9
  let mut v118: u8; // stack - 0x1c0
  let mut v119: u8; // stack - 0x100 | stack - 0x1d8 | stack - 0x298 | stack - 0xa8
  let mut v120: u8; // stack - 0x298 | stack - 0xa8 | w9
  let mut v121: i64; // tmp_ldxn | x8
  let mut v122: i32; // w0
  let mut v123: i64; // d0 | d1 | q1 | stack - 0x150 | stack - 0x1d8 | stack - 0xa1 | stack - 0xd8 | tmp_ldxn | x0 | x10 | x20 | x21 | x26 | x27 | x8
  let mut v124: *mut [u8; 16]; // stack - 0x1b0 | stack - 0x1d8 | stack - 0x360 | stack - 0x3d8 | x0 | x11 | x19 | x25 | x8
  let mut v125: *mut u64; // tmp_stxn | x0 | x22 | x24
  let mut v126: *mut (); // d0 | stack - 0x160 | stack - 0x198 | stack - 0xff | x0 | x21 | x8
  let mut v127: *mut i64; // stack - 0x1c8 | x0 | x22 | x23 | x26
  let mut v128: *mut [u8; 16]; // stack - 0x1b0 | stack - 0x1d8 | stack - 0x360 | stack - 0x3d8 | x0 | x11 | x21 | x25 | x8
  let mut v129: u64; // x1
  let mut v130: u32; // stack - 0x1d0 | stack - 0xa0 | w26 | w8
  let mut v131: *mut u64; // stack - 0x3e0 | stack - 0x410 | tmp_stxn | x0 | x1 | x11 | x21 | x22 | x23 | x26 | x28 | x7 | x8 | x9
  let mut v132: *mut u64; // x8
  let mut v133: u64; // d0 | q0 | stack - 0x118 | stack - 0x190 | stack - 0x1c0 | stack - 0x1c7 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x208 | stack - 0x210 | stack - 0x2c8 | stack - 0x2e8 | stack - 0x308 | stack - 0x3b0 | stack - 0x9f | stack - 0xa8 | x24 | x26 | x27 | x8 | x9
  let mut v134: *mut *const (); // pc | stack - 0x3b8 | stack - 0x3e8 | x27 | x8 | x9
  let mut v135: *mut u64; // x8
  let mut v136: *mut u8; // x0 | x21 | x22 | x27 | x28 | x8 | x9
  let mut v137: *mut *const (); // pc | x26 | x8
  let mut v138: *mut u8; // stack - 0x1d8 | stack - 0x3d8 | x0 | x1 | x10 | x13 | x21 | x22 | x28 | x8 | x9
  let mut v139: i64; // q1 | stack - 0x150 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1d1 | stack - 0x3a0 | stack - 0x400 | stack - 0x88 | stack - 0xd8 | tmp_ldxn | x0 | x10 | x19 | x22 | x23 | x26 | x8 | x9
  let mut v140: *mut i64; // stack - 0x158 | stack - 0x1c8 | stack - 0x1e0 | x0 | x1 | x10 | x20 | x22 | x23 | x26 | x8 | x9
  let mut v141: u64; // q0 | stack - 0x1b9 | stack - 0x1c0 | stack - 0x3a0 | stack - 0xc0 | stack - 0xe8 | x10 | x11 | x19 | x21 | x8 | x9
  let mut v142: u8; // stack - 0x170 | stack - 0x1d8 | stack - 0x1d9 | stack - 0x221 | stack - 0xa9 | w10 | w12 | w22 | w8 | w9
  let mut v143: u64; // d0 | q0 | q1 | stack - 0x128 | stack - 0x1a0 | stack - 0x1c0 | stack - 0x1cf | stack - 0x1d7 | stack - 0x1e0 | stack - 0x210 | stack - 0x220 | stack - 0x2d0 | stack - 0x2e0 | stack - 0x300 | stack - 0x3b8 | stack - 0x91 | stack - 0x98 | stack - 0xa7 | stack - 0xb0 | stack - 0xc8 | x10 | x19 | x20 | x25 | x26 | x28 | x8 | x9
  let mut v144: *mut (); // stack - 0x108 | stack - 0x160 | stack - 0x198 | stack - 0x1e0 | stack - 0xe0 | x0 | x10 | x19 | x21 | x24 | x27 | x8 | x9
  let mut v145: *mut [u8; 16]; // stack - 0x1b0 | x11
  let mut v146: u64; // stack - 0x178 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x358 | stack - 0x368 | stack - 0x370 | stack - 0x388 | stack - 0x3a0 | stack - 0x3f8 | stack - 0xc0 | x1 | x10 | x11 | x19 | x22 | x24 | x8
  let mut v147: u64; // stack - 0x178 | stack - 0x408 | stack - 0xc0 | x11 | x12 | x19 | x2 | x9
  let mut v148: i64; // stack - 0x150 | stack - 0x280 | stack - 0xd0 | stack - 0xd8 | tmp_ldxn | x0 | x1 | x10 | x20 | x8
  let mut v149: u8; // stack - 0x100 | stack - 0x1c8 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x231 | stack - 0x298 | stack - 0xa8 | stack - 0xb0 | w21 | w24 | w8 | w9
  let mut v150: u8; // stack - 0x1b1 | stack - 0x229 | stack - 0x81 | stack - 0x9c | w21
  let mut v151: i64; // stack - 0x150 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x3b8 | stack - 0xd8 | tmp_ldxn | x0 | x10 | x11 | x12 | x21 | x23 | x8 | x9
  let mut v152: u64; // d0 | d1 | q0 | stack - 0x110 | stack - 0x188 | stack - 0x1c1 | stack - 0x1cf | stack - 0x1e0 | stack - 0x200 | stack - 0x208 | stack - 0x220 | stack - 0xc8 | x20 | x22 | x8
  let mut v153: *mut [u8; 16]; // stack - 0x1b0 | stack - 0x3f0 | x11 | x22
  let mut v154: u64; // stack - 0x178 | stack - 0xe8 | x0 | x1 | x11 | x22 | x28 | x8
  let mut v155: *mut *mut (); // x24
  let mut v156: *mut [u8; 16]; // stack - 0x1b0 | stack - 0x1b8 | stack - 0x360 | stack - 0x3d8 | x11 | x25 | x8
  let mut v157: *mut u8; // x28 | x8
  let mut v158: *mut u8; // x28 | x8 | x9
  let mut v159: [u8; 16]; // d0 | q0
  let mut v160: [u8; 16]; // d0 | q0
  let mut v161: u64; // q0 | q1 | stack - 0x180 | stack - 0x1c7 | stack - 0x1d8 | stack - 0x1f8 | stack - 0x200 | stack - 0x210
  let mut v162: *mut u8; // stack + 0x0 | stack - 0x3d0 | x8 | x9
  let mut v163: *mut u8; // stack - 0x3c8 | x1 | x10 | x8
  let mut v164: *mut u64; // stack - 0x3c0 | stack - 0x3e0 | x0 | x11 | x7 | x9
  let mut v165: *mut *const (); // pc | stack - 0x3b0 | x10 | x4 | x8 | x9
  let mut v166: *mut i64; // stack - 0x398 | x2 | x20 | x21
  let mut v167: u64; // d1 | stack - 0x380
  let mut v168: u64; // q1 | stack - 0x378
  let mut v169: u64; // stack - 0x370 | x8
  let mut v170: *mut [u8; 16]; // stack - 0x360 | stack - 0x3d8 | x25 | x8
  let mut v171: u64; // stack - 0x358 | x1 | x19 | x8
  let mut v172: u64; // d0 | stack - 0x350
  let mut v173: [u8; 7]; // stack - 0x348
  let mut v174: u8; // stack - 0x341
  let mut v175: [u8; 15]; // stack - 0x340
  let mut v176: u64; // d0 | stack - 0x330
  let mut v177: [u8; 7]; // stack - 0x328
  let mut v178: u8; // stack - 0x321
  let mut v179: [u8; 15]; // stack - 0x320
  let mut v180: [u8; 16]; // d0 | q0 | stack - 0x2e8 | stack - 0x310 | x24
  let mut v181: u64; // stack - 0x2e0 | stack - 0x300 | x26 | x9
  let mut v182: i64; // d0 | stack - 0x1e0 | stack - 0x2f0 | stack - 0x310 | x8
  let mut v183: u64; // stack - 0x1d0 | stack - 0x2e0 | stack - 0x300 | x11 | x26 | x9
  let mut v184: [u8; 16]; // d1 | q1 | stack - 0x150 | stack - 0x1d0 | stack - 0x230 | stack - 0x2c0 | stack - 0xa0 | x8
  let mut v185: u64; // stack - 0x140 | stack - 0x1c0 | stack - 0x2b0 | stack - 0x90 | x8
  let mut v186: [u8; 7]; // stack - 0x297
  let mut v187: i64; // d1 | stack - 0x1d0 | stack - 0x290 | x8 | x9
  let mut v188: u8; // stack - 0x288
  let mut v189: [u8; 7]; // stack - 0x287
  let mut v190: u8; // stack - 0x280
  let mut v191: u32; // stack - 0x27f | w12
  let mut v192: u16; // stack - 0x27b | w11
  let mut v193: u8; // stack - 0x279 | w10
  let mut v194: u64; // stack - 0x250 | x8
  let mut v195: u8; // stack - 0x151 | stack - 0x231 | stack - 0xf0
  let mut v196: [u8; 7]; // stack - 0x230 | stack - 0xef
  let mut v197: u8; // stack - 0x1c0 | stack - 0x229
  let mut v198: [u8; 7]; // stack - 0x148 | stack - 0x228
  let mut v199: u8; // stack - 0x141 | stack - 0x221
  let mut v200: u64; // stack - 0x140 | stack - 0x220 | stack - 0x2b0 | x8
  let mut v201: u64; // stack - 0x208
  let mut v202: u64; // d1 | stack - 0x200
  let mut v203: u64; // stack - 0x1f8
  let mut v204: u64; // stack - 0x1f0
  let mut v205: [u8; 6]; // stack - 0x1df
  let mut v206: u8; // stack - 0x1d9 | stack - 0xb0
  let mut v207: [u8; 6]; // stack - 0x1d7
  let mut v208: u8; // stack - 0x151 | stack - 0x1d1 | stack - 0xa8
  let mut v209: u32; // stack - 0x1cf | stack - 0x1d0 | w8
  let mut v210: u32; // stack - 0x1cc
  let mut v211: [u8; 6]; // stack - 0x1c7
  let mut v212: u8; // stack - 0x1c1 | stack - 0x98
  let mut v213: [u8; 6]; // stack - 0x1bf
  let mut v214: u8; // stack - 0x1b9
  let mut v215: u8; // stack - 0x151 | stack - 0x1b8 | stack - 0xa1
  let mut v216: [u8; 6]; // stack - 0x1b7
  let mut v217: u8; // stack - 0x1b1 | stack - 0x81
  let mut v218: u8; // stack - 0x1b0
  let mut v219: [u8; 7]; // stack - 0x148 | stack - 0x1af
  let mut v220: u8; // stack - 0x141 | stack - 0x1a8 | stack - 0x91
  let mut v221: [u8; 7]; // stack - 0x140 | stack - 0x1a7 | stack - 0x90
  let mut v222: u64; // stack - 0x1a0
  let mut v223: *mut (); // d0 | stack - 0x108 | stack - 0x198
  let mut v224: u64; // stack - 0x190
  let mut v225: u64; // stack - 0x188
  let mut v226: u64; // stack - 0x180
  let mut v227: u64; // stack - 0x178 | stack - 0xe8 | x12
  let mut v228: u8; // stack - 0x170
  let mut v229: u8; // stack - 0x151 | stack - 0x231 | stack - 0xa1 | stack - 0xf0
  let mut v230: i64; // d0 | d1 | stack - 0x150 | stack - 0x1b7 | stack - 0x1c9 | stack - 0x1d0 | stack - 0x2c0 | stack - 0x99 | x8
  let mut v231: [u8; 7]; // stack - 0x148
  let mut v232: u8; // stack - 0x141 | stack - 0x91
  let mut v233: [u8; 7]; // stack - 0x140 | stack - 0x90
  let mut v234: u8; // stack - 0x139 | stack - 0x89
  let mut v235: [u8; 7]; // stack - 0x138 | stack - 0x88
  let mut v236: u64; // stack - 0x128
  let mut v237: u64; // stack - 0x120
  let mut v238: u64; // stack - 0x118
  let mut v239: u64; // stack - 0x110
  let mut v240: [u8; 7]; // stack - 0xff
  let mut v241: u8; // stack - 0xf8
  let mut v242: [u8; 7]; // stack - 0x158 | stack - 0x238 | stack - 0xf7
  let mut v243: u8; // stack - 0xf0
  let mut v244: [u8; 7]; // stack - 0xef
  let mut v245: i64; // q1 | stack - 0x1d1 | stack - 0xa1 | stack - 0xd8 | x23 | x26
  let mut v246: i64; // d0 | stack - 0x150 | stack - 0x1c9 | stack - 0x99 | stack - 0xd0 | x8
  let mut v247: u64; // q0 | stack - 0x1c1 | stack - 0x91 | stack - 0xc8
  let mut v248: u64; // stack - 0x1b9 | stack - 0x1c0 | stack - 0x370 | stack - 0x388 | stack - 0x89 | stack - 0xc0 | x10 | x22 | x8
  let mut v249: [u8; 6]; // stack - 0x1df | stack - 0xaf
  let mut v250: u8; // stack - 0x1d9 | stack - 0xa9 | stack - 0xb0
  let mut v251: [u8; 6]; // stack - 0x1d7 | stack - 0xa7
  let mut v252: u8; // stack - 0x1d1 | stack - 0xa1 | stack - 0xa8
  let mut v253: u32; // stack - 0x1d0 | stack - 0xa0 | w8
  let mut v254: u8; // stack - 0x9c
  let mut v255: u16; // stack - 0x9b
  let mut v256: u8; // stack - 0x99
  let mut v257: u8; // stack - 0x1c8 | stack - 0x288 | stack - 0x98 | stack - 0xf0
  let mut v258: [u8; 6]; // stack - 0x1c7 | stack - 0x97
  let mut v259: u8; // stack - 0x141 | stack - 0x1c1 | stack - 0x91 | stack - 0x98
  let mut v260: [u8; 7]; // stack - 0x140 | stack - 0x90
  let mut v261: u8; // stack - 0x1b9 | stack - 0x279 | stack - 0x89
  let mut v262: [u8; 7]; // stack - 0x88
  let mut v263: u8; // stack - 0x81
  let mut v264: i64; // stack - 0x80 | x10 | x8
  
  v116._0_16_ = *a3;
  v167 = *(a3[1] as *mut u64);
  v168 = *(&mut a3[1][8] as *mut u64);
  v169 = 1;
  if *(&mut a4[8] as *mut i64) != 0 {
    v139 = *(a4 as *mut i64) + 0x10;
    v151 = v139 + *(&mut a4[8] as *mut i64) * 0x18;
    loop {
      v123 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a5 + 0x110,v139);
      if v123 != 0 {
        v146 = *((v123 + 0x28) as *mut u64);
        v140 = *((v123 + 0x20) as *mut i64) as *mut i64;
        if *((v123 + 0x18) as *mut u64) <= 1 {
          v146 = *((v123 + 0x18) as *mut u64);
          v140 = (v123 + 0x20) as *mut i64;
        }
        v123 = v146 * 0x58;
        v156 = &mut v140[-0xb] as *mut [u8; 16];
        loop {
          v128 = v156;
          if v123 == 0 {
            /* kuna: unstructured goto to label_105cd7e20 */ panic!("kuna: unstructured goto to label_105cd7e20");
          }
          v156 = &mut v128[5][8] as *mut [u8; 16];
          v123 -= 0x58;
          if !(v128[10][8] != 0x1) {
            break;
          }
        }
        if v128[6][8] != 0x2 {
          v143 = *(&mut v128[6][9] as *mut u64);
          v133 = *(&mut v128[7][1] as *mut u64);
          v10._0_16_ = *(&mut v128[7][8] as *mut [u8; 16]);
          v217 = SUB161(v10._0_16_,0xf);
          v216 = SUB166(v10._0_16_,9);
          v215 = SUB161(v10._0_16_,8);
          v214 = SUB161(v10._0_16_,7);
          v213 = SUB166(v10._0_16_,1);
          v111 = ((v143 as u64) >> 0x38) as u8;
          v210 = ((v143 as u64) >> 0x18) as u32;
          v209._1_3_ = v143 as [u8; 3];
          v118 = ((v133 as u64) >> 0x38) as u8;
          v212 = ((v133 as u64) >> 0x30) as u8;
          v211 = v133 as [u8; 6];
          v10._0_16_ = *v156;
          v208 = SUB161(v10._0_16_,0xf);
          v207 = SUB166(v10._0_16_,9);
          v107 = SUB161(v10._0_16_,8);
          v206 = SUB161(v10._0_16_,7);
          v205 = SUB166(v10._0_16_,1);
          v99 = SUB161(v10._0_16_,0);
          v209 = CONCAT31(v209._1_3_,v128[6][8]);
          v219 = ((v156 as u64) >> 8) as [u8; 7];
          v218 = SUB81(v156,0);
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v98,&mut v128[0xb],&mut v140[v146 * 0xb],&mut v99);
          if (v253 as u8 != 0x2 && (v149 = *((v264 + 0x10) as *mut u8), v149 != 2)) {
            v143 = *((v264 + 8) as *mut u64);
            v250 = ((v143 as u64) >> 0x38) as u8;
            v249 = ((v143 as u64) >> 8) as [u8; 6];
            v98 = v143 as u8;
            v143 = *((v264 + 0x11) as *mut u64);
            v133 = *((v264 + 0x19) as *mut u64);
            v253._0_1_ = ((v143 as u64) >> 0x38) as u8;
            v252 = ((v143 as u64) >> 0x30) as u8;
            v251 = v143 as [u8; 6];
            v256 = ((v133 as u64) >> 0x30) as u8;
            v255 = ((v133 as u64) >> 0x20) as u16;
            v254 = ((v133 as u64) >> 0x18) as u8;
            v253._1_3_ = v133 as [u8; 3];
            v143 = *((v264 + 0x20) as *mut u64);
            v259 = ((v143 as u64) >> 0x38) as u8;
            v258 = ((v143 as u64) >> 8) as [u8; 6];
            v257 = v143 as u8;
            v261 = ((*((v264 + 0x28) as *mut u64) as u64) >> 0x38) as u8;
            v260 = *((v264 + 0x28) as *mut u64) as [u8; 7];
            v143 = *((v264 + 0x11) as *mut u64);
            v209._0_1_ = ((v143 as u64) >> 0x38) as u8;
            v208 = ((v143 as u64) >> 0x30) as u8;
            v207 = v143 as [u8; 6];
            v210 = ((*((v264 + 0x19) as *mut u64) as u64) >> 0x18) as u32;
            v209._1_3_ = *((v264 + 0x19) as *mut u64) as [u8; 3];
            v10._0_16_ = *((v264 + 0x20) as *mut [u8; 16]);
            v214 = SUB161(v10._0_16_,0xf);
            v213 = SUB166(v10._0_16_,9);
            v118 = SUB161(v10._0_16_,8);
            v212 = SUB161(v10._0_16_,7);
            v211 = SUB166(v10._0_16_,1);
            v111 = SUB161(v10._0_16_,0);
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v100,a2,&mut v99);
            v144 = v100;
            v123 = CONCAT17(v229,v102);
            if v230 != 0 {
              v148 = v230 * 0x28;
              v131 = (v123 + 9) as *mut u64;
              loop {
                v149 = *((v131 as i64 + -1) as *mut u8);
                if v149 == 2 {
                  break;
                }
                v143 = *((v131 as i64 + -9) as *mut u64);
                v206 = ((v143 as u64) >> 0x38) as u8;
                v205 = ((v143 as u64) >> 8) as [u8; 6];
                v99 = v143 as u8;
                v143 = *v131;
                v209._0_1_ = ((v143 as u64) >> 0x38) as u8;
                v208 = ((v143 as u64) >> 0x30) as u8;
                v207 = v143 as [u8; 6];
                v210 = ((v131[1] as u64) >> 0x18) as u32;
                v209._1_3_ = v131[1] as [u8; 3];
                v10._0_16_ = *((v131 as i64 + 0xf) as *mut [u8; 16]);
                v214 = SUB161(v10._0_16_,0xf);
                v213 = SUB166(v10._0_16_,9);
                v118 = SUB161(v10._0_16_,8);
                v212 = SUB161(v10._0_16_,7);
                v211 = SUB166(v10._0_16_,1);
                v111 = SUB161(v10._0_16_,0);
                __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v99);
                v131 = &mut v131[5];
                v148 -= 0x28;
                if !(v148 != 0) {
                  break;
                }
              }
            }
            if v144 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v123,v144 as i64 * 0x28,8);
            }
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v98);
          }
        }
      }
// label_105cd7e20:
      v139 += 0x18;
      if !(v139 != v151) {
        break;
      }
    }
  }
  v101 = 0;
  v170 = 0x8 as *mut [u8; 16];
  v171 = 0;
  if *(&mut a4[0x28] as *mut i64) != 0 {
    v139 = *(&mut a4[0x20] as *mut i64) + 0x10;
    v151 = v139 + *(&mut a4[0x28] as *mut i64) * 0x30;
    loop {
      v123 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a5 + 0x110,v139);
      if v123 != 0 {
        v146 = *((v123 + 0x28) as *mut u64);
        v140 = *((v123 + 0x20) as *mut i64) as *mut i64;
        if *((v123 + 0x18) as *mut u64) <= 1 {
          v146 = *((v123 + 0x18) as *mut u64);
          v140 = (v123 + 0x20) as *mut i64;
        }
        v123 = v146 * 0x58;
        v156 = &mut v140[-0xb] as *mut [u8; 16];
        loop {
          v128 = v156;
          if v123 == 0 {
            /* kuna: unstructured goto to label_105cd8014 */ panic!("kuna: unstructured goto to label_105cd8014");
          }
          v156 = &mut v128[5][8] as *mut [u8; 16];
          v123 -= 0x58;
          if !(v128[10][8] != 0x1) {
            break;
          }
        }
        if v128[6][8] != 0x2 {
          v143 = *(&mut v128[6][9] as *mut u64);
          v133 = *(&mut v128[7][1] as *mut u64);
          v10._0_16_ = *(&mut v128[7][8] as *mut [u8; 16]);
          v217 = SUB161(v10._0_16_,0xf);
          v216 = SUB166(v10._0_16_,9);
          v215 = SUB161(v10._0_16_,8);
          v214 = SUB161(v10._0_16_,7);
          v213 = SUB166(v10._0_16_,1);
          v111 = ((v143 as u64) >> 0x38) as u8;
          v210 = ((v143 as u64) >> 0x18) as u32;
          v209._1_3_ = v143 as [u8; 3];
          v118 = ((v133 as u64) >> 0x38) as u8;
          v212 = ((v133 as u64) >> 0x30) as u8;
          v211 = v133 as [u8; 6];
          v10._0_16_ = *v156;
          v208 = SUB161(v10._0_16_,0xf);
          v207 = SUB166(v10._0_16_,9);
          v107 = SUB161(v10._0_16_,8);
          v206 = SUB161(v10._0_16_,7);
          v205 = SUB166(v10._0_16_,1);
          v99 = SUB161(v10._0_16_,0);
          v209 = CONCAT31(v209._1_3_,v128[6][8]);
          v219 = ((v156 as u64) >> 8) as [u8; 7];
          v218 = SUB81(v156,0);
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v98,&mut v128[0xb],&mut v140[v146 * 0xb],&mut v99);
          if v253 as u8 != 0x2 {
            v146 = v171;
            v143 = *((v264 + 8) as *mut u64);
            v5 = *((v264 + 0x10) as *mut u8);
            v172 = *((v264 + 0x11) as *mut u64);
            v173 = *((v264 + 0x19) as *mut u64) as [u8; 7];
            v175._0_15_ = SUB1615(*((v264 + 0x20) as *mut [u8; 16]),1);
            v174 = SUB161(*((v264 + 0x20) as *mut [u8; 16]),0);
            if v5 != 0x2 {
              v133 = *((v139 + 0x18) as *mut u64);
              v140 = *((v139 + 0x20) as *mut *mut i64);
              v123 = *v140;
              *v140 = v123 + 1;
              if v123 < 0 {
                (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))(); // jump-as-call, return-dupe
                return;
              }
              v152 = *((v139 + 0x28) as *mut u64);
              if v171 == v101 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v101);
              }
              v131 = (v170 as i64 + v146 * 0x48) as *mut u64;
              *v131 = v133;
              v131[1] = v140 as u64;
              v131[2] = v152;
              v131[3] = 0;
              v131[4] = v143;
              *(&mut v131[5] as *mut u8) = v5;
              *((v131 as i64 + 0x29) as *mut u64) = v172;
              *((v131 as i64 + 0x31) as *mut u64) = CONCAT17(v174,v173);
              v10._1_15_ = v175._0_15_;
              v10[0] = v174;
              *(&mut v131[7] as *mut [u8; 16]) = v10._0_16_;
              v171 = v146 + 1;
            }
          }
        }
      }
// label_105cd8014:
      v139 += 0x30;
      if !(v139 != v151) {
        break;
      }
    }
  }
  v139 = *(&mut a4[0x18] as *mut i64);
  if v139 != 0 {
    v138 = (*(&mut a4[0x10] as *mut i64) + 0x10) as *mut u8;
    v136 = v138;
    v158 = v138;
    loop {
      v157 = &mut v158[0x48];
      v5 = *v158 - 2;
      if *v158 <= 1 {
        v5 = 0x1;
      }
      if v5 != b'\0' { // branch-flip
        if v5 != 0x1 { // branch-flip
          v140 = *(&mut v136[8] as *mut *mut i64);
          v151 = *v140;
          *v140 = v151 + 1;
          if v151 < 0 {
            (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
            return;
          }
          v151 = 0x10;
          v144 = 0x2 as *mut ();
        }
        else {
          v140 = *(&mut v136[0x30] as *mut *mut i64);
          v151 = *v140;
          *v140 = v151 + 1;
          if v151 < 0 {
            (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
            return;
          }
          v144 = core::ptr::null_mut__;
          v151 = 0x38;
        }
      }
      else {
        v140 = *(&mut v136[8] as *mut *mut i64);
        v151 = *v140;
        *v140 = v151 + 1;
        if v151 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
          return;
        }
        v151 = 0x10;
        v144 = 0x1 as *mut ();
      }
      v151 = *(&mut v136[v151] as *mut i64);
      v229 = ((v140 as u64) >> 0x38) as u8;
      v102 = v140 as [u8; 7];
      v151 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a6 as i64 + 0x110,&mut v100);
      if v151 != 0 { // branch-flip
        v146 = *((v151 + 0x28) as *mut u64);
        v140 = *((v151 + 0x20) as *mut i64) as *mut i64;
        if *((v151 + 0x18) as *mut u64) <= 1 {
          v146 = *((v151 + 0x18) as *mut u64);
          v140 = (v151 + 0x20) as *mut i64;
        }
        v151 = v146 * 0x58;
        v156 = &mut v140[-0xb] as *mut [u8; 16];
        loop {
          v128 = v156;
          if v151 == 0 {
            /* kuna: unstructured goto to label_105cd82cc */ panic!("kuna: unstructured goto to label_105cd82cc");
          }
          v156 = &mut v128[5][8] as *mut [u8; 16];
          v151 -= 0x58;
          if !(v128[10][8] != 0x1) {
            break;
          }
        }
        if v128[6][8] == 0x2 {
          /* kuna: unstructured goto to label_105cd82cc */ panic!("kuna: unstructured goto to label_105cd82cc");
        }
        v143 = *(&mut v128[6][9] as *mut u64);
        v133 = *(&mut v128[7][1] as *mut u64);
        v10._0_16_ = *(&mut v128[7][8] as *mut [u8; 16]);
        v217 = SUB161(v10._0_16_,0xf);
        v216 = SUB166(v10._0_16_,9);
        v215 = SUB161(v10._0_16_,8);
        v214 = SUB161(v10._0_16_,7);
        v213 = SUB166(v10._0_16_,1);
        v111 = ((v143 as u64) >> 0x38) as u8;
        v210 = ((v143 as u64) >> 0x18) as u32;
        v209._1_3_ = v143 as [u8; 3];
        v118 = ((v133 as u64) >> 0x38) as u8;
        v212 = ((v133 as u64) >> 0x30) as u8;
        v211 = v133 as [u8; 6];
        v10._0_16_ = *v156;
        v208 = SUB161(v10._0_16_,0xf);
        v207 = SUB166(v10._0_16_,9);
        v107 = SUB161(v10._0_16_,8);
        v206 = SUB161(v10._0_16_,7);
        v205 = SUB166(v10._0_16_,1);
        v99 = SUB161(v10._0_16_,0);
        v209 = CONCAT31(v209._1_3_,v128[6][8]);
        v219 = ((v156 as u64) >> 8) as [u8; 7];
        v218 = SUB81(v156,0);
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v98,&mut v128[0xb],&mut v140[v146 * 0xb],&mut v99);
        if v253 as u8 == 0x2 {
          /* kuna: unstructured goto to label_105cd82cc */ panic!("kuna: unstructured goto to label_105cd82cc");
        }
        v146 = v171;
        v143 = *((v264 + 8) as *mut u64);
        v5 = *((v264 + 0x10) as *mut u8);
        v176 = *((v264 + 0x11) as *mut u64);
        v177 = *((v264 + 0x19) as *mut u64) as [u8; 7];
        v179._0_15_ = SUB1615(*((v264 + 0x20) as *mut [u8; 16]),1);
        v178 = SUB161(*((v264 + 0x20) as *mut [u8; 16]),0);
        if v5 == 0x2 {
          /* kuna: unstructured goto to label_105cd82cc */ panic!("kuna: unstructured goto to label_105cd82cc");
        }
        v208 = v229;
        v29 = (v102 >> 8) as [u8; 6];
        v28 = v102 as u8;
        v142 = ((v100 as u64) >> 0x38) as u8;
        v27 = ((v100 as u64) >> 8) as [u8; 6];
        v149 = v100 as u8;
        v210 = ((v230 as u64) >> 0x20) as u32;
        v209 = v230 as u32;
        if v171 == v101 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v101);
        }
        v131 = (v170 as i64 + v146 * 0x48) as *mut u64;
        *v131 = CONCAT17(v206,CONCAT61(v205,v99));
        v131[1] = CONCAT17(v208,CONCAT61(v207,v107));
        v131[2] = CONCAT44(v210,v209);
        v131[3] = 1;
        v131[4] = v143;
        *(&mut v131[5] as *mut u8) = v5;
        *((v131 as i64 + 0x29) as *mut u64) = v176;
        *((v131 as i64 + 0x31) as *mut u64) = CONCAT17(v178,v177);
        v11._1_15_ = v179._0_15_;
        v11[0] = v178;
        *(&mut v131[7] as *mut [u8; 16]) = v11._0_16_;
        v171 = v146 + 1;
      }
      else {
// label_105cd82cc:
        v151 = *(CONCAT17(v229,v102) as *mut i64);
        *(CONCAT17(v229,v102) as *mut i64) = v151 + -1;
        LORelease();
        if v151 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v102);
        }
      }
      v136 = v157;
      v158 = v157;
      if !(v157 != &mut v138[v139 * 0x48]) {
        break;
      }
    }
  }
  if *(&mut a4[0x48] as *mut i64) != 0 { // branch-flip
    v131 = (*(&mut a4[0x40] as *mut i64) + 0x10) as *mut u64;
    v125 = &mut v131[*(&mut a4[0x48] as *mut i64) * 8];
    loop {
      v146 = v171;
      v143 = *v131;
      v140 = v131[1] as *mut i64;
      v139 = *v140;
      *v140 = v139 + 1;
      if v139 < 0 {
        (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
        return;
      }
      v152 = v131[2];
      v133 = v131[3];
      v161 = v131[4];
      v206 = ((v133 as u64) >> 0x38) as u8;
      v205 = ((v133 as u64) >> 8) as [u8; 6];
      v99 = v133 as u8;
      v208 = ((v161 as u64) >> 0x38) as u8;
      v207 = ((v161 as u64) >> 8) as [u8; 6];
      v107 = v161 as u8;
      v10._0_16_ = *(&mut v131[5] as *mut [u8; 16]);
      v212 = SUB161(v10._0_16_,0xf);
      v211 = SUB166(v10._0_16_,9);
      v111 = SUB161(v10._0_16_,8);
      v210 = SUB164(v10._0_16_,4);
      v209 = SUB164(v10._0_16_,0);
      v133 = v131[7];
      v214 = ((v133 as u64) >> 0x38) as u8;
      v213 = ((v133 as u64) >> 8) as [u8; 6];
      v118 = v133 as u8;
      if v171 == v101 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v101);
      }
      v132 = (v170 as i64 + v146 * 0x48) as *mut u64;
      *v132 = v143;
      v132[1] = v140 as u64;
      v132[2] = v152;
      v132[3] = 1;
      v132[4] = CONCAT17(v206,CONCAT61(v205,v99));
      v132[5] = CONCAT17(v208,CONCAT61(v207,v107));
      v15._4_4_ = v210;
      v15._0_4_ = v209;
      v15[8] = v111;
      v15._9_6_ = v211;
      v15[0xf] = v212;
      *(&mut v132[6] as *mut [u8; 16]) = v15._0_16_;
      v132[8] = CONCAT17(v214,CONCAT61(v213,v118));
      v171 = v146 + 1;
      v131 = &mut v131[8];
      v146 = v171;
      if !(v131 != v125) {
        break;
      }
    }
  }
  else {
    v146 = v171;
  }
  v162 = a8;
  v206 = ((v103 as u64) >> 0x38) as u8;
  v205 = ((v103 as u64) >> 8) as [u8; 6];
  v99 = v103 as u8;
  v156 = v170;
  v163 = a1;
  v164 = a0;
  v165 = a4;
  v166 = a2;
  if 2 <= v146 {
    /* kuna: unstructured goto to label_105cd9bf0 */ panic!("kuna: unstructured goto to label_105cd9bf0");
  }
// label_105cd83f8:
  v128 = v170;
  v146 = v101;
  v153 = (v170 as i64 + v171 * 0x48) as *mut [u8; 16];
  v156 = v170;
  if v171 == 0 {
// label_105cd8f08:
    v141 = v153 as i64 - v156 as i64;
    if v141 != 0 {
      v141 /= 0x48;
      v131 = &mut (*v156)[8] as *mut u64;
      loop {
        v139 = *(*v131 as *mut i64);
        *(*v131 as *mut i64) = v139 + -1;
        LORelease();
        if v139 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v131);
        }
        v131 = &mut v131[9];
        v141 -= 1;
        if !(v141 != 0) {
          break;
        }
      }
    }
// label_105cd8f6c:
    if v146 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v128,v146 * 0x48,8);
    }
    if *(&mut v165[0x38] as *mut i64) != 0 {
      v136 = (*(&mut v165[0x30] as *mut i64) + 0x10) as *mut u8;
      v158 = &mut v136[*(&mut v165[0x38] as *mut i64) * 0x60];
      v165 = *(&mut v163[0x90] as *mut *mut *const ());
      v134 = *(&mut v163[0x70] as *mut *mut *const ());
      v139 = *(v162 as *mut i64);
      v156 = 0xffffffffffffffff as *mut [u8; 16];
      loop {
        v151 = **(&mut v136[0x30] as *mut *mut i64);
        **(&mut v136[0x30] as *mut *mut i64) = v151 + 1;
        if v151 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
          return;
        }
        v195 = ((*(&mut v136[0x30] as *mut u64) as u64) >> 0x38) as u8;
        v114 = *(&mut v136[0x30] as *mut u64) as [u8; 7];
        v197 = ((*(&mut v136[0x38] as *mut u64) as u64) >> 0x38) as u8;
        v196 = *(&mut v136[0x38] as *mut u64) as [u8; 7];
        v108 = core::ptr::null_mut__;
        v151 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a6 as i64 + 0x110,&mut v108);
        if v151 != 0 { // branch-flip
          v146 = *((v151 + 0x28) as *mut u64);
          v140 = *((v151 + 0x20) as *mut i64) as *mut i64;
          if *((v151 + 0x18) as *mut u64) <= 1 {
            v146 = *((v151 + 0x18) as *mut u64);
            v140 = (v151 + 0x20) as *mut i64;
          }
          v151 = v146 * 0x58;
          v128 = &mut v140[-0xb] as *mut [u8; 16];
          loop {
            v153 = v128;
            if v151 == 0 {
              /* kuna: unstructured goto to label_105cd9280 */ panic!("kuna: unstructured goto to label_105cd9280");
            }
            v128 = &mut v153[5][8] as *mut [u8; 16];
            v151 -= 0x58;
            if !(v153[10][8] != 0x1) {
              break;
            }
          }
          if v153[6][8] == 0x2 {
            /* kuna: unstructured goto to label_105cd9280 */ panic!("kuna: unstructured goto to label_105cd9280");
          }
          v143 = *(&mut v153[6][9] as *mut u64);
          v133 = *(&mut v153[7][1] as *mut u64);
          v10._0_16_ = *(&mut v153[7][8] as *mut [u8; 16]);
          v217 = SUB161(v10._0_16_,0xf);
          v216 = SUB166(v10._0_16_,9);
          v215 = SUB161(v10._0_16_,8);
          v214 = SUB161(v10._0_16_,7);
          v213 = SUB166(v10._0_16_,1);
          v138 = &mut v99;
          v111 = ((v143 as u64) >> 0x38) as u8;
          v210 = ((v143 as u64) >> 0x18) as u32;
          v209._1_3_ = v143 as [u8; 3];
          v118 = ((v133 as u64) >> 0x38) as u8;
          v212 = ((v133 as u64) >> 0x30) as u8;
          v211 = v133 as [u8; 6];
          v10._0_16_ = *v128;
          v208 = SUB161(v10._0_16_,0xf);
          v207 = SUB166(v10._0_16_,9);
          v107 = SUB161(v10._0_16_,8);
          v206 = SUB161(v10._0_16_,7);
          v205 = SUB166(v10._0_16_,1);
          v99 = SUB161(v10._0_16_,0);
          v209 = CONCAT31(v209._1_3_,v153[6][8]);
          v219 = ((v128 as u64) >> 8) as [u8; 7];
          v218 = SUB81(v128,0);
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v98,&mut v153[0xb],&mut v140[v146 * 0xb],&mut v99);
          if v253 as u8 == 0x2 {
            /* kuna: unstructured goto to label_105cd9280 */ panic!("kuna: unstructured goto to label_105cd9280");
          }
          v144 = *((v264 + 8) as *mut *mut ());
          v149 = *((v264 + 0x10) as *mut u8);
          v126 = *((v264 + 0x11) as *mut *mut ());
          v102 = *((v264 + 0x19) as *mut u64) as [u8; 7];
          v10._0_16_ = *((v264 + 0x20) as *mut [u8; 16]);
          v231 = SUB167(v10._0_16_,9);
          v230 = SUB168(v10._0_16_,1);
          v229 = SUB161(v10._0_16_,0);
          if v149 == 2 {
            /* kuna: unstructured goto to label_105cd9280 */ panic!("kuna: unstructured goto to label_105cd9280");
          }
          v241 = ((v126 as u64) >> 0x38) as u8;
          v240 = SUB87(v126,0);
          v242 = v102;
          v110 = SUB168(v10._0_16_,8);
          v244 = SUB167(v10._0_16_,1);
          if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut v166[0x18],&mut v109) & 1 == 0 {
            /* kuna: unstructured goto to label_105cd9280 */ panic!("kuna: unstructured goto to label_105cd9280");
          }
          if *(&mut v136[0x50] as *mut i64) != 0 {
            (*v165)(&mut v100,v164,*(&mut v136[0x30] as *mut i64) + 0x10,*(&mut v136[0x38] as *mut u64));
            v22 = v102;
            if v100 != 0x2 as *mut () {
              v143 = CONCAT17(v229,v102);
              v133 = CONCAT17(v232,v231);
              v115 = v100;
              v152 = CONCAT17(v234,v233);
              v237 = 0;
              v208 = ((v240 as [u8; 7]) >> 0x30) as u8;
              v207 = v240 as [u8; 6];
              v107 = v112;
              v142 = ((v109 as u64) >> 0x38) as u8;
              v27 = ((v109 as u64) >> 8) as [u8; 6];
              v149 = v109 as u8;
              v212 = ((v244 as [u8; 7]) >> 0x30) as u8;
              v211 = v244 as [u8; 6];
              v111 = v243;
              v4 = (v242 >> 0x18) as u32;
              v130 = CONCAT71(v242,v241) as u32;
              v214 = (v110 >> 0x38) as u8;
              v213 = (v110 >> 8) as [u8; 6];
              v118 = v110 as u8;
              __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree8set_stat(v166,&mut v99,&mut v115);
// label_105cd9318:
              v151 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(&mut v166[0x18],&mut v109);
              if v151 != 0 {
                /* kuna: unstructured goto to label_105cd9328 */ panic!("kuna: unstructured goto to label_105cd9328");
              }
// label_105cd95e0:
              if v108 == core::ptr::null_mut__ {
                v151 = *(CONCAT17(v195,v114) as *mut i64);
                *(CONCAT17(v195,v114) as *mut i64) = v151 + -1;
                LORelease();
                /* kuna: unstructured goto to label_105cd9298 */ panic!("kuna: unstructured goto to label_105cd9298");
              }
              v151 = *(CONCAT17(v195,v114) as *mut i64);
              *(CONCAT17(v195,v114) as *mut i64) = v151 + -1;
              LORelease();
              if v151 != 1 {
                /* kuna: unstructured goto to label_105cd9030 */ panic!("kuna: unstructured goto to label_105cd9030");
              }
              /* kuna: unstructured goto to label_105cd929c */ panic!("kuna: unstructured goto to label_105cd929c");
            }
            v146 = CONCAT17(v229,v102);
            if 2 <= v102 as u64 & 3 { // branch-flip
              if v102 as u64 & 3 != 3 { // branch-flip
                v137 = *((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ());
                if (*v137)(v146 >> 0x20) & 0xff != 0 {
// label_105cd94dc:
                  v151 = **(&mut v136[0x30] as *mut *mut i64);
                  **(&mut v136[0x30] as *mut *mut i64) = v151 + 1;
                  if 0 <= v151 {
                    v140 = *(&mut v136[0x30] as *mut *mut i64);
                    v143 = *(&mut v136[0x38] as *mut u64);
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v128 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
                    if v128 != core::ptr::null_mut__ {
                      v160._8_8_ = 1;
                      v160._0_8_ = 1;
                      *v128 = v160._0_16_;
                      *(v128[1] as *mut u64) = v146;
                      if v139 != 0 { // branch-flip
                        v146 = *((v139 + 0x20) as *mut u64);
                        loop {
                          if 0 <= (v146 as i64) {
                            /* kuna: unstructured goto to label_105cd9598 */ panic!("kuna: unstructured goto to label_105cd9598");
                          }
                          if (v146 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
                            /* kuna: unstructured goto to label_105cd9bd8 */ panic!("kuna: unstructured goto to label_105cd9bd8");
                          }
                          v147 = v146 + 1;
                          v141 = *((v139 + 0x20) as *mut u64);
                          v3 = v141 != v146;
                          v146 = v141;
                          if !(v3) {
                            break;
                          }
                        }
                        *((v139 + 0x20) as *mut u64) = v147 | 0x8000000000000000;
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v131 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
                        if v131 == core::ptr::null_mut__ {
                          /* kuna: unstructured goto to label_105cd9c48 */ panic!("kuna: unstructured goto to label_105cd9c48");
                        }
                        *v131 = 0;
                        v131[1] = v128 as u64;
                        v131[3] = v140 as u64;
                        v131[4] = v143;
                        v131[5] = 0;
                        LOAcquire();
                        v151 = *((v139 + 0x10) as *mut i64);
                        *((v139 + 0x10) as *mut i64) = v131 as i64;
                        LORelease();
                        *((v151 + 0x28) as *mut *mut u64) = v131;
                        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v139 + 0x30);
                      }
                      else {
// label_105cd9598:
                        v206 = 0;
                        v205 = 0;
                        v99 = 0;
                        v208 = ((v128 as u64) >> 0x38) as u8;
                        v207 = ((v128 as u64) >> 8) as [u8; 6];
                        v107 = v128 as u8;
                        v212 = ((v140 as u64) >> 0x38) as u8;
                        v211 = ((v140 as u64) >> 8) as [u8; 6];
                        v111 = v140 as u8;
                        v214 = ((v143 as u64) >> 0x38) as u8;
                        v213 = ((v143 as u64) >> 8) as [u8; 6];
                        v118 = v143 as u8;
                        v215 = 1;
                        v151 = *v140;
                        *v140 = v151 + -1;
                        LORelease();
                        if v151 == 1 {
                          DataMemoryBarrier(2,1);
                          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v111);
                        }
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb8worktree22WorktreeMountErrorKindEBF_(&mut v99);
                      }
                      v151 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(&mut v166[0x18],&mut v109);
                      /* kuna: unstructured goto to label_105cd95dc */ panic!("kuna: unstructured goto to label_105cd95dc");
                    }
// label_105cd9c24:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_105cd9c30:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v138,v140);
// label_105cd9c3c:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v140,v138);
// label_105cd9c48:
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
                  }
                  (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
                  return;
                }
              }
              else if v102 & 0xff00000000 != 0 {
                /* kuna: unstructured goto to label_105cd94dc */ panic!("kuna: unstructured goto to label_105cd94dc");
              }
            }
            else {
              if v102 & 3 != 0 { // branch-flip
                v5 = *((v146 + 0x1f) as *mut u8);
              }
              else {
                v5 = *((v146 + 0x10) as *mut u8);
              }
              if v5 != b'\0' {
                /* kuna: unstructured goto to label_105cd94dc */ panic!("kuna: unstructured goto to label_105cd94dc");
              }
            }
            v252 = ((v240 as [u8; 7]) >> 0x30) as u8;
            v251 = v240 as [u8; 6];
            v119 = v112;
            v142 = ((v109 as u64) >> 0x38) as u8;
            v27 = ((v109 as u64) >> 8) as [u8; 6];
            v149 = v109 as u8;
            v259 = ((v244 as [u8; 7]) >> 0x30) as u8;
            v258 = v244 as [u8; 6];
            v257 = v243;
            v32 = (v242 >> 0x30) as u8;
            v31 = (v242 >> 0x20) as u16;
            v150 = (v242 >> 0x18) as u8;
            v130 = CONCAT71(v242,v241) as u32;
            v261 = (v110 >> 0x38) as u8;
            v260 = v110 as [u8; 7];
            v4 = (v242 >> 0x18) as u32;
            v213 = (v110 >> 8) as [u8; 6];
            v118 = v110 as u8;
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v106,v166,&mut v99);
            v151 = v245;
            v144 = v106;
            if v246 != 0 {
              v123 = v246 * 0x28;
              v131 = (v245 + 9) as *mut u64;
              loop {
                v149 = *((v131 as i64 + -1) as *mut u8);
                if v149 == 2 {
                  break;
                }
                v143 = *((v131 as i64 + -9) as *mut u64);
                v206 = ((v143 as u64) >> 0x38) as u8;
                v205 = ((v143 as u64) >> 8) as [u8; 6];
                v99 = v143 as u8;
                v143 = *v131;
                v209._0_1_ = ((v143 as u64) >> 0x38) as u8;
                v208 = ((v143 as u64) >> 0x30) as u8;
                v207 = v143 as [u8; 6];
                v210 = ((v131[1] as u64) >> 0x18) as u32;
                v209._1_3_ = v131[1] as [u8; 3];
                v10._0_16_ = *((v131 as i64 + 0xf) as *mut [u8; 16]);
                v214 = SUB161(v10._0_16_,0xf);
                v213 = SUB166(v10._0_16_,9);
                v118 = SUB161(v10._0_16_,8);
                v212 = SUB161(v10._0_16_,7);
                v211 = SUB166(v10._0_16_,1);
                v111 = SUB161(v10._0_16_,0);
                __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(v166,&mut v99);
                v131 = &mut v131[5];
                v123 -= 0x28;
                if !(v123 != 0) {
                  break;
                }
              }
            }
            if v144 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v151,v144 as i64 * 0x28,8);
            }
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(v166,&mut v98);
            if (2 <= (v22 as u64 & 3) - 2 && (v22 & 3 != 0)) {
              v151 = v146 - 1;
              v208 = ((v151 as u64) >> 0x38) as u8;
              v207 = ((v151 as u64) >> 8) as [u8; 6];
              v107 = v151 as u8;
              v99 = 3;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v107);
            }
            /* kuna: unstructured goto to label_105cd9280 */ panic!("kuna: unstructured goto to label_105cd9280");
          }
          if ((*v134)(v164) & 1 != 0 || (v151 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(&mut v166[0x18],&mut v109), v151 == 0)) {
            /* kuna: unstructured goto to label_105cd9318 */ panic!("kuna: unstructured goto to label_105cd9318");
          }
          *((v151 + 0x20) as *mut u8) = v136[0x40];
          v151 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(&mut v166[0x18],&mut v109);
// label_105cd95dc:
          if v151 == 0 {
            /* kuna: unstructured goto to label_105cd95e0 */ panic!("kuna: unstructured goto to label_105cd95e0");
          }
// label_105cd9328:
          v146 = v116._8_8_;
          v8 = v116._0_8_ as *mut u8;
          if v169 <= 1 {
            v146 = v169;
            v8 = v116;
          }
          v155 = (v146 << 5) as *mut *mut ();
          if 2 <= v146 { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v144 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v155,8) as *mut ();
            if v144 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v155); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            memcpy(v144,v8,v155 as u64);
            v106 = v144;
            if *v136 & 1 != 0 {
              /* kuna: unstructured goto to label_105cd9374 */ panic!("kuna: unstructured goto to label_105cd9374");
            }
// label_105cd9408:
            v150 = 0;
            v143 = *(&mut v136[1] as *mut u64);
            v133 = *(&mut v136[9] as *mut u64);
            v206 = ((v143 as u64) >> 0x38) as u8;
            v205 = ((v143 as u64) >> 8) as [u8; 6];
            v99 = v143 as u8;
            v208 = ((v133 as u64) >> 0x38) as u8;
            v207 = ((v133 as u64) >> 8) as [u8; 6];
            v107 = v133 as u8;
            v130 = *(&mut v136[0x11] as *mut u32);
          }
          else {
            memcpy(&mut v106,v8,v155 as u64);
            if *v136 & 1 == 0 {
              /* kuna: unstructured goto to label_105cd9408 */ panic!("kuna: unstructured goto to label_105cd9408");
            }
// label_105cd9374:
            v146 = *(&mut v136[0x10] as *mut u64);
            v138 = *(&mut v136[8] as *mut *mut u8);
            if *(&mut v136[0x28] as *mut u64) <= 1 {
              v146 = *(&mut v136[0x28] as *mut u64);
              v138 = &mut v136[8];
            }
            v261 = 0;
            v260 = 0;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v98,v138,&mut v138[v146 * 0x20]);
            v234 = v261;
            v233 = v260;
            v13 = CONCAT61(v258,v257);
            v232 = v259;
            v207 = (CONCAT17(v250,CONCAT61(v249,v98)) >> 0x10) as [u8; 6];
            v107 = v249 as u8;
            v206 = v98;
            v210._0_3_ = (CONCAT17(v252,CONCAT61(v251,v119)) >> 0x28) as [u8; 3];
            v209 = v251 as u32;
            v208 = v119;
            v211 = (CONCAT17(v256,CONCAT25(v255,CONCAT14(v254,v253))) >> 0x10) as [u8; 6];
            v111 = ((v253 as u32) >> 8) as u8;
            v210._3_1_ = v253 as u8;
            v213 = (CONCAT17(v259,v13) >> 0x10) as [u8; 6];
            v118 = v258 as u8;
            v212 = v257;
            v216 = (CONCAT17(v261,v260) >> 0x10) as [u8; 6];
            v215 = ((v260 as [u8; 7]) >> 8) as u8;
            v214 = v260 as u8;
            v150 = 1;
          }
          v250 = v206;
          v249 = v205;
          v98 = v99;
          v252 = v208;
          v251 = v207;
          v119 = v107;
          v256 = ((v210 as u32) >> 0x18) as u8;
          v255 = ((v210 as u32) >> 8) as u16;
          v254 = v210 as u8;
          v253 = v209;
          v258 = v211;
          v257 = v111;
          v260 = (CONCAT62(v213,CONCAT11(v118,v212)) >> 8) as [u8; 7];
          v259 = v212;
          v262 = (CONCAT62(v216,CONCAT11(v215,v214)) >> 8) as [u8; 7];
          v261 = v214;
          v100 = v108;
          v229 = v195;
          v102 = v114;
          v123 = CONCAT17(v197,v196);
          v149 = v136[0x40];
          v214 = (v248 >> 0x38) as u8;
          v213 = (v248 >> 8) as [u8; 6];
          v118 = v248 as u8;
          v208 = ((v245 as u64) >> 0x38) as u8;
          v207 = ((v245 as u64) >> 8) as [u8; 6];
          v107 = v245 as u8;
          v206 = ((v106 as u64) >> 0x38) as u8;
          v205 = ((v106 as u64) >> 8) as [u8; 6];
          v99 = v106 as u8;
          v212 = ((v247 as u64) >> 0x38) as u8;
          v211 = ((v247 as u64) >> 8) as [u8; 6];
          v111 = v247 as u8;
          v210 = ((v246 as u64) >> 0x20) as u32;
          v209 = v246 as u32;
          if 2 <= *((v151 + 0x90) as *mut u64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v151 + 0x70) as *mut u64),*((v151 + 0x90) as *mut u64) << 5,8);
          }
          if (*((v151 + 0x40) as *mut u8) == 0x1 && (2 <= *((v151 + 0x68) as *mut u64))) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v151 + 0x48) as *mut u64),*((v151 + 0x68) as *mut u64) << 5,8);
          }
          v123 = **((v151 + 0x30) as *mut *mut i64);
          **((v151 + 0x30) as *mut *mut i64) = v123 + -1;
          LORelease();
          if v123 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v151 + 0x30);
          }
          *((v151 + 0x28) as *mut *mut ()) = v100;
          *((v151 + 0x30) as *mut u64) = CONCAT17(v229,v102);
          *((v151 + 0x41) as *mut u64) = CONCAT17(v250,CONCAT61(v249,v98));
          *((v151 + 0x49) as *mut u64) = CONCAT17(v252,CONCAT61(v251,v119));
          *((v151 + 0x51) as *mut u64) = CONCAT17(v256,CONCAT25(v255,CONCAT14(v254,v253)));
          *((v151 + 0x59) as *mut u64) = CONCAT17(v259,CONCAT61(v258,v257));
          v24._1_7_ = v260;
          v24[0] = v259;
          v24[8] = v261;
          v24._9_7_ = v262;
          *((v151 + 0x60) as *mut [u8; 16]) = v24._0_16_;
          *((v151 + 0x70) as *mut u64) = CONCAT17(v206,CONCAT61(v205,v99));
          *((v151 + 0x78) as *mut u64) = CONCAT17(v208,CONCAT61(v207,v107));
          *((v151 + 0x38) as *mut i64) = v230;
          *((v151 + 0x40) as *mut u8) = v150;
          *((v151 + 0x80) as *mut u64) = CONCAT44(v210,v209);
          *((v151 + 0x88) as *mut u64) = CONCAT17(v212,CONCAT61(v211,v111));
          *((v151 + 0x90) as *mut u64) = CONCAT17(v214,CONCAT61(v213,v118));
          *((v151 + 0x98) as *mut u8) = v149;
        }
        else {
// label_105cd9280:
          v151 = *(CONCAT17(v195,v114) as *mut i64);
          *(CONCAT17(v195,v114) as *mut i64) = v151 + -1;
          LORelease();
// label_105cd9298:
          if v151 == 1 {
// label_105cd929c:
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v114);
          }
        }
// label_105cd9030:
        v136 = &mut v136[0x60];
        if !(v136 != v158) {
          break;
        }
      }
    }
    a2 = &mut v166[0x18];
    v140 = *a2 as *mut i64;
    v139 = v140 as i64 + v166[0x19] + 1;
    v123 = *v140;
    v151 = v166[0x1b];
    v146 = CONCAT17(-(0 <= v123),CONCAT16(-(b'\0' <= (((v123 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v123 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v123 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v123 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v123 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v123 as u64) >> 8) as u8)),-(b'\0' <= (v123 as u8))))))))) & 0x8080808080808080;
    v206 = ((v140 as u64) >> 0x38) as u8;
    v205 = ((v140 as u64) >> 8) as [u8; 6];
    v99 = v140 as u8;
    v208 = (v146 >> 0x38) as u8;
    v207 = (v146 >> 8) as [u8; 6];
    v107 = v146 as u8;
    v210 = ((&mut v140[1] as u64) >> 0x20) as u32;
    v209 = SUB84(&mut v140[1],0);
    v212 = ((v139 as u64) >> 0x38) as u8;
    v211 = ((v139 as u64) >> 8) as [u8; 6];
    v111 = v139 as u8;
    v214 = ((v151 as u64) >> 0x38) as u8;
    v213 = ((v151 as u64) >> 8) as [u8; 6];
    v118 = v151 as u8;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_NtNtB15_8worktree10FsTreeNodeEEE9from_iterB15_(v117,&mut v99);
    v143 = v117._0_8_;
    v133 = v117._8_8_;
    v165 = v117._8_8_ as *mut *const ();
    if v184._0_8_ == 0 {
// label_105cd9b80:
      if v143 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v143 * 0x28,8);
      }
      if 2 > v169 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116._0_8_,v169 << 5,8);
      return;
    }
    v163 = &mut v118;
    v162 = &mut v107;
    v134 = (v117._8_8_ + v184._0_8_ * 0x28) as *mut *const ();
    v131 = (&mut v98 as u64 | 1) as *mut u64;
    v156 = (*((a6 as i64 + 0x138) as *mut i64) + 0x10) as *mut [u8; 16];
    v164 = *a7 as *mut u64;
    v146 = a7[1];
    if (a7[4] as u64) <= 1 {
      v146 = a7[4];
    }
    v166 = (v146 << 5) as *mut i64;
    v137 = v117._8_8_ as *mut *const ();
    loop {
      v144 = *(v137 as *mut *mut ());
      v149 = v137[8] as u8;
      v33 = *(v137 as *mut [u8; 9]);
      v108 = *(&mut v137[9] as *mut *mut ());
      v114 = *(&mut v137[0x11] as *mut u64) as [u8; 7];
      v10._0_16_ = *(&mut v137[0x18] as *mut [u8; 16]);
      v198 = SUB167(v10._0_16_,9);
      v197 = SUB161(v10._0_16_,8);
      v196 = SUB167(v10._0_16_,1);
      v195 = SUB161(v10._0_16_,0);
      if v149 == 2 {
        /* kuna: unstructured goto to label_105cd9b80 */ panic!("kuna: unstructured goto to label_105cd9b80");
      }
      v241 = ((v108 as u64) >> 0x38) as u8;
      v240 = SUB87(v108,0);
      v242 = v114;
      v141 = SUB168(v10._0_16_,8);
      v208 = ((v108 as u64) >> 0x30) as u8;
      v207 = v108 as [u8; 6];
      v107 = ((v33 as [u8; 9]) >> 0x40) as u8;
      v206 = ((v33 as [u8; 9]) >> 0x38) as u8;
      v205 = ((v33 as [u8; 9]) >> 8) as [u8; 6];
      v99 = v33 as u8;
      v212 = SUB161(v10._0_16_,7);
      v211 = SUB166(v10._0_16_,1);
      v111 = v195;
      v4 = ((*(&mut v137[0x11] as *mut u64) as u64) >> 0x18) as u32;
      v130 = CONCAT71(v114,v241) as u32;
      v214 = SUB161(v10._0_16_,0xf);
      v213 = SUB166(v10._0_16_,9);
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(&mut v98,a6 as i64 + 0x110,&mut v99);
      if CONCAT17(v250,CONCAT61(v249,v98)) != -1 {
        v105 = CONCAT17(v250,CONCAT61(v249,v98));
        v186 = (CONCAT17(v252,CONCAT61(v251,v119)) >> 8) as [u8; 7];
        v120 = v119;
        v187 = CONCAT17(v256,CONCAT25(v255,CONCAT14(v254,v253)));
        v19[8] = v112;
        v19._0_8_ = v109 as u64;
        v19._9_7_ = v240;
        v139 = CONCAT71(v242,v241);
        v20[8] = v243;
        v20._0_8_ = v139;
        v20._9_7_ = v244;
        v229 = ((v240 as [u8; 7]) >> 0x30) as u8;
        v102 = SUB167(v19._0_16_,8);
        v100 = v109;
        v232 = ((v244 as [u8; 7]) >> 0x30) as u8;
        v231 = SUB167(v20._0_16_,8);
        v234 = (v110 >> 0x38) as u8;
        v233 = v110 as [u8; 7];
        v217 = ((v156 as u64) >> 0x38) as u8;
        v216 = ((v156 as u64) >> 8) as [u8; 6];
        v215 = v156 as u8;
        v219 = 0;
        v218 = 0;
        v107 = 2;
        v139 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&mut v99,&mut v100);
        if v139 != 0 { // branch-flip
          v138 = (v139 + 0x70) as *mut u8;
          v149 = *v138;
          v7 = v149 as u32 - 2;
          if v149 <= 1 {
            v7 = 1;
          }
          if v7 == 0 {
            /* kuna: unstructured goto to label_105cd97ec */ panic!("kuna: unstructured goto to label_105cd97ec");
          }
          if v7 & 0xff != 1 { // branch-flip
            v138 = (v139 + 0x78) as *mut u8;
            if *v138 & 1 == 0 {
              v151 = 0x78;
              /* kuna: unstructured goto to label_105cd9870 */ panic!("kuna: unstructured goto to label_105cd9870");
            }
// label_105cd9814:
            v141 = *(&mut v138[0x10] as *mut u64);
            v136 = *(&mut v138[8] as *mut *mut u8);
            if *(&mut v138[0x28] as *mut u64) <= 1 {
              v141 = *(&mut v138[0x28] as *mut u64);
              v136 = &mut v138[8];
            }
            v234 = 0;
            v233 = 0;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v100,v136,&mut v136[v141 * 0x20]);
            v141 = CONCAT17(v234,v233);
            v139 = CONCAT17(v229,v102);
            v152 = CONCAT17(v232,v231);
            v106 = v100;
            v246 = v230;
            v207 = ((v100 as u64) >> 0x10) as [u8; 6];
            v107 = ((v100 as u64) >> 8) as u8;
            v206 = v100 as u8;
            v210._0_3_ = ((v139 as u64) >> 0x28) as [u8; 3];
            v209 = (v102 >> 8) as u32;
            v208 = v102 as u8;
            v211 = ((v230 as u64) >> 0x10) as [u8; 6];
            v111 = ((v230 as u64) >> 8) as u8;
            v210._3_1_ = v230 as u8;
            v213 = ((v152 as u64) >> 0x10) as [u8; 6];
            v118 = ((v231 as [u8; 7]) >> 8) as u8;
            v212 = v231 as u8;
            v216 = (v141 >> 0x10) as [u8; 6];
            v215 = ((v233 as [u8; 7]) >> 8) as u8;
            v214 = v233 as u8;
            v149 = 1;
          }
          else {
            if v149 & 1 != 0 {
              /* kuna: unstructured goto to label_105cd9814 */ panic!("kuna: unstructured goto to label_105cd9814");
            }
            v151 = 0x70;
// label_105cd9870:
            v149 = 0;
            v139 += v151;
            v152 = *((v139 + 1) as *mut u64);
            v161 = *((v139 + 9) as *mut u64);
            v206 = ((v152 as u64) >> 0x38) as u8;
            v205 = ((v152 as u64) >> 8) as [u8; 6];
            v99 = v152 as u8;
            v208 = ((v161 as u64) >> 0x38) as u8;
            v207 = ((v161 as u64) >> 8) as [u8; 6];
            v107 = v161 as u8;
            v130 = *((v139 + 0x11) as *mut u32);
          }
          v16._4_4_ = v210;
          v16._0_4_ = v209;
          v16[8] = v111;
          v16._9_6_ = v211;
          v16[0xf] = v212;
          *v131 = CONCAT17(v206,CONCAT61(v205,v99));
          v131[1] = CONCAT17(v208,CONCAT61(v207,v107));
          *(&mut v131[2] as *mut [u8; 16]) = v16._0_16_;
          v18[1] = v118;
          v18[0] = v212;
          v18._2_6_ = v213;
          v18[8] = v214;
          v18[9] = v215;
          v18._10_6_ = v216;
          *((v131 as i64 + 0x1f) as *mut [u8; 16]) = v18._0_16_;
          v139 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a2,&mut v109);
          if v139 != 0 {
            /* kuna: unstructured goto to label_105cd98b4 */ panic!("kuna: unstructured goto to label_105cd98b4");
          }
// label_105cd9adc:
          if v149 == 1 {
// label_105cd9ae4:
            if 2 <= CONCAT17(v263,v262) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v252,CONCAT61(v251,v119)),CONCAT17(v263,v262) << 5,8);
            }
          }
        }
        else {
// label_105cd97ec:
          v149 = 2;
          v98 = 2;
          v139 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a2,&mut v109);
          if v139 == 0 {
            /* kuna: unstructured goto to label_105cd9adc */ panic!("kuna: unstructured goto to label_105cd9adc");
          }
// label_105cd98b4:
          if *((v139 + 0x40) as *mut u8) == 2 {
            if v149 == 2 {
              /* kuna: unstructured goto to label_105cd98c8 */ panic!("kuna: unstructured goto to label_105cd98c8");
            }
            /* kuna: unstructured goto to label_105cd9adc */ panic!("kuna: unstructured goto to label_105cd9adc");
          }
          if v149 != 2 {
            if *((v139 + 0x40) as *mut u8) != v149 {
              /* kuna: unstructured goto to label_105cd9adc */ panic!("kuna: unstructured goto to label_105cd9adc");
            }
            if v149 & 1 != 0 {
              v141 = *((v139 + 0x50) as *mut u64);
              v140 = *((v139 + 0x48) as *mut i64) as *mut i64;
              if *((v139 + 0x68) as *mut u64) <= 1 {
                v141 = *((v139 + 0x68) as *mut u64);
                v140 = (v139 + 0x48) as *mut i64;
              }
              v147 = CONCAT17(v256,CONCAT25(v255,CONCAT14(v254,v253)));
              v138 = CONCAT17(v252,CONCAT61(v251,v119)) as *mut u8;
              if CONCAT17(v263,v262) <= 1 {
                v147 = CONCAT17(v263,v262);
                v138 = &mut v119;
              }
              if v141 == v147 {
                if v141 != 0 {
                  v151 = 0;
                  loop {
                    if (*((v140 as i64 + v151) as *mut i64) != *(&mut v138[v151] as *mut i64) || (v142 = *((v140 as i64 + v151 + 8) as *mut u8), v142 != v138[v151 + 8])) {
                      /* kuna: unstructured goto to label_105cd9adc */ panic!("kuna: unstructured goto to label_105cd9adc");
                    }
                    if v142 != 0 { // branch-flip
                      if *((v140 as i64 + v151 + 0x11) as *mut i64) != *(&mut v138[v151 + 0x11] as *mut i64) || *((v140 as i64 + v151 + 9) as *mut i64) != *(&mut v138[v151 + 9] as *mut i64) {
                        /* kuna: unstructured goto to label_105cd9adc */ panic!("kuna: unstructured goto to label_105cd9adc");
                      }
                    }
                    else if (*((v140 as i64 + v151 + 9) as *mut i64) != *(&mut v138[v151 + 9] as *mut i64) || *((v140 as i64 + v151 + 0x11) as *mut i64) != *(&mut v138[v151 + 0x11] as *mut i64)) || *((v140 as i64 + v151 + 0x19) as *mut i32) != *(&mut v138[v151 + 0x19] as *mut i32) {
                      /* kuna: unstructured goto to label_105cd9adc */ panic!("kuna: unstructured goto to label_105cd9adc");
                    }
                    v151 += 0x20;
                    v141 -= 1;
                    if !(v141 != 0) {
                      break;
                    }
                  }
                }
                /* kuna: unstructured goto to label_105cd98c8 */ panic!("kuna: unstructured goto to label_105cd98c8");
              }
              /* kuna: unstructured goto to label_105cd9ae4 */ panic!("kuna: unstructured goto to label_105cd9ae4");
            }
            if (*((v139 + 0x41) as *mut i64) != CONCAT17(v119,CONCAT16(v250,v249)) || *((v139 + 0x49) as *mut i64) != CONCAT17(v253 as u8,CONCAT16(v252,v251))) || *((v139 + 0x51) as *mut i32) != CONCAT13(v254,v253._1_3_) {
              /* kuna: unstructured goto to label_105cd9b00 */ panic!("kuna: unstructured goto to label_105cd9b00");
            }
// label_105cd98c8:
            if 2 <= v146 { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v144 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v166,8) as *mut ();
              if v144 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_105cd9c58 */ panic!("kuna: unstructured goto to label_105cd9c58");
              }
              memcpy(v144,v164,v166 as u64);
              v214 = (v146 >> 0x38) as u8;
              v213 = (v146 >> 8) as [u8; 6];
              v118 = v146 as u8;
              v206 = ((v144 as u64) >> 0x38) as u8;
              v205 = ((v144 as u64) >> 8) as [u8; 6];
              v99 = v144 as u8;
              v141 = *((v139 + 0x90) as *mut u64);
            }
            else {
              memcpy(&mut v99,v164,v166 as u64);
              v141 = *((v139 + 0x90) as *mut u64);
            }
            if 2 <= v141 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v139 + 0x70) as *mut u64),v141 << 5,8);
            }
            v17._4_4_ = v210;
            v17._0_4_ = v209;
            v17[8] = v111;
            v17._9_6_ = v211;
            v17[0xf] = v212;
            *((v139 + 0x70) as *mut u64) = CONCAT17(v206,CONCAT61(v205,v99));
            *((v139 + 0x78) as *mut u64) = CONCAT17(v208,CONCAT61(v207,v107));
            *((v139 + 0x80) as *mut [u8; 16]) = v17._0_16_;
            *((v139 + 0x90) as *mut u64) = CONCAT17(v214,CONCAT61(v213,v118));
            v208 = ((v186 as [u8; 7]) >> 0x30) as u8;
            v207 = v186 as [u8; 6];
            v107 = v120;
            v142 = ((v105 as u64) >> 0x38) as u8;
            v27 = ((v105 as u64) >> 8) as [u8; 6];
            v149 = v105 as u8;
            v210 = ((v187 as u64) >> 0x20) as u32;
            v209 = v187 as u32;
            v151 = **((v139 + 0x30) as *mut *mut i64);
            **((v139 + 0x30) as *mut *mut i64) = v151 + -1;
            LORelease();
            if v151 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v139 + 0x30);
            }
            v14._1_6_ = v205;
            v14[0] = v99;
            v14[7] = v206;
            v14[8] = v107;
            v14._9_6_ = v207;
            v14[0xf] = v208;
            *((v139 + 0x28) as *mut [u8; 16]) = v14._0_16_;
            *((v139 + 0x38) as *mut u64) = CONCAT44(v210,v209);
            if (v98 == 1 && (2 <= CONCAT17(v263,v262))) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v252,CONCAT61(v251,v119)),CONCAT17(v263,v262) << 5,8);
            }
            /* kuna: unstructured goto to label_105cd9704 */ panic!("kuna: unstructured goto to label_105cd9704");
          }
        }
// label_105cd9b00:
        if v105 != 0 { // branch-flip
          v139 = *(CONCAT71(v186,v120) as *mut i64);
          *(CONCAT71(v186,v120) as *mut i64) = v139 + -1;
          LORelease();
        }
        else {
          v139 = *(CONCAT71(v186,v120) as *mut i64);
          *(CONCAT71(v186,v120) as *mut i64) = v139 + -1;
          LORelease();
        }
        if v139 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v120);
        }
      }
// label_105cd9704:
      v137 = &mut v137[0x28];
      if v137 == v134 {
        /* kuna: unstructured goto to label_105cd9b80 */ panic!("kuna: unstructured goto to label_105cd9b80");
      }
    }
  }
  v134 = *(&mut v163[0x90] as *mut *mut *const ());
  v151 = *(v162 as *mut i64);
  v139 = *((a6 as i64 + 0x138) as *mut i64) + 0x10;
  v141 = a7[1];
  v131 = *a7 as *mut u64;
  if (a7[4] as u64) <= 1 {
    v141 = a7[4];
    v131 = a7;
  }
  v147 = v141 << 5;
  v124 = v170;
// label_105cd848c:
  v156 = &mut v124[4][8] as *mut [u8; 16];
  v180._0_16_ = *v124;
  v143 = *(v124[1] as *mut u64);
  v123 = *(&mut v124[1][8] as *mut i64);
  v181 = v143;
  if v123 == 2 {
    /* kuna: unstructured goto to label_105cd8f08 */ panic!("kuna: unstructured goto to label_105cd8f08");
  }
  v133 = v180._8_8_;
  v182 = v180._0_8_;
  v104 = v180._8_8_ as *mut i64;
  v117._0_16_ = v124[2];
  v184._0_16_ = v124[3];
  v185 = *(v124[4] as *mut u64);
  v183 = v143;
  v10._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name((v180._8_8_ + 0x10) as *mut i64,v143);
  v154 = SUB168(v10._0_16_,8);
  v144 = SUB168(v10._0_16_,0);
  if v144 != core::ptr::null_mut__ { // branch-flip
    v10._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent((v133 + 0x10) as *mut i64,v143);
    if (SUB168(v10._0_16_,0) != 0 && (SUB168(v10._0_16_,8) != 0)) {
      v10._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(SUB168(v10._0_16_,0),SUB168(v10._0_16_,8));
      v148 = SUB168(v10._0_16_,8);
      v229 = SUB161(v10._0_16_,7);
      v102 = SUB167(v10._0_16_,0);
      v100 = 0x1 as *mut ();
      v148 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a6 as i64 + 0x110,&mut v100);
      if v148 != 0 {
        v2 = *((v148 + 0x28) as *mut u64);
        v140 = *((v148 + 0x20) as *mut i64) as *mut i64;
        if *((v148 + 0x18) as *mut u64) <= 1 {
          v2 = *((v148 + 0x18) as *mut u64);
          v140 = (v148 + 0x20) as *mut i64;
        }
        v148 = v2 * 0x58;
        v124 = &mut v140[-0xb] as *mut [u8; 16];
        loop {
          v145 = v124;
          if v148 == 0 {
            /* kuna: unstructured goto to label_105cd85c8 */ panic!("kuna: unstructured goto to label_105cd85c8");
          }
          v124 = &mut v145[5][8] as *mut [u8; 16];
          v148 -= 0x58;
          if !(v145[10][8] != 0x1) {
            break;
          }
        }
        if v145[6][8] != 0x2 {
          v152 = *(&mut v145[6][9] as *mut u64);
          v161 = *(&mut v145[7][1] as *mut u64);
          v10._0_16_ = *(&mut v145[7][8] as *mut [u8; 16]);
          v217 = SUB161(v10._0_16_,0xf);
          v216 = SUB166(v10._0_16_,9);
          v215 = SUB161(v10._0_16_,8);
          v214 = SUB161(v10._0_16_,7);
          v213 = SUB166(v10._0_16_,1);
          v111 = ((v152 as u64) >> 0x38) as u8;
          v210 = ((v152 as u64) >> 0x18) as u32;
          v209._1_3_ = v152 as [u8; 3];
          v118 = ((v161 as u64) >> 0x38) as u8;
          v212 = ((v161 as u64) >> 0x30) as u8;
          v211 = v161 as [u8; 6];
          v10._0_16_ = *v124;
          v208 = SUB161(v10._0_16_,0xf);
          v207 = SUB166(v10._0_16_,9);
          v107 = SUB161(v10._0_16_,8);
          v206 = SUB161(v10._0_16_,7);
          v205 = SUB166(v10._0_16_,1);
          v99 = SUB161(v10._0_16_,0);
          v209 = CONCAT31(v209._1_3_,v145[6][8]);
          v219 = ((v124 as u64) >> 8) as [u8; 7];
          v218 = SUB81(v124,0);
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&mut v98,&mut v145[0xb],&mut v140[v2 * 0xb],&mut v99);
          if (v253 as u8 != 0x2 && (v149 = *((v264 + 0x10) as *mut u8), v149 != 2)) {
            v105 = *((v264 + 8) as *mut i64);
            v193 = *((v264 + 0x2f) as *mut u8);
            v192 = *((v264 + 0x2d) as *mut u16);
            v191 = *((v264 + 0x29) as *mut u32);
            v10._0_16_ = *((v264 + 0x11) as *mut [u8; 16]);
            v188 = SUB161(v10._0_16_,0xf);
            v187 = SUB168(v10._0_16_,7);
            v186 = SUB167(v10._0_16_,0);
            v190 = ((*((v264 + 0x21) as *mut u64) as u64) >> 0x38) as u8;
            v189 = *((v264 + 0x21) as *mut u64) as [u8; 7];
            v148 = *(CONCAT17(v229,v102) as *mut i64);
            *(CONCAT17(v229,v102) as *mut i64) = v148 + -1;
            LORelease();
            v120 = v149;
            if v148 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v102);
            }
            /* kuna: unstructured goto to label_105cd8630 */ panic!("kuna: unstructured goto to label_105cd8630");
          }
        }
      }
// label_105cd85c8:
      v123 = *(CONCAT17(v229,v102) as *mut i64);
      *(CONCAT17(v229,v102) as *mut i64) = v123 + -1;
      LORelease();
      if v123 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v102);
      }
      /* kuna: unstructured goto to label_105cd8d28 */ panic!("kuna: unstructured goto to label_105cd8d28");
    }
    v10._0_16_ = *(&mut a2[0x13] as *mut [u8; 16]);
    v187 = a2[0x15];
    v186 = SUB167(v10._0_16_,9);
    v120 = SUB161(v10._0_16_,8);
    v105 = SUB168(v10._0_16_,0);
    v189 = ((a2[0x16] as u64) >> 8) as [u8; 7];
    v188 = a2[0x16] as u8;
    v148 = a2[0x17];
    v193 = ((v148 as u64) >> 0x38) as u8;
    v192 = ((v148 as u64) >> 0x28) as u16;
    v191 = ((v148 as u64) >> 8) as u32;
    v190 = v148 as u8;
// label_105cd8630:
    v122 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&mut a2[0x18],&mut v105);
    v142 = v199;
    v13 = v198;
    v149 = v195;
    v22 = v114;
    if v122 == 0 {
      /* kuna: unstructured goto to label_105cd8d28 */ panic!("kuna: unstructured goto to label_105cd8d28");
    }
    v195 = SUB161(v117._0_16_,0xf);
    v114 = SUB167(v117._0_16_,8);
    v199 = SUB161(v184._0_16_,0xf);
    v198 = SUB167(v184._0_16_,8);
    a2 = v166;
    if v123 != 1 { // branch-flip
      v100 = v117._0_8_ as *mut ();
      v230 = v184._0_8_;
      v234 = ((v185 as u64) >> 0x38) as u8;
      v233 = v185 as [u8; 7];
      v252 = ((v186 as [u8; 7]) >> 0x30) as u8;
      v251 = v186 as [u8; 6];
      v119 = v120;
      v30 = ((v105 as u64) >> 0x38) as u8;
      v27 = ((v105 as u64) >> 8) as [u8; 6];
      v28 = v105 as u8;
      v259 = ((v189 as [u8; 7]) >> 0x30) as u8;
      v258 = v189 as [u8; 6];
      v257 = v188;
      v32 = ((v187 as u64) >> 0x38) as u8;
      v31 = ((v187 as u64) >> 0x28) as u16;
      v150 = ((v187 as u64) >> 0x20) as u8;
      v130 = v187 as u32;
      v12 = CONCAT25(v192,CONCAT41(v191,v190));
      v261 = v193;
      v10._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v154);
      v140 = SUB168(v10._0_16_,8);
      v138 = SUB168(v10._0_16_,0);
      if v140 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v136 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v140,v138) as *mut u8;
      }
      if v136 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105cd9c30 */ panic!("kuna: unstructured goto to label_105cd9c30");
      }
      v136[0] = 1;
      v136[1] = 0;
      v136[2] = 0;
      v136[3] = 0;
      v136[4] = 0;
      v136[5] = 0;
      v136[6] = 0;
      v136[7] = 0;
      v136[8] = 1;
      v136[9] = 0;
      v136[10] = 0;
      v136[0xb] = 0;
      v136[0xc] = 0;
      v136[0xd] = 0;
      v136[0xe] = 0;
      v136[0xf] = 0;
      memcpy(&mut v136[0x10],v144,v154);
      v208 = SUB161(v117._0_16_,0xf);
      v207 = SUB166(v117._0_16_,9);
      v107 = SUB161(v117._0_16_,8);
      v206 = SUB161(v117._0_16_,7);
      v205 = SUB166(v117._0_16_,1);
      v99 = SUB161(v117._0_16_,0);
      v212 = SUB161(v184._0_16_,0xf);
      v211 = SUB166(v184._0_16_,9);
      v111 = SUB161(v184._0_16_,8);
      v210 = SUB164(v184._0_16_,4);
      v209 = SUB164(v184._0_16_,0);
      v214 = ((v185 as u64) >> 0x38) as u8;
      v213 = ((v185 as u64) >> 8) as [u8; 6];
      v118 = v185 as u8;
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree8relocate(v166,&mut v99,&mut v98,v136,v154);
      (*v134)(&mut v98,v164,(v133 + 0x10) as *mut i64,v143);
      if CONCAT17(v250,CONCAT61(v249,v98)) != 2 { // branch-flip
        v21._1_6_ = v249;
        v21[0] = v98;
        v21[7] = v250;
        v21[8] = v119;
        v21._9_6_ = v251;
        v21[0xf] = v252;
        v23[4] = v254;
        v23._0_4_ = v253;
        v23._5_2_ = v255;
        v23[7] = v256;
        v23[8] = v257;
        v23._9_6_ = v258;
        v23[0xf] = v259;
        v194 = CONCAT17(v261,v260);
        if v182 != 1 {
          v26._8_8_ = 0;
          v26._0_8_ = v23._8_8_;
          v23._0_16_ = v26._0_16_ << 0x40;
        }
        __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree8set_stat(v166,&mut v100,v21);
      }
      else {
        v154 = CONCAT17(v252,CONCAT61(v251,v119));
        v149 = v119 & 3;
        v140 = (CONCAT61(v251,v119) as u64 & 3) as *mut i64;
        if 2 <= v140 { // branch-flip
          if v140 != 0x3 as *mut i64 { // branch-flip
            v138 = (v154 >> 0x20) as *mut u8;
            v137 = *((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ());
            if (*v137)(v138) & 0xff == 0 {
// label_105cd87b4:
              v208 = SUB161(v117._0_16_,0xf);
              v207 = SUB166(v117._0_16_,9);
              v107 = SUB161(v117._0_16_,8);
              v206 = SUB161(v117._0_16_,7);
              v205 = SUB166(v117._0_16_,1);
              v99 = SUB161(v117._0_16_,0);
              v212 = SUB161(v184._0_16_,0xf);
              v211 = SUB166(v184._0_16_,9);
              v111 = SUB161(v184._0_16_,8);
              v210 = SUB164(v184._0_16_,4);
              v209 = SUB164(v184._0_16_,0);
              v214 = ((v185 as u64) >> 0x38) as u8;
              v213 = ((v185 as u64) >> 8) as [u8; 6];
              v118 = v185 as u8;
              __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v106,v166,&mut v99);
              v123 = v245;
              v144 = v106;
              if v246 != 0 {
                v148 = v246 * 0x28;
                v125 = (v245 + 9) as *mut u64;
                loop {
                  v142 = *((v125 as i64 + -1) as *mut u8);
                  if v142 == 2 {
                    break;
                  }
                  v143 = *((v125 as i64 + -9) as *mut u64);
                  v206 = ((v143 as u64) >> 0x38) as u8;
                  v205 = ((v143 as u64) >> 8) as [u8; 6];
                  v99 = v143 as u8;
                  v143 = *v125;
                  v209._0_1_ = ((v143 as u64) >> 0x38) as u8;
                  v208 = ((v143 as u64) >> 0x30) as u8;
                  v207 = v143 as [u8; 6];
                  v210 = ((v125[1] as u64) >> 0x18) as u32;
                  v209._1_3_ = v125[1] as [u8; 3];
                  v10._0_16_ = *((v125 as i64 + 0xf) as *mut [u8; 16]);
                  v214 = SUB161(v10._0_16_,0xf);
                  v213 = SUB166(v10._0_16_,9);
                  v118 = SUB161(v10._0_16_,8);
                  v212 = SUB161(v10._0_16_,7);
                  v211 = SUB166(v10._0_16_,1);
                  v111 = SUB161(v10._0_16_,0);
                  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(v166,&mut v99);
                  v125 = &mut v125[5];
                  v148 -= 0x28;
                  if !(v148 != 0) {
                    break;
                  }
                }
              }
              if v144 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v123,v144 as i64 * 0x28,8);
              }
              __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(v166,&mut v100);
              if (2 <= ((v140 as i64 - 2) as u64) && (v149 != 0)) {
                v123 = v154 - 1;
                v208 = ((v123 as u64) >> 0x38) as u8;
                v207 = ((v123 as u64) >> 8) as [u8; 6];
                v107 = v123 as u8;
                v99 = 3;
                __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v107);
              }
              /* kuna: unstructured goto to label_105cd8b70 */ panic!("kuna: unstructured goto to label_105cd8b70");
            }
          }
          else if v251 & 0xff000000 == 0 {
            /* kuna: unstructured goto to label_105cd87b4 */ panic!("kuna: unstructured goto to label_105cd87b4");
          }
        }
        else {
          if v119 & 3 != 0 { // branch-flip
            v5 = *((v154 + 0x1f) as *mut u8);
          }
          else {
            v5 = *((v154 + 0x10) as *mut u8);
          }
          if v5 == b'\0' {
            /* kuna: unstructured goto to label_105cd87b4 */ panic!("kuna: unstructured goto to label_105cd87b4");
          }
        }
        v10._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc((v133 + 0x10) as *mut i64,v143);
        v127 = SUB168(v10._0_16_,0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v124 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v124 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105cd9c24 */ panic!("kuna: unstructured goto to label_105cd9c24");
        }
        v159._8_8_ = 1;
        v159._0_8_ = 1;
        *v124 = v159._0_16_;
        *(v124[1] as *mut u64) = v154;
        if v151 != 0 { // branch-flip
          v154 = *((v151 + 0x20) as *mut u64);
          loop {
            if 0 <= (v154 as i64) {
              /* kuna: unstructured goto to label_105cd8b88 */ panic!("kuna: unstructured goto to label_105cd8b88");
            }
            if (v154 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
              /* kuna: unstructured goto to label_105cd9bd8 */ panic!("kuna: unstructured goto to label_105cd9bd8");
            }
            v1 = v154 + 1;
            v2 = *((v151 + 0x20) as *mut u64);
            v3 = v2 != v154;
            v154 = v2;
            if !(v3) {
              break;
            }
          }
          *((v151 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v125 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
          if v125 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105cd9c48 */ panic!("kuna: unstructured goto to label_105cd9c48");
          }
          *v125 = 0;
          v125[1] = v124 as u64;
          v125[3] = v127 as u64;
          v125[4] = SUB168(v10._0_16_,8);
          v125[5] = 0;
          LOAcquire();
          v123 = *((v151 + 0x10) as *mut i64);
          *((v151 + 0x10) as *mut i64) = v125 as i64;
          LORelease();
          *((v123 + 0x28) as *mut *mut u64) = v125;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v151 + 0x30);
        }
        else {
// label_105cd8b88:
          v206 = 0;
          v205 = 0;
          v99 = 0;
          v208 = ((v124 as u64) >> 0x38) as u8;
          v207 = ((v124 as u64) >> 8) as [u8; 6];
          v107 = v124 as u8;
          v212 = SUB161(v10._0_16_,7);
          v211 = SUB166(v10._0_16_,1);
          v111 = SUB161(v10._0_16_,0);
          v214 = SUB161(v10._0_16_,0xf);
          v213 = SUB166(v10._0_16_,9);
          v118 = SUB161(v10._0_16_,8);
          v215 = 1;
          v123 = *v127;
          *v127 = v123 + -1;
          LORelease();
          if v123 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v111);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb8worktree22WorktreeMountErrorKindEBF_(&mut v99);
        }
      }
    }
    else {
      v197 = SUB161(v184._0_16_,7);
      v196 = SUB167(v184._0_16_,0);
      v200 = v185;
      v108 = v117._0_8_ as *mut ();
      (*v134)(&mut v98,v164,(v133 + 0x10) as *mut i64,v143);
      if CONCAT17(v250,CONCAT61(v249,v98)) == 2 {
        v138 = CONCAT17(v252,CONCAT61(v251,v119)) as *mut u8;
        v149 = v119 & 3;
        v140 = (CONCAT61(v251,v119) as u64 & 3) as *mut i64;
        if 2 <= v140 { // branch-flip
          v154 = (v138 as u64) >> 0x20;
          if v140 != 0x3 as *mut i64 {
            v154 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v154);
          }
          if v154 & 0xff == 0 {
// label_105cd8cec:
            if (2 <= ((v140 as i64 - 2) as u64) && (v149 != 0)) {
              v138 = &mut v138[-1];
              v208 = ((v138 as u64) >> 0x38) as u8;
              v207 = ((v138 as u64) >> 8) as [u8; 6];
              v107 = v138 as u8;
              v99 = 3;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v107);
            }
            /* kuna: unstructured goto to label_105cd8d28 */ panic!("kuna: unstructured goto to label_105cd8d28");
          }
        }
        else {
          if v119 & 3 != 0 { // branch-flip
            v142 = v138[0x1f];
          }
          else {
            v142 = v138[0x10];
          }
          if v6 == 0 {
            /* kuna: unstructured goto to label_105cd8cec */ panic!("kuna: unstructured goto to label_105cd8cec");
          }
        }
        v10._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc((v133 + 0x10) as *mut i64,v143);
        v127 = SUB168(v10._0_16_,0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v124 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v124 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105cd9c24 */ panic!("kuna: unstructured goto to label_105cd9c24");
        }
        v9._8_8_ = 1;
        v9._0_8_ = 1;
        *v124 = v9._0_16_;
        *(v124[1] as *mut *mut u8) = v138;
        if v151 != 0 {
          v154 = *((v151 + 0x20) as *mut u64);
          loop {
            if 0 <= (v154 as i64) {
              /* kuna: unstructured goto to label_105cd8b20 */ panic!("kuna: unstructured goto to label_105cd8b20");
            }
            if (v154 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
              /* kuna: unstructured goto to label_105cd9bd8 */ panic!("kuna: unstructured goto to label_105cd9bd8");
            }
            v1 = v154 + 1;
            v2 = *((v151 + 0x20) as *mut u64);
            v3 = v2 != v154;
            v154 = v2;
            if !(v3) {
              break;
            }
          }
          *((v151 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v125 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
          if v125 != core::ptr::null_mut__ {
            *v125 = 0;
            v125[1] = v124 as u64;
            v125[3] = v127 as u64;
            v125[4] = SUB168(v10._0_16_,8);
            v125[5] = 0;
            LOAcquire();
            v123 = *((v151 + 0x10) as *mut i64);
            *((v151 + 0x10) as *mut i64) = v125 as i64;
            LORelease();
            *((v123 + 0x28) as *mut *mut u64) = v125;
            __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v151 + 0x30);
            /* kuna: unstructured goto to label_105cd8d28 */ panic!("kuna: unstructured goto to label_105cd8d28");
          }
          /* kuna: unstructured goto to label_105cd9c48 */ panic!("kuna: unstructured goto to label_105cd9c48");
        }
// label_105cd8b20:
        v206 = 0;
        v205 = 0;
        v99 = 0;
        v208 = ((v124 as u64) >> 0x38) as u8;
        v207 = ((v124 as u64) >> 8) as [u8; 6];
        v107 = v124 as u8;
        v212 = SUB161(v10._0_16_,7);
        v211 = SUB166(v10._0_16_,1);
        v111 = SUB161(v10._0_16_,0);
        v214 = SUB161(v10._0_16_,0xf);
        v213 = SUB166(v10._0_16_,9);
        v118 = SUB161(v10._0_16_,8);
        v215 = 1;
        v123 = *v127;
        *v127 = v123 + -1;
        LORelease();
        if v123 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v111);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb8worktree22WorktreeMountErrorKindEBF_(&mut v99);
        /* kuna: unstructured goto to label_105cd8d28 */ panic!("kuna: unstructured goto to label_105cd8d28");
      }
      v143 = CONCAT17(v250,CONCAT61(v249,v98));
      v133 = CONCAT17(v252,CONCAT61(v251,v119));
      v152 = CONCAT17(v256,CONCAT25(v255,CONCAT14(v254,v253)));
      v161 = CONCAT17(v259,CONCAT61(v258,v257));
      v25 = CONCAT17(v261,v260);
      if v182 != 1 { // branch-flip
        v202 = 0;
        v130 = 1;
        if v182 != 0 {
          v130 = 2;
        }
      }
      else {
        v130 = 0;
      }
      v155 = &mut v108;
      v252 = SUB161(v117._0_16_,0xf);
      v251 = SUB166(v117._0_16_,9);
      v119 = SUB161(v117._0_16_,8);
      v250 = SUB161(v117._0_16_,7);
      v249 = SUB166(v117._0_16_,1);
      v98 = SUB161(v117._0_16_,0);
      v259 = SUB161(v184._0_16_,0xf);
      v258 = SUB166(v184._0_16_,9);
      v257 = SUB161(v184._0_16_,8);
      v256 = SUB161(v184._0_16_,7);
      v255 = SUB162(v184._0_16_,5);
      v254 = SUB161(v184._0_16_,4);
      v253 = SUB164(v184._0_16_,0);
      v261 = ((v185 as u64) >> 0x38) as u8;
      v260 = v185 as [u8; 7];
      v217 = ((v139 as u64) >> 0x38) as u8;
      v150 = v217;
      v216 = ((v139 as u64) >> 8) as [u8; 6];
      v215 = v139 as u8;
      v219 = 0;
      v218 = 0;
      v107 = 2;
      v123 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&mut v99,&mut v98);
      if v123 != 0 { // branch-flip
        v138 = (v123 + 0x70) as *mut u8;
        if 2 <= *v138 {
          v138 = core::ptr::null_mut__;
        }
        if v141 > 1 {
          /* kuna: unstructured goto to label_105cd8bd8 */ panic!("kuna: unstructured goto to label_105cd8bd8");
        }
// label_105cd8a2c:
        memcpy(&mut v109,v131,v147);
        v135 = &mut v110;
      }
      else {
        v138 = core::ptr::null_mut__;
        if 2 > v141 {
          /* kuna: unstructured goto to label_105cd8a2c */ panic!("kuna: unstructured goto to label_105cd8a2c");
        }
// label_105cd8bd8:
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v126 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v147,8) as *mut ();
        if v126 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v147);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v155);
        }
        memcpy(v126,v131,v147);
        v109 = v126;
        v135 = &mut v112 as *mut u64;
      }
      *v135 = v141;
      v229 = SUB161(v117._0_16_,0xf);
      v102 = SUB167(v117._0_16_,8);
      v100 = SUB168(v117._0_16_,0);
      v232 = SUB161(v184._0_16_,0xf);
      v231 = SUB167(v184._0_16_,8);
      v230 = SUB168(v184._0_16_,0);
      v234 = ((v185 as u64) >> 0x38) as u8;
      v233 = v185 as [u8; 7];
      v262 = v139 as [u8; 7];
      v264 = 0;
      v149 = 2;
      v119 = 2;
      v123 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&mut v98,&mut v100);
      if v123 != 0 {
        v136 = (v123 + 0x70) as *mut u8;
        v142 = *v136;
        v7 = v142 as u32 - 2;
        if v142 <= 1 {
          v7 = 1;
        }
        if v7 != 0 {
          if v7 & 0xff != 1 { // branch-flip
            v136 = (v123 + 0x78) as *mut u8;
            if *v136 & 1 == 0 {
              v148 = 0x78;
              /* kuna: unstructured goto to label_105cd8dc0 */ panic!("kuna: unstructured goto to label_105cd8dc0");
            }
// label_105cd8d6c:
            v2 = *(&mut v136[0x10] as *mut u64);
            v158 = *(&mut v136[8] as *mut *mut u8);
            if *(&mut v136[0x28] as *mut u64) <= 1 {
              v2 = *(&mut v136[0x28] as *mut u64);
              v158 = &mut v136[8];
            }
            v234 = 0;
            v233 = 0;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&mut v100,v158,&mut v158[v2 * 0x20]);
            v2 = CONCAT17(v234,v233);
            v123 = CONCAT17(v229,v102);
            v143 = CONCAT17(v232,v231);
            v106 = v100;
            v246 = v230;
            v251 = ((v100 as u64) >> 0x10) as [u8; 6];
            v119 = ((v100 as u64) >> 8) as u8;
            v250 = v100 as u8;
            v255 = ((v123 as u64) >> 0x30) as u16;
            v254 = (v102 >> 0x28) as u8;
            v253 = (v102 >> 8) as u32;
            v252 = v102 as u8;
            v258 = ((v230 as u64) >> 0x10) as [u8; 6];
            v257 = ((v230 as u64) >> 8) as u8;
            v256 = v230 as u8;
            v260 = ((v143 as u64) >> 8) as [u8; 7];
            v259 = v231 as u8;
            v262 = (v2 >> 8) as [u8; 7];
            v261 = v233 as u8;
            v149 = 1;
          }
          else {
            if v142 & 1 != 0 {
              /* kuna: unstructured goto to label_105cd8d6c */ panic!("kuna: unstructured goto to label_105cd8d6c");
            }
            v148 = 0x70;
// label_105cd8dc0:
            v149 = 0;
            v123 += v148;
            v143 = *((v123 + 1) as *mut u64);
            v133 = *((v123 + 9) as *mut u64);
            v250 = ((v143 as u64) >> 0x38) as u8;
            v249 = ((v143 as u64) >> 8) as [u8; 6];
            v98 = v143 as u8;
            v252 = ((v133 as u64) >> 0x38) as u8;
            v251 = ((v133 as u64) >> 8) as [u8; 6];
            v119 = v133 as u8;
            v4 = *((v123 + 0x11) as *mut u32);
          }
          v126 = CONCAT17(v250,CONCAT61(v249,v98)) as *mut ();
          v22 = CONCAT61(v251,v119);
          v123 = CONCAT17(v256,CONCAT25(v255,CONCAT14(v254,v253)));
          v13 = CONCAT61(v258,v257);
          v229 = v252;
          v235 = v262;
          v234 = v261;
        }
      }
      v123 = *v104;
      *v104 = v123 + 1;
      if v123 <= -1 {
        (*(SoftwareBreakpoint(1,0x105cd9c58) as *mut *const ()))();
        return;
      }
      if v138 != core::ptr::null_mut__ { // branch-flip
        v142 = v138[0x78];
      }
      else {
        v142 = 0;
      }
      v133 = CONCAT71(v240,v112);
      v152 = CONCAT71(v242,v241);
      v161 = CONCAT71(v244,v243);
      v223 = v109;
      v227 = v110;
      v118 = ((v100 as u64) >> 0x38) as u8;
      v212 = ((v100 as u64) >> 0x30) as u8;
      v211 = SUB86(v100,0);
      v215 = v229;
      v214 = (v102 >> 0x30) as u8;
      v213 = v102 as [u8; 6];
      v218 = ((v230 as u64) >> 0x38) as u8;
      v217 = ((v230 as u64) >> 0x30) as u8;
      v216 = v230 as [u8; 6];
      v219 = v231;
      v143 = CONCAT71(v235,v234);
      v221 = v233;
      v220 = v232;
      v206 = ((v182 as u64) >> 0x38) as u8;
      v205 = ((v182 as u64) >> 8) as [u8; 6];
      v99 = v182 as u8;
      v208 = ((v104 as u64) >> 0x38) as u8;
      v207 = ((v104 as u64) >> 8) as [u8; 6];
      v107 = v104 as u8;
      v210 = ((v183 as u64) >> 0x20) as u32;
      v209 = v183 as u32;
      v142 &= 1;
      v252 = ((v186 as [u8; 7]) >> 0x30) as u8;
      v251 = v186 as [u8; 6];
      v119 = v120;
      v30 = ((v105 as u64) >> 0x38) as u8;
      v27 = ((v105 as u64) >> 8) as [u8; 6];
      v28 = v105 as u8;
      v259 = ((v189 as [u8; 7]) >> 0x30) as u8;
      v258 = v189 as [u8; 6];
      v257 = v188;
      v32 = ((v187 as u64) >> 0x38) as u8;
      v31 = ((v187 as u64) >> 0x28) as u16;
      v150 = ((v187 as u64) >> 0x20) as u8;
      v4 = v187 as u32;
      v13 = CONCAT25(v192,CONCAT41(v191,v190));
      v261 = v193;
      v10._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v154);
      v138 = SUB168(v10._0_16_,8);
      v140 = SUB168(v10._0_16_,0);
      if v138 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v127 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v138,v140) as *mut i64;
      }
      if v127 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_105cd9c3c */ panic!("kuna: unstructured goto to label_105cd9c3c");
      }
      *v127 = 1;
      v127[1] = 1;
      memcpy(&mut v127[2],v144,v154);
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6insert(v166,&mut v108,&mut v98,v127,v154,v130,&mut v113,&mut v99);
    }
// label_105cd8b70:
    v121 = *v104;
    *v104 = v121 + -1;
    LORelease();
  }
  else {
// label_105cd8d28:
    if v182 != 0 {
      /* kuna: unstructured goto to label_105cd8b70 */ panic!("kuna: unstructured goto to label_105cd8b70");
    }
    v121 = *v104;
    *v104 = v121 + -1;
    LORelease();
  }
  if v121 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v104);
  }
  v124 = v156;
  if v156 == v153 {
    /* kuna: unstructured goto to label_105cd8f6c */ panic!("kuna: unstructured goto to label_105cd8f6c");
  }
  /* kuna: unstructured goto to label_105cd848c */ panic!("kuna: unstructured goto to label_105cd848c");
// label_105cd9bd8:
  v146 = SUB168(__RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finisheda_newly_constructed_mount_owns_its_error_streamrepository_index_exceeds_SQLite_integer_rangeINSERT_OR_REPLACE_INTO_app_repositories_n__________id__repository_index__state__n_________VALUES__________SELECT_id__repository_index__state_n_________FROM_app_repositories_n_________ORDER_BY_repository_indexidinvalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x46,0x109946910),8);
  a2 = v166;
// label_105cd9bf0:
  if v146 <= 0x14 {
    v139 = v146 * 0x48 + -0x48;
    v128 = v156;
    loop {
      v128 = &mut v128[4][8] as *mut [u8; 16];
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort11insert_tailTNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathNtNvNtB1d_8worktree21apply_reset_to_shadow9PlacementENCINvMNtCshxvaOLs88l5_5alloc5sliceSB18_11sort_by_keyjNCB1V_0E0EB1d_(v156,v128);
      v139 -= 0x48;
      if !(v139 != 0) {
        break;
      }
    }
    /* kuna: unstructured goto to label_105cd83f8 */ panic!("kuna: unstructured goto to label_105cd83f8");
  }
// label_105cd9c64:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathNtNvNtB14_8worktree21apply_reset_to_shadow9PlacementENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCB1M_0E0INtNtB2J_3vec3VecBZ_EEB14_(v156,v146,&mut v99);
  /* kuna: unstructured goto to label_105cd83f8 */ panic!("kuna: unstructured goto to label_105cd83f8");
// label_105cd9c58:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v166);
  v146 = v129;
  /* kuna: unstructured goto to label_105cd9c64 */ panic!("kuna: unstructured goto to label_105cd9c64");
}