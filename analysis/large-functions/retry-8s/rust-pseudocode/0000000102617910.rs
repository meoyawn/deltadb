// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102617910; symbol: __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView26send_with_model_load_grace

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView26send_with_model_load_grace(mut a0: i64, mut a1: i32, mut a2: *mut [u8; 16], mut a3: *mut [u8; 16], mut a4: *mut i64)
{
  let mut v1: *mut *const (); // x24
  let mut v2: *mut u8; // stack - 0x108 | x0 | x26 | x8 | x9
  let mut v3: u8; // w28
  let mut v4: u64; // tmp
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x410 | stack - 0x828 | stack - 0x82f | stack - 0x830 | stack - 0xcf0 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x82f | stack - 0x830
  let mut v7: [u8; 16]; // q0 | stack - 0x82f | stack - 0x830
  let mut v8: [u8; 16]; // q2 | stack - 0x818 | stack - 0x81e | stack - 0x81f | stack - 0x820
  let mut v9: [u8; 16]; // q1 | q3 | stack - 0x3f8 | stack - 0x818 | stack - 0xb20 | stack - 0xf80 | x22 | x8
  let mut v10: [u8; 16]; // q0 | stack - 0x408 | stack - 0xa0
  let mut v11: u64; // stack - 0xce8 | stack - 0xf68 | x1 | x26 | x8
  let mut v12: *mut u8; // stack - 0x110 | x27
  let mut v13: u64; // d1 | stack - 0x3f0 | stack - 0x810 | stack - 0xb10
  let mut v14: u64; // q1 | stack - 0x3e8 | stack - 0x808 | stack - 0xb08
  let mut v15: u64; // d0 | d2 | stack - 0x3e0 | stack - 0x800 | stack - 0xb00
  let mut v16: u64; // q0 | q2 | stack - 0x3d8 | stack - 0x7f8 | stack - 0xaf8
  let mut v17: u64; // d2 | stack - 0x3d0 | stack - 0x7f0 | stack - 0xaf0
  let mut v18: u64; // q2 | stack - 0x3c8 | stack - 0x7e8 | stack - 0xae8
  let mut v19: u64; // d3 | stack - 0x3c0 | stack - 0x7e0 | stack - 0xae0
  let mut v20: u64; // q3 | stack - 0x3b8 | stack - 0x7d8 | stack - 0xad8
  let mut v21: u64; // q1 | q2 | stack - 0x398 | stack - 0x7b8 | stack - 0xab8
  let mut v22: [u8; 16]; // q0 | stack - 0xcf0 | stack - 0xf68 | w8 | x1 | x26 | x8 | x9
  let mut v23: i64; // d0 | stack - 0x120 | stack - 0x528 | stack - 0x830 | x0 | x8
  let mut v24: u8; // stack - 0x830 | w8
  let mut v25: [u8; 296]; // stack - 0xf60
  let mut v26: [u8; 16]; // d0 | q0 | stack - 0x408 | stack - 0x410 | stack - 0x82f | stack - 0x830 | stack - 0xb30 | stack - 0xb90 | stack - 0xcf0 | x0 | x11
  let mut v27: [u8; 296]; // stack - 0xe20
  let mut v28: [u8; 24]; // stack - 0x778
  let mut v29: [i64; 3]; // stack - 0xb48 | x8
  let mut v30: i64; // stack - 0xb70 | x1 | x8
  let mut v31: [u8; 592]; // stack - 0xa88
  let mut v32: *mut i64; // stack - 0xe30
  let mut v33: [u8; 16]; // d0 | q0 | stack - 0x410 | stack - 0xb30 | stack - 0xf90 | stack - 0xf98 | x0 | x24 | x27 | x28 | x8
  let mut v34: [u8; 16]; // q0 | stack - 0x120 | stack - 0x528 | stack - 0xb70 | stack - 0xf78 | w8 | x1:x0 | x23 | x26 | x8
  let mut v35: [u8; 31]; // stack - 0x1d8
  let mut v36: u64; // d0 | stack - 0x2f0 | stack - 0x830
  let mut v37: [u8; 128]; // stack - 0x4a8
  let mut v38: i64; // stack - 0x1b8 | x8
  let mut v39: i64; // d0 | d1 | stack - 0x390 | stack - 0x7b0 | stack - 0xab0
  let mut v40: [u8; 48]; // stack - 0x1a0
  let mut v41: [u8; 16]; // d0 | q0 | stack - 0x138 | stack - 0x1a8 | stack - 0xa0 | w11 | x19
  let mut v42: [u8; 400]; // stack - 0x760
  let mut v43: [u8; 16]; // q0 | stack - 0x138
  let mut v44: u8; // stack - 0x139 | tmpzr | w23 | zr
  let mut v45: u64; // stack - 0x170 | x0
  let mut v46: u8; // stack - 0x161
  let mut v47: u8; // stack - 0x1b9 | stack - 0xa98 | w8
  let mut v48: u64; // stack - 0x160 | x9
  let mut v49: [i64; 3]; // stack - 0x158 | x8
  let mut v50: [u8; 17]; // stack - 0x81
  let mut v51: bool; // tmpzr | zr
  let mut v52: i64; // stack - 0x830 | stack - 0xb28 | stack - 0xf90 | tmp_ldxn | x0 | x1 | x19 | x2 | x21 | x24 | x25 | x27 | x8 | x9
  let mut v53: i64; // stack - 0xfa8 | tmp_ldxn | x0 | x9
  let mut v54: i32; // w0
  let mut v55: i64; // q3 | stack - 0x3f8 | stack - 0x410 | stack - 0x818 | stack - 0x830 | stack - 0xb30 | stack - 0xf88 | stack - 0xf98 | tmp_ldxn | x0 | x1 | x12 | x13 | x19 | x24 | x26 | x28 | x8 | x9
  let mut v56: i64; // d8 | stack - 0xb28 | stack - 0xcf0 | stack - 0xf90 | x0 | x24 | x27 | x8
  let mut v57: u64; // x0 | x10 | x25 | x8
  let mut v58: *mut (); // x0 | x23
  let mut v59: *mut u64; // x0 | x24
  let mut v60: *mut i64; // stack - 0xce0 | stack - 0xf70 | x0 | x2 | x8
  let mut v61: u64; // d0 | stack - 0x3b0 | stack - 0x7d0 | stack - 0x830 | stack - 0xad0 | stack - 0xf88 | x0 | x1 | x22 | x26
  let mut v62: u64; // x1
  let mut v63: u64; // x1
  let mut v64: u64; // x1
  let mut v65: u32; // stack - 0x830 | w8
  let mut v66: i64; // stack - 0x830 | x24 | x8
  let mut v67: *mut *const (); // pc | stack - 0x828 | stack - 0xf80 | x26 | x8
  let mut v68: *mut u64; // x9
  let mut v69: *mut i64; // stack - 0x120 | stack - 0x830 | x0 | x19 | x23 | x25
  let mut v70: *mut *const (); // stack - 0x828 | stack - 0xf80 | x22 | x26 | x8
  let mut v71: *mut [u8; 16]; // x23
  let mut v72: u64; // d0 | q0 | stack - 0x3a8 | stack - 0x7c8 | stack - 0x830 | stack - 0xac8 | stack - 0xb20 | stack - 0xf80 | x22 | x8
  let mut v73: u64; // d0 | d1 | d2 | stack - 0x3a0 | stack - 0x7c0 | stack - 0x830 | stack - 0xac0
  let mut v74: i64; // d8
  let mut v75: u8; // stack - 0xe38
  let mut v76: *mut i64; // stack - 0xce0 | stack - 0xe28 | stack - 0xf70 | x2 | x8
  let mut v77: u8; // stack - 0xcf8
  let mut v78: *mut i64; // stack - 0xce0 | stack - 0xf70 | x2 | x8
  let mut v79: *mut i64; // stack - 0x830 | stack - 0xbb8 | x8
  let mut v80: *mut *const (); // stack - 0xbb0 | x9
  let mut v81: *mut i64; // stack - 0x820 | stack - 0xba8 | x10
  let mut v82: i64; // stack - 0xba0 | x12
  let mut v83: *mut i64; // stack - 0x410 | stack - 0xb98 | x10
  let mut v84: u64; // stack - 0x408 | stack - 0xb90 | x11
  let mut v85: *mut i64; // stack - 0xb88 | x12
  let mut v86: i64; // stack - 0xb80 | x13
  let mut v87: *mut *const (); // stack - 0xb68
  let mut v88: *mut u8; // stack - 0x820 | stack - 0xb60 | x8
  let mut v89: u8; // stack - 0xb58 | w8
  let mut v90: i64; // stack - 0xb50 | x19
  let mut v91: u64; // d0 | d1 | stack - 0x3f0 | stack - 0x810 | stack - 0xb10
  let mut v92: u64; // q0 | q1 | stack - 0x3e8 | stack - 0x808 | stack - 0xb08
  let mut v93: u64; // d0 | d1 | d2 | stack - 0x3e0 | stack - 0x800 | stack - 0xb00
  let mut v94: u64; // q0 | q1 | q2 | stack - 0x3d8 | stack - 0x7f8 | stack - 0xaf8
  let mut v95: u64; // d0 | d2 | stack - 0x3d0 | stack - 0x7f0 | stack - 0xaf0
  let mut v96: u64; // q0 | q2 | stack - 0x3c8 | stack - 0x7e8 | stack - 0xae8
  let mut v97: u64; // d1 | d3 | stack - 0x3c0 | stack - 0x7e0 | stack - 0xae0
  let mut v98: u64; // q1 | q3 | stack - 0x3b8 | stack - 0x7d8 | stack - 0xad8
  let mut v99: u64; // d0 | stack - 0x3b0 | stack - 0x7d0 | stack - 0xad0
  let mut v100: u64; // q0 | stack - 0x3a8 | stack - 0x7c8 | stack - 0xac8
  let mut v101: u64; // d1 | d2 | stack - 0x3a0 | stack - 0x7c0 | stack - 0xac0
  let mut v102: u64; // q1 | q2 | stack - 0x398 | stack - 0x7b8 | stack - 0xab8
  let mut v103: i64; // d0 | d1 | stack - 0x390 | stack - 0x7b0 | stack - 0xab0
  let mut v104: u64; // q0 | q1 | stack - 0x388 | stack - 0x7a8 | stack - 0xaa8
  let mut v105: u64; // d1 | d2 | stack - 0x380 | stack - 0x7a0 | stack - 0xaa0
  let mut v106: u64; // q1 | q2 | stack - 0x378 | stack - 0x798 | stack - 0xa98 | w8
  let mut v107: u8; // stack - 0x838
  let mut v108: [u8; 7]; // stack - 0x82f
  let mut v109: *mut *const (); // q0 | q2 | stack - 0x2e8 | stack - 0x408 | stack - 0x520 | stack - 0x828 | stack - 0xb68 | stack - 0xbb0 | stack - 0xf80 | x0 | x22 | x26 | x8 | x9
  let mut v110: u8; // stack - 0x820
  let mut v111: u8; // stack - 0x81f | w8
  let mut v112: [u8; 6]; // stack - 0x81e
  let mut v113: i64; // q1 | q3 | stack - 0x2d8 | stack - 0x3f8 | stack - 0x510 | stack - 0x818 | stack - 0xba0 | x12 | x8
  let mut v114: [u8; 16]; // d1 | q0 | q1 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x508 | stack - 0x810 | stack - 0xb08 | stack - 0xb10
  let mut v115: [u8; 16]; // d0 | d2 | q0 | q1 | q2 | stack - 0x2c0 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x4f8 | stack - 0x800 | stack - 0xaf8 | stack - 0xb00
  let mut v116: u64; // d0 | d2 | stack - 0x2b0 | stack - 0x3d0 | stack - 0x4e8 | stack - 0x7f0 | stack - 0xaf0
  let mut v117: u64; // q0 | q2 | stack - 0x2a8 | stack - 0x3c8 | stack - 0x4e0 | stack - 0x7e8 | stack - 0xae8
  let mut v118: u64; // d1 | d3 | stack - 0x2a0 | stack - 0x3c0 | stack - 0x4d8 | stack - 0x7e0 | stack - 0xae0
  let mut v119: u64; // q1 | q3 | stack - 0x298 | stack - 0x3b8 | stack - 0x4d0 | stack - 0x7d8 | stack - 0xad8
  let mut v120: u64; // d0 | stack - 0x290 | stack - 0x3b0 | stack - 0x4c8 | stack - 0x7d0 | stack - 0xad0 | x8
  let mut v121: u64; // q0 | stack - 0x288 | stack - 0x3a8 | stack - 0x4c0 | stack - 0x7c8 | stack - 0xac8
  let mut v122: u64; // d1 | d2 | stack - 0x280 | stack - 0x3a0 | stack - 0x4b8 | stack - 0x7c0 | stack - 0xac0
  let mut v123: u64; // q1 | q2 | stack - 0x278 | stack - 0x398 | stack - 0x4b0 | stack - 0x7b8 | stack - 0xab8
  let mut v124: i64; // d0 | d1 | stack - 0x390 | stack - 0x7b0 | stack - 0xab0
  let mut v125: u64; // q0 | q1 | stack - 0x388 | stack - 0x7a8 | stack - 0xaa8
  let mut v126: u64; // d2 | stack - 0x380 | stack - 0x7a0 | stack - 0xaa0
  let mut v127: u64; // q2 | stack - 0x378 | stack - 0x798 | stack - 0xa98
  let mut v128: u64; // d0 | stack - 0x5d0 | stack - 0xb30
  let mut v129: u64; // q0 | stack - 0x5c8 | stack - 0xb28
  let mut v130: [u8; 16]; // d1 | q1 | stack - 0x5c0 | stack - 0xb20
  let mut v131: u64; // d0 | stack - 0x5b0 | stack - 0xb10
  let mut v132: u64; // q0 | stack - 0x5a8 | stack - 0xb08
  let mut v133: u64; // d1 | stack - 0x5a0 | stack - 0xb00
  let mut v134: u64; // q1 | stack - 0x598 | stack - 0xaf8
  let mut v135: u64; // d0 | stack - 0x590 | stack - 0xaf0
  let mut v136: u64; // q0 | stack - 0x588 | stack - 0xae8
  let mut v137: u64; // d1 | stack - 0x580 | stack - 0xae0
  let mut v138: u64; // q1 | stack - 0x578 | stack - 0xad8
  let mut v139: u64; // d0 | stack - 0x570 | stack - 0xad0
  let mut v140: u64; // q0 | stack - 0x568 | stack - 0xac8
  let mut v141: u64; // d1 | stack - 0x560 | stack - 0xac0
  let mut v142: u64; // q1 | stack - 0x558 | stack - 0xab8
  let mut v143: i64; // d0 | stack - 0x550 | stack - 0xab0
  let mut v144: u64; // q0 | stack - 0x548 | stack - 0xaa8
  let mut v145: u64; // d1 | stack - 0x540 | stack - 0xaa0
  let mut v146: u64; // q1 | stack - 0x538 | stack - 0xa98
  let mut v147: *mut *const (); // q0 | stack - 0x520
  let mut v148: u64; // d1 | stack - 0x518 | stack - 0x820
  let mut v149: i64; // q1 | stack - 0x510
  let mut v150: [u8; 16]; // q0 | stack - 0x508
  let mut v151: [u8; 16]; // q1 | stack - 0x4f8
  let mut v152: u64; // d0 | stack - 0x4e8
  let mut v153: u64; // q0 | stack - 0x4e0
  let mut v154: u64; // d1 | stack - 0x4d8
  let mut v155: u64; // q1 | stack - 0x4d0
  let mut v156: u64; // d0 | stack - 0x4c8
  let mut v157: u64; // q0 | stack - 0x4c0
  let mut v158: u64; // d1 | stack - 0x4b8
  let mut v159: u64; // q1 | stack - 0x4b0
  let mut v160: u8; // stack - 0x428 | w8
  let mut v161: *mut i64; // d3 | stack - 0x400 | stack - 0xb88 | stack - 0xce0 | x12 | x8
  let mut v162: i64; // q3 | stack - 0x3f8 | stack - 0x818 | stack - 0xb80 | x13
  let mut v163: u64; // d1 | stack - 0x3f0 | stack - 0x810 | stack - 0xb10
  let mut v164: u64; // q1 | stack - 0x3e8 | stack - 0x808 | stack - 0xb08
  let mut v165: u64; // d0 | d2 | stack - 0x3e0 | stack - 0x800 | stack - 0xb00
  let mut v166: u64; // q0 | q2 | stack - 0x3d8 | stack - 0x7f8 | stack - 0xaf8
  let mut v167: u64; // d2 | stack - 0x3d0 | stack - 0x7f0 | stack - 0xaf0
  let mut v168: u64; // q2 | stack - 0x3c8 | stack - 0x7e8 | stack - 0xae8
  let mut v169: u64; // d3 | stack - 0x3c0 | stack - 0x7e0 | stack - 0xae0
  let mut v170: u64; // q3 | stack - 0x3b8 | stack - 0x7d8 | stack - 0xad8
  let mut v171: u64; // d0 | stack - 0x3b0 | stack - 0x7d0 | stack - 0xad0
  let mut v172: u64; // q0 | stack - 0x3a8 | stack - 0x7c8 | stack - 0xac8
  let mut v173: u64; // d1 | d2 | stack - 0x3a0 | stack - 0x7c0 | stack - 0xac0
  let mut v174: u64; // q1 | q2 | stack - 0x398 | stack - 0x7b8 | stack - 0xab8
  let mut v175: u64; // q0 | q1 | stack - 0x388 | stack - 0x7a8 | stack - 0xaa8
  let mut v176: u64; // d2 | stack - 0x380 | stack - 0x7a0 | stack - 0xaa0
  let mut v177: u64; // q2 | stack - 0x378 | stack - 0x798 | stack - 0xa98
  let mut v178: *mut *const (); // q0 | stack - 0x2e8
  let mut v179: u64; // d1 | stack - 0x2e0 | stack - 0x820
  let mut v180: i64; // q1 | stack - 0x2d8
  let mut v181: [u8; 16]; // q1 | stack - 0x2c0
  let mut v182: u64; // d0 | stack - 0x2b0
  let mut v183: u64; // q0 | stack - 0x2a8
  let mut v184: u64; // d1 | stack - 0x2a0
  let mut v185: u64; // q1 | stack - 0x298
  let mut v186: u64; // d0 | stack - 0x290
  let mut v187: u64; // q0 | stack - 0x288
  let mut v188: u64; // d1 | stack - 0x280
  let mut v189: u64; // q1 | stack - 0x278
  let mut v190: *mut u8; // d1 | stack - 0x260
  let mut v191: *mut u8; // q1 | stack - 0x258
  let mut v192: *mut u64; // d0 | stack - 0x250
  let mut v193: *mut u8; // q0 | stack - 0x248
  let mut v194: *mut u8; // d1 | stack - 0x240
  let mut v195: *mut u64; // q1 | stack - 0x238
  let mut v196: u64; // d0 | stack - 0x230
  let mut v197: u64; // q0 | stack - 0x228
  let mut v198: u64; // d1 | stack - 0x220
  let mut v199: u64; // q1 | stack - 0x218
  let mut v200: u64; // d0 | stack - 0x210
  let mut v201: u64; // q0 | stack - 0x208
  let mut v202: u64; // d1 | stack - 0x200
  let mut v203: u64; // q1 | stack - 0x1f8
  let mut v204: i64; // stack - 0x1b0 | x25
  let mut v205: i64; // stack - 0x1a8 | stack - 0xa0 | x19
  let mut v206: u64; // stack - 0x128 | x8
  let mut v207: *mut u8; // d1 | stack - 0x110 | stack - 0x260 | stack - 0xb60 | x27 | x8
  let mut v208: *mut u8; // q1 | stack - 0x108 | stack - 0x258 | x22 | x26
  let mut v209: *mut u64; // d0 | stack - 0x100 | stack - 0x250 | x8
  let mut v210: *mut u8; // q0 | stack - 0x248 | stack - 0xf8 | x9
  let mut v211: *mut u8; // d1 | stack - 0x240 | stack - 0xf0 | x8
  let mut v212: *mut u64; // q1 | stack - 0x238 | stack - 0xe8 | x9
  let mut v213: u64; // d0 | stack - 0x230 | stack - 0xe0
  let mut v214: u64; // q0 | stack - 0x228 | stack - 0xd8
  let mut v215: u64; // d1 | stack - 0x220 | stack - 0xd0
  let mut v216: u64; // q1 | stack - 0x218 | stack - 0xc8
  let mut v217: u64; // d0 | stack - 0x210 | stack - 0xc0
  let mut v218: u64; // q0 | stack - 0x208 | stack - 0xb8
  let mut v219: u64; // d1 | stack - 0x200 | stack - 0xb0
  let mut v220: u64; // q1 | stack - 0x1f8 | stack - 0xa8
  let mut v221: u64; // stack - 0x128 | stack - 0x90 | x8
  
  if ((*((a0 + 0x290a) as *mut u8) & 1 == 0 && (*((a0 + 0x290b) as *mut u8) & 1 == 0)) && (v71 = (a0 + 0x1fd0) as *mut [u8; 16], (*v71)[0] == 0xff)) {
    v55 = (**((*((a0 + 0x2108) as *mut i64) + 0xb8) as *mut *mut *const ()))(*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*a4);
    if v55 != 0 { // branch-flip
      v23 = v55;
      v22._0_16_ = ZEXT816(1) << 0x40;
      v78 = core::ptr::null_mut__;
      v112 = 0x6000;
      v111 = 0;
      v110 = 0x20;
      v108 = ((v22 as u64) >> 8) as [u8; 7];
      v24 = v22 as u8;
      v109 = 0x109638740 as *mut *const ();
      if __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v23,&mut v24) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlythread_view::RevertToCursor_,0x37,v50,0x1096369d8,0x109638770);
        (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v26._0_16_ = v22._0_16_;
      v161 = v78;
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(v25,v26,s_109637270);
      v75 = 0;
      v55 = *a4;
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19with_thread_context(&mut v24,a0,v25,v55);
      __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v24,v55);
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,&mut v24,a4);
      v60 = &mut v23;
    }
    else {
      v3 = (*a3)[0];
      if (v3 == 2 || (v55 = __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView29validate_subthread_submission(a0,*a4), v55 == 0)) {
        __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView11turn_runner(v22,a0,*a4);
        v11 = v22._8_8_;
        if v22._0_4_ & 1 != 0 {
          memcpy(&mut v24,v22._8_8_ as *mut (),0x130);
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18report_local_error(a0,&mut v24,a4);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x130,0x10);
          /* kuna: unstructured goto to label_102617a4c */ panic!("kuna: unstructured goto to label_102617a4c");
        }
        v60 = v78;
        v32 = v22._8_8_ as *mut i64;
        v76 = v78;
        v57 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView20harness_capabilities(a0,*a4);
        if v57 as u32 & 0xff == 2 {
          v51 = v57 & 0x100 != 0;
          v61 = 0x56;
          if v51 {
            v61 = 0x58;
          }
          v2 = _This_thread_s_agent_can_t_run_here__It_runs_in_the_Delta_desktop_app_with_ACP_enabled_This_thread_s_agent_needs_a_newer_version_of_Delta__Update_Delta_to_continue_the_thread_Couldn_t_move_the_skill_message_ahead_of_other_people_s_drafts__;
          if v51 {
            v2 = _This_thread_s_agent_needs_a_newer_version_of_Delta__Update_Delta_to_continue_the_thread_Couldn_t_move_the_skill_message_ahead_of_other_people_s_drafts__;
          }
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v27,v2,v61,s_109637390);
          v77 = 0;
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18report_local_error(a0,v27,a4);
          v61 = v62;
// label_10261819c:
          if (v11 as *mut i64 != core::ptr::null_mut__ && (v55 = *(v11 as *mut i64), *(v11 as *mut i64) = v55 + -1, v55 + -1 == 0)) {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v32,v61,a2);
          }
          /* kuna: unstructured goto to label_102617a4c */ panic!("kuna: unstructured goto to label_102617a4c");
        }
        if (a1 != 0 && (v57 & 1 != 0)) {
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18selected_model_key(&mut v24,a0,*a4);
          v55 = CONCAT71(v108,v24);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsd3o7nXBhynO_6thread16LanguageModelKeyEECs8IpwkmZUuEM_11thread_view(&mut v24);
          if v55 != 0 {
            /* kuna: unstructured goto to label_102617d2c */ panic!("kuna: unstructured goto to label_102617d2c");
          }
          v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a4 + 0x28,*((a0 + 0x2110) as *mut u32),*((a0 + 0x2114) as *mut u32));
          if (SUB168(v5._0_16_,0) != 0 && ((**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v24), v109 == 0xb408a4d9042af35f as *mut *const () && CONCAT71(v108,v24) == 0x7e7e69e1564a67fc)) {
            v55 = *a4;
            if __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry20has_resolving_models(SUB168(v5._0_16_,0),v55) != 0 {
              v56 = a4[1];
              v61 = *(*(&mut a4[3] as *mut [u8; 16]) as *mut u64);
              v109 = a4[4] as *mut *const ();
              v5._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
              v108 = ((v61 as u64) >> 8) as [u8; 7];
              v24 = v61 as u8;
              v55 = a4[2];
              if (v55 != -1 && (v52 = *((v55 + 8) as *mut i64), *((v55 + 8) as *mut i64) = v52 + 1, v52 < 0)) {
                (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
                return;
              }
              v52 = *a4;
              v22._0_16_ = v5._0_16_;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v28,v52,s_109637378);
              v58 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x160) as *mut ();
              memcpy(v58,&mut v24,0x120);
              *((v58 as i64 + 0x120) as *mut i64) = v56;
              *((v58 as i64 + 0x128) as *mut i64) = v55;
              v5._0_16_ = *a3;
              *((v58 as i64 + 0x130) as *mut [u8; 16]) = v22._0_16_;
              *((v58 as i64 + 0x140) as *mut [u8; 16]) = v5._0_16_;
              *((v58 as i64 + 0x150) as *mut u8) = a3[1][0];
              *((v58 as i64 + 0x158) as *mut u8) = 0;
              v59 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x10) as *mut u64;
              *v59 = v58 as u64;
              v59[1] = 0x109630138;
              __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8IpwkmZUuEM_11thread_view(&mut v24,v52 + 0x298,v59,0x10962fff8,s_109637378);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8IpwkmZUuEM_11thread_view(a0 + 0x1fc0);
              v5._1_7_ = v108;
              v5[0] = v24;
              v5._8_8_ = v109 as u64;
              *((a0 + 0x1fc0) as *mut [u8; 16]) = v5._0_16_;
              v61 = v63;
              /* kuna: unstructured goto to label_10261819c */ panic!("kuna: unstructured goto to label_10261819c");
            }
            /* kuna: unstructured goto to label_102617d2c */ panic!("kuna: unstructured goto to label_102617d2c");
          }
// label_102618f28:
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32810,0x33,0x10962ffc0);
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32929,0x1f,0x10962ffc0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
// label_102617d2c:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8IpwkmZUuEM_11thread_view((a0 + 0x1fc0) as *mut u8);
        *((a0 + 0x1fc0) as *mut u8) = 0xff;
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(&mut v24,a0 + 0x290);
        v55 = CONCAT71(v108,v24);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsd3o7nXBhynO_6thread16LanguageModelKeyEECs8IpwkmZUuEM_11thread_view(&mut v24);
        if v57 & 1 != 0 {
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView25selected_model_resolution(&mut v24,a0,*a4);
          memcpy(v22,&mut v24,0x178);
          v56 = v22._0_8_;
          if v22._0_8_ != 2 {
            /* kuna: unstructured goto to label_102617dac */ panic!("kuna: unstructured goto to label_102617dac");
          }
          __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView32report_unresolved_selected_model(a0,0,a4);
// label_102618194:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs5yj3heXl1W2_12delta_common14model_registry21ResolvedLanguageModelEECs8IpwkmZUuEM_11thread_view(v22);
          v61 = v64;
          /* kuna: unstructured goto to label_10261819c */ panic!("kuna: unstructured goto to label_10261819c");
        }
        v56 = 2;
        v22._0_8_ = 2;
// label_102617dac:
        v52 = *(*a2 as *mut i64);
        if v52 == -1 {
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView28broken_skill_commands_report(&mut v24,a0,*a4);
          if CONCAT71(v108,v24) != 2 || v109 != core::ptr::null_mut__ {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECs8IpwkmZUuEM_11thread_view(&mut v24);
            v24 = a1 as u8;
            v5._0_16_ = *a3;
            v110 = SUB161(v5._0_16_,0xf);
            v109 = SUB168(v5._0_16_,7);
            v108 = SUB167(v5._0_16_,0);
            v111 = a3[1][0];
            __RINvMsj_Cs8IpwkmZUuEM_11thread_viewNtB6_10ThreadView30discover_invocable_skills_thenNCNvMs_NtB6_8composerBx_26send_with_model_load_graces0_0EB6_(a0,&mut v24,a4);
            /* kuna: unstructured goto to label_102618194 */ panic!("kuna: unstructured goto to label_102618194");
          }
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView24submission_skill_targets(&mut v24,a0);
          v67 = v109;
          v56 = CONCAT71(v108,v24);
          v66 = CONCAT62(v112,CONCAT11(v111,v110));
          if v66 != 0 {
            v1 = &mut v109[v66 * 0x20];
            v70 = v109;
            loop {
              v66 = *(v70 as *mut i64);
              if v66 == -1 {
                break;
              }
              v108 = ((v66 as u64) >> 8) as [u8; 7];
              v24 = v66 as u8;
              v5._0_16_ = *(&mut v70[8] as *mut [u8; 16]);
              v112 = SUB166(v5._0_16_,10);
              v111 = SUB161(v5._0_16_,9);
              v110 = SUB161(v5._0_16_,8);
              v109 = SUB168(v5._0_16_,0);
              v113 = *(&mut v70[0x18] as *mut i64);
              v10._8_8_ = 0;
              v10._0_8_ = v26._8_8_;
              v26._0_16_ = v10._0_16_ << 0x40;
              __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView24reconcile_skill_commands(a0,&mut v24,v26,*a4);
              v70 = &mut v70[0x20];
              if !(v70 != v1) {
                break;
              }
            }
          }
          if v56 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v56 << 5,8);
          }
          v56 = v22._0_8_;
        }
        if (v55 == 0 && (v56 != 2)) {
          v55 = *v79;
          *v79 = v55 + 1;
          if (v55 < 0 || (v55 = *v81, *v81 = v55 + 1, v55 < 0)) {
            (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
            return;
          }
          v108 = ((v79 as u64) >> 8) as [u8; 7];
          v24 = v79 as u8;
          v109 = v80;
          v112 = ((v81 as u64) >> 0x10) as [u8; 6];
          v111 = ((v81 as u64) >> 8) as u8;
          v110 = SUB81(v81,0);
          v113 = v82;
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9set_model(a0 + 0x290,&mut v24);
        }
        if v3 != 2 {
          __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView32confirm_selected_subthread_skill(a0,a4);
        }
        v55 = __RNvNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle24try_onboarding_lifecycle(*a4);
        if (v55 != 0 && (__RNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB8_10ThreadView26send_with_model_load_graces1_0B8_(v29,a0 + 0x290,v55), v29[0] != -1)) {
          __RNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB8_10ThreadView26send_with_model_load_graces2_0B8_(&mut v30,a0 + 0x290,v29);
        }
        else {
          v30 = -1;
        }
        if v52 != -1 { // branch-flip
          v99 = *(a2[6] as *mut u64);
          v100 = *(&mut a2[6][8] as *mut u64);
          v101 = *(a2[7] as *mut u64);
          v102 = *(&mut a2[7][8] as *mut u64);
          v103 = *(a2[8] as *mut i64);
          v104 = *(&mut a2[8][8] as *mut u64);
          v105 = *(a2[9] as *mut u64);
          v106 = *(&mut a2[9][8] as *mut u64);
          v91 = *(a2[2] as *mut u64);
          v92 = *(&mut a2[2][8] as *mut u64);
          v93 = *(a2[3] as *mut u64);
          v94 = *(&mut a2[3][8] as *mut u64);
          v95 = *(a2[4] as *mut u64);
          v96 = *(&mut a2[4][8] as *mut u64);
          v97 = *(a2[5] as *mut u64);
          v98 = *(&mut a2[5][8] as *mut u64);
          v33._0_16_ = *a2;
          v9._0_16_ = a2[1];
          v61 = v171;
          v72 = v172;
          v73 = v173;
          v21 = v174;
          v124 = v39;
          v125 = v175;
          v126 = v176;
          v127 = v177;
          v13 = v163;
          v14 = v164;
          v15 = v165;
          v16 = v166;
          v17 = v167;
          v18 = v168;
          v19 = v169;
          v20 = v170;
          v55 = v162;
// label_1026182b0:
          if v3 == 2 {
            __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v24,a0 + 0x290);
            if v24 != b'\0' {
              if v24 == 0x7 {
                (**(&mut v109[0x20] as *mut *mut *const ()))(v114._0_8_,CONCAT62(v112,CONCAT11(v111,v110)),v113);
              }
              __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread37trim_unterminated_comment_reply_block(a0 + 0x290);
              __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread22stop_active_generation(a0 + 0x290);
            }
            v68 = *((a0 + 0x2300) as *mut *mut u64);
            if v68 != core::ptr::null_mut__ {
              v57 = *v68;
              *v68 = v57 + 1;
              if 0xffffffffffffffff <= v57 {
                (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
                return;
              }
              v69 = *((a0 + 0x2300) as *mut *mut i64);
              v70 = *((a0 + 0x2308) as *mut *mut *const ());
              v108 = ((v69 as u64) >> 8) as [u8; 7];
              v24 = v69 as u8;
              v57 = *(&mut v70[0x10] as *mut i64) - 1 & 0xfffffffffffffff0;
              v55 = *a4;
              v67 = *(&mut v70[0x50] as *mut *mut *const ());
              v109 = v70;
              if (*v67)(v69 as i64 + v57 + 0x10,v55) == 1 {
                (**(&mut v70[0x48] as *mut *mut *const ()))(v69 as i64 + v57 + 0x10,*a4);
              }
              v55 = *v69;
              *v69 = v55 + -1;
              if v55 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v24);
              }
            }
            if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(a0 + 0x290) & 1 != 0 { // branch-flip
              v65 = 1;
            }
            else {
              v61 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread31user_messages_attach_delta_help(a0 + 0x290,v33._8_8_,v9._0_8_);
              v65 = v61 as u32;
            }
            if v22._0_8_ != 2 { // branch-flip
              v55 = *v83;
              *v83 = v55 + 1;
              if (v55 < 0 || (v55 = *v85, *v85 = v55 + 1, v55 < 0)) {
                (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
                return;
              }
              v26._8_8_ = v84;
              v26._0_8_ = v83 as u64;
              v161 = v85;
              v162 = v86;
              v108 = ((v65 >> 8) as [u8; 3]) as [u8; 7];
              v24 = v65 as u8;
              v109 = core::ptr::null_mut__;
              __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread32begin_assistant_output_for_model(&mut v23,a0 + 0x290,v26,&mut v24,&mut v9[8]);
            }
            else {
              v5._0_16_ = __RNvMsq_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE15copy_from_sliceCs8IpwkmZUuEM_11thread_view(0x107e44e8a,10);
              __RNvMNtCsd3o7nXBhynO_6thread7harnessNtB2_13AgentIdentity3acp(&mut v24,SUB168(v5._0_16_,0),SUB168(v5._0_16_,8));
              __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread32begin_assistant_output_for_agent(&mut v23,a0 + 0x290,&mut v24,&mut v9[8]);
            }
            if v160 == 0x2 {
              v34._0_8_ = v23;
              v108 = ((v34 as u64) >> 8) as [u8; 7];
              v24 = v34 as u8;
              v109 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v35,0x107e44ebc,&mut v24);
              __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v24,v35,s_109637360);
              __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19report_thread_error(a0,&mut v24,a4);
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v34);
              if v33._0_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33._8_8_,v33._0_8_ << 7,8);
              }
              /* kuna: unstructured goto to label_102618684 */ panic!("kuna: unstructured goto to label_102618684");
            }
            memcpy(&mut v36,&mut v23,0x118);
            memcpy(v26,&mut v23,0x118);
            if v11 as *mut i64 != core::ptr::null_mut__ { // branch-flip
              v116 = v152;
              v117 = v153;
              v118 = v154;
              v119 = v155;
              v120 = v156;
              v121 = v157;
              v122 = v158;
              v123 = v159;
              v108 = ((v23 as u64) >> 8) as [u8; 7];
              v24 = v23 as u8;
              v109 = v147;
              v112 = ((v148 as u64) >> 0x10) as [u8; 6];
              v111 = ((v148 as u64) >> 8) as u8;
              v110 = v148 as u8;
              v113 = v149;
              v114._0_16_ = v150._0_16_;
              v115._0_16_ = v151._0_16_;
              v61 = __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread20begin_own_generation(a0 + 0x290,v37,&mut v24);
            }
            else {
              v56 = *a4;
              v55 = **((v56 + 0x278) as *mut *mut i64);
              **((v56 + 0x278) as *mut *mut i64) = v55 + 1;
              if v55 < 0 {
                (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
                return;
              }
              v55 = *((v56 + 0x278) as *mut i64);
              v109 = *((v56 + 0x280) as *mut *mut *const ());
              v108 = ((v55 as u64) >> 8) as [u8; 7];
              v24 = v55 as u8;
              v5._0_16_ = (**(&mut v109[0x48] as *mut *mut *const ()))(v55 + (*(&mut v109[0x10] as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
              v34._0_16_ = v5._0_16_;
              v55 = *((SUB168(v5._0_16_,8) + 0x10) as *mut i64);
              v61 = __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread18request_generation(a0 + 0x290,v37,&mut v23,__RNvMs_NtCsd3o7nXBhynO_6thread10generationNtB4_10UnixTimeMs3now(SUB168(v5._0_16_,0) + (v55 - 1 & 0xfffffffffffffff0) + 0x10,SUB168(v5._0_16_,8)));
              v55 = *(v34._0_8_ as *mut i64);
              *(v34._0_8_ as *mut i64) = v55 + -1;
              LORelease();
              if v55 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v34);
              }
              v55 = *(CONCAT71(v108,v24) as *mut i64);
              *(CONCAT71(v108,v24) as *mut i64) = v55 + -1;
              LORelease();
              if v55 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v24);
              }
            }
            __RNvMsi_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView13notify_editor(a0,*a4);
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a4,*(&mut a4[1] as *mut u32),*((a4 as i64 + 0xc) as *mut u32));
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView29dismiss_linked_location_focus(a0,a4);
            __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView36resolve_running_shells_in_submission(a0,v33._8_8_,v9._0_8_,*a4);
            v47 = v106 as u8;
            v55 = v33._0_8_;
            v56 = v33._8_8_;
            v72 = v9._0_8_;
            if v30 != -1 {
              v34._8_8_ = v87 as u64;
              v34._0_8_ = v30;
              v207 = v88;
              if v89 & 1 != 0 {
                v24 = b'\0';
                __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events10onboarding23OnboardingProgressEventNCNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB1L_10ThreadView26send_with_model_load_graces4_00EB1L_(&mut v24,v34);
              }
              v52 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread27welcome_onboarding_activity(a0 + 0x290);
              if (v90 == 0 && (v52 != 0)) {
                v24 = 0x1;
                __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events10onboarding23OnboardingProgressEventNCNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB1L_10ThreadView26send_with_model_load_graces4_00EB1L_(&mut v24,v34);
              }
              v109 = v87;
              v108 = ((v30 as u64) >> 8) as [u8; 7];
              v24 = v30 as u8;
              v112 = ((v88 as u64) >> 0x10) as [u8; 6];
              v111 = ((v88 as u64) >> 8) as u8;
              v110 = SUB81(v88,0);
              __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events10onboarding29OnboardingActionSelectedEventNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB1P_10ThreadView26send_with_model_load_graces5_0EB1P_(&mut v24);
            }
            v5._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a4 + 0x28,*((a0 + 0x2150) as *mut u32),*((a0 + 0x2154) as *mut u32));
            if (SUB168(v5._0_16_,0) == 0 || ((**((SUB168(v5._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v24), v109 != 0xae9c58ee139bd3d9 as *mut *const () || CONCAT71(v108,v24) != -0x58713a7d42ee8aab)) {
              __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32929,0x1f,0x10962ffc0);
            }
            v108 = SUB167(v5._0_16_,1);
            v24 = SUB161(v5._0_16_,0);
            if v22._0_8_ != 2 { // branch-flip
              __RNvMs8_NtCsd3o7nXBhynO_6thread16request_messagesNtB7_6Thread40collect_messages_before_anchor_for_model(&mut v38,a0 + 0x290,&mut v39,v22,&mut v24,0x1096372d0,__RNvNtCs5yj3heXl1W2_12delta_common13model_catalog41target_model_accepts_reasoning_from_model,*((a0 + 0x28b0) as *mut i64) + 0x10);
            }
            else {
              __RNvMs8_NtCsd3o7nXBhynO_6thread16request_messagesNtB7_6Thread30collect_messages_before_anchor(&mut v38,a0 + 0x290,&mut v39,0,&mut v24,0x1096372d0,0);
            }
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v40,a0 + 0x290);
            v66 = *a4;
            v52 = **((v66 + 0x278) as *mut *mut i64);
            **((v66 + 0x278) as *mut *mut i64) = v52 + 1;
            if v52 < 0 {
              (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
              return;
            }
            v52 = *((v66 + 0x278) as *mut i64);
            v109 = *((v66 + 0x280) as *mut *mut *const ());
            v108 = ((v52 as u64) >> 8) as [u8; 7];
            v24 = v52 as u8;
            v34._0_16_ = (**(&mut v109[0x48] as *mut *mut *const ()))(v52 + (*(&mut v109[0x10] as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
            v69 = SUB168(v34._0_16_,0);
            (**((SUB168(v34._0_16_,8) + 0x18) as *mut *mut *const ()))(v41,v69 as i64 + (*((SUB168(v34._0_16_,8) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
            v54 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate16num_days_from_ce(v41._0_4_);
            v57 = (v41._4_4_ as u32) as u64;
            v4 = (v41._8_4_ as u32) as u64;
            v52 = *v69;
            *v69 = v52 + -1;
            LORelease();
            if v52 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(v34);
            }
            v52 = *(CONCAT71(v108,v24) as *mut i64);
            *(CONCAT71(v108,v24) as *mut i64) = v52 + -1;
            LORelease();
            if v52 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&mut v24);
            }
            (**((*((a0 + 0x2138) as *mut i64) + 0x120) as *mut *mut *const ()))(&mut v24,*((a0 + 0x2130) as *mut i64) + (*((*((a0 + 0x2138) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v40,(v57 + (v54 + -0xaf93b) as i64 * 0x15180) * 1000 + v4 / 1000000,*a4);
            __RNvXNtCsknDSj2gI8Pz_4gpui8executorINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEINtB2_7TaskExtuB1Q_E18detach_and_log_errCs8IpwkmZUuEM_11thread_view(&mut v24,*a4,s_109637300);
            if 4 <= dat_109a3e0f8 {
              v41._0_8_ = v205;
              v34._8_8_ = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt as u64;
              v34._0_8_ = v41 as u64;
              v108 = 0x107e30e;
              v24 = 0xde;
              v109 = 0x15 as *mut *const ();
              v112 = 0x107e3;
              v111 = 0xe;
              v110 = 0xde;
              v113 = 0x15;
              v114._0_8_ = s_109637318 as u64;
              __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECs8IpwkmZUuEM_11thread_view(0x1093978e2,v34,4,&mut v24,0);
            }
            v45 = __RINvXs2J_NtNtCs8Mbv00yxnRz_4core5slice4iterINtB7_4IterNtCsd3o7nXBhynO_6thread17UserMessageAnchorENtNtNtNtBb_4iter6traits8iterator8Iterator4foldjNCINvNtNtB1D_8adapters10filter_map15filter_map_foldRBQ_INtNtNtBb_3ops5range5RangejEjNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB3N_10ThreadView26send_with_model_load_graces7_0NCINvNtB2p_3map8map_foldB3b_jjNCB3G_s8_0NCINvXsK_NtB1B_5accumjNtB5Y_3Sum3sumINtB5g_3MapINtB2n_9FilterMapBF_B3E_EB5F_EE0E0E0EB3N_(v56,v56 + v72 * 0x80,a0 + 0x290,a0 + 0x290);
            v52 = 0;
            loop {
              v66 = v52;
              if v205 * 0x70 == v66 {
                v46 = 1;
                __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(&mut v24,a0 + 0x290);
                v48 = CONCAT62(v112,CONCAT11(v111,v110));
                if CONCAT71(v108,v24) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,CONCAT71(v108,v24) << 4,1);
                }
                __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread4name(&mut v24,a0 + 0x290);
                v52 = CONCAT71(v108,v24);
                if v52 != -1 {
                  if v52 == 0 {
                    /* kuna: unstructured goto to label_102618b88 */ panic!("kuna: unstructured goto to label_102618b88");
                  }
                  /* kuna: unstructured goto to label_102618b7c */ panic!("kuna: unstructured goto to label_102618b7c");
                }
                if (v72 != 0 && (__RNvNtCs8IpwkmZUuEM_11thread_view8composer25heading_title_for_message(v49,a0 + 0x290,v56), v49[0] != -1)) {
                  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateuNCINvMsF_BR_NtBR_6Thread8set_nameNtNtCshxvaOLs88l5_5alloc6string6StringE0ECs8IpwkmZUuEM_11thread_view(a0 + 0x2a0,v49);
                }
                /* kuna: unstructured goto to label_102618b88 */ panic!("kuna: unstructured goto to label_102618b88");
              }
              v52 = v66 + 0x70;
              if !(*((v204 + v66) as *mut i64) != 1) {
                break;
              }
            }
            v46 = 0;
            __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(&mut v24,a0 + 0x290);
            v48 = CONCAT62(v112,CONCAT11(v111,v110));
            if CONCAT71(v108,v24) != 0 {
              v52 = CONCAT71(v108,v24) << 4;
// label_102618b7c:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v52,1);
            }
// label_102618b88:
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView7join_id(v34,a0,*a4);
            if v34._0_4_ & 1 != 0 {
              v2 = v208;
              v12 = v207;
              v5._0_16_ = (**((*((a0 + 0x2108) as *mut i64) + 0x40) as *mut *mut *const ()))(*((a0 + 0x2100) as *mut i64) + (*((*((a0 + 0x2108) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v207,v208,*a4);
              if SUB168(v5._0_16_,0) != 0 {
                v74 = a4[1];
                v73 = *(*(&mut a4[3] as *mut [u8; 16]) as *mut u64);
                v109 = a4[4] as *mut *const ();
                v10._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
                v108 = ((v73 as u64) >> 8) as [u8; 7];
                v24 = v73 as u8;
                v52 = a4[2];
                if (v52 != -1 && (v53 = *((v52 + 8) as *mut i64), *((v52 + 8) as *mut i64) = v53 + 1, v53 < 0)) {
                  (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
                  return;
                }
                v53 = *a4;
                v41._0_16_ = v10._0_16_;
                __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v42,v53,s_109637330);
                v69 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x10,0x180) as *mut i64;
                *v69 = SUB168(v5._0_16_,0);
                v69[1] = SUB168(v5._0_16_,8);
                v69[2] = v12 as i64;
                v69[3] = v2 as i64;
                v69[4] = v74;
                v69[5] = v52;
                v69[6] = v41._0_8_;
                v69[7] = v41._8_8_;
                memcpy(&mut v69[8],&mut v24,0x138);
                *(&mut v69[0x2f] as *mut u8) = 0;
                v59 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x10) as *mut u64;
                *v59 = v69 as u64;
                v59[1] = 0x109630178;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8IpwkmZUuEM_11thread_view(&mut v24,v53 + 0x298,v59,0x10962fff8,s_109637330);
                __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8IpwkmZUuEM_11thread_view(&mut v24);
              }
            }
            v5._0_16_ = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread14resolve_anchor(a0 + 0x290,&mut v39);
            if SUB168(v5._0_16_,0) == 1 {
              v52 = v56;
              if v205 * 0x70 != v66 || v72 == 0 {
                v52 = 0;
              }
              __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView22move_cursor_after_send(a0,SUB168(v5._0_16_,8),v52,a4);
              v44 = v11 as *mut i64 == core::ptr::null_mut__;
              __RNvNtCs5yj3heXl1W2_12delta_common9telemetry22turn_telemetry_context(v43,&mut v39,v11 as *mut i64 == core::ptr::null_mut__);
              if v22._0_8_ != 2 {
                memcpy(&mut v24,v22,0x178);
                v34._8_8_ = v43 as u64;
                v34._0_8_ = a0 + 0x290;
                v207 = &mut v44;
                v209 = &mut v45;
                v210 = &mut v46;
                v211 = &mut v47;
                v212 = &mut v48;
                v208 = &mut v24;
                __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity16MessageSentEventNCNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB1H_10ThreadView26send_with_model_load_gracesc_0EB1H_(v34);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common14model_registry21ResolvedLanguageModelECs8IpwkmZUuEM_11thread_view(&mut v24);
              }
              __RNvMsi_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18clear_undo_history(a0,*a4);
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a4,*(&mut a4[1] as *mut u32),*((a4 as i64 + 0xc) as *mut u32));
              v213 = v196;
              v214 = v197;
              v215 = v198;
              v216 = v199;
              v217 = v200;
              v218 = v201;
              v219 = v202;
              v220 = v203;
              v207 = v190;
              v208 = v191;
              v209 = v192;
              v210 = v193;
              v211 = v194;
              v212 = v195;
              v116 = v182;
              v117 = v183;
              v118 = v184;
              v119 = v185;
              v120 = v186;
              v121 = v187;
              v122 = v188;
              v123 = v189;
              v108 = ((v36 as u64) >> 8) as [u8; 7];
              v24 = v36 as u8;
              v109 = v178;
              v112 = ((v179 as u64) >> 0x10) as [u8; 6];
              v111 = ((v179 as u64) >> 8) as u8;
              v110 = v179 as u8;
              v113 = v180;
              v115._0_16_ = v181._0_16_;
              v41._0_16_ = v43._0_16_;
              v221 = v206;
              __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView23dispatch_assistant_turn(a0,v11,v60,v34,&mut v24,v41,v61,a4);
              __RNvMs3_NtCsd3o7nXBhynO_6thread7harnessNtB7_6Thread17harness_selection(&mut v24,a0 + 0x290);
              v52 = CONCAT71(v108,v24);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread7harness16HarnessSelectionECs8IpwkmZUuEM_11thread_view(&mut v24);
              if v52 == 0 {
                __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView9summarize(a0,0,a4);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread16request_messages7MessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v38);
              if v38 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v204,v38 * 0x70,8);
              }
              if v55 == 0 {
                return;
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v55 << 7,8); // return-dupe
              return;
            }
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107e44e94,0x28,s_109637348);
            /* kuna: unstructured goto to label_102618f28 */ panic!("kuna: unstructured goto to label_102618f28");
          }
        }
        else {
          if v3 != 1 {
            __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView26prepare_message_submission(&mut v24,a0,a4);
            if CONCAT71(v108,v24) <= -2 {
              /* kuna: unstructured goto to label_102618684 */ panic!("kuna: unstructured goto to label_102618684");
            }
            memcpy(v31,&mut v24,600);
            __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView25commit_message_submission(&mut v24,a0,v31,a4);
            if CONCAT71(v108,v24) == -1 {
              /* kuna: unstructured goto to label_102618684 */ panic!("kuna: unstructured goto to label_102618684");
            }
            v26._1_7_ = v108;
            v26[0] = v24;
            v161 = CONCAT62(v112,CONCAT11(v111,v110)) as *mut i64;
            v26._8_8_ = v109 as u64;
            v9._8_8_ = v113;
            v9._0_8_ = v161 as u64;
            v171 = v120;
            v172 = v121;
            v173 = v122;
            v174 = v123;
            v39 = v124;
            v175 = v125;
            v163 = v114._0_8_;
            v164 = v114._8_8_;
            v176 = v126;
            v177 = v127;
            v165 = v115._0_8_;
            v166 = v115._8_8_;
            v167 = v116;
            v168 = v117;
            v169 = v118;
            v170 = v119;
            v162 = v113;
            v61 = v120;
            v72 = v121;
            v73 = v122;
            v21 = v123;
            v13 = v114._0_8_;
            v14 = v114._8_8_;
            v15 = v115._0_8_;
            v16 = v115._8_8_;
            v17 = v116;
            v18 = v117;
            v19 = v118;
            v20 = v119;
            v55 = v113;
            v99 = v120;
            v100 = v121;
            v101 = v122;
            v102 = v123;
            v103 = v124;
            v104 = v125;
            v105 = v126;
            v106 = v127;
            v91 = v114._0_8_;
            v92 = v114._8_8_;
            v93 = v115._0_8_;
            v94 = v115._8_8_;
            v95 = v116;
            v96 = v117;
            v97 = v118;
            v98 = v119;
            v33._0_16_ = v26._0_16_;
            /* kuna: unstructured goto to label_1026182b0 */ panic!("kuna: unstructured goto to label_1026182b0");
          }
          v26._0_16_ = *((*a3 as i64 + 1) as *mut [u8; 16]);
          __RNvMs_NtCsd3o7nXBhynO_6thread16comment_deliveryNtB6_6Thread32prepare_comment_chain_submission(&mut v24,a0 + 0x290,v26);
          if CONCAT71(v108,v24) == -1 {
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(&mut v24,0x107e44e27,99,s_1096372a0);
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18report_local_error(a0,&mut v24,a4);
            /* kuna: unstructured goto to label_102618684 */ panic!("kuna: unstructured goto to label_102618684");
          }
          memcpy(v31,&mut v24,0x250);
          v107 = 0;
          __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView25commit_message_submission(&mut v24,a0,v31,a4);
          if CONCAT71(v108,v24) == -1 {
            /* kuna: unstructured goto to label_102618684 */ panic!("kuna: unstructured goto to label_102618684");
          }
          v171 = v120;
          v172 = v121;
          v173 = v122;
          v174 = v123;
          v39 = v124;
          v175 = v125;
          v176 = v126;
          v177 = v127;
          v163 = v114._0_8_;
          v164 = v114._8_8_;
          v165 = v115._0_8_;
          v166 = v115._8_8_;
          v167 = v116;
          v168 = v117;
          v169 = v118;
          v170 = v119;
          v26._1_7_ = v108;
          v26[0] = v24;
          v161 = CONCAT62(v112,CONCAT11(v111,v110)) as *mut i64;
          v26._8_8_ = v109 as u64;
          v162 = v113;
          v99 = v120;
          v100 = v121;
          v101 = v122;
          v102 = v123;
          v103 = v124;
          v104 = v125;
          v105 = v126;
          v106 = v127;
          v91 = v114._0_8_;
          v92 = v114._8_8_;
          v93 = v115._0_8_;
          v94 = v115._8_8_;
          v95 = v116;
          v96 = v117;
          v97 = v118;
          v98 = v119;
          v9._8_8_ = v113;
          v9._0_8_ = v161 as u64;
          v33._0_16_ = v26._0_16_;
          v55 = v162;
          v13 = v163;
          v14 = v164;
          v15 = v165;
          v16 = v166;
          v17 = v167;
          v18 = v168;
          v19 = v169;
          v20 = v170;
          v61 = v171;
          v72 = v172;
          v73 = v173;
          v21 = v174;
          v124 = v39;
          v125 = v175;
          v126 = v176;
          v127 = v177;
        }
        v177 = v127;
        v176 = v126;
        v175 = v125;
        v39 = v124;
        v174 = v21;
        v173 = v73;
        v172 = v72;
        v171 = v61;
        v170 = v20;
        v169 = v19;
        v168 = v18;
        v167 = v17;
        v166 = v16;
        v165 = v15;
        v164 = v14;
        v163 = v13;
        v162 = v55;
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView29dismiss_linked_location_focus(a0,a4);
        __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView36resolve_running_shells_in_submission(a0,v33._8_8_,v9._0_8_,*a4);
        v23 = -1;
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsd3o7nXBhynO_6thread17UserMessageAnchorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8IpwkmZUuEM_11thread_view(v26,v33);
        v108 = 0;
        v24 = b'\0';
        v61 = __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread42create_subthread_from_committed_submission(a0 + 0x290,&mut v23,v26,&mut v24);
        __RNvMsi_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18clear_undo_history(a0,*a4);
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView21sync_read_only_ranges(a0,a4);
        if v3 & 1 == 0 {
          __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView28move_cursor_to_end_of_thread(a0,a4);
        }
        v139 = v99;
        v140 = v100;
        v141 = v101;
        v142 = v102;
        v143 = v103;
        v144 = v104;
        v145 = v105;
        v146 = v106;
        v131 = v91;
        v132 = v92;
        v133 = v93;
        v134 = v94;
        v135 = v95;
        v136 = v96;
        v137 = v97;
        v138 = v98;
        v128 = v33._0_8_;
        v129 = v33._8_8_;
        v130._0_16_ = v9._0_16_;
        v56 = a4[1];
        v72 = *(*(&mut a4[3] as *mut [u8; 16]) as *mut u64);
        v109 = a4[4] as *mut *const ();
        v5._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
        v108 = ((v72 as u64) >> 8) as [u8; 7];
        v24 = v72 as u8;
        v55 = a4[2];
        if (v55 != -1 && (v52 = *((v55 + 8) as *mut i64), *((v55 + 8) as *mut i64) = v52 + 1, v52 < 0)) {
          (*(SoftwareBreakpoint(1,0x102618f10) as *mut *const ()))();
          return;
        }
        v52 = *a4;
        v26._0_16_ = v5._0_16_;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v24,v52,s_1096372b8);
        v59 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x3d8) as *mut u64;
        v59[0x21] = v116;
        v59[0x22] = v117;
        v59[0x23] = v118;
        v59[0x24] = v119;
        v59[0xc] = v139;
        v59[0xd] = v140;
        v59[0xe] = v141;
        v59[0xf] = v142;
        v59[0x10] = v143;
        v59[0x11] = v144;
        v59[0x12] = v145;
        v59[0x13] = v146;
        v59[4] = v131;
        v59[5] = v132;
        v59[6] = v133;
        v59[7] = v134;
        v59[8] = v135;
        v59[9] = v136;
        v59[10] = v137;
        v59[0xb] = v138;
        *v59 = v128;
        v59[1] = v129;
        v59[2] = v130._0_8_;
        v59[3] = v130._8_8_;
        v59[0x15] = v56;
        v59[0x17] = v26._0_8_;
        v59[0x18] = v26._8_8_;
        v59[0x1f] = v115._0_8_;
        v59[0x20] = v115._8_8_;
        v6._1_7_ = v108;
        v6[0] = v24;
        v6._8_8_ = v109 as u64;
        v8[1] = v111;
        v8[0] = v110;
        v8._2_6_ = v112;
        v8._8_8_ = v113;
        *(&mut v59[0x19] as *mut [u8; 16]) = v6._0_16_;
        v59[0x14] = v61;
        v59[0x16] = v55;
        v59[0x25] = v120;
        *(&mut v59[0x1b] as *mut [u8; 16]) = v8._0_16_;
        *(&mut v59[0x1d] as *mut [u8; 16]) = v114._0_16_;
        *(&mut v59[0x7a] as *mut u8) = 0;
        v60 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(8,0x10) as *mut i64;
        *v60 = v59 as i64;
        v60[1] = 0x109630158;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8IpwkmZUuEM_11thread_view(&mut v24,v52 + 0x298,v60,0x10962fff8,s_1096372b8);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8IpwkmZUuEM_11thread_view(v71);
        v7._1_7_ = v108;
        v7[0] = v24;
        v7._8_8_ = v109 as u64;
        *v71 = v7._0_16_;
// label_102618684:
        if 1 <= v30 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v30,1);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs5yj3heXl1W2_12delta_common14model_registry21ResolvedLanguageModelEECs8IpwkmZUuEM_11thread_view(v22);
        if v11 as *mut i64 != core::ptr::null_mut__ {
          v55 = *(v11 as *mut i64);
          *(v11 as *mut i64) = v55 + -1;
          if v55 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v32);
            return;
          }
          return;
        }
        return;
      }
      v26._0_8_ = v55;
      __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCs6SvTSpOxgPN_6anyhow5ErrorNtB5_12SpecToString14spec_to_stringCs8IpwkmZUuEM_11thread_view(v22,v26);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&mut v24,v22,s_109637288);
      __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v24,*a4);
      __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15set_local_error(a0,&mut v24,a4);
      v60 = v26 as *mut i64;
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v60);
  }
// label_102617a4c:
  v55 = *(*a2 as *mut i64);
  if v55 == -1 || v55 == 0 {
    return;
  }
  v56 = *((*a2 as i64 + 8) as *mut i64);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v55 << 7,8);
  return;
}