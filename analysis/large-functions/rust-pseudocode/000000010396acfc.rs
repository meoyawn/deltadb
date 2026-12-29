// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10396acfc
// Symbol: __RNvMs_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB4_10RoleAvatar14render_content
// Demangled: <delta_common::role_avatar::RoleAvatar>::render_content

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB4_10RoleAvatar14render_content(mut a0: [u8; 16], mut a1: *mut u64, mut a2: *mut u64, mut a3: u64, mut a4: i64)
{
  let mut v1: u8; // w8
  let mut v2: u16; // w20
  let mut v3: *mut u64; // stack - 0xaf0 | x8 | x9
  let mut v4: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x2a60 | stack - 0x5c0 | stack - 0xaf0 | stack - 0xce0 | x10 | x22 | x9
  let mut v5: [u8; 16]; // q4 | stack - 0x1d38
  let mut v6: [u8; 16]; // q3 | stack - 0x1d30
  let mut v7: [u8; 16]; // q1 | stack - 0x1d18 | stack - 0x1d20
  let mut v8: [u8; 16]; // q2 | stack - 0x1d10
  let mut v9: [u8; 16]; // q1 | stack - 0x29d0 | stack - 0xaef | stack - 0xaf0
  let mut v10: [u8; 16]; // q0 | stack - 0x29c0
  let mut v11: [u8; 8]; // q0 | stack - 0x2900 | w8
  let mut v12: [u8; 16]; // q0 | stack - 0x1d50 | stack - 0x1d68 | stack - 0x1d80
  let mut v13: [u8; 16]; // q0 | q8 | stack - 0x1cdf | x1:x0
  let mut v14: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0xcd8 | x20 | x21
  let mut v15: [u8; 16]; // d0 | stack - 0x2a60 | stack - 0x5c0 | x10 | x9
  let mut v16: *mut *mut *mut *mut *mut *mut u64; // stack - 0xaef | stack - 0xaf0 | w8
  let mut v17: [u8; 8]; // q0 | q1 | ram 0x109754c50 | stack - 0x1ce0 | w8 | x8 | x9
  let mut v18: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x2a60 | stack - 0x5c0 | stack - 0xce0 | x10 | x22 | x24 | x8 | x9
  let mut v19: u8; // stack - 0x2368 | w8
  let mut v20: [u8; 32]; // stack - 0xb50
  let mut v21: [u8; 16]; // q0 | stack - 0x1cf8 | stack - 0x5c0
  let mut v22: [u8; 1016]; // stack - 0x17b0
  let mut v23: [u8; 32]; // stack - 0x1280
  let mut v24: [u8; 119]; // stack - 0xf8
  let mut v25: [u8; 432]; // stack - 0x1220
  let mut v26: [u8; 200]; // stack - 0x1c0
  let mut v27: [u8; 320]; // stack - 0xe20
  let mut v28: [u8; 32]; // q0 | q1 | stack - 0xc10 | stack - 0xcd0 | stack - 0xce0
  let mut v29: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x1d40 | stack - 0x1d58 | stack - 0x1d70 | stack - 0x5c0 | stack - 0xaf0 | stack - 0xce0 | x22 | x8
  let mut v30: [u8; 104]; // stack - 0x1818
  let mut v31: [u8; 8]; // stack - 0x248 | w8
  let mut v32: [u8; 104]; // stack - 0x628
  let mut v33: *mut [u8; 16]; // stack - 0x280 | x0 | x20 | x21 | x8
  let mut v34: u64; // d0 | stack - 0x29e8
  let mut v35: [u8; 32]; // stack - 0x2330
  let mut v36: [u8; 608]; // stack - 0x22d0
  let mut v37: [u8; 200]; // stack - 0x1ed0
  let mut v38: [u8; 104]; // stack - 0x1e08
  let mut v39: [u8; 16]; // d0 | stack - 0x1da0 | stack - 0x5c0 | stack - 0xcc8 | x10 | x12
  let mut v40: u8; // stack - 0x2350 | w10 | w8
  let mut v41: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d70 | x22
  let mut v42: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2a30 | stack - 0x2a60 | x9
  let mut v43: *mut i64; // stack - 0x28f8 | x8
  let mut v44: [u8; 1016]; // stack - 0x2898
  let mut v45: [u8; 200]; // stack - 0x6f0
  let mut v46: u64; // d0 | d1 | q0 | stack - 0x590 | stack - 0xbe0 | stack - 0xcb0 | w8
  let mut v47: u64; // d0 | q0 | q1 | stack - 0x568 | stack - 0xbb8 | stack - 0xc88
  let mut v48: u64; // d1 | q0 | stack - 0x540 | stack - 0xc60
  let mut v49: i64; // d0 | q0 | stack - 0x518 | stack - 0xc38
  let mut v50: [u8; 32]; // stack - 0xbb0
  let mut v51: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d58 | x22
  let mut v52: *mut i64; // d0 | q0 | q1 | stack - 0x588 | stack - 0xbd8 | stack - 0xca8 | x8
  let mut v53: *mut i64; // stack - 0x2360 | x8
  let mut v54: [*mut i64; 2]; // stack - 0x2348 | x8
  let mut v55: [u8; 17]; // stack - 0x81
  let mut v56: bool; // tmpzr | w24 | zr
  let mut v57: i64; // stack - 0x1c8 | stack - 0x2358 | tmp_ldxn | x21 | x27 | x8 | x9
  let mut v58: u32; // w0
  let mut v59: u64; // d0 | stack - 0x1ce0 | stack - 0xc78 | x0 | x21
  let mut v60: *mut u8; // x0
  let mut v61: *mut [u8; 16]; // x0 | x20 | x21
  let mut v62: *mut [u8; 16]; // x0 | x20
  let mut v63: *mut u8; // x1
  let mut v64: i64; // tmp_ldxn | x1 | x8
  let mut v65: *mut i64; // x8
  let mut v66: *mut i64; // x0 | x20
  let mut v67: u8; // w22
  let mut v68: u64; // x10 | x11 | x22 | x9
  let mut v69: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x1d40 | stack - 0x1d58 | stack - 0x1d70 | stack - 0x2a40 | stack - 0x2a58 | stack - 0x4e8 | stack - 0x5a0 | stack - 0x5c0 | stack - 0xaf0 | stack - 0xcd0 | stack - 0xcd8 | stack - 0xce0 | x10 | x11 | x20 | x21 | x22 | x23 | x28 | x8 | x9
  let mut v70: u64; // x22 | x23
  let mut v71: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0xcd0 | x23
  let mut v72: [u8; 16]; // d0 | q0 | x1:x0
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0
  let mut v75: u64; // q0
  let mut v76: f32; // s0 | s8
  let mut v77: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x2a58 | x10 | x11
  let mut v78: [u8; 16]; // d1 | q1 | stack - 0x2a50
  let mut v79: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2a40 | stack - 0x5a0 | x8 | x9
  let mut v80: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2a28 | stack - 0x2a40 | stack - 0x2a58 | x10 | x8
  let mut v81: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1da0 | stack - 0x2a20 | x10
  let mut v82: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d98 | stack - 0x2a18 | x11
  let mut v83: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d90 | stack - 0x2a10 | x12
  let mut v84: u64; // stack - 0x2a08
  let mut v85: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d90 | stack - 0x1d98 | stack - 0x2a00 | x11 | x12
  let mut v86: u64; // stack - 0x29f8
  let mut v87: u64; // stack - 0x29f0
  let mut v88: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x29e0
  let mut v89: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x29d8 | x8
  let mut v90: u64; // d0 | stack - 0x29b0 | stack - 0xad0
  let mut v91: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x29a8 | stack - 0xac8
  let mut v92: u64; // d1 | stack - 0x29a0 | stack - 0xac0
  let mut v93: u64; // q1 | stack - 0x2998 | stack - 0xab8
  let mut v94: u64; // d1 | stack - 0x2990 | stack - 0xab0
  let mut v95: u64; // q1 | stack - 0x2988 | stack - 0xaa8
  let mut v96: u64; // d0 | stack - 0x2980 | stack - 0xaa0
  let mut v97: u64; // q0 | stack - 0x2978 | stack - 0xa98
  let mut v98: u64; // d0 | stack - 0x2970 | stack - 0xa90
  let mut v99: u64; // q0 | stack - 0x2968 | stack - 0xa88
  let mut v100: u64; // d1 | stack - 0x2960 | stack - 0xa80
  let mut v101: u64; // q1 | stack - 0x2958 | stack - 0xa78
  let mut v102: u64; // d1 | stack - 0x2950 | stack - 0xa70
  let mut v103: u64; // q1 | stack - 0x2948 | stack - 0xa68
  let mut v104: u64; // d0 | stack - 0x2940 | stack - 0xa60
  let mut v105: u64; // q0 | stack - 0x2938 | stack - 0xa58
  let mut v106: u64; // d0 | stack - 0x2930 | stack - 0xa50
  let mut v107: u64; // q0 | stack - 0x2928 | stack - 0xa48
  let mut v108: u64; // d1 | stack - 0x2920 | stack - 0xa40
  let mut v109: u64; // q1 | stack - 0x2918 | stack - 0xa38
  let mut v110: u64; // d0 | stack - 0x2910 | stack - 0xa30
  let mut v111: u64; // q0 | stack - 0x2908 | stack - 0xa28
  let mut v112: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x28f0 | stack - 0x5b0 | stack - 0xae0 | x8
  let mut v113: u64; // stack - 0x28c0
  let mut v114: u32; // s8 | stack - 0x28a8
  let mut v115: i64; // stack - 0x24a0 | x8
  let mut v116: [u8; 7]; // stack - 0x2367
  let mut v117: i64; // stack - 0x2358 | x21 | x8
  let mut v118: [u8; 7]; // stack - 0x234f
  let mut v119: u8; // stack - 0x2338 | w8
  let mut v120: u8; // stack - 0x2337 | w9
  let mut v121: u16; // stack - 0x2336 | w10
  let mut v122: u32; // stack - 0x2310
  let mut v123: u32; // stack - 0x22e8
  let mut v124: u64; // stack - 0x2070
  let mut v125: i64; // stack - 0x1c8 | stack - 0x1ed8 | x27
  let mut v126: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x1d98 | x11 | x13
  let mut v127: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d90 | stack - 0x5b0 | stack - 0xae0 | x11 | x12 | x8
  let mut v128: [u8; 16]; // q0 | stack - 0x1d50 | stack - 0x1d68 | stack - 0x1d80 | stack - 0xcd8
  let mut v129: [u8; 16]; // q0 | stack - 0x1d50
  let mut v130: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x1d40 | stack - 0x1d58 | stack - 0x1d70 | stack - 0x5c0 | stack - 0xce0 | x22
  let mut v131: u64; // stack - 0x1d38
  let mut v132: u64; // stack - 0x1d30
  let mut v133: *mut *mut *mut *mut *mut *mut u64; // stack - 0x1d28
  let mut v134: u64; // stack - 0x1d20
  let mut v135: u64; // stack - 0x1d18
  let mut v136: u64; // d0 | stack - 0x1d10 | stack - 0xcb0
  let mut v137: *mut i64; // q0 | stack - 0x1d08 | stack - 0xca8
  let mut v138: u64; // stack - 0x1d00 | stack - 0xca0 | x8
  let mut v139: *mut u8; // stack - 0x1ce8 | x8
  let mut v140: i64; // stack - 0x1cd8 | x9
  let mut v141: [u8; 16]; // q1 | ram 0x109754c60 | stack - 0x1cd0 | x8
  let mut v142: u32; // stack - 0x1cc0
  let mut v143: u32; // stack - 0x1c98
  let mut v144: i64; // stack - 0x13b8 | x8
  let mut v145: u32; // stack - 0x1260
  let mut v146: u32; // stack - 0x1238
  let mut v147: u64; // stack - 0x1070
  let mut v148: i64; // stack - 0xe28 | x28
  let mut v149: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0xcd8 | x10 | x20 | x21
  let mut v150: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x5b0 | stack - 0xcd0 | x23 | x9
  let mut v151: u8; // stack - 0xcc8 | w8
  let mut v152: [u8; 7]; // stack - 0xcc7
  let mut v153: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x1d98 | stack - 0x5a0 | stack - 0xcc0
  let mut v154: *mut u8; // d0 | q0 | stack - 0x598 | stack - 0xcb8
  let mut v155: u64; // d0 | d1 | q0 | stack - 0x580 | stack - 0xbd0 | stack - 0xca0 | x8
  let mut v156: u64; // q0 | q1 | stack - 0x578 | stack - 0xc98
  let mut v157: u64; // d0 | d1 | stack - 0x570 | stack - 0xbc0 | stack - 0xc90
  let mut v158: u64; // d0 | q0 | stack - 0x560 | stack - 0xc80
  let mut v159: u64; // d0 | q0 | stack - 0x558 | stack - 0xc78 | x21
  let mut v160: u64; // d1 | q0 | stack - 0x550 | stack - 0xc70
  let mut v161: *mut u8; // d0 | stack - 0xc68
  let mut v162: u64; // d0 | q1 | stack - 0x538 | stack - 0xc58
  let mut v163: u64; // d0 | q0 | stack - 0x530 | stack - 0xc50
  let mut v164: u64; // d0 | q0 | stack - 0x528 | stack - 0xc48
  let mut v165: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0xc40
  let mut v166: *mut u8; // q0 | q1 | stack - 0xad8 | stack - 0xc30
  let mut v167: u64; // d0 | q1 | stack - 0x508 | stack - 0xad0 | stack - 0xc28
  let mut v168: u64; // d0 | q0 | stack - 0x500 | stack - 0xc20
  let mut v169: u64; // q0 | stack - 0x4f8 | stack - 0xc18 | x11
  let mut v170: u32; // stack - 0xbf0
  let mut v171: u32; // stack - 0xbec
  let mut v172: u64; // q0 | stack - 0xbe8
  let mut v173: u64; // d1 | stack - 0xbe0
  let mut v174: *mut i64; // q1 | stack - 0xbd8
  let mut v175: u64; // d0 | stack - 0xbd0
  let mut v176: u32; // stack - 0xbc8
  let mut v177: u32; // stack - 0xbc4
  let mut v178: u64; // d1 | stack - 0xbc0
  let mut v179: u64; // q1 | stack - 0xbb8
  let mut v180: u32; // stack - 0xb90
  let mut v181: u32; // stack - 0xb68
  let mut v182: u32; // stack - 0xb30
  let mut v183: u32; // stack - 0xb08
  let mut v184: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0xae8 | x10 | x9
  let mut v185: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x1da0 | stack - 0x29d8 | stack - 0x5c0 | stack - 0xae0 | x12 | x8
  let mut v186: *mut u8; // q1 | stack - 0xad8 | x13 | x8
  let mut v187: u64; // d0 | stack - 0xad0
  let mut v188: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x1d90 | stack - 0x1d98 | stack - 0x2a40 | stack - 0x2a58 | stack - 0x5b0 | stack - 0xac8 | stack - 0xae0 | x10 | x11 | x13 | x8
  let mut v189: u64; // d1 | stack - 0xac0
  let mut v190: u64; // q1 | stack - 0xab8
  let mut v191: u64; // d1 | stack - 0xab0
  let mut v192: u64; // q1 | stack - 0xaa8
  let mut v193: u64; // d0 | stack - 0xaa0
  let mut v194: u64; // q0 | stack - 0xa98
  let mut v195: u64; // d0 | stack - 0xa90
  let mut v196: u64; // q0 | stack - 0xa88
  let mut v197: u64; // d1 | stack - 0xa80
  let mut v198: u64; // q1 | stack - 0xa78
  let mut v199: u64; // d1 | stack - 0xa70
  let mut v200: u64; // q1 | stack - 0xa68
  let mut v201: u64; // d0 | stack - 0xa60
  let mut v202: u64; // q0 | stack - 0xa58
  let mut v203: u64; // d0 | stack - 0xa50
  let mut v204: u64; // q0 | stack - 0xa48
  let mut v205: u64; // d1 | stack - 0xa40
  let mut v206: u64; // q1 | stack - 0xa38
  let mut v207: u64; // d0 | stack - 0xa30
  let mut v208: u64; // q0 | stack - 0xa28
  let mut v209: i64; // stack - 0x1c8 | stack - 0x6f8 | x25
  let mut v210: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x2a58 | stack - 0x5b8 | stack - 0xae8 | stack - 0xaf0 | x8 | x9
  let mut v211: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x5b0 | stack - 0xae0 | stack - 0xcd0 | x8 | x9
  let mut v212: *mut *const (); // d0 | stack - 0x5a8 | x8
  let mut v213: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x5a0 | stack - 0xcc0 | x0 | x24 | x8
  let mut v214: *mut u8; // d0 | q0 | stack - 0x598 | stack - 0xcb8 | x8
  let mut v215: u64; // d1 | q0 | stack - 0x590 | stack - 0xcb0
  let mut v216: *mut i64; // d0 | q1 | stack - 0x588 | stack - 0xca8
  let mut v217: u64; // d1 | q0 | stack - 0x580 | stack - 0xca0
  let mut v218: [u8; 16]; // d0 | q0 | q1 | stack - 0x578 | stack - 0xc90 | stack - 0xc98
  let mut v219: u64; // d0 | q0 | stack - 0x568 | stack - 0xc88
  let mut v220: u64; // d0 | q0 | stack - 0x560 | stack - 0xc80
  let mut v221: u64; // d0 | q0 | stack - 0x558 | stack - 0xc78
  let mut v222: u64; // d1 | q0 | stack - 0x550 | stack - 0xc70
  let mut v223: u64; // q1 | stack - 0x548
  let mut v224: u64; // d1 | q0 | stack - 0x540 | stack - 0xc60
  let mut v225: u64; // d0 | q1 | stack - 0x538 | stack - 0xc58
  let mut v226: u64; // d0 | q0 | stack - 0x530 | stack - 0xc50
  let mut v227: u64; // d0 | q0 | stack - 0x528 | stack - 0xc48
  let mut v228: u64; // d0 | stack - 0x520
  let mut v229: i64; // d0 | q0 | stack - 0x518 | stack - 0xc38
  let mut v230: u64; // d1 | stack - 0x510
  let mut v231: u64; // d0 | q1 | stack - 0x508 | stack - 0xc28
  let mut v232: u64; // d0 | q0 | stack - 0x500 | stack - 0xc20
  let mut v233: u64; // q0 | stack - 0x4f8 | stack - 0xc18 | x11
  let mut v234: u64; // stack - 0x4f0
  let mut v235: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e8 | stack - 0xcd0 | stack - 0xce0 | x23 | x8 | x9
  let mut v236: u64; // stack - 0x278
  let mut v237: u8; // stack - 0x270 | w8
  let mut v238: u64; // stack - 0x240 | x20 | x28
  let mut v239: u8; // stack - 0x238
  let mut v240: *mut u8; // stack - 0x230
  let mut v241: u64; // stack - 0x228
  let mut v242: i64; // stack - 0x1c8 | stack - 0xe28 | x25 | x27 | x28
  
  v76 = SUB164(a0._0_16_,0);
  v147 = 0;
  v124 = 0;
  v15 = core::ptr::null_mut__;
  v70 = *a2;
  v57 = v70 - 2;
  if v57 != 0 { // branch-flip
    v79 = core::ptr::null_mut__;
// label_10396aea8:
    v13._0_16_ = ZEXT416(((v76 * 1.12) as i32) as u32);
    if v70 <= 1 {
      v57 = 1;
    }
    if v57 == 0 {
      v69 = v77;
      v4 = v15;
      if v79 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v69 = v79;
        v4 = &mut v15 as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      if a2[0x11] as *mut *mut *mut *mut *mut *mut u64 != core::ptr::null_mut__ { // branch-flip
        v59 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread15actor_locations(a2[7]);
        v17._0_8_ = v59 as [u8; 8];
        v72._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 + 0x28,*(&mut a2[3] as *mut u32),*((a2 as i64 + 0x1c) as *mut u32));
        if (SUB168(v72._0_16_,0) == core::ptr::null_mut__ || ((**((SUB168(v72._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18), v210 as *mut *mut *mut *mut *mut *mut *mut u64 != 0xae9c58ee139bd3d9 as *mut *mut *mut *mut *mut *mut *mut u64 || v18 != 0xa78ec582bd117555 as *mut *mut *mut *mut *mut *mut *mut u64)) {
          /* kuna: unstructured goto to label_10396c210 */ panic!("kuna: unstructured goto to label_10396c210");
        }
        v210 = &mut v4[v69 as i64] as *mut *mut *mut *mut *mut *mut *mut u64;
        v212 = &mut a2[3] as *mut *const ();
        v214 = v17;
        v185 = core::ptr::null_mut__;
        v18 = v4;
        v211 = &mut a2[0x11] as *mut *mut *mut *mut *mut *mut *mut u64;
        v213 = SUB168(v72._0_16_,0);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs5yj3heXl1W2_12delta_common19client_device_badge17ClientDeviceBadgeEj4_EINtNtNtNtBO_4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2H_8adapters3map3MapINtNtNtBO_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread4user4UserEENCNvMs0_NtB1p_11role_avatarNtB5x_11LineAuthors13device_badgess_0EEB1p_(&mut v16,&mut v18);
        v39 = CONCAT71(v16._1_7_,v16 as u8) as *mut *mut *mut *mut *mut *mut *mut u64;
        v126 = v184 as *mut *mut *mut *mut *mut *mut *mut u64;
        v127 = v185;
        v57 = *(v17._0_8_ as *mut i64);
        *(v17._0_8_ as *mut i64) = v57 + -1;
        LORelease();
        if v57 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsd3o7nXBhynO_6thread13ActorLocationINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEE9drop_slowB2j_(v17);
        }
      }
      else {
        v211 = core::ptr::null_mut__;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs5yj3heXl1W2_12delta_common19client_device_badge17ClientDeviceBadgeEj4_EINtNtNtNtBO_4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2H_8adapters3map3MapINtNtNtBO_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread4user4UserEENCNvMs0_NtB1p_11role_avatarNtB5x_11LineAuthors13device_badges0EEB1p_(&mut v18,v4,&mut v4[v69 as i64]);
        v39 = v18;
        v126 = v210 as *mut *mut *mut *mut *mut *mut *mut u64;
        v127 = v211;
      }
      v69 = v77;
      v4 = v15;
      if v79 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v69 = v79;
        v4 = &mut v15 as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      v184 = &mut v4[v69 as i64] as *mut *mut *mut *mut *mut *mut *mut u64;
      v188 = v126;
      v185 = v39;
      if v127 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v188 = v127;
        v185 = &mut v39 as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      v186 = (v185 as i64 + v188 as i64) as *mut u8;
      if v69 <= v188 {
        v188 = v69;
      }
      v16._1_7_ = ((v4 as u64) >> 8) as [u8; 7];
      v16._0_1_ = v4 as u8;
      v187 = 0;
      v18 = core::ptr::null_mut__;
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecATNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBO_19client_device_badge17ClientDeviceBadgeEEj5_EINtNtNtNtB1Q_4iter6traits7collect6ExtendBJ_E6extendINtNtNtB3l_8adapters3map3MapINtNtB48_3zip3ZipINtNtNtB1Q_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread4user4UserEEINtNtB48_6copied6CopiedIB4N_B1L_EEENCNvMs_NtBO_11role_avatarNtB72_10RoleAvatar14render_content0EEBO_(&mut v18,&mut v16);
      v165 = v228 as *mut *mut *mut *mut *mut *mut *mut u64;
      v49 = v229;
      v166 = v230 as *mut u8;
      v167 = v231;
      v168 = v232;
      v169 = v233;
      v158 = v220;
      v159 = v221;
      v160 = v222;
      v161 = v223 as *mut u8;
      v163 = v226;
      v164 = v227;
      v48 = v224;
      v162 = v225;
      v153 = v213;
      v154 = v214;
      v46 = v215;
      v52 = v216;
      v157 = v218._8_8_;
      v47 = v219;
      v155 = v217;
      v156 = v218._0_8_;
      v152 = ((v212 as u64) >> 8) as [u8; 7];
      v151 = v212 as u8;
      v150 = v211;
      v149 = v210 as *mut *mut *mut *mut *mut *mut *mut u64;
      v29 = v18;
      v80 = v77;
      v42 = v15;
      if v79 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v80 = v79;
        v42 = &mut v15 as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      v80 = &mut v42[v80 as i64];
      v83 = v127;
      v85 = v126;
      if v127 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v83 = core::ptr::null_mut__;
        v85 = v127;
      }
      v82 = core::ptr::null_mut__;
      if v127 <= (0x4 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v82 = v126;
      }
      v81 = v39;
      v84 = 0;
      v86 = 0;
      v87 = 0;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs5yj3heXl1W2_12delta_common12avatar_group23AvatarGroupTooltipEntryEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2K_3zip3ZipINtNtNtB2O_5slice4iter4IterINtNtB6_4sync3ArcNtNtCsd3o7nXBhynO_6thread4user4UserEEINtCsbBzRLphz2l6_8smallvec8IntoIterAINtNtB2O_6option6OptionNtNtB15_19client_device_badge17ClientDeviceBadgeEj4_EENCNvMs_NtB15_11role_avatarNtB6Z_10RoleAvatar14render_contents_0EE9from_iterB15_(&mut v19,&mut v42);
      v69 = v150;
      if v29 <= (0x5 as *mut *mut *mut *mut *mut *mut *mut u64) {
        v69 = v29;
      }
      if v69 != core::ptr::null_mut__ { // branch-flip
        v227 = v164;
        v228 = v165 as u64;
        v229 = v49;
        v230 = v166 as u64;
        v231 = v167;
        v232 = v168;
        v219 = v47;
        v220 = v158;
        v221 = v159;
        v222 = v160;
        v223 = v161 as u64;
        v224 = v48;
        v225 = v162;
        v226 = v163;
        v212 = CONCAT71(v152,v151) as *mut *const ();
        v213 = v153;
        v214 = v154;
        v215 = v46;
        v216 = v52;
        v217 = v155;
        v218._8_8_ = v157;
        v218._0_8_ = v156;
        v18 = v29;
        if v29 <= (0x5 as *mut *mut *mut *mut *mut *mut *mut u64) {
          v18 = core::ptr::null_mut__;
        }
        v211 = core::ptr::null_mut__;
        if v29 <= (0x5 as *mut *mut *mut *mut *mut *mut *mut u64) {
          v211 = v150;
        }
        v210 = v149 as *mut *const ();
        v233 = v169;
        v234 = 0;
        v16._1_7_ = 0;
        v16._0_1_ = b'\0';
        v235 = v69;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecATNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBO_19client_device_badge17ClientDeviceBadgeEEj5_EINtNtNtNtB1Q_4iter6traits7collect6ExtendBJ_E6extendINtB6_8IntoIterBI_EEBO_(&mut v16,&mut v18);
        v106 = v203;
        v107 = v204;
        v108 = v205;
        v109 = v206;
        v110 = v207;
        v111 = v208;
        v98 = v195;
        v99 = v196;
        v100 = v197;
        v101 = v198;
        v102 = v199;
        v103 = v200;
        v104 = v201;
        v105 = v202;
        v90 = v187;
        v91 = v188;
        v92 = v189;
        v93 = v190;
        v94 = v191;
        v95 = v192;
        v96 = v193;
        v97 = v194;
        v10._8_8_ = v186 as u64;
        v10._0_8_ = v185 as u64;
        v9._1_7_ = v16._1_7_;
        v9[0] = v16 as u8;
        v9._8_8_ = v184 as u64;
        v113 = 0xffffffffffffffff;
        v11[0] = 0xff;
        v56 = v117 == 0;
        v114 = SUB164(v13._0_16_,0);
        if v117 != 0 {
          v185 = a2[0x12] as *mut *mut *mut *mut *mut *mut *mut u64;
          v16._1_7_ = 0x1082928;
          v16._0_1_ = b'b';
          v184 = 0xc as *mut *const ();
          __RINvMs_NtCs5yj3heXl1W2_12delta_common12avatar_groupNtB5_11AvatarGroup7tooltipTRejEEB7_(&mut v18,v9,&mut v16,&mut v19);
          memcpy(v9,&mut v18,0x130);
          __RNvNtCs5yj3heXl1W2_12delta_common11role_avatar32format_message_timestamp_for_app(&mut v16,a2[1],a2[2],a4);
          if v16 as u8 != 0xff {
            v18 = CONCAT71(v16._1_7_,v16 as u8) as *mut *mut *mut *mut *mut *mut *mut u64;
            v210 = v184;
            v211 = v185;
            if (v11[0] != 0xff && (0x19 <= v11[0])) {
              v57 = *v43;
              *v43 = v57 + -1;
              LORelease();
              if v57 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v43);
              }
            }
            v43 = v210 as *mut i64;
            v11._0_8_ = v18 as u64;
            v112 = v211;
          }
        }
        __RNvXs1_NtCs5yj3heXl1W2_12delta_common12avatar_groupNtB5_11AvatarGroupNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v34,v9,s_1097555b8);
        v1 = *(&mut a2[0x13] as *mut u8);
      }
      else {
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v18,s_1097556a8);
        v57 = (SUB164(v13._0_16_,0) as u64) << 0x20;
        *((v242 + 0x1e8) as *mut i64) = v57;
        *((v242 + 0x1f0) as *mut i64) = v57;
        memcpy(&mut v16,&mut v18,0x3f8);
        memcpy(v45,v26,0x130);
        *((v242 + 0x130) as *mut u64) = 0x461c3c0000000000;
        *((v242 + 0x138) as *mut u64) = 0x461c3c0000000000;
        *((v242 + 0x140) as *mut u64) = 0x461c3c0000000000;
        *((v242 + 0x148) as *mut u64) = 0x461c3c0000000000;
        *((v242 + 0x27c) as *mut u8) = 4;
        __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(&mut v18,*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a4) as *mut i64) + 0x4ac);
        *((v242 + 0x150) as *mut u64) = 0;
        *((v242 + 0x158) as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v18;
        *((v242 + 0x160) as *mut *mut *const ()) = v210;
        v72._0_16_ = ZEXT816(0);
        *((v242 + 0x168) as *mut [u8; 16]) = v72._0_16_;
        *((v242 + 0x178) as *mut [u8; 16]) = v72._0_16_;
        *((v242 + 0x188) as *mut [u8; 16]) = v72._0_16_;
        v209 = v242;
        __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v17,199);
        v143 = 0x3f400000;
        v142 = 0xe;
        __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v18,v17,0x10975f0c8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v32,&mut v18);
        memcpy(&mut v18,&mut v16,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v34,&mut v18);
        v56 = 1;
        v1 = *(&mut a2[0x13] as *mut u8);
      }
      if v1 != 0xff {
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v44,s_1097555d0);
        *((v115 + 0x275) as *mut u8) = 0;
        v57 = (SUB164(v13._0_16_,0) as u64) << 0x20;
        *((v115 + 0x1e8) as *mut i64) = v57;
        *((v115 + 0x1f0) as *mut i64) = v57;
        memcpy(&mut v18,v44,0x530);
        v184 = v88 as *mut *const ();
        v16._1_7_ = ((v34 as u64) >> 8) as [u8; 7];
        v16._0_1_ = v34 as u8;
        v185 = v89;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v24,&mut v16);
        memcpy(&mut v16,&mut v18,0x530);
        v2 = *(&mut a2[0x13] as *mut u16);
        v17._0_16_ = *((*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a4) as *mut i64) + 0x84c) as *mut [u8; 16]);
        __RNvMNtCs5yj3heXl1W2_12delta_common11role_avatarNtB2_19SubthreadVisualKind19render_avatar_badge(&mut v18,v13._0_16_,__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size(a3),v2,v17,a4);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(v17,&mut v18);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v32,v17);
        memcpy(v17,&mut v16,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v34,v17);
      }
      if v56 {
        if v117 != 0 {
          v66 = &mut v53[8];
          v57 = v117;
          loop {
            if v66[-8] != -2 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v66[-8]);
            }
            if 0x19 <= *(&mut v66[-4] as *mut u8) {
              v65 = v66[-3] as *mut i64;
              v64 = *v65;
              *v65 = v64 + -1;
              LORelease();
              if v64 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v66[-3]);
              }
            }
            if *(&mut v66[-1] as *mut u8) != 0xff && 0x18 < *(&mut v66[-1] as *mut u8) {
              v64 = *(*v66 as *mut i64);
              *(*v66 as *mut i64) = v64 + -1;
              LORelease();
              if v64 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v66);
              }
            }
            v66 = &mut v66[10];
            v57 -= 1;
            if !(v57 != 0) {
              break;
            }
          }
        }
        if CONCAT71(v116,v19) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,CONCAT71(v116,v19) * 0x50,8);
        }
      }
      v14 = v149;
      v4 = v29;
      if v69 == core::ptr::null_mut__ {
        if 6 <= v29 { // branch-flip
          if v150 != core::ptr::null_mut__ {
            v69 = v149;
            v71 = v150;
            loop {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(v69);
              v69 = &mut v69[5];
              v71 = (v71 as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut u64;
              if !(v71 != core::ptr::null_mut__) {
                break;
              }
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v4 as i64 * 0x28,8);
        }
        else if (((v29 != core::ptr::null_mut__ && (__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v29 as u64 | 8), v4 != 0x1 as *mut *mut *mut *mut *mut *mut *mut u64)) && (__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v46), v4 != 0x2 as *mut *mut *mut *mut *mut *mut *mut u64)) && ((__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v47), v4 != 0x3 as *mut *mut *mut *mut *mut *mut *mut u64 && (__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v48), v4 != 0x4 as *mut *mut *mut *mut *mut *mut *mut u64)))) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs5yj3heXl1W2_12delta_common12avatar_group15AvatarGroupItemEBF_(&mut v49);
        }
      }
      /* kuna: unstructured goto to label_10396c17c */ panic!("kuna: unstructured goto to label_10396c17c");
    }
    if v57 != 1 {
      __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread22runner_activity_status(&mut v19,a2[0x11],&mut a2[1]);
      v70 = CONCAT71(v116,v19);
      if 1 << (v70 + 1 & 0x3f) & 0x59 != 0 { // branch-flip
        __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(v20,0x15);
        v183 = 0x3fa00000;
        v182 = 0xf;
        v63 = s_109755678;
        v60 = v20;
// label_10396b0c0:
        __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v21,v60,v63);
      }
      else {
        if 1 << (v70 + 1 & 0x3f) & 0x22 == 0 {
          __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(v50,0x15);
          v181 = 0x3fa00000;
          v180 = 1;
          v63 = s_109755630;
          v60 = v50;
          /* kuna: unstructured goto to label_10396b0c0 */ panic!("kuna: unstructured goto to label_10396b0c0");
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v22,s_109755648);
        *((v144 + 0x275) as *mut u8) = 0;
        *((v144 + 0x1e8) as *mut u64) = 0x3fa0000000000001;
        *((v144 + 0x1f0) as *mut u64) = 0x3fa0000000000001;
        memcpy(&mut v18,v22,0x530);
        __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(v23,0x15);
        v146 = 0x3fa00000;
        v145 = 1;
        __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v16,v23,0x10975f0c8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v24,&mut v16);
        memcpy(v17,&mut v18,0x530);
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v25,s_109755660);
        *((v148 + 0x275) as *mut u8) = 1;
        *((v148 + 0x1d0) as *mut u64) = 0xbfc0000000000000;
        memcpy(&mut v18,v25,0x3f8);
        memcpy(v26,v27,0x130);
        *((v148 + 0x1d8) as *mut u64) = 0xbfc0000000000000;
        *((v148 + 0x130) as *mut u64) = 0x461c3c0000000000;
        *((v148 + 0x138) as *mut u64) = 0x461c3c0000000000;
        *((v148 + 0x140) as *mut u64) = 0x461c3c0000000000;
        *((v148 + 0x148) as *mut u64) = 0x461c3c0000000000;
        v57 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a4) as *mut i64);
        v59 = *((v57 + 0x84c) as *mut u64);
        v75 = *((v57 + 0x854) as *mut u64);
        *((v148 + 0x150) as *mut u64) = 0;
        *((v148 + 0x158) as *mut u64) = v59;
        *((v148 + 0x160) as *mut u64) = v75;
        v13._0_16_ = ZEXT816(0);
        *((v148 + 0x168) as *mut [u8; 16]) = v13._0_16_;
        *((v148 + 0x178) as *mut [u8; 16]) = v13._0_16_;
        *((v148 + 0x188) as *mut [u8; 16]) = v13._0_16_;
        v242 = v148;
        __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v28,0xb4);
        v176 = 0x3f400000;
        v170 = 1;
        v16._1_7_ = 0;
        v16._0_1_ = b'\0';
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher64ECs5yj3heXl1W2_12delta_common(&mut a2[1],&mut v16);
        v59 = CONCAT71(v16._1_7_,v16 as u8);
        __RNvMNtNtCsknDSj2gI8Pz_4gpui8elements9animationNtB2_9Animation3new(&mut v16,2,0);
        v188 = CONCAT62(v188._2_6_,0x100) as *mut *mut *mut *mut *mut *mut *mut u64;
        v164 = CONCAT71(v16._1_7_,v16 as u8);
        v165 = v184 as *mut *mut *mut *mut *mut *mut *mut u64;
        v49 = v185 as i64;
        v166 = v186;
        v167 = v187;
        v168 = v188 as u64;
        v158 = CONCAT71(v158._1_7_,5);
        v160 = CONCAT71(v160._1_7_,0x18);
        v161 = _runner_starting_avatarrunner_avatarCloud_RunnerAgentsubthread_event_header_controls_;
        v153 = CONCAT44(v171,v170) as u64;
        v154 = v172 as *mut u8;
        v46 = v173;
        v52 = v174;
        v156 = CONCAT44(v177,v176);
        v155 = v175;
        v157 = v178;
        v47 = v179;
        v149 = SUB168(v28._0_16_,8);
        v29 = v28._0_16_ as *mut *mut *mut *mut *mut *mut *mut u64;
        v152 = SUB167(v28._16_16_,9);
        v151 = SUB161(v28._16_16_,8);
        v150 = v28._16_16_ as *mut *mut *mut *mut *mut *mut *mut u64;
        v48 = 0x16;
        v162 = 1;
        v169 = 1;
        v163 = 0x10975f0e0;
        v159 = v59;
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements9animation16AnimationElementNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconEECs5yj3heXl1W2_12delta_common(&mut v16,&mut v29);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v24,&mut v16);
        memcpy(&mut v16,&mut v18,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(&mut v18,&mut v16);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v30,&mut v18);
        memcpy(&mut v18,v17,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(v21,&mut v18);
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v18,s_109755690);
      v16._1_7_ = 0;
      v16._0_1_ = b'\0';
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher64ECs5yj3heXl1W2_12delta_common(&mut a2[1],&mut v16);
      v238 = CONCAT71(v16._1_7_,v16 as u8);
      if v31[0] != 0xff {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common(v31);
      }
      v31[0] = 0x5;
      v239 = 0x18;
      v240 = _runner_avatarCloud_RunnerAgentsubthread_event_header_controls_;
      v241 = 0xd;
      memcpy(&mut v16,&mut v18,0x530);
      v210 = SUB168(v21._0_16_,8);
      v18 = SUB168(v21._0_16_,0);
      v211 = v139 as *mut *mut *mut *mut *mut *mut *mut u64;
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v32,&mut v18);
      memcpy(&mut v18,&mut v16,0x530);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v17,_Cloud_RunnerAgentsubthread_event_header_controls_,0xc);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v61 != core::ptr::null_mut__ {
        v72._8_8_ = 1;
        v72._0_8_ = 1;
        *v61 = v72._0_16_;
        v61[1] = v17._0_16_;
        *(v61[2] as *mut u64) = v141._0_8_;
        if (v237 != 0x2 && (v57 = *(*v33 as *mut i64) + -1, *(*v33 as *mut i64) = v57, v57 == 0)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v33);
        }
        v33 = v61;
        v236 = 0x10975dbd0;
        v237 = 0;
        memcpy(&mut v16,&mut v18,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs5yj3heXl1W2_12delta_common(&mut v34,&mut v16);
        if (v70 != 0xffffffffffffffff && (5 <= v70)) {
          (*(v53[4] as *mut *const ()))(v54[0],v117,CONCAT71(v118,v40));
        }
        /* kuna: unstructured goto to label_10396c17c */ panic!("kuna: unstructured goto to label_10396c17c");
      }
// label_10396c1c8:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      /* kuna: unstructured goto to label_10396c1d4 */ panic!("kuna: unstructured goto to label_10396c1d4");
    }
    v68 = a2[0x19];
    if v68 != 0 { // branch-flip
      v72._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 + 0x28,*(&mut a2[0x15] as *mut u32),*((a2 as i64 + 0xac) as *mut u32));
      if (SUB168(v72._0_16_,0) == 0 || ((**((SUB168(v72._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18), v210 as *mut *mut *mut *mut *mut *mut *mut u64 != 0xb408a4d9042af35f as *mut *mut *mut *mut *mut *mut *mut u64 || v18 != 0x7e7e69e1564a67fc as *mut *mut *mut *mut *mut *mut *mut u64)) {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x108291eb7,0x33,s_109753c40); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      __RNvMs1_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB5_16AgentAttribution7resolve(&mut v19,v68,SUB168(v72._0_16_,0),a4);
      v67 = *(&mut a2[0x1a] as *mut u8);
      if v67 & 1 == 0 {
        /* kuna: unstructured goto to label_10396b544 */ panic!("kuna: unstructured goto to label_10396b544");
      }
// label_10396af60:
      v58 = 0x1a01;
    }
    else {
      v119 = 0xff;
      v67 = *(&mut a2[0x1a] as *mut u8);
      if v67 & 1 != 0 {
        /* kuna: unstructured goto to label_10396af60 */ panic!("kuna: unstructured goto to label_10396af60");
      }
// label_10396b544:
      v58 = 0x1a01;
      if (v119 != 2 && (v119 != 0xff)) {
        v58 = v119 as u32 | (v121 as u32) << 0x10 | (v120 as u32) << 8;
      }
    }
    __RNvXs2_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_11AnyIconNameE4from(v35,v58);
    v123 = 0x3fa00000;
    v122 = 0xf;
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v18,s_1097555e8);
    v16._1_7_ = 0;
    v16._0_1_ = b'\0';
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash10FxHasher64ECs5yj3heXl1W2_12delta_common(&mut a2[2],&mut v16);
    v238 = CONCAT71(v16._1_7_,v16 as u8);
    if v31[0] != 0xff {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common(v31);
    }
    v31[0] = 0x5;
    v239 = 0x18;
    v240 = _agent_avatarrunner_starting_avatarrunner_avatarCloud_RunnerAgentsubthread_event_header_controls_;
    v241 = 0xc;
    memcpy(v36,&mut v18,0x3f8);
    v57 = v242;
    memcpy(v37,v26,0x130);
    v64 = (SUB164(v13._0_16_,0) as u64) << 0x20;
    *((v57 + 0x1e8) as *mut i64) = v64;
    *((v57 + 0x1f0) as *mut i64) = v64;
    v125 = v57;
    *((v57 + 0x27c) as *mut u8) = 4;
    __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v18,v35,0x10975f0c8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v38,&mut v18);
    memcpy(v17,v36,0x530);
    __RNvMs2_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB5_15AssistantAvatar5title(&mut v39,a2,a4);
    if v67 & 1 != 0 {
      if v119 != 0xff {
        v16._1_7_ = ((&mut v19 as u64) >> 8) as [u8; 7];
        v16._0_1_ = &mut v19 as u8;
        v184 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v18,0x1093b7e50,&mut v16);
        v12._8_8_ = v211 as u64;
        v12._0_8_ = v210 as u64;
        v69 = v18;
        /* kuna: unstructured goto to label_10396bf28 */ panic!("kuna: unstructured goto to label_10396bf28");
      }
// label_10396bed4:
      v69 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
// label_10396bf2c:
      __RNvNtCs5yj3heXl1W2_12delta_common11role_avatar32format_message_timestamp_for_app(&mut v46,v70,a2[1],a4);
      v152 = SUB167(v39,1);
      v151 = SUB161(v39,0);
      v153 = v126;
      v154 = v127 as *mut u8;
      v150 = SUB168(v128._0_16_,8);
      v149 = SUB168(v128._0_16_,0);
      v29 = v69;
      if v151 != 0xff { // branch-flip
        v133 = v39 as *mut *mut *mut *mut *mut *mut u64;
        v134 = v126 as u64;
        v131 = v149 as u64;
        v135 = v127 as u64;
        v132 = v150 as u64;
        v136 = v46;
        v137 = v52;
        v138 = v155;
        v130 = v69;
        memcpy(&mut v18,v17,0x530);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v61 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut [u8; 16];
        if v61 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10396c1e0 */ panic!("kuna: unstructured goto to label_10396c1e0");
        }
        v73._8_8_ = 1;
        v73._0_8_ = 1;
        v7._8_8_ = v135;
        v7._0_8_ = v134;
        v8._8_8_ = v137 as u64;
        v8._0_8_ = v136;
        v6._8_8_ = v133 as u64;
        v6._0_8_ = v132;
        v5._8_8_ = v131;
        v5._0_8_ = v130 as u64;
        v61[2] = v6._0_16_;
        v61[3] = v7._0_16_;
        v61[4] = v8._0_16_;
        *(v61[5] as *mut u64) = v138;
        *v61 = v73._0_16_;
        v61[1] = v5._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
        if v62 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10396c1c8 */ panic!("kuna: unstructured goto to label_10396c1c8");
        }
        v74._8_8_ = 1;
        v74._0_8_ = 1;
        *v62 = v74._0_16_;
        v62[1][0] = 0xff;
        *(&mut v62[1][8] as *mut *mut [u8; 16]) = v61;
        *(v62[2] as *mut u64) = 0x109755600;
        if (v237 != 0x2 && (v57 = *(*v33 as *mut i64) + -1, *(*v33 as *mut i64) = v57, v57 == 0)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v33);
        }
        v33 = v62;
        v236 = 0x10975dc00;
        v237 = b'\0';
        memcpy(&mut v16,&mut v18,0x530);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs5yj3heXl1W2_12delta_common(&mut v34,&mut v16);
      }
      else {
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs5yj3heXl1W2_12delta_common(&mut v34,v17);
        if (v69 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 && (v69 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v149,v69,1);
        }
        if (v46 as u8 != 0xff && (0x19 <= (v46 as u8))) {
          v57 = *v52;
          *v52 = v57 + -1;
          LORelease();
          if v57 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v52);
          }
        }
      }
      if v119 != 0xff {
        if 0x19 <= v19 {
          v57 = *v53;
          *v53 = v57 + -1;
          LORelease();
          if v57 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v53);
          }
        }
        if (v40 != 0xff && (0x19 <= v40)) {
          v57 = *v54[0];
          *v54[0] = v57 + -1;
          LORelease();
          if v57 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v54);
          }
        }
      }
// label_10396c17c:
      a1[3] = v15 as u64;
      a1[4] = v77 as u64;
      a1[5] = v78._0_8_;
      a1[6] = v78._8_8_;
      a1[7] = v79 as u64;
      *a1 = v34;
      a1[1] = v88 as u64;
      a1[2] = v89 as u64;
      return;
    }
    if v119 == 0xff {
      /* kuna: unstructured goto to label_10396bed4 */ panic!("kuna: unstructured goto to label_10396bed4");
    }
    v69 = &mut a2[0x12] as *mut *mut *mut *mut *mut *mut *mut u64;
    if v40 == 0xff {
      if *(v69 as *mut u8) == 0xff {
        /* kuna: unstructured goto to label_10396bed4 */ panic!("kuna: unstructured goto to label_10396bed4");
      }
      v16._1_7_ = ((v69 as u64) >> 8) as [u8; 7];
      v16._0_1_ = v69 as u8;
      v18 = &mut v16;
      v210 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v51,0x1093b7ec2,&mut v18);
      v69 = v51;
      v12._0_16_ = v129._0_16_;
// label_10396bf28:
      v128._0_16_ = v12._0_16_;
      /* kuna: unstructured goto to label_10396bf2c */ panic!("kuna: unstructured goto to label_10396bf2c");
    }
    if *(v69 as *mut u8) != 0xff {
      v16._1_7_ = ((&mut v40 as u64) >> 8) as [u8; 7];
      v16._0_1_ = &mut v40 as u8;
      v18 = &mut v29 as *mut *mut *mut *mut *mut *mut *mut u64;
      v210 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v211 = &mut v16;
      v212 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v29 = v69;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v41,0x1093b7eca,&mut v18);
      v69 = v41;
      /* kuna: unstructured goto to label_10396bf28 */ panic!("kuna: unstructured goto to label_10396bf28");
    }
    v18 = &mut v16;
    v16._1_7_ = 0;
    v16._0_1_ = b'\0';
    v184 = 0x1 as *mut *const ();
    v185 = core::ptr::null_mut__;
    v211 = 0x60000020 as *mut *mut *mut *mut *mut *mut *mut u64;
    v210 = 0x109755af0 as *mut *const ();
    if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v40,&mut v18) == 0 {
      v69 = CONCAT71(v16._1_7_,v16 as u8) as *mut *mut *mut *mut *mut *mut *mut u64;
      v12._8_8_ = v185 as u64;
      v12._0_8_ = v184 as u64;
      /* kuna: unstructured goto to label_10396bf28 */ panic!("kuna: unstructured goto to label_10396bf28");
    }
// label_10396c1ec:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordelta_common::OpenAgentMessage_cannot_be_built_from_JSONInsertionIdis_base_,0x37,v55,0x109755068,0x109755b20);
  }
  else {
    v210 = &mut a2[3] as *mut *mut *mut *mut *mut *mut *mut u64;
    v16._1_7_ = ((v210 as u64) >> 8) as [u8; 7];
    v16._0_1_ = v210 as u8;
    v13[0xf] = 0;
    v13._0_15_ = v17._1_15_;
    v17._0_16_ = v13._0_16_ << 8;
    v18 = &mut v16;
    v211 = v17 as *mut u8;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a4,&mut a2[3],0x108291f72,0x1f,&mut v18,0x109754820);
    if v17[0] & 1 == 0 {
// label_10396c1d4:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109754128);
// label_10396c1e0:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
      /* kuna: unstructured goto to label_10396c1ec */ panic!("kuna: unstructured goto to label_10396c1ec");
    }
    v13._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 + 0x28,*(&mut a2[3] as *mut u32),*((a2 as i64 + 0x1c) as *mut u32));
    if (SUB168(v13._0_16_,0) != 0 && ((**((SUB168(v13._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18), v210 as *mut *mut *mut *mut *mut *mut *mut u64 == 0xae9c58ee139bd3d9 as *mut *mut *mut *mut *mut *mut *mut u64 && v18 == 0xa78ec582bd117555 as *mut *mut *mut *mut *mut *mut *mut u64)) {
      v17._0_16_ = dat_109754c50;
      v141._0_16_ = dat_109754c60;
      v68 = a2[9];
      v3 = a2[8] as *mut u64;
      if a2[0x10] <= 4 {
        v68 = a2[0x10];
        v3 = &mut a2[8];
      }
      v184 = &mut v3[v68 * 2] as *mut *mut *mut *mut *mut *mut *mut u64;
      v16._1_7_ = ((v3 as u64) >> 8) as [u8; 7];
      v16._0_1_ = v3 as u8;
      v186 = v17;
      v213 = core::ptr::null_mut__;
      v185 = SUB168(v13._0_16_,0) as *mut *mut *mut *mut *mut *mut *mut u64;
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread4user4UserEj4_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB22_8adapters6filter6FilterINtNtB34_10filter_map9FilterMapINtNtNtB24_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidENCNvMs0_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB5i_11LineAuthors5users0ENCB5c_s_0EEB5k_(&mut v18,&mut v16);
      v76 = SUB164(a0._0_16_,0);
      v15 = v18;
      v77 = v210 as *mut *mut *mut *mut *mut *mut *mut u64;
      v78._8_8_ = v212 as u64;
      v78._0_8_ = v211 as u64;
      v79 = v213;
      if (v140 != 0 && (v64 = v140 * 0x11 + 0x19, v64 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._0_8_ as i64 + (v140 * -2 + -2) * 8,v64,0x10);
        v76 = SUB164(a0._0_16_,0);
      }
      /* kuna: unstructured goto to label_10396aea8 */ panic!("kuna: unstructured goto to label_10396aea8");
    }
  }
// label_10396c210:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x108291f72,0x1f,s_109753c40);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x108291eb7,0x33,s_109753c40);
}