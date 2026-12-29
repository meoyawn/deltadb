// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105cd30e8; symbol: __RNvNtCs3D23YHuNlAj_7deltadb8worktree19reconcile_structure

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb8worktree19reconcile_structure(mut a0: i64, mut a1: *mut [u8; 16], mut a2: *mut (), mut a3: *mut i64, mut a4: *mut i64, mut a5: u64, mut a6: i32, mut a7: *mut i64) // return-dupe
{
  let mut v1: *mut i64; // stack - 0x190 | stack - 0x368 | x10 | x11 | x12 | x15 | x17 | x9
  let mut v2: *mut *const (); // pc | stack - 0x3b8 | x8 | x9
  let mut v3: i64; // stack - 0x3f8 | x8 | x9
  let mut v4: *mut *const (); // pc | stack - 0x430 | x11 | x9
  let mut v5: *mut *const (); // pc | stack - 0x3e8 | x8 | x9
  let mut v6: *mut *const (); // pc | stack - 0x428 | x8 | x9
  let mut v7: u64; // stack - 0x370 | x11 | x12 | x15 | x17 | x8
  let mut v8: *mut *const (); // pc | stack - 0x3c8 | x8
  let mut v9: *mut *const (); // pc | stack - 0x440 | x8 | x9
  let mut v10: *mut *const (); // pc | stack - 0x410 | x8 | x9
  let mut v11: *mut *const (); // pc | stack - 0x418 | x10 | x8
  let mut v12: u32; // stack - 0x174 | w14
  let mut v13: u8; // stack - 0x16a | w20
  let mut v14: u64; // tmp
  let mut v15: [u8; 16]; // q0 | stack - 0x190 | stack - 0x2b0 | stack - 0x337 | stack - 0x338 | stack - 0x340
  let mut v16: [u8; 16]; // q1 | stack - 0x180 | stack - 0x2a0 | stack - 0x323 | stack - 0x327 | stack - 0x328 | stack - 0x32f | stack - 0x330
  let mut v17: [u8; 16]; // q0 | stack - 0x148 | stack - 0x1c0 | stack - 0x247 | stack - 0x248 | stack - 0x249 | stack - 0x24f | stack - 0x250
  let mut v18: [u8; 16]; // q1 | stack - 0x138 | stack - 0x1b0 | stack - 0x231 | stack - 0x237 | stack - 0x238 | stack - 0x239 | stack - 0x23f | stack - 0x240 | stack - 0xd0
  let mut v19: [u8; 16]; // q0 | stack - 0x110 | stack - 0x178 | stack - 0x180 | stack - 0x181 | stack - 0x182 | stack - 0x187 | stack - 0x188 | stack - 0x240 | stack - 0x278 | stack - 0x280 | stack - 0x2c0 | stack - 0x340 | stack - 0xb0 | w8 | w9 | x1:x0 | x8
  let mut v20: [u8; 7]; // tmp
  let mut v21: [u8; 16]; // q1 | stack - 0x171 | stack - 0x172 | stack - 0x173 | stack - 0x174 | stack - 0x178 | stack - 0x270
  let mut v22: [u8; 6]; // stack - 0xaf
  let mut v23: [u8; 16]; // q0 | stack - 0x158 | stack - 0xe8 | stack - 0xec | stack - 0xf0 | stack - 0xf1
  let mut v24: [u8; 16]; // q0 | stack - 0x109
  let mut v25: [u8; 16]; // q0 | stack - 0x158 | stack - 0x238 | stack - 0x88 | stack - 0x8c | stack - 0x8e | stack - 0x8f | stack - 0x90 | stack - 0x91
  let mut v26: [u8; 3]; // tmp
  let mut v27: i32; // stack - 0x320 | w25
  let mut v28: u8; // stack - 0x16a | stack - 0x17a
  let mut v29: u8; // stack - 0x169 | stack - 0xa9
  let mut v30: u8; // stack - 0x169
  let mut v31: [u8; 6]; // stack - 0xaf
  let mut v32: i64; // stack - 0x360 | x8
  let mut v33: u8; // stack - 0x189 | stack - 0x18a | stack - 0x190 | stack - 0x249 | stack - 0x250 | stack - 0xa8 | stack - 0xb0
  let mut v34: u8; // stack - 0x170 | stack - 0x190 | stack - 0xb0
  let mut v35: i64; // stack - 0x300 | x8
  let mut v36: u8; // stack - 0x188 | stack - 0x2d0 | stack - 0xa8 | w8
  let mut v37: i64; // stack - 0x340 | x21
  let mut v38: *mut i64; // stack - 0x178 | stack - 0x188 | stack - 0x310 | x0 | x19 | x23 | x25 | x8 | x9
  let mut v39: u8; // stack - 0x190 | stack - 0x250
  let mut v40: i64; // stack - 0x280 | x8
  let mut v41: u64; // stack - 0x348
  let mut v42: *mut i64; // d0 | d1 | stack - 0x148 | stack - 0x178 | stack - 0x189 | stack - 0x18a | stack - 0xe0 | x0 | x19 | x20 | x27 | x8
  let mut v43: [u8; 16]; // q0 | stack - 0x1e8 | stack - 0x1f0 | x0 | x21 | x8
  let mut v44: u8; // stack - 0x181 | stack - 0x182 | stack - 0x188 | stack - 0x248 | stack - 0x278 | stack - 0x2d0 | stack - 0x338 | stack - 0xa8 | w12 | w8 | w9
  let mut v45: u8; // stack - 0x189 | stack - 0x248
  let mut v46: [u8; 16]; // q0 | stack - 0x1c0 | x21 | x8
  let mut v47: *mut i64; // stack - 0x218 | stack - 0xe0 | x25 | x27
  let mut v48: i64; // stack - 0x2d8 | x9
  let mut v49: u8; // stack - 0x110
  let mut v50: u8; // stack - 0x108 | stack - 0x338 | w10 | w9
  let mut v51: u32; // w0 | w11 | w19 | w28 | w8
  let mut v52: *mut i64; // stack - 0x178 | stack - 0x188 | stack - 0x190 | stack - 0x310 | x0 | x10 | x16 | x19 | x20 | x23 | x25 | x8 | x9
  let mut v53: *mut u64; // stack - 0x188 | x0 | x19 | x22 | x25 | x26 | x8
  let mut v54: *mut [u8; 16]; // stack - 0x188 | stack - 0xd8 | x0 | x1 | x21 | x26
  let mut v55: *mut [u8; 16]; // stack - 0x188 | x0
  let mut v56: *mut [u8; 16]; // stack - 0x170 | stack - 0x180 | stack - 0x188 | stack - 0x308 | stack - 0x358 | stack - 0xd8 | x0 | x1 | x2 | x20 | x21 | x22 | x23 | x26
  let mut v57: *mut [u8; 16]; // stack - 0x188 | stack - 0x358 | stack - 0x380 | stack - 0xd8 | x0 | x1 | x22
  let mut v58: *mut i64; // stack - 0x180 | stack - 0x218 | stack - 0xe0 | x0 | x10 | x20 | x21 | x23 | x25 | x27 | x3
  let mut v59: u8; // b8 | d8 | h8 | s8 | stack - 0x108 | stack - 0x170 | stack - 0x172 | stack - 0x173 | stack - 0x179 | stack - 0x182 | stack - 0x2d0 | stack - 0x338 | stack - 0xb0 | w10 | w20 | w28 | w8 | w9
  let mut v60: u8; // stack - 0x178 | w28 | w8
  let mut v61: *mut *const (); // pc | stack - 0x3a0 | x8 | x9
  let mut v62: u64; // d2 | stack - 0x188 | stack - 0x190 | stack - 0x1e8 | stack - 0x26f | x0 | x10 | x11 | x12 | x14 | x17 | x19 | x20 | x21 | x25 | x3 | x8 | x9
  let mut v63: u64; // d0 | stack - 0x2cf | x0 | x1 | x10 | x11 | x12 | x15 | x20 | x21 | x25 | x28 | x8 | x9
  let mut v64: i64; // d0 | stack - 0x170 | stack - 0x188 | stack - 0x190 | stack - 0x450 | tmp_ldxn | x10 | x11 | x12 | x19 | x21 | x25 | x26 | x28 | x8 | x9
  let mut v65: i64; // d0 | stack - 0x168 | stack - 0x178 | stack - 0x188 | stack - 0x190 | stack - 0x230 | stack - 0x248 | stack - 0x250 | stack - 0x340 | stack - 0x380 | stack - 0x450 | stack - 0xa8 | tmp_ldxn | x0 | x10 | x11 | x19 | x20 | x21 | x8 | x9
  let mut v66: *mut u8; // x8
  let mut v67: *mut u8; // stack - 0x188 | x8
  let mut v68: i64; // stack - 0x400 | x8 | x9
  let mut v69: *mut *const (); // pc | stack - 0x408 | x8 | x9
  let mut v70: u8; // b0 | b1 | d0 | h0 | h9 | s0 | stack - 0x169 | stack - 0x171 | stack - 0x172 | stack - 0x181 | stack - 0x182 | stack - 0x2f8 | stack - 0x90 | stack - 0xa8 | w10 | w12 | w25 | w27 | w8
  let mut v71: u64; // stack - 0x188 | stack - 0x350 | stack - 0x3f0 | x1 | x10 | x9
  let mut v72: i64; // stack - 0x17f | x1 | x10 | x11
  let mut v73: u64; // d2 | x0 | x10 | x11 | x12 | x16 | x17 | x19 | x8
  let mut v74: u64; // x10 | x11 | x12 | x13
  let mut v75: i64; // x11
  let mut v76: u64; // stack - 0x170 | stack - 0x3b0 | x12 | x9
  let mut v77: i64; // stack - 0x190 | x13
  let mut v78: u8; // b0 | d0 | h0 | h1 | s0 | s1 | s9 | stack - 0x169 | stack - 0x171 | stack - 0x179 | stack - 0x181 | w14
  let mut v79: u8; // b0 | d0 | h0 | s0 | stack - 0x170 | stack - 0xb0 | w14
  let mut v80: u8; // b0 | d0 | h0 | s0 | stack - 0x170 | w15
  let mut v81: u64; // x16 | x17
  let mut v82: i64; // x17
  let mut v83: *mut i64; // stack - 0x178 | stack - 0x180 | stack - 0x3c0 | stack - 0xe0 | x19 | x27 | x4 | x9
  let mut v84: u8; // stack - 0x1f8 | stack - 0xc0 | w20 | w21
  let mut v85: i64; // x13 | x19 | x21 | x26 | x28 | x8
  let mut v86: *mut i64; // stack - 0xe0 | x1 | x19 | x2 | x21
  let mut v87: *mut [u8; 16]; // stack - 0x170 | stack - 0x398 | stack - 0xd8 | x1 | x22
  let mut v88: bool; // w25
  let mut v89: i64; // q0 | stack - 0x187 | stack - 0x188 | x14 | x19 | x21 | x25 | x26 | x9
  let mut v90: *mut i64; // stack - 0x160 | stack - 0x168 | stack - 0x178 | stack - 0x3a8 | stack - 0x3c0 | stack - 0xb0 | stack - 0xe0 | x19 | x27 | x3 | x4
  let mut v91: *mut i64; // stack - 0x378 | x0 | x19 | x28 | x7 | x8
  let mut v92: i64; // d0 | stack - 0x108 | stack - 0x178 | stack - 0x390 | stack - 0xa8 | tmp_ldxn | x0 | x19 | x26 | x8
  let mut v93: [u8; 16]; // d0 | q0 | stack - 0x3e0 | x1:x0
  let mut v94: [u8; 16]; // d0 | q0
  let mut v95: [u8; 16]; // d0 | q0
  let mut v96: [u8; 16]; // d0 | q0
  let mut v97: [u8; 16]; // d0 | q0
  let mut v98: u64; // q0 | stack - 0x17f
  let mut v99: u64; // d0 | d1 | d9 | q1 | stack - 0x170 | stack - 0x187 | stack - 0x190 | stack - 0x328 | x1 | x12 | x21 | x9
  let mut v100: u8; // h1 | s9 | stack - 0x170 | stack - 0x171 | stack - 0x180 | stack - 0x448 | stack - 0x8f | w8 | w9
  let mut v101: u8; // d9 | s1 | stack - 0x170
  let mut v102: u8; // d1 | d9 | s1 | stack - 0x170 | stack - 0x180
  let mut v103: u8; // d1 | d9 | stack - 0x169
  let mut v104: u8; // d1 | d9 | stack - 0x169 | stack - 0x179
  let mut v105: u8; // d1 | stack - 0x172
  let mut v106: u8; // d1 | stack - 0x171
  let mut v107: *mut [u8; 16]; // stack - 0x170 | stack - 0x180 | stack - 0x308 | stack - 0x448 | x19 | x2 | x20 | x8
  let mut v108: u32; // stack - 0x384 | w8
  let mut v109: *mut [u8; 16]; // stack - 0x358 | x0 | x22
  let mut v110: u64; // stack - 0x350 | x1 | x8
  let mut v111: u8; // stack - 0x338 | w20
  let mut v112: [u8; 7]; // stack - 0x337
  let mut v113: u8; // stack - 0x180 | stack - 0x330
  let mut v114: [u8; 7]; // stack - 0x32f
  let mut v115: u8; // stack - 0x178 | stack - 0x328
  let mut v116: u32; // stack - 0x327 | w13 | w15
  let mut v117: [u8; 3]; // stack - 0x323
  let mut v118: u64; // stack - 0x170 | stack - 0x320 | stack - 0xf0 | w25 | x8
  let mut v119: *mut [u8; 16]; // stack - 0x170 | stack - 0x180 | stack - 0x308 | x1 | x19 | x2 | x20 | x23
  let mut v120: u8; // stack - 0x2f8 | w27
  let mut v121: i64; // stack - 0x2f7 | x8
  let mut v122: i64; // stack - 0x2ef | x10 | x9
  let mut v123: u32; // stack - 0x2e7 | w12
  let mut v124: i32; // stack - 0x2e0 | w8
  let mut v125: u8; // stack - 0x2d0 | w8
  let mut v126: [u8; 7]; // stack - 0x2cf
  let mut v127: u8; // stack - 0x2c8
  let mut v128: [u8; 7]; // stack - 0x2c7
  let mut v129: u8; // stack - 0x2c0
  let mut v130: u32; // stack - 0x2bf | w5
  let mut v131: [u8; 3]; // stack - 0x2bb
  let mut v132: u32; // stack - 0x2b8 | w11
  let mut v133: u32; // stack - 0x2b4
  let mut v134: u64; // stack - 0x170 | stack - 0x290 | stack - 0x320 | x8
  let mut v135: u8; // stack - 0x188 | stack - 0x278 | w8 | w9
  let mut v136: [u8; 7]; // stack - 0x277
  let mut v137: u8; // stack - 0x180 | stack - 0x270
  let mut v138: u64; // stack - 0x26f | x10 | x12 | x14 | x3 | x9
  let mut v139: u32; // stack - 0x267 | w13 | w6
  let mut v140: [u8; 3]; // stack - 0x263
  let mut v141: u64; // stack - 0x170 | stack - 0x260 | x11 | x8
  let mut v142: [u8; 6]; // stack - 0x24f
  let mut v143: u8; // stack - 0x189 | stack - 0x18a | stack - 0x190 | stack - 0x249
  let mut v144: [u8; 7]; // stack - 0x247
  let mut v145: u8; // stack - 0x181 | stack - 0x240 | stack - 0x99
  let mut v146: [u8; 6]; // stack - 0x23f
  let mut v147: u8; // stack - 0x179 | stack - 0x17a | stack - 0x180 | stack - 0x239
  let mut v148: u8; // stack - 0x179 | stack - 0x238
  let mut v149: [u8; 6]; // stack - 0x237
  let mut v150: u8; // stack - 0x171 | stack - 0x172 | stack - 0x231
  let mut v151: u8; // stack - 0x170 | stack - 0x171 | stack - 0x230 | stack - 0x89
  let mut v152: [u8; 6]; // stack - 0x22f
  let mut v153: u8; // stack - 0x170 | stack - 0x229
  let mut v154: [u8; 7]; // stack - 0x228
  let mut v155: *mut [u8; 16]; // stack - 0x210 | stack - 0xd8 | x21 | x26 | x4
  let mut v156: u64; // d0 | stack - 0x208 | stack - 0xd0
  let mut v157: u64; // q0 | stack - 0x200 | stack - 0xc8
  let mut v158: u8; // stack - 0x1f8 | stack - 0xc0 | w20 | w21
  let mut v159: u32; // stack - 0x1f7 | stack - 0xbf | w8
  let mut v160: [u8; 3]; // stack - 0x1f3
  let mut v161: [u8; 16]; // q1 | stack - 0x1e0
  let mut v162: i64; // stack - 0x1d0 | x8
  let mut v163: [u8; 16]; // q1 | stack - 0x1b0
  let mut v164: i64; // stack - 0x1a0 | w8 | x10 | x8
  let mut v165: [u8; 5]; // stack - 0x187 | stack - 0x18f
  let mut v166: u8; // stack - 0x182 | stack - 0x18a | stack - 0x190 | stack - 0x249
  let mut v167: u8; // stack - 0x181 | stack - 0x189 | stack - 0x190 | stack - 0x248 | stack - 0x249 | stack - 0xa9
  let mut v168: [u8; 5]; // stack - 0x187 | stack - 0x18f
  let mut v169: u8; // stack - 0x172 | stack - 0x182 | stack - 0x18a
  let mut v170: u8; // stack - 0x171 | stack - 0x181 | stack - 0x189 | stack - 0x240
  let mut v171: u8; // stack - 0x170 | stack - 0x179 | stack - 0x17a | stack - 0x180 | stack - 0x239 | stack - 0x240 | stack - 0x270 | stack - 0x2c8 | stack - 0x330 | stack - 0xb0
  let mut v172: [u8; 5]; // stack - 0x17f
  let mut v173: u8; // stack - 0x16a | stack - 0x173 | stack - 0x17a | stack - 0x180 | stack - 0x239
  let mut v174: u8; // stack - 0x169 | stack - 0x172 | stack - 0x173 | stack - 0x179 | stack - 0x180 | stack - 0x238 | stack - 0x239 | stack - 0xa9
  let mut v175: u32; // stack - 0x177 | stack - 0x178
  let mut v176: u8; // stack - 0x174
  let mut v177: u8; // stack - 0x173 | stack - 0x179 | stack - 0x17a
  let mut v178: u8; // stack - 0x172 | stack - 0x179 | stack - 0x182 | stack - 0x231
  let mut v179: u8; // stack - 0x16a | stack - 0x171 | stack - 0x181 | stack - 0x230 | stack - 0x231 | stack - 0x91
  let mut v180: u8; // stack - 0x109 | stack - 0x170 | stack - 0x180 | stack - 0x229 | stack - 0x230 | stack - 0x250 | stack - 0x90 | stack - 0xa9 | stack - 0xb0
  let mut v181: u8; // stack - 0x108 | stack - 0x16f | stack - 0x8f | stack - 0xa8 | w8
  let mut v182: u32; // stack - 0x16e
  let mut v183: u8; // stack - 0x16a | stack - 0x171 | stack - 0x17a
  let mut v184: u8; // stack - 0x169 | stack - 0x179 | stack - 0xa9
  let mut v185: u8; // stack - 0x168
  let mut v186: [u8; 5]; // stack - 0x167
  let mut v187: u16; // stack - 0x162
  let mut v188: *mut i64; // stack - 0x160 | stack - 0x168 | stack - 0x178 | stack - 0x3a8 | stack - 0x3c0 | stack - 0xb0 | stack - 0xe0 | x19 | x27 | x3 | x4
  let mut v189: u8; // stack - 0x158 | stack - 0x238 | stack - 0x91 | stack - 0xf1
  let mut v190: [u8; 15]; // stack - 0x157
  let mut v191: i64; // stack - 0x128 | stack - 0x1a0 | stack - 0xc0 | x10 | x8 | x9
  let mut v192: u8; // stack - 0x120 | w9
  let mut v193: [u8; 6]; // stack - 0x10f
  let mut v194: u8; // stack - 0x109
  let mut v195: [u8; 7]; // stack - 0x107 | stack - 0x337
  let mut v196: u32; // stack - 0x100 | stack - 0xff | w9
  let mut v197: u32; // stack - 0xfc
  let mut v198: u8; // stack - 0x328 | stack - 0xf8
  let mut v199: u32; // stack - 0x327 | stack - 0xf7 | w14 | w3 | w7
  let mut v200: u16; // stack - 0xf3
  let mut v201: u8; // stack - 0xf1
  let mut v202: u32; // stack - 0xf0 | w11 | w12 | w8
  let mut v203: u32; // stack - 0xec
  let mut v204: [u8; 7]; // stack - 0xe8
  let mut v205: *mut [u8; 16]; // q0 | q1 | stack - 0x140 | stack - 0x170 | stack - 0x181 | stack - 0x182 | stack - 0xd8 | x1 | x2 | x21 | x22 | x26
  let mut v206: [u8; 16]; // d0 | q0 | q1 | stack - 0x180 | stack - 0xd0
  let mut v207: i64; // q0 | stack - 0x16a | stack - 0x170 | stack - 0x1f7 | stack - 0x229 | stack - 0xc0 | stack - 0xe9 | w20 | w21 | w8 | x8 | x9
  let mut v208: [u8; 6]; // stack - 0xaf
  let mut v209: u8; // stack - 0x169 | stack - 0x189 | stack - 0x250 | stack - 0xa9
  let mut v210: [u8; 7]; // stack - 0x248 | stack - 0xa7
  let mut v211: u32; // stack - 0x9f | stack - 0xa0 | w9
  let mut v212: u32; // stack - 0x9c
  let mut v213: u8; // stack - 0x2c0 | stack - 0x98
  let mut v214: u32; // stack - 0x2bf | stack - 0x97 | w12
  let mut v215: u16; // stack - 0x93
  let mut v216: u8; // stack - 0x171 | stack - 0x238 | stack - 0x91
  let mut v217: u8; // stack - 0x170 | stack - 0x90 | w25
  let mut v218: u8; // stack - 0x16f | stack - 0x448 | stack - 0x8f | w8 | w9
  let mut v219: u16; // stack - 0x8e
  let mut v220: u32; // stack - 0x2b4 | stack - 0x8c
  let mut v221: [u8; 7]; // stack - 0x88
  
  v1 = *a3 as *mut i64;
  v7 = a3[1];
  v83 = &mut v1[1];
  v92 = *v1;
  v76 = a3[3];
  v71 = CONCAT17(-(0 <= v92),CONCAT16(-(b'\0' <= (((v92 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v92 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v92 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v92 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v92 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v92 as u64) >> 8) as u8)),-(b'\0' <= (v92 as u8))))))))) & 0x8080808080808080;
  v167 = ((v1 as u64) >> 0x38) as u8;
  v166 = ((v1 as u64) >> 0x30) as u8;
  v165 = ((v1 as u64) >> 8) as [u8; 5];
  v33 = v1 as u8;
  v170 = (v71 >> 0x38) as u8;
  v169 = (v71 >> 0x30) as u8;
  v168 = (v71 >> 8) as [u8; 5];
  v44 = v71 as u8;
  v92 = v1 as i64 + v7 + 1;
  v174 = ((v83 as u64) >> 0x38) as u8;
  v173 = ((v83 as u64) >> 0x30) as u8;
  v172 = ((v83 as u64) >> 8) as [u8; 5];
  v171 = v83 as u8;
  v179 = ((v92 as u64) >> 0x38) as u8;
  v178 = ((v92 as u64) >> 0x30) as u8;
  v177 = ((v92 as u64) >> 0x28) as u8;
  v176 = ((v92 as u64) >> 0x20) as u8;
  v175 = v92 as u32;
  v184 = (v76 >> 0x38) as u8;
  v183 = (v76 >> 0x30) as u8;
  v182 = (v76 >> 0x10) as u32;
  v181 = (v76 >> 8) as u8;
  v180 = v76 as u8;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_NtNtB15_8worktree12DesiredEntryEEE9from_iterB15_(&mut v32,&mut v33);
  v209 = ((a3 as u64) >> 0x38) as u8;
  v208 = ((a3 as u64) >> 8) as [u8; 6];
  v34 = a3 as u8;
  v167 = ((&mut v34 as u64) >> 0x38) as u8;
  v166 = ((&mut v34 as u64) >> 0x30) as u8;
  v165 = ((&mut v34 as u64) >> 8) as [u8; 5];
  v33 = &mut v34 as u8;
  v57 = v109;
  v71 = v110;
  v83 = a4;
  v87 = a1;
  v92 = a0;
  v90 = a3;
  v91 = a7;
  if 2 <= v110 {
    /* kuna: unstructured goto to label_105cd5b9c */ panic!("kuna: unstructured goto to label_105cd5b9c");
  }
// label_105cd3190:
  v41 = 0;
  v61 = *(v87[9] as *mut *mut *const ());
  v2 = *(v87[3] as *mut *mut *const ());
  v8 = *(&mut v87[3][8] as *mut *mut *const ());
  v68 = v83[3];
  v3 = *v83;
  v71 = v83[1];
  v4 = *(v87[5] as *mut *mut *const ());
  v9 = *(&mut v87[5][8] as *mut *mut *const ());
  v5 = *(v87[4] as *mut *mut *const ());
  v10 = *(&mut v87[4][8] as *mut *mut *const ());
  v6 = *(&mut v87[6][8] as *mut *mut *const ());
  v11 = *(v87[7] as *mut *mut *const ());
  v69 = *(v87[2] as *mut *mut *const ());
  v93._8_8_ = 1;
  v93._0_8_ = 1;
  loop {
    v22 = v208;
    v70 = v184;
    v59 = v180;
    v208 = ((a2 as u64) >> 8) as [u8; 6];
    v31 = v208;
    v180 = a2 as u8;
    v79 = v180;
    v184 = ((a2 as u64) >> 0x38) as u8;
    v29 = v184;
    v208 = v22;
    if v110 != 0 {
      v57 = (v109 as i64 + v110 * 0x28) as *mut [u8; 16];
      v180 = v59;
      v184 = v70;
      if v76 != 0 {
        v108 = 0;
        a1 = v109;
// label_105cd3258:
        v19._0_16_ = *a1;
        v99 = *(&mut a1[1][8] as *mut u64);
        v118 = *(a1[2] as *mut u64);
        v112 = SUB167(v19._0_16_,9);
        v111 = SUB161(v19._0_16_,8);
        v59 = v111;
        v37 = SUB168(v19._0_16_,0);
        v65 = v37;
        v114 = ((*(a1[1] as *mut u64) as u64) >> 8) as [u8; 7];
        v113 = *(a1[1] as *mut u64) as u8;
        v117 = ((v99 as u64) >> 0x28) as [u8; 3];
        v116 = ((v99 as u64) >> 8) as u32;
        v115 = v99 as u8;
        if *((v91 as i64 + 0x59) as *mut u8) & 1 == 0 {
          v62 = v111 as u64 ^ (((v37 * 0x517cc1b727220a95) as u64) >> 0x3b | v37 * 0x2f9836e4e44152a0);
          if v111 != 1 { // branch-flip
            v62 = (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0) ^ 0x14;
            v62 = CONCAT17(v113,v112) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v63 = CONCAT17(v115,v114) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v62 = v116 as u64;
          }
          else {
            v63 = CONCAT17(v113,v112) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v62 = CONCAT17(v115,v114);
          }
          v62 ^= v63 * 0x517cc1b727220a95 >> 0x3b | v63 * 0x2f9836e4e44152a0;
          v64 = 0;
          a1 = &mut a1[2][8] as *mut [u8; 16];
          v27 = v118 as i32;
          v62 = (v118 & 0xffffffff ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v70 = (v62 >> 0x39) as u8;
          v85 = CONCAT17(v115,v114);
          a0 = CONCAT17(v113,v112);
          loop {
            v62 &= v7;
            v99 = *((v1 as i64 + v62) as *mut u64);
            v100 = ((v99 as u64) >> 8) as u8;
            v78 = ((v99 as u64) >> 0x10) as u8;
            v101 = ((v99 as u64) >> 0x18) as u8;
            v102 = ((v99 as u64) >> 0x20) as u8;
            v103 = ((v99 as u64) >> 0x28) as u8;
            v104 = ((v99 as u64) >> 0x30) as u8;
            v105 = ((v99 as u64) >> 0x38) as u8;
            v63 = CONCAT17(-(v105 == v70),CONCAT16(-(v104 == v70),CONCAT15(-(v103 == v70),CONCAT14(-(v102 == v70),CONCAT13(-(v101 == v70),CONCAT12(-(v78 == v70),CONCAT11(-(v100 == v70),-(v99 as u8 == v70)))))))) & 0x8080808080808080;
            if v63 != 0 {
              if v111 & 1 != 0 { // branch-flip
                loop {
                  v73 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
                  v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
                  a7 = &mut v1[(v62 + ((LZCOUNT(v73 >> 0x20 | v73 << 0x20) as u64) >> 3) & v7) * -0x18];
                  if ((v118 as i32 == *(&mut a7[-0x14] as *mut i32) && (v37 == a7[-0x18])) && ((*(&mut a7[-0x17] as *mut u8) != b'\0' && (v85 == *((a7 as i64 - 0xaf) as *mut i64) && a0 == *((a7 as i64 - 0xb7) as *mut i64))))) {
                    /* kuna: unstructured goto to label_105cd3444 */ panic!("kuna: unstructured goto to label_105cd3444");
                  }
                  v63 = v63 - 1 & v63;
                  if !(v63 != 0) {
                    break;
                  }
                }
              }
              else {
                loop {
                  v73 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
                  v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
                  a7 = &mut v1[(v62 + ((LZCOUNT(v73 >> 0x20 | v73 << 0x20) as u64) >> 3) & v7) * -0x18];
                  if (((v118 as i32 == *(&mut a7[-0x14] as *mut i32) && (v37 == a7[-0x18])) && (*(&mut a7[-0x17] as *mut u8) & 1 == 0)) && ((CONCAT17(v113,v112) == *((a7 as i64 - 0xb7) as *mut i64) && CONCAT17(v115,v114) == *((a7 as i64 - 0xaf) as *mut i64)) && v116 == *((a7 as i64 - 0xa7) as *mut u32))) {
                    /* kuna: unstructured goto to label_105cd3444 */ panic!("kuna: unstructured goto to label_105cd3444");
                  }
                  v63 = v63 - 1 & v63;
                  if !(v63 != 0) {
                    break;
                  }
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(v105 == 0xff),CONCAT16(-(v104 == 0xff),CONCAT15(-(v103 == 0xff),CONCAT14(-(v102 == 0xff),CONCAT13(-(v101 == 0xff),CONCAT12(-(v78 == 0xff),CONCAT11(-(v100 == 0xff),-(v99 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v64 += 8;
            v62 += v64;
          }
          /* kuna: unstructured goto to label_105cd4d7c */ panic!("kuna: unstructured goto to label_105cd4d7c");
        }
        /* kuna: unstructured goto to label_105cd5a94 */ panic!("kuna: unstructured goto to label_105cd5a94");
      }
      if *((v91 as i64 + 0x59) as *mut u8) & 1 != 0 {
        /* kuna: unstructured goto to label_105cd5a94 */ panic!("kuna: unstructured goto to label_105cd5a94");
      }
      v62 = v110 * 0x28 - 0x28;
      v56 = v109;
      if 0x78 <= v62 {
        v62 = v62 / 0x28 + 1;
        v56 = (v109 as i64 + (v62 & 0xffffffffffffffc) * 0x28) as *mut [u8; 16];
        v63 = v62 & 0xffffffffffffffc;
        loop {
          v63 -= 4;
          if !(v63 != 0) {
            break;
          }
        }
        if v62 == v62 & 0xffffffffffffffc {
          /* kuna: unstructured goto to label_105cd51c0 */ panic!("kuna: unstructured goto to label_105cd51c0");
        }
      }
      loop {
        v56 = &mut v56[2][8] as *mut [u8; 16];
        if !(v56 != v57) {
          break;
        }
      }
    }
// label_105cd51c0:
    v108 = 0;
// label_105cd51cc:
    v52 = *((a2 as i64 + 0xc0) as *mut *mut i64);
    v58 = &mut v52[1];
    v64 = *v52;
    v65 = v52 as i64 + *((a2 as i64 + 200) as *mut i64) + 1;
    v62 = CONCAT17(-(0 <= v64),CONCAT16(-(b'\0' <= (((v64 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v64 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v64 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v64 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v64 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v64 as u64) >> 8) as u8)),-(b'\0' <= (v64 as u8))))))))) & 0x8080808080808080;
    v99 = *((a2 as i64 + 0xd8) as *mut u64);
    v167 = ((v52 as u64) >> 0x38) as u8;
    v166 = ((v52 as u64) >> 0x30) as u8;
    v165 = ((v52 as u64) >> 8) as [u8; 5];
    v33 = v52 as u8;
    v170 = (v62 >> 0x38) as u8;
    v169 = (v62 >> 0x30) as u8;
    v168 = (v62 >> 8) as [u8; 5];
    v44 = v62 as u8;
    v174 = ((v58 as u64) >> 0x38) as u8;
    v173 = ((v58 as u64) >> 0x30) as u8;
    v172 = ((v58 as u64) >> 8) as [u8; 5];
    v171 = v58 as u8;
    v179 = ((v65 as u64) >> 0x38) as u8;
    v178 = ((v65 as u64) >> 0x30) as u8;
    v177 = ((v65 as u64) >> 0x28) as u8;
    v176 = ((v65 as u64) >> 0x20) as u8;
    v175 = v65 as u32;
    v184 = ((v99 as u64) >> 0x38) as u8;
    v183 = ((v99 as u64) >> 0x30) as u8;
    v182 = ((v99 as u64) >> 0x10) as u32;
    v181 = ((v99 as u64) >> 8) as u8;
    v180 = v99 as u8;
    v65 = a2 as i64 + 0x98;
    v187 = ((v65 as u64) >> 0x30) as u16;
    v186 = ((v65 as u64) >> 8) as [u8; 5];
    v185 = v65 as u8;
    v188 = v90;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB2q_6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_NtNtB15_8worktree10FsTreeNodeEENCNvB4A_19reconcile_structures0_0EE9from_iterB15_(&mut v39,&mut v33);
    v52 = CONCAT71(v144,v45) as *mut i64;
    v62 = CONCAT17(v147,CONCAT61(v146,v145));
    v167 = ((&mut v34 as u64) >> 0x38) as u8;
    v166 = ((&mut v34 as u64) >> 0x30) as u8;
    v165 = ((&mut v34 as u64) >> 8) as [u8; 5];
    v33 = &mut v34 as u8;
    if 2 <= v62 {
      if 0x15 <= v62 { // branch-flip
        v34 = v79;
        v208 = v31;
        v209 = v29;
        __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReversejENCNvNtB13_8worktree19reconcile_structures1_0E0INtNtB1W_3vec3VecBZ_EEB13_(v52,v62,&mut v33);
      }
      else {
        v34 = v79;
        v208 = v31;
        v209 = v29;
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReversejENCNvNtB1q_8worktree10clear_spots2_0E0EB1q_(v52,v62,1,&mut v33);
      }
      v65 = CONCAT17(v143,CONCAT61(v142,v39));
// label_105cd5244:
      v58 = v52;
// label_105cd5934:
      v59 = *(&mut v58[1] as *mut u8);
      if v59 != 2 {
        v48 = *v58;
        v63 = *((v58 as i64 + 9) as *mut u64);
        v127 = (v63 >> 0x38) as u8;
        v126 = v63 as [u8; 7];
        v128 = *((v58 as i64 + 0x11) as *mut u64) as [u8; 7];
        v19._0_16_ = *(&mut v58[3] as *mut [u8; 16]);
        v133 = SUB164(v19._0_16_,0xc);
        v132 = SUB164(v19._0_16_,8);
        v131 = SUB163(v19._0_16_,5);
        v130 = SUB164(v19._0_16_,1);
        v129 = SUB161(v19._0_16_,0);
        v125 = v59;
        if *((v91 as i64 + 0x59) as *mut u8) & 1 == 0 {
          if *((a2 as i64 + 0xd8) as *mut i64) != 0 {
            v73 = v59 as u64 ^ (((v48 * 0x517cc1b727220a95) as u64) >> 0x3b | v48 * 0x2f9836e4e44152a0);
            if v59 & 1 != 0 { // branch-flip
              v74 = v63 ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0);
              v73 = CONCAT17(v129,v128);
            }
            else {
              v73 = (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0) ^ 0x14;
              v73 = v63 ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0);
              v74 = CONCAT17(v129,v128) ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0);
              v73 = v130 as u64;
            }
            v73 ^= v74 * 0x517cc1b727220a95 >> 0x3b | v74 * 0x2f9836e4e44152a0;
            v64 = 0;
            v81 = (v132 as u64 ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v85 = *((a2 as i64 + 0xc0) as *mut i64);
            v74 = *((a2 as i64 + 200) as *mut u64);
            v79 = (v81 >> 0x39) as u8;
            v81 &= v74;
            v99 = *((v85 + v81) as *mut u64);
            v73 = CONCAT17(-(((v99 as u64) >> 0x38) as u8 == v79),CONCAT16(-(((v99 as u64) >> 0x30) as u8 == v79),CONCAT15(-(((v99 as u64) >> 0x28) as u8 == v79),CONCAT14(-(((v99 as u64) >> 0x20) as u8 == v79),CONCAT13(-(((v99 as u64) >> 0x18) as u8 == v79),CONCAT12(-(((v99 as u64) >> 0x10) as u8 == v79),CONCAT11(-(((v99 as u64) >> 8) as u8 == v79),-(v99 as u8 == v79))))))));
            loop {
              v73 &= 0x8080808080808080;
              if v73 != 0 {
                if v59 & 1 != 0 { // branch-flip
                  loop {
                    v14 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                    v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
                    v89 = v85 + (v81 + ((LZCOUNT(v14 >> 0x20 | v14 << 0x20) as u64) >> 3) & v74) * -0x130;
                    if ((v132 == *((v89 + -0x110) as *mut u32) && (v48 == *((v89 + -0x130) as *mut i64))) && ((*((v89 + -0x128) as *mut u8) != b'\0' && (CONCAT17(v129,v128) == *((v89 + -0x11f) as *mut i64) && v63 == *((v89 + -0x127) as *mut u64))))) {
                      /* kuna: unstructured goto to label_105cd53ac */ panic!("kuna: unstructured goto to label_105cd53ac");
                    }
                    v73 = v73 - 1 & v73;
                    if !(v73 != 0) {
                      break;
                    }
                  }
                }
                else {
                  loop {
                    v14 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                    v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
                    v89 = v85 + (v81 + ((LZCOUNT(v14 >> 0x20 | v14 << 0x20) as u64) >> 3) & v74) * -0x130;
                    if (((v132 == *((v89 + -0x110) as *mut u32) && (v48 == *((v89 + -0x130) as *mut i64))) && (*((v89 + -0x128) as *mut u8) & 1 == 0)) && ((v63 == *((v89 + -0x127) as *mut u64) && CONCAT17(v129,v128) == *((v89 + -0x11f) as *mut i64)) && v130 == *((v89 + -0x117) as *mut u32))) {
                      /* kuna: unstructured goto to label_105cd53ac */ panic!("kuna: unstructured goto to label_105cd53ac");
                    }
                    v73 = v73 - 1 & v73;
                    if !(v73 != 0) {
                      break;
                    }
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(((v99 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v99 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v99 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v99 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v99 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v99 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v99 as u64) >> 8) as u8 == 0xff),-(v99 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v64 += 8;
              v81 = v81 + v64 & v74;
              v99 = *((v85 + v81) as *mut u64);
              v73 = CONCAT17(-(((v99 as u64) >> 0x38) as u8 == v79),CONCAT16(-(((v99 as u64) >> 0x30) as u8 == v79),CONCAT15(-(((v99 as u64) >> 0x28) as u8 == v79),CONCAT14(-(((v99 as u64) >> 0x20) as u8 == v79),CONCAT13(-(((v99 as u64) >> 0x18) as u8 == v79),CONCAT12(-(((v99 as u64) >> 0x10) as u8 == v79),CONCAT11(-(((v99 as u64) >> 8) as u8 == v79),-(v99 as u8 == v79))))))));
            }
          }
          /* kuna: unstructured goto to label_105cd5928 */ panic!("kuna: unstructured goto to label_105cd5928");
        }
        if v65 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v65 * 0x28,8);
        }
        /* kuna: unstructured goto to label_105cd5a94 */ panic!("kuna: unstructured goto to label_105cd5a94");
      }
      /* kuna: unstructured goto to label_105cd5a08 */ panic!("kuna: unstructured goto to label_105cd5a08");
    }
    v65 = CONCAT17(v143,CONCAT61(v142,v39));
    v34 = v79;
    v208 = v31;
    v209 = v29;
    if v62 != 0 {
      /* kuna: unstructured goto to label_105cd5244 */ panic!("kuna: unstructured goto to label_105cd5244");
    }
// label_105cd5a08:
    if v65 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v65 * 0x28,8);
    }
    if v108 == 0 {
// label_105cd5a94:
      if v32 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v32 * 0x28,8);
        return;
      }
      return;
    }
  }
// label_105cd3444:
  v64 = a7[-6];
  v89 = a7[-5];
  v167 = ((v64 as u64) >> 0x38) as u8;
  v166 = ((v64 as u64) >> 0x30) as u8;
  v165 = ((v64 as u64) >> 8) as [u8; 5];
  v33 = v64 as u8;
  v170 = ((v89 as u64) >> 0x38) as u8;
  v169 = ((v89 as u64) >> 0x30) as u8;
  v168 = ((v89 as u64) >> 8) as [u8; 5];
  v44 = v89 as u8;
  v19._0_16_ = *(&mut a7[-4] as *mut [u8; 16]);
  v179 = SUB161(v19._0_16_,0xf);
  v178 = SUB161(v19._0_16_,0xe);
  v177 = SUB161(v19._0_16_,0xd);
  v176 = SUB161(v19._0_16_,0xc);
  v175 = SUB164(v19._0_16_,8);
  v174 = SUB161(v19._0_16_,7);
  v173 = SUB161(v19._0_16_,6);
  v172 = SUB165(v19._0_16_,1);
  v171 = SUB161(v19._0_16_,0);
  v64 = a7[-2];
  v184 = ((v64 as u64) >> 0x38) as u8;
  v183 = ((v64 as u64) >> 0x30) as u8;
  v182 = ((v64 as u64) >> 0x10) as u32;
  v181 = ((v64 as u64) >> 8) as u8;
  v180 = v64 as u8;
  __RNvNtCs3D23YHuNlAj_7deltadb8worktree12desired_path(&mut v34,a2,v90,&mut v33,a7[-0x13] + 0x10,a7[-0x12]);
  if CONCAT17(v209,CONCAT61(v208,v34)) == -1 {
    /* kuna: unstructured goto to label_105cd4d7c */ panic!("kuna: unstructured goto to label_105cd4d7c");
  }
  v170 = SUB71(v210._0_7_,6);
  v169 = SUB71(v210._0_7_,5);
  v168 = SUB75(v210._0_7_,0);
  v44 = v36;
  v167 = v209;
  v166 = ((v208 as [u8; 6]) >> 0x28) as u8;
  v165 = v208 as [u8; 5];
  v33 = v34;
  v174 = ((v212 as u32) >> 0x18) as u8;
  v173 = ((v212 as u32) >> 0x10) as u8;
  v172 = (CONCAT44(v212,v211) >> 8) as [u8; 5];
  v171 = v211 as u8;
  v19._0_16_ = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(&mut v33);
  v56 = SUB168(v19._0_16_,8);
  v52 = SUB168(v19._0_16_,0);
  v38 = v52;
  v119 = v56;
  if ((*(&mut a7[-2] as *mut i32) != *((a2 as i64 + 0xb8) as *mut i32) || (a7[-6] != *((a2 as i64 + 0x98) as *mut i64))) || (*(&mut a7[-5] as *mut u8) != *((a2 as i64 + 0xa0) as *mut u8))) {
// label_105cd3528:
    v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v52[2],v56);
    if SUB168(v19._0_16_,0) != 0 { // branch-flip
      __RNvNtCs3D23YHuNlAj_7deltadb8worktree21shadow_inode_for_path(&mut v34,a2,SUB168(v19._0_16_,0),SUB168(v19._0_16_,8));
      v64 = CONCAT17(v209,CONCAT61(v208,v34));
      v70 = v36;
    }
    else {
      v70 = 2;
      v36 = 2;
      v64 = v75;
    }
    v77 = a7[-6];
    v44 = *(&mut a7[-5] as *mut u8);
    v89 = *((a7 as i64 - 0x27) as *mut i64);
    v72 = *((a7 as i64 - 0x1f) as *mut i64);
    v26 = *((a7 as i64 - 0x17) as *mut u32) as [u8; 3];
    v12 = *((a7 as i64 - 0x14) as *mut u32);
    v179 = ((v12 as u32) >> 0x18) as u8;
    v178 = ((v12 as u32) >> 0x10) as u8;
    v177 = ((v12 as u32) >> 8) as u8;
    v176 = v12 as u8;
    v167 = ((v77 as u64) >> 0x38) as u8;
    v166 = ((v77 as u64) >> 0x30) as u8;
    v165 = ((v77 as u64) >> 8) as [u8; 5];
    v33 = v77 as u8;
    v175._0_1_ = ((v72 as u64) >> 0x38) as u8;
    v175 = CONCAT31(v26,v175 as u8);
    v174 = ((v72 as u64) >> 0x30) as u8;
    v173 = ((v72 as u64) >> 0x28) as u8;
    v172 = v72 as [u8; 5];
    v171 = ((v89 as u64) >> 0x38) as u8;
    v170 = ((v89 as u64) >> 0x30) as u8;
    v169 = ((v89 as u64) >> 0x28) as u8;
    v168 = v89 as [u8; 5];
    if (((v70 != 2 && (CONCAT22(v219,CONCAT11(v218,v217)) == *(&mut a7[-2] as *mut i32))) && (v64 == v77)) && (v70 == v44 & 1)) {
      if v70 & 1 != 0 { // branch-flip
        if CONCAT17(v213,CONCAT43(v212,v211._1_3_)) == v72 && CONCAT17(v211 as u8,v210._0_7_) == v89 {
// label_105cd3614:
          v52 = v38;
          v56 = v119;
          /* kuna: unstructured goto to label_105cd3618 */ panic!("kuna: unstructured goto to label_105cd3618");
        }
      }
      else if (CONCAT17(v211 as u8,v210._0_7_) == v89 && CONCAT17(v213,CONCAT43(v212,v211._1_3_)) == v72) && v214 == CONCAT13(v176,v26) {
        /* kuna: unstructured goto to label_105cd3614 */ panic!("kuna: unstructured goto to label_105cd3614");
      }
    }
    /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
  }
  if *(&mut a7[-5] as *mut u8) & 1 != 0 { // branch-flip
    if *((a7 as i64 - 0x1f) as *mut i64) != *((a2 as i64 + 0xa9) as *mut i64) || *((a7 as i64 - 0x27) as *mut i64) != *((a2 as i64 + 0xa1) as *mut i64) {
      /* kuna: unstructured goto to label_105cd3528 */ panic!("kuna: unstructured goto to label_105cd3528");
    }
  }
  else if (*((a7 as i64 - 0x27) as *mut i64) != *((a2 as i64 + 0xa1) as *mut i64) || *((a7 as i64 - 0x1f) as *mut i64) != *((a2 as i64 + 0xa9) as *mut i64)) || *((a7 as i64 - 0x17) as *mut i32) != *((a2 as i64 + 0xb1) as *mut i32) {
    /* kuna: unstructured goto to label_105cd3528 */ panic!("kuna: unstructured goto to label_105cd3528");
  }
// label_105cd3618:
  __RNvNtCs3D23YHuNlAj_7deltadb8worktree21shadow_inode_for_path(&mut v35,a2,&mut v52[2],v56);
  v70 = v120;
  v170 = ((v112 as [u8; 7]) >> 0x30) as u8;
  v169 = ((v112 as [u8; 7]) >> 0x28) as u8;
  v168 = v112 as [u8; 5];
  v44 = v111;
  v167 = ((v37 as u64) >> 0x38) as u8;
  v166 = ((v37 as u64) >> 0x30) as u8;
  v165 = ((v37 as u64) >> 8) as [u8; 5];
  v33 = v37 as u8;
  v179 = ((v117 as [u8; 3]) >> 0x10) as u8;
  v178 = ((v117 as [u8; 3]) >> 8) as u8;
  v177 = v117 as u8;
  v176 = (v116 >> 0x18) as u8;
  v175 = CONCAT31(v116 as [u8; 3],v115);
  v174 = ((v114 as [u8; 7]) >> 0x30) as u8;
  v173 = ((v114 as [u8; 7]) >> 0x28) as u8;
  v172 = v114 as [u8; 5];
  v171 = v113;
  v184 = (v118 >> 0x38) as u8;
  v183 = (v118 >> 0x30) as u8;
  v182 = (v118 >> 0x10) as u32;
  v181 = (v118 >> 8) as u8;
  v180 = v118 as u8;
  if ((v120 == v59 && (v120 != 2)) && ((v124 == v27 && (v35 == v65)))) {
    if v59 != 0 { // branch-flip
      if v122 == v85 && v121 == a0 {
// label_105cd3684:
        (*v61)(&mut v33,v92,&mut v38[2],v119);
        if CONCAT17(v167,CONCAT16(v166,CONCAT51(v165,v33))) != 2 {
          /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
        }
        v20 = CONCAT16(v169,CONCAT51(v168,v44));
        if (2 <= (v20 as u64 & 3) - 2 && (v44 & 3 != 0)) {
          v65 = CONCAT17(v170,v20) + -1;
          v210._0_7_ = SUB87((v65 as u64) >> 8,0);
          v36 = v65 as u8;
          v34 = 3;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v36);
        }
      }
    }
    else if (v121 == CONCAT17(v113,v112) && v122 == CONCAT17(v115,v114)) && v123 == v116 {
      /* kuna: unstructured goto to label_105cd3684 */ panic!("kuna: unstructured goto to label_105cd3684");
    }
  }
  v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v38[2],v119);
  if ((SUB168(v19._0_16_,0) != 0 && (SUB168(v19._0_16_,8) != 0)) && ((*v61)(&mut v33,v92,SUB168(v19._0_16_,0),SUB168(v19._0_16_,8)), CONCAT17(v167,CONCAT16(v166,CONCAT51(v165,v33))) == 2)) {
    v20 = CONCAT16(v169,CONCAT51(v168,v44));
    if (2 <= (v20 as u64 & 3) - 2 && (v44 & 3 != 0)) {
      v92 = CONCAT17(v170,v20) + -1;
      v210._0_7_ = SUB87((v92 as u64) >> 8,0);
      v36 = v92 as u8;
      v34 = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v36);
    }
    /* kuna: unstructured goto to label_105cd5b64 */ panic!("kuna: unstructured goto to label_105cd5b64");
  }
  if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2 as i64 + 0xc0,&mut v37) & 1 != 0 {
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree7path_of(&mut v34,a2,&mut v37);
    v65 = CONCAT17(v209,CONCAT61(v208,v34));
    if v65 == -1 {
// label_105cd5b64:
      *((v91 as i64 + 0x59) as *mut u8) = 1;
      v92 = *v38;
      *v38 = v92 + -1;
      LORelease();
      if v92 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v38);
      }
      /* kuna: unstructured goto to label_105cd5a94 */ panic!("kuna: unstructured goto to label_105cd5a94");
    }
    v99 = CONCAT71(v210._0_7_,v36);
    (*v61)(&mut v33,v92,v99,CONCAT44(v212,v211));
    if CONCAT17(v167,CONCAT16(v166,CONCAT51(v165,v33))) == 2 {
      v20 = CONCAT16(v169,CONCAT51(v168,v44));
      if (2 <= (v20 as u64 & 3) - 2 && (v44 & 3 != 0)) {
        v92 = CONCAT17(v170,v20) + -1;
        v195 = ((v92 as u64) >> 8) as [u8; 7];
        v50 = v92 as u8;
        v49 = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v50);
      }
      if v65 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v65,1);
      }
      /* kuna: unstructured goto to label_105cd5b64 */ panic!("kuna: unstructured goto to label_105cd5b64");
    }
    if v65 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v65,1);
    }
  }
  if (v70 != 2 || ((*v61)(&mut v33,v92,&mut v38[2],v119), CONCAT17(v167,CONCAT16(v166,CONCAT51(v165,v33))) != 2)) {
    v56 = v119;
    v52 = v38;
    v195 = v112;
    v50 = v111;
    v194 = ((v37 as u64) >> 0x38) as u8;
    v193 = ((v37 as u64) >> 8) as [u8; 6];
    v49 = v37 as u8;
    v201 = ((v117 as [u8; 3]) >> 0x10) as u8;
    v200 = v117 as u16;
    v199 = v116;
    v198 = v115;
    v197 = ((v114 as [u8; 7]) >> 0x18) as u32;
    v196 = CONCAT71(v114,v113) as u32;
    v203 = (v118 >> 0x20) as u32;
    v202 = v118 as u32;
    (*v61)(&mut v34,v92,&mut v38[2],v119);
    v59 = v34;
    v65 = CONCAT17(v209,CONCAT61(v208,v34));
    if v65 != 2 { // branch-flip
      v100 = v218;
      v70 = v217;
      v64 = CONCAT71(v210._0_7_,v36);
      v85 = CONCAT44(v212,v211);
      v89 = CONCAT17(v216,CONCAT25(v215,CONCAT41(v214,v213)));
      __RNvNtCs3D23YHuNlAj_7deltadb8worktree21shadow_inode_for_path(&mut v33,a2,&mut v52[2],v56);
      if v44 == 2 {
        v85 = CONCAT17(v194,CONCAT61(v193,v49));
        v62 = v50 as u64 ^ (((v85 * 0x517cc1b727220a95) as u64) >> 0x3b | v85 * 0x2f9836e4e44152a0);
        v63 = v62 * 0x517cc1b727220a95;
        if (v65 != 1 || (*((a2 as i64 + 0xd8) as *mut i64) == 0)) {
          v59 = v50 & 1;
        }
        else {
          if v50 != 0 { // branch-flip
            v74 = CONCAT17(v196 as u8,v195) ^ (v63 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v73 = CONCAT17(v198,CONCAT43(v197,v196._1_3_));
          }
          else {
            v73 = (v63 >> 0x3b | v62 * 0x2f9836e4e44152a0) ^ 0x14;
            v73 = CONCAT17(v196 as u8,v195) ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0);
            v74 = CONCAT17(v198,CONCAT43(v197,v196._1_3_)) ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0);
            v73 = v199 as u64;
          }
          v73 ^= v74 * 0x517cc1b727220a95 >> 0x3b | v74 * 0x2f9836e4e44152a0;
          v65 = 0;
          v81 = (v202 as u64 ^ (v73 * 0x517cc1b727220a95 >> 0x3b | v73 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v89 = *((a2 as i64 + 0xc0) as *mut i64);
          v74 = *((a2 as i64 + 200) as *mut u64);
          v80 = (v81 >> 0x39) as u8;
          v81 &= v74;
          v66 = (v89 + v81) as *mut u8;
          v70 = *v66;
          v78 = v66[1];
          v101 = v66[2];
          v102 = v66[3];
          v103 = v66[4];
          v104 = v66[5];
          v105 = v66[6];
          v106 = v66[7];
          v73 = CONCAT17(-(v106 == v80),CONCAT16(-(v105 == v80),CONCAT15(-(v104 == v80),CONCAT14(-(v103 == v80),CONCAT13(-(v102 == v80),CONCAT12(-(v101 == v80),CONCAT11(-(v78 == v80),-(v70 == v80))))))));
          loop {
            v73 &= 0x8080808080808080;
            v59 = v50;
            if v73 != 0 {
              if v50 & 1 != 0 { // branch-flip
                loop {
                  v14 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                  v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
                  v72 = v89 + (v81 + ((LZCOUNT(v14 >> 0x20 | v14 << 0x20) as u64) >> 3) & v74) * -0x130;
                  if ((v202 == *((v72 + -0x110) as *mut u32) && (v85 == *((v72 + -0x130) as *mut i64))) && ((*((v72 + -0x128) as *mut u8) != b'\0' && (CONCAT17(v198,CONCAT43(v197,v196._1_3_)) == *((v72 + -0x11f) as *mut i64) && CONCAT17(v196 as u8,v195) == *((v72 + -0x127) as *mut i64))))) {
                    /* kuna: unstructured goto to label_105cd3ba4 */ panic!("kuna: unstructured goto to label_105cd3ba4");
                  }
                  v73 = v73 - 1 & v73;
                  if !(v73 != 0) {
                    break;
                  }
                }
              }
              else {
                loop {
                  v14 = (v73 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v73 >> 7 & 0xff00ff00ff00ff) << 8;
                  v14 = (v14 & 0xffff0000ffff0000) >> 0x10 | (v14 & 0xffff0000ffff) << 0x10;
                  v72 = v89 + (v81 + ((LZCOUNT(v14 >> 0x20 | v14 << 0x20) as u64) >> 3) & v74) * -0x130;
                  if (((v202 == *((v72 + -0x110) as *mut u32) && (v85 == *((v72 + -0x130) as *mut i64))) && (*((v72 + -0x128) as *mut u8) & 1 == 0)) && ((CONCAT17(v196 as u8,v195) == *((v72 + -0x127) as *mut i64) && CONCAT17(v198,CONCAT43(v197,v196._1_3_)) == *((v72 + -0x11f) as *mut i64)) && v199 == *((v72 + -0x117) as *mut u32))) {
                    /* kuna: unstructured goto to label_105cd3ba4 */ panic!("kuna: unstructured goto to label_105cd3ba4");
                  }
                  v73 = v73 - 1 & v73;
                  if !(v73 != 0) {
                    break;
                  }
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(v106 == 0xff),CONCAT16(-(v105 == 0xff),CONCAT15(-(v104 == 0xff),CONCAT14(-(v103 == 0xff),CONCAT13(-(v102 == 0xff),CONCAT12(-(v101 == 0xff),CONCAT11(-(v78 == 0xff),-(v70 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v65 += 8;
            v81 = v81 + v65 & v74;
            v66 = (v89 + v81) as *mut u8;
            v70 = *v66;
            v78 = v66[1];
            v101 = v66[2];
            v102 = v66[3];
            v103 = v66[4];
            v104 = v66[5];
            v105 = v66[6];
            v106 = v66[7];
            v73 = CONCAT17(-(v106 == v80),CONCAT16(-(v105 == v80),CONCAT15(-(v104 == v80),CONCAT14(-(v103 == v80),CONCAT13(-(v102 == v80),CONCAT12(-(v101 == v80),CONCAT11(-(v78 == v80),-(v70 == v80))))))));
          }
        }
        /* kuna: unstructured goto to label_105cd3968 */ panic!("kuna: unstructured goto to label_105cd3968");
      }
      v40 = CONCAT17(v167,CONCAT16(v166,CONCAT51(v165,v33)));
      v19[8] = v44;
      v19._0_8_ = v40;
      v19._9_5_ = v168;
      v19[0xe] = v169;
      v19[0xf] = v170;
      v99 = CONCAT17(v174,CONCAT16(v173,CONCAT51(v172,v171)));
      v21._8_4_ = v175;
      v21._0_8_ = v99;
      v21[0xc] = v176;
      v21[0xd] = v177;
      v21[0xe] = v178;
      v21[0xf] = v179;
      v136 = SUB167(v19._0_16_,9);
      v135 = v44;
      v140 = SUB163(v21._0_16_,0xd);
      v139 = CONCAT13(v176,((v175 as u32) >> 8) as [u8; 3]);
      v138 = CONCAT17(v175 as u8,((v99 as u64) >> 8) as [u8; 7]);
      v137 = v171;
      v22 = CONCAT42(v182,CONCAT11(v181,v180));
      v20 = CONCAT16(v183,v22);
      v141 = CONCAT17(v184,v20);
      v51 = v22 as u32;
      if ((v51 != v202 || (v40 != CONCAT17(v194,CONCAT61(v193,v49)))) || (v44 != v50)) {
// label_105cd3ddc:
        if *((a2 as i64 + 0xd8) as *mut i64) != 0 {
          v62 = v44 as u64 ^ (((v40 * 0x517cc1b727220a95) as u64) >> 0x3b | v40 * 0x2f9836e4e44152a0);
          if v44 != 1 { // branch-flip
            v62 = (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0) ^ 0x14;
            v62 = CONCAT17(v171,v136) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v63 = v138 ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v62 = v139 as u64;
          }
          else {
            v63 = CONCAT17(v171,v136) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
            v62 = v138;
          }
          v62 ^= v63 * 0x517cc1b727220a95 >> 0x3b | v63 * 0x2f9836e4e44152a0;
          v72 = 0;
          v73 = (v20 as u64 & 0xffffffff ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v77 = *((a2 as i64 + 0xc0) as *mut i64);
          v63 = *((a2 as i64 + 200) as *mut u64);
          v78 = (v73 >> 0x39) as u8;
          v73 &= v63;
          v99 = *((v77 + v73) as *mut u64);
          v62 = CONCAT17(-(((v99 as u64) >> 0x38) as u8 == v78),CONCAT16(-(((v99 as u64) >> 0x30) as u8 == v78),CONCAT15(-(((v99 as u64) >> 0x28) as u8 == v78),CONCAT14(-(((v99 as u64) >> 0x20) as u8 == v78),CONCAT13(-(((v99 as u64) >> 0x18) as u8 == v78),CONCAT12(-(((v99 as u64) >> 0x10) as u8 == v78),CONCAT11(-(((v99 as u64) >> 8) as u8 == v78),-(v99 as u8 == v78))))))));
          loop {
            v62 &= 0x8080808080808080;
            if v62 != 0 {
              if v44 & 1 != 0 { // branch-flip
                loop {
                  v74 = (v62 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v62 >> 7 & 0xff00ff00ff00ff) << 8;
                  v74 = (v74 & 0xffff0000ffff0000) >> 0x10 | (v74 & 0xffff0000ffff) << 0x10;
                  v82 = v77 + (v73 + ((LZCOUNT(v74 >> 0x20 | v74 << 0x20) as u64) >> 3) & v63) * -0x130;
                  if ((v51 == *((v82 + -0x110) as *mut u32) && (v40 == *((v82 + -0x130) as *mut i64))) && ((*((v82 + -0x128) as *mut u8) != b'\0' && (v138 == *((v82 + -0x11f) as *mut u64) && CONCAT17(v171,v136) == *((v82 + -0x127) as *mut i64))))) {
                    /* kuna: unstructured goto to label_105cd3fb0 */ panic!("kuna: unstructured goto to label_105cd3fb0");
                  }
                  v62 = v62 - 1 & v62;
                  if !(v62 != 0) {
                    break;
                  }
                }
              }
              else {
                loop {
                  v74 = (v62 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v62 >> 7 & 0xff00ff00ff00ff) << 8;
                  v74 = (v74 & 0xffff0000ffff0000) >> 0x10 | (v74 & 0xffff0000ffff) << 0x10;
                  v82 = v77 + (v73 + ((LZCOUNT(v74 >> 0x20 | v74 << 0x20) as u64) >> 3) & v63) * -0x130;
                  if ((v51 == *((v82 + -0x110) as *mut u32) && (v40 == *((v82 + -0x130) as *mut i64))) && ((*((v82 + -0x128) as *mut u8) & 1 == 0 && ((CONCAT17(v171,v136) == *((v82 + -0x127) as *mut i64) && v138 == *((v82 + -0x11f) as *mut u64)) && v139 == *((v82 + -0x117) as *mut u32))))) {
                    /* kuna: unstructured goto to label_105cd3fb0 */ panic!("kuna: unstructured goto to label_105cd3fb0");
                  }
                  v62 = v62 - 1 & v62;
                  if !(v62 != 0) {
                    break;
                  }
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v99 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v99 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v99 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v99 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v99 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v99 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v99 as u64) >> 8) as u8 == 0xff),-(v99 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v72 += 8;
            v73 = v73 + v72 & v63;
            v99 = *((v77 + v73) as *mut u64);
            v62 = CONCAT17(-(((v99 as u64) >> 0x38) as u8 == v78),CONCAT16(-(((v99 as u64) >> 0x30) as u8 == v78),CONCAT15(-(((v99 as u64) >> 0x28) as u8 == v78),CONCAT14(-(((v99 as u64) >> 0x20) as u8 == v78),CONCAT13(-(((v99 as u64) >> 0x18) as u8 == v78),CONCAT12(-(((v99 as u64) >> 0x10) as u8 == v78),CONCAT11(-(((v99 as u64) >> 8) as u8 == v78),-(v99 as u8 == v78))))))));
          }
        }
        /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
      }
      if v44 & 1 != 0 { // branch-flip
        if v138 != CONCAT17(v198,CONCAT43(v197,v196._1_3_)) || CONCAT17(v171,v136) != CONCAT17(v196 as u8,v195) {
          /* kuna: unstructured goto to label_105cd3ddc */ panic!("kuna: unstructured goto to label_105cd3ddc");
        }
      }
      else if (CONCAT17(v171,v136) != CONCAT17(v196 as u8,v195) || v138 != CONCAT17(v198,CONCAT43(v197,v196._1_3_))) || v139 != v199 {
        /* kuna: unstructured goto to label_105cd3ddc */ panic!("kuna: unstructured goto to label_105cd3ddc");
      }
    }
    else {
      a4 = CONCAT71(v210._0_7_,v36) as *mut i64;
      v59 = v36 & 3;
      v62 = v36 as u64 & 3;
      if 2 <= v62 { // branch-flip
        v63 = ((v210._0_7_ as [u8; 7]) >> 0x18) as u64;
        if v62 != 3 {
          v63 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v63);
        }
      }
      else if v36 & 3 != 0 { // branch-flip
        v63 = *((a4 as i64 + 0x1f) as *mut u8) as u64;
      }
      else {
        v63 = *(&mut a4[2] as *mut u8) as u64;
      }
      if v63 & 0xff != 0 {
        v19._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(&mut v52[2],v56);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
        a3 = v83;
        if v53 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105cd5b90 */ panic!("kuna: unstructured goto to label_105cd5b90");
        }
        *v53 = 1;
        v53[1] = 1;
        v53[2] = a4 as u64;
        v179 = SUB161(v19._0_16_,7);
        v178 = SUB161(v19._0_16_,6);
        v177 = SUB161(v19._0_16_,5);
        v176 = SUB161(v19._0_16_,4);
        v175 = SUB164(v19._0_16_,0);
        v184 = SUB161(v19._0_16_,0xf);
        v183 = SUB161(v19._0_16_,0xe);
        v182 = SUB164(v19._0_16_,10);
        v181 = SUB161(v19._0_16_,9);
        v180 = SUB161(v19._0_16_,8);
// label_105cd39d4:
        v167 = 0;
        v166 = 0;
        v165 = 0;
        v33 = 0;
        v170 = ((v53 as u64) >> 0x38) as u8;
        v169 = ((v53 as u64) >> 0x30) as u8;
        v168 = ((v53 as u64) >> 8) as [u8; 5];
        v44 = v53 as u8;
        __RNvMsL_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_17SyncToDiskOutcome12record_error(v91,&mut v33);
        /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
      }
      if (2 <= v62 - 2 && (v59 != 0)) {
        v65 = a4 as i64 + -1;
        v170 = ((v65 as u64) >> 0x38) as u8;
        v169 = ((v65 as u64) >> 0x30) as u8;
        v168 = ((v65 as u64) >> 8) as [u8; 5];
        v44 = v65 as u8;
        v33 = 3;
        v66 = &mut v33;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v66[8]); // crossjump-dupe
      }
    }
  }
  else {
    v20 = CONCAT16(v169,CONCAT51(v168,v44));
    if (2 <= (v20 as u64 & 3) - 2 && (v44 & 3 != 0)) {
      v65 = CONCAT17(v170,v20) + -1;
      v210._0_7_ = SUB87((v65 as u64) >> 8,0);
      v36 = v65 as u8;
      v34 = 3;
      v66 = &mut v34;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v66[8]);
    }
  }
// label_105cd4054:
  v15[8] = v111;
  v15._0_8_ = v37;
  v15._9_7_ = v112;
  v16._1_7_ = v114;
  v16[0] = v113;
  v16[8] = v115;
  v16._9_4_ = v116;
  v16._13_3_ = v117;
  v134 = v118;
  a3 = v90; // branch-flip
  if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2 as i64 + 0xc0,v15) & 1 != 0 {
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree7path_of(&mut v39,a2,&mut v37);
    if CONCAT17(v143,CONCAT61(v142,v39)) != -1 { // branch-flip
      v170 = ((v144 as [u8; 7]) >> 0x30) as u8;
      v169 = ((v144 as [u8; 7]) >> 0x28) as u8;
      v168 = v144 as [u8; 5];
      v44 = v45;
      v167 = v143;
      v166 = ((v142 as [u8; 6]) >> 0x28) as u8;
      v165 = v142 as [u8; 5];
      v33 = v39;
      v174 = v147;
      v173 = ((v146 as [u8; 6]) >> 0x28) as u8;
      v172 = v146 as [u8; 5];
      v171 = v145;
      v19._0_16_ = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(&mut v33);
      v56 = v119;
      v52 = v38;
      v54 = SUB168(v19._0_16_,8);
      v58 = SUB168(v19._0_16_,0);
      v42 = v58;
      v205 = v54;
      if (v54 == v119 && (v86 = &mut v38[2], memcmp(&mut v58[2],v86,v54 as u64) == 0)) {
        v65 = *v58;
        *v58 = v65 + -1;
        LORelease();
        if v65 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v42);
        }
        v51 = 0;
        /* kuna: unstructured goto to label_105cd4d38 */ panic!("kuna: unstructured goto to label_105cd4d38");
      }
      v62 = (*v5)(v92,&mut v58[2],v54,&mut v52[2],v56);
      a4 = ((v62 == 0) as u64) as *mut i64;
      if v62 != 0 { // branch-flip
        v63 = v62 & 3;
        if 2 <= v63 { // branch-flip
          if v63 != 3 { // branch-flip
            v73 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v62 >> 0x20);
          }
          else {
            v73 = v62 >> 0x20;
          }
        }
        else if v63 != 0 { // branch-flip
          v73 = *((v62 + 0x1f) as *mut u8) as u64;
        }
        else {
          v73 = *((v62 + 0x10) as *mut u8) as u64;
        }
        if v73 & 0xff != 0 { // branch-flip
          v65 = *v52;
          *v52 = v65 + 1;
          if v65 < 0 {
            (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
          a0 = v92;
          a7 = v91;
          if v54 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105cd5b90 */ panic!("kuna: unstructured goto to label_105cd5b90");
          }
          v94._8_8_ = 1;
          v94._0_8_ = 1;
          *v54 = v94._0_16_;
          *(v54[1] as *mut u64) = v62;
          v179 = ((v52 as u64) >> 0x38) as u8;
          v178 = ((v52 as u64) >> 0x30) as u8;
          v177 = ((v52 as u64) >> 0x28) as u8;
          v176 = ((v52 as u64) >> 0x20) as u8;
          v175 = SUB84(v52,0);
          v184 = ((v56 as u64) >> 0x38) as u8;
          v183 = ((v56 as u64) >> 0x30) as u8;
          v182 = ((v56 as u64) >> 0x10) as u32;
          v181 = ((v56 as u64) >> 8) as u8;
          v180 = v56 as u8;
          v167 = 0;
          v166 = 0;
          v165 = 0;
          v33 = 0;
          v170 = ((v54 as u64) >> 0x38) as u8;
          v169 = ((v54 as u64) >> 0x30) as u8;
          v168 = ((v54 as u64) >> 8) as [u8; 5];
          v44 = v54 as u8;
          __RNvMsL_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_17SyncToDiskOutcome12record_error(v91,&mut v33);
        }
        else {
          *((v91 as i64 + 0x59) as *mut u8) = 1;
          if (2 <= v63 - 2 && (v63 != 0)) {
            v65 = v62 - 1;
            v170 = ((v65 as u64) >> 0x38) as u8;
            v169 = ((v65 as u64) >> 0x30) as u8;
            v168 = ((v65 as u64) >> 8) as [u8; 5];
            v44 = v65 as u8;
            v33 = 3;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v44);
          }
        }
      }
      else {
        v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v42[2],v205);
        if (SUB168(v19._0_16_,0) != 0 && (SUB168(v19._0_16_,8) != 0)) {
          v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc();
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(a2 as i64 + 0x120,SUB168(v19._0_16_,0),SUB168(v19._0_16_,8));
        }
        v65 = a7[-6];
        v143 = ((v65 as u64) >> 0x38) as u8;
        v142 = ((v65 as u64) >> 8) as [u8; 6];
        v39 = v65 as u8;
        v144 = ((a7[-5] as u64) >> 8) as [u8; 7];
        v45 = a7[-5] as u8;
        v19._0_16_ = *(&mut a7[-4] as *mut [u8; 16]);
        v150 = SUB161(v19._0_16_,0xf);
        v149 = SUB166(v19._0_16_,9);
        v148 = SUB161(v19._0_16_,8);
        v147 = SUB161(v19._0_16_,7);
        v146 = SUB166(v19._0_16_,1);
        v145 = SUB161(v19._0_16_,0);
        v65 = a7[-2];
        v153 = ((v65 as u64) >> 0x38) as u8;
        v152 = ((v65 as u64) >> 8) as [u8; 6];
        v151 = v65 as u8;
        v58 = a7[-0x13] as *mut i64;
        v65 = *v58;
        *v58 = v65 + 1;
        if v65 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
          return;
        }
        v170 = SUB161(v15._0_16_,0xf);
        v169 = SUB161(v15._0_16_,0xe);
        v168 = SUB165(v15._0_16_,9);
        v44 = SUB161(v15._0_16_,8);
        v167 = SUB161(v15._0_16_,7);
        v166 = SUB161(v15._0_16_,6);
        v165 = SUB165(v15._0_16_,1);
        v33 = SUB161(v15._0_16_,0);
        v179 = SUB161(v16._0_16_,0xf);
        v178 = SUB161(v16._0_16_,0xe);
        v177 = SUB161(v16._0_16_,0xd);
        v176 = SUB161(v16._0_16_,0xc);
        v175 = SUB164(v16._0_16_,8);
        v174 = SUB161(v16._0_16_,7);
        v173 = SUB161(v16._0_16_,6);
        v172 = SUB165(v16._0_16_,1);
        v171 = SUB161(v16._0_16_,0);
        v184 = (v134 >> 0x38) as u8;
        v183 = (v134 >> 0x30) as u8;
        v182 = (v134 >> 0x10) as u32;
        v181 = (v134 >> 8) as u8;
        v180 = v134 as u8;
        __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree8relocate(a2,&mut v33,&mut v39,v58,a7[-0x12]);
        if *(&mut a7[-1] as *mut u8) == b'\0' {
          (*v61)(&mut v39,v92,&mut v52[2],v56);
          v65 = CONCAT17(v143,CONCAT61(v142,v39));
          if v65 != 2 { // branch-flip
            v170 = SUB161(v15._0_16_,0xf);
            v169 = SUB161(v15._0_16_,0xe);
            v168 = SUB165(v15._0_16_,9);
            v44 = SUB161(v15._0_16_,8);
            v167 = SUB161(v15._0_16_,7);
            v166 = SUB161(v15._0_16_,6);
            v165 = SUB165(v15._0_16_,1);
            v33 = SUB161(v15._0_16_,0);
            v179 = SUB161(v16._0_16_,0xf);
            v178 = SUB161(v16._0_16_,0xe);
            v177 = SUB161(v16._0_16_,0xd);
            v176 = SUB161(v16._0_16_,0xc);
            v175 = SUB164(v16._0_16_,8);
            v174 = SUB161(v16._0_16_,7);
            v173 = SUB161(v16._0_16_,6);
            v172 = SUB165(v16._0_16_,1);
            v171 = SUB161(v16._0_16_,0);
            v184 = (v134 >> 0x38) as u8;
            v183 = (v134 >> 0x30) as u8;
            v182 = (v134 >> 0x10) as u32;
            v181 = (v134 >> 8) as u8;
            v180 = v134 as u8;
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree8set_stat(a2,&mut v33,&mut v39);
            v99 = CONCAT71(v144,v45);
          }
          else {
            v99 = CONCAT71(v144,v45);
            v65 = 2;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCs3D23YHuNlAj_7deltadb14worktree_types14WorktreeFsStatNtNtNtB4_2io5error5ErrorEEB11_(v65,v99);
        }
      }
      v65 = *v42;
      *v42 = v65 + -1;
      LORelease();
      if v65 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v42);
      }
    }
    else {
      a4 = core::ptr::null_mut__;
    }
// label_105cd4d20:
    v51 = a4 as u32;
  }
  else {
    v56 = v119;
    v52 = v38;
    if *(&mut a7[-1] as *mut u8) != b'\0' { // branch-flip
      if *(&mut a7[-1] as *mut u8) != 0x1 {
        if v68 != 0 {
          v62 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEB1T_(&mut v83[4],v15);
          v65 = 0;
          v59 = (v62 >> 0x39) as u8;
          loop {
            v62 &= v71;
            v99 = *((v3 + v62) as *mut u64);
            v70 = ((v99 as u64) >> 8) as u8;
            v100 = ((v99 as u64) >> 0x10) as u8;
            v78 = ((v99 as u64) >> 0x18) as u8;
            v101 = ((v99 as u64) >> 0x20) as u8;
            v102 = ((v99 as u64) >> 0x28) as u8;
            v103 = ((v99 as u64) >> 0x30) as u8;
            v104 = ((v99 as u64) >> 0x38) as u8;
            v63 = CONCAT17(-(v104 == v59),CONCAT16(-(v103 == v59),CONCAT15(-(v102 == v59),CONCAT14(-(v101 == v59),CONCAT13(-(v78 == v59),CONCAT12(-(v100 == v59),CONCAT11(-(v70 == v59),-(v99 as u8 == v59)))))))) & 0x8080808080808080;
            while v63 != 0 {
              v73 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
              v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
              v64 = v3 + (v62 + ((LZCOUNT(v73 >> 0x20 | v73 << 0x20) as u64) >> 3) & v71) * -0x58;
              v73 = __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtB2_10EquivalentBq_E10equivalentBu_(&mut v37,v64 + -0x58);
              v30 = v184;
              v13 = v183;
              v80 = v180;
              v106 = v179;
              v105 = v178;
              if v73 & 1 != 0 {
                v56 = v119;
                v52 = v38;
                if *((v64 + -0x30) as *mut u8) != 0x2 {
                  /* kuna: unstructured goto to label_105cd463c */ panic!("kuna: unstructured goto to label_105cd463c");
                }
                v65 = **((v64 + -0x28) as *mut *mut i64);
                **((v64 + -0x28) as *mut *mut i64) = v65 + 1;
                if v65 < 0 {
                  (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
                  return;
                }
                v58 = *((v64 + -0x28) as *mut *mut i64);
                v155 = *((v64 + -0x20) as *mut *mut [u8; 16]);
                v178 = ((v38 as u64) >> 0x30) as u8; // branch-flip
                v59 = v178;
                v179 = ((v38 as u64) >> 0x38) as u8;
                v70 = v179;
                v180 = v119 as u8;
                v100 = v180;
                v183 = ((v119 as u64) >> 0x30) as u8;
                v28 = v183;
                v184 = ((v119 as u64) >> 0x38) as u8;
                v78 = v184;
                v47 = v58;
                v178 = v105;
                v179 = v106;
                v180 = v80;
                v183 = v13;
                v184 = v30;
                if a6 != 0 {
                  __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(&mut v33,&mut v58[2],v155);
                  (*v4)(v43,v92,&mut v52[2],v56,&mut v33);
// label_105cd4f10:
                  if v43._0_8_ == 2 {
                    v62 = v43._8_8_;
                    /* kuna: unstructured goto to label_105cd4f24 */ panic!("kuna: unstructured goto to label_105cd4f24");
                  }
                  v46._0_16_ = *(&mut a7[-6] as *mut [u8; 16]);
                  v163._0_16_ = *(&mut a7[-4] as *mut [u8; 16]);
                  v164 = a7[-2];
                  v86 = a7[-0x13] as *mut i64;
                  v65 = *v86;
                  *v86 = v65 + 1;
                  if v65 < 0 {
                    (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
                    return;
                  }
                  v65 = a7[-0x12];
                  __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v42,a5);
                  v60 = *(&mut a7[-0x11] as *mut u8);
                  if v60 != b'\0' { // branch-flip
                    if v60 != 0x2 {
                      __RNvXsA_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_ENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBM_(&mut v39,&mut a7[-0x10]);
                      v212._0_3_ = ((v144 as [u8; 7]) >> 0x20) as [u8; 3];
                      v211 = v144 as u32;
                      v210[6] = v45;
                      v210._0_6_ = (CONCAT17(v143,CONCAT61(v142,v39)) >> 0x10) as [u8; 6];
                      v36 = v142 as u8;
                      v209 = v39;
                      v215 = (CONCAT17(v147,CONCAT61(v146,v145)) >> 0x30) as u16;
                      v214 = ((v146 as [u8; 6]) >> 8) as u32;
                      v213 = v146 as u8;
                      v212 = CONCAT13(v145,v212 as [u8; 3]);
                      v220._0_3_ = (CONCAT17(v150,CONCAT61(v149,v148)) >> 0x28) as [u8; 3];
                      v219 = ((v149 as [u8; 6]) >> 0x10) as u16;
                      v218 = ((v149 as [u8; 6]) >> 8) as u8;
                      v217 = v149 as u8;
                      v216 = v148;
                      v221 = (CONCAT17(v153,CONCAT61(v152,v151)) >> 8) as [u8; 7];
                      v220 = CONCAT13(v151,v220 as [u8; 3]);
                      v60 = 0x1;
                    }
                  }
                  else {
                    v19._0_16_ = *((a7 as i64 - 0x87) as *mut [u8; 16]);
                    v210._0_7_ = SUB167(v19._0_16_,9);
                    v36 = SUB161(v19._0_16_,8);
                    v209 = SUB161(v19._0_16_,7);
                    v208 = SUB166(v19._0_16_,1);
                    v34 = SUB161(v19._0_16_,0);
                    v211 = *((a7 as i64 - 0x77) as *mut u32);
                  }
                  v64 = *v52;
                  *v52 = v64 + 1;
                  if v64 < 0 {
                    (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
                    return;
                  }
                  v17._8_8_ = v205 as u64;
                  v17._0_8_ = v42 as u64;
                  v18._0_16_ = v206._0_16_;
                  v180 = v209;
                  v179 = ((v208 as [u8; 6]) >> 0x28) as u8;
                  v178 = ((v208 as [u8; 6]) >> 0x20) as u8;
                  v177 = ((v208 as [u8; 6]) >> 0x18) as u8;
                  v176 = ((v208 as [u8; 6]) >> 0x10) as u8;
                  v175._1_3_ = CONCAT61(v208,v34) as [u8; 3];
                  v185 = SUB71(v210._0_7_,6);
                  v184 = SUB71(v210._0_7_,5);
                  v183 = SUB71(v210._0_7_,4);
                  v182 = SUB74(v210._0_7_,0);
                  v181 = v36;
                  v191 = v207;
                  v175 = CONCAT31(v175._1_3_,v60);
                  v188 = CONCAT26(v215,CONCAT42(v214,CONCAT11(v213,((v212 as u32) >> 0x18) as u8))) as *mut i64;
                  v187 = ((v212 as u32) >> 8) as u16;
                  v186 = CONCAT44(v212,v211) as [u8; 5];
                  v25[1] = v217;
                  v25[0] = v216;
                  v25[2] = v218;
                  v25._3_2_ = v219;
                  v25._5_4_ = v220;
                  v25._9_7_ = v221;
                  v190._0_15_ = SUB1615(v25._0_16_,1);
                  v189 = v216;
                  v167 = 0;
                  v166 = 0;
                  v165 = 0;
                  v33 = 2;
                  v168 = ((v52 as u64) >> 8) as [u8; 5];
                  v44 = v52 as u8;
                  v172 = ((v56 as u64) >> 8) as [u8; 5];
                  v192 = 0;
                  v169 = v59;
                  v170 = v70;
                  v171 = v100;
                  v173 = v28;
                  v174 = v78;
                  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6insert(a2,v15,v46,v86,v65,2,v43,&mut v33);
                  a4 = 0x1 as *mut i64;
                }
                else {
                  v62 = (*v9)(v92,&mut v38[2],v119,&mut v58[2]);
                  if v62 == 0 {
                    (*v61)(v43,v92,&mut v52[2],v56);
                    /* kuna: unstructured goto to label_105cd4f10 */ panic!("kuna: unstructured goto to label_105cd4f10");
                  }
                  v43._8_8_ = v62;
                  v43._0_8_ = 2;
// label_105cd4f24:
                  v63 = v62 & 3;
                  if 2 <= v63 { // branch-flip
                    if v63 != 3 { // branch-flip
                      v63 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v62 >> 0x20);
                    }
                    else {
                      v63 = v62 >> 0x20;
                    }
                  }
                  else if v63 != 0 { // branch-flip
                    v63 = *((v62 + 0x1f) as *mut u8) as u64;
                  }
                  else {
                    v63 = *((v62 + 0x10) as *mut u8) as u64;
                  }
                  if v63 & 0xff != 0 { // branch-flip
                    v65 = *v52;
                    *v52 = v65 + 1;
                    if v65 < 0 {
                      (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
                      return;
                    }
                    v54 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit() as *mut [u8; 16];
                    v97._8_8_ = 1;
                    v97._0_8_ = 1;
                    *v54 = v97._0_16_;
                    *(v54[1] as *mut u64) = v62;
                    v177 = ((v52 as u64) >> 0x28) as u8;
                    v176 = ((v52 as u64) >> 0x20) as u8;
                    v175 = SUB84(v52,0);
                    v182 = ((v56 as u64) >> 0x10) as u32;
                    v181 = ((v56 as u64) >> 8) as u8;
                    v167 = 0;
                    v166 = 0;
                    v165 = 0;
                    v33 = 0;
                    v170 = ((v54 as u64) >> 0x38) as u8;
                    v169 = ((v54 as u64) >> 0x30) as u8;
                    v168 = ((v54 as u64) >> 8) as [u8; 5];
                    v44 = v54 as u8;
                    v178 = v59;
                    v179 = v70;
                    v180 = v100;
                    v183 = v28;
                    v184 = v78;
                    __RNvMsL_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_17SyncToDiskOutcome12record_error(v91,&mut v33);
                    a4 = core::ptr::null_mut__;
                  }
                  else {
                    v167 = (v62 >> 0x38) as u8;
                    v166 = (v62 >> 0x30) as u8;
                    v165 = (v62 >> 8) as [u8; 5];
                    v33 = v62 as u8;
                    *((v91 as i64 + 0x59) as *mut u8) = 1;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs3D23YHuNlAj_7deltadb(&mut v33);
                    a4 = core::ptr::null_mut__;
                  }
                }
                v65 = *v58;
                *v58 = v65 + -1;
                LORelease();
                if v65 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetE9drop_slowBK_(&mut v47);
                }
                /* kuna: unstructured goto to label_105cd4d20 */ panic!("kuna: unstructured goto to label_105cd4d20");
              }
              v63 = v63 - 1 & v63;
            }
            if NEON_umaxv(CONCAT17(-(v104 == 0xff),CONCAT16(-(v103 == 0xff),CONCAT15(-(v102 == 0xff),CONCAT14(-(v101 == 0xff),CONCAT13(-(v78 == 0xff),CONCAT12(-(v100 == 0xff),CONCAT11(-(v70 == 0xff),-(v99 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v65 += 8;
            v62 += v65;
          }
        }
// label_105cd463c:
        v51 = 0;
        /* kuna: unstructured goto to label_105cd4d38 */ panic!("kuna: unstructured goto to label_105cd4d38");
      }
      if v68 != 0 {
        v62 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEB1T_(&mut v83[4],v15);
        v65 = 0;
        v59 = (v62 >> 0x39) as u8;
        loop {
          v62 &= v71;
          v99 = *((v3 + v62) as *mut u64);
          v70 = ((v99 as u64) >> 8) as u8;
          v100 = ((v99 as u64) >> 0x10) as u8;
          v78 = ((v99 as u64) >> 0x18) as u8;
          v101 = ((v99 as u64) >> 0x20) as u8;
          v102 = ((v99 as u64) >> 0x28) as u8;
          v103 = ((v99 as u64) >> 0x30) as u8;
          v104 = ((v99 as u64) >> 0x38) as u8;
          v63 = CONCAT17(-(v104 == v59),CONCAT16(-(v103 == v59),CONCAT15(-(v102 == v59),CONCAT14(-(v101 == v59),CONCAT13(-(v78 == v59),CONCAT12(-(v100 == v59),CONCAT11(-(v70 == v59),-(v99 as u8 == v59)))))))) & 0x8080808080808080;
          while v63 != 0 {
            v73 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
            v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
            v64 = v3 + (v62 + ((LZCOUNT(v73 >> 0x20 | v73 << 0x20) as u64) >> 3) & v71) * -0x58;
            if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtB2_10EquivalentBq_E10equivalentBu_(&mut v37,v64 + -0x58) & 1 != 0 {
              if *((v64 + -0x30) as *mut u8) != b'\0' { // branch-flip
                if *((v64 + -0x30) as *mut u8) != 0x1 {
                  /* kuna: unstructured goto to label_105cd459c */ panic!("kuna: unstructured goto to label_105cd459c");
                }
                (*(**((v64 + -0x28) as *mut *mut u64) as *mut *const ()))(&mut v42,v64 + -0x10,*((v64 + -0x20) as *mut u64),*((v64 + -0x18) as *mut u64));
                v52 = v38;
                v178 = SUB161(v206._0_16_,7);
                v59 = v178;
                v177 = SUB161(v206._0_16_,6);
                v173 = v177;
                v174 = SUB161(v206._0_16_,0);
                v183 = SUB161(v206._0_16_,0xf);
                v182 = SUB164(v206._0_16_,0xb);
                v181 = SUB161(v206._0_16_,10);
                v180 = SUB161(v206._0_16_,9);
                v179 = SUB161(v206._0_16_,8);
                v167 = v42 as u8;
                v170 = v205 as u8;
                v44 = v170;
                v143 = v167;
                v142 = (CONCAT16(v166,CONCAT51(v165,v33)) >> 8) as [u8; 6];
                v39 = v33;
                v144 = (CONCAT17(v170,((v42 as u64) >> 8) as [u8; 7]) >> 8) as [u8; 7];
                v45 = ((v42 as u64) >> 8) as u8;
                v147 = v174;
                v146 = ((v205 as u64) >> 0x10) as [u8; 6];
                v145 = ((v205 as u64) >> 8) as u8;
                v149 = SUB166(v206._0_16_,2);
                v148 = SUB161(v206._0_16_,1);
                v152 = SUB166(v206._0_16_,10);
                v170 = ((v205 as u64) >> 0x38) as u8;
                v169 = ((v205 as u64) >> 0x30) as u8;
                v168 = ((v205 as u64) >> 8) as [u8; 5];
                v166 = ((v42 as u64) >> 0x30) as u8;
                v165 = ((v42 as u64) >> 8) as [u8; 5];
                v178 = SUB161(v206._0_16_,0xe);
                v177 = SUB161(v206._0_16_,0xd);
                v176 = SUB161(v206._0_16_,0xc);
                v175 = SUB164(v206._0_16_,8);
                v172 = SUB165(v206._0_16_,1);
                v107 = v119;
                v150 = v179;
                v151 = v180;
                v33 = v167;
                v167 = ((v42 as u64) >> 0x38) as u8;
                v171 = v174;
                v174 = v59;
                v179 = v183;
                (*v4)(&mut v42,v92,&mut v38[2],v119,&mut v33);
              }
              else {
                __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(&mut v42,v64 + -0x28);
                v52 = v38;
                v186 = ((v207 as u64) >> 0x18) as [u8; 5];
                v185 = ((v207 as u64) >> 0x10) as u8;
                v177 = SUB161(v206._0_16_,7);
                v59 = v177;
                v174 = SUB161(v206._0_16_,1);
                v173 = SUB161(v206._0_16_,0);
                v171 = v173;
                v179 = SUB161(v206._0_16_,9);
                v151 = v179;
                v178 = SUB161(v206._0_16_,8);
                v150 = v178;
                v167 = ((v42 as u64) >> 8) as u8;
                v166 = v42 as u8;
                v170 = ((v205 as u64) >> 8) as u8;
                v169 = v205 as u8;
                v44 = v169;
                v142 = CONCAT51(v165,v33);
                v144 = CONCAT16(v169,((v42 as u64) >> 0x10) as [u8; 6]);
                v146 = ((v205 as u64) >> 0x10) as [u8; 6];
                v45 = v167;
                v143 = v166;
                v145 = v170;
                v148 = v174;
                v147 = v173;
                v149 = SUB166(v206._0_16_,2);
                v152 = SUB166(v206._0_16_,10);
                v154 = ((v207 as u64) >> 8) as [u8; 7];
                v153 = v207 as u8;
                v170 = ((v205 as u64) >> 0x38) as u8;
                v169 = ((v205 as u64) >> 0x30) as u8;
                v168 = ((v205 as u64) >> 8) as [u8; 5];
                v167 = ((v42 as u64) >> 0x38) as u8;
                v165 = ((v42 as u64) >> 8) as [u8; 5];
                v179 = SUB161(v206._0_16_,0xf);
                v178 = SUB161(v206._0_16_,0xe);
                v177 = SUB161(v206._0_16_,0xd);
                v176 = SUB161(v206._0_16_,0xc);
                v175 = SUB164(v206._0_16_,8);
                v173 = SUB161(v206._0_16_,6);
                v172 = SUB165(v206._0_16_,1);
                v184 = ((v207 as u64) >> 0x38) as u8;
                v183 = ((v207 as u64) >> 0x30) as u8;
                v182 = ((v207 as u64) >> 0x10) as u32;
                v181 = ((v207 as u64) >> 8) as u8;
                v107 = v119;
                v33 = v166;
                v166 = ((v42 as u64) >> 0x30) as u8;
                v174 = v59;
                v180 = v153;
                (*v10)(&mut v42,v92,&mut v38[2],v119,&mut v33,*((v64 + -0x2f) as *mut u8));
              }
              v88 = 0;
              /* kuna: unstructured goto to label_105cd4a78 */ panic!("kuna: unstructured goto to label_105cd4a78");
            }
            v63 = v63 - 1 & v63;
          }
          if NEON_umaxv(CONCAT17(-(v104 == 0xff),CONCAT16(-(v103 == 0xff),CONCAT15(-(v102 == 0xff),CONCAT14(-(v101 == 0xff),CONCAT13(-(v78 == 0xff),CONCAT12(-(v100 == 0xff),CONCAT11(-(v70 == 0xff),-(v99 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v65 += 8;
          v62 += v65;
        }
      }
// label_105cd459c:
      v107 = v119;
      v52 = v38;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB7_9allocator12ArcAllocatorE3newB10_(&mut v33);
      (*v10)(&mut v42,v92,&mut v52[2],v107,&mut v33,0);
      v88 = 1;
// label_105cd4a78:
      v56 = v205;
      v58 = v42;
      v103 = v184;
      v13 = v183;
      v101 = v180;
      v100 = v179;
      v59 = v178;
      v178 = ((v52 as u64) >> 0x30) as u8;
      v70 = v178;
      v179 = ((v52 as u64) >> 0x38) as u8;
      v78 = v179;
      v180 = v107 as u8;
      v102 = v180;
      v183 = ((v107 as u64) >> 0x30) as u8;
      v28 = v183;
      v184 = ((v107 as u64) >> 0x38) as u8;
      v104 = v184;
      v178 = v59;
      v179 = v100;
      v180 = v101;
      v183 = v13;
      v184 = v103;
      if v42 != 0x2 as *mut i64 { // branch-flip
        v84 = v207 as u8;
        v13 = *((a7 as i64 - 7) as *mut u8);
        if (*v11)(v92) & 1 == 0 {
          v54 = (*v6)(v92,&mut v52[2],v107,v13) as *mut [u8; 16];
          v84 = v13;
          if v54 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105cd4b00 */ panic!("kuna: unstructured goto to label_105cd4b00");
          }
        }
        v156 = v206._0_8_;
        v157 = v206._8_8_;
        v160 = ((v207 as u64) >> 0x28) as [u8; 3];
        v47 = v58;
        v155 = v56;
        v43._0_16_ = *(&mut a7[-6] as *mut [u8; 16]);
        v161._0_16_ = *(&mut a7[-4] as *mut [u8; 16]);
        v162 = a7[-2];
        v58 = a7[-0x13] as *mut i64;
        v65 = *v58;
        *v58 = v65 + 1;
        v158 = v84;
        v159 = v207._1_4_;
        if v65 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
          return;
        }
        v65 = a7[-0x12];
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v46,a5);
        if v88 {
          v60 = 0x2;
        }
        else {
          v60 = *(&mut a7[-0x11] as *mut u8);
          if v60 != b'\0' { // branch-flip
            if v60 != 0x2 {
              __RNvXsA_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_ENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBM_(&mut v42,&mut a7[-0x10]);
              v24._8_8_ = v205 as u64;
              v24._0_8_ = v42 as u64;
              v197._0_3_ = ((v205 as u64) >> 0x28) as [u8; 3];
              v196 = ((v205 as u64) >> 8) as u32;
              v195 = SUB167(v24._0_16_,2);
              v50 = ((v42 as u64) >> 8) as u8;
              v194 = v42 as u8;
              v200 = SUB162(v206._0_16_,6);
              v199 = SUB164(v206._0_16_,2);
              v198 = SUB161(v206._0_16_,1);
              v197._3_1_ = SUB161(v206._0_16_,0);
              v203._0_3_ = SUB163(v206._0_16_,0xd);
              v202 = SUB164(v206._0_16_,9);
              v201 = SUB161(v206._0_16_,8);
              v204 = ((v207 as u64) >> 8) as [u8; 7];
              v203._3_1_ = v207 as u8;
              v60 = 0x1;
            }
          }
          else {
            v19._0_16_ = *((a7 as i64 - 0x87) as *mut [u8; 16]);
            v195 = SUB167(v19._0_16_,9);
            v50 = SUB161(v19._0_16_,8);
            v194 = SUB161(v19._0_16_,7);
            v193 = SUB166(v19._0_16_,1);
            v49 = SUB161(v19._0_16_,0);
            v196 = *((a7 as i64 - 0x77) as *mut u32);
          }
        }
        v64 = *v52;
        *v52 = v64 + 1;
        if v64 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
          return;
        }
        v192 = *((a7 as i64 - 7) as *mut u8);
        v17._0_16_ = v46._0_16_;
        v18._0_16_ = v163._0_16_;
        v180 = v194;
        v179 = ((v193 as [u8; 6]) >> 0x28) as u8;
        v178 = ((v193 as [u8; 6]) >> 0x20) as u8;
        v177 = ((v193 as [u8; 6]) >> 0x18) as u8;
        v176 = ((v193 as [u8; 6]) >> 0x10) as u8;
        v175._1_3_ = CONCAT61(v193,v49) as [u8; 3];
        v185 = ((v195 as [u8; 7]) >> 0x30) as u8;
        v184 = ((v195 as [u8; 7]) >> 0x28) as u8;
        v183 = ((v195 as [u8; 7]) >> 0x20) as u8;
        v182 = v195 as u32;
        v181 = v50;
        v191 = v164;
        v175 = CONCAT31(v175._1_3_,v60);
        v188 = CONCAT26(v200,CONCAT42(v199,CONCAT11(v198,((v197 as u32) >> 0x18) as u8))) as *mut i64;
        v187 = ((v197 as u32) >> 8) as u16;
        v186 = CONCAT44(v197,v196) as [u8; 5];
        v23._1_4_ = v202;
        v23[0] = v201;
        v23._5_4_ = v203;
        v23._9_7_ = v204;
        v190._0_15_ = SUB1615(v23._0_16_,1);
        v189 = v201;
        v167 = 0;
        v166 = 0;
        v165 = 0;
        v33 = 0;
        v168 = ((v52 as u64) >> 8) as [u8; 5];
        v44 = v52 as u8;
        v172 = ((v107 as u64) >> 8) as [u8; 5];
        v51 = 1;
        v169 = v70;
        v170 = v78;
        v171 = v102;
        v173 = v28;
        v174 = v104;
        __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6insert(a2,v15,v43,v58,v65,1,&mut v47,&mut v33);
      }
      else {
        v54 = v205;
// label_105cd4b00:
        v62 = v54 as u64 & 3;
        if 2 <= v62 { // branch-flip
          v63 = (v54 as u64) >> 0x20;
          if v62 != 3 {
            v63 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v63);
          }
        }
        else if v62 != 0 { // branch-flip
          v63 = (v54[1][0xf] as u8) as u64;
        }
        else {
          v63 = (v54[1][0] as u8) as u64;
        }
        a4 = 0x1 as *mut i64;
        if v63 & 0xff == 0 {
          *((v91 as i64 + 0x59) as *mut u8) = 1;
          /* kuna: unstructured goto to label_105cd4c94 */ panic!("kuna: unstructured goto to label_105cd4c94");
        }
        v65 = *v52;
        *v52 = v65 + 1;
        if v65 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v56 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        a0 = v92;
        a7 = v91;
        if v56 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105cd5b90 */ panic!("kuna: unstructured goto to label_105cd5b90");
        }
        v96._8_8_ = 1;
        v96._0_8_ = 1;
        *v56 = v96._0_16_;
        *(v56[1] as *mut *mut [u8; 16]) = v54;
        v177 = ((v52 as u64) >> 0x28) as u8;
        v176 = ((v52 as u64) >> 0x20) as u8;
        v175 = SUB84(v52,0);
        v182 = ((v107 as u64) >> 0x10) as u32;
        v181 = ((v107 as u64) >> 8) as u8;
        v167 = 0;
        v166 = 0;
        v165 = 0;
        v33 = 0;
        v170 = ((v56 as u64) >> 0x38) as u8;
        v169 = ((v56 as u64) >> 0x30) as u8;
        v168 = ((v56 as u64) >> 8) as [u8; 5];
        v44 = v56 as u8;
        v178 = v70;
        v179 = v78;
        v180 = v102;
        v183 = v28;
        v184 = v104;
        __RNvMsL_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_17SyncToDiskOutcome12record_error(v91,&mut v33);
        v51 = 0;
      }
    }
    else {
      v54 = (*v69)(v92,&mut v38[2],v119) as *mut [u8; 16];
      v103 = v184;
      v13 = v183;
      v101 = v180;
      v100 = v179;
      v59 = v178;
      v178 = ((v52 as u64) >> 0x30) as u8; // branch-flip
      v70 = v178;
      v179 = ((v52 as u64) >> 0x38) as u8;
      v78 = v179;
      v180 = v56 as u8;
      v102 = v180;
      v183 = ((v56 as u64) >> 0x30) as u8;
      v28 = v183;
      v184 = ((v56 as u64) >> 0x38) as u8;
      v104 = v184;
      v178 = v59;
      v179 = v100;
      v180 = v101;
      v183 = v13;
      v184 = v103;
      if v54 != core::ptr::null_mut__ {
        v62 = v54 as u64 & 3;
        if 2 <= v62 { // branch-flip
          if v62 != 3 { // branch-flip
            v51 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))((v54 as u64) >> 0x20);
          }
          else {
            v51 = ((v54 as u64) >> 0x20) as u32;
          }
        }
        else if v62 != 0 { // branch-flip
          v51 = (v54[1][0xf] as u8) as u32;
        }
        else {
          v51 = (v54[1][0] as u8) as u32;
        }
        if v51 & 0xff == 0xc {
          (*v61)(&mut v33,v92,&mut v52[2],v56);
          if CONCAT17(v167,CONCAT16(v166,CONCAT51(v165,v33))) != 2 { // branch-flip
            if v181 == 0 {
              if (2 <= v62 - 2 && (v62 != 0)) {
                v67 = &mut v54[-1][0xf];
                v170 = ((v67 as u64) >> 0x38) as u8;
                v169 = ((v67 as u64) >> 0x30) as u8;
                v168 = ((v67 as u64) >> 8) as [u8; 5];
                v44 = v67 as u8;
                v33 = 3;
                __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v44);
              }
              /* kuna: unstructured goto to label_105cd489c */ panic!("kuna: unstructured goto to label_105cd489c");
            }
          }
          else {
            v20 = CONCAT16(v169,CONCAT51(v168,v44));
            if (2 <= (v20 as u64 & 3) - 2 && (v44 & 3 != 0)) {
              v65 = CONCAT17(v170,v20) + -1;
              v144 = ((v65 as u64) >> 8) as [u8; 7];
              v45 = v65 as u8;
              v39 = 3;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v45);
            }
          }
        }
      }
      else {
// label_105cd489c:
        (*v61)(v46,v92,&mut v52[2],v56);
        if v46._0_8_ != 2 {
          if v164._1_1_ != b'\0' {
            v51 = 0;
            *((v91 as i64 + 0x59) as *mut u8) = 1;
            /* kuna: unstructured goto to label_105cd4d38 */ panic!("kuna: unstructured goto to label_105cd4d38");
          }
          v42 = a7[-6] as *mut i64;
          v205 = a7[-5] as *mut [u8; 16];
          v206._0_16_ = *(&mut a7[-4] as *mut [u8; 16]);
          v207 = a7[-2];
          v58 = a7[-0x13] as *mut i64;
          v65 = *v58;
          *v58 = v65 + 1;
          if v65 < 0 {
            (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
            return;
          }
          v64 = a7[-0x12];
          __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a5);
          v65 = *v52;
          *v52 = v65 + 1;
          if v65 < 0 {
            (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
            return;
          }
          v17._1_6_ = v142;
          v17[0] = v39;
          v17[7] = v143;
          v17[8] = v45;
          v17._9_7_ = v144;
          v18._1_6_ = v146;
          v18[0] = v145;
          v18[7] = v147;
          v18[8] = v148;
          v18._9_6_ = v149;
          v18[0xf] = v150;
          v191 = CONCAT17(v153,CONCAT61(v152,v151));
          v175 = CONCAT31(v175._1_3_,2);
          a4 = 0x1 as *mut i64;
          v167 = 0;
          v166 = 0;
          v165 = 0;
          v33 = 1;
          v168 = ((v52 as u64) >> 8) as [u8; 5];
          v44 = v52 as u8;
          v172 = ((v56 as u64) >> 8) as [u8; 5];
          v192 = 0;
          v169 = v70;
          v170 = v78;
          v171 = v102;
          v173 = v28;
          v174 = v104;
          __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6insert(a2,v15,&mut v42,v58,v64,0,v46,&mut v33);
          /* kuna: unstructured goto to label_105cd4d20 */ panic!("kuna: unstructured goto to label_105cd4d20");
        }
        v54 = v46._8_8_ as *mut [u8; 16];
      }
      v62 = v54 as u64 & 3;
      if 2 <= v62 { // branch-flip
        v63 = (v54 as u64) >> 0x20;
        if v62 != 3 {
          v63 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v63);
        }
      }
      else if v62 != 0 { // branch-flip
        v63 = (v54[1][0xf] as u8) as u64;
      }
      else {
        v63 = (v54[1][0] as u8) as u64;
      }
      if v63 & 0xff != 0 {
        a4 = 0x1 as *mut i64;
        v65 = *v52;
        *v52 = v65 + 1;
        if v65 < 0 {
          (*(SoftwareBreakpoint(1,0x105cd5bc4) as *mut *const ()))();
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        a0 = v92;
        a7 = v91;
        if v55 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105cd5b90 */ panic!("kuna: unstructured goto to label_105cd5b90");
        }
        v95._8_8_ = 1;
        v95._0_8_ = 1;
        *v55 = v95._0_16_;
        *(v55[1] as *mut *mut [u8; 16]) = v54;
        v177 = ((v52 as u64) >> 0x28) as u8;
        v176 = ((v52 as u64) >> 0x20) as u8;
        v175 = SUB84(v52,0);
        v182 = ((v56 as u64) >> 0x10) as u32;
        v181 = ((v56 as u64) >> 8) as u8;
        v167 = 0;
        v166 = 0;
        v165 = 0;
        v33 = 0;
        v170 = ((v55 as u64) >> 0x38) as u8;
        v169 = ((v55 as u64) >> 0x30) as u8;
        v168 = ((v55 as u64) >> 8) as [u8; 5];
        v44 = v55 as u8;
        v178 = v70;
        v179 = v78;
        v180 = v102;
        v183 = v28;
        v184 = v104;
        __RNvMsL_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_17SyncToDiskOutcome12record_error(v91,&mut v33);
        a4 = core::ptr::null_mut__;
        /* kuna: unstructured goto to label_105cd4d20 */ panic!("kuna: unstructured goto to label_105cd4d20");
      }
      *((v91 as i64 + 0x59) as *mut u8) = 1;
// label_105cd4c94:
      if (2 <= v62 - 2 && (v62 != 0)) {
        v67 = &mut v54[-1][0xf];
        v170 = ((v67 as u64) >> 0x38) as u8;
        v169 = ((v67 as u64) >> 0x30) as u8;
        v168 = ((v67 as u64) >> 8) as [u8; 5];
        v44 = v67 as u8;
        v33 = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v44);
      }
      v51 = 0;
    }
  }
// label_105cd4d38:
  v65 = *v38;
  *v38 = v65 + -1;
  LORelease();
  if v65 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v38);
  }
  v108 = v51 | v108;
  /* kuna: unstructured goto to label_105cd4d7c */ panic!("kuna: unstructured goto to label_105cd4d7c");
// label_105cd3ba4:
  if (*((v72 + -0x108) as *mut i64) == 1 && (*((v72 + -0x100) as *mut i64) == v64)) {
    /* kuna: unstructured goto to label_105cd4054 */ panic!("kuna: unstructured goto to label_105cd4054");
  }
// label_105cd3968:
  if v59 != 0 {
    v62 = CONCAT17(v196 as u8,v195) ^ (v63 >> 0x3b | v62 * 0x2f9836e4e44152a0);
    v62 = CONCAT17(v198,CONCAT43(v197,v196._1_3_)) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
  }
  else {
    v62 = (v63 >> 0x3b | v62 * 0x2f9836e4e44152a0) ^ 0x14;
    v62 = CONCAT17(v196 as u8,v195) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
    v62 = CONCAT17(v198,CONCAT43(v197,v196._1_3_)) ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
    v62 = v199 as u64 ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0);
  }
  v65 = 0;
  v62 = (v202 as u64 ^ (v62 * 0x517cc1b727220a95 >> 0x3b | v62 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v70 = (v62 >> 0x39) as u8;
  loop {
    v62 &= v7;
    v99 = *((v1 as i64 + v62) as *mut u64);
    v78 = ((v99 as u64) >> 8) as u8;
    v101 = ((v99 as u64) >> 0x10) as u8;
    v102 = ((v99 as u64) >> 0x18) as u8;
    v103 = ((v99 as u64) >> 0x20) as u8;
    v104 = ((v99 as u64) >> 0x28) as u8;
    v105 = ((v99 as u64) >> 0x30) as u8;
    v106 = ((v99 as u64) >> 0x38) as u8;
    v63 = CONCAT17(-(v106 == v70),CONCAT16(-(v105 == v70),CONCAT15(-(v104 == v70),CONCAT14(-(v103 == v70),CONCAT13(-(v102 == v70),CONCAT12(-(v101 == v70),CONCAT11(-(v78 == v70),-(v99 as u8 == v70)))))))) & 0x8080808080808080;
    if v63 != 0 {
      if v59 != 0 {
        loop {
          v73 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
          v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
          v52 = &mut v1[(v62 + ((LZCOUNT(v73 >> 0x20 | v73 << 0x20) as u64) >> 3) & v7) * -0x18];
          if (((v202 == *(&mut v52[-0x14] as *mut u32) && (v85 == v52[-0x18])) && (*(&mut v52[-0x17] as *mut u8) != b'\0')) && (CONCAT17(v198,CONCAT43(v197,v196._1_3_)) == *((v52 as i64 + -0xaf) as *mut i64) && CONCAT17(v196 as u8,v195) == *((v52 as i64 + -0xb7) as *mut i64))) {
            /* kuna: unstructured goto to label_105cd3d54 */ panic!("kuna: unstructured goto to label_105cd3d54");
          }
          v63 = v63 - 1 & v63;
          if !(v63 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v73 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
          v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
          v52 = &mut v1[(v62 + ((LZCOUNT(v73 >> 0x20 | v73 << 0x20) as u64) >> 3) & v7) * -0x18];
          if ((v202 == *(&mut v52[-0x14] as *mut u32) && (v85 == v52[-0x18])) && ((*(&mut v52[-0x17] as *mut u8) & 1 == 0 && ((CONCAT17(v196 as u8,v195) == *((v52 as i64 + -0xb7) as *mut i64) && CONCAT17(v198,CONCAT43(v197,v196._1_3_)) == *((v52 as i64 + -0xaf) as *mut i64)) && v199 == *((v52 as i64 + -0xa7) as *mut u32))))) {
            /* kuna: unstructured goto to label_105cd3d54 */ panic!("kuna: unstructured goto to label_105cd3d54");
          }
          v63 = v63 - 1 & v63;
          if !(v63 != 0) {
            break;
          }
        }
      }
    }
    if NEON_umaxv(CONCAT17(-(v106 == 0xff),CONCAT16(-(v105 == 0xff),CONCAT15(-(v104 == 0xff),CONCAT14(-(v103 == 0xff),CONCAT13(-(v102 == 0xff),CONCAT12(-(v101 == 0xff),CONCAT11(-(v78 == 0xff),-(v99 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v65 += 8;
    v62 += v65;
  }
  /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
// label_105cd3d54:
  if (!(*(&mut v52[-1] as *mut u8) != b'\0' || v100 != 0) && (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_8worktree10FsTreeNodeINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(a2 as i64 + 0xc0,&mut v52[-0xb]) & 1 == 0)) {
    /* kuna: unstructured goto to label_105cd4054 */ panic!("kuna: unstructured goto to label_105cd4054");
  }
// label_105cd39ec:
  v65 = *v38;
  *v38 = v65 + -1;
  LORelease();
  if v65 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v38);
  }
// label_105cd4d7c:
  if a1 == v57 {
    /* kuna: unstructured goto to label_105cd51cc */ panic!("kuna: unstructured goto to label_105cd51cc");
  }
  /* kuna: unstructured goto to label_105cd3258 */ panic!("kuna: unstructured goto to label_105cd3258");
// label_105cd3fb0:
  if v100 == *((v82 + -0xe7) as *mut u8) {
    if v100 != 0 { // branch-flip
      if (v89 == *((v82 + -0xf0) as *mut i64) && (v85 == *((v82 + -0xf8) as *mut i64))) {
        v51 = *((v82 + -0x108) as *mut u32);
        if v65 != 1 { // branch-flip
          if v51 & 1 == 0 {
// label_105cd42d0:
            if v70 == *((v82 + -0xe8) as *mut u8) {
              /* kuna: unstructured goto to label_105cd42dc */ panic!("kuna: unstructured goto to label_105cd42dc");
            }
          }
        }
        else if (v51 & 1 != 0 && (v64 == *((v82 + -0x100) as *mut i64))) {
          /* kuna: unstructured goto to label_105cd42d0 */ panic!("kuna: unstructured goto to label_105cd42d0");
        }
      }
    }
    else {
      v51 = *((v82 + -0x108) as *mut u32);
      if v59 & 1 != 0 { // branch-flip
        if (v51 & 1 != 0 && (v64 == *((v82 + -0x100) as *mut i64))) {
// label_105cd42dc:
          if __RNvNtCs3D23YHuNlAj_7deltadb8worktree20is_desired_elsewhere(a2,v90,&mut v40) & 1 != 0 { // branch-flip
            if __RNvMsN_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_10ParkingLot4park(&mut v41,v92,v5,v61,a2,&mut v40,v91) & 1 != 0 {
              /* kuna: unstructured goto to label_105cd4054 */ panic!("kuna: unstructured goto to label_105cd4054");
            }
          }
          else {
            v170 = ((v136 as [u8; 7]) >> 0x30) as u8;
            v169 = ((v136 as [u8; 7]) >> 0x28) as u8;
            v168 = v136 as [u8; 5];
            v44 = v135;
            v167 = ((v40 as u64) >> 0x38) as u8;
            v166 = ((v40 as u64) >> 0x30) as u8;
            v165 = ((v40 as u64) >> 8) as [u8; 5];
            v33 = v40 as u8;
            v179 = ((v140 as [u8; 3]) >> 0x10) as u8;
            v178 = ((v140 as [u8; 3]) >> 8) as u8;
            v177 = v140 as u8;
            v176 = (v139 >> 0x18) as u8;
            v175 = CONCAT31(v139 as [u8; 3],(v138 >> 0x38) as u8);
            v174 = (v138 >> 0x30) as u8;
            v173 = (v138 >> 0x28) as u8;
            v172 = v138 as [u8; 5];
            v171 = v137;
            v184 = ((v141 as u64) >> 0x38) as u8;
            v183 = ((v141 as u64) >> 0x30) as u8;
            v182 = ((v141 as u64) >> 0x10) as u32;
            v181 = ((v141 as u64) >> 8) as u8;
            v180 = v141 as u8;
            __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v34,a2,&mut v33);
            v65 = CONCAT71(v210._0_7_,v36) + CONCAT44(v212,v211) * 0x28;
            v167 = SUB71(v210._0_7_,6);
            v166 = SUB71(v210._0_7_,5);
            v165 = SUB75(v210._0_7_,0);
            v33 = v36;
            v44 = v36;
            v174 = v209;
            v173 = ((v208 as [u8; 6]) >> 0x28) as u8;
            v172 = v208 as [u8; 5];
            v171 = v34;
            v179 = ((v65 as u64) >> 0x38) as u8;
            v178 = ((v65 as u64) >> 0x30) as u8;
            v177 = ((v65 as u64) >> 0x28) as u8;
            v176 = ((v65 as u64) >> 0x20) as u8;
            v175 = v65 as u32;
            v183 = ((a2 as u64) >> 0x30) as u8;
            v182 = ((a2 as u64) >> 0x10) as u32;
            v181 = ((a2 as u64) >> 8) as u8;
            v187 = ((v90 as u64) >> 0x30) as u16;
            v186 = ((v90 as u64) >> 8) as [u8; 5];
            v185 = SUB81(v90,0);
            v168 = v165;
            v169 = v166;
            v170 = v167;
            v180 = v79;
            v184 = v29;
            __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB4_9into_iter8IntoIterNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdENCNvNtB2v_8worktree10clear_spots1_0EB2r_EB2v_(&mut v39,&mut v33);
            v65 = CONCAT71(v144,v45);
            v62 = CONCAT17(v147,CONCAT61(v146,v145));
            v167 = ((&mut v34 as u64) >> 0x38) as u8;
            v166 = ((&mut v34 as u64) >> 0x30) as u8;
            v165 = ((&mut v34 as u64) >> 8) as [u8; 5];
            v33 = &mut v34 as u8;
            if 2 <= v62 { // branch-flip
              if 0x15 <= v62 { // branch-flip
                v34 = v79;
                v208 = v31;
                v209 = v29;
                __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReversejENCNvNtB13_8worktree10clear_spots2_0E0INtNtB1W_3vec3VecBZ_EEB13_(v65,v62,&mut v33);
              }
              else {
                v34 = v79;
                v208 = v31;
                v209 = v29;
                __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReversejENCNvNtB1q_8worktree10clear_spots2_0E0EB1q_(v65,v62,1,&mut v33);
              }
              v64 = CONCAT17(v143,CONCAT61(v142,v39));
// label_105cd4398:
              v85 = v62 * 0x28;
              v53 = (v65 + 9) as *mut u64;
              loop {
                if *((v53 as i64 + -1) as *mut u8) == 2 {
                  break;
                }
                v99 = *((v53 as i64 + -9) as *mut u64);
                v167 = ((v99 as u64) >> 0x38) as u8;
                v166 = ((v99 as u64) >> 0x30) as u8;
                v165 = ((v99 as u64) >> 8) as [u8; 5];
                v33 = v99 as u8;
                v99 = *v53;
                v98 = v53[1];
                v171 = ((v99 as u64) >> 0x38) as u8;
                v170 = ((v99 as u64) >> 0x30) as u8;
                v169 = ((v99 as u64) >> 0x28) as u8;
                v168 = v99 as [u8; 5];
                v174 = ((v98 as u64) >> 0x30) as u8;
                v173 = ((v98 as u64) >> 0x28) as u8;
                v172 = v98 as [u8; 5];
                v19._0_16_ = *((v53 as i64 + 0xf) as *mut [u8; 16]);
                v184 = SUB161(v19._0_16_,0xf);
                v183 = SUB161(v19._0_16_,0xe);
                v182 = SUB164(v19._0_16_,10);
                v181 = SUB161(v19._0_16_,9);
                v180 = SUB161(v19._0_16_,8);
                v179 = SUB161(v19._0_16_,7);
                v178 = SUB161(v19._0_16_,6);
                v177 = SUB161(v19._0_16_,5);
                v176 = SUB161(v19._0_16_,4);
                v175 = SUB164(v19._0_16_,0);
                v44 = *((v53 as i64 + -1) as *mut u8);
                if __RNvMsN_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_10ParkingLot4park(&mut v41,v92,v5,v61,a2,&mut v33,v91) & 1 == 0 {
                  if v64 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v64 * 0x28,8);
                  }
                  /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
                }
                v53 = &mut v53[5];
                v85 -= 0x28;
                if !(v85 != 0) {
                  break;
                }
              }
            }
            else {
              v64 = CONCAT17(v143,CONCAT61(v142,v39));
              v34 = v79;
              v208 = v31;
              v209 = v29;
              if v62 != 0 {
                /* kuna: unstructured goto to label_105cd4398 */ panic!("kuna: unstructured goto to label_105cd4398");
              }
            }
            if v64 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v64 * 0x28,8);
            }
            if v100 != 0 { // branch-flip
              v65 = (*v2)(v92,&mut v52[2],v56);
              if v65 == 0 {
// label_105cd50f4:
                __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree28record_possibly_empty_parent(a2,&mut v52[2],v56);
                v170 = ((v136 as [u8; 7]) >> 0x30) as u8;
                v169 = ((v136 as [u8; 7]) >> 0x28) as u8;
                v168 = v136 as [u8; 5];
                v44 = v135;
                v167 = ((v40 as u64) >> 0x38) as u8;
                v166 = ((v40 as u64) >> 0x30) as u8;
                v165 = ((v40 as u64) >> 8) as [u8; 5];
                v33 = v40 as u8;
                v179 = ((v140 as [u8; 3]) >> 0x10) as u8;
                v178 = ((v140 as [u8; 3]) >> 8) as u8;
                v177 = v140 as u8;
                v176 = (v139 >> 0x18) as u8;
                v175 = CONCAT31(v139 as [u8; 3],(v138 >> 0x38) as u8);
                v174 = (v138 >> 0x30) as u8;
                v173 = (v138 >> 0x28) as u8;
                v172 = v138 as [u8; 5];
                v171 = v137;
                v184 = ((v141 as u64) >> 0x38) as u8;
                v183 = ((v141 as u64) >> 0x30) as u8;
                v182 = ((v141 as u64) >> 0x10) as u32;
                v181 = ((v141 as u64) >> 8) as u8;
                v180 = v141 as u8;
                __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree6remove(a2,&mut v33);
                /* kuna: unstructured goto to label_105cd4054 */ panic!("kuna: unstructured goto to label_105cd4054");
              }
// label_105cd4774:
              if __RNvMs1_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5Error4kind(v65) & 0xff != 0 {
                v19._0_16_ = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(&mut v52[2],v56);
                v53 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit() as *mut u64;
                *v53 = 1;
                v53[1] = 1;
                v53[2] = v65;
                v179 = SUB161(v19._0_16_,7);
                v178 = SUB161(v19._0_16_,6);
                v177 = SUB161(v19._0_16_,5);
                v176 = SUB161(v19._0_16_,4);
                v175 = SUB164(v19._0_16_,0);
                v184 = SUB161(v19._0_16_,0xf);
                v183 = SUB161(v19._0_16_,0xe);
                v182 = SUB164(v19._0_16_,10);
                v181 = SUB161(v19._0_16_,9);
                v180 = SUB161(v19._0_16_,8);
                /* kuna: unstructured goto to label_105cd39d4 */ panic!("kuna: unstructured goto to label_105cd39d4");
              }
              v167 = ((v65 as u64) >> 0x38) as u8;
              v166 = ((v65 as u64) >> 0x30) as u8;
              v165 = ((v65 as u64) >> 8) as [u8; 5];
              v33 = v65 as u8;
              *((v91 as i64 + 0x59) as *mut u8) = 1;
            }
            else {
              v65 = (*v8)(v92,&mut v52[2],v56);
              if v65 == 0 {
                /* kuna: unstructured goto to label_105cd50f4 */ panic!("kuna: unstructured goto to label_105cd50f4");
              }
              if __RNvMs1_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5Error4kind(v65) & 0xff != 0x10 {
                /* kuna: unstructured goto to label_105cd4774 */ panic!("kuna: unstructured goto to label_105cd4774");
              }
              v167 = ((v65 as u64) >> 0x38) as u8;
              v166 = ((v65 as u64) >> 0x30) as u8;
              v165 = ((v65 as u64) >> 8) as [u8; 5];
              v33 = v65 as u8;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs3D23YHuNlAj_7deltadb(&mut v33);
          }
        }
      }
      else if v51 & 1 == 0 {
        /* kuna: unstructured goto to label_105cd42dc */ panic!("kuna: unstructured goto to label_105cd42dc");
      }
    }
  }
  /* kuna: unstructured goto to label_105cd39ec */ panic!("kuna: unstructured goto to label_105cd39ec");
// label_105cd53ac:
  __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree7path_of(&mut v34,a2,&mut v48);
  if CONCAT17(v209,CONCAT61(v208,v34)) == -1 {
    /* kuna: unstructured goto to label_105cd5928 */ panic!("kuna: unstructured goto to label_105cd5928");
  }
  v170 = SUB71(v210._0_7_,6);
  v169 = SUB71(v210._0_7_,5);
  v168 = SUB75(v210._0_7_,0);
  v44 = v36;
  v167 = v209;
  v166 = ((v208 as [u8; 6]) >> 0x28) as u8;
  v165 = v208 as [u8; 5];
  v33 = v34;
  v174 = ((v212 as u32) >> 0x18) as u8;
  v173 = ((v212 as u32) >> 0x10) as u8;
  v172 = (CONCAT44(v212,v211) >> 8) as [u8; 5];
  v171 = v211 as u8;
  v19._0_16_ = __RNvXs8_NtCsbDOmPPY3Dh7_4path8rel_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7RelPathEINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_10RelPathBufE4from(&mut v33);
  v205 = SUB168(v19._0_16_,8);
  v42 = SUB168(v19._0_16_,0);
  v86 = &mut v42[2];
  if __RNvNtCs3D23YHuNlAj_7deltadb8worktree17live_disk_matches(v92,v87,v86,v205,v89 + -0x108) & 1 != 0 { // branch-flip
    if *((v89 + -0xe7) as *mut u8) != b'\0' { // branch-flip
      v63 = (*v2)(v92,&mut v42[2],v205);
      if v63 != 0 {
        /* kuna: unstructured goto to label_105cd5770 */ panic!("kuna: unstructured goto to label_105cd5770");
      }
// label_105cd5534:
      v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(&mut v42[2],v205);
      if (SUB168(v19._0_16_,0) != 0 && (SUB168(v19._0_16_,8) != 0)) {
        v19._0_16_ = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc();
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(a2 as i64 + 0x120,SUB168(v19._0_16_,0),SUB168(v19._0_16_,8));
      }
      v210._0_7_ = v126 as [u8; 7];
      v36 = v125;
      v167 = ((v48 as u64) >> 0x38) as u8;
      v208 = ((v48 as u64) >> 8) as [u8; 6];
      v33 = v48 as u8;
      v216 = ((v131 as [u8; 3]) >> 0x10) as u8;
      v215 = v131 as u16;
      v214 = v130;
      v213 = v129;
      v212 = ((v128 as [u8; 7]) >> 0x18) as u32;
      v211 = CONCAT71(v128,v127) as u32;
      v220 = v133;
      v219 = (v132 >> 0x10) as u16;
      v218 = (v132 >> 8) as u8;
      v217 = v132 as u8;
      v170 = (v126 >> 0x30) as u8;
      v169 = (v126 >> 0x28) as u8;
      v168 = v126 as [u8; 5];
      v166 = ((v48 as u64) >> 0x30) as u8;
      v165 = ((v48 as u64) >> 8) as [u8; 5];
      v178 = ((v131 as [u8; 3]) >> 8) as u8;
      v177 = v131 as u8;
      v176 = (v130 >> 0x18) as u8;
      v175 = CONCAT31(v130 as [u8; 3],v129);
      v174 = ((v128 as [u8; 7]) >> 0x30) as u8;
      v173 = ((v128 as [u8; 7]) >> 0x28) as u8;
      v172 = v128 as [u8; 5];
      v171 = v127;
      v184 = ((v133 as u32) >> 0x18) as u8;
      v183 = ((v133 as u32) >> 0x10) as u8;
      v182 = (CONCAT44(v133,v132) >> 0x10) as u32;
      v44 = v36;
      v179 = v216;
      v180 = v217;
      v181 = v218;
      v34 = v33;
      v209 = v167;
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v49,a2,&mut v33);
      v85 = CONCAT71(v195,v50);
      v64 = CONCAT17(v194,CONCAT61(v193,v49));
      if CONCAT44(v197,v196) != 0 {
        v89 = CONCAT44(v197,v196) * 0x28;
        v53 = (v85 + 9) as *mut u64;
        loop {
          if *((v53 as i64 + -1) as *mut u8) == 2 {
            break;
          }
          v99 = *((v53 as i64 + -9) as *mut u64);
          v167 = ((v99 as u64) >> 0x38) as u8;
          v166 = ((v99 as u64) >> 0x30) as u8;
          v165 = ((v99 as u64) >> 8) as [u8; 5];
          v33 = v99 as u8;
          v99 = *v53;
          v98 = v53[1];
          v171 = ((v99 as u64) >> 0x38) as u8;
          v170 = ((v99 as u64) >> 0x30) as u8;
          v169 = ((v99 as u64) >> 0x28) as u8;
          v168 = v99 as [u8; 5];
          v174 = ((v98 as u64) >> 0x30) as u8;
          v173 = ((v98 as u64) >> 0x28) as u8;
          v172 = v98 as [u8; 5];
          v19._0_16_ = *((v53 as i64 + 0xf) as *mut [u8; 16]);
          v184 = SUB161(v19._0_16_,0xf);
          v183 = SUB161(v19._0_16_,0xe);
          v182 = SUB164(v19._0_16_,10);
          v181 = SUB161(v19._0_16_,9);
          v180 = SUB161(v19._0_16_,8);
          v179 = SUB161(v19._0_16_,7);
          v178 = SUB161(v19._0_16_,6);
          v177 = SUB161(v19._0_16_,5);
          v176 = SUB161(v19._0_16_,4);
          v175 = SUB164(v19._0_16_,0);
          v44 = *((v53 as i64 + -1) as *mut u8);
          __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v33);
          v53 = &mut v53[5];
          v89 -= 0x28;
          if !(v89 != 0) {
            break;
          }
        }
      }
      if v64 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v64 * 0x28,8);
      }
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v34);
    }
    else {
      v63 = (*v8)(v92,&mut v42[2],v205);
      if v63 == 0 {
        /* kuna: unstructured goto to label_105cd5534 */ panic!("kuna: unstructured goto to label_105cd5534");
      }
      v73 = v63 & 3;
      if 2 <= v73 { // branch-flip
        v51 = (v63 >> 0x20) as u32;
        if v73 != 3 {
          v51 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v63 >> 0x20);
        }
        if v51 & 0xff == 0x10 {
// label_105cd5640:
          v210._0_7_ = v126 as [u8; 7];
          v36 = v125;
          v167 = ((v48 as u64) >> 0x38) as u8;
          v208 = ((v48 as u64) >> 8) as [u8; 6];
          v33 = v48 as u8;
          v216 = ((v131 as [u8; 3]) >> 0x10) as u8;
          v215 = v131 as u16;
          v214 = v130;
          v213 = v129;
          v212 = ((v128 as [u8; 7]) >> 0x18) as u32;
          v211 = CONCAT71(v128,v127) as u32;
          v220 = v133;
          v219 = (v132 >> 0x10) as u16;
          v218 = (v132 >> 8) as u8;
          v217 = v132 as u8;
          v170 = (v126 >> 0x30) as u8;
          v169 = (v126 >> 0x28) as u8;
          v168 = v126 as [u8; 5];
          v166 = ((v48 as u64) >> 0x30) as u8;
          v165 = ((v48 as u64) >> 8) as [u8; 5];
          v178 = ((v131 as [u8; 3]) >> 8) as u8;
          v177 = v131 as u8;
          v176 = (v130 >> 0x18) as u8;
          v175 = CONCAT31(v130 as [u8; 3],v129);
          v174 = ((v128 as [u8; 7]) >> 0x30) as u8;
          v173 = ((v128 as [u8; 7]) >> 0x28) as u8;
          v172 = v128 as [u8; 5];
          v171 = v127;
          v184 = ((v133 as u32) >> 0x18) as u8;
          v183 = ((v133 as u32) >> 0x10) as u8;
          v182 = (CONCAT44(v133,v132) >> 0x10) as u32;
          v44 = v36;
          v179 = v216;
          v180 = v217;
          v181 = v218;
          v34 = v33;
          v209 = v167;
          __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v49,a2,&mut v33);
          v85 = CONCAT71(v195,v50);
          v64 = CONCAT17(v194,CONCAT61(v193,v49));
          if CONCAT44(v197,v196) != 0 {
            v89 = CONCAT44(v197,v196) * 0x28;
            v53 = (v85 + 9) as *mut u64;
            loop {
              if *((v53 as i64 + -1) as *mut u8) == 2 {
                break;
              }
              v99 = *((v53 as i64 + -9) as *mut u64);
              v167 = ((v99 as u64) >> 0x38) as u8;
              v166 = ((v99 as u64) >> 0x30) as u8;
              v165 = ((v99 as u64) >> 8) as [u8; 5];
              v33 = v99 as u8;
              v99 = *v53;
              v98 = v53[1];
              v171 = ((v99 as u64) >> 0x38) as u8;
              v170 = ((v99 as u64) >> 0x30) as u8;
              v169 = ((v99 as u64) >> 0x28) as u8;
              v168 = v99 as [u8; 5];
              v174 = ((v98 as u64) >> 0x30) as u8;
              v173 = ((v98 as u64) >> 0x28) as u8;
              v172 = v98 as [u8; 5];
              v19._0_16_ = *((v53 as i64 + 0xf) as *mut [u8; 16]);
              v184 = SUB161(v19._0_16_,0xf);
              v183 = SUB161(v19._0_16_,0xe);
              v182 = SUB164(v19._0_16_,10);
              v181 = SUB161(v19._0_16_,9);
              v180 = SUB161(v19._0_16_,8);
              v179 = SUB161(v19._0_16_,7);
              v178 = SUB161(v19._0_16_,6);
              v177 = SUB161(v19._0_16_,5);
              v176 = SUB161(v19._0_16_,4);
              v175 = SUB164(v19._0_16_,0);
              v44 = *((v53 as i64 + -1) as *mut u8);
              __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v33);
              v53 = &mut v53[5];
              v89 -= 0x28;
              if !(v89 != 0) {
                break;
              }
            }
          }
          if v64 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v64 * 0x28,8);
          }
          __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v34);
          v57 = v205;
          v86 = v42;
          v64 = v91[2];
          if v64 == *v91 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(v91);
          }
          v53 = (v91[1] + v64 * 0x10) as *mut u64;
          *v53 = v86 as u64;
          v53[1] = v57 as u64;
          v91[2] = v64 + 1;
          if (2 <= (v63 & 3) - 2 && (v63 & 3 != 0)) {
            v64 = v63 - 1;
            v170 = ((v64 as u64) >> 0x38) as u8;
            v169 = ((v64 as u64) >> 0x30) as u8;
            v168 = ((v64 as u64) >> 8) as [u8; 5];
            v44 = v64 as u8;
            v33 = 3;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v44);
          }
          v108 = 1;
          /* kuna: unstructured goto to label_105cd5928 */ panic!("kuna: unstructured goto to label_105cd5928");
        }
      }
      else {
        if v73 != 0 { // branch-flip
          v60 = *((v63 + 0x1f) as *mut u8);
        }
        else {
          v60 = *((v63 + 0x10) as *mut u8);
        }
        if v60 == 0x10 {
          /* kuna: unstructured goto to label_105cd5640 */ panic!("kuna: unstructured goto to label_105cd5640");
        }
      }
// label_105cd5770:
      v73 = v63 & 3;
      if 2 <= v73 { // branch-flip
        a7 = (v63 >> 0x20) as *mut i64;
        if v73 != 3 {
          a7 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(a7) as *mut i64;
        }
        if a7 as u64 & 0xff != 0 {
// label_105cd57b8:
          a1 = v205;
          a4 = v42;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
          a0 = v92;
          a3 = &mut v52[v62 * 5];
          if v57 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105cd5b90 */ panic!("kuna: unstructured goto to label_105cd5b90");
          }
          *v57 = v93._0_16_;
          *(v57[1] as *mut u64) = v63;
          v179 = ((a4 as u64) >> 0x38) as u8;
          v178 = ((a4 as u64) >> 0x30) as u8;
          v177 = ((a4 as u64) >> 0x28) as u8;
          v176 = ((a4 as u64) >> 0x20) as u8;
          v175 = SUB84(a4,0);
          v184 = ((a1 as u64) >> 0x38) as u8;
          v183 = ((a1 as u64) >> 0x30) as u8;
          v182 = ((a1 as u64) >> 0x10) as u32;
          v181 = ((a1 as u64) >> 8) as u8;
          v180 = a1 as u8;
          v167 = 0;
          v166 = 0;
          v165 = 0;
          v33 = 0;
          v170 = ((v57 as u64) >> 0x38) as u8;
          v169 = ((v57 as u64) >> 0x30) as u8;
          v168 = ((v57 as u64) >> 8) as [u8; 5];
          v44 = v57 as u8;
          __RNvMsL_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_17SyncToDiskOutcome12record_error(v91,&mut v33);
          /* kuna: unstructured goto to label_105cd5928 */ panic!("kuna: unstructured goto to label_105cd5928");
        }
      }
      else {
        if v73 != 0 { // branch-flip
          v59 = *((v63 + 0x1f) as *mut u8);
        }
        else {
          v59 = *((v63 + 0x10) as *mut u8);
        }
        a7 = (v59 as u64) as *mut i64;
        if v59 != 0 {
          /* kuna: unstructured goto to label_105cd57b8 */ panic!("kuna: unstructured goto to label_105cd57b8");
        }
      }
      v210._0_7_ = v126 as [u8; 7];
      v36 = v125;
      v167 = ((v48 as u64) >> 0x38) as u8;
      v208 = ((v48 as u64) >> 8) as [u8; 6];
      v33 = v48 as u8;
      v216 = ((v131 as [u8; 3]) >> 0x10) as u8;
      v215 = v131 as u16;
      v214 = v130;
      v213 = v129;
      v212 = ((v128 as [u8; 7]) >> 0x18) as u32;
      v211 = CONCAT71(v128,v127) as u32;
      v220 = v133;
      v219 = (v132 >> 0x10) as u16;
      v218 = (v132 >> 8) as u8;
      v217 = v132 as u8;
      v170 = (v126 >> 0x30) as u8;
      v169 = (v126 >> 0x28) as u8;
      v168 = v126 as [u8; 5];
      v166 = ((v48 as u64) >> 0x30) as u8;
      v165 = ((v48 as u64) >> 8) as [u8; 5];
      v178 = ((v131 as [u8; 3]) >> 8) as u8;
      v177 = v131 as u8;
      v176 = (v130 >> 0x18) as u8;
      v175 = CONCAT31(v130 as [u8; 3],v129);
      v174 = ((v128 as [u8; 7]) >> 0x30) as u8;
      v173 = ((v128 as [u8; 7]) >> 0x28) as u8;
      v172 = v128 as [u8; 5];
      v171 = v127;
      v184 = ((v133 as u32) >> 0x18) as u8;
      v183 = ((v133 as u32) >> 0x10) as u8;
      v182 = (CONCAT44(v133,v132) >> 0x10) as u32;
      v44 = v36;
      v179 = v216;
      v180 = v217;
      v181 = v218;
      v34 = v33;
      v209 = v167;
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v49,a2,&mut v33);
      v85 = CONCAT71(v195,v50);
      v64 = CONCAT17(v194,CONCAT61(v193,v49));
      if CONCAT44(v197,v196) != 0 {
        v89 = CONCAT44(v197,v196) * 0x28;
        v53 = (v85 + 9) as *mut u64;
        loop {
          if *((v53 as i64 + -1) as *mut u8) == 2 {
            break;
          }
          v99 = *((v53 as i64 + -9) as *mut u64);
          v167 = ((v99 as u64) >> 0x38) as u8;
          v166 = ((v99 as u64) >> 0x30) as u8;
          v165 = ((v99 as u64) >> 8) as [u8; 5];
          v33 = v99 as u8;
          v99 = *v53;
          v98 = v53[1];
          v171 = ((v99 as u64) >> 0x38) as u8;
          v170 = ((v99 as u64) >> 0x30) as u8;
          v169 = ((v99 as u64) >> 0x28) as u8;
          v168 = v99 as [u8; 5];
          v174 = ((v98 as u64) >> 0x30) as u8;
          v173 = ((v98 as u64) >> 0x28) as u8;
          v172 = v98 as [u8; 5];
          v19._0_16_ = *((v53 as i64 + 0xf) as *mut [u8; 16]);
          v184 = SUB161(v19._0_16_,0xf);
          v183 = SUB161(v19._0_16_,0xe);
          v182 = SUB164(v19._0_16_,10);
          v181 = SUB161(v19._0_16_,9);
          v180 = SUB161(v19._0_16_,8);
          v179 = SUB161(v19._0_16_,7);
          v178 = SUB161(v19._0_16_,6);
          v177 = SUB161(v19._0_16_,5);
          v176 = SUB161(v19._0_16_,4);
          v175 = SUB164(v19._0_16_,0);
          v44 = *((v53 as i64 + -1) as *mut u8);
          __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v33);
          v53 = &mut v53[5];
          v89 -= 0x28;
          if !(v89 != 0) {
            break;
          }
        }
      }
      if v64 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v64 * 0x28,8);
      }
      __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v34);
      if (2 <= v73 - 2 && (v73 != 0)) {
        v64 = v63 - 1;
        v170 = ((v64 as u64) >> 0x38) as u8;
        v169 = ((v64 as u64) >> 0x30) as u8;
        v168 = ((v64 as u64) >> 8) as [u8; 5];
        v44 = v64 as u8;
        v33 = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v44);
      }
    }
    v64 = *v42;
    *v42 = v64 + -1;
    LORelease();
    if v64 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v42);
    }
  }
  else {
    v210._0_7_ = v126 as [u8; 7];
    v36 = v125;
    v167 = ((v48 as u64) >> 0x38) as u8;
    v208 = ((v48 as u64) >> 8) as [u8; 6];
    v33 = v48 as u8;
    v216 = ((v131 as [u8; 3]) >> 0x10) as u8;
    v215 = v131 as u16;
    v214 = v130;
    v213 = v129;
    v212 = ((v128 as [u8; 7]) >> 0x18) as u32;
    v211 = CONCAT71(v128,v127) as u32;
    v220 = v133;
    v219 = (v132 >> 0x10) as u16;
    v218 = (v132 >> 8) as u8;
    v217 = v132 as u8;
    v170 = (v126 >> 0x30) as u8;
    v169 = (v126 >> 0x28) as u8;
    v168 = v126 as [u8; 5];
    v166 = ((v48 as u64) >> 0x30) as u8;
    v165 = ((v48 as u64) >> 8) as [u8; 5];
    v178 = ((v131 as [u8; 3]) >> 8) as u8;
    v177 = v131 as u8;
    v176 = (v130 >> 0x18) as u8;
    v175 = CONCAT31(v130 as [u8; 3],v129);
    v174 = ((v128 as [u8; 7]) >> 0x30) as u8;
    v173 = ((v128 as [u8; 7]) >> 0x28) as u8;
    v172 = v128 as [u8; 5];
    v171 = v127;
    v184 = ((v133 as u32) >> 0x18) as u8;
    v183 = ((v133 as u32) >> 0x10) as u8;
    v182 = (CONCAT44(v133,v132) >> 0x10) as u32;
    v44 = v36;
    v179 = v216;
    v180 = v217;
    v181 = v218;
    v34 = v33;
    v209 = v167;
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree14descendants_of(&mut v49,a2,&mut v33);
    v85 = CONCAT71(v195,v50);
    v64 = CONCAT17(v194,CONCAT61(v193,v49));
    if CONCAT44(v197,v196) != 0 {
      v89 = CONCAT44(v197,v196) * 0x28;
      v53 = (v85 + 9) as *mut u64;
      loop {
        if *((v53 as i64 + -1) as *mut u8) == 2 {
          break;
        }
        v99 = *((v53 as i64 + -9) as *mut u64);
        v167 = ((v99 as u64) >> 0x38) as u8;
        v166 = ((v99 as u64) >> 0x30) as u8;
        v165 = ((v99 as u64) >> 8) as [u8; 5];
        v33 = v99 as u8;
        v99 = *v53;
        v98 = v53[1];
        v171 = ((v99 as u64) >> 0x38) as u8;
        v170 = ((v99 as u64) >> 0x30) as u8;
        v169 = ((v99 as u64) >> 0x28) as u8;
        v168 = v99 as [u8; 5];
        v174 = ((v98 as u64) >> 0x30) as u8;
        v173 = ((v98 as u64) >> 0x28) as u8;
        v172 = v98 as [u8; 5];
        v19._0_16_ = *((v53 as i64 + 0xf) as *mut [u8; 16]);
        v184 = SUB161(v19._0_16_,0xf);
        v183 = SUB161(v19._0_16_,0xe);
        v182 = SUB164(v19._0_16_,10);
        v181 = SUB161(v19._0_16_,9);
        v180 = SUB161(v19._0_16_,8);
        v179 = SUB161(v19._0_16_,7);
        v178 = SUB161(v19._0_16_,6);
        v177 = SUB161(v19._0_16_,5);
        v176 = SUB161(v19._0_16_,4);
        v175 = SUB164(v19._0_16_,0);
        v44 = *((v53 as i64 + -1) as *mut u8);
        __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v33);
        v53 = &mut v53[5];
        v89 -= 0x28;
        if !(v89 != 0) {
          break;
        }
      }
    }
    if v64 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v64 * 0x28,8);
    }
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_6FsTree11remove_node(a2,&mut v34);
    v64 = *v42;
    *v42 = v64 + -1;
    LORelease();
    if v64 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v42);
    }
  }
  v108 = 1;
// label_105cd5928:
  v58 = &mut v58[5];
  if v58 == &mut v52[v62 * 5] {
    /* kuna: unstructured goto to label_105cd5a08 */ panic!("kuna: unstructured goto to label_105cd5a08");
  }
  /* kuna: unstructured goto to label_105cd5934 */ panic!("kuna: unstructured goto to label_105cd5934");
// label_105cd5b90:
  v93._0_16_ = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  v71 = SUB168(v93._0_16_,8);
  v57 = SUB168(v93._0_16_,0);
// label_105cd5b9c:
  v83 = a4;
  v87 = a1;
  v92 = a0;
  v90 = a3;
  v91 = a7;
  if 0x15 <= v71 { // branch-flip
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCNvNtB13_8worktree19reconcile_structure0E0INtNtB1W_3vec3VecBZ_EEB13_(v57,v71,&mut v33);
  }
  else {
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyjNCNvNtB1q_8worktree19reconcile_structure0E0EB1q_(v57,v71,1,&mut v33);
  }
  /* kuna: unstructured goto to label_105cd3190 */ panic!("kuna: unstructured goto to label_105cd3190");
}