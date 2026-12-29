// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10611f094; symbol: __RNvNtCs3D23YHuNlAj_7deltadb6client21install_response_core

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb6client21install_response_core(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut i64) // return-dupe
{
  let mut v1: *mut [u8; 15]; // tmp
  let mut v2: *mut [u8; 9]; // tmp
  let mut v3: *mut u64; // x23 | x25
  let mut v4: *mut u64; // x11 | x19 | x20 | x9
  let mut v5: *mut i64; // stack - 0x140 | stack - 0x570 | x11 | x19 | x21 | x9
  let mut v6: i64; // stack - 0x508 | x11 | x8
  let mut v7: i64; // stack - 0x558 | x10 | x8 | x9
  let mut v8: i64; // stack - 0x5a0 | x10 | x11
  let mut v9: u64; // stack - 0x568 | x25 | x9
  let mut v10: *mut i64; // stack - 0xa8 | stack - 0xc8 | stack - 0xd0 | stack - 0xd8 | x1
  let mut v11: *mut i64; // stack - 0xa0 | stack - 0xc8 | stack - 0xd0 | x0
  let mut v12: u8; // stack - 0x1b8 | stack - 0x201 | stack - 0x208 | stack - 0xf8 | w21 | w25
  let mut v13: u8; // stack - 0x168 | stack - 0x1f8 | stack - 0x201 | stack - 0x208 | stack - 0xe8 | w15 | w16 | w17
  let mut v14: i32; // stack - 0x180 | stack - 0x1f7 | w2 | w3 | w9
  let mut v15: [u8; 5]; // tmp
  let mut v16: [u8; 16]; // q0
  let mut v17: [u8; 16]; // d1 | q1 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x498 | stack - 0x4a0 | x8
  let mut v18: [u8; 16]; // q1 | stack - 0x498 | stack - 0x4a0
  let mut v19: [u8; 16]; // d0 | q0 | stack - 0x3c0 | stack - 0x488 | stack - 0x490 | x8 | x9
  let mut v20: [u8; 16]; // q0 | stack - 0x488 | stack - 0x490
  let mut v21: [u8; 16]; // q0 | stack - 0x280 | stack - 0x288
  let mut v22: [u8; 16]; // q0 | stack - 0x230 | stack - 0x241
  let mut v23: [u8; 16]; // q0 | stack - 0x180 | stack - 0x241 | stack - 0x248
  let mut v24: [u8; 16]; // q1 | stack - 0x170 | stack - 0x238 | stack - 0x239 | stack - 0x240
  let mut v25: [u8; 16]; // q0 | stack - 0x217 | stack - 0x218 | stack - 0x220
  let mut v26: [u8; 16]; // d0 | q0 | q1 | stack - 0x201 | stack - 0x203 | stack - 0x207 | stack - 0x208 | stack - 0x20c | stack - 0x210 | stack - 0x320 | stack - 0x440
  let mut v27: [u8; 16]; // q0 | stack - 0x100 | stack - 0x201 | stack - 0x203 | stack - 0x207 | stack - 0x208
  let mut v28: [u8; 16]; // q0 | stack - 0x100 | stack - 0x201 | stack - 0x203 | stack - 0x207 | stack - 0x208
  let mut v29: [u8; 16]; // q1 | stack - 0x1f3 | stack - 0x1f7 | stack - 0x1f8 | stack - 0xf0
  let mut v30: [u8; 16]; // q0 | stack - 0x1f3 | stack - 0x1f7 | stack - 0x1f8 | stack - 0x1f9 | stack - 0x1fb | stack - 0x1ff | stack - 0x200
  let mut v31: [u8; 16]; // q1 | stack - 0x1f3 | stack - 0x1f7 | stack - 0x1f8 | stack - 0xf0
  let mut v32: [u8; 16]; // q0 | stack - 0x1f3 | stack - 0x1f7 | stack - 0x1f8 | stack - 0x1f9 | stack - 0x1fb | stack - 0x1ff | stack - 0x200
  let mut v33: [u8; 16]; // q1 | stack - 0x1b7 | stack - 0x1f3 | stack - 0x1f7
  let mut v34: [u8; 16]; // q0 | stack - 0x100 | stack - 0x1c1 | stack - 0x1c7 | stack - 0x1c8
  let mut v35: [u8; 16]; // q0 | stack - 0x1b7 | stack - 0x1b8 | stack - 0x1b9 | stack - 0x1bf | stack - 0x1c0
  let mut v36: [u8; 16]; // q1 | q2 | stack - 0x168 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x17c | stack - 0x180 | stack - 0x4e0 | stack - 0x530 | stack - 0xb8 | x10 | x8
  let mut v37: [u8; 16]; // q0 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x17c | stack - 0x180 | stack - 0x2c0 | stack - 0x4e0 | x0 | x17 | x19 | x20 | x23 | x8
  let mut v38: [u8; 16]; // q3 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x17c | stack - 0x180
  let mut v39: [u8; 16]; // q0 | stack - 0x100 | stack - 0x173 | stack - 0x177 | stack - 0x178
  let mut v40: [u8; 16]; // q1 | stack - 0x163 | stack - 0x167 | stack - 0x16b | stack - 0x16f | stack - 0x170 | stack - 0x2b0 | stack - 0x4e8 | stack - 0x4f0 | x21 | x25 | x8
  let mut v41: [u8; 16]; // q2 | stack - 0x163 | stack - 0x167 | stack - 0x16b | stack - 0x16f | stack - 0x170
  let mut v42: [u8; 16]; // q0 | stack - 0x163 | stack - 0x167 | stack - 0x16b | stack - 0x16f | stack - 0x170 | w2 | w4
  let mut v43: [u8; 16]; // q0 | stack - 0x178 | stack - 0xf7 | stack - 0xf8
  let mut v44: [u8; 16]; // d1 | q0 | q1 | q3 | stack - 0x308 | stack - 0x310 | stack - 0x428 | stack - 0x430 | stack - 0xd8 | stack - 0xef | stack - 0xf0 | stack - 0xf7 | stack - 0xf8
  let mut v45: [u8; 16]; // q0 | stack - 0x1f8 | stack - 0x200 | stack - 0xe7 | stack - 0xe8 | stack - 0xef | stack - 0xf0
  let mut v46: [u8; 16]; // q1 | stack - 0x170 | stack - 0xe7 | stack - 0xe8 | stack - 0xef | stack - 0xf0
  let mut v47: [u8; 16]; // q0 | q2 | stack - 0x150 | stack - 0x160 | stack - 0x1d0 | stack - 0x1f0
  let mut v48: [u8; 16]; // q0 | stack - 0x160 | stack - 0x98
  let mut v49: [u8; 16]; // q0 | stack - 0x160
  let mut v50: [u8; 16]; // q0
  let mut v51: [u8; 16]; // q0 | stack - 0x160
  let mut v52: [u8; 16]; // q1 | stack - 0x150
  let mut v53: [u8; 15]; // stack - 0x1e0
  let mut v54: [u8; 15]; // stack - 0x197
  let mut v55: [u8; 15]; // tmp
  let mut v56: [u8; 9]; // tmp
  let mut v57: u32; // stack - 0x16f | stack - 0x1cc | stack - 0x207
  let mut v58: u8; // stack - 0x170 | stack - 0x200 | stack - 0xb0 | stack - 0xf0
  let mut v59: [u8; 7]; // stack - 0x19f | stack - 0x1b7 | stack - 0x1e8 | stack - 0x217 | stack - 0xaf | stack - 0xef | stack - 0xf7
  let mut v60: u16; // stack - 0x1fb | stack - 0x203
  let mut v61: u8; // stack - 0x1f9
  let mut v62: u16; // stack - 0x1fb
  let mut v63: u8; // stack - 0x168 | stack - 0x1f8 | stack - 0xe8
  let mut v64: [u8; 3]; // stack - 0x16b | stack - 0x1f3
  let mut v65: [u8; 7]; // stack - 0x1e8 | stack - 0xaf | stack - 0xf7
  let mut v66: u8; // stack - 0x1e1
  let mut v67: u8; // stack - 0x178 | stack - 0x1c8 | stack - 0x201 | stack - 0xf8
  let mut v68: [u8; 6]; // stack - 0x1bf | stack - 0x1c7
  let mut v69: u8; // stack - 0x178 | stack - 0x1c1 | stack - 0x1f8
  let mut v70: u8; // stack - 0x1c0 | stack - 0xb0
  let mut v71: [u8; 6]; // stack - 0x1bf | stack - 0x1c7
  let mut v72: u8; // stack - 0x170 | stack - 0x1b9 | stack - 0xf0
  let mut v73: u8; // stack - 0x1b8 | stack - 0x1c8
  let mut v74: [u8; 7]; // stack - 0x1b7 | stack - 0x1e8 | stack - 0xe7 | stack - 0xef
  let mut v75: u8; // stack - 0x198 | stack - 0x1a8
  let mut v76: [u8; 7]; // stack - 0x19f | stack - 0x1b7 | stack - 0xef
  let mut v77: u8; // stack - 0x198 | stack - 0x1a8
  let mut v78: i32; // stack - 0x167 | stack - 0x180
  let mut v79: u32; // stack - 0x16f | stack - 0x17c
  let mut v80: u8; // stack - 0x178 | stack - 0x1c1 | w8
  let mut v81: u32; // stack - 0x173 | stack - 0x177
  let mut v82: u32; // stack - 0x173 | stack - 0x177
  let mut v83: u32; // stack - 0x16f | stack - 0x17c
  let mut v84: u32; // stack - 0x16b | stack - 0x1d0
  let mut v85: i32; // stack - 0x167 | stack - 0x180
  let mut v86: [u8; 3]; // stack - 0x163 | stack - 0x1f3
  let mut v87: u64; // stack - 0x110 | stack - 0x130 | stack - 0x1a7 | stack - 0x2a8 | stack - 0x4e8 | x25
  let mut v88: u64; // stack - 0x110 | stack - 0x118 | stack - 0x130 | stack - 0x1b0
  let mut v89: u64; // stack - 0x108 | stack - 0x110 | stack - 0x1a7
  let mut v90: u8; // stack - 0x1b8 | stack - 0x1c8 | stack - 0xf8
  let mut v91: [u8; 7]; // stack - 0x19f | stack - 0xf7
  let mut v92: u8; // stack - 0x1b9 | stack - 0xf0
  let mut v93: [u8; 7]; // stack - 0x19f | stack - 0xef | stack - 0xf7
  let mut v94: u8; // stack - 0x178 | stack - 0x218 | stack - 0xe8
  let mut v95: [u8; 7]; // stack - 0x1b7 | stack - 0xe7 | stack - 0xef
  let mut v96: *mut i64; // stack - 0xc0 | stack - 0xc8 | stack - 0xd8
  let mut v97: *mut i64; // stack - 0x120 | stack - 0xb8 | stack - 0xc0
  let mut v98: u8; // stack - 0x1c0 | stack - 0xb0
  let mut v99: [u8; 7]; // stack - 0x217 | stack - 0xaf | stack - 0xe7
  let mut v100: *mut i64; // stack - 0x128 | stack - 0xa8 | stack - 0xb8
  let mut v101: *mut i64; // stack - 0x138 | stack - 0xa0 | stack - 0xa8
  let mut v102: u64; // stack - 0x108 | stack - 0x130 | stack - 0x1b0 | stack - 0x88
  let mut v103: u64; // stack - 0x118 | stack - 0x88
  let mut v104: u64; // stack - 0x110
  let mut v105: u64; // stack - 0x108
  let mut v106: *mut [u8; 16]; // stack - 0xe0 | x8
  let mut v107: u64; // stack - 0x88
  let mut v108: *mut i64; // stack - 0x140 | stack - 0xa0
  let mut v109: u8; // stack - 0xf8
  let mut v110: u8; // stack - 0xe8
  let mut v111: [u8; 7]; // stack - 0xaf
  let mut v112: u8; // stack - 0x218
  let mut v113: [u8; 7]; // stack - 0x217
  let mut v114: u32; // stack - 0x210
  let mut v115: u32; // stack - 0x20c
  let mut v116: u8; // stack - 0x208
  let mut v117: u32; // stack - 0x207
  let mut v118: u16; // stack - 0x203
  let mut v119: u8; // stack - 0x201
  let mut v120: u8; // stack - 0x200
  let mut v121: u32; // stack - 0x1ff
  let mut v122: u16; // stack - 0x1fb
  let mut v123: u8; // stack - 0x1f9
  let mut v124: u8; // stack - 0x1f8
  let mut v125: u32; // stack - 0x1f7
  let mut v126: [u8; 3]; // stack - 0x1f3
  let mut v127: u64; // stack - 0x1f0
  let mut v128: [u8; 7]; // stack - 0x1e8
  let mut v129: u8; // stack - 0x1e1
  let mut v130: [u8; 15]; // stack - 0x1e0
  let mut v131: u32; // stack - 0x1d0
  let mut v132: u32; // stack - 0x1cc
  let mut v133: u8; // stack - 0x1c8
  let mut v134: [u8; 6]; // stack - 0x1c7
  let mut v135: u8; // stack - 0x1c1
  let mut v136: u8; // stack - 0x1c0
  let mut v137: [u8; 6]; // stack - 0x1bf
  let mut v138: u8; // stack - 0x1b9
  let mut v139: u8; // stack - 0x1b8
  let mut v140: [u8; 7]; // stack - 0x1b7
  let mut v141: u64; // stack - 0x1b0
  let mut v142: u8; // stack - 0x1a8
  let mut v143: u64; // stack - 0x1a7
  let mut v144: [u8; 7]; // stack - 0x19f
  let mut v145: u8; // stack - 0x198
  let mut v146: [u8; 15]; // stack - 0x197
  let mut v147: u32; // stack - 0x180
  let mut v148: u32; // stack - 0x17c
  let mut v149: u8; // stack - 0x178
  let mut v150: u32; // stack - 0x177
  let mut v151: u32; // stack - 0x173
  let mut v152: u32; // stack - 0x16f
  let mut v153: u32; // stack - 0x16b
  let mut v154: u32; // stack - 0x167
  let mut v155: [u8; 3]; // stack - 0x163
  let mut v156: u128; // stack - 0x160
  let mut v157: u128; // stack - 0x150
  let mut v158: u64; // stack - 0x140
  let mut v159: u64; // stack - 0x138
  let mut v160: u64; // stack - 0x130
  let mut v161: u64; // stack - 0x128
  let mut v162: u64; // stack - 0x120
  let mut v163: u64; // stack - 0x118
  let mut v164: u64; // stack - 0x110
  let mut v165: u64; // stack - 0x108
  let mut v166: u64; // stack - 0x100
  let mut v167: u8; // stack - 0xf8
  let mut v168: [u8; 7]; // stack - 0xf7
  let mut v169: u8; // stack - 0xf0
  let mut v170: [u8; 7]; // stack - 0xef
  let mut v171: u8; // stack - 0xe8
  let mut v172: [u8; 7]; // stack - 0xe7
  let mut v173: u64; // stack - 0xe0
  let mut v174: u64; // stack - 0xd8 | x8
  let mut v175: u64; // stack - 0xd0 | x10
  let mut v176: u64; // stack - 0xc8
  let mut v177: u64; // stack - 0xc0
  let mut v178: u64; // stack - 0xb8
  let mut v179: u8; // stack - 0xb0
  let mut v180: [u8; 7]; // stack - 0xaf
  let mut v181: u64; // stack - 0xa8
  let mut v182: u64; // stack - 0xa0
  let mut v183: u128; // stack - 0x98
  let mut v184: u64; // stack - 0x88
  let mut v185: u64; // stack - 0x78
  let mut v186: [u8; 7]; // stack - 0x248
  let mut v187: [u8; 7]; // stack - 0xe7 | stack - 0xf7
  let mut v188: [u8; 7]; // stack - 0xe7
  let mut v189: i64; // d0 | stack - 0x410
  let mut v190: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x480 | x11
  let mut v191: *mut [u8; 16]; // d0 | stack - 0x100 | stack - 0x180 | stack - 0x230 | stack - 0x510 | stack - 0x518 | stack - 0xf0 | stack - 0xf8 | x0 | x10 | x20 | x21 | x23 | x27 | x28 | x8 | x9
  let mut v192: u64; // stack - 0x380 | stack - 0x4e0 | x22 | x8
  let mut v193: i32; // stack - 0x180
  let mut v194: *mut i64; // stack - 0x368 | stack - 0x4f0 | x8
  let mut v195: i64; // stack - 0x350 | x8 | x9
  let mut v196: u8; // stack - 0x2c1 | tmpzr | w8 | zr
  let mut v197: u8; // stack - 0x2d2 | w8
  let mut v198: u8; // stack - 0x331 | tmpzr | w8 | zr
  let mut v199: u32; // stack - 0x1d0 | w8
  let mut v200: *mut [u8; 16]; // d1 | stack - 0x230 | x0 | x8
  let mut v201: *mut i64; // stack - 0x4b0 | x8 | x9
  let mut v202: *mut i64; // stack - 0x4a8 | x8
  let mut v203: [u8; 7]; // stack - 0x203 | stack - 0x207 | stack - 0x208 | stack - 0x228 | stack - 0xf8 | w22 | w8 | w9
  let mut v204: u32; // s0 | stack - 0x210 | w21
  let mut v205: i64; // d0 | stack - 0x2a0 | x8
  let mut v206: i64; // stack - 0x288 | x8
  let mut v207: [u8; 5]; // stack - 0x177 | stack - 0x178 | stack - 0x207 | stack - 0x208 | stack - 0xf8 | w8
  let mut v208: *mut i64; // stack - 0x270 | stack - 0x348 | x20 | x23 | x26 | x8
  let mut v209: [u8; 16]; // q0 | q1 | stack - 0x148 | stack - 0x150 | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8 | stack - 0xb0 | x8
  let mut v210: [u8; 8]; // stack - 0x208 | stack - 0x227 | stack - 0x228 | w19 | w22 | w8
  let mut v211: *mut [u8; 16]; // d0 | stack - 0x250 | x0 | x8
  let mut v212: [u64; 3]; // d0 | stack - 0x78 | x19
  let mut v213: *mut i64; // stack - 0x448 | x10 | x8
  let mut v214: bool; // stack - 0x170 | stack - 0xf0 | tmpzr | w19 | w21 | zr
  let mut v215: bool; // tmpzr | w20 | zr
  let mut v216: i64; // d0 | stack - 0x148 | stack - 0x160 | stack - 0x168 | stack - 0x278 | stack - 0x370 | stack - 0x4f0 | stack - 0xf0 | tmp_ldxn | x0 | x10 | x11 | x19 | x21 | x22 | x24 | x25 | x26 | x8 | x9
  let mut v217: *mut i64; // d0 | q0 | stack - 0x140 | stack - 0x268 | stack - 0x348 | stack - 0x4e8 | stack - 0x4f0 | stack - 0x510 | stack - 0x518 | stack - 0x548 | stack - 0xa8 | stack - 0xc0 | stack - 0xd8 | stack - 0xe0 | stack - 0xf8 | x0 | x1 | x10 | x11 | x19 | x2 | x20 | x22 | x24 | x25 | x26 | x27 | x8 | x9
  let mut v218: *mut (); // x0
  let mut v219: *mut i64; // stack - 0x128 | stack - 0x140 | stack - 0x180 | stack - 0x268 | stack - 0x2c0 | stack - 0x348 | stack - 0x4e0 | stack - 0x4e8 | stack - 0x4f0 | stack - 0x520 | stack - 0x550 | stack - 0x570 | stack - 0xd0 | x0 | x10 | x11 | x19 | x20 | x21 | x23 | x24 | x26 | x8 | x9
  let mut v220: *mut i64; // x1
  let mut v221: *mut i64; // x1
  let mut v222: *mut (); // x1
  let mut v223: u64; // d0 | stack - 0x210 | stack - 0x78 | x10 | x11 | x19 | x2 | x20 | x21 | x8 | x9
  let mut v224: u32; // stack - 0x16b | stack - 0x1ff | w22 | w24 | w8 | w9
  let mut v225: u32; // stack - 0x1ff | stack - 0x207 | w24 | w8 | w9
  let mut v226: i64; // d0 | stack - 0x180 | stack - 0x278 | stack - 0xc8 | x0 | x1 | x10 | x11 | x14 | x19 | x20 | x21 | x24 | x8 | x9
  let mut v227: *mut u64; // stack - 0x378 | stack - 0x4e0 | x0 | x1 | x19 | x20 | x21 | x23 | x24 | x25 | x8 | x9
  let mut v228: *mut *mut i64; // stack - 0xf0 | x23 | x8 | x9
  let mut v229: *mut [u8; 16]; // d0 | d1 | stack - 0x100 | stack - 0x180 | stack - 0xe0 | stack - 0xf0 | stack - 0xf8 | x10 | x11 | x20 | x27 | x8 | x9
  let mut v230: u32; // stack - 0x16b | stack - 0x1d0 | w8 | w9
  let mut v231: i64; // stack - 0x598 | x10 | x28
  let mut v232: i64; // stack - 0x578 | x10 | x9
  let mut v233: *mut i64; // stack - 0x120 | stack - 0x550 | x10 | x19 | x21 | x24 | x9
  let mut v234: i64; // stack - 0x540 | x10 | x11 | x8 | x9
  let mut v235: i64; // stack - 0x580 | x10 | x23
  let mut v236: u64; // x10
  let mut v237: *mut [u8; 16]; // d0 | stack - 0x100 | stack - 0x180 | stack - 0x510 | stack - 0x518 | stack - 0xe0 | stack - 0xf8 | x0 | x10 | x14 | x21 | x22 | x23 | x27 | x28 | x8 | x9
  let mut v238: u8; // b0 | d0 | h0 | s0 | stack - 0x178 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x208 | stack - 0x218 | stack - 0x228 | stack - 0xe8 | stack - 0xf8 | w11 | w12 | w19 | w22 | w25 | w28 | w9
  let mut v239: u64; // q0 | stack - 0x1b8 | stack - 0x1c1 | stack - 0x1f0 | stack - 0x201 | stack - 0x208 | stack - 0x2c0 | stack - 0x4e0 | x0 | x11 | x19 | x2 | x20 | x23 | x24 | x8
  let mut v240: *mut i64; // d0 | d1 | q0 | stack - 0x138 | stack - 0x140 | stack - 0xa0 | stack - 0xc0 | stack - 0xd0 | stack - 0xd8 | x14 | x19 | x24 | x8
  let mut v241: u64; // x15
  let mut v242: u64; // d0 | d2 | d3 | q1 | stack - 0x178 | stack - 0x1d0 | stack - 0x380 | stack - 0x460 | stack - 0x478 | stack - 0x4e0 | stack - 0x78 | x10 | x12 | x19 | x2 | x22 | x8 | x9
  let mut v243: *mut u64; // x11 | x19 | x20 | x9
  let mut v244: *mut i64; // x19
  let mut v245: *mut *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x480 | x11 | x20
  let mut v246: *mut *mut *mut *mut *mut *mut *mut u64; // x20
  let mut v247: u32; // stack - 0x16f | stack - 0x17c | stack - 0x1ff | stack - 0x210 | w19 | w21 | w8 | w9
  let mut v248: *mut *mut [u8; 16]; // x21
  let mut v249: *mut *mut [u8; 16]; // stack - 0xe8 | x21 | x8
  let mut v250: *mut [u8; 16]; // d0 | stack - 0x100 | stack - 0x180 | stack - 0x250 | stack - 0x510 | stack - 0x518 | stack - 0xf8 | tmp_ldxn | x0 | x10 | x14 | x19 | x20 | x21 | x22 | x23 | x25 | x27 | x28 | x8 | x9
  let mut v251: *mut *mut i64; // x23
  let mut v252: *mut i64; // d0 | q1 | stack - 0x120 | stack - 0x270 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd8 | x10 | x2 | x23
  let mut v253: *mut u64; // stack - 0x378 | stack - 0x4e0 | x0 | x23 | x25 | x8 | x9
  let mut v254: i64; // x1 | x20 | x21 | x24
  let mut v255: i64; // d0 | stack - 0x168 | stack - 0x220 | stack - 0x240 | stack - 0x278 | stack - 0x2a8 | stack - 0x4e0 | stack - 0x4e8 | stack - 0x500 | stack - 0x530 | x0 | x1 | x10 | x11 | x15 | x19 | x20 | x22 | x24 | x25 | x8 | x9
  let mut v256: *mut i64; // stack - 0x180 | stack - 0x270 | stack - 0x4e0 | stack - 0x520 | stack - 0xa0 | x0 | x1 | x10 | x19 | x24 | x26 | x8
  let mut v257: *mut [u8; 16]; // stack - 0x100 | stack - 0x168 | stack - 0x178 | stack - 0x538 | stack - 0xe0 | x0 | x10 | x22 | x23 | x27 | x28 | x8
  let mut v258: *mut *mut *mut *mut *mut *mut u64; // x27
  let mut v259: i64; // d0 | stack - 0x4d0 | tmp_ldxn | x1 | x10 | x11 | x19 | x20 | x21 | x28 | x8 | x9
  let mut v260: u8; // wzr
  let mut v261: u32; // s0 | stack - 0x177 | stack - 0x20c | stack - 0x210 | w10 | w21 | w23 | w8 | w9
  let mut v262: *mut i64; // d0 | d2 | stack - 0x138 | stack - 0x258 | stack - 0x360 | stack - 0x4e8 | stack - 0x500 | stack - 0x518 | stack - 0xb8 | stack - 0xd8 | x0 | x1 | x10 | x11 | x12 | x19 | x2 | x22 | x26 | x28 | x8 | x9
  let mut v263: [u8; 16]; // d0 | q0
  let mut v264: [u8; 16]; // d0 | q0
  let mut v265: [u8; 16]; // d1 | q0 | q1 | stack - 0x160 | stack - 0x210 | stack - 0x250 | stack - 0x4e0 | stack - 0x98 | x1:x0
  let mut v266: u8; // h0 | w9
  let mut v267: u8; // s0
  let mut v268: u8; // s0
  let mut v269: i64; // q0 | q1 | stack - 0x290 | stack - 0x4d8 | x0 | x10 | x13 | x20 | x25
  let mut v270: *mut i64; // d1 | q0 | q1 | stack - 0x128 | stack - 0x138 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | stack - 0xd0
  let mut v271: *mut i64; // d1 | q0 | q1 | stack - 0x120 | stack - 0x128 | stack - 0xa8 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0
  let mut v272: u64; // d1 | stack - 0x118 | stack - 0x130 | stack - 0x1f0
  let mut v273: u64; // d0 | d1 | q0 | stack - 0x130 | stack - 0x148 | stack - 0x170 | stack - 0x1b0 | stack - 0x1f0 | stack - 0x200 | stack - 0x2b8 | stack - 0x4e0 | x17 | x20 | x24 | x8
  let mut v274: u64; // q1 | stack - 0x108 | stack - 0x168 | stack - 0x1a7 | stack - 0x1b0 | stack - 0x1f8 | stack - 0x2b0 | stack - 0x4f0 | x21 | x28 | x8
  let mut v275: *mut [u8; 16]; // stack - 0x510 | x10 | x8
  let mut v276: i64; // stack - 0x4f8 | x11 | x22 | x23 | x8 | x9
  let mut v277: *mut i64; // stack - 0x268 | stack - 0x368 | stack - 0x4f0 | x20 | x8
  let mut v278: *mut i64; // stack - 0x360 | stack - 0x4e8 | x11 | x19 | x20 | x28 | x8 | x9
  let mut v279: i64; // d1 | stack - 0x4a0
  let mut v280: i64; // q1 | stack - 0x3c8 | stack - 0x498 | x8
  let mut v281: i64; // d0 | stack - 0x490
  let mut v282: i64; // q0 | stack - 0x488
  let mut v283: u64; // q0 | q1 | stack - 0x478 | x12
  let mut v284: i64; // d1 | d2 | stack - 0x470
  let mut v285: i64; // q1 | q2 | stack - 0x468
  let mut v286: u64; // d0 | d3 | stack - 0x460 | x10
  let mut v287: i64; // q0 | q3 | stack - 0x458
  let mut v288: [u8; 16]; // d0 | q0 | q2 | stack - 0x318 | stack - 0x320 | stack - 0x438 | stack - 0x440
  let mut v289: i64; // d0 | d1 | stack - 0x310 | stack - 0x430
  let mut v290: i64; // q0 | q1 | stack - 0x308 | stack - 0x428
  let mut v291: *mut i64; // stack - 0x420 | x10 | x8
  let mut v292: [u8; 7]; // stack - 0x408
  let mut v293: u8; // stack - 0x401
  let mut v294: [u8; 7]; // stack - 0x400
  let mut v295: [u8; 16]; // d0 | q0 | stack - 0x3f0
  let mut v296: i64; // stack - 0x3e0 | x11 | x9
  let mut v297: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x3b0 | stack - 0x480 | x11
  let mut v298: u64; // q0 | q1 | stack - 0x3a8 | stack - 0x478 | x12
  let mut v299: i64; // d1 | d2 | stack - 0x3a0 | stack - 0x470
  let mut v300: i64; // q1 | q2 | stack - 0x398 | stack - 0x468
  let mut v301: u64; // d0 | d3 | stack - 0x390 | stack - 0x460 | x10
  let mut v302: i64; // q0 | q3 | stack - 0x388 | stack - 0x458
  let mut v303: *mut u64; // stack - 0x378 | x22 | x23 | x8
  let mut v304: i64; // stack - 0x370 | x19 | x9
  let mut v305: *mut i64; // stack - 0x360 | stack - 0x4e8 | x28 | x9
  let mut v306: i64; // stack - 0x358 | x8
  let mut v307: *mut i64; // stack - 0x348 | x20 | x8
  let mut v308: i64; // stack - 0x340 | x10
  let mut v309: u64; // d0 | stack - 0x320 | stack - 0x330 | stack - 0x440
  let mut v310: u64; // q0 | stack - 0x318 | stack - 0x328 | stack - 0x438
  let mut v311: *mut i64; // stack - 0x300 | stack - 0x420 | x8 | x9
  let mut v312: i64; // d0 | stack - 0x2f0 | stack - 0x410 | stack - 0xf7
  let mut v313: [u8; 7]; // stack - 0x2e8 | stack - 0x408
  let mut v314: u8; // stack - 0x1c1 | stack - 0x2e1 | stack - 0x401
  let mut v315: [u8; 7]; // stack - 0x2e0 | stack - 0x400
  let mut v316: u64; // d0 | stack - 0x2d1 | stack - 0x320
  let mut v317: u64; // q0 | stack - 0x2c9 | stack - 0x318
  let mut v318: i64; // q0 | stack - 0x298 | x8
  let mut v319: i64; // stack - 0x290 | x20 | x8 | x9
  let mut v320: i64; // stack - 0x280 | x8
  let mut v321: i64; // stack - 0x278 | x10 | x19 | x8
  let mut v322: *mut i64; // stack - 0x268 | stack - 0x348 | stack - 0x4f0 | x20 | x8
  let mut v323: i64; // stack - 0x260 | stack - 0x350 | x9
  let mut v324: *mut i64; // stack - 0x258 | stack - 0x500 | x11 | x9
  let mut v325: [u8; 7]; // stack - 0x248
  let mut v326: u8; // stack - 0x218 | stack - 0x241
  let mut v327: [u8; 7]; // stack - 0x217 | stack - 0x240
  let mut v328: u8; // stack - 0x1f9 | stack - 0x239
  let mut v329: i64; // q0 | stack - 0x238
  let mut v330: i64; // d0 | stack - 0x220 | stack - 0x240
  let mut v331: u8; // stack - 0x1f8 | stack - 0x218 | stack - 0x241
  let mut v332: [u8; 7]; // stack - 0x217
  let mut v333: u32; // stack - 0x20c
  let mut v334: u8; // stack - 0x1b8 | stack - 0x201 | stack - 0x241
  let mut v335: u8; // stack - 0x170 | stack - 0x200 | stack - 0xf0
  let mut v336: u32; // stack - 0x1ff
  let mut v337: u16; // stack - 0x1fb
  let mut v338: u8; // stack - 0x1f9 | stack - 0x239
  let mut v339: u8; // stack - 0x168 | stack - 0x1f8 | stack - 0x218 | stack - 0xe8
  let mut v340: i32; // stack - 0x1f7 | w2 | w3
  let mut v341: [u8; 3]; // stack - 0x1f3
  let mut v342: u64; // d0 | stack - 0x1f0
  let mut v343: [u8; 7]; // stack - 0x19f | stack - 0x1e8
  let mut v344: u8; // stack - 0x1e1
  let mut v345: [u8; 15]; // stack - 0x1e0
  let mut v346: u32; // stack - 0x1cc
  let mut v347: u8; // stack - 0x1c8 | stack - 0xf8
  let mut v348: [u8; 6]; // stack - 0x1c7
  let mut v349: u8; // stack - 0x1c1
  let mut v350: u8; // stack - 0x1c0 | stack - 0xf0
  let mut v351: [u8; 6]; // stack - 0x1bf
  let mut v352: u8; // stack - 0x1b9
  let mut v353: u8; // stack - 0x1b8
  let mut v354: [u8; 7]; // stack - 0x1b7
  let mut v355: u64; // q0 | stack - 0x148 | stack - 0x1b0
  let mut v356: u8; // stack - 0x1a8
  let mut v357: u64; // d0 | stack - 0x1a7 | stack - 0x1f0
  let mut v358: [u8; 7]; // stack - 0x19f
  let mut v359: u8; // stack - 0x198 | stack - 0x1e1
  let mut v360: [u8; 15]; // stack - 0x197 | stack - 0x1e0
  let mut v361: u32; // stack - 0x17c
  let mut v362: u32; // stack - 0x170 | stack - 0x173 | stack - 0xf0 | w9
  let mut v363: u32; // stack - 0x16f | stack - 0x1ff | w9
  let mut v364: u32; // stack - 0x168 | stack - 0x16b | w9
  let mut v365: i32; // stack - 0x167 | stack - 0x1f7 | w2 | w4
  let mut v366: [u8; 3]; // stack - 0x163 | stack - 0x1f3
  let mut v367: [u8; 16]; // q0 | q1 | stack - 0x160 | stack - 0x1b9 | stack - 0x1bf | stack - 0x1c0 | stack - 0xc0 | x0
  let mut v368: *mut i64; // d0 | stack - 0x140 | stack - 0xc0 | x8
  let mut v369: *mut i64; // q0 | stack - 0x138 | stack - 0xb8 | x8
  let mut v370: u64; // d1 | stack - 0x130
  let mut v371: *mut i64; // q1 | stack - 0x128 | stack - 0xa8
  let mut v372: *mut i64; // d0 | stack - 0x120 | stack - 0xa0
  let mut v373: u64; // q0 | stack - 0x118 | stack - 0x98
  let mut v374: u64; // d1 | stack - 0x110 | stack - 0x90
  let mut v375: u64; // q1 | stack - 0x108 | stack - 0x88
  let mut v376: u8; // stack - 0x178 | stack - 0x208 | stack - 0x228 | stack - 0xe8 | stack - 0xf8
  let mut v377: [u8; 7]; // stack - 0x221 | stack - 0x222 | stack - 0x223 | stack - 0x224 | stack - 0x225 | stack - 0x226 | stack - 0x227 | stack - 0xe7 | stack - 0xf7
  let mut v378: u8; // stack - 0x170 | stack - 0x200 | stack - 0xf0
  let mut v379: [u8; 7]; // stack - 0x2e8 | stack - 0xef
  let mut v380: u8; // stack - 0x168 | stack - 0x1b8 | stack - 0x1f8 | stack - 0x218 | stack - 0x2e1 | stack - 0xe8 | stack - 0xf8
  let mut v381: [u8; 7]; // stack - 0x163 | stack - 0x167 | stack - 0xe7 | stack - 0xf7 | w2 | w4
  let mut v382: *mut [u8; 16]; // d0 | stack - 0xe0 | stack - 0xf8 | x10 | x11 | x20 | x27 | x8
  let mut v383: *mut i64; // q0 | stack - 0xd8 | x0 | x8
  let mut v384: *mut i64; // d0 | d1 | stack - 0x150 | stack - 0xd0 | x10 | x8
  let mut v385: *mut i64; // q0 | q1 | stack - 0x300 | stack - 0xc8 | x9
  let mut v386: *mut i64; // d0 | d2 | stack - 0x4e8 | stack - 0xc0 | x11 | x8
  let mut v387: *mut i64; // q0 | q2 | stack - 0xb8
  let mut v388: u8; // stack - 0xb0
  let mut v389: [u8; 7]; // stack - 0xaf
  let mut v390: *mut i64; // q0 | q1 | q3 | stack - 0xa8
  let mut v391: *mut i64; // d0 | stack - 0xa0
  let mut v392: [u8; 16]; // d1 | q0 | q1 | stack - 0x320 | stack - 0x98
  let mut v393: u64; // q1 | stack - 0x88
  
  v259 = *a1;
  if 0x7fffffffffffffff <= *((v259 + 0x10) as *mut u64) {
// label_106121e1c:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109946af0);
// label_106121e28:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109946b20);
// label_106121e34:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v191,0x109945fc8,s_109946808);
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v191,0x109946028,s_109946808); // return-dupe
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v256); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *((v259 + 0x10) as *mut u64) = *((v259 + 0x10) as *mut u64) + 1;
  v216 = **((v259 + 0x3d8) as *mut *mut i64);
  **((v259 + 0x3d8) as *mut *mut i64) = v216 + 1;
  if v216 < 0 {
    (*(SoftwareBreakpoint(1,0x106121900) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v201 = *((v259 + 0x3d8) as *mut *mut i64);
  v216 = **((v259 + 0x3e0) as *mut *mut i64);
  **((v259 + 0x3e0) as *mut *mut i64) = v216 + 1;
  if v216 < 0 {
    (*(SoftwareBreakpoint(1,0x106121900) as *mut *const ()))();
    return;
  }
  v256 = &mut v189;
  v202 = *((v259 + 0x3e0) as *mut *mut i64);
  v226 = *((v259 + 0x10) as *mut i64) + -1;
  *((v259 + 0x10) as *mut i64) = v226;
  v281 = a2[0x24];
  v282 = a2[0x25];
  v286 = a2[0x2a];
  v190 = a2[0x26] as *mut *mut *mut *mut *mut *mut *mut u64;
  v283 = a2[0x27];
  v284 = a2[0x28];
  v285 = a2[0x29];
  v287 = a2[0x2b];
  v279 = a2[0x22];
  v280 = a2[0x23];
  v5 = a2[0x2c] as *mut i64;
  v7 = a2[0x2d];
  v231 = a2[0x2e];
  v232 = a2[0x2f];
  v276 = a2[0x33];
  v213 = a2[0x34] as *mut i64;
  v233 = a2[0x30] as *mut i64;
  v234 = a2[0x31];
  v216 = a2[0x10];
  v250 = a2[0x11] as *mut [u8; 16];
  v255 = a2[0x12];
  v275 = a2[0x13] as *mut [u8; 16];
  v238 = *(&mut a2[0x14] as *mut u8);
  v189 = *((a2 as i64 + 0xa1) as *mut i64);
  v292 = *((a2 as i64 + 0xa9) as *mut u64) as [u8; 7];
  v257 = a2[0x17] as *mut [u8; 16];
  v294 = SUB87((a2[0x16] as u64) >> 8,0);
  v293 = a2[0x16] as u8;
  v288._0_16_ = *(&mut a2[0x20] as *mut [u8; 16]);
  v289 = a2[0x18];
  v290 = a2[0x19];
  v278 = a2[0x1b] as *mut i64;
  v291 = a2[0x1a] as *mut i64;
  v269 = a2[0x1d];
  v265._0_16_ = *(&mut a2[0x1c] as *mut [u8; 16]);
  v262 = a2[0x1e] as *mut i64;
  v219 = a2[0x1f] as *mut i64;
  v6 = a2[6];
  v8 = a2[7];
  v235 = a2[8];
  v295._0_16_ = *(&mut a2[9] as *mut [u8; 16]);
  v245 = a2[0x26] as *mut *mut *mut *mut *mut *mut *mut u64;
  if v286 <= 1 {
    v245 = &mut v190 as *mut *mut *mut *mut *mut *mut *mut u64;
  }
  v9 = a2[0xc];
  v242 = a2[0x27];
  if v286 <= 1 {
    v242 = v286;
  }
  v296 = a2[0xb];
  if v242 != 0 {
    v226 = v242 << 5;
    v217 = a2;
    loop {
      loop {
        v246 = &mut v245[4];
        v258 = *v245;
        v254 = v201[0xa7];
        v245 = v246;
        if *((v254 + 0x10) as *mut u8) == b'\0' {
          break;
        }
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v254 + 0x10,v217,0xffffffff);
        v217 = v220;
        if *((v254 + 0x18) as *mut *mut *mut *mut *mut *mut *mut u64) > v258 {
          /* kuna: unstructured goto to label_10611f234 */ panic!("kuna: unstructured goto to label_10611f234");
        }
// label_10611f26c:
        *((v254 + 0x18) as *mut i64) = v258 as i64 + 1;
        if *((v254 + 0x10) as *mut u8) == 0x1 {
          *((v254 + 0x10) as *mut u8) = v260;
          /* kuna: unstructured goto to label_10611f248 */ panic!("kuna: unstructured goto to label_10611f248");
        }
// label_10611f288:
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v254 + 0x10,0);
        v226 -= 0x20;
        v217 = v221;
        if v226 == 0 {
          /* kuna: unstructured goto to label_10611f298 */ panic!("kuna: unstructured goto to label_10611f298");
        }
      }
      *((v254 + 0x10) as *mut u8) = 0x1;
      if v258 >= *((v254 + 0x18) as *mut *mut *mut *mut *mut *mut *mut u64) {
        /* kuna: unstructured goto to label_10611f26c */ panic!("kuna: unstructured goto to label_10611f26c");
      }
// label_10611f234:
      if *((v254 + 0x10) as *mut u8) != 0x1 {
        /* kuna: unstructured goto to label_10611f288 */ panic!("kuna: unstructured goto to label_10611f288");
      }
      *((v254 + 0x10) as *mut u8) = v260;
// label_10611f248:
      v226 -= 0x20;
      if !(v226 != 0) {
        break;
      }
    }
// label_10611f298:
    v226 = *((v259 + 0x10) as *mut i64);
  }
  if v226 != 0 {
    /* kuna: unstructured goto to label_106121e28 */ panic!("kuna: unstructured goto to label_106121e28");
  }
  *((v259 + 0x10) as *mut u64) = 0xffffffffffffffff;
  v297 = v190;
  v298 = v283;
  v299 = v284;
  v300 = v285;
  v301 = v286;
  v302 = v287;
  v17._8_8_ = v280;
  v17._0_8_ = v279;
  v19._8_8_ = v282;
  v19._0_8_ = v281;
  v191 = core::ptr::null_mut__;
  v377 = 0;
  v376 = 8;
  v379 = 0;
  v378 = 0;
  v381._0_7_ = 0;
  v380 = 0;
  v383 = core::ptr::null_mut__;
  v384 = core::ptr::null_mut__;
  v382 = 0x8 as *mut [u8; 16];
  v226 = *((v259 + 0x268) as *mut i64);
  v214 = v280 != v226;
  if v214 {
    v254 = v280 + 0x10;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v191);
    v227 = CONCAT71(v377,v376) as *mut u64;
    *v227 = 0;
    v227[1] = 0;
    v227[2] = v254;
    v227[3] = v226 + 0x10;
  }
  v379 = 0;
  v361 = ((v191 as u64) >> 0x20) as u32;
  v193 = v191 as i32;
  v362._0_3_ = ((v377 as [u8; 7]) >> 0x20) as [u8; 3];
  v207._1_4_ = SUB74(v377,0);
  v207[0] = v376;
  v366 = SUB73(v381._0_7_,4);
  v365 = SUB74(v381._0_7_,0);
  v364 = (v380 as u32) << 0x18;
  v57 = 0;
  v362 = CONCAT13(v214,v362 as [u8; 3]);
  v47._8_8_ = v383 as u64;
  v47._0_8_ = v382 as u64;
  v209._0_8_ = v384 as u64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12ChangesSinceB12_NtB14_13RegisterEntryNtNtB3Z_9allocator12ArcAllocatorENCNvNtB16_6client21install_response_core0EE9from_iterB16_(&mut v192,&mut v193);
  v191 = core::ptr::null_mut__;
  v377 = 0;
  v376 = 8;
  v379 = 0;
  v378 = 0;
  v381._0_7_ = 0;
  v380 = 0;
  v383 = core::ptr::null_mut__;
  v384 = core::ptr::null_mut__;
  v382 = 0x8 as *mut [u8; 16];
  v226 = *((v259 + 0x268) as *mut i64);
  v214 = v17._8_8_ != v226;
  if v214 {
    v254 = v17._8_8_ + 0x10;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v191);
    v227 = CONCAT71(v377,v376) as *mut u64;
    *v227 = 0;
    v227[1] = 0;
    v227[2] = v254;
    v227[3] = v226 + 0x10;
  }
  v379 = 0;
  v361 = ((v191 as u64) >> 0x20) as u32;
  v193 = v191 as i32;
  v362._0_3_ = SUB73(v377,4);
  v207._1_4_ = SUB74(v377,0);
  v207[0] = v376;
  v366 = SUB73(v381._0_7_,4);
  v365 = SUB74(v381._0_7_,0);
  v364 = (v380 as u32) << 0x18;
  v247 = 0;
  v362 = CONCAT13(v214,v362 as [u8; 3]);
  v48._8_8_ = v383 as u64;
  v48._0_8_ = v382 as u64;
  v209._0_8_ = v384 as u64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12ChangesSinceB11_NtB13_13RegisterEntryNtNtB3n_9allocator12ArcAllocatorENCNvNtB15_6client21install_response_cores_0EE9from_iterB15_(&mut v194,&mut v193);
  if v6 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v217 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v217 != core::ptr::null_mut__ {
      *v217 = *((v259 + 0x270) as *mut i64) + 0x10;
      v217[1] = 0;
      v191 = 0x1 as *mut [u8; 16];
      v377 = SUB87((v217 as u64) >> 8,0);
      v376 = v217 as u8;
      v379 = 0;
      v378 = 1;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v217 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v217 != core::ptr::null_mut__ {
        *v217 = v19._0_8_ + 0x10;
        v217[1] = 0;
        v383 = v217;
        v384 = 0x1 as *mut i64;
        v226 = v259 + 0x2d0;
        v381._0_7_ = SUB87((v19 as u64) >> 8,0);
        v380 = v19 as u8;
        v382 = 0x1 as *mut [u8; 16];
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb6client14MapOuterChangeEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chain5ChainINtNtB2o_3map3MapINtNtB2o_6filter6FilterINtNtNtB2q_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB4v_10CowHashMapNtNtB15_7history5MapIdIB5j_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB5D_9MapValuesNtNtB4x_9allocator12ArcAllocatorEB6S_E4iter0ENCNvB13_21install_response_cores0_0ENCB7D_s1_0EIB3c_IB3t_B3P_NCB7D_s2_0ENCB7D_s3_0EEE9from_iterB15_(&mut v195,&mut v191);
        /* kuna: unstructured goto to label_10611f498 */ panic!("kuna: unstructured goto to label_10611f498");
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_106121e04:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_106121e10:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1e0);
    /* kuna: unstructured goto to label_106121e1c */ panic!("kuna: unstructured goto to label_106121e1c");
  }
  v191 = core::ptr::null_mut__;
  v377 = 0;
  v376 = 8;
  v379 = 0;
  v378 = 0;
  v381._0_7_ = 0;
  v380 = 0;
  v383 = core::ptr::null_mut__;
  v384 = core::ptr::null_mut__;
  v382 = 0x8 as *mut [u8; 16];
  v226 = *((v259 + 0x270) as *mut i64);
  v214 = v19._0_8_ != v226;
  if v214 {
    v254 = v19._0_8_ + 0x10;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v191);
    v227 = CONCAT71(v377,v376) as *mut u64;
    *v227 = 0;
    v227[1] = 0;
    v227[2] = v254;
    v227[3] = v226 + 0x10;
  }
  v379 = 0;
  v361 = ((v191 as u64) >> 0x20) as u32;
  v193 = v191 as i32;
  v362._0_3_ = ((v377 as [u8; 7]) >> 0x20) as [u8; 3];
  v207._1_4_ = SUB74(v377,0);
  v207[0] = v376;
  v366 = SUB73(v381._0_7_,4);
  v365 = SUB74(v381._0_7_,0);
  v364 = (v380 as u32) << 0x18;
  v247 = 0;
  v362 = CONCAT13(v214,v362 as [u8; 3]);
  v49._8_8_ = v383 as u64;
  v49._0_8_ = v382 as u64;
  v209._0_8_ = v384 as u64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb6client14MapOuterChangeEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12ChangesSinceNtNtB15_7history5MapIdINtB3a_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB4d_9MapValuesNtNtB3c_9allocator12ArcAllocatorEB5G_ENCNvB13_21install_response_cores4_0EE9from_iterB15_(&mut v195,&mut v193);
// label_10611f498:
  v237 = *((v259 + 0x280) as *mut *mut [u8; 16]);
  v240 = *((v259 + 0x288) as *mut *mut i64);
  v271 = *((v259 + 0x290) as *mut *mut i64);
  v252 = *((v259 + 0x298) as *mut *mut i64);
  v217 = *((v259 + 0x2a0) as *mut *mut i64);
  v270 = *((v259 + 0x2a8) as *mut *mut i64);
  v229 = *((v259 + 0x260) as *mut *mut [u8; 16]);
  v377 = SUB87((*((v259 + 0x268) as *mut u64) as u64) >> 8,0);
  v376 = *((v259 + 0x268) as *mut u64) as u8;
  v379 = ((*((v259 + 0x270) as *mut u64) as u64) >> 8) as [u8; 7];
  v378 = *((v259 + 0x270) as *mut u64) as u8;
  v381._0_7_ = SUB87((*((v259 + 0x278) as *mut u64) as u64) >> 8,0);
  v380 = *((v259 + 0x278) as *mut u64) as u8;
  *((v259 + 0x280) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v190;
  *((v259 + 0x288) as *mut u64) = v283;
  *((v259 + 0x290) as *mut i64) = v284;
  *((v259 + 0x298) as *mut i64) = v285;
  *((v259 + 0x2a0) as *mut u64) = v286;
  *((v259 + 0x2a8) as *mut i64) = v287;
  v18._8_8_ = v280;
  v18._0_8_ = v279;
  v20._8_8_ = v282;
  v20._0_8_ = v281;
  *((v259 + 0x260) as *mut [u8; 16]) = v18._0_16_;
  *((v259 + 0x270) as *mut [u8; 16]) = v20._0_16_;
  v388 = 0;
  __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCNvNtCs3D23YHuNlAj_7deltadb6client21install_response_cores5_0EB1u_(&mut v193,&mut v201[0x5c],2,&mut v191,0x109946b08);
  __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&mut v193);
  if *((v259 + 0x4b8) as *mut u32) < *((v259 + 0x2a8) as *mut u32) {
    __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline31report_serialized_version_error(v259 + 0x18,*((v259 + 0x2a8) as *mut u32),*((v259 + 0x4b8) as *mut u32));
  }
  v198 = v238 != 2;
  if v198 as bool {
    v309 = v288._0_8_;
    v310 = v288._8_8_;
  }
  v12 = *((v259 + 0xd0) as *mut u8);
  if v12 != 2 { // branch-flip
    v239 = *((v259 + 0x138) as *mut u64);
    v333 = ((*((v259 + 0x130) as *mut u64) as u64) >> 0x20) as u32;
    v204 = *((v259 + 0x130) as *mut u64) as u32;
    v334 = ((v239 as u64) >> 0x38) as u8;
    v203._5_2_ = SUB82((v239 as u64) >> 0x28,0);
    v203._1_4_ = SUB84((v239 as u64) >> 8,0);
    v203[0] = v239 as u8;
    v275 = *((v259 + 200) as *mut *mut [u8; 16]);
    v47._0_16_ = *((v259 + 0xd1) as *mut [u8; 16]);
    v348 = SUB166(v47._0_16_,9);
    v347 = SUB161(v47._0_16_,8);
    v346 = SUB164(v47._0_16_,4);
    v199 = SUB164(v47._0_16_,0);
    v239 = *((v259 + 0xe0) as *mut u64);
    v351 = ((v239 as u64) >> 0x10) as [u8; 6];
    v350 = ((v239 as u64) >> 8) as u8;
    v349 = v239 as u8;
    v217 = *((v259 + 0xf0) as *mut *mut i64);
    v227 = *(((v259 + 0xe8) as *mut u64) as *mut *mut ());
    if *((v259 + 0x108) as *mut *mut i64) <= (0x1 as *mut i64) {
      v217 = *((v259 + 0x108) as *mut *mut i64);
      v227 = (v259 + 0xe8) as *mut u64;
    }
    v256 = ((v217 as i64) << 5) as *mut i64;
    if 2 <= v217 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v237 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v256,8) as *mut [u8; 16];
      if v237 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v256);
      }
      memcpy(v237,v227,v256 as u64);
      v191 = v237;
      v377 = SUB87((v217 as u64) >> 8,0);
      v376 = v217 as u8;
      v227 = *((v259 + 0x110) as *mut *mut u64);
      if v227 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10611f66c */ panic!("kuna: unstructured goto to label_10611f66c");
      }
// label_10611f600:
      (*(*v227 as *mut *const ()))(&mut v193,v259 + 0x128,*((v259 + 0x118) as *mut u64),*((v259 + 0x120) as *mut u64));
      v36._4_4_ = v361;
      v36._0_4_ = v193;
      v36[8] = v207[0];
      v36._9_4_ = v207._1_4_;
      v36._13_3_ = v362 as [u8; 3];
      v217 = CONCAT35(v364 as [u8; 3],CONCAT41(v363,v362._3_1_)) as *mut i64;
      v256 = CONCAT35(v366,CONCAT41(v365,v364._3_1_)) as *mut i64;
    }
    else {
      memcpy(&mut v191,v227,v256 as u64);
      v227 = *((v259 + 0x110) as *mut *mut u64);
      if v227 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10611f600 */ panic!("kuna: unstructured goto to label_10611f600");
      }
// label_10611f66c:
      v36._0_16_ = ZEXT816(0);
    }
    v229 = v382;
    v237 = v191;
    v312 = CONCAT44(v346,v199);
    v313 = CONCAT61(v348,v347);
    v315 = SUB87(CONCAT62(v351,CONCAT11(v350,v349)) >> 8,0);
    v314 = v349;
    v44._1_7_ = v377;
    v44[0] = v376;
    v44[8] = v378;
    v44._9_7_ = v379;
    v311 = CONCAT71(v381._0_7_,v380) as *mut i64;
    v26._4_4_ = v333;
    v26._0_4_ = v204;
    v26[8] = v203[0];
    v26._9_4_ = v203._1_4_;
    v26._13_2_ = v203._5_2_;
    v26[0xf] = v334;
    if v238 != 2 {
      if (0x2 as *mut i64) <= v278 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v257,(v278 as i64) << 5,8);
      }
      if SUB168(v265._0_16_,0) != 0 {
        (**((SUB168(v265._0_16_,0) + 0x20) as *mut *mut *const ()))(v219,v269,v262);
      }
    }
    v278 = v229 as *mut i64;
// label_10611f710:
    v214 = 0;
    v316 = v26._0_8_;
    v317 = v26._8_8_;
    v197 = 1;
    v257 = v237;
  }
  else {
    v312 = v189;
    v313 = v292;
    v315 = v294;
    v314 = v293;
    v26._0_16_ = v288._0_16_;
    v44._8_8_ = v290;
    v44._0_8_ = v289;
    v311 = v291;
    v256 = v219;
    v217 = v262;
    v12 = v238;
    v36._0_16_ = v265._0_16_;
    if v238 != 2 {
      v237 = v257;
      /* kuna: unstructured goto to label_10611f710 */ panic!("kuna: unstructured goto to label_10611f710");
    }
    v197 = 0;
    v214 = 1;
  }
  v196 = v12 != 2;
  v249 = (v250 as i64 + v255 * 0x78) as *mut *mut [u8; 16];
  v362._0_3_ = SUB163(dat_10994f728,0xd);
  v207._1_4_ = SUB164(dat_10994f728,9);
  v207[0] = SUB161(dat_10994f728,8);
  v361 = SUB164(dat_10994f728,4);
  v193 = SUB164(dat_10994f728,0);
  v366 = SUB163(dat_10994f738,0xd);
  v365 = SUB164(dat_10994f738,9);
  v364 = SUB164(dat_10994f738,5);
  v363 = SUB164(dat_10994f738,1);
  v362._3_1_ = SUB161(dat_10994f738,0);
  v237 = &mut v196 as *mut [u8; 16];
  v262 = &mut v197 as *mut i64;
  v219 = &mut v198 as *mut i64;
  v377 = SUB87((v250 as u64) >> 8,0);
  v376 = v250 as u8;
  v379 = ((v216 as u64) >> 8) as [u8; 7];
  v378 = v216 as u8;
  v381._0_7_ = SUB87((v249 as u64) >> 8,0);
  v380 = v249 as u8;
  __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtNtCs3D23YHuNlAj_7deltadb6remote28RemoteHistoryConnectionStateENCNvNtB2b_6client21install_response_cores8_0ENCB3b_s9_0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB43_8for_each4callTNtNtB2b_5delta9ActorUuidB27_ENCINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5K_7HashMapB57_B27_INtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB47_7collect6ExtendB56_E6extendBN_E0E0EB2b_(&mut v191,&mut v193);
  v37._4_4_ = v361;
  v37._0_4_ = v193;
  v37[8] = v207[0];
  v37._9_4_ = v207._1_4_;
  v37._13_3_ = v362 as [u8; 3];
  v40._1_4_ = v363;
  v40[0] = v362._3_1_;
  v40._5_4_ = v364;
  v40._9_4_ = v365;
  v40._13_3_ = v366;
  if !v214 {
    v262 = SUB168(v36._0_16_,0);
    if v262 != core::ptr::null_mut__ { // branch-flip
      v346 = SUB164(v26._0_16_,4);
      v199 = SUB164(v26._0_16_,0);
      v349 = SUB161(v26._0_16_,0xf);
      v348 = SUB166(v26._0_16_,9);
      v347 = SUB161(v26._0_16_,8);
      v378 = ((v312 as u64) >> 0x38) as u8;
      v377 = SUB87(v312,0);
      v379 = v313;
      v384 = SUB168(v44._0_16_,8);
      v383 = SUB168(v44._0_16_,0);
      v191 = v275;
      v381._0_7_ = v315 as [u8; 7];
      v380 = v314;
      v385 = v311;
      v386 = v278;
      v389 = SUB167(v36._0_16_,9);
      v388 = SUB161(v36._0_16_,8);
      v392._0_16_ = v26._0_16_;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtBR_6remote28RemoteHistoryConnectionStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&mut v193,v37,&mut v199,&mut v191);
      if v207[0] != 2 {
        if (0x2 as *mut i64) <= v368 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v367._0_8_,(v368 as i64) << 5,8);
        }
        if v369 != core::ptr::null_mut__ {
          (*(v369[4] as *mut *const ()))(v372,v370,v371);
        }
      }
    }
    else if (0x2 as *mut i64) <= v278 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v257,(v278 as i64) << 5,8);
    }
  }
  v239 = v37._0_8_;
  v273 = v37._8_8_;
  v274 = v40._0_8_;
  v87 = v40._8_8_;
  v250 = *((v259 + 0x420) as *mut *mut [u8; 16]);
  v228 = (*v250 as i64 + 8) as *mut *mut i64;
  v262 = *(*v250 as *mut *mut i64);
  v242 = CONCAT17(-(0 <= (v262 as i64)),CONCAT16(-(b'\0' <= (((v262 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v262 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v262 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v262 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v262 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v262 as u64) >> 8) as u8)),-(b'\0' <= (v262 as u8))))))))) & 0x8080808080808080;
  v216 = *((v259 + 0x438) as *mut i64);
  if v40._8_8_ != 0 {
    v214 = 0;
    if v216 != 0 {
      loop {
        while v242 == 0 {
          v251 = &mut v228[1];
          v262 = *v228;
          v237 = &mut v257[-0x44];
          v242 = CONCAT17(-(0 <= (v262 as i64)),CONCAT16(-(b'\0' <= (((v262 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v262 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v262 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v262 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v262 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v262 as u64) >> 8) as u8)),-(b'\0' <= (v262 as u8))))))))) & 0x8080808080808080;
        }
        v226 = 0;
        v223 = (v242 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v242 >> 7 & 0xff00ff00ff00ff) << 8;
        v223 = (v223 & 0xffff0000ffff0000) >> 0x10 | (v223 & 0xffff0000ffff) << 0x10;
        v242 = v242 - 1 & v242;
        v14 = ((LZCOUNT(v223 >> 0x20 | v223 << 0x20) as u64) >> 3) as i32;
        v269 = *((v257 as i64 + -v14 as i64 * 0x88 + -0x88) as *mut i64);
        v236 = (*((v257 as i64 + -v14 as i64 * 0x88 + -0x80) as *mut u64) ^ (((v269 * 0x517cc1b727220a95) as u64) >> 0x3b | v269 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v238 = (v236 >> 0x39) as u8;
        v255 -= 1;
        v236 &= v273;
        v265._0_8_ = *((v239 + v236) as *mut u64);
        v265._8_8_ = 0;
        v223 = CONCAT17(-((v265._0_8_ >> 0x38) as u8 == v238),CONCAT16(-((v265._0_8_ >> 0x30) as u8 == v238),CONCAT15(-((v265._0_8_ >> 0x28) as u8 == v238),CONCAT14(-((v265._0_8_ >> 0x20) as u8 == v238),CONCAT13(-((v265._0_8_ >> 0x18) as u8 == v238),CONCAT12(-((v265._0_8_ >> 0x10) as u8 == v238),CONCAT11(-((v265._0_8_ >> 8) as u8 == v238),-(v265._0_8_ as u8 == v238)))))))) & 0x8080808080808080;
        if v223 == 0 {
          /* kuna: unstructured goto to label_10611f978 */ panic!("kuna: unstructured goto to label_10611f978");
        }
// label_10611f940:
        loop {
          v241 = (v223 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v223 >> 7 & 0xff00ff00ff00ff) << 8;
          v241 = (v241 & 0xffff0000ffff0000) >> 0x10 | (v241 & 0xffff0000ffff) << 0x10;
          v262 = (v239 + (v236 + ((LZCOUNT(v241 >> 0x20 | v241 << 0x20) as u64) >> 3) & v273) * -0x11 * 8) as *mut i64;
          if *((v257 as i64 + -v14 as i64 * 0x88 + -0x80) as *mut i64) == v262[-0x10] && *((v257 as i64 + -v14 as i64 * 0x88 + -0x88) as *mut i64) == v262[-0x11] {
            /* kuna: unstructured goto to label_10611f9b0 */ panic!("kuna: unstructured goto to label_10611f9b0");
          }
          v223 = v223 - 1 & v223;
          if !(v223 != 0) {
            break;
          }
        }
// label_10611f978:
        if NEON_umaxv(CONCAT17(-(SUB161(v265._0_16_,7) == 0xff),CONCAT16(-(SUB161(v265._0_16_,6) == 0xff),CONCAT15(-(SUB161(v265._0_16_,5) == 0xff),CONCAT14(-(SUB161(v265._0_16_,4) == 0xff),CONCAT13(-(SUB161(v265._0_16_,3) == 0xff),CONCAT12(-(SUB161(v265._0_16_,2) == 0xff),CONCAT11(-(SUB161(v265._0_16_,1) == 0xff),-(SUB161(v265._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          /* kuna: unstructured goto to label_10611f988 */ panic!("kuna: unstructured goto to label_10611f988");
        }
        v262 = core::ptr::null_mut__;
// label_10611f9b0:
        if *((v257 as i64 + -v14 as i64 * 0x88 + -0x30) as *mut i64) != 0 { // branch-flip
          if ((v262 != core::ptr::null_mut__ && (v262[-6] != 0)) && (v223 = *((v257 as i64 + -v14 as i64 * 0x88 + -0x20) as *mut u64), v223 == v262[-4])) {
            v222 = v262[-5] as *mut ();
            v218 = *((v257 as i64 + -v14 as i64 * 0x88 + -0x28) as *mut *mut ());
            v215 = memcmp(v218,v222,v223) == 0;
          }
          else {
            v215 = 0;
          }
        }
        else if v262 != core::ptr::null_mut__ { // branch-flip
          v215 = v262[-6] == 0;
        }
        else {
          v215 = 1;
        }
        v214 = (v215 ^ 1 | v214) as bool;
        if v255 == 0 {
          /* kuna: unstructured goto to label_10611fa7c */ panic!("kuna: unstructured goto to label_10611fa7c");
        }
      }
    }
    /* kuna: unstructured goto to label_10611fa98 */ panic!("kuna: unstructured goto to label_10611fa98");
  }
  if v216 != 0 { // branch-flip
    v214 = 0;
    loop {
      while v242 == 0 {
        v251 = &mut v228[1];
        v262 = *v228;
        v237 = &mut v237[-0x44];
        v242 = CONCAT17(-(0 <= (v262 as i64)),CONCAT16(-(b'\0' <= (((v262 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v262 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v262 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v262 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v262 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v262 as u64) >> 8) as u8)),-(b'\0' <= (v262 as u8))))))))) & 0x8080808080808080;
      }
      v223 = (v242 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v242 >> 7 & 0xff00ff00ff00ff) << 8;
      v223 = (v223 & 0xffff0000ffff0000) >> 0x10 | (v223 & 0xffff0000ffff) << 0x10;
      v242 = v242 - 1 & v242;
      v214 = ((*((v237 as i64 + -(((LZCOUNT(v223 >> 0x20 | v223 << 0x20) as u64) >> 3) as i32) as i64 * 0x88 + -0x30) as *mut i64) != 0) | v214) as bool;
      v255 -= 1;
      if !(v255 != 0) {
        break;
      }
    }
// label_10611fa7c:
    if v87 != 0 {
// label_10611fa98:
      v262 = (v239 + 8) as *mut i64;
      v255 = *(v239 as *mut i64);
      v237 = (CONCAT17(-(0 <= v255),CONCAT16(-(b'\0' <= (((v255 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v255 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v255 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v255 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v255 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v255 as u64) >> 8) as u8)),-(b'\0' <= (v255 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
      loop {
        while v237 == core::ptr::null_mut__ {
          v217 = &mut v262[1];
          v226 = *v262;
          v219 = &mut v219[-0x88];
          v237 = (CONCAT17(-(0 <= v226),CONCAT16(-(b'\0' <= (((v226 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v226 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v226 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v226 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v226 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v226 as u64) >> 8) as u8)),-(b'\0' <= (v226 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
        }
        v242 = ((v237 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v237 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
        v242 = (v242 & 0xffff0000ffff0000) >> 0x10 | (v242 & 0xffff0000ffff) << 0x10;
        v14 = ((LZCOUNT(v242 >> 0x20 | v242 << 0x20) as u64) >> 3) as i32;
        if v216 != 0 {
          v226 = 0;
          v223 = (v219[-v14 as i64 * 0x11 + -0x10] ^ (((v219[-v14 as i64 * 0x11 + -0x11] * 0x517cc1b727220a95) as u64) >> 0x3b | v219[-v14 as i64 * 0x11 + -0x11] * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
          v236 = *((v259 + 0x428) as *mut u64);
          v238 = (v223 >> 0x39) as u8;
          v223 &= v236;
          v272 = *((*v250 as i64 + v223) as *mut u64);
          v242 = CONCAT17(-(((v272 as u64) >> 0x38) as u8 == v238),CONCAT16(-(((v272 as u64) >> 0x30) as u8 == v238),CONCAT15(-(((v272 as u64) >> 0x28) as u8 == v238),CONCAT14(-(((v272 as u64) >> 0x20) as u8 == v238),CONCAT13(-(((v272 as u64) >> 0x18) as u8 == v238),CONCAT12(-(((v272 as u64) >> 0x10) as u8 == v238),CONCAT11(-(((v272 as u64) >> 8) as u8 == v238),-(v272 as u8 == v238))))))));
          loop {
            v242 &= 0x8080808080808080;
            if v242 != 0 {
              loop {
                v241 = (v242 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v242 >> 7 & 0xff00ff00ff00ff) << 8;
                v241 = (v241 & 0xffff0000ffff0000) >> 0x10 | (v241 & 0xffff0000ffff) << 0x10;
                v241 = v223 + ((LZCOUNT(v241 >> 0x20 | v241 << 0x20) as u64) >> 3) & v236;
                if v219[-v14 as i64 * 0x11 + -0x10] == *((v250 as i64 + v241 * -0x88 + -0x80) as *mut i64) && v219[-v14 as i64 * 0x11 + -0x11] == *((v250 as i64 + v241 * -0x88 + -0x88) as *mut i64) {
                  if *((v250 as i64 + v241 * -0x88 + -0x30) as *mut i64) == 0 {
                    /* kuna: unstructured goto to label_10611fbf0 */ panic!("kuna: unstructured goto to label_10611fbf0");
                  }
                  if (v219[-v14 as i64 * 0x11 + -6] == 0 || (v242 = *((v250 as i64 + v241 * -0x88 + -0x20) as *mut u64), v242 != v219[-v14 as i64 * 0x11 + -4])) {
                    v214 = 1;
                    /* kuna: unstructured goto to label_10611fad8 */ panic!("kuna: unstructured goto to label_10611fad8");
                  }
                  v222 = v219[-v14 as i64 * 0x11 + -5] as *mut ();
                  v218 = *((v250 as i64 + v241 * -0x88 + -0x28) as *mut *mut ());
                  v215 = memcmp(v218,v222,v242) == 0;
                  /* kuna: unstructured goto to label_10611fbf8 */ panic!("kuna: unstructured goto to label_10611fbf8");
                }
                v242 = v242 - 1 & v242;
                if !(v242 != 0) {
                  break;
                }
              }
            }
            if NEON_umaxv(CONCAT17(-(((v272 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v272 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v272 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v272 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v272 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v272 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v272 as u64) >> 8) as u8 == 0xff),-(v272 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v226 += 8;
            v223 = v223 + v226 & v236;
            v272 = *((*v250 as i64 + v223) as *mut u64);
            v242 = CONCAT17(-(((v272 as u64) >> 0x38) as u8 == v238),CONCAT16(-(((v272 as u64) >> 0x30) as u8 == v238),CONCAT15(-(((v272 as u64) >> 0x28) as u8 == v238),CONCAT14(-(((v272 as u64) >> 0x20) as u8 == v238),CONCAT13(-(((v272 as u64) >> 0x18) as u8 == v238),CONCAT12(-(((v272 as u64) >> 0x10) as u8 == v238),CONCAT11(-(((v272 as u64) >> 8) as u8 == v238),-(v272 as u8 == v238))))))));
          }
        }
// label_10611fbf0:
        v215 = v219[-v14 as i64 * 0x11 + -6] == 0;
// label_10611fbf8:
        v214 = (v215 ^ 1 | v214) as bool;
// label_10611fad8:
        v255 -= 1;
        v257 = ((v237[-1] as i64 + 0xf) as u64 & v237 as u64) as *mut [u8; 16];
        if !(v255 != 0) {
          break;
        }
      }
    }
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtBT_6remote28RemoteHistoryConnectionStateEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v259 + 0x420);
    *((v259 + 0x420) as *mut u64) = v239;
    *((v259 + 0x428) as *mut u64) = v273;
    *((v259 + 0x430) as *mut u64) = v274;
    *((v259 + 0x438) as *mut u64) = v87;
    if v214 {
      v262 = *((v259 + 0x448) as *mut *mut i64);
      if v262 != core::ptr::null_mut__ {
        v216 = *v262;
        *v262 = v216 + -1;
        LORelease();
        if v216 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtBO_6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEEp6OutputuNtNtBO_6marker4SyncNtB36_4SendEL_E9drop_slowB1O_(v259 + 0x448);
        }
      }
      *((v259 + 0x448) as *mut u64) = 0;
      __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderuE4sendCs3D23YHuNlAj_7deltadb(v259 + 0x440);
    }
  }
  else {
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtBT_6remote28RemoteHistoryConnectionStateEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v259 + 0x420);
    *((v259 + 0x420) as *mut u64) = v239;
    *((v259 + 0x428) as *mut u64) = v273;
    *((v259 + 0x430) as *mut u64) = v274;
    *((v259 + 0x438) as *mut u64) = 0;
  }
  v187 = v381._0_7_;
  v13 = v380;
  v59 = v377;
  v238 = v376;
  v205 = 0;
  v318 = 8;
  v319 = 0;
  v206 = 0;
  v320 = 8;
  v321 = 0;
  v277 = v194;
  v278 = v305;
  v376 = (v259 + 0x18) as u8;
  v12 = v376;
  v377 = (((v259 + 0x18) as u64) >> 8) as [u8; 7];
  v65 = v377;
  v380 = a1 as u8;
  v63 = v380;
  v381._0_7_ = SUB87((a1 as u64) >> 8,0);
  v188 = v381._0_7_;
  v256 = 0x517cc1b727220a95 as *mut i64;
  if v306 != 0 {
    v219 = &mut v305[v306 * 4];
    v262 = v305;
// label_10611fd50:
    v238 = *(&mut v262[1] as *mut u8);
    v265._0_16_ = *((v262 as i64 + 9) as *mut [u8; 16]);
    v325 = SUB167(v265._0_16_,8);
    v211 = SUB168(v265._0_16_,0);
    v327 = SUB87((v262[3] as u64) >> 8,0);
    v326 = v262[3] as u8;
    v256 = v219;
    if v238 == 0xff {
      /* kuna: unstructured goto to label_106120438 */ panic!("kuna: unstructured goto to label_106120438");
    }
    v330 = SUB168(v265._0_16_,7);
    v210._1_7_ = SUB167(v265._0_16_,0);
    v200 = *v262 as *mut [u8; 16];
    v210[0] = v238;
    v331 = v326;
    v265._0_16_ = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBS_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(v259 + 0x2b0,&mut v200);
    v227 = SUB168(v265._0_16_,8);
    v216 = SUB168(v265._0_16_,0);
    if v238 != 2 {
      if v216 != 0 {
        if *v227 as *mut *const () != core::ptr::null_mut__ {
          (*(*v227 as *mut *const ()))(v216);
        }
        if v227[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v216,v227[1],v227[2]);
        }
      }
// label_10611fd40:
      v262 = &mut v262[4];
      v256 = v219;
      if v262 == v219 {
        /* kuna: unstructured goto to label_106120438 */ panic!("kuna: unstructured goto to label_106120438");
      }
      /* kuna: unstructured goto to label_10611fd50 */ panic!("kuna: unstructured goto to label_10611fd50");
    }
    if v216 == 0 {
      /* kuna: unstructured goto to label_10611fd40 */ panic!("kuna: unstructured goto to label_10611fd40");
    }
    v250 = &mut v202[2] as *mut [u8; 16];
    v379 = ((&mut v201 as u64) >> 8) as [u8; 7];
    v378 = SUB81(&mut v201,0);
    v237 = &mut v202 as *mut [u8; 16];
    v383 = core::ptr::null_mut__;
    (*(v227[6] as *mut *const ()))(&mut v199,v216,&mut v191);
    if ((v383 != core::ptr::null_mut__ && (v384 != core::ptr::null_mut__)) && (v255 = v384 as i64 * 0x21 + 0x29, v255 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v383[v384 as i64 * -4 + -4],v255,8);
    }
    v377._0_1_ = v210[1];
    v377._1_1_ = v210[2];
    v377._2_1_ = v210[3];
    v377._3_1_ = v210[4];
    v377._4_1_ = v210[5];
    v377._5_1_ = v210[6];
    v377._6_1_ = v210[7];
    v376 = v210[0];
    v191 = v200;
    v381._0_7_ = v332 as [u8; 7];
    v380 = v331;
    v59 = ((v330 as u64) >> 8) as [u8; 7];
    v58 = v330 as u8;
    v265._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBR_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v259 + 0x2b0,&mut v191,v216,v227);
    v227 = SUB168(v265._0_16_,8);
    if SUB168(v265._0_16_,0) != 0 {
      if *v227 as *mut *const () != core::ptr::null_mut__ {
        (*(*v227 as *mut *const ()))();
      }
      if v227[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v265._0_16_,0),v227[1],v227[2]);
      }
    }
    v238 = v210[0];
    v216 = CONCAT17(v349,CONCAT61(v348,v347));
    if v199 & 1 == 0 {
      if v216 != 0 {
        v367._9_6_ = v351;
        v367[8] = v350;
        v367[0xf] = v352;
        v209._1_7_ = v354;
        v209[0] = v353;
        v209._8_8_ = v355;
        v367._0_8_ = v216;
        v207[0] = 2;
        v334 = SUB71(v210._1_7_,6);
        v203._5_2_ = SUB72(v210._1_7_,4);
        v203._1_4_ = SUB74(v210._1_7_,0);
        v203[0] = v210[0];
        v261 = ((v200 as u64) >> 0x20) as u32;
        v247 = v200 as u32;
        v341 = SUB73(v332,4);
        v340 = v332 as i32;
        v339 = v331;
        v61 = ((v330 as u64) >> 0x38) as u8;
        v60 = ((v330 as u64) >> 0x28) as u16;
        v225 = ((v330 as u64) >> 8) as u32;
        v58 = v330 as u8;
        if v210[0] != 2 { // branch-flip
          v224 = v261 ^ (v247 * 0x27220a95 >> 0x1b | v247 * -0x1bbead60);
          v224 = v210[0] as u32 ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
          v224 = v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60;
          if v210[0] & 1 != 0 { // branch-flip
            v224 = v203._1_4_ ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
            v226 = 5;
            v255 = 9;
            v216 = 0xd;
          }
          else {
            v224 = (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60) ^ 0x14;
            v224 = v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60;
            v224 = v203._1_4_ ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
            v224 = CONCAT13(v58,SUB73(v210._1_7_,4)) ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
            v226 = 9;
            v255 = 0xd;
            v216 = 0x11;
          }
          v224 = *(&mut v203[v226] as *mut u32) ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
          v224 = *(&mut v203[v255] as *mut u32) ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
          v230 = *(&mut v203[v216] as *mut u32);
        }
        else {
          v224 = CONCAT13(v58,SUB73(v210._1_7_,4)) ^ ((v203._1_4_ ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (v203._1_4_ ^ 0xab13c2e7) * -0x1bbead60);
          v224 = v225 ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60);
          v230 = CONCAT13(v331,((v330 as u64) >> 0x28) as [u8; 3]);
        }
        v224 = (v230 ^ (v224 * 0x27220a95 >> 0x1b | v224 * -0x1bbead60)) * 0x27220a95;
        v217 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1G_13RegisterEntryNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1I_(v259 + 0x268) as *mut i64;
        v247 = 0;
        v256 = core::ptr::null_mut__;
        loop {
          v271 = v390;
          v59 = v389;
          v58 = v388;
          v270 = v387;
          v240 = v386;
          v252 = 0x1 as *mut i64;
          if *v217 != 0 {
            break;
          }
          v230 = 1 << ((v224 >> ((v247 & 0x1f) as u64) & 0x1f) as u64);
          v225 = *(&mut v217[0x22] as *mut u32);
          v261 = v225 & v230 - 1;
          v266 = POPCOUNT((v261 >> 8) as u8);
          v267 = POPCOUNT((v261 >> 0x10) as u8);
          v268 = POPCOUNT((v261 >> 0x18) as u8);
          v15 = CONCAT41(CONCAT13(v268,CONCAT12(v267,CONCAT11(v266,POPCOUNT(v261 as u8)))) >> 8,POPCOUNT(v261 as u8) + v266 + v267 + v268);
          v242 = v15 as u64;
          if v225 & v230 == 0 {
            *(&mut v217[0x22] as *mut u32) = v225 | v230;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v257 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c0,8) as *mut [u8; 16];
            if v257 != core::ptr::null_mut__ { // branch-flip
              v263._8_8_ = 1;
              v263._0_8_ = 1;
              *v257 = v263._0_16_;
              *(v257[1] as *mut *mut i64) = 0x1 as *mut i64;
              *((v257[0x1b] as i64 + 8) as *mut *mut i64) = core::ptr::null_mut__;
              v261 = *(&mut v217[1] as *mut u32);
              v252 = (v261 as u64) as *mut i64;
              if (v15 as u32) <= v261 {
                if v261 != 0x20 {
                  memmove(&mut v217[v242 + 3],&mut v217[v242 + 2],(v252 as i64 - v242) * 8);
                  v217[v242 + 2] = v257 as i64;
                  *(&mut v217[1] as *mut u32) = v261 + 1;
                  /* kuna: unstructured goto to label_10611ffe8 */ panic!("kuna: unstructured goto to label_10611ffe8");
                }
                /* kuna: unstructured goto to label_106121e34 */ panic!("kuna: unstructured goto to label_106121e34");
              }
            }
            else {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1c0);
            }
            v250 = v212 as *mut [u8; 16];
            v228 = &mut v208;
            v208 = v252;
            /* kuna: unstructured goto to label_106121b04 */ panic!("kuna: unstructured goto to label_106121b04");
          }
// label_10611ffe8:
          v217 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1G_13RegisterEntryNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1I_(&mut v217[v242 + 2]) as *mut i64;
          v256 = (v256 as i64 + 1) as *mut i64;
          v247 += 5;
        }
        v386 = SUB168(v367._0_16_,0);
        v387 = SUB168(v367._0_16_,8);
        v389 = SUB167(v209._0_16_,1);
        v388 = SUB161(v209._0_16_,0);
        v390 = SUB168(v209._0_16_,8);
        if *v217 != 1 { // branch-flip
          v250 = v217[2] as *mut [u8; 16];
          v216 = v217[3];
          if v216 != 0 {
            v255 = v216 * 0x68;
            v269 = CONCAT17(v339,CONCAT16(v338,CONCAT24(v337,v336)));
            v226 = CONCAT17(v335,CONCAT16(v334,CONCAT24(v203._5_2_,v203._1_4_)));
            if v238 & 1 != 0 { // branch-flip
              v237 = v250;
              loop {
                v13 = *((*v237 as i64 + 8) as *mut u8);
                if ((v238 == 2) == (v13 == 2) && (((v13 == 2 || (v13 == v238 & 1 && *(*v237 as *mut *mut i64) == CONCAT44(v333,v204) as *mut i64)) && (*((v237[1] as i64 + 1) as *mut i64) == v269 && *((*v237 as i64 + 9) as *mut i64) == v226)))) {
                  /* kuna: unstructured goto to label_106120388 */ panic!("kuna: unstructured goto to label_106120388");
                }
                v237 = (v237[6] as i64 + 8) as *mut [u8; 16];
                v255 -= 0x68;
                if !(v255 != 0) {
                  break;
                }
              }
            }
            else {
              v252 = (*v250 as i64 + 9) as *mut i64;
              loop {
                v13 = *((v252 as i64 + -1) as *mut u8);
                if (v238 == 2) == (v13 == 2) {
                  if v13 != 2 { // branch-flip
                    if (v13 == v238 & 1 && *((v252 as i64 + -9) as *mut *mut i64) == CONCAT44(v333,v204) as *mut i64 && ((*v252 == CONCAT17(v335,CONCAT16(v334,CONCAT24(v203._5_2_,v203._1_4_))) && v252[1] == CONCAT17(v339,CONCAT16(v338,CONCAT24(v337,v336)))) && *(&mut v252[2] as *mut i32) == v340)) {
// label_106120384:
                      v237 = (v252 as i64 - 9) as *mut [u8; 16];
                      /* kuna: unstructured goto to label_106120388 */ panic!("kuna: unstructured goto to label_106120388");
                    }
                  }
                  else if v252[1] == v269 && *v252 == v226 {
                    /* kuna: unstructured goto to label_106120384 */ panic!("kuna: unstructured goto to label_106120384");
                  }
                }
                v252 = &mut v252[0xd];
                v255 -= 0x68;
                if !(v255 != 0) {
                  break;
                }
              }
            }
          }
          v237 = CONCAT44(v333,v204) as *mut [u8; 16];
          v377 = SUB87(CONCAT17(v334,CONCAT25(v203._5_2_,CONCAT41(v203._1_4_,v203[0]))) >> 8,0);
          v376 = v203[0];
          v379 = (CONCAT17(v338,CONCAT25(v337,CONCAT41(v336,v335))) >> 8) as [u8; 7];
          v378 = v335;
          v381._0_7_ = SUB87(CONCAT35(v341,CONCAT41(v340,v339)) >> 8,0);
          v380 = v339;
          v229 = CONCAT44(v361,v193) as *mut [u8; 16];
          v240 = CONCAT35(v362 as [u8; 3],CONCAT41(v207._1_4_,v207[0])) as *mut i64;
          v270 = CONCAT35(v364 as [u8; 3],CONCAT41(v363,v362._3_1_)) as *mut i64;
          v271 = CONCAT35(v366,CONCAT41(v365,v364._3_1_)) as *mut i64;
          if v216 == v217[1] {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1S_13RegisterEntryEE8grow_oneB1U_(&mut v217[1]);
            v250 = v217[2] as *mut [u8; 16];
          }
          v228 = (v250 as i64 + v216 * 0x68) as *mut *mut i64;
          v228[4] = v382 as *mut i64;
          v228[5] = v383;
          v228[6] = v384;
          v228[7] = v385;
          v228[8] = v386;
          v228[9] = v387;
          v228[10] = CONCAT71(v389,v388) as *mut i64;
          v228[0xb] = v390;
          *v228 = v191 as *mut i64;
          v228[1] = CONCAT71(v377,v376) as *mut i64;
          v45._1_7_ = v379;
          v45[0] = v378;
          v45[8] = v380;
          v45._9_7_ = v381._0_7_;
          *(&mut v228[2] as *mut [u8; 16]) = v45._0_16_;
          *(&mut v228[0xc] as *mut u32) = v224;
          v217[3] = v216 + 1;
        }
        else {
          v257 = &mut v217[1] as *mut [u8; 16];
          v242 = v217[0x35];
          v237 = v257;
          if 5 <= v242 {
            v237 = *(*v257 as *mut *mut [u8; 16]);
          }
          v216 = 0x1a8;
          if 5 <= v242 {
            v216 = 0x10;
          }
          if *((v217 as i64 + v216) as *mut i64) != 0 {
            v216 = *((v217 as i64 + v216) as *mut i64) * 0x68;
            v226 = CONCAT17(v339,CONCAT16(v338,CONCAT24(v337,v336)));
            v255 = CONCAT17(v335,CONCAT16(v334,CONCAT24(v203._5_2_,v203._1_4_)));
            if v238 & 1 != 0 { // branch-flip
              loop {
                v13 = *((*v237 as i64 + 8) as *mut u8);
                if ((v238 == 2) == (v13 == 2) && (((v13 == 2 || (v13 == v238 & 1 && *(*v237 as *mut *mut i64) == CONCAT44(v333,v204) as *mut i64)) && (*((v237[1] as i64 + 1) as *mut i64) == v226 && *((*v237 as i64 + 9) as *mut i64) == v255)))) {
                  /* kuna: unstructured goto to label_106120388 */ panic!("kuna: unstructured goto to label_106120388");
                }
                v237 = (v237[6] as i64 + 8) as *mut [u8; 16];
                v216 -= 0x68;
                if !(v216 != 0) {
                  break;
                }
              }
            }
            else {
              v252 = (*v237 as i64 + 9) as *mut i64;
              loop {
                v13 = *((v252 as i64 + -1) as *mut u8);
                if (v238 == 2) == (v13 == 2) {
                  if v13 != 2 { // branch-flip
                    if (v13 == v238 & 1 && *((v252 as i64 + -9) as *mut *mut i64) == CONCAT44(v333,v204) as *mut i64 && ((*v252 == CONCAT17(v335,CONCAT16(v334,CONCAT24(v203._5_2_,v203._1_4_))) && v252[1] == CONCAT17(v339,CONCAT16(v338,CONCAT24(v337,v336)))) && *(&mut v252[2] as *mut i32) == v340)) {
// label_1061201c8:
                      v237 = (v252 as i64 - 9) as *mut [u8; 16];
                      /* kuna: unstructured goto to label_106120388 */ panic!("kuna: unstructured goto to label_106120388");
                    }
                  }
                  else if v252[1] == v226 && *v252 == v255 {
                    /* kuna: unstructured goto to label_1061201c8 */ panic!("kuna: unstructured goto to label_1061201c8");
                  }
                }
                v252 = &mut v252[0xd];
                v216 -= 0x68;
                if !(v216 != 0) {
                  break;
                }
              }
            }
          }
          v243 = &mut v217[2] as *mut u64;
          if (5 <= v242 && (0x20 <= *v243)) {
            __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1c_13RegisterEntryNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v217,&mut v204,&mut v193,v224,v256);
          }
          else {
            v4 = &mut v217[0x35] as *mut u64;
            v250 = CONCAT44(v333,v204) as *mut [u8; 16];
            v377 = SUB87(CONCAT17(v334,CONCAT25(v203._5_2_,CONCAT41(v203._1_4_,v203[0]))) >> 8,0);
            v376 = v203[0];
            v379 = (CONCAT17(v338,CONCAT25(v337,CONCAT41(v336,v335))) >> 8) as [u8; 7];
            v378 = v335;
            v381._0_7_ = SUB87(CONCAT35(v341,CONCAT41(v340,v339)) >> 8,0);
            v380 = v339;
            v237 = CONCAT44(v361,v193) as *mut [u8; 16];
            v217 = CONCAT35(v362 as [u8; 3],CONCAT41(v207._1_4_,v207[0])) as *mut i64;
            v240 = CONCAT35(v364 as [u8; 3],CONCAT41(v363,v362._3_1_)) as *mut i64;
            v270 = CONCAT35(v366,CONCAT41(v365,v364._3_1_)) as *mut i64;
            if 5 <= v242 { // branch-flip
              v223 = v242;
              v4 = v243;
              v242 = *v243;
              v229 = *(*v257 as *mut *mut [u8; 16]);
            }
            else {
              v223 = 4;
              v229 = v257;
            }
            if v242 != v223 { // branch-flip
              v243 = v4;
            }
            else {
              __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1O_13RegisterEntryEj4_E21reserve_one_uncheckedB1Q_(v257);
              v229 = *(*v257 as *mut *mut [u8; 16]);
              v242 = *v243;
            }
            v228 = (v229 as i64 + v242 * 0x68) as *mut *mut i64;
            *v228 = v191 as *mut i64;
            v228[1] = CONCAT71(v377,v376) as *mut i64;
            v228[2] = CONCAT71(v379,v378) as *mut i64;
            v228[3] = CONCAT71(v381._0_7_,v380) as *mut i64;
            v50._8_8_ = v383 as u64;
            v50._0_8_ = v382 as u64;
            v228[8] = v386;
            v228[9] = v387;
            v228[10] = CONCAT71(v389,v388) as *mut i64;
            v228[0xb] = v390;
            *(&mut v228[4] as *mut [u8; 16]) = v50._0_16_;
            v228[6] = v384;
            v228[7] = v385;
            *(&mut v228[0xc] as *mut u32) = v224;
            *v243 = *v243 + 1;
          }
        }
        /* kuna: unstructured goto to label_10611fd40 */ panic!("kuna: unstructured goto to label_10611fd40");
      }
// label_106121b20:
      v250 = &mut v200 as *mut [u8; 16];
      v377 = 0x1062b7a;
      v376 = 0xac;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v193,0x10943c4be,&mut v191);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v191);
      v216 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(&mut v193,&mut v191);
    }
    *a0 = 2;
    a0[1] = v216;
    if v277 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v278,(v277 as i64) << 5,8);
    }
    v215 = 1;
    v214 = 1;
// label_106121b88:
    if v206 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v320,v206 << 5,8);
    }
    if v205 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v318,v205 << 5,8);
    }
    if (v215 && (__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client14MapOuterChangeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v195), v195 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v307,v195 << 6,8);
    }
    if v214 {
      if v304 != 0 {
        v227 = &mut v303[7];
        v216 = v304;
        loop {
          (**((v227[-3] + 0x20) as *mut *mut *const ()))(*v227,v227[-2],v227[-1]);
          v227 = &mut v227[8];
          v216 -= 1;
          if !(v216 != 0) {
            break;
          }
        }
      }
      if v192 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v303,v192 << 6,8);
      }
    }
    *((v259 + 0x10) as *mut i64) = *((v259 + 0x10) as *mut i64) + 1;
    if (v6 != 0 && (2 <= v9)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v235,v9 << 5,8);
    }
    if v234 != 0 {
      if v276 != 0 {
        v262 = &mut v233[1];
        v259 = *v233;
        v242 = CONCAT17(-(0 <= v259),CONCAT16(-(b'\0' <= (((v259 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v259 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v259 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v259 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v259 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v259 as u64) >> 8) as u8)),-(b'\0' <= (v259 as u8))))))))) & 0x8080808080808080;
        loop {
          while v242 == 0 {
            v217 = &mut v262[1];
            v259 = *v262;
            v219 = &mut v219[-0x50];
            v242 = CONCAT17(-(0 <= v259),CONCAT16(-(b'\0' <= (((v259 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v259 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v259 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v259 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v259 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v259 as u64) >> 8) as u8)),-(b'\0' <= (v259 as u8))))))))) & 0x8080808080808080;
          }
          v9 = (v242 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v242 >> 7 & 0xff00ff00ff00ff) << 8;
          v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
          if v219[-(((LZCOUNT(v9 >> 0x20 | v9 << 0x20) as u64) >> 3) as i32) as i64 * 10 + -1] != 0 {
            __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v219[-(((LZCOUNT(v9 >> 0x20 | v9 << 0x20) as u64) >> 3) as i32) as i64 * 10 + -1]);
          }
          v242 = v242 - 1 & v242;
          v276 -= 1;
          if !(v276 != 0) {
            break;
          }
        }
      }
      v259 = v234 * 0x51 + 0x59;
      if v259 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v233[v234 * -10 + -10],v259,8);
      }
    }
    if v213 != core::ptr::null_mut__ {
      v259 = *v213;
      *v213 = v259 + -1;
      LORelease();
      if v259 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorE9drop_slowCsknDSj2gI8Pz_4gpui(&mut v213);
      }
    }
    if v7 != 0 {
      if v232 != 0 {
        v262 = &mut v5[1];
        v259 = *v5;
        v242 = CONCAT17(-(0 <= v259),CONCAT16(-(b'\0' <= (((v259 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v259 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v259 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v259 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v259 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v259 as u64) >> 8) as u8)),-(b'\0' <= (v259 as u8))))))))) & 0x8080808080808080;
        loop {
          while v242 == 0 {
            v233 = &mut v262[1];
            v259 = *v262;
            v219 = &mut v219[-0x28];
            v242 = CONCAT17(-(0 <= v259),CONCAT16(-(b'\0' <= (((v259 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v259 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v259 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v259 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v259 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v259 as u64) >> 8) as u8)),-(b'\0' <= (v259 as u8))))))))) & 0x8080808080808080;
          }
          v9 = (v242 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v242 >> 7 & 0xff00ff00ff00ff) << 8;
          v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
          v14 = ((LZCOUNT(v9 >> 0x20 | v9 << 0x20) as u64) >> 3) as i32;
          if 2 <= (v219[-v14 as i64 * 5 + -1] as u64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v219[-v14 as i64 * 5 + -5],v219[-v14 as i64 * 5 + -1] << 5,8);
          }
          v242 = v242 - 1 & v242;
          v232 -= 1;
          if !(v232 != 0) {
            break;
          }
        }
      }
      v259 = v7 * 0x29 + 0x31;
      if v259 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v5[v7 * -5 + -5],v259,8);
      }
    }
    v259 = *v202;
    *v202 = v259 + -1;
    LORelease();
    /* kuna: unstructured goto to label_106121804 */ panic!("kuna: unstructured goto to label_106121804");
  }
// label_106120438:
  if v194 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v305,(v194 as i64) << 5,8);
  }
  v253 = v303;
  v242 = v192;
  v216 = v304 * 0x40;
  v227 = v303;
  if v304 != 0 {
    v255 = 0;
// label_1061204a8:
    loop {
      v227 = (v253 as i64 + v255) as *mut u64;
      v238 = *(&mut v227[1] as *mut u8);
      v265._0_16_ = *((v227 as i64 + 9) as *mut [u8; 16]);
      v203._5_2_ = SUB162(v265._0_16_,0xd);
      v203._1_4_ = SUB164(v265._0_16_,9);
      v203[0] = SUB161(v265._0_16_,8);
      v333 = SUB164(v265._0_16_,4);
      v204 = SUB164(v265._0_16_,0);
      v239 = v227[3];
      v337 = ((v239 as u64) >> 0x30) as u16;
      v336 = ((v239 as u64) >> 0x10) as u32;
      v335 = ((v239 as u64) >> 8) as u8;
      v334 = v239 as u8;
      if v238 == 0xff {
        v227 = &mut v227[8];
        /* kuna: unstructured goto to label_106120628 */ panic!("kuna: unstructured goto to label_106120628");
      }
      v226 = v227[4];
      v257 = v227[5] as *mut [u8; 16];
      v273 = v227[6];
      v274 = v227[7];
      v346 = ((*v227 as u64) >> 0x20) as u32;
      v199 = *v227 as u32;
      v352 = SUB161(v265._0_16_,0xe);
      v351 = SUB166(v265._0_16_,8);
      v350 = SUB161(v265._0_16_,7);
      v349 = SUB161(v265._0_16_,6);
      v348 = SUB166(v265._0_16_,0);
      v354 = SUB87((v239 as u64) >> 8,0);
      v265._0_16_ = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBS_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(v259 + 0x2b0,&mut v199);
      v262 = SUB168(v265._0_16_,8);
      v269 = SUB168(v265._0_16_,0);
      if v269 == 0 {
        /* kuna: unstructured goto to label_1061205f0 */ panic!("kuna: unstructured goto to label_1061205f0");
      }
      v250 = &mut v202[2] as *mut [u8; 16];
      v379 = ((&mut v201 as u64) >> 8) as [u8; 7];
      v378 = SUB81(&mut v201,0);
      v237 = &mut v202 as *mut [u8; 16];
      v383 = core::ptr::null_mut__;
      v361 = ((v226 as u64) >> 0x20) as u32;
      v193 = v226 as i32;
      v362._0_3_ = ((v257 as u64) >> 0x28) as [u8; 3];
      v207._1_4_ = SUB84((v257 as u64) >> 8,0);
      v207[0] = v257 as u8;
      v364._0_3_ = ((v273 as u64) >> 0x28) as [u8; 3];
      v363 = ((v273 as u64) >> 8) as u32;
      v362._3_1_ = v273 as u8;
      v366 = ((v274 as u64) >> 0x28) as [u8; 3];
      v365 = ((v274 as u64) >> 8) as i32;
      v364._3_1_ = v274 as u8;
      v226 = (*(v262[5] as *mut *const ()))(v269,&mut v193,&mut v191);
      if ((v383 != core::ptr::null_mut__ && (v384 != core::ptr::null_mut__)) && (v254 = v384 as i64 * 0x21 + 0x29, v254 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v383[v384 as i64 * -4 + -4],v254,8);
      }
      v250 = CONCAT44(v346,v199) as *mut [u8; 16];
      v34[8] = v347;
      v34._0_8_ = v250 as u64;
      v34._9_6_ = v348;
      v34[0xf] = v349;
      v377 = SUB167(v34._0_16_,9);
      v381._0_7_ = v354 as [u8; 7];
      v380 = v353;
      v59 = (CONCAT17(v352,CONCAT61(v351,v350)) >> 8) as [u8; 7];
      v265._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBR_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v259 + 0x2b0,&mut v191,v269,v262);
      v227 = SUB168(v265._0_16_,8);
      v219 = SUB168(v265._0_16_,0);
      if v219 != core::ptr::null_mut__ {
        if *v227 as *mut *const () != core::ptr::null_mut__ {
          (*(*v227 as *mut *const ()))();
          v262 = v219;
        }
        if v227[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v219,v227[1],v227[2]);
        }
      }
      v269 = v319;
      if v226 != 0 {
        *a0 = 2;
        a0[1] = v226;
        if v216 + -0x40 != v255 {
          v227 = (v253 as i64 + v255 + 0x78) as *mut u64;
          v223 = (((v216 - v255) - 0x40) as u64) >> 6;
          loop {
            (**((v227[-3] + 0x20) as *mut *mut *const ()))(*v227,v227[-2],v227[-1]);
            v227 = &mut v227[8];
            v223 -= 1;
            if !(v223 != 0) {
              break;
            }
          }
        }
        if v242 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v253,v242 << 6,8);
        }
        v214 = 0;
        v215 = 1;
        /* kuna: unstructured goto to label_106121b88 */ panic!("kuna: unstructured goto to label_106121b88");
      }
      if v319 == v205 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v205);
      }
      v227 = (v318 + v269 * 0x20) as *mut u64;
      v35._1_6_ = v351;
      v35[0] = v350;
      v35[7] = v352;
      v35[8] = v353;
      v35._9_7_ = v354;
      *v227 = CONCAT44(v346,v199);
      v227[1] = CONCAT17(v349,CONCAT61(v348,v347));
      *(&mut v227[2] as *mut [u8; 16]) = v35._0_16_;
      v319 = v269 + 1;
      v255 += 0x40;
      v256 = v262;
      if !(v216 - v255 != 0) {
        break;
      }
    }
    /* kuna: unstructured goto to label_106120658 */ panic!("kuna: unstructured goto to label_106120658");
  }
// label_106120628:
  v223 = v253 as i64 + (v216 - v227 as i64);
  if v223 != 0 {
    v223 >>= 6;
    v227 = &mut v227[7];
    loop {
      (**((v227[-3] + 0x20) as *mut *mut *const ()))(*v227,v227[-2],v227[-1]);
      v227 = &mut v227[8];
      v223 -= 1;
      if !(v223 != 0) {
        break;
      }
    }
  }
// label_106120658:
  if v242 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v253,v242 << 6,8);
  }
  v262 = &mut v307[v308 * 8];
  v208 = v307;
  v322 = v307;
  v323 = v195;
  v324 = v262;
  if v308 != 0 {
    v219 = v307;
    v217 = v307;
// label_1061206d8:
    v64 = v341;
    v14 = v340;
    v60 = v337;
    v247 = v336;
    v58 = v335;
    v238 = v331;
    v277 = &mut v217[8];
    v216 = *v217;
    v322 = v277;
    if v216 != -1 {
      v1 = &mut v219[1] as *mut [u8; 15];
      v211 = *(*v1 as *mut *mut [u8; 16]);
      v55 = *v1;
      v54 = *v1;
      v53 = *v1;
      v326 = ((v219[2] as u64) >> 0x38) as u8;
      v325 = v219[2] as [u8; 7];
      v255 = v219[3];
      v329 = v219[4];
      v328 = ((v255 as u64) >> 0x38) as u8;
      v327 = SUB87(v255,0);
      v331 = v329 as u8;
      v341 = ((v329 as u64) >> 0x28) as [u8; 3];
      v340 = ((v329 as u64) >> 8) as i32;
      v335 = v255 as u8;
      v337 = ((v255 as u64) >> 0x28) as u16;
      v336 = ((v255 as u64) >> 8) as u32;
      if v216 == 0 {
        v334 = v326;
        v203._5_2_ = SUB152(v54,0xd);
        v203._1_4_ = SUB154(v54,9);
        v203[0] = SUB151(v54,8);
        v333 = SUB154(v54,4);
        v204 = SUB154(v54,0);
        v217 = v219[5] as *mut i64;
        v227 = v219[6] as *mut u64;
        v256 = v219[7] as *mut i64;
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v191,v259 + 0x2d0,&mut v204);
        v187 = v381._0_7_;
        v13 = v380;
        v74 = v379;
        v58 = v378;
        v59 = v377;
        v238 = v376;
        v250 = v191;
        if v191 == core::ptr::null_mut__ {
          if v256 != core::ptr::null_mut__ {
            v219 = &mut v227[4];
            loop {
              (**((v219[-4] + 0x20) as *mut *mut *const ()))(v219[-1],v219[-3],v219[-2]);
              (**((*v219 + 0x20) as *mut *mut *const ()))(v219[3],v219[1],v219[2]);
              v219 = &mut v219[8];
              v256 = (v256 as i64 + -1) as *mut i64;
              if !(v256 != core::ptr::null_mut__) {
                break;
              }
            }
            v256 = core::ptr::null_mut__;
          }
// label_106120c10:
          if v217 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1061206c8 */ panic!("kuna: unstructured goto to label_1061206c8");
          }
          /* kuna: unstructured goto to label_1061206bc */ panic!("kuna: unstructured goto to label_1061206bc");
        }
        v249 = (*v191 as i64 + 8) as *mut *mut [u8; 16];
        v237 = *(*v191 as *mut *mut [u8; 16]);
        v257 = CONCAT71(v381._0_7_,v380) as *mut [u8; 16];
        v242 = CONCAT17(-(0 <= (v237 as i64)),CONCAT16(-(b'\0' <= (((v237 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v237 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v237 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v237 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v237 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v237 as u64) >> 8) as u8)),-(b'\0' <= (v237 as u8))))))))) & 0x8080808080808080;
        v278 = ((v256 as i64) << 6) as *mut i64;
        v237 = v191;
        loop {
          if v257 == core::ptr::null_mut__ {
            v216 = 0;
            v257 = core::ptr::null_mut__;
            break;
          }
          while v242 == 0 {
            v248 = &mut v249[1];
            v229 = *v249;
            v237 = &mut v237[-0x10];
            v242 = CONCAT17(-(0 <= (v229 as i64)),CONCAT16(-(b'\0' <= (((v229 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v229 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v229 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v229 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v229 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v229 as u64) >> 8) as u8)),-(b'\0' <= (v229 as u8))))))))) & 0x8080808080808080;
          }
          v223 = (v242 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v242 >> 7 & 0xff00ff00ff00ff) << 8;
          v223 = (v223 & 0xffff0000ffff0000) >> 0x10 | (v223 & 0xffff0000ffff) << 0x10;
          v242 = v242 - 1 & v242;
          v257 = (v257[-1] as i64 + 0xf) as *mut [u8; 16];
          v223 = LZCOUNT(v223 >> 0x20 | v223 << 0x20) & 0x78;
          v239 = *((v237 as i64 + v223 * -4 + -0x10) as *mut u64);
          v255 = *((v237 as i64 + v223 * -4 + -8) as *mut i64);
          v229 = &mut v202[2] as *mut [u8; 16];
          v379 = ((&mut v201 as u64) >> 8) as [u8; 7];
          v378 = SUB81(&mut v201,0);
          v106 = &mut v202 as *mut [u8; 16];
          v383 = core::ptr::null_mut__;
          (**((v255 + 0x38) as *mut *mut *const ()))(v239,&mut v191);
          v219 = v278;
          v253 = v227;
          loop {
            if v219 == core::ptr::null_mut__ {
              v216 = 0;
              break;
            }
            v3 = &mut v253[8];
            (**(*v253 as *mut *mut *const ()))(&mut v199,&mut v253[3],v253[1],v253[2]);
            (**(v253[4] as *mut *mut *const ()))(&mut v193,&mut v253[7],v253[5],v253[6]);
            v216 = (**((v255 + 0x28) as *mut *mut *const ()))(v239,&mut v199,&mut v193,&mut v191);
            v219 = &mut v219[-8];
            v253 = v3;
            if !(v216 == 0) {
              break;
            }
          }
          if v174 as *mut i64 != core::ptr::null_mut__ {
            v255 = v175 * 0x21 + 0x29;
            if v175 as *mut i64 != core::ptr::null_mut__ && v255 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v174 + (v175 * -4 + -4) * 8) as *mut i64,v255,8);
            }
          }
          if !(v216 == 0) {
            break;
          }
        }
        v361 = ((v250 as u64) >> 0x20) as u32;
        v193 = v250 as i32;
        v362._0_3_ = SUB73(v59,4);
        v207._1_4_ = SUB74(v59,0);
        v207[0] = v238;
        v364._0_3_ = ((v74 as [u8; 7]) >> 0x20) as [u8; 3];
        v363 = v74 as u32;
        v362 = CONCAT13(v58,v362 as [u8; 3]);
        v366 = SUB73(v187,4);
        v365 = SUB74(v187,0);
        v364 = CONCAT13(v13,v364 as [u8; 3]);
        v250 = CONCAT44(v333,v204) as *mut [u8; 16];
        v27[8] = v203[0];
        v27._0_8_ = v250 as u64;
        v27._9_4_ = v203._1_4_;
        v27._13_2_ = v203._5_2_;
        v27[0xf] = v334;
        v239 = CONCAT17(v338,CONCAT25(v337,CONCAT41(v336,v335)));
        v29[8] = v339;
        v29._0_8_ = v239;
        v29._9_4_ = v340;
        v29._13_3_ = v341;
        v377 = SUB167(v27._0_16_,9);
        v381._0_7_ = SUB167(v29._0_16_,9);
        v59 = ((v239 as u64) >> 8) as [u8; 7];
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBR_6client3map6AnyMapEL_EINtNtB2q_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB3Z_E6insertBR_(&mut v199,v259 + 0x2d0,&mut v191,&mut v193);
        if CONCAT44(v346,v199) != 0 {
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EEENtNtNtBT_3ops4drop4Drop4dropB23_(&mut v199);
        }
        v255 = v321;
        if v216 == 0 {
          if v321 == v206 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v206);
          }
          v253 = (v320 + v255 * 0x20) as *mut u64;
          v30._1_4_ = v336;
          v30[0] = v335;
          v30._5_2_ = v337;
          v30[7] = v338;
          v30[8] = v339;
          v30._9_4_ = v340;
          v30._13_3_ = v341;
          *v253 = CONCAT44(v333,v204);
          v253[1] = CONCAT17(v334,CONCAT25(v203._5_2_,CONCAT41(v203._1_4_,v203[0])));
          *(&mut v253[2] as *mut [u8; 16]) = v30._0_16_;
          v321 = v255 + 1;
          if v256 != core::ptr::null_mut__ {
            v219 = &mut v227[4];
            loop {
              (**((v219[-4] + 0x20) as *mut *mut *const ()))(v219[-1],v219[-3],v219[-2]);
              (**((*v219 + 0x20) as *mut *mut *const ()))(v219[3],v219[1],v219[2]);
              v219 = &mut v219[8];
              v256 = (v256 as i64 + -1) as *mut i64;
              if !(v256 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_106120c10 */ panic!("kuna: unstructured goto to label_106120c10");
        }
        *a0 = 2;
        a0[1] = v216;
        if v256 != core::ptr::null_mut__ {
          v262 = &mut v227[4];
          loop {
            (**((v262[-4] + 0x20) as *mut *mut *const ()))(v262[-1],v262[-3],v262[-2]);
            (**((*v262 + 0x20) as *mut *mut *const ()))(v262[3],v262[1],v262[2]);
            v262 = &mut v262[8];
            v256 = (v256 as i64 + -1) as *mut i64;
            if !(v256 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v217 != core::ptr::null_mut__ {
// label_106121a9c:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v227,(v217 as i64) << 6,8);
        }
// label_106121aa4:
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb6client14MapOuterChangeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v208);
        v215 = 0;
        v214 = 0;
        /* kuna: unstructured goto to label_106121b88 */ panic!("kuna: unstructured goto to label_106121b88");
      }
      if v216 != 1 {
        v334 = v326;
        v203._5_2_ = SUB152(v55,0xd);
        v203._1_4_ = SUB154(v55,9);
        v203[0] = SUB151(v55,8);
        v333 = SUB154(v55,4);
        v204 = SUB154(v55,0);
        v217 = v219[5] as *mut i64;
        v227 = v219[6] as *mut u64;
        v216 = v219[7];
        if v216 != 0 {
          __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v191,v259 + 0x2d0,&mut v204);
          v187 = v381._0_7_;
          v13 = v380;
          v74 = v379;
          v58 = v378;
          v59 = v377;
          v238 = v376;
          v250 = v191;
          if v191 != core::ptr::null_mut__ { // branch-flip
            v249 = (*v191 as i64 + 8) as *mut *mut [u8; 16];
            v237 = *(*v191 as *mut *mut [u8; 16]);
            v255 = CONCAT71(v381._0_7_,v380);
            v257 = (CONCAT17(-(0 <= (v237 as i64)),CONCAT16(-(b'\0' <= (((v237 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v237 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v237 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v237 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v237 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v237 as u64) >> 8) as u8)),-(b'\0' <= (v237 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
            v237 = v191;
            loop {
              if v36._0_8_ == 0 {
                v255 = 0;
                break;
              }
              while v229 == core::ptr::null_mut__ {
                v248 = &mut v249[1];
                v229 = *v249;
                v237 = &mut v237[-0x10];
                v229 = (CONCAT17(-(0 <= (v229 as i64)),CONCAT16(-(b'\0' <= (((v229 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v229 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v229 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v229 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v229 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v229 as u64) >> 8) as u8)),-(b'\0' <= (v229 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
              }
              v242 = 0;
              v223 = ((v229 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v229 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
              v223 = (v223 & 0xffff0000ffff0000) >> 0x10 | (v223 & 0xffff0000ffff) << 0x10;
              v257 = ((v229[-1] as i64 + 0xf) as u64 & v229 as u64) as *mut [u8; 16];
              v223 = LZCOUNT(v223 >> 0x20 | v223 << 0x20) & 0x78;
              v239 = *((v237 as i64 + v223 * -4 + -0x10) as *mut u64);
              v226 = *((v237 as i64 + v223 * -4 + -8) as *mut i64);
              v229 = &mut v202[2] as *mut [u8; 16];
              v36._0_8_ -= 1;
              v379 = ((&mut v201 as u64) >> 8) as [u8; 7];
              v378 = SUB81(&mut v201,0);
              v106 = &mut v202 as *mut [u8; 16];
              v383 = core::ptr::null_mut__;
              loop {
                loop {
                  if v216 * 0x40 - v242 == 0 {
                    v255 = 0;
                    /* kuna: unstructured goto to label_106120aac */ panic!("kuna: unstructured goto to label_106120aac");
                  }
                  if *((v227 as i64 + v242) as *mut *mut u64) == core::ptr::null_mut__ {
                    break;
                  }
                  (*(**((v227 as i64 + v242) as *mut *mut u64) as *mut *const ()))(&mut v199,v227 as i64 + v242 + 0x18,*((v227 as i64 + v242 + 8) as *mut u64),*((v227 as i64 + v242 + 0x10) as *mut u64));
                  (*(**((v227 as i64 + v242 + 0x20) as *mut *mut u64) as *mut *const ()))(&mut v193,v227 as i64 + v242 + 0x38,*((v227 as i64 + v242 + 0x28) as *mut u64),*((v227 as i64 + v242 + 0x30) as *mut u64));
                  v255 = (**((v226 + 0x28) as *mut *mut *const ()))(v239,&mut v199,&mut v193,&mut v191);
                  v242 += 0x40;
                  if v255 != 0 {
                    /* kuna: unstructured goto to label_106120aac */ panic!("kuna: unstructured goto to label_106120aac");
                  }
                }
                v255 = (**((v226 + 0x30) as *mut *mut *const ()))(v239,v227 as i64 + v242 + 8,&mut v191);
                v242 += 0x40;
                if !(v255 == 0) {
                  break;
                }
              }
// label_106120aac:
              if (v383 != core::ptr::null_mut__ && (v226 = v384 as i64 * 0x21 + 0x29, v384 != core::ptr::null_mut__ && v226 != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v383[v384 as i64 * -4 + -4],v226,8);
              }
              if !(v255 == 0) {
                break;
              }
            }
            v361 = ((v250 as u64) >> 0x20) as u32;
            v193 = v250 as i32;
            v362._0_3_ = SUB73(v59,4);
            v207._1_4_ = SUB74(v59,0);
            v207[0] = v238;
            v364._0_3_ = ((v74 as [u8; 7]) >> 0x20) as [u8; 3];
            v363 = v74 as u32;
            v362 = CONCAT13(v58,v362 as [u8; 3]);
            v366 = SUB73(v187,4);
            v365 = SUB74(v187,0);
            v364 = CONCAT13(v13,v364 as [u8; 3]);
            v250 = CONCAT44(v333,v204) as *mut [u8; 16];
            v28[8] = v203[0];
            v28._0_8_ = v250 as u64;
            v28._9_4_ = v203._1_4_;
            v28._13_2_ = v203._5_2_;
            v28[0xf] = v334;
            v239 = CONCAT17(v338,CONCAT25(v337,CONCAT41(v336,v335)));
            v31[8] = v339;
            v31._0_8_ = v239;
            v31._9_4_ = v340;
            v31._13_3_ = v341;
            v377 = SUB167(v28._0_16_,9);
            v381._0_7_ = SUB167(v31._0_16_,9);
            v59 = ((v239 as u64) >> 8) as [u8; 7];
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBR_6client3map6AnyMapEL_EINtNtB2q_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB3Z_E6insertBR_(&mut v199,v259 + 0x2d0,&mut v191,&mut v193);
            if CONCAT44(v346,v199) != 0 {
              __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EEENtNtNtBT_3ops4drop4Drop4dropB23_(&mut v199);
            }
            v226 = v321;
            if v255 != 0 {
              *a0 = 2;
              a0[1] = v255;
              v262 = &mut v227[4];
              loop {
                if v262[-4] != 0 { // branch-flip
                  (**((v262[-4] + 0x20) as *mut *mut *const ()))(v262[-1],v262[-3],v262[-2]);
                  (**((*v262 + 0x20) as *mut *mut *const ()))(v262[3],v262[1],v262[2]);
                }
                else {
                  (**((v262[-3] + 0x20) as *mut *mut *const ()))(*v262,v262[-2],v262[-1]);
                }
                v216 -= 1;
                v262 = &mut v262[8];
                if !(v216 != 0) {
                  break;
                }
              }
              if v217 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_106121a9c */ panic!("kuna: unstructured goto to label_106121a9c");
              }
              /* kuna: unstructured goto to label_106121aa4 */ panic!("kuna: unstructured goto to label_106121aa4");
            }
            if v321 == v206 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v206);
            }
            v253 = (v320 + v226 * 0x20) as *mut u64;
            v32._1_4_ = v336;
            v32[0] = v335;
            v32._5_2_ = v337;
            v32[7] = v338;
            v32[8] = v339;
            v32._9_4_ = v340;
            v32._13_3_ = v341;
            *v253 = CONCAT44(v333,v204);
            v253[1] = CONCAT17(v334,CONCAT25(v203._5_2_,CONCAT41(v203._1_4_,v203[0])));
            *(&mut v253[2] as *mut [u8; 16]) = v32._0_16_;
            v321 = v226 + 1;
            v219 = &mut v227[4];
            loop {
              loop {
                v278 = v217;
                if v219[-4] != 0 {
                  break;
                }
                (**((v219[-3] + 0x20) as *mut *mut *const ()))(*v219,v219[-2],v219[-1]);
                v219 = &mut v219[8];
                v216 -= 1;
                if v216 == 0 {
                  /* kuna: unstructured goto to label_106120da4 */ panic!("kuna: unstructured goto to label_106120da4");
                }
              }
              (**((v219[-4] + 0x20) as *mut *mut *const ()))(v219[-1],v219[-3],v219[-2]);
              (**((*v219 + 0x20) as *mut *mut *const ()))(v219[3],v219[1],v219[2]);
              v219 = &mut v219[8];
              v216 -= 1;
              if !(v216 != 0) {
                break;
              }
            }
          }
          else {
            v219 = &mut v227[4];
            loop {
              while v219[-4] == 0 {
                (**((v219[-3] + 0x20) as *mut *mut *const ()))(*v219,v219[-2],v219[-1]);
                v219 = &mut v219[8];
                v216 -= 1;
                if v216 == 0 {
                  /* kuna: unstructured goto to label_106120da4 */ panic!("kuna: unstructured goto to label_106120da4");
                }
              }
              (**((v219[-4] + 0x20) as *mut *mut *const ()))(v219[-1],v219[-3],v219[-2]);
              (**((*v219 + 0x20) as *mut *mut *const ()))(v219[3],v219[1],v219[2]);
              v219 = &mut v219[8];
              v216 -= 1;
              if !(v216 != 0) {
                break;
              }
            }
          }
        }
// label_106120da4:
        v256 = core::ptr::null_mut__;
        if v217 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1061206c8 */ panic!("kuna: unstructured goto to label_1061206c8");
        }
// label_1061206bc:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v227,(v217 as i64) << 6,8);
        /* kuna: unstructured goto to label_1061206c8 */ panic!("kuna: unstructured goto to label_1061206c8");
      }
      v22[0xf] = v326;
      v22._0_15_ = v53;
      v210._1_7_ = SUB167(v22._0_16_,9);
      v210[0] = SUB151(v53,8);
      v200 = SUB158(v53,0);
      v332 = SUB87((v329 as u64) >> 8,0);
      v330 = v255;
      if v210[0] != 2 {
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v191,v259 + 0x2d0,&mut v200);
        if v191 != core::ptr::null_mut__ {
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EEENtNtNtBT_3ops4drop4Drop4dropB23_(&mut v191);
        }
        /* kuna: unstructured goto to label_1061206c8 */ panic!("kuna: unstructured goto to label_1061206c8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v219 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e0,8) as *mut i64;
      v186 = v325;
      if v219 != core::ptr::null_mut__ {
        *v219 = 1;
        v219[1] = 1;
        v219[2] = 1;
        v219[0x3b] = 0;
        v23._8_7_ = v325;
        v23._0_8_ = v211 as u64;
        v23[0xf] = v326;
        v24[7] = v328;
        v24._0_7_ = v327;
        v24._8_8_ = v329;
        v362._0_3_ = SUB163(v23._0_16_,0xd);
        v261 = (v325 >> 8) as u32;
        v238 = v325 as u8;
        v247 = ((v211 as u64) >> 0x20) as u32;
        v14 = v211 as i32;
        v366 = ((v329 as u64) >> 0x28) as [u8; 3];
        v365 = ((v329 as u64) >> 8) as i32;
        v364 = SUB164(v24._0_16_,5);
        v363 = SUB74(v327,1);
        v362._3_1_ = v327 as u8;
        if v238 != 2 { // branch-flip
          v225 = v247 ^ (((v14 * 0x27220a95) as u32) >> 0x1b | v14 * -0x1bbead60);
          v225 = v238 as u32 ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
          v225 = v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60;
          if v325 & 1 != 0 { // branch-flip
            v225 = v261 ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
            v226 = 5;
            v255 = 9;
            v216 = 0xd;
          }
          else {
            v225 = (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60) ^ 0x14;
            v225 = v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60;
            v225 = v261 ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
            v225 = v362 ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
            v226 = 9;
            v255 = 0xd;
            v216 = 0x11;
          }
          v225 = *(&mut v207[v226] as *mut u32) ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
          v225 = *(&mut v207[v255] as *mut u32) ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
          v224 = *(&mut v207[v216] as *mut u32);
        }
        else {
          v225 = v362 ^ ((v261 ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (v261 ^ 0xab13c2e7) * -0x1bbead60);
          v225 = v363 ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60);
          v224 = v364;
        }
        v225 = (v224 ^ (v225 * 0x27220a95 >> 0x1b | v225 * -0x1bbead60)) * 0x27220a95;
        v217 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB15_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1G_9MapValuesNtB5_12ArcAllocatorEB3r_EEINtB5_4NodeB12_E8make_mutB1I_(v259 + 0x270) as *mut i64;
        v247 = 0;
        v256 = core::ptr::null_mut__;
// label_106120e64:
        if *v217 == 0 {
          v230 = 1 << ((v225 >> ((v247 & 0x1f) as u64) & 0x1f) as u64);
          v224 = *(&mut v217[0x22] as *mut u32);
          v261 = v224 & v230 - 1;
          v266 = POPCOUNT((v261 >> 8) as u8);
          v267 = POPCOUNT((v261 >> 0x10) as u8);
          v268 = POPCOUNT((v261 >> 0x18) as u8);
          v15 = CONCAT41(CONCAT13(v268,CONCAT12(v267,CONCAT11(v266,POPCOUNT(v261 as u8)))) >> 8,POPCOUNT(v261 as u8) + v266 + v267 + v268);
          v223 = v15 as u64;
          v261 = v15 as u32;
          if v224 & v230 != 0 {
            /* kuna: unstructured goto to label_106120e50 */ panic!("kuna: unstructured goto to label_106120e50");
          }
          *(&mut v217[0x22] as *mut u32) = v224 | v230;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v257 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
          if v257 != core::ptr::null_mut__ { // branch-flip
            v264._8_8_ = 1;
            v264._0_8_ = 1;
            *v257 = v264._0_16_;
            *(v257[1] as *mut *mut i64) = 0x1 as *mut i64;
            *((v257[0xd] as i64 + 8) as *mut *mut i64) = core::ptr::null_mut__;
            v333 = 0;
            v224 = *(&mut v217[1] as *mut u32);
            v242 = v224 as u64;
            if v261 <= v224 {
              if v224 != 0x20 {
                memmove(&mut v217[v223 + 3],&mut v217[v223 + 2],(v242 - v223) * 8);
                v217[v223 + 2] = v257 as i64;
                *(&mut v217[1] as *mut u32) = v224 + 1;
                /* kuna: unstructured goto to label_106120e50 */ panic!("kuna: unstructured goto to label_106120e50");
              }
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__inner_inactive_receiver_count____0a_valid_floor_boundary_before_the_rope_s_length_must_start_a_characterassertion_failed____tail__value_is_none__assertion_failed____next__value_is_some__durable_replay_did_not_materialize_its_application_parentdurable_replay_result_is_missing_a_revised_worktreefile_not_foundworktree_not_found_,0x2b,&mut v191,0x109946028,s_109946808);
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v256);
            }
          }
          else {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
          }
          v346 = (v242 >> 0x20) as u32;
          v199 = v242 as u32;
          v250 = &mut v204 as *mut [u8; 16];
          v228 = &mut v199 as *mut *mut i64;
// label_106121b04:
          v377 = 0x106d3c2;
          v376 = 0x74;
          v379 = ((v228 as u64) >> 8) as [u8; 7];
          v378 = SUB81(v228,0);
          v381._0_7_ = 0x106d3c2;
          v380 = 0x74;
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10943603c,&mut v191,s_10993bc78);
          /* kuna: unstructured goto to label_106121b20 */ panic!("kuna: unstructured goto to label_106121b20");
        }
        if *v217 != 1 {
          v250 = v217[2] as *mut [u8; 16];
          v216 = v217[3];
          if v216 != 0 {
            v255 = v216 * 0x30;
            if v186 & 1 != 0 { // branch-flip
              v237 = v250;
              loop {
                v13 = *((*v237 as i64 + 8) as *mut u8);
                if ((v238 == 2) == (v13 == 2) && (((v13 == 2 || (v13 == v238 & 1 && *(*v237 as *mut *mut i64) == CONCAT44(v361,v193) as *mut i64)) && (*((v237[1] as i64 + 1) as *mut i64) == CONCAT44(v364,v363) && *((*v237 as i64 + 9) as *mut i64) == CONCAT44(v362,v207._1_4_))))) {
                  /* kuna: unstructured goto to label_1061211c4 */ panic!("kuna: unstructured goto to label_1061211c4");
                }
                v237 = &mut v237[3];
                v255 -= 0x30;
                if !(v255 != 0) {
                  break;
                }
              }
            }
            else {
              v240 = (*v250 as i64 + 9) as *mut i64;
              loop {
                v13 = *((v240 as i64 + -1) as *mut u8);
                if (v238 == 2) == (v13 == 2) {
                  if v13 != 2 { // branch-flip
                    if (v13 == v238 & 1 && *((v240 as i64 + -9) as *mut *mut i64) == CONCAT44(v361,v193) as *mut i64 && ((*v240 == CONCAT44(v362,v207._1_4_) && v240[1] == CONCAT44(v364,v363)) && *(&mut v240[2] as *mut i32) == v365)) {
// label_1061211c0:
                      v237 = (v240 as i64 - 9) as *mut [u8; 16];
                      /* kuna: unstructured goto to label_1061211c4 */ panic!("kuna: unstructured goto to label_1061211c4");
                    }
                  }
                  else if v240[1] == CONCAT44(v364,v363) && *v240 == CONCAT44(v362,v207._1_4_) {
                    /* kuna: unstructured goto to label_1061211c0 */ panic!("kuna: unstructured goto to label_1061211c0");
                  }
                }
                v240 = &mut v240[6];
                v255 -= 0x30;
                if !(v255 != 0) {
                  break;
                }
              }
            }
          }
          if v216 == v217[1] {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&mut v217[1]);
            v250 = v217[2] as *mut [u8; 16];
          }
          v250 = &mut v250[v216 * 3];
          *(*v250 as *mut *mut i64) = CONCAT44(v361,v193) as *mut i64;
          *((*v250 as i64 + 8) as *mut *mut i64) = CONCAT35(v362 as [u8; 3],CONCAT41(v207._1_4_,v207[0])) as *mut i64;
          v42._1_4_ = v363;
          v42[0] = v362._3_1_;
          v42._5_4_ = v364;
          v42._9_4_ = v365;
          v42._13_3_ = v366;
          v250[1] = v42._0_16_;
          *(v250[2] as *mut *mut i64) = v219;
          *((v250[2] as i64 + 8) as *mut u32) = v225;
          v217[3] = v216 + 1;
          /* kuna: unstructured goto to label_106121250 */ panic!("kuna: unstructured goto to label_106121250");
        }
        v257 = &mut v217[1] as *mut [u8; 16];
        v223 = v217[0x19];
        v243 = &mut v217[2] as *mut u64;
        v250 = v257;
        if 5 <= v223 {
          v250 = *(*v257 as *mut *mut [u8; 16]);
        }
        v216 = 200;
        v4 = &mut v217[0x19] as *mut u64;
        if 5 <= v223 {
          v216 = 0x10;
          v4 = v243;
        }
        if *((v217 as i64 + v216) as *mut i64) != 0 {
          v216 = *((v217 as i64 + v216) as *mut i64) * 0x30;
          if v186 & 1 != 0 { // branch-flip
            v237 = v250;
            loop {
              v13 = *((*v237 as i64 + 8) as *mut u8);
              if (((v238 == 2) == (v13 == 2) && ((v13 == 2 || (v13 == v238 & 1 && *(*v237 as *mut *mut i64) == CONCAT44(v361,v193) as *mut i64)))) && (*((v237[1] as i64 + 1) as *mut i64) == CONCAT44(v364,v363) && *((*v237 as i64 + 9) as *mut i64) == CONCAT44(v362,v207._1_4_))) {
                /* kuna: unstructured goto to label_1061211c4 */ panic!("kuna: unstructured goto to label_1061211c4");
              }
              v237 = &mut v237[3];
              v216 -= 0x30;
              if !(v216 != 0) {
                break;
              }
            }
          }
          else {
            v240 = (*v250 as i64 + 9) as *mut i64;
            loop {
              v13 = *((v240 as i64 + -1) as *mut u8);
              if (v238 == 2) == (v13 == 2) {
                if v13 != 2 { // branch-flip
                  if (v13 == v238 & 1 && *((v240 as i64 + -9) as *mut *mut i64) == CONCAT44(v361,v193) as *mut i64 && ((*v240 == CONCAT44(v362,v207._1_4_) && v240[1] == CONCAT44(v364,v363)) && *(&mut v240[2] as *mut i32) == v365)) {
// label_1061210b0:
                    v237 = (v240 as i64 - 9) as *mut [u8; 16];
                    /* kuna: unstructured goto to label_1061211c4 */ panic!("kuna: unstructured goto to label_1061211c4");
                  }
                }
                else if v240[1] == CONCAT44(v364,v363) && *v240 == CONCAT44(v362,v207._1_4_) {
                  /* kuna: unstructured goto to label_1061210b0 */ panic!("kuna: unstructured goto to label_1061210b0");
                }
              }
              v240 = &mut v240[6];
              v216 -= 0x30;
              if !(v216 != 0) {
                break;
              }
            }
          }
        }
        if (v223 <= 4 || (*v243 <= 0x1f)) {
          v237 = CONCAT44(v361,v193) as *mut [u8; 16];
          v39[8] = v207[0];
          v39._0_8_ = v237 as u64;
          v39._9_4_ = v207._1_4_;
          v39._13_3_ = v362 as [u8; 3];
          v377 = SUB167(v39._0_16_,9);
          v381._4_3_ = v366;
          v381._0_4_ = v365;
          v238 = (v364 >> 0x18) as u8;
          v59 = CONCAT34(v364 as [u8; 3],v363);
          if 5 <= v223 { // branch-flip
            v236 = v223;
            v223 = *v243;
          }
          else {
            v236 = 4;
          }
          if v223 != v236 { // branch-flip
            v243 = v4;
          }
          else {
            __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBL_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtB1Q_7storage16StorageAllocatorEEj4_E21reserve_one_uncheckedB1Q_(v257);
            v250 = *(*v257 as *mut *mut [u8; 16]);
            v223 = *v243;
          }
          v250 = &mut v250[v223 * 3];
          v43[8] = v376;
          v43._0_8_ = v191 as u64;
          v43._9_7_ = v377;
          v46._1_7_ = v379;
          v46[0] = v378;
          v46[8] = v380;
          v46._9_7_ = v381._0_7_;
          *v250 = v43._0_16_;
          v250[1] = v46._0_16_;
          *(v250[2] as *mut *mut i64) = v219;
          *(&mut v250[2][8] as *mut u32) = v225;
          *v243 = *v243 + 1;
          __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v204,v259 + 0x2d0,&mut v200);
          v219 = CONCAT44(v333,v204) as *mut i64;
          /* kuna: unstructured goto to label_106121204 */ panic!("kuna: unstructured goto to label_106121204");
        }
        __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBT_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1c_9MapValuesNtNtB7_9allocator12ArcAllocatorEB2I_E15split_leaf_nodeB1e_(v217,&mut v193,v219,v225,v256);
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v204,v259 + 0x2d0,&mut v200);
        v219 = CONCAT44(v333,v204) as *mut i64;
        if v219 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1061206c8 */ panic!("kuna: unstructured goto to label_1061206c8");
        }
        /* kuna: unstructured goto to label_106121268 */ panic!("kuna: unstructured goto to label_106121268");
      }
      /* kuna: unstructured goto to label_106121e10 */ panic!("kuna: unstructured goto to label_106121e10");
    }
    /* kuna: unstructured goto to label_106121404 */ panic!("kuna: unstructured goto to label_106121404");
  }
// label_106121404:
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCs3D23YHuNlAj_7deltadb6client14MapOuterChangeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v208);
  v262 = (v234 * 0x51 + 0x59) as *mut i64;
  v219 = &mut v233[v234 * -10 + -10];
  if v234 != 0 {
  }
  v239 = 0;
  if v234 != 0 {
    v239 = 8;
  }
  if v276 != 0 {
    v216 = *v233;
    v217 = &mut v233[1];
    v250 = (CONCAT17(-(0 <= v216),CONCAT16(-(b'\0' <= (((v216 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v216 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v216 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v216 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v216 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v216 as u64) >> 8) as u8)),-(b'\0' <= (v216 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
    loop {
      while v250 == core::ptr::null_mut__ {
        v240 = &mut v217[1];
        v216 = *v217;
        v233 = &mut v233[-0x50];
        v250 = (CONCAT17(-(0 <= v216),CONCAT16(-(b'\0' <= (((v216 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v216 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v216 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v216 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v216 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v216 as u64) >> 8) as u8)),-(b'\0' <= (v216 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
      }
      v242 = ((v250 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v250 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
      v242 = (v242 & 0xffff0000ffff0000) >> 0x10 | (v242 & 0xffff0000ffff) << 0x10;
      v257 = ((v250[-1] as i64 + 0xf) as u64 & v250 as u64) as *mut [u8; 16];
      v14 = ((LZCOUNT(v242 >> 0x20 | v242 << 0x20) as u64) >> 3) as i32;
      v276 -= 1;
      v238 = *(&mut v233[-v14 as i64 * 10 + -9] as *mut u8);
      v265._0_16_ = *((v233 as i64 + -v14 as i64 * 0x50 + -0x47) as *mut [u8; 16]);
      v2 = (v233 as i64 + -v14 as i64 * 0x50 + -0x37) as *mut [u8; 9];
      v273 = *(v2 as *mut u64);
      v274 = *((v233 as i64 + -v14 as i64 * 0x50 + -0x2f) as *mut u64);
      v56 = *v2;
      v47._0_16_ = *((v233 as i64 + -v14 as i64 * 0x50 + -0x27) as *mut [u8; 16]);
      v345._0_15_ = SUB1615(*(&mut v233[-v14 as i64 * 10 + -3] as *mut [u8; 16]),1);
      v338 = ((v273 as u64) >> 0x38) as u8;
      v337 = ((v273 as u64) >> 0x28) as u16;
      v336 = ((v273 as u64) >> 8) as u32;
      v335 = v273 as u8;
      v341 = ((v274 as u64) >> 0x28) as [u8; 3];
      v340 = ((v274 as u64) >> 8) as i32;
      v339 = v274 as u8;
      v344 = SUB161(v47._0_16_,0xf);
      v343 = SUB167(v47._0_16_,8);
      v342 = SUB168(v47._0_16_,0);
      v334 = SUB161(v265._0_16_,0xf);
      v203._5_2_ = SUB162(v265._0_16_,0xd);
      v203._1_4_ = SUB164(v265._0_16_,9);
      v203[0] = SUB161(v265._0_16_,8);
      v333 = SUB164(v265._0_16_,4);
      v204 = SUB164(v265._0_16_,0);
      if v238 == 2 {
        /* kuna: unstructured goto to label_106121980 */ panic!("kuna: unstructured goto to label_106121980");
      }
      v208 = v233[-v14 as i64 * 10 + -1] as *mut i64;
      v346 = ((v233[-v14 as i64 * 10 + -10] as u64) >> 0x20) as u32;
      v199 = v233[-v14 as i64 * 10 + -10] as u32;
      v33._9_4_ = v340;
      v33._0_9_ = v56;
      v33._13_3_ = v341;
      v350 = SUB161(v265._0_16_,7);
      v349 = SUB161(v265._0_16_,6);
      v348 = SUB166(v265._0_16_,0);
      v352 = SUB161(v265._0_16_,0xe);
      v351 = SUB166(v265._0_16_,8);
      v356 = ((v274 as u64) >> 0x38) as u8;
      v355 = SUB168(v33._0_16_,7);
      v59 = SUB97(v56,0);
      v357 = v342;
      v360._0_15_ = v345._0_15_;
      v359 = v344;
      __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history6FileIdNtNtBS_6client15OpenFileRequestINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(&mut v191,v259 + 0x370,&mut v199);
      if v191 != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
        v256 = v208;
        v273 = CONCAT71(v389,v388);
        v368 = v386;
        v369 = v387;
        v371 = v390;
        v372 = v391;
        v373 = v392._0_8_;
        v374 = v392._8_8_;
        v375 = v393;
        v361 = ((v191 as u64) >> 0x20) as u32;
        v193 = v191 as i32;
        v362._0_3_ = SUB73(v377,4);
        v207._1_4_ = SUB74(v377,0);
        v207[0] = v376;
        v364._0_3_ = ((v379 as [u8; 7]) >> 0x20) as [u8; 3];
        v363 = v379 as u32;
        v362 = CONCAT13(v378,v362 as [u8; 3]);
        v366 = SUB73(v381._0_7_,4);
        v365 = SUB74(v381._0_7_,0);
        v364 = CONCAT13(v380,v364 as [u8; 3]);
        v51._8_8_ = v383 as u64;
        v51._0_8_ = v382 as u64;
        v52._8_8_ = v385 as u64;
        v52._0_8_ = v384 as u64;
        if v208 != core::ptr::null_mut__ { // branch-flip
          v377 = SUB167(dat_1091c3850,9);
          v376 = SUB161(dat_1091c3850,8);
          v191 = SUB168(dat_1091c3850,0);
          v216 = (**((*v208 + 0x20) as *mut *mut *const ()))(v208,&mut v191);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v250 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
          if v250 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_106121e04 */ panic!("kuna: unstructured goto to label_106121e04");
          }
          v16._8_8_ = 1;
          v16._0_8_ = 1;
          *v250 = v16._0_16_;
          *(v250[1] as *mut *mut i64) = v256;
          v211 = v250;
          v237 = CONCAT35(v362 as [u8; 3],CONCAT41(v207._1_4_,v207[0])) as *mut [u8; 16];
          v226 = CONCAT35(v364 as [u8; 3],CONCAT41(v363,v362._3_1_));
          v255 = v226 * 8;
          v377 = SUB87((v237 as u64) >> 8,0);
          v376 = v207[0];
          v379 = (CONCAT44(v361,v193) >> 8) as [u8; 7];
          v378 = v193 as u8;
          v381._0_7_ = SUB87((((*v237 as i64 + v226 * 8) as *mut *mut [u8; 16]) as u64) >> 8,0);
          v187 = v381._0_7_;
          v380 = ((*v237 as i64 + v226 * 8) as *mut *mut [u8; 16]) as u8;
          v238 = v380;
          if v226 != 0 {
            if v216 != 0 { // branch-flip
              loop {
                v250 = *(*v237 as *mut *mut [u8; 16]);
                v265._0_16_ = __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE4sendCs3D23YHuNlAj_7deltadb(v250,__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb8worktree15BinaryFileErrorE4fromB1n_());
                v200 = SUB168(v265._0_16_,0);
                v210._1_7_ = SUB167(v265._0_16_,9);
                v210[0] = SUB161(v265._0_16_,8);
                if v200 == 0x1 as *mut [u8; 16] && SUB168(v265._0_16_,8) != 0 {
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v210);
                }
                v255 -= 8;
                v237 = (*v237 as i64 + 8) as *mut [u8; 16];
                if !(v255 != 0) {
                  break;
                }
              }
            }
            else {
              loop {
                v250 = *(*v237 as *mut *mut [u8; 16]);
                v216 = *(*v211 as *mut i64);
                *(*v211 as *mut i64) = v216 + 1;
                if v216 < 0 {
                  (*(SoftwareBreakpoint(1,0x106121900) as *mut *const ()))();
                  return;
                }
                v265._0_16_ = __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE4sendCs3D23YHuNlAj_7deltadb(v250,__RINvMs_NtCs6SvTSpOxgPN_6anyhow4kindNtB5_5Adhoc3newINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB7_5ErrorEECs3D23YHuNlAj_7deltadb(v211));
                v200 = SUB168(v265._0_16_,0);
                v210._1_7_ = SUB167(v265._0_16_,9);
                v210[0] = SUB161(v265._0_16_,8);
                if v200 == 0x1 as *mut [u8; 16] && SUB168(v265._0_16_,8) != 0 {
                  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v210);
                }
                v255 -= 8;
                v237 = (*v237 as i64 + 8) as *mut [u8; 16];
                if !(v255 != 0) {
                  break;
                }
              }
            }
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB1Q_3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v191);
          v216 = *(*v211 as *mut i64);
          *(*v211 as *mut i64) = v216 + -1;
          LORelease();
          if v216 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorE9drop_slowCsknDSj2gI8Pz_4gpui(&mut v211);
          }
        }
        else {
          v250 = CONCAT35(v362 as [u8; 3],CONCAT41(v207._1_4_,v376)) as *mut [u8; 16];
          v255 = CONCAT35(v364 as [u8; 3],CONCAT41(v363,v378));
          v216 = v255 * 8;
          v377 = SUB87((v250 as u64) >> 8,0);
          v379 = ((v191 as u64) >> 8) as [u8; 7];
          v378 = SUB81(v191,0);
          v381._0_7_ = SUB87((((*v250 as i64 + v255 * 8) as *mut *mut [u8; 16]) as u64) >> 8,0);
          v187 = v381._0_7_;
          v380 = ((*v250 as i64 + v255 * 8) as *mut *mut [u8; 16]) as u8;
          v238 = v380;
          if v255 != 0 { // branch-flip
            loop {
              v265._0_16_ = __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE4sendCs3D23YHuNlAj_7deltadb(*(*v250 as *mut *mut [u8; 16]),0);
              v200 = SUB168(v265._0_16_,0);
              v210._1_7_ = SUB167(v265._0_16_,9);
              v210[0] = SUB161(v265._0_16_,8);
              if v200 == 0x1 as *mut [u8; 16] && SUB168(v265._0_16_,8) != 0 {
                __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v210);
              }
              v216 -= 8;
              v250 = (*v250 as i64 + 8) as *mut [u8; 16];
              if !(v216 != 0) {
                break;
              }
            }
            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB1Q_3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v191);
          }
          else {
            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB1Q_3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&mut v191);
          }
        }
        if v216 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v209[8]);
        }
      }
      else if v208 != core::ptr::null_mut__ {
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v208);
      }
      if !(v276 != 0) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_106121768 */ panic!("kuna: unstructured goto to label_106121768");
// label_10611f988:
  v226 += 8;
  v236 = v236 + v226 & v273;
  v265._0_8_ = *((v239 + v236) as *mut u64);
  v265._8_8_ = 0;
  v223 = CONCAT17(-((v265._0_8_ >> 0x38) as u8 == v238),CONCAT16(-((v265._0_8_ >> 0x30) as u8 == v238),CONCAT15(-((v265._0_8_ >> 0x28) as u8 == v238),CONCAT14(-((v265._0_8_ >> 0x20) as u8 == v238),CONCAT13(-((v265._0_8_ >> 0x18) as u8 == v238),CONCAT12(-((v265._0_8_ >> 0x10) as u8 == v238),CONCAT11(-((v265._0_8_ >> 8) as u8 == v238),-(v265._0_8_ as u8 == v238)))))))) & 0x8080808080808080;
  if v223 != 0 {
    /* kuna: unstructured goto to label_10611f940 */ panic!("kuna: unstructured goto to label_10611f940");
  }
  /* kuna: unstructured goto to label_10611f978 */ panic!("kuna: unstructured goto to label_10611f978");
// label_106120388:
  v266 = *((v237[2] as i64 + 8) as *mut u8);
  v217 = *(v237[4] as *mut *mut i64);
  v10 = *((v237[4] as i64 + 8) as *mut *mut i64);
  v252 = *(v237[5] as *mut *mut i64);
  v11 = *((v237[5] as i64 + 8) as *mut *mut i64);
  v41._1_4_ = v363;
  v41[0] = v362._3_1_;
  v41._5_4_ = v364;
  v41._9_4_ = v365;
  v41._13_3_ = v366;
  v38._4_4_ = v361;
  v38._0_4_ = v193;
  v38[8] = v207[0];
  v38._9_4_ = v207._1_4_;
  v38._13_3_ = v362 as [u8; 3];
  v237[2] = v38._0_16_;
  v237[3] = v41._0_16_;
  v237[4] = v367._0_16_;
  v237[5] = v209._0_16_;
  if v266 != 0xff {
    (*(v217[4] as *mut *const ()))(v11,v10,v252);
  }
  /* kuna: unstructured goto to label_10611fd40 */ panic!("kuna: unstructured goto to label_10611fd40");
// label_1061205f0:
  (**((v226 + 0x20) as *mut *mut *const ()))(v274,v257,v273);
  v255 += 0x40;
  if v216 - v255 == 0 {
    /* kuna: unstructured goto to label_106120658 */ panic!("kuna: unstructured goto to label_106120658");
  }
  /* kuna: unstructured goto to label_1061204a8 */ panic!("kuna: unstructured goto to label_1061204a8");
// label_106120e50:
  v217 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB15_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1G_9MapValuesNtB5_12ArcAllocatorEB3r_EEINtB5_4NodeB12_E8make_mutB1I_(&mut v217[v223 + 2]) as *mut i64;
  v256 = (v256 as i64 + 1) as *mut i64;
  v247 += 5;
  /* kuna: unstructured goto to label_106120e64 */ panic!("kuna: unstructured goto to label_106120e64");
// label_1061211c4:
  v229 = *(v237[2] as *mut *mut [u8; 16]);
  *(v237[2] as *mut *mut i64) = v219;
  v250 = *(*v229 as *mut *mut [u8; 16]);
  *(*v229 as *mut *mut [u8; 16]) = &mut v250[-1][0xf] as *mut [u8; 16];
  LORelease();
  if v250 != 0x1 as *mut [u8; 16] { // branch-flip
// label_106121250:
    __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v204,v259 + 0x2d0,&mut v200);
    v219 = CONCAT44(v333,v204) as *mut i64;
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2q_(&mut v191);
    __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E6removeBO_EBS_(&mut v204,v259 + 0x2d0,&mut v200);
    v219 = CONCAT44(v333,v204) as *mut i64;
  }
// label_106121204:
  if v219 != core::ptr::null_mut__ {
// label_106121268:
    v86 = v341;
    v14 = v340;
    v13 = v339;
    v247 = v336;
    v58 = v335;
    v57 = v203._1_4_;
    v238 = v203[0];
    v242 = CONCAT17(v334,CONCAT25(v203._5_2_,CONCAT41(v203._1_4_,v203[0])));
    v64 = CONCAT12(v338,v337);
    v216 = CONCAT35(v341,CONCAT41(v340,v339));
    if v216 != 0 {
      v217 = &mut v219[1];
      v255 = *v219;
      v250 = (CONCAT17(-(0 <= v255),CONCAT16(-(b'\0' <= (((v255 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v255 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v255 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v255 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v255 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v255 as u64) >> 8) as u8)),-(b'\0' <= (v255 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
      loop {
        while v250 == core::ptr::null_mut__ {
          v240 = &mut v217[1];
          v255 = *v217;
          v217 = &mut v256[-0x20];
          v250 = (CONCAT17(-(0 <= v255),CONCAT16(-(b'\0' <= (((v255 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v255 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v255 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v255 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v255 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v255 as u64) >> 8) as u8)),-(b'\0' <= (v255 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
        }
        v223 = ((v250 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v250 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
        v223 = (v223 & 0xffff0000ffff0000) >> 0x10 | (v223 & 0xffff0000ffff) << 0x10;
        v223 = LZCOUNT(v223 >> 0x20 | v223 << 0x20) & 0x78;
        v237 = &mut v202[2] as *mut [u8; 16];
        v379 = ((&mut v201 as u64) >> 8) as [u8; 7];
        v378 = SUB81(&mut v201,0);
        v229 = &mut v202 as *mut [u8; 16];
        v383 = core::ptr::null_mut__;
        (**((*((v256 as i64 + v223 * -4 + -8) as *mut i64) + 0x38) as *mut *mut *const ()))(*((v256 as i64 + v223 * -4 + -0x10) as *mut u64),&mut v191);
        if ((v383 != core::ptr::null_mut__ && (v384 != core::ptr::null_mut__)) && (v255 = v384 as i64 * 0x21 + 0x29, v255 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v383[v384 as i64 * -4 + -4],v255,8);
        }
        v257 = ((v250[-1] as i64 + 0xf) as u64 & v250 as u64) as *mut [u8; 16];
        v216 -= 1;
        if !(v216 != 0) {
          break;
        }
      }
    }
    v361 = ((v219 as u64) >> 0x20) as u32;
    v193 = v219 as i32;
    v362._0_3_ = (v242 >> 0x28) as [u8; 3];
    v207._1_4_ = v57;
    v207[0] = v238;
    v363 = v247;
    v362 = CONCAT13(v58,v362 as [u8; 3]);
    v366 = v86;
    v365 = v14;
    v364 = CONCAT13(v13,v64);
    v377._0_1_ = v210[1];
    v377._1_1_ = v210[2];
    v377._2_1_ = v210[3];
    v377._3_1_ = v210[4];
    v377._4_1_ = v210[5];
    v377._5_1_ = v210[6];
    v377._6_1_ = v210[7];
    v376 = v210[0];
    v191 = v200;
    v381._0_7_ = v332 as [u8; 7];
    v380 = v331;
    v59 = ((v330 as u64) >> 8) as [u8; 7];
    v58 = v330 as u8;
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBR_6client3map6AnyMapEL_EINtNtB2q_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB3Z_E6insertBR_(&mut v199,v259 + 0x2d0,&mut v191,&mut v193);
    if CONCAT44(v346,v199) != 0 {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EEENtNtNtBT_3ops4drop4Drop4dropB23_(&mut v199);
    }
    v216 = v321;
    if v321 == v206 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&mut v206);
    }
    v219 = (v320 + v216 * 0x20) as *mut i64;
    v25[8] = v331;
    v25._0_8_ = v330;
    v25._9_7_ = v332;
    *v219 = v200 as i64;
    v219[1] = CONCAT71(v210._1_7_,v210[0]);
    *(&mut v219[2] as *mut [u8; 16]) = v25._0_16_;
    v321 = v216 + 1;
  }
// label_1061206c8:
  v219 = v277;
  v217 = v277;
  if v277 == v262 {
    /* kuna: unstructured goto to label_106121404 */ panic!("kuna: unstructured goto to label_106121404");
  }
  /* kuna: unstructured goto to label_1061206d8 */ panic!("kuna: unstructured goto to label_1061206d8");
// label_106121980:
  while v276 != 0 {
    while v250 == core::ptr::null_mut__ {
      v244 = &mut v217[1];
      v216 = *v217;
      v233 = &mut v233[-0x50];
      v250 = (CONCAT17(-(0 <= v216),CONCAT16(-(b'\0' <= (((v216 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v216 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v216 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v216 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v216 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v216 as u64) >> 8) as u8)),-(b'\0' <= (v216 as u8))))))))) & 0x8080808080808080) as *mut [u8; 16];
    }
    v223 = ((v250 as u64) >> 7 & 0xff00ff00ff00ff00) >> 8 | ((v250 as u64) >> 7 & 0xff00ff00ff00ff) << 8;
    v223 = (v223 & 0xffff0000ffff0000) >> 0x10 | (v223 & 0xffff0000ffff) << 0x10;
    if v233[-(((LZCOUNT(v223 >> 0x20 | v223 << 0x20) as u64) >> 3) as i32) as i64 * 10 + -1] != 0 {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v233[-(((LZCOUNT(v223 >> 0x20 | v223 << 0x20) as u64) >> 3) as i32) as i64 * 10 + -1]);
    }
    v250 = ((v250[-1] as i64 + 0xf) as u64 & v250 as u64) as *mut [u8; 16];
    v276 -= 1;
  }
// label_106121768:
  if (v234 != 0 && (v262 != core::ptr::null_mut__)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v219,v262,v239);
  }
  __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history6FileIdNtNtBS_6client15OpenFileRequestINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6retainNCNvB1v_21install_response_coresd_0EBS_(v259 + 0x370,v259 + 0x278);
  a0[3] = v295._0_8_;
  a0[4] = v295._8_8_;
  a0[9] = v319;
  a0[7] = v205;
  a0[8] = v318;
  v21._8_8_ = v320;
  v21._0_8_ = v206;
  *(&mut a0[10] as *mut [u8; 16]) = v21._0_16_;
  *a0 = v6;
  a0[1] = v8;
  a0[2] = v235;
  a0[5] = v296;
  a0[6] = v9;
  a0[0xc] = v321;
  a0[0xd] = v5 as i64;
  a0[0xe] = v7;
  a0[0xf] = v231;
  a0[0x10] = v232;
  a0[0x11] = v213 as i64;
  *((v259 + 0x10) as *mut i64) = *((v259 + 0x10) as *mut i64) + 1;
  v259 = *v202;
  *v202 = v259 + -1;
  LORelease();
// label_106121804:
  if v259 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v202);
  }
  v259 = *v201;
  *v201 = v259 + -1;
  LORelease();
  if v259 != 1 { // branch-flip
    v259 = *a2;
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v201);
    v259 = *a2;
  }
  if v259 != 0 {
    if 2 <= (a2[5] as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],a2[5] << 5,8);
    }
  }
  v259 = a2[0xe];
  v216 = a2[0xf];
  if v216 != 0 {
    v227 = (v259 + 0x60) as *mut u64;
    loop {
      if 2 <= (v227[-4] as u64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v227[-8],v227[-4] << 5,8);
      }
      if v227[-3] != 0 {
        (**((v227[-3] + 0x20) as *mut *mut *const ()))(*v227,v227[-2],v227[-1]);
      }
      v227 = &mut v227[0xf];
      v216 -= 1;
      if !(v216 != 0) {
        break;
      }
    }
  }
  if a2[0xd] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v259,a2[0xd] * 0x78,8);
    return;
  }
  return;
}