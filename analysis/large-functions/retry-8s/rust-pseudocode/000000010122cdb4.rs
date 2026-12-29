// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10122cdb4; symbol: __RNvMNtCs8hsSsqM5tuH_9delta_app13settings_toolNtB2_13AgentSettings16write_projection

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13settings_toolNtB2_13AgentSettings16write_projection(mut a0: *mut u64, mut a1: *mut (), mut a2: i64, mut a3: *mut [u8; 16], mut a4: *mut i64)
{
  let mut v1: *mut u16; // tmp
  let mut v2: *mut u64; // stack - 0x6b8 | x22
  let mut v3: u32; // stack - 0x204 | stack - 0x6dc | w8
  let mut v4: u8; // stack - 0x1e7 | stack - 0x6d8 | w8
  let mut v5: u8; // stack - 0x1f6 | stack - 0x6fc | w9
  let mut v6: u8; // stack - 0x1f5 | stack - 0x700 | w8
  let mut v7: u8; // stack - 0x1f4 | stack - 0x704 | w8
  let mut v8: u8; // stack - 0x330 | stack - 0x71c | w20 | w8
  let mut v9: u8; // stack - 0x14b | stack - 0x1f2 | stack - 0x690 | stack - 0x730 | w10 | w19 | w9
  let mut v10: u8; // stack - 0x14a | stack - 0x1f1 | stack - 0x680 | stack - 0x690 | stack - 0x734 | w11 | w20 | w8
  let mut v11: u8; // stack - 0x1f0 | stack - 0x738 | w12 | w9
  let mut v12: u8; // stack - 0x1f8 | stack - 0x73c | w13 | w8
  let mut v13: u8; // stack - 0x1f7 | stack - 0x6c0 | w9
  let mut v14: u8; // stack - 0x1ef | stack - 0x740 | w10 | w9
  let mut v15: u8; // stack - 0x1e8 | stack - 0x744 | w8
  let mut v16: u8; // stack - 0x14c | w23
  let mut v17: *mut u8; // tmp
  let mut v18: [u8; 16]; // q0 | q1 | stack - 0x3d0 | stack - 0x687 | stack - 0x688 | stack - 0x68f | stack - 0x690
  let mut v19: [u8; 16]; // d0 | q0 | q1 | stack - 0x168 | stack - 0x687 | stack - 0x688 | stack - 0x68f | stack - 0x690
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x67f | stack - 0x680 | stack - 0x687 | stack - 0x688
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x67f | stack - 0x680 | stack - 0x687 | stack - 0x688 | stack - 0xf0
  let mut v22: [u8; 16]; // d0 | q0 | stack - 0x67f | stack - 0x680 | stack - 0x687 | stack - 0x688 | stack - 0xe0
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x140 | stack - 0x1b8 | stack - 0x67f | stack - 0x680 | stack - 0x687 | stack - 0x688 | x21 | x8
  let mut v24: [u8; 16]; // d0 | q0 | stack - 0x120 | stack - 0x67f | stack - 0x680 | stack - 0x687 | stack - 0x688 | stack - 0x6b0 | x23 | x8
  let mut v25: [u8; 16]; // d0 | q0 | stack - 0x1d8 | stack - 0x400 | stack - 0x67f | stack - 0x680 | stack - 0x687 | stack - 0x688
  let mut v26: [u8; 16]; // q0 | stack - 0x668 | stack - 0x670 | stack - 0x6b0
  let mut v27: [u8; 16]; // q0 | stack - 0x400 | stack - 0x668 | stack - 0x670 | x1:x0
  let mut v28: [u8; 16]; // q0 | stack - 0x3e0 | stack - 0x668 | stack - 0x670
  let mut v29: [u8; 16]; // q0 | q2 | stack - 0x3b8
  let mut v30: [u8; 16]; // q0 | q4 | stack - 0x417 | stack - 0xb8
  let mut v31: [u8; 16]; // q3 | stack - 0x3f8
  let mut v32: [u8; 7]; // stack - 0x68f
  let mut v33: [u8; 7]; // stack - 0x67f | stack - 0x68f
  let mut v34: u8; // stack - 0x680 | stack - 0x690 | w19
  let mut v35: u64; // q0 | q1 | stack - 0x678
  let mut v36: *mut i64; // d0 | stack - 0x1e0 | stack - 0x3c0 | stack - 0x400 | stack - 0xc0 | x20 | x8
  let mut v37: *mut i64; // d0 | d1 | stack - 0x1e0 | stack - 0x3c0 | stack - 0x400 | stack - 0xc0
  let mut v38: *mut i64; // d0 | d1 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x3f0 | stack - 0xb0 | x19
  let mut v39: [u64; 2]; // stack - 0x228
  let mut v40: [u8; 16]; // d0 | q0 | q1 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x3b8 | stack - 0x3c0 | stack - 0x400 | x0 | x20 | x8
  let mut v41: bool; // tmpzr | w10 | zr
  let mut v42: *mut u64; // x0 | x10 | x12 | x20 | x26 | x27 | x28 | x8
  let mut v43: u64; // x0 | x12 | x2
  let mut v44: *mut (); // x0 | x1
  let mut v45: *mut (); // x1
  let mut v46: u8; // b0 | b1 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | stack - 0x1e9 | w24 | w8
  let mut v47: *mut *const (); // pc | x8
  let mut v48: i64; // x8
  let mut v49: *mut i64; // stack - 0x450 | x10 | x11 | x21 | x9
  let mut v50: *mut i64; // stack - 0x450 | x21 | x8 | x9
  let mut v51: u8; // b0 | d0 | h0 | s0 | w10
  let mut v52: *mut i64; // stack - 0x450 | x10 | x21 | x9
  let mut v53: *mut u64; // stack - 0x340 | x0 | x13 | x27
  let mut v54: u64; // x13
  let mut v55: u8; // stack - 0x1ea | stack - 0x418 | stack - 0x690 | stack - 0x6c8 | w11 | w19 | w8 | w9
  let mut v56: i64; // stack - 0x1d8 | stack - 0x680 | stack - 0x690 | x0 | x1 | x14 | x19 | x20 | x21 | x23 | x8 | x9
  let mut v57: i64; // stack - 0x688 | x0 | x10 | x19 | x20 | x23 | x8
  let mut v58: *mut i64; // q0 | q1 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x3a8 | stack - 0x3e8 | stack - 0x440 | stack - 0x6a0 | stack - 0xa8 | x19 | x4 | x8
  let mut v59: i64; // stack - 0x368 | stack - 0x378 | stack - 0x6c8 | stack - 0x710 | x0 | x1 | x20 | x22 | x23 | x8 | x9
  let mut v60: *mut (); // stack - 0x1b0 | stack - 0x380 | stack - 0x390 | stack - 0x698 | stack - 0x6c0 | x1 | x11 | x20 | x21 | x22
  let mut v61: *mut [u8; 16]; // x21 | x23
  let mut v62: *mut i64; // stack - 0x450 | stack - 0x6b8 | x10 | x20 | x21 | x23 | x9
  let mut v63: *mut (); // stack - 0x380 | stack - 0x390 | stack - 0x6c0 | x21 | x22 | x23 | x8
  let mut v64: i64; // d0 | stack - 0x368 | stack - 0x378 | stack - 0x710 | x0 | x11 | x19 | x20 | x22 | x23 | x9
  let mut v65: *mut [u8; 16]; // stack - 0x338 | stack - 0x348 | stack - 0x6d0 | stack - 0x718 | x0 | x19 | x21 | x22 | x23 | x3 | x8
  let mut v66: u64; // d0 | stack - 0x448 | x0 | x10 | x11 | x12 | x20 | x22 | x23 | x27 | x8
  let mut v67: u64; // stack - 0x6d8 | x0 | x10 | x11 | x19 | x22 | x27 | x8 | x9
  let mut v68: *mut [u8; 16]; // stack - 0x338 | stack - 0x348 | x21 | x22 | x23
  let mut v69: *mut i64; // d0 | d1 | stack - 0x130 | stack - 0x1d0 | stack - 0x280 | stack - 0x3b0 | stack - 0x3c0 | stack - 0x3f0 | stack - 0x750 | stack - 0xb0 | x0 | x19 | x20 | x23 | x24 | x8 | x9
  let mut v70: *mut u64; // x23
  let mut v71: *mut i64; // stack - 0x1c8 | x23 | x24
  let mut v72: *mut *mut i64; // stack - 0x1e0 | x25
  let mut v73: *mut u64; // x25
  let mut v74: u64; // stack - 0x198 | stack - 0x358 | x0 | x26
  let mut v75: *mut u64; // x24 | x26
  let mut v76: *mut u64; // stack - 0x340 | x0 | x13 | x27
  let mut v77: *mut u64; // x12 | x28
  let mut v78: u32; // s0 | stack - 0x150 | stack - 0x6b0
  let mut v79: i64; // q0 | x20 | x23
  let mut v80: i64; // d1
  let mut v81: u8; // h1
  let mut v82: u8; // s1
  let mut v83: u8; // s1
  let mut v84: u8; // d1
  let mut v85: u8; // d1
  let mut v86: u8; // d1
  let mut v87: u8; // d1
  let mut v88: i64; // q1
  let mut v89: u64; // d0 | d1 | d8 | d9 | stack - 0x200 | x0
  let mut v90: u64; // d0 | d9 | stack - 0x230 | stack - 0x6e8 | x8
  let mut v91: *mut i64; // stack - 0x3c0 | stack - 0x750 | x10 | x8
  let mut v92: *mut [u8; 16]; // stack - 0x350 | stack - 0x360 | stack - 0x718 | x22 | x8
  let mut v93: i64; // stack - 0x6f8 | x8
  let mut v94: i64; // stack - 0x6f0 | x8
  let mut v95: u64; // stack - 0x6e8 | x8 | x9
  let mut v96: i64; // stack - 0x370 | stack - 0x6b8 | x0 | x8 | x9
  let mut v97: [u8; 16]; // q0 | stack - 0x118 | stack - 0x6a8 | stack - 0x6b0 | x0 | x23 | x8
  let mut v98: [u8; 7]; // stack - 0x67f | stack - 0x68f
  let mut v99: u8; // stack - 0x688
  let mut v100: [u8; 7]; // stack - 0x687
  let mut v101: u8; // stack - 0x680 | stack - 0x690
  let mut v102: [u8; 7]; // stack - 0x67f | stack - 0x68f
  let mut v103: u64; // d1 | stack - 0x670
  let mut v104: u64; // q1 | stack - 0x668
  let mut v105: u64; // d0 | stack - 0x1e0 | stack - 0x4b0
  let mut v106: u64; // q0 | stack - 0x1d8 | stack - 0x4a8
  let mut v107: *mut i64; // d1 | stack - 0x1d0 | stack - 0x4a0
  let mut v108: *mut i64; // q1 | stack - 0x1c8 | stack - 0x498
  let mut v109: *mut i64; // d0 | stack - 0x1c0 | stack - 0x490
  let mut v110: u64; // q0 | stack - 0x1b8 | stack - 0x488
  let mut v111: u64; // d1 | stack - 0x1b0 | stack - 0x480
  let mut v112: u64; // q1 | stack - 0x1a8 | stack - 0x478
  let mut v113: u64; // d0 | stack - 0x1a0 | stack - 0x470
  let mut v114: u64; // q0 | stack - 0x198 | stack - 0x468
  let mut v115: u64; // d1 | stack - 0x190 | stack - 0x460
  let mut v116: u64; // q1 | stack - 0x188 | stack - 0x458
  let mut v117: *mut i64; // d0 | stack - 0x180 | stack - 0x450 | x9
  let mut v118: u64; // q0 | stack - 0x178 | stack - 0x448 | x8
  let mut v119: *mut i64; // d1 | stack - 0x170 | stack - 0x440 | x8
  let mut v120: u64; // q1 | stack - 0x168 | stack - 0x438
  let mut v121: u64; // d0 | stack - 0x160 | stack - 0x430
  let mut v122: u64; // q0 | stack - 0x158 | stack - 0x428
  let mut v123: u64; // stack - 0x420 | x8
  let mut v124: u8; // stack - 0x418 | stack - 0x690 | w19
  let mut v125: [u8; 15]; // stack - 0x417
  let mut v126: u8; // stack - 0x408
  let mut v127: [u8; 7]; // stack - 0x407
  let mut v128: *mut i64; // d0 | d1 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x3f0 | stack - 0xb0 | x8
  let mut v129: *mut i64; // q0 | q1 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x3e8 | stack - 0xa8
  let mut v130: [u8; 16]; // q0 | stack - 0x3e0
  let mut v131: [u8; 16]; // q1 | stack - 0x3d0
  let mut v132: u64; // q0 | stack - 0x138 | stack - 0x1d8 | stack - 0x3b8 | stack - 0x3f8 | stack - 0xb8
  let mut v133: *mut i64; // d0 | d1 | stack - 0x130 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x3f0 | stack - 0xb0 | x8
  let mut v134: *mut i64; // q0 | q1 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x3e8 | stack - 0xa8
  let mut v135: *mut i64; // d0 | stack - 0x1c0 | stack - 0x3a0 | stack - 0xa0
  let mut v136: i64; // q0 | stack - 0x110 | stack - 0x1b8 | stack - 0x398 | stack - 0x98 | x9
  let mut v137: *mut (); // d0 | d1 | stack - 0x1b0 | stack - 0x380 | stack - 0x390 | stack - 0x6c0 | stack - 0x90 | x21 | x22
  let mut v138: i64; // q0 | q1 | stack - 0x1a8 | stack - 0x388 | stack - 0x88
  let mut v139: *mut (); // stack - 0x380 | stack - 0x390 | stack - 0x6c0 | x21 | x22
  let mut v140: i64; // stack - 0x368 | stack - 0x378 | stack - 0x710 | x22 | x9
  let mut v141: i64; // stack - 0x370 | stack - 0x6b8 | x0 | x8 | x9
  let mut v142: i64; // stack - 0x368 | stack - 0x378 | stack - 0x710 | x22 | x9
  let mut v143: *mut [u8; 16]; // stack - 0x350 | stack - 0x360 | stack - 0x718 | x22 | x8
  let mut v144: u64; // stack - 0x358 | x0 | x26
  let mut v145: *mut [u8; 16]; // stack - 0x350 | stack - 0x360 | stack - 0x718 | x22 | x8
  let mut v146: *mut [u8; 16]; // stack - 0x338 | stack - 0x348 | x21 | x22 | x23
  let mut v147: *mut u64; // stack - 0x340 | x0 | x27
  let mut v148: *mut [u8; 16]; // stack - 0x338 | stack - 0x348 | x21 | x22 | x23
  let mut v149: u8; // stack - 0x330 | stack - 0x71c | w20 | w8
  let mut v150: u64; // d1 | stack - 0x328
  let mut v151: u64; // q1 | stack - 0x320
  let mut v152: u64; // d0 | stack - 0x318
  let mut v153: u64; // q0 | stack - 0x310 | stack - 0x678
  let mut v154: u64; // d1 | stack - 0x308 | stack - 0x670
  let mut v155: u64; // q1 | stack - 0x300 | stack - 0x668
  let mut v156: u64; // stack - 0x2f8 | stack - 0x6e8 | x8 | x9
  let mut v157: u64; // d0 | stack - 0x100 | stack - 0x2f0
  let mut v158: u64; // q0 | stack - 0x2e8 | stack - 0xf8
  let mut v159: i64; // stack - 0x2e0 | stack - 0x6f0 | x8
  let mut v160: u64; // d0 | stack - 0x2d8 | stack - 0xf0
  let mut v161: u64; // q0 | stack - 0x2d0 | stack - 0xe8
  let mut v162: i64; // stack - 0x2c8 | stack - 0x6f8 | x8
  let mut v163: u64; // d0 | stack - 0x2c0 | stack - 0xe0
  let mut v164: u64; // q0 | stack - 0x2b8 | stack - 0xd8
  let mut v165: *mut i64; // stack - 0x2b0 | stack - 0x3c0 | stack - 0x750 | x10 | x8
  let mut v166: [u8; 16]; // q0 | q1 | stack - 0x1e0 | stack - 0x2a8
  let mut v167: *mut i64; // d0 | stack - 0x1d0 | stack - 0x298
  let mut v168: *mut i64; // q0 | stack - 0x1c8 | stack - 0x290
  let mut v169: *mut i64; // stack - 0x1c0 | stack - 0x288 | x8
  let mut v170: *mut i64; // stack - 0x280 | stack - 0x3c0 | x20
  let mut v171: u64; // d0 | stack - 0x278 | stack - 0xd0
  let mut v172: u64; // q0 | stack - 0x270 | stack - 0xc8
  let mut v173: u8; // stack - 0x268
  let mut v174: u64; // d0 | stack - 0x260 | stack - 0x400
  let mut v175: u64; // q0 | stack - 0x258 | stack - 0x3f8
  let mut v176: *mut i64; // stack - 0x250 | stack - 0x3f0 | x8
  let mut v177: *mut i64; // d0 | stack - 0x248 | stack - 0xc0
  let mut v178: u64; // q0 | stack - 0x240 | stack - 0xb8
  let mut v179: *mut i64; // stack - 0x238 | stack - 0xb0 | x10
  let mut v180: u64; // d9 | stack - 0x230
  let mut v181: u64; // stack - 0x218
  let mut v182: u64; // stack - 0x210 | x8
  let mut v183: u32; // stack - 0x208 | w9
  let mut v184: u32; // stack - 0x204 | stack - 0x6dc | w8
  let mut v185: u64; // d8 | stack - 0x200
  let mut v186: u8; // stack - 0x1f8 | stack - 0x73c | w13 | w8
  let mut v187: u8; // stack - 0x1f7 | stack - 0x6c0 | w9
  let mut v188: u8; // stack - 0x1f6 | stack - 0x6fc | w9
  let mut v189: u8; // stack - 0x1f5 | stack - 0x700 | w8
  let mut v190: u8; // stack - 0x1f4 | stack - 0x704 | w8
  let mut v191: u8; // stack - 0x1f3
  let mut v192: u8; // stack - 0x1f2 | stack - 0x730 | w10 | w9
  let mut v193: u8; // stack - 0x1f1 | stack - 0x734 | w11 | w8
  let mut v194: u8; // stack - 0x1f0 | stack - 0x738 | w12 | w9
  let mut v195: u8; // stack - 0x1ef | stack - 0x740 | w10 | w9
  let mut v196: u32; // stack - 0x1ee | w8
  let mut v197: u8; // stack - 0x1ea | stack - 0x6c8 | w8
  let mut v198: u8; // stack - 0x1e9 | w24
  let mut v199: u8; // stack - 0x1e8 | stack - 0x744 | w8
  let mut v200: u8; // stack - 0x1e7 | stack - 0x6d8 | w8
  let mut v201: *mut i64; // d0 | d1 | q0 | q1 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x3e8 | stack - 0x3f0 | stack - 0xa8 | stack - 0xb0 | x24
  let mut v202: *mut i64; // d0 | q0 | q1 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x3a0 | stack - 0x3a8 | stack - 0x3e8 | stack - 0xa0 | stack - 0xa8 | x8
  let mut v203: [u8; 16]; // d1 | q0 | stack - 0x138 | stack - 0x1b8 | stack - 0x3e0
  let mut v204: [u8; 16]; // d0 | q1 | stack - 0x120 | stack - 0x1a8 | stack - 0x388 | stack - 0x3d0 | stack - 0x88 | x9
  let mut v205: u64; // q0 | stack - 0x198 | x26
  let mut v206: u64; // d0 | d1 | stack - 0x190 | stack - 0x400
  let mut v207: u64; // q0 | q1 | stack - 0x188 | stack - 0x3f8
  let mut v208: *mut i64; // d0 | d1 | stack - 0x180 | stack - 0xc0
  let mut v209: u64; // q0 | q1 | stack - 0x178 | stack - 0xb8
  let mut v210: *mut i64; // d1 | stack - 0x170 | stack - 0xb0 | x9
  let mut v211: u64; // q0 | stack - 0x158 | x10
  let mut v212: u32; // s0 | stack - 0x150 | stack - 0x6b0
  let mut v213: u8; // stack - 0x14c | w23
  let mut v214: u8; // stack - 0x14b | w19
  let mut v215: u8; // stack - 0x14a | w20
  let mut v216: u8; // stack - 0x149
  let mut v217: *mut i64; // stack - 0x130 | x19 | x8
  let mut v218: i64; // stack - 0x110 | x8 | x9
  let mut v219: [u8; 16]; // d0 | q0 | stack - 0x3b8 | stack - 0xd0
  let mut v220: u64; // q0 | q1 | stack - 0x1d8 | stack - 0x3b8 | stack - 0x3f8 | stack - 0xb8
  let mut v221: *mut i64; // d0 | d1 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x3f0 | stack - 0xb0 | x10 | x9
  let mut v222: *mut i64; // q0 | q1 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x3e8 | stack - 0xa8
  let mut v223: *mut i64; // d0 | stack - 0x1c0 | stack - 0x3a0 | stack - 0xa0
  let mut v224: i64; // q0 | stack - 0x1b8 | stack - 0x398 | stack - 0x98
  let mut v225: *mut (); // d0 | d1 | stack - 0x1b0 | stack - 0x390 | stack - 0x90
  let mut v226: i64; // q0 | q1 | stack - 0x1a8 | stack - 0x388 | stack - 0x88
  
  v55 = a3[0x1d][6];
  v4 = a3[0x1d][9];
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v23,a3);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v24,&mut a3[1][8]);
  v3 = *(&mut a3[0x1b][0xc] as *mut u32);
  v89 = *(a3[0x1c] as *mut u64);
  if *(&mut a3[0xc][8] as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a3[0xc][8]);
    v95 = CONCAT71(v98,v34);
    v20._1_7_ = v100;
    v20[0] = v99;
    v20[8] = v101;
    v20._9_7_ = v102;
    v94 = *(a3[0xe] as *mut i64);
    v90 = v95;
    if v94 != -1 {
      /* kuna: unstructured goto to label_10122ce5c */ panic!("kuna: unstructured goto to label_10122ce5c");
    }
// label_10122ceb4:
    v93 = *(&mut a3[0xf][8] as *mut i64);
    if v93 != -1 {
      /* kuna: unstructured goto to label_10122ce84 */ panic!("kuna: unstructured goto to label_10122ce84");
    }
  }
  else {
    v94 = *(a3[0xe] as *mut i64);
    v95 = 0xffffffffffffffff;
    v90 = 0xffffffffffffffff;
    if v94 == -1 {
      /* kuna: unstructured goto to label_10122ceb4 */ panic!("kuna: unstructured goto to label_10122ceb4");
    }
// label_10122ce5c:
    v95 = v90;
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a3[0xe]);
    v94 = CONCAT71(v98,v34);
    v21._1_7_ = v100;
    v21[0] = v99;
    v21[8] = v101;
    v21._9_7_ = v102;
    v93 = *(&mut a3[0xf][8] as *mut i64);
    if v93 != -1 {
// label_10122ce84:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a3[0xf][8]);
      v93 = CONCAT71(v98,v34);
      v22._1_7_ = v100;
      v22[0] = v99;
      v22[8] = v101;
      v22._9_7_ = v102;
    }
  }
  v5 = a3[0x1c][10];
  v6 = a3[0x1c][0xb];
  v7 = a3[0x1c][0xc];
  v60 = *(a3[4] as *mut *mut ());
  if v60 != core::ptr::null_mut__ { // branch-flip
    v59 = *(&mut a3[3][8] as *mut i64);
    v72 = (v60 as i64 * 0x30) as *mut *mut i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v97._0_8_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v72,8) as i64;
    if v97._0_8_ != core::ptr::null_mut__ {
      v56 = 0;
      v63 = v60;
      loop {
        if v72 as i64 - v56 == 0 {
          break;
        }
        v63 = (v63 as i64 + -1) as *mut ();
        v57 = v59 + 0x30;
        v42 = (v97._0_8_ as i64 + v56) as *mut u64;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v59);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,v59 + 0x18);
        *v42 = CONCAT71(v98,v34);
        v42[1] = CONCAT71(v100,v99);
        v42[2] = CONCAT71(v102,v101);
        v42[3] = v35;
        v26._8_8_ = v104;
        v26._0_8_ = v103;
        *(&mut v42[4] as *mut [u8; 16]) = v26._0_16_;
        v56 += 0x30;
        v59 = v57;
        if !(v63 != core::ptr::null_mut__) {
          break;
        }
      }
      v59 = *(&mut a3[5][8] as *mut i64);
      /* kuna: unstructured goto to label_10122cf80 */ panic!("kuna: unstructured goto to label_10122cf80");
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v72); // crossjump-dupe
  }
  else {
    v97._0_8_ = 0x8 as *mut u64;
    v59 = *(&mut a3[5][8] as *mut i64);
// label_10122cf80:
    if v59 == 0 {
      v96 = 8;
      v65 = *(a3[7] as *mut *mut [u8; 16]);
      v92 = v65;
      if v65 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10122d204 */ panic!("kuna: unstructured goto to label_10122d204");
      }
// label_10122d010:
      v56 = *(&mut a3[6][8] as *mut i64);
      v76 = (v92 as i64 * 0x30) as *mut u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v74 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v76,8);
      if v74 == 0 {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v76); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v57 = 0;
      v65 = v92;
      loop {
        if v76 as i64 - v57 == 0 {
          break;
        }
        v65 = &mut v65[-1][0xf] as *mut [u8; 16];
        v64 = v56 + 0x30;
        v77 = (v74 + v57) as *mut u64;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v56);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,v56 + 0x18);
        *v77 = CONCAT71(v98,v34);
        v77[1] = CONCAT71(v100,v99);
        v77[2] = CONCAT71(v102,v101);
        v77[3] = v35;
        v28._8_8_ = v104;
        v28._0_8_ = v103;
        *(&mut v77[4] as *mut [u8; 16]) = v28._0_16_;
        v57 += 0x30;
        v56 = v64;
        if !(v65 != core::ptr::null_mut__) {
          break;
        }
      }
      v68 = *(&mut a3[8][8] as *mut *mut [u8; 16]);
      if v68 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10122d094 */ panic!("kuna: unstructured goto to label_10122d094");
      }
// label_10122d210:
      v76 = 0x8 as *mut u64;
      v8 = a3[9][0];
      v56 = *(a3[0xc] as *mut i64);
// label_10122d10c:
      if v56 != 0 { // branch-flip
        if *(a3[0xb] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122e2dc */ panic!("kuna: unstructured goto to label_10122e2dc");
        }
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringIBW_B28_NtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleSettingsENtNtBe_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v35,*(a3[0xb] as *mut i64),*(&mut a3[0xb][8] as *mut u64));
        v56 = *(&mut a3[10][8] as *mut i64);
        v9 = v34;
        v32 = v98;
      }
      else {
        v35 = 0;
        v104 = 0;
        v56 = *(&mut a3[10][8] as *mut i64);
        v9 = v34;
        v32 = v98;
      }
      v34 = v56 as u8; // branch-flip
      v10 = v34;
      v98 = ((v56 as u64) >> 8) as [u8; 7];
      v33 = v98;
      if v56 != 0 {
        v69 = *(a3[10] as *mut *mut i64);
        v77 = (v56 * 0x18) as *mut u64;
        v34 = v9;
        v98 = v32;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v77,8);
        if v57 == 0 {
          /* kuna: unstructured goto to label_10122e340 */ panic!("kuna: unstructured goto to label_10122e340");
        }
        v65 = core::ptr::null_mut__;
        loop {
          if v77 as i64 - v65 as i64 == 0 {
            break;
          }
          v56 -= 1;
          v71 = &mut v69[3];
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,v69);
          v29._8_8_ = v132;
          v29._0_8_ = v36 as u64;
          *(&mut (*v65)[v57] as *mut [u8; 16]) = v29._0_16_;
          *((&mut (*v65)[v57] as *mut [u8; 16])[1] as *mut *mut i64) = v133;
          v65 = &mut v65[1][8] as *mut [u8; 16];
          v69 = v71;
          if !(v56 != 0) {
            break;
          }
        }
        v100 = ((v57 as u64) >> 8) as [u8; 7];
        v99 = v57 as u8;
        v72 = ((a3[0x1c][0xd] as u8) as u64) as *mut *mut i64;
        if *(a3[0x17] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122d254 */ panic!("kuna: unstructured goto to label_10122d254");
        }
// label_10122d1c4:
        v34 = v10;
        v98 = v33;
        v101 = v10;
        v102 = v33;
        if *(a3[0x16] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122e2dc */ panic!("kuna: unstructured goto to label_10122e2dc");
        }
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v25,*(a3[0x16] as *mut i64),*(&mut a3[0x16][8] as *mut u64));
      }
      else {
        v100 = 0;
        v99 = 8;
        v72 = ((a3[0x1c][0xd] as u8) as u64) as *mut *mut i64;
        if *(a3[0x17] as *mut i64) != 0 {
          /* kuna: unstructured goto to label_10122d1c4 */ panic!("kuna: unstructured goto to label_10122d1c4");
        }
// label_10122d254:
        v31._8_8_ = 0;
        v31._0_8_ = v25._8_8_;
        v25._0_16_ = v31._0_16_ << 0x40;
        v128 = core::ptr::null_mut__;
        v34 = v10;
        v98 = v33;
        v101 = v10;
        v102 = v33;
      }
      v9 = a3[0x1c][0xe];
      v10 = a3[0x1c][0xf];
      v11 = a3[0x1d][0];
      v12 = a3[0x1c][8];
      v13 = a3[0x1c][9];
      v46 = a3[0x1d][7];
      v71 = (v46 as u64) as *mut i64;
      if *(&mut a3[0x18][8] as *mut i64) != 0 { // branch-flip
        if *(&mut a3[0x17][8] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122e2dc */ panic!("kuna: unstructured goto to label_10122e2dc");
        }
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsNtNtBe_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v37,*(&mut a3[0x17][8] as *mut i64),*(a3[0x18] as *mut u64));
      }
      else {
        v37 = core::ptr::null_mut__;
        v221 = core::ptr::null_mut__;
      }
      v14 = a3[0x1d][1];
      v15 = a3[0x1d][8];
      v90 = *(a3[0x19] as *mut u64);
      if *(a3[0x11] as *mut i64) != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,&mut a3[0x11]);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,&mut a3[0x12][8]);
        v91 = v36;
        v40._8_8_ = v133 as u64;
        v40._0_8_ = v132;
        v69 = v91;
        if *(a3[0x14] as *mut i64) != -1 {
          /* kuna: unstructured goto to label_10122d308 */ panic!("kuna: unstructured goto to label_10122d308");
        }
// label_10122d358:
        v69 = 0xffffffffffffffff as *mut i64;
        v77 = ((a3[0x15][8] as u8) as u64) as *mut u64;
        if *(&mut a3[0x1a][8] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122d368 */ panic!("kuna: unstructured goto to label_10122d368");
        }
// label_10122d32c:
        v65 = v68;
        if *(&mut a3[0x19][8] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122e2dc */ panic!("kuna: unstructured goto to label_10122e2dc");
        }
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsNtNtBe_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v39,*(&mut a3[0x19][8] as *mut i64),*(a3[0x1a] as *mut u64));
      }
      else {
        v91 = 0xffffffffffffffff as *mut i64;
        v69 = 0xffffffffffffffff as *mut i64;
        if *(a3[0x14] as *mut i64) == -1 {
          /* kuna: unstructured goto to label_10122d358 */ panic!("kuna: unstructured goto to label_10122d358");
        }
// label_10122d308:
        v91 = v69;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,&mut a3[0x14]);
        v219._8_8_ = v133 as u64;
        v219._0_8_ = v132;
        v77 = ((a3[0x15][8] as u8) as u64) as *mut u64;
        v69 = v36;
        if *(&mut a3[0x1a][8] as *mut i64) != 0 {
          /* kuna: unstructured goto to label_10122d32c */ panic!("kuna: unstructured goto to label_10122d32c");
        }
// label_10122d368:
        v39[0] = 0;
        v181 = 0;
      }
      v133 = v217;
      v136 = v218;
      v156 = v95;
      v159 = v94;
      v162 = v93;
      v138 = v97._0_8_ as i64;
      v134 = v24._0_8_ as *mut i64;
      v135 = v24._8_8_ as *mut i64;
      v160 = v21._0_8_;
      v161 = v21._8_8_;
      v152 = CONCAT71(v102,v101);
      v154 = v103;
      v155 = v104;
      v150 = CONCAT71(v98,v34);
      v151 = CONCAT71(v100,v99);
      v153 = v35;
      v191 = SUB81(v72,0);
      v183 = *(&mut a3[0x1b][8] as *mut u32);
      v182 = *(a3[0x1b] as *mut u64);
      v177 = v37;
      v178 = v220;
      v176 = v128;
      v179 = v221;
      v166._0_16_ = v40._0_16_;
      v167 = v38;
      v168 = v201;
      v165 = v91;
      v169 = v202;
      v36 = v23._0_8_ as *mut i64;
      v132 = v23._8_8_;
      v157 = v20._0_8_;
      v158 = v20._8_8_;
      v163 = v22._0_8_;
      v164 = v22._8_8_;
      v174 = v25._0_8_;
      v175 = v25._8_8_;
      v171 = v219._0_8_;
      v172 = v219._8_8_;
      v173 = SUB81(v77,0);
      v196 = *(&mut a3[0x1d][2] as *mut u32);
      v78 = *(a3[0x27] as *mut u32);
      v97._0_16_ = ZEXT416(v78);
      v16 = a3[0x27][4];
      v9 = a3[0x27][5];
      v10 = a3[0x27][6];
      v65 = a3;
      v137 = v60;
      v139 = v60;
      v140 = v59;
      v141 = v96;
      v142 = v59;
      v143 = v92;
      v144 = v74;
      v145 = v92;
      v146 = v68;
      v147 = v76;
      v148 = v68;
      v149 = v8;
      v170 = v69;
      v180 = v90;
      v184 = v3;
      v185 = v89;
      v186 = v12;
      v187 = v13;
      v188 = v5;
      v189 = v6;
      v190 = v7;
      v192 = v9;
      v193 = v10;
      v194 = v11;
      v195 = v14;
      v197 = v55;
      v198 = v46;
      v199 = v15;
      v200 = v4;
      if *(&mut a3[0x1f][8] as *mut i64) != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a3[0x1f][8]);
        v71 = CONCAT71(v98,v34) as *mut i64;
        v23._1_7_ = v100;
        v23[0] = v99;
        v23[8] = v101;
        v23._9_7_ = v102;
        if *(a3[0x21] as *mut i64) != -1 {
          /* kuna: unstructured goto to label_10122d540 */ panic!("kuna: unstructured goto to label_10122d540");
        }
// label_10122d5d4:
        v60 = 0xffffffffffffffff as *mut ();
        if *(&mut a3[0x22][8] as *mut i64) == -1 {
          /* kuna: unstructured goto to label_10122d5e4 */ panic!("kuna: unstructured goto to label_10122d5e4");
        }
// label_10122d564:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a3[0x22][8]);
        v74 = CONCAT71(v98,v34);
        v25._1_7_ = v100;
        v25[0] = v99;
        v25[8] = v101;
        v25._9_7_ = v102;
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v40,&mut a3[0x1e]);
        if *(a3[0x25] as *mut i64) != 0 {
          /* kuna: unstructured goto to label_10122d590 */ panic!("kuna: unstructured goto to label_10122d590");
        }
// label_10122d5fc:
        v37 = core::ptr::null_mut__;
        v221 = core::ptr::null_mut__;
        v59 = *(&mut a3[0x26][8] as *mut i64);
      }
      else {
        v71 = 0xffffffffffffffff as *mut i64;
        if *(a3[0x21] as *mut i64) == -1 {
          /* kuna: unstructured goto to label_10122d5d4 */ panic!("kuna: unstructured goto to label_10122d5d4");
        }
// label_10122d540:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut a3[0x21]);
        v60 = CONCAT71(v98,v34) as *mut ();
        v24._1_7_ = v100;
        v24[0] = v99;
        v24[8] = v101;
        v24._9_7_ = v102;
        if *(&mut a3[0x22][8] as *mut i64) != -1 {
          /* kuna: unstructured goto to label_10122d564 */ panic!("kuna: unstructured goto to label_10122d564");
        }
// label_10122d5e4:
        v74 = 0xffffffffffffffff;
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v40,&mut a3[0x1e]);
        if *(a3[0x25] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122d5fc */ panic!("kuna: unstructured goto to label_10122d5fc");
        }
// label_10122d590:
        if *(a3[0x24] as *mut i64) == 0 {
          /* kuna: unstructured goto to label_10122e2dc */ panic!("kuna: unstructured goto to label_10122e2dc");
        }
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsNtNtBe_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v37,*(a3[0x24] as *mut i64),*(&mut a3[0x24][8] as *mut u64));
        v59 = *(&mut a3[0x26][8] as *mut i64);
      }
      if v59 != 0 { // branch-flip
        if *(&mut a3[0x25][8] as *mut i64) == 0 {
// label_10122e2dc:
          a1 = v60;
          v69 = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c888) as *mut i64;
          v26._0_16_ = v97._0_16_;
          /* kuna: unstructured goto to label_10122e2e8 */ panic!("kuna: unstructured goto to label_10122e2e8");
        }
        __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v34,*(&mut a3[0x25][8] as *mut i64),*(a3[0x26] as *mut u64));
      }
      else {
        v98 = 0;
        v34 = 0;
        v102 = 0;
        v101 = 0;
      }
      v72 = &mut v37;
      v202 = v23._0_8_ as *mut i64;
      v204._0_16_ = v24._0_16_;
      v203._8_8_ = v60 as u64;
      v203._0_8_ = v23._8_8_;
      v206 = v25._0_8_;
      v207 = v25._8_8_;
      v208 = v37;
      v209 = v220;
      v19._1_7_ = v98;
      v19[0] = v34;
      v19[8] = v99;
      v19._9_7_ = v100;
      v211 = CONCAT71(v102,v101);
      v210 = v221;
      v201 = v71;
      v205 = v74;
      v212 = v78;
      v213 = v16;
      v214 = v9;
      v215 = v10;
      if a3[0x27][8] != 0xff {
        if a3[0x27][8] == 0x19 {
          /* kuna: unstructured goto to label_10122e2f0 */ panic!("kuna: unstructured goto to label_10122e2f0");
        }
        v98 = ((*(&mut a3[0x27][8] as *mut u64) as u64) >> 8) as [u8; 7];
        v34 = *(&mut a3[0x27][8] as *mut u64) as u8;
        v100 = ((*(a3[0x28] as *mut u64) as u64) >> 8) as [u8; 7];
        v99 = *(a3[0x28] as *mut u64) as u8;
        v102 = ((*(&mut a3[0x28][8] as *mut u64) as u64) >> 8) as [u8; 7];
        v101 = *(&mut a3[0x28][8] as *mut u64) as u8;
        /* kuna: unstructured goto to label_10122d6b4 */ panic!("kuna: unstructured goto to label_10122d6b4");
      }
      v60 = a1;
      v55 = 0xff;
// label_10122d6c8:
      memcpy(&mut v34,&mut v36,0x1e0);
      v117 = v208;
      v118 = v209;
      v119 = v210;
      v120 = v19._0_8_;
      v121 = v19._8_8_;
      v122 = v211;
      v123 = CONCAT17(v216,CONCAT16(v215,CONCAT15(v214,CONCAT14(v213,v212))));
      v109 = v202;
      v110 = v203._0_8_;
      v111 = v203._8_8_;
      v112 = v204._0_8_;
      v113 = v204._8_8_;
      v114 = v205;
      v115 = v206;
      v116 = v207;
      v105 = v40._0_8_;
      v106 = v40._8_8_;
      v107 = v38;
      v108 = v201;
      v30._8_8_ = v220;
      v30._0_8_ = v37 as u64;
      v125._0_15_ = SUB1615(v30._0_16_,0);
      v127 = ((*((v72 as i64 + 0xf) as *mut u64) as u64) >> 8) as [u8; 7];
      v126 = *((v72 as i64 + 0xf) as *mut u64) as u8;
      v23._0_16_ = ZEXT816(8) << 0x40;
      v217 = core::ptr::null_mut__;
      v53 = v76;
      v42 = v77;
      v124 = v55;
      if a2 != 0 {
        v63 = (v60 as i64 + a2 * 0x50) as *mut ();
// label_10122d790:
        __RNvMNtCs8hsSsqM5tuH_9delta_app13settings_toolNtB2_13AgentSettings8segments(v24,*((v60 as i64 + 0x30) as *mut u64),*((v60 as i64 + 0x38) as *mut u64));
        if v218 == 0 {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,0xffffffffffffffff,0,0x1095850e0);
          /* kuna: unstructured goto to label_10122e294 */ panic!("kuna: unstructured goto to label_10122e294");
        }
        v97._0_8_ = v24._8_8_ as *mut u64;
        v26._0_16_ = v97._0_16_;
        v97._0_8_ = v24._8_8_ as *mut u64;
        v2 = (v24._8_8_ + (v218 + -1) * 2 * 8) as *mut u64;
        v58 = a4;
        if v218 + -1 != 0 {
          v70 = v24._8_8_ as *mut u64;
          loop {
            v76 = v53;
            if *v58 < 0 {
              /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
            }
            v72 = *v70 as *mut *mut i64;
            v74 = v70[1];
            v71 = v58[2] as *mut i64;
            if v71 != 0x1 as *mut i64 {
              if v71 != core::ptr::null_mut__ {
                v43 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathECs8hsSsqM5tuH_9delta_app(&mut v58[7],v72,v74);
                v59 = 0;
                v56 = v58[1];
                v42 = v58[3] as *mut u64;
                v67 = v58[4];
                v46 = (v43 >> 0x39) as u8;
                v89 = *((v42 as i64 + ((v43 & v67) as *mut u64) as i64) as *mut u64);
                v66 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v89 as u64) >> 8) as u8 == v46),-(v89 as u8 == v46))))))));
                v53 = (v43 & v67) as *mut u64;
                loop {
                  v66 &= 0x8080808080808080;
                  if v66 != 0 {
                    loop {
                      v43 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
                      v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                      v69 = v42[0xffffffffffffffff - (v53 as i64 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v67)] as *mut i64;
                      if v71 <= v69 {
                        /* kuna: unstructured goto to label_10122e320 */ panic!("kuna: unstructured goto to label_10122e320");
                      }
                      v57 = v56 + v69 as i64 * 0x68;
                      v77 = v42;
                      if (v74 == *((v57 + 0x10) as *mut u64) && (v44 = *((v57 + 8) as *mut *mut ()), memcmp(v72,v44,v74) == 0)) {
                        if v71 > v69 {
                          /* kuna: unstructured goto to label_10122d914 */ panic!("kuna: unstructured goto to label_10122d914");
                        }
                        /* kuna: unstructured goto to label_10122e30c */ panic!("kuna: unstructured goto to label_10122e30c");
                      }
                      v66 = v66 - 1 & v66;
                      v76 = v53;
                      if !(v66 != 0) {
                        break;
                      }
                    }
                  }
                  if NEON_umaxv(CONCAT17(-(((v89 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v89 as u64) >> 8) as u8 == 0xff),-(v89 as u8 == 0xff)))))))),1) & 1 != 0 {
                    break;
                  }
                  v59 += 8;
                  v53 = (v53 as i64 + v59 & v67) as *mut u64;
                  v89 = *((v42 as i64 + v53 as i64) as *mut u64);
                  v66 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v89 as u64) >> 8) as u8 == v46),-(v89 as u8 == v46))))))));
                }
              }
              /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
            }
            v56 = v58[1];
            if (v74 != *((v56 + 0x10) as *mut u64) || (v44 = *((v56 + 8) as *mut *mut ()), memcmp(v72,v44,v74) != 0)) {
              /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
            }
            v69 = core::ptr::null_mut__;
// label_10122d914:
            v70 = &mut v70[2];
            v58 = (v56 + v69 as i64 * 0x68 + 0x18) as *mut i64;
            if !(v70 != v2) {
              break;
            }
          }
        }
        v76 = v53;
        if (0 <= *v58 && (v71 = v58[2] as *mut i64, v71 != core::ptr::null_mut__)) {
          v72 = *v2 as *mut *mut i64;
          v74 = v2[1];
          v62 = (v71 as i64 - 1) as *mut i64;
          if v62 != core::ptr::null_mut__ {
            v67 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathECs8hsSsqM5tuH_9delta_app(&mut v58[7],v72,v74);
            v59 = 0;
            a1 = v58[1] as *mut ();
            v56 = v58[3];
            v76 = v58[4] as *mut u64;
            v46 = (v67 >> 0x39) as u8;
            v67 &= v76 as u64;
            v89 = *((v56 + v67) as *mut u64);
            v66 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v89 as u64) >> 8) as u8 == v46),-(v89 as u8 == v46))))))));
            loop {
              v66 &= 0x8080808080808080;
              if v66 != 0 {
                loop {
                  v43 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
                  v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                  v77 = (v67 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v76 as u64) as *mut u64;
                  v65 = (v56 + v77 as i64 * -8) as *mut [u8; 16];
                  v69 = *(&mut v65[-1][8] as *mut *mut i64);
                  if v71 <= v69 {
                    /* kuna: unstructured goto to label_10122e34c */ panic!("kuna: unstructured goto to label_10122e34c");
                  }
                  if (v74 == *((a1 as i64 + v69 as i64 * 0x68 + 0x10) as *mut u64) && (v44 = *((a1 as i64 + v69 as i64 * 0x68 + 8) as *mut *mut ()), memcmp(v72,v44,v74) == 0)) {
                    v42 = (v56 + (&mut v77[-1] as u64 & v76 as u64)) as *mut u64;
                    v89 = *v42;
                    v90 = *((v56 + v77 as i64) as *mut u64);
                    v66 = CONCAT17(-(((v90 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v90 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v90 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v90 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v90 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v90 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v90 as u64) >> 8) as u8 == 0xff),-(v90 as u8 == 0xff))))))));
                    v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
                    v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
                    v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
                    v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
                    v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
                    if 8 <= ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v89 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v89 as u64) >> 8) as u8 == 0xff),-(v89 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
                      v55 = 0x80;
                    }
                    else {
                      v58[5] = v58[5] + 1;
                      v55 = 0xff;
                    }
                    *((v56 + v77 as i64) as *mut u8) = v55;
                    *(&mut v42[1] as *mut u8) = v55;
                    v58[6] = v58[6] + -1;
                    v69 = *(&mut v65[-1][8] as *mut *mut i64);
                    if v71 <= v69 {
                      /* kuna: unstructured goto to label_10122e2e8 */ panic!("kuna: unstructured goto to label_10122e2e8");
                    }
                    v49 = (a1 as i64 + v69 as i64 * 0x68) as *mut i64;
                    v59 = *v49;
                    v71 = v49[1] as *mut i64;
                    v72 = v49[3] as *mut *mut i64;
                    v36 = *(*(&mut v49[4] as *mut [u8; 16]) as *mut *mut i64);
                    v132 = v49[5];
                    v27._0_16_ = *(&mut v49[4] as *mut [u8; 16]);
                    v133 = v49[6] as *mut i64;
                    v134 = v49[7] as *mut i64;
                    v135 = *(*(&mut v49[8] as *mut [u8; 16]) as *mut *mut i64);
                    v136 = v49[9];
                    v28._0_16_ = *(&mut v49[8] as *mut [u8; 16]);
                    v137 = *(*(&mut v49[10] as *mut [u8; 16]) as *mut *mut ());
                    v138 = v49[0xb];
                    v18._0_16_ = *(&mut v49[10] as *mut [u8; 16]);
                    v50 = (a1 as i64 + v62 as i64 * 0x68) as *mut i64;
                    v57 = v50[0xc];
                    v80 = *v50;
                    v88 = v50[1];
                    v64 = v50[2];
                    v79 = v50[3];
                    v31._0_16_ = *(&mut v50[8] as *mut [u8; 16]);
                    v29._0_16_ = *(&mut v50[10] as *mut [u8; 16]);
                    v30._0_16_ = *(&mut v50[6] as *mut [u8; 16]);
                    *(&mut v49[4] as *mut [u8; 16]) = *(&mut v50[4] as *mut [u8; 16]);
                    *(&mut v49[6] as *mut [u8; 16]) = v30._0_16_;
                    *(&mut v49[8] as *mut [u8; 16]) = v31._0_16_;
                    *(&mut v49[10] as *mut [u8; 16]) = v29._0_16_;
                    *v49 = v80;
                    v49[1] = v88;
                    v49[2] = v64;
                    v49[3] = v79;
                    v49[0xc] = v57;
                    v58[2] = v62 as i64;
                    if v62 <= v69 {
                      /* kuna: unstructured goto to label_10122dc60 */ panic!("kuna: unstructured goto to label_10122dc60");
                    }
                    v57 = 0;
                    v51 = ((v49[0xc] as u64) >> 0x39) as u8;
                    v67 = v49[0xc] & v76 as u64;
                    v17 = (v56 + v67) as *mut u8;
                    v46 = *v17;
                    v81 = v17[1];
                    v82 = v17[2];
                    v83 = v17[3];
                    v84 = v17[4];
                    v85 = v17[5];
                    v86 = v17[6];
                    v87 = v17[7];
                    v66 = CONCAT17(-(v87 == v51),CONCAT16(-(v86 == v51),CONCAT15(-(v85 == v51),CONCAT14(-(v84 == v51),CONCAT13(-(v83 == v51),CONCAT12(-(v82 == v51),CONCAT11(-(v81 == v51),-(v46 == v51)))))))) & 0x8080808080808080;
                    /* kuna: unstructured goto to label_10122dbf8 */ panic!("kuna: unstructured goto to label_10122dbf8");
                  }
                  v66 = v66 - 1 & v66;
                  if !(v66 != 0) {
                    break;
                  }
                }
              }
              if NEON_umaxv(CONCAT17(-(((v89 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v89 as u64) >> 8) as u8 == 0xff),-(v89 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v59 += 8;
              v67 = v67 + v59 & v76 as u64;
              v89 = *((v56 + v67) as *mut u64);
              v66 = CONCAT17(-(((v89 as u64) >> 0x38) as u8 == v46),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == v46),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == v46),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == v46),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == v46),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == v46),CONCAT11(-(((v89 as u64) >> 8) as u8 == v46),-(v89 as u8 == v46))))))));
            }
            /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
          }
          v69 = v58[1] as *mut i64;
          if v74 != v69[2] {
            /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
          }
          v71 = v69[1] as *mut i64;
          if memcmp(v72,v71,v74) != 0 {
            /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
          }
          v56 = 0;
          v58[2] = 0;
          v66 = v69[0xc];
          v59 = *v69;
          v72 = v69[3] as *mut *mut i64;
          v65 = &mut v69[4] as *mut [u8; 16];
          v36 = *(*v65 as *mut *mut i64);
          v132 = v69[5];
          v27._0_16_ = *v65;
          v40._0_16_ = *v65;
          v133 = v69[6] as *mut i64;
          v134 = v69[7] as *mut i64;
          v135 = *(*(&mut v69[8] as *mut [u8; 16]) as *mut *mut i64);
          v136 = *(*(&mut v69[9] as *mut [u8; 16]) as *mut i64);
          v28._0_16_ = *(&mut v69[8] as *mut [u8; 16]);
          v137 = *(*(&mut v69[10] as *mut [u8; 16]) as *mut *mut ());
          v203._0_16_ = *(&mut v69[9] as *mut [u8; 16]);
          v138 = v69[0xb];
          v18._0_16_ = *(&mut v69[10] as *mut [u8; 16]);
          v46 = (v66 >> 0x39) as u8;
          v57 = v58[3];
          v67 = v58[4];
          loop {
            v66 &= v67;
            v89 = *((v57 + v66) as *mut u64);
            v81 = ((v89 as u64) >> 8) as u8;
            v82 = ((v89 as u64) >> 0x10) as u8;
            v83 = ((v89 as u64) >> 0x18) as u8;
            v84 = ((v89 as u64) >> 0x20) as u8;
            v85 = ((v89 as u64) >> 0x28) as u8;
            v86 = ((v89 as u64) >> 0x30) as u8;
            v87 = ((v89 as u64) >> 0x38) as u8;
            v43 = CONCAT17(-(v87 == v46),CONCAT16(-(v86 == v46),CONCAT15(-(v85 == v46),CONCAT14(-(v84 == v46),CONCAT13(-(v83 == v46),CONCAT12(-(v82 == v46),CONCAT11(-(v81 == v46),-(v89 as u8 == v46)))))))) & 0x8080808080808080;
            while v43 != 0 {
              v54 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v54 = v66 + ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) & v67;
              if *((v57 + v54 * -8 + -8) as *mut i64) == 0 {
                v56 = ((v54 << 3) as i64) >> 3;
                v42 = (v57 + (v56 - 8 & v67)) as *mut u64;
                v89 = *v42;
                v90 = *((v57 + v56) as *mut u64);
                v66 = CONCAT17(-(((v90 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v90 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v90 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v90 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v90 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v90 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v90 as u64) >> 8) as u8 == 0xff),-(v90 as u8 == 0xff))))))));
                v66 = (v66 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v66 & 0x5555555555555555) << 1;
                v66 = (v66 & 0xcccccccccccccccc) >> 2 | (v66 & 0x3333333333333333) << 2;
                v66 = (v66 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v66 & 0xf0f0f0f0f0f0f0f) << 4;
                v66 = (v66 & 0xff00ff00ff00ff00) >> 8 | (v66 & 0xff00ff00ff00ff) << 8;
                v66 = (v66 & 0xffff0000ffff0000) >> 0x10 | (v66 & 0xffff0000ffff) << 0x10;
                if 8 <= ((LZCOUNT(v66 >> 0x20 | v66 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v89 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v89 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v89 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v89 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v89 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v89 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v89 as u64) >> 8) as u8 == 0xff),-(v89 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
                  v55 = 0x80;
                }
                else {
                  v58[5] = v58[5] + 1;
                  v55 = 0xff;
                }
                *((v57 + v56) as *mut u8) = v55;
                *(&mut v42[1] as *mut u8) = v55;
                v58[6] = v58[6] + -1;
                /* kuna: unstructured goto to label_10122de20 */ panic!("kuna: unstructured goto to label_10122de20");
              }
              v43 = v43 - 1 & v43;
            }
            if NEON_umaxv(CONCAT17(-(v87 == 0xff),CONCAT16(-(v86 == 0xff),CONCAT15(-(v85 == 0xff),CONCAT14(-(v84 == 0xff),CONCAT13(-(v83 == 0xff),CONCAT12(-(v82 == 0xff),CONCAT11(-(v81 == 0xff),-(v89 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v56 += 8;
            v66 += v56;
          }
// label_10122de20:
          v204._0_8_ = v138;
          v38 = v133;
          v201 = v134;
          v202 = v135;
          v69 = v133;
          v58 = v134;
          if v59 == -1 {
            /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
          }
          /* kuna: unstructured goto to label_10122dc88 */ panic!("kuna: unstructured goto to label_10122dc88");
        }
        /* kuna: unstructured goto to label_10122de70 */ panic!("kuna: unstructured goto to label_10122de70");
      }
// label_10122dea0:
      v40._0_16_ = ZEXT816(8) << 0x40;
      v38 = core::ptr::null_mut__;
      v36 = core::ptr::null_mut__;
      v132 = 8;
      v133 = core::ptr::null_mut__;
      __RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool17collect_leftovers(a4,&mut v36,v40);
      if v36 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,(v36 as i64) << 4,8);
      }
      v58 = v38;
      if v38 != core::ptr::null_mut__ {
        v56 = v40._8_8_;
        if v217 != core::ptr::null_mut__ { // branch-flip
          v59 = v217 as i64 * 0x18;
          v66 = *((v40._8_8_ + 0x10) as *mut u64);
          a1 = v23._8_8_ as *mut (); // branch-flip
          if v66 != 0 {
            v63 = (v23._8_8_ + v59) as *mut ();
            v59 = *((v40._8_8_ + 8) as *mut i64);
            v60 = v23._8_8_ as *mut ();
            loop {
              if v66 < *((v60 as i64 + 0x10) as *mut u64) {
                v73 = (*((v60 as i64 + 8) as *mut i64) + 8) as *mut u64;
                v75 = (v59 + 8) as *mut u64;
                v67 = v66;
                while  {
                  v43 = *v75;
                  (v43 == *v73 && (v45 = v73[-1] as *mut (), v44 = v75[-1] as *mut (), memcmp(v44,v45,v43) == 0))
                } {
                  v73 = &mut v73[2];
                  v75 = &mut v75[2];
                  v67 -= 1;
                  if v67 == 0 {
                    /* kuna: unstructured goto to label_10122df74 */ panic!("kuna: unstructured goto to label_10122df74");
                  }
                }
              }
              v60 = (v60 as i64 + 0x18) as *mut ();
              if !(v60 != v63) {
                break;
              }
            }
// label_10122e190:
            *(&mut a0[1] as *mut u8) = 2;
            *a0 = 0xffffffffffffffff;
          }
          else {
// label_10122e17c:
            v69 = (a1 as i64 + 0x10) as *mut i64;
            while  {
              v62 = &mut v69[3];
              *v69 == 0
            } {
              v59 -= 0x18;
              v69 = v62;
              if v59 == 0 {
                /* kuna: unstructured goto to label_10122e190 */ panic!("kuna: unstructured goto to label_10122e190");
              }
            }
// label_10122df74:
            *(&mut a0[1] as *mut u8) = 8;
            *a0 = 0xffffffffffffffff;
          }
          if v58 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10122e1d8 */ panic!("kuna: unstructured goto to label_10122e1d8");
          }
        }
        else {
          *(&mut a0[1] as *mut u8) = 2;
          *a0 = 0xffffffffffffffff;
        }
// label_10122e1a8:
        v42 = (v56 + 8) as *mut u64;
        loop {
          if v42[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v42,v42[-1] << 4,8);
          }
          v42 = &mut v42[3];
          v58 = (v58 as i64 + -1) as *mut i64;
          if !(v58 != core::ptr::null_mut__) {
            break;
          }
        }
// label_10122e1d8:
        if v40._0_8_ != 0 {
          v59 = v40._0_8_ * 0x18;
          v97._0_8_ = v40._8_8_ as *mut u64;
// label_10122e1ec:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97._0_8_,v59,8);
        }
// label_10122e1f4:
        if v217 != core::ptr::null_mut__ {
          v42 = (v23._8_8_ + 8) as *mut u64;
          v69 = v217;
          loop {
            if v42[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v42,v42[-1] << 4,8);
            }
            v42 = &mut v42[3];
            v69 = (v69 as i64 + -1) as *mut i64;
            if !(v69 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        if v23._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23._8_8_,v23._0_8_ * 0x18,8);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsECs8hsSsqM5tuH_9delta_app(&mut v34);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(a4); // return-dupe
        return;
      }
      v62 = core::ptr::null_mut__;
      v41 = v117 != core::ptr::null_mut__;
      v58 = v119;
      if !v41 {
        v58 = core::ptr::null_mut__;
      }
      v69 = 0x18 as *mut i64;
      v66 = v118;
      v50 = v117;
      loop {
        if v58 == core::ptr::null_mut__ {
          memcpy(a0,&mut v34,0x290);
          if v38 != core::ptr::null_mut__ {
            v42 = (v40._8_8_ + 8) as *mut u64;
            v69 = v38;
            loop {
              if v42[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v42,v42[-1] << 4,8);
              }
              v42 = &mut v42[3];
              v69 = (v69 as i64 + -1) as *mut i64;
              if !(v69 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          if v40._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40._8_8_,v40._0_8_ * 0x18,8);
          }
          if v217 != core::ptr::null_mut__ {
            v42 = (v23._8_8_ + 8) as *mut u64;
            v69 = v217;
            loop {
              if v42[-1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v42,v42[-1] << 4,8);
              }
              v42 = &mut v42[3];
              v69 = (v69 as i64 + -1) as *mut i64;
              if !(v69 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          if v23._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23._8_8_,v23._0_8_ * 0x18,8);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(a4);
          return;
        }
        v76 = v53;
        v77 = v42;
        if !v41 {
          break;
        }
        v49 = v50; // branch-flip
        if v62 != core::ptr::null_mut__ {
          v49 = v62;
          v52 = v62;
          if *((v62 as i64 + 0x21a) as *mut u16) <= v66 {
// label_10122e020:
            loop {
              v52 = *v49 as *mut i64;
              if v52 == core::ptr::null_mut__ {
                __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c340);
// label_10122e30c:
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v69,v71,0x10957fe20);
                v76 = v53;
                v77 = v42;
// label_10122e320:
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v69,v71,0x1095829d0);
                /* kuna: unstructured goto to label_10122e334 */ panic!("kuna: unstructured goto to label_10122e334");
              }
              v50 = (v50 as i64 + 1) as *mut i64;
              v1 = &mut v49[0x43] as *mut u16;
              v66 = *v1 as u64;
              v49 = v52;
              if !(*((v52 as i64 + 0x21a) as *mut u16) <= *v1) {
                break;
              }
            }
          }
        }
        else {
          while v66 != 0 {
            v66 -= 1;
            v49 = v49[0x44] as *mut i64;
          }
          v50 = core::ptr::null_mut__;
          v66 = 0;
          v52 = v49;
          if *((v49 as i64 + 0x21a) as *mut i16) == 0 {
            /* kuna: unstructured goto to label_10122e020 */ panic!("kuna: unstructured goto to label_10122e020");
          }
        }
        if v50 != core::ptr::null_mut__ { // branch-flip
          v49 = &mut v52[v66 + 0x45];
          loop {
            v62 = *v49 as *mut i64;
            v49 = &mut v62[0x44];
            v50 = (v50 as i64 + -1) as *mut i64;
            if !(v50 != core::ptr::null_mut__) {
              break;
            }
          }
          v67 = 0;
        }
        else {
          v67 = v66 + 1;
          v62 = v52;
        }
        v58 = (v58 as i64 + -1) as *mut i64;
        v59 = v52[v66 * 3 + 2];
        v56 = v52[v66 * 3 + 3];
        v50 = core::ptr::null_mut__;
        v41 = 1;
        v66 = v67;
        if __RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id(v59,v56) & 1 != 0 {
          *(&mut a0[1] as *mut u8) = 8;
          *a0 = 0xffffffffffffffff;
          v58 = v38;
          v56 = v40._8_8_;
          if v38 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10122e1a8 */ panic!("kuna: unstructured goto to label_10122e1a8");
          }
          /* kuna: unstructured goto to label_10122e1d8 */ panic!("kuna: unstructured goto to label_10122e1d8");
        }
      }
// label_10122e334:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953cc38);
      /* kuna: unstructured goto to label_10122e340 */ panic!("kuna: unstructured goto to label_10122e340");
    }
    v56 = *(a3[5] as *mut i64);
    v74 = v59 * 0x30;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v96 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v74,8);
    if v96 != 0 {
      v57 = 0;
      v64 = v59;
      loop {
        if v74 - v57 == 0 {
          break;
        }
        v64 -= 1;
        v79 = v56 + 0x30;
        v76 = (v96 + v57) as *mut u64;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v56);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,v56 + 0x18);
        *v76 = CONCAT71(v98,v34);
        v76[1] = CONCAT71(v100,v99);
        v76[2] = CONCAT71(v102,v101);
        v76[3] = v35;
        v27._8_8_ = v104;
        v27._0_8_ = v103;
        *(&mut v76[4] as *mut [u8; 16]) = v27._0_16_;
        v57 += 0x30;
        v56 = v79;
        if !(v64 != 0) {
          break;
        }
      }
      v65 = *(a3[7] as *mut *mut [u8; 16]);
      v92 = v65;
      if v65 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10122d010 */ panic!("kuna: unstructured goto to label_10122d010");
      }
// label_10122d204:
      v74 = 8;
      v68 = *(&mut a3[8][8] as *mut *mut [u8; 16]);
      v92 = v65;
      if v68 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10122d210 */ panic!("kuna: unstructured goto to label_10122d210");
      }
// label_10122d094:
      v56 = *(a3[8] as *mut i64);
      v77 = (v68 as i64 * 0x18) as *mut u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v77,8) as *mut u64;
      if v42 != core::ptr::null_mut__ {
        v57 = 0;
        v61 = v68;
        loop {
          if v77 as i64 - v57 == 0 {
            break;
          }
          v61 = &mut v61[-1][0xf] as *mut [u8; 16];
          v64 = v56 + 0x18;
          v65 = (v42 as i64 + v57) as *mut [u8; 16];
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v56);
          v18._1_7_ = v98;
          v18[0] = v34;
          v18[8] = v99;
          v18._9_7_ = v100;
          *v65 = v18._0_16_;
          *(v65[1] as *mut u64) = CONCAT71(v102,v101);
          v57 += 0x18;
          v56 = v64;
          if !(v61 != core::ptr::null_mut__) {
            break;
          }
        }
        v8 = a3[9][0];
        v56 = *(a3[0xc] as *mut i64);
        v76 = v42;
        /* kuna: unstructured goto to label_10122d10c */ panic!("kuna: unstructured goto to label_10122d10c");
      }
// label_10122e340:
      v69 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v77) as *mut i64;
// label_10122e34c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v69,v71,0x1095829d0);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v72);
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v74);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v76);
// label_10122e2e8:
  v97._0_16_ = v26._0_16_;
  __RNvNvMs_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecppE11swap_remove13assert_failed(v69,v71);
// label_10122e2f0:
  __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v34,&mut v65[0x27][8]);
// label_10122d6b4:
  v37 = CONCAT17(v99,v98) as *mut i64;
  v220 = CONCAT17(v101,v100);
  *((v72 as i64 + 0xf) as *mut u64) = CONCAT71(v102,v101);
  v60 = a1;
  v55 = v34;
  /* kuna: unstructured goto to label_10122d6c8 */ panic!("kuna: unstructured goto to label_10122d6c8");
// label_10122dbf8:
  if v66 == 0 {
    if NEON_umaxv(CONCAT17(-(v87 == 0xff),CONCAT16(-(v86 == 0xff),CONCAT15(-(v85 == 0xff),CONCAT14(-(v84 == 0xff),CONCAT13(-(v83 == 0xff),CONCAT12(-(v82 == 0xff),CONCAT11(-(v81 == 0xff),-(v46 == 0xff)))))))),1) & 1 == 0 {
      v57 += 8;
      v67 = v67 + v57 & v76 as u64;
      v17 = (v56 + v67) as *mut u8;
      v46 = *v17;
      v81 = v17[1];
      v82 = v17[2];
      v83 = v17[3];
      v84 = v17[4];
      v85 = v17[5];
      v86 = v17[6];
      v87 = v17[7];
      v66 = CONCAT17(-(v87 == v51),CONCAT16(-(v86 == v51),CONCAT15(-(v85 == v51),CONCAT14(-(v84 == v51),CONCAT13(-(v83 == v51),CONCAT12(-(v82 == v51),CONCAT11(-(v81 == v51),-(v46 == v51)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_10122dbf8 */ panic!("kuna: unstructured goto to label_10122dbf8");
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_index_not_foundReview_Thread_CreatedReview_StartedLanguageModelRequestItemTooLargediagnosticPromptTooLargeStreamStalledRefusalNoZedSubscriptionSignInRequiredLanguageModelProviderNameReview_OpenedFromUtf8ErrorbytesTimelineIdHistoryVersionFileIdSubmit_Review_ClickedHistoryIdDeltaBatchIdWorktreeIdReview_Share_Link_CopiedLand_StartedThread_CreatedStubTimelineMismatchErrorbase_history_idobserved_history_idobserved_timeline_idExternal_Turn_StartedReplicationPackDownloadsUnavailableUnsupportedReplicationPackFormatformat_versionReplicationPackPlanTooLargeUnsupportedDataRetentionConsentRequiredmodel_nameretry_afterProviderRejectionApiReadResponseErrorDeserializeResponseStreamEndedUnexpectedlymodelOtherAnsi256Colora_Display_implementation_returned_an_error_unexpectedlyErrorMissingFrontmatterMissingClosingFrontmatterInvalidFrontmatterEmptyFieldfieldFieldTooLongmax_bytesInvalidNameinput_indexmaximum_lengthactual_lengthDeltaReviews_ClickedThread_Tag_AddedAnsi256RgbMountNamespacedirectory_nameAfterFailureUpdateUpdateFailedBlackRedGreenYellowMagentaWhiteBrightBlackBrightRedBrightGreenBrightYellowBrightBlueBrightMagentaBrightCyanBrightWhitedescription___is_deprecated__use_Display_,0xf,0x109585140);
    v59 = v48;
    /* kuna: unstructured goto to label_10122e17c */ panic!("kuna: unstructured goto to label_10122e17c");
  }
  v43 = (v66 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v66 >> 7 & 0xff00ff00ff00ff) << 8;
  v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
  v64 = v56 + (v67 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v76 as u64) * -8;
  if *((v64 + -8) as *mut *mut i64) != v62 {
    v66 = v66 - 1 & v66;
    /* kuna: unstructured goto to label_10122dbf8 */ panic!("kuna: unstructured goto to label_10122dbf8");
  }
  *((v64 + -8) as *mut *mut i64) = v69;
// label_10122dc60:
  v37 = v36;
  v220 = v132;
  v221 = v133;
  v222 = v134;
  v223 = v135;
  v224 = v136;
  v225 = v137;
  v226 = v138;
  v69 = v133;
  v58 = v134;
  if v59 != -1 {
// label_10122dc88:
    v131._0_16_ = v18._0_16_;
    v130._0_16_ = v28._0_16_;
    v25._0_16_ = v27._0_16_;
    v129 = v58;
    v128 = v69;
    v133 = v128;
    v134 = v129;
    v37 = v36;
    v220 = v132;
    v221 = v128;
    v222 = v129;
    v223 = v135;
    v224 = v136;
    v225 = v137;
    v226 = v138;
    if v59 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v59,1);
    }
    if v72 != 0xffffffffffffffff as *mut *mut i64 {
      v40._8_8_ = v25._0_8_;
      v40._0_8_ = v72 as u64;
      v38 = v25._8_8_ as *mut i64;
      v201 = v128;
      v202 = v129;
      v203._0_16_ = v130._0_16_;
      v204._0_16_ = v131._0_16_;
      v27._0_16_ = (**((*((v60 as i64 + 0x38) as *mut i64) + 0x28) as *mut *mut *const ()))(*((v60 as i64 + 0x30) as *mut u64));
      v69 = SUB168(v27._0_16_,0);
      if (((SUB168(v27._0_16_,8) == 0x17 && ((*v69 == 0x632e65766974616e && v69[1] == 0x72705f6d6f747375) && *((v69 as i64 + 0xf) as *mut i64) == 0x7372656469766f72)) || (*((v60 as i64 + 0x48) as *mut u8) == 0x1)) && (__RNvNtCs8hsSsqM5tuH_9delta_app13settings_tool25contains_redaction_marker(v40) & 1 != 0)) {
// label_10122e294:
        *(&mut a0[1] as *mut u8) = 8;
        *a0 = 0xffffffffffffffff;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(v40);
// label_10122e2c8:
        if v24._0_8_ == 0 {
          /* kuna: unstructured goto to label_10122e1f4 */ panic!("kuna: unstructured goto to label_10122e1f4");
        }
        v59 = v24._0_8_ << 4;
        /* kuna: unstructured goto to label_10122e1ec */ panic!("kuna: unstructured goto to label_10122e1ec");
      }
      (**((*((v60 as i64 + 0x38) as *mut i64) + 0x30) as *mut *mut *const ()))(&mut v36,*((v60 as i64 + 0x30) as *mut u64),a3);
      v66 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v40,&mut v36);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v36);
      if v66 & 1 != 0 { // branch-flip
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(v40);
      }
      else {
        v89 = *((v60 as i64 + 0x30) as *mut u64);
        v135 = v202;
        v136 = v203._0_8_;
        v137 = v203._8_8_ as *mut ();
        v138 = v204._0_8_;
        v139 = v204._8_8_ as *mut ();
        v132 = SUB168(v40._0_16_,8);
        v36 = SUB168(v40._0_16_,0);
        v134 = v201;
        v133 = v38;
        v47 = *((*((v60 as i64 + 0x38) as *mut i64) + 0x38) as *mut *mut *const ());
        if (*v47)(v89,&mut v34,&mut v36) & 1 != 0 {
          *(&mut a0[1] as *mut u8) = 8;
          *a0 = 0xffffffffffffffff;
          /* kuna: unstructured goto to label_10122e2c8 */ panic!("kuna: unstructured goto to label_10122e2c8");
        }
      }
      /* kuna: unstructured goto to label_10122de84 */ panic!("kuna: unstructured goto to label_10122de84");
    }
  }
// label_10122de70:
  (**((*((v60 as i64 + 0x38) as *mut i64) + 0x40) as *mut *mut *const ()))(*((v60 as i64 + 0x30) as *mut u64),&mut v34);
// label_10122de84:
  v69 = v217;
  if v217 == v23._0_8_ as *mut i64 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_client14CompactionItemE8grow_oneBQ_(v23);
  }
  v60 = (v60 as i64 + 0x50) as *mut ();
  v65 = (v23._8_8_ + v69 as i64 * 0x18) as *mut [u8; 16];
  *v65 = v24._0_16_;
  *(v65[1] as *mut i64) = v218;
  v217 = (v69 as i64 + 1) as *mut i64;
  v53 = v76;
  v42 = v77;
  v97._0_16_ = v26._0_16_;
  if v60 == v63 {
    /* kuna: unstructured goto to label_10122dea0 */ panic!("kuna: unstructured goto to label_10122dea0");
  }
  /* kuna: unstructured goto to label_10122d790 */ panic!("kuna: unstructured goto to label_10122d790");
}