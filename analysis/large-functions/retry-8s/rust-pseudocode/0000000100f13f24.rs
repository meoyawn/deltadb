// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100f13f24; symbol: __RNvNtCs8hsSsqM5tuH_9delta_app11model_usage14bundled_prices

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app11model_usage14bundled_prices(mut a0: *mut i64)
{
  let mut v1: i32; // stack - 0x528 | stack - 0x590 | w10 | w19 | w22 | w8
  let mut v2: i32; // stack - 0x5d0 | stack - 0x5f0 | w19 | w8
  let mut v3: *mut (); // x22
  let mut v4: u64; // x2
  let mut v5: i32; // stack - 0x548 | w10 | w19 | w21 | w7
  let mut v6: i32; // stack - 0x5b8 | w10 | w21 | w26 | w28
  let mut v7: i32; // stack - 0x570 | stack - 0x5e0 | w10 | w27 | w28
  let mut v8: i32; // stack - 0x5a0 | stack - 0x618 | w10 | w14 | w23 | w8
  let mut v9: i32; // stack - 0x5c0 | stack - 0x610 | w10 | w20 | w21
  let mut v10: i32; // stack - 0x5f0 | stack - 0x628 | w10 | w22 | w8
  let mut v11: i32; // stack - 0x61c | w10 | w17 | w21 | w9
  let mut v12: i32; // stack - 0x650 | stack - 0x654 | w10 | w28 | w8 | w9
  let mut v13: i32; // stack - 0x644 | w10 | w2
  let mut v14: [u8; 16]; // d8 | q3
  let mut v15: [u8; 16]; // q1 | q8
  let mut v16: [u8; 16]; // q3 | q8
  let mut v17: [u8; 16]; // q1 | q8
  let mut v18: [u8; 16]; // q1 | q8
  let mut v19: [u8; 16]; // q0 | q8
  let mut v20: [u8; 16]; // d9 | q2
  let mut v21: [u8; 16]; // q2 | q9
  let mut v22: [u8; 16]; // q1 | q9
  let mut v23: [u8; 16]; // q0 | q9
  let mut v24: [u8; 16]; // q1 | q9
  let mut v25: [u8; 16]; // d10 | q1
  let mut v26: [u8; 16]; // q10 | q3
  let mut v27: [u8; 16]; // q10 | q3
  let mut v28: [u8; 16]; // d11 | q0
  let mut v29: [u8; 16]; // d12 | q0
  let mut v30: [u8; 16]; // d12 | q0 | q12
  let mut v31: [u8; 16]; // d13 | q1
  let mut v32: [u8; 16]; // d13 | q1 | q13
  let mut v33: [u8; 16]; // d14 | q2
  let mut v34: [u8; 16]; // d14 | q14 | q2
  let mut v35: [u8; 16]; // q1 | ram 0x107bb72d5 | ram 0x107bb72e4 | stack - 0x580
  let mut v36: [u8; 16]; // q1 | q2 | ram 0x107bb72e4 | ram 0x107bb72e5 | stack - 0x590
  let mut v37: [u8; 16]; // stack - 0x56c
  let mut v38: [u8; 16]; // stack - 0x2b8
  let mut v39: [u8; 15]; // ram 0x107bb72d5
  let mut v40: *mut u8; // q0 | ram 0x107811fb8 | stack - 0x5d8
  let mut v41: *mut u8; // d0 | d1 | ram 0x107811fd0 | stack - 0x5d0
  let mut v42: *mut u8; // q0 | q1 | ram 0x107811fd8 | stack - 0x5c8
  let mut v43: *mut u8; // d0 | d1 | d2 | ram 0x107811fe0 | stack - 0x540
  let mut v44: *mut u8; // q0 | q1 | q2 | ram 0x107811fe8 | stack - 0x538
  let mut v45: *mut u8; // q0 | ram 0x107812058 | stack - 0x5e8
  let mut v46: *mut u8; // d1 | ram 0x107812060 | stack - 0x600
  let mut v47: *mut u8; // q1 | ram 0x107812068 | stack - 0x5f8
  let mut v48: *mut u8; // d0 | d1 | ram 0x107812070 | stack - 0x560
  let mut v49: *mut u8; // q0 | q1 | ram 0x107812078 | stack - 0x558
  let mut v50: *mut u8; // d0 | d1 | ram 0x107812110 | stack - 0x540
  let mut v51: *mut u8; // q0 | q1 | ram 0x107812118 | stack - 0x538
  let mut v52: *mut u8; // stack - 0xd8 | x1
  let mut v53: [u8; 16]; // d0 | q0 | ram 0x107811fa0 | ram 0x107812030 | ram 0x1078120f0 | ram 0x1078121a0 | stack - 0x4f8 | stack - 0x500 | stack - 0x548 | x10 | x22 | x23 | x24
  let mut v54: [u8; 8]; // q0 | ram 0x107812200 | stack - 0x4e0
  let mut v55: i64; // d0 | stack - 0x518 | x8
  let mut v56: [i64; 3]; // stack - 0xb8 | x8
  let mut v57: *mut u8; // stack - 0x4f0 | x8
  let mut v58: [*mut u8; 3]; // d0 | d1 | d2 | q0 | ram 0x107811fb0 | ram 0x107811fb8 | ram 0x107811fe0 | ram 0x107812048 | ram 0x107812050 | stack - 0x3b0 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x4d8 | stack - 0x540 | stack - 0x5b8 | stack - 0x5d8 | stack - 0x5e0 | stack - 0x5f0 | x13 | x9
  let mut v59: i64; // q0 | q1 | q2 | ram 0x107811fe8 | ram 0x107812058 | stack - 0x4c0 | stack - 0x538 | stack - 0x5e8 | x17
  let mut v60: [*mut u8; 8]; // d0 | d1 | q0 | q1 | ram 0x107811fc0 | ram 0x107811fc8 | ram 0x107811fd0 | ram 0x107811fd8 | ram 0x107812050 | ram 0x107812058 | ram 0x107812060 | ram 0x107812068 | ram 0x107812110 | ram 0x107812118 | ram 0x107812120 | stack - 0x320 | stack - 0x470 | stack - 0x478 | stack - 0x480 | stack - 0x488 | stack - 0x490 | stack - 0x498 | stack - 0x4a0 | stack - 0x4a8 | stack - 0x528 | stack - 0x538 | stack - 0x540 | stack - 0x5c0 | stack - 0x5c8 | stack - 0x5d0 | stack - 0x5e8 | stack - 0x5f0 | stack - 0x5f8 | stack - 0x600 | x14 | x15 | x19 | x28 | x5 | x8 | x9
  let mut v61: *mut u8; // d0 | d1 | ram 0x107812070 | ram 0x107812100 | stack - 0x4b8 | stack - 0x560
  let mut v62: u32; // stack - 0x520 | stack - 0x620 | w0 | w26 | w3 | w8
  let mut v63: u32; // stack - 0x624 | w0 | w20 | w24 | w3 | w5
  let mut v64: u32; // stack - 0x610 | stack - 0x640 | w0 | w21 | w22 | w3 | w5
  let mut v65: u32; // stack - 0x548 | w0 | w20 | w6
  let mut v66: u32; // stack - 0x560 | w0 | w19 | w6
  let mut v67: u32; // stack - 0x528 | stack - 0x590 | w0 | w19 | w5
  let mut v68: u32; // stack - 0x580 | stack - 0x5b8 | w0 | w19 | w6
  let mut v69: u32; // stack - 0x5b0 | stack - 0x5e0 | w0 | w20 | w7
  let mut v70: u32; // stack - 0x5d0 | stack - 0x618 | w0 | w19 | w8
  let mut v71: u32; // stack - 0x600 | w0 | w19 | w22
  let mut v72: u32; // stack - 0x61c | stack - 0x62c | w0 | w19 | w8
  let mut v73: u32; // stack - 0x630 | stack - 0x638 | w0 | w19 | w8
  let mut v74: u32; // stack - 0x640 | stack - 0x648 | w0 | w15 | w19
  let mut v75: u32; // stack - 0x64c | stack - 0x670 | w0 | w27 | w9
  let mut v76: u32; // stack - 0x668 | w0 | w23 | w8
  let mut v77: u32; // stack - 0x660 | w0 | w26
  let mut v78: *mut u32; // stack - 0x560 | x0 | x10 | x24 | x26
  let mut v79: *mut [u8; 16]; // x0 | x23 | x26
  let mut v80: *mut (); // x0 | x24 | x25 | x27
  let mut v81: *mut (); // stack - 0x570 | x0 | x23 | x28
  let mut v82: u64; // x1
  let mut v83: i32; // w0 | w23 | w3
  let mut v84: i32; // w14 | w24 | w6 | w8
  let mut v85: *mut u8; // stack - 0x320 | stack - 0x528 | x15 | x28 | x8
  let mut v86: *mut u8; // stack - 0x5c0 | x14 | x8
  let mut v87: i64; // stack - 0x320 | stack - 0x528 | stack - 0x5b0 | stack - 0x6c0 | x10 | x13 | x27 | x6 | x8 | x9
  let mut v88: i64; // stack - 0x520 | stack - 0x590 | stack - 0x6b8 | x25 | x8 | x9
  let mut v89: *mut i64; // x8
  let mut v90: i32; // w1 | w26 | w8 | w9
  let mut v91: i32; // stack - 0x63c | w25 | w27 | w4 | w8 | w9
  let mut v92: *mut u8; // stack - 0x3b0 | stack - 0x5b8 | x13 | x9
  let mut v93: i32; // w14
  let mut v94: i32; // stack - 0x62c | w14 | w22 | w27 | w5 | w8
  let mut v95: i32; // w15
  let mut v96: i64; // stack - 0x500 | stack - 0x548 | stack - 0x618 | x10 | x16 | x22 | x24
  let mut v97: *mut u8; // stack - 0x580 | x17 | x20
  let mut v98: *mut u8; // d0 | ram 0x107812050 | stack - 0x5f0 | stack - 0x6a8 | stack - 0xc8 | x19 | x25
  let mut v99: *mut i64; // stack - 0x698 | x19 | x21 | x6 | x8 | x9
  let mut v100: i32; // stack - 0x650 | w20 | w8
  let mut v101: *mut u8; // stack - 0x580 | x17 | x20 | x5
  let mut v102: *mut u64; // x21 | x24
  let mut v103: i32; // stack - 0x600 | stack - 0x678 | w14 | w20 | w22 | w8
  let mut v104: i32; // stack - 0x634 | stack - 0x644 | w10 | w23 | w25 | w4 | w8 | w9
  let mut v105: i64; // stack - 0x4e0 | stack - 0x540 | stack - 0x548 | x1 | x22 | x23
  let mut v106: i64; // stack - 0x500 | x21 | x22 | x23 | x24 | x5
  let mut v107: *mut u8; // x25
  let mut v108: *mut (); // x0 | x25 | x27
  let mut v109: i32; // stack - 0x628 | w17 | w24 | w26 | w5 | w8
  let mut v110: *mut u8; // stack - 0x2e8 | stack - 0x520 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v111: *mut u8; // stack - 0x570 | x24 | x27
  let mut v112: i32; // stack - 0x540 | stack - 0x5c0 | w19 | w28 | w6 | w8
  let mut v113: i32; // stack - 0x630 | stack - 0x634 | w10 | w23 | w28 | w4 | w8
  let mut v114: i64; // stack - 0x508 | x28
  let mut v115: i32; // w30
  let mut v116: [u8; 16]; // d0 | q0 | q4 | ram 0x1078120e0 | ram 0x107bb72a5 | stack - 0x5b0 | stack - 0x610
  let mut v117: [u8; 16]; // d0 | q0
  let mut v118: [u8; 16]; // d0 | q0
  let mut v119: [u8; 16]; // d0 | q0
  let mut v120: [u8; 16]; // d0 | q0
  let mut v121: [u8; 16]; // d0 | q0
  let mut v122: [u8; 16]; // d1 | q1 | q2 | q3 | ram 0x107bb72b5 | stack - 0x5a0
  let mut v123: [u8; 16]; // d1 | q1
  let mut v124: [u8; 16]; // d1 | q1
  let mut v125: [u8; 16]; // d1 | q1
  let mut v126: [u8; 16]; // d1 | q1
  let mut v127: [u8; 16]; // d1 | q1
  let mut v128: [u8; 16]; // d2 | q2
  let mut v129: [u8; 16]; // d2 | q2
  let mut v130: [u8; 16]; // d2 | q2
  let mut v131: [u8; 16]; // d2 | q2
  let mut v132: [u8; 16]; // d2 | q2
  let mut v133: [u8; 16]; // d3 | q0 | q3 | ram 0x107bb72c5 | stack - 0x570
  let mut v134: [u8; 16]; // d3 | q3
  let mut v135: [u8; 16]; // d3 | q3
  let mut v136: [u8; 16]; // d3 | q3
  let mut v137: [u8; 16]; // d3 | q3
  let mut v138: [u8; 16]; // d3 | q3
  let mut v139: f64; // d8
  let mut v140: i64; // d8
  let mut v141: u64; // q8 | stack - 0x6b0 | stack - 0xd0 | x22 | x24
  let mut v142: u64; // q8 | q9 | stack - 0x6b8 | x28
  let mut v143: f64; // d9
  let mut v144: i64; // d9 | stack - 0x508 | x22
  let mut v145: u64; // q10 | q9 | x26
  let mut v146: f64; // d10
  let mut v147: i64; // d10 | stack - 0x508 | x28
  let mut v148: u64; // q10 | x23
  let mut v149: f64; // d11
  let mut v150: u64; // q12
  let mut v151: u64; // q13
  let mut v152: u64; // q14
  let mut v153: *mut u8; // d0 | ram 0x107811fb0 | stack - 0x2e8 | stack - 0x4d8 | stack - 0x520 | stack - 0x5e0 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v154: i32; // stack - 0x654 | w8
  let mut v155: i32; // stack - 0x64c | w8 | w9
  let mut v156: i32; // stack - 0x648 | w2 | w8
  let mut v157: i32; // stack - 0x63c | w8
  let mut v158: i32; // stack - 0x638 | w14 | w8
  let mut v159: i32; // stack - 0x624 | w19 | w8
  let mut v160: i32; // stack - 0x620 | w8
  let mut v161: *mut u8; // d0 | stack - 0x610
  let mut v162: u64; // q0 | stack - 0x608
  let mut v163: i32; // stack - 0x5b0 | w19 | w8
  let mut v164: i32; // stack - 0x5a0 | w7 | w8
  let mut v165: u64; // d0 | stack - 0x580 | w19 | w8
  let mut v166: u64; // q0 | stack - 0x578
  let mut v167: [u8; 8]; // d1 | stack - 0x56c | stack - 0x570 | w6 | w8 | x1
  let mut v168: u64; // q1 | stack - 0x568
  let mut v169: i64; // q0 | stack - 0x510 | x8
  let mut v170: i64; // stack - 0x508 | x22 | x28 | x8
  let mut v171: *mut i64; // stack - 0x4e8 | x8 | x9
  let mut v172: i64; // q0 | q1 | ram 0x107812078 | ram 0x107812108 | stack - 0x4b0 | stack - 0x558 | x19
  let mut v173: *mut u8; // d0 | d1 | q0 | ram 0x107812070 | ram 0x107812128 | stack - 0x468 | stack - 0x560
  let mut v174: *mut u8; // q0 | q1 | ram 0x107812078 | stack - 0x460 | stack - 0x558
  let mut v175: *mut u8; // d0 | ram 0x107812080 | stack - 0x458 | x25
  let mut v176: *mut u8; // q0 | ram 0x107812088 | stack - 0x450 | stack - 0x570 | x24 | x27
  let mut v177: *mut u8; // d0 | d1 | d2 | ram 0x107811fe0 | stack - 0x448 | stack - 0x540
  let mut v178: *mut u8; // q0 | q1 | q2 | ram 0x107811fe8 | stack - 0x3b0 | stack - 0x440 | stack - 0x538 | stack - 0x5b8 | x13 | x9
  let mut v179: *mut u8; // d0 | ram 0x107811fb0 | stack - 0x320 | stack - 0x438 | stack - 0x4d8 | stack - 0x528 | stack - 0x5e0 | x15 | x28 | x8
  let mut v180: *mut u8; // d0 | d1 | d2 | q0 | ram 0x107811fb8 | ram 0x107811fe0 | stack - 0x430 | stack - 0x540 | stack - 0x5d8
  let mut v181: *mut u8; // d0 | q0 | q1 | q2 | ram 0x107811fe8 | ram 0x107812130 | stack - 0x428 | stack - 0x538
  let mut v182: *mut u8; // d0 | q0 | ram 0x107812090 | ram 0x107812138 | stack - 0x3b0 | stack - 0x420 | stack - 0x570 | x24 | x27 | x4
  let mut v183: *mut u8; // d0 | d1 | q0 | ram 0x107811ff0 | ram 0x107812098 | ram 0x107812110 | stack - 0x3a8 | stack - 0x418 | stack - 0x540
  let mut v184: *mut u8; // q0 | q1 | ram 0x107811ff8 | ram 0x107812118 | stack - 0x410 | stack - 0x538
  let mut v185: *mut u8; // stack - 0x408
  let mut v186: *mut u8; // stack - 0x320 | stack - 0x400 | stack - 0x528 | x15 | x28 | x8
  let mut v187: *mut u8; // stack - 0x3f8 | x25
  let mut v188: *mut u8; // d0 | d1 | ram 0x107812070 | ram 0x1078120a0 | stack - 0x2e8 | stack - 0x380 | stack - 0x3f0 | stack - 0x520 | stack - 0x560 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v189: *mut u8; // q0 | q1 | ram 0x107812078 | ram 0x1078120a8 | stack - 0x378 | stack - 0x3e8 | stack - 0x558
  let mut v190: u64; // d0 | ram 0x107812000 | ram 0x107812140 | stack - 0x3e0
  let mut v191: *mut u8; // q0 | ram 0x107812008 | ram 0x107812148 | stack - 0x3d8
  let mut v192: *mut u8; // stack - 0x3d0 | x2
  let mut v193: *mut u8; // stack - 0x320 | stack - 0x3c8 | stack - 0x528 | x15 | x25 | x28 | x8
  let mut v194: *mut u8; // d0 | d1 | d2 | ram 0x107811fe0 | ram 0x1078121b0 | stack - 0x2e8 | stack - 0x3c0 | stack - 0x520 | stack - 0x540 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v195: *mut u8; // q0 | q1 | q2 | ram 0x107811fe8 | ram 0x1078121b8 | stack - 0x3b8 | stack - 0x538
  let mut v196: [u8; 16]; // q0 | ram 0x107812010 | stack - 0x3a8 | stack - 0x3b0 | x1
  let mut v197: *mut u8; // d0 | stack - 0x3a0 | stack - 0x610
  let mut v198: u64; // q0 | stack - 0x398 | stack - 0x608
  let mut v199: *mut u8; // stack - 0x2e8 | stack - 0x320 | stack - 0x390 | stack - 0x520 | stack - 0x528 | stack - 0x6b8 | x10 | x13 | x15 | x24 | x26 | x28 | x8
  let mut v200: u64; // stack - 0x388
  let mut v201: [u8; 16]; // q0 | ram 0x107812010 | stack - 0x380 | x16
  let mut v202: *mut u8; // d0 | ram 0x1078121c0 | stack - 0x370
  let mut v203: *mut u8; // q0 | ram 0x1078121c8 | stack - 0x368 | x25
  let mut v204: *mut u8; // d0 | d1 | ram 0x107811fd0 | stack - 0x2e8 | stack - 0x360 | stack - 0x520 | stack - 0x5d0 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v205: *mut u8; // q0 | q1 | ram 0x107811fd8 | stack - 0x320 | stack - 0x358 | stack - 0x528 | stack - 0x5c8 | x15 | x28 | x8
  let mut v206: [u8; 16]; // d0 | q0 | ram 0x107812010 | ram 0x1078120b8 | ram 0x107812150 | ram 0x107812158 | stack - 0x348 | stack - 0x350
  let mut v207: *mut u8; // d1 | ram 0x1078120c0 | stack - 0x340
  let mut v208: *mut u8; // q1 | ram 0x1078120c8 | stack - 0x338
  let mut v209: *mut u8; // stack - 0x2e8 | stack - 0x330 | stack - 0x520 | stack - 0x6b8 | x10 | x13 | x15 | x24 | x26
  let mut v210: u64; // stack - 0x328
  let mut v211: [u8; 16]; // d1 | q1 | ram 0x107812020 | ram 0x107812028 | ram 0x1078121d0 | stack - 0x318 | stack - 0x320 | stack - 0x5b0 | x13 | x8
  let mut v212: *mut u8; // d0 | d2 | ram 0x1078120d0 | ram 0x107812160 | stack - 0x310
  let mut v213: i64; // q0 | q2 | ram 0x1078120d8 | ram 0x107812168 | stack - 0x308 | x13
  let mut v214: *mut u8; // stack - 0x2e8 | stack - 0x300 | stack - 0x520 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v215: *mut u8; // stack - 0x2f8
  let mut v216: [u8; 16]; // q0 | ram 0x107812010 | stack - 0x2f0
  let mut v217: *mut u8; // d0 | ram 0x1078120b0 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x350 | stack - 0x520 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v218: i64; // q0 | ram 0x1078120b8 | stack - 0x2d8 | stack - 0x320 | stack - 0x348 | stack - 0x5b0 | x13 | x8
  let mut v219: *mut u8; // d0 | d1 | ram 0x1078120c0 | ram 0x107812170 | ram 0x1078121c0 | stack - 0x2d0 | stack - 0x2e8 | stack - 0x520 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v220: *mut u8; // q0 | q1 | ram 0x1078120c8 | ram 0x107812178 | ram 0x1078121c8 | stack - 0x2c8
  let mut v221: [u8; 16]; // d1 | q0 | q1 | ram 0x107812010 | ram 0x107812180 | ram 0x107812188 | stack - 0x2b8 | stack - 0x2c0
  let mut v222: *mut u8; // stack - 0x2b0 | stack - 0x320 | stack - 0x528 | x15 | x28 | x8
  let mut v223: u64; // stack - 0x2a8
  let mut v224: [u8; 16]; // q0 | ram 0x1078120e0 | stack - 0x2a0 | stack - 0x610
  let mut v225: i64; // stack - 0x290 | stack - 0x5a0 | x12 | x8
  let mut v226: u64; // stack - 0x288
  let mut v227: [u8; 16]; // d0 | q0 | q1 | ram 0x107812190 | ram 0x107812198 | ram 0x1078121d0 | stack - 0x278 | stack - 0x280
  let mut v228: u64; // stack - 0x270
  let mut v229: i64; // stack - 0x268 | x11
  let mut v230: u64; // stack - 0x260
  let mut v231: *mut u8; // stack - 0x258
  let mut v232: *mut u8; // stack - 0x250
  let mut v233: i64; // stack - 0x248 | x9
  let mut v234: *mut u8; // d1 | ram 0x107812060 | stack - 0x240 | stack - 0x2e8 | stack - 0x520 | stack - 0x600 | stack - 0x6b8 | x10 | x13 | x24 | x26
  let mut v235: *mut u8; // q1 | ram 0x107812068 | stack - 0x238 | stack - 0x5f8
  let mut v236: *mut u8; // d0 | ram 0x107812050 | ram 0x1078121c0 | stack - 0x230 | stack - 0x5f0
  let mut v237: *mut u8; // q0 | ram 0x107812058 | ram 0x1078121c8 | stack - 0x228 | stack - 0x5e8
  let mut v238: u64; // stack - 0x220
  let mut v239: u64; // stack - 0x210
  let mut v240: u64; // stack - 0x208
  let mut v241: *mut u8; // stack - 0x200
  let mut v242: u64; // stack - 0x1f8
  let mut v243: i64; // stack - 0x1f0 | x10
  let mut v244: u64; // stack - 0x1e8
  let mut v245: [u8; 16]; // q1 | ram 0x1078121d0 | stack - 0x1e0
  let mut v246: u64; // stack - 0x1d0
  let mut v247: u64; // stack - 0x1c0
  let mut v248: u64; // stack - 0x1b8
  let mut v249: *mut u8; // stack - 0x1b0
  let mut v250: u64; // stack - 0x1a8
  let mut v251: i64; // stack - 0x1a0 | x9
  let mut v252: u64; // stack - 0x198
  let mut v253: u64; // d0 | ram 0x1078121e0 | stack - 0x190
  let mut v254: u64; // q0 | ram 0x1078121e8 | stack - 0x188
  let mut v255: u64; // stack - 0x180
  let mut v256: *mut u8; // stack - 0x170
  let mut v257: u64; // stack - 0x168
  let mut v258: *mut u8; // stack - 0x160
  let mut v259: u64; // stack - 0x158
  let mut v260: i64; // stack - 0x150 | x8
  let mut v261: u64; // stack - 0x148
  let mut v262: u64; // d0 | ram 0x1078121f0 | stack - 0x140
  let mut v263: u64; // q0 | ram 0x1078121f8 | stack - 0x138
  let mut v264: u64; // stack - 0x130
  let mut v265: *mut u8; // stack - 0x120
  let mut v266: u64; // stack - 0x118
  let mut v267: *mut u8; // stack - 0x110
  let mut v268: u64; // stack - 0x108
  let mut v269: i64; // stack - 0x100 | x17
  let mut v270: u64; // stack - 0xf8
  let mut v271: u64; // d0 | ram 0x1078121f0 | stack - 0xf0
  let mut v272: u64; // q0 | ram 0x1078121f8 | stack - 0xe8
  let mut v273: u64; // stack - 0x6b0 | stack - 0xd0 | x24
  let mut v274: *mut u8; // stack - 0x6a8 | stack - 0xc8 | x25
  let mut v275: u64; // stack - 0xc0
  
  v55 = 0;
  v169 = 8;
  v170 = 0;
  v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,1,1);
  v99 = a0;
  if v62 != 0 {
    v101 = 0xfffdc54f as *mut u8;
    v104 = (v62 as i32) >> 0xd;
    v91 = v104 + -1;
    if 1 <= v104 { // branch-flip
      v104 = 0;
      v63 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,3,5);
    }
    else {
      v104 = (1 - v104) as u32 / 400 + 1;
      v91 += v104 * 400;
      v104 *= -0x23ab1;
      v63 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,3,5);
    }
    if v63 != 0 {
      v109 = (v63 as i32) >> 0xd;
      v94 = v109 + -1;
      if 1 <= v109 { // branch-flip
        v109 = 0;
        v64 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,3,0x11);
      }
      else {
        v109 = (1 - v109) as u32 / 400 + 1;
        v94 += v109 * 400;
        v109 *= -0x23ab1;
        v64 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,3,0x11);
      }
      if v64 != 0 {
        v112 = (v64 as i32) >> 0xd;
        v5 = v112 + -1;
        if 1 <= v112 { // branch-flip
          v112 = 0;
          v65 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,4,0x18);
        }
        else {
          v112 = (1 - v112) as u32 / 400 + 1;
          v5 += v112 * 400;
          v112 *= -0x23ab1;
          v65 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,4,0x18);
        }
        if v65 != 0 {
          v1 = (v65 as i32) >> 0xd;
          v6 = v1 + -1;
          if 1 <= v1 { // branch-flip
            v1 = 0;
            v66 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,7,9);
          }
          else {
            v1 = (1 - v1) as u32 / 400 + 1;
            v6 += v1 * 400;
            v1 *= -0x23ab1;
            v66 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,7,9);
          }
          if v66 != 0 {
            v2 = (v66 as i32) >> 0xd;
            v7 = v2 + -1;
            if 1 <= v2 { // branch-flip
              v165._0_4_ = 0;
              v67 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,7,0x1e);
            }
            else {
              v165._0_4_ = (1 - v2) as u32 / 400 + 1;
              v7 += v165 as i32 * 400;
              v165 as i32 *= -0x23ab1;
              v67 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,7,0x1e);
            }
            if v67 != 0 {
              v2 = (v67 as i32) >> 0xd;
              v8 = v2 + -1;
              if 1 <= v2 { // branch-flip
                v163 = 0;
                v68 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,8,0x15);
              }
              else {
                v163 = (1 - v2) as u32 / 400 + 1;
                v8 += v163 * 400;
                v163 *= -0x23ab1;
                v68 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,8,0x15);
              }
              if v68 != 0 {
                v2 = (v68 as i32) >> 0xd;
                v9 = v2 + -1;
                if 1 <= v2 { // branch-flip
                  v2 = 0;
                  v69 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x16);
                }
                else {
                  v2 = (1 - v2) as u32 / 400 + 1;
                  v9 += v2 * 400;
                  v2 *= -0x23ab1;
                  v69 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x16);
                }
                if v69 != 0 {
                  v103 = (v69 as i32) >> 0xd;
                  v10 = v103 + -1;
                  if 1 <= v103 { // branch-flip
                    v103 = 0;
                    v70 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x1d);
                  }
                  else {
                    v103 = (1 - v103) as u32 / 400 + 1;
                    v10 += v103 * 400;
                    v103 *= -0x23ab1;
                    v70 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x1d);
                  }
                  if v70 != 0 {
                    v113 = (v70 as i32) >> 0xd;
                    v11 = v113 + -1;
                    if 1 <= v113 { // branch-flip
                      v160 = 0;
                      v71 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,7,0x18);
                    }
                    else {
                      v160 = (1 - v113) as u32 / 400 + 1;
                      v11 += v160 * 400;
                      v160 *= -0x23ab1;
                      v71 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,7,0x18);
                    }
                    if v71 != 0 {
                      v113 = (v71 as i32) >> 0xd;
                      v84 = v113 + -1;
                      if 1 <= v113 { // branch-flip
                        v113 = 0;
                        v72 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,1);
                      }
                      else {
                        v113 = (1 - v113) as u32 / 400 + 1;
                        v84 += v113 * 400;
                        v113 *= -0x23ab1;
                        v72 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,1);
                      }
                      if v72 != 0 {
                        v90 = (v72 as i32) >> 0xd;
                        v12 = v90 + -1;
                        if 1 <= v90 { // branch-flip
                          v101 = core::ptr::null_mut__;
                          v73 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,1);
                        }
                        else {
                          v90 = (1 - v90) as u32 / 400 + 1;
                          v12 += v90 * 400;
                          v101 = (((v90 * -0x23ab1) as u32) as u64) as *mut u8;
                          v73 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,1);
                        }
                        if v73 != 0 {
                          v90 = (v73 as i32) >> 0xd;
                          v83 = v90 + -1;
                          if 1 <= v90 { // branch-flip
                            v157 = 0;
                            v74 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,8,0x16);
                          }
                          else {
                            v157 = (1 - v90) as u32 / 400 + 1;
                            v83 += v157 * 400;
                            v157 *= -0x23ab1;
                            v74 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,8,0x16);
                          }
                          if v74 != 0 {
                            v90 = (v74 as i32) >> 0xd;
                            v13 = v90 + -1;
                            if 1 <= v90 { // branch-flip
                              v156 = 0;
                              v75 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,10,2);
                            }
                            else {
                              v156 = (1 - v90) as u32 / 400 + 1;
                              v13 += v156 * 400;
                              v156 *= -0x23ab1;
                              v75 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,10,2);
                            }
                            if v75 != 0 {
                              v100 = v101 as i32;
                              v95 = (v91 as i64 / 100) as i32;
                              v93 = (v94 as i64 / 100) as i32;
                              v90 = (v9 as i64 / 100) as i32;
                              v115 = (v83 as i64 / 100) as i32;
                              v97 = ((((((v71 >> 4 & 0x1ff) + v113 + -0xaf93b) - v84 / 100) + (v84 * 0x5b5 >> 2) + (v84 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v105 = (((((v63 >> 4 & 0x1ff) + v109 + -0xaf93b) - v93) + (v94 * 0x5b5 >> 2) + (v93 >> 2)) as i32) as i64 * 86400000;
                              v98 = ((((((v64 >> 4 & 0x1ff) + v112 + -0xaf93b) - v5 / 100) + (v5 * 0x5b5 >> 2) + (v5 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v111 = ((((((v65 >> 4 & 0x1ff) + v1 + -0xaf93b) - v6 / 100) + (v6 * 0x5b5 >> 2) + (v6 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v96 = (((((v74 >> 4 & 0x1ff) + v156 + -0xaf93b) - v13 / 100) + (v13 * 0x5b5 >> 2) + (v13 / 100 >> 2)) as i32) as i64 * 86400000;
                              v109 = (v75 as i32) >> 0xd;
                              v94 = v109 + -1;
                              if 1 <= v109 { // branch-flip
                                v109 = 0;
                              }
                              else {
                                v109 = (1 - v109) as u32 / 400 + 1;
                                v94 += v109 * 400;
                                v109 *= -0x23ab1;
                              }
                              v85 = ((((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v95) + (v91 * 0x5b5 >> 2) + (v95 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v92 = ((((((v66 >> 4 & 0x1ff) + v165 as i32 + -0xaf93b) - v7 / 100) + (v7 * 0x5b5 >> 2) + (v7 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v107 = ((((((v67 >> 4 & 0x1ff) + v163 + -0xaf93b) - v8 / 100) + (v8 * 0x5b5 >> 2) + (v8 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v86 = ((((((v68 >> 4 & 0x1ff) + v2 + -0xaf93b) - v90) + (v9 * 0x5b5 >> 2) + (v90 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v87 = (((((v69 >> 4 & 0x1ff) + v103 + -0xaf93b) - v10 / 100) + (v10 * 0x5b5 >> 2) + (v10 / 100 >> 2)) as i32) as i64 * 86400000;
                              v88 = (((((v73 >> 4 & 0x1ff) + v157 + -0xaf93b) - v115) + (v83 * 0x5b5 >> 2) + (v115 >> 2)) as i32) as i64 * 86400000;
                              v110 = ((((((v75 >> 4 & 0x1ff) + v109 + -0xaf93b) - v94 / 100) + (v94 * 0x5b5 >> 2) + (v94 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                              v53._0_8_ = 0x1095686b0;
                              v53._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
                              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v52,0x1093661cc,v53);
                              v44 = dat_107811fe8;
                              v43 = dat_107811fe0;
                              v42 = dat_107811fd8;
                              v41 = dat_107811fd0;
                              v40 = dat_107811fb8;
                              v153 = dat_107811fb0;
                              v53._8_8_ = dat_107811fa8 as *mut *const ();
                              v53._0_8_ = dat_107811fa0;
                              v57 = 0x107bb7092 as *mut u8;
                              v171 = 0x7 as *mut i64;
                              v102 = v54 as *mut u64;
                              v58[0] = dat_107811fb0;
                              v54._0_8_ = v105 as [u8; 8];
                              v58[1] = dat_107811fb8;
                              v58[2] = 0x402e000000000000 as *mut u8;
                              v59 = 0x107bb7099 as *mut u8;
                              v61 = 0xc as *mut u8;
                              v172 = v98;
                              v60[0] = dat_107811fc0;
                              v60[1] = dat_107811fc8;
                              v60[2] = 0x4012000000000000 as *mut u8;
                              v60[3] = 0x107bb70a5 as *mut u8;
                              v60[4] = 0xc as *mut u8;
                              v60[5] = v98;
                              v60[6] = dat_107811fd0;
                              v60[7] = dat_107811fd8;
                              v173 = 0x3ff4000000000000 as *mut u8;
                              v174 = 0x107bb70b1 as *mut u8;
                              v175 = 0x7 as *mut u8;
                              v176 = v111;
                              v177 = dat_107811fe0;
                              v178 = dat_107811fe8;
                              v179 = 0x403e000000000000 as *mut u8;
                              v180 = 0x107bb70b8 as *mut u8;
                              v181 = 0xb as *mut u8;
                              v167._0_8_ = v111 as [u8; 8];
                              v182 = v111;
                              v183 = dat_107811ff0;
                              v184 = dat_107811ff8;
                              v185 = 0x4066800000000000 as *mut u8;
                              v186 = 0x107bb70c3 as *mut u8;
                              v187 = 0xd as *mut u8;
                              v188 = v110;
                              v190 = dat_107812000;
                              v191 = dat_107812008;
                              v189 = 0x3ffc000000000000 as *mut u8;
                              v192 = 0x107bb70d0 as *mut u8;
                              v193 = 0x7 as *mut u8;
                              v194 = v110;
                              v196._0_16_ = dat_107812010;
                              v195 = 0x3ff4000000000000 as *mut u8;
                              v197 = 0x107bb70d7 as *mut u8;
                              v198 = 0xd;
                              v199 = v110;
                              v201._0_16_ = dat_107812010;
                              v200 = 0x3ff4000000000000;
                              v202 = 0x107bb70e4 as *mut u8;
                              v203 = 0x11 as *mut u8;
                              v204 = v110;
                              v206._0_16_ = dat_107812010;
                              v205 = 0x3ff4000000000000 as *mut u8;
                              v207 = 0x107bb70f5 as *mut u8;
                              v208 = 0x12 as *mut u8;
                              v209 = v110;
                              v211._8_8_ = dat_107812028;
                              v211._0_8_ = dat_107812020;
                              v210 = 0x3fd0000000000000;
                              v212 = 0x107bb7107 as *mut u8;
                              v213 = 5;
                              v214 = v110;
                              v215 = 0x3ff4000000000000 as *mut u8;
                              v216._0_16_ = dat_107812010;
                              v217 = 0x107bb710c as *mut u8;
                              v106 = 1;
                              v218 = 0xb;
                              v219 = v110;
                              v220 = 0x3ff4000000000000 as *mut u8;
                              v221._0_16_ = dat_107812010;
                              loop {
                                v53._0_8_ = v106;
                                if v102[-2] == 0 {
                                  break;
                                }
                                v122._0_8_ = v102[2];
                                v122._8_8_ = 0;
                                v133._0_8_ = v102[3];
                                v133._8_8_ = 0;
                                v116._0_8_ = v102[1];
                                v116._8_8_ = 0;
                                __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v116._0_16_,v122._0_16_,ZEXT816(0),v133._0_16_,&mut v55,0x107814a0d,6,v102[-2],v102[-1],_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,*v102,0);
                                v102 = &mut v102[6];
                                v106 += 1;
                                if !(v106 != 0xd) {
                                  break;
                                }
                              }
                              v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x1c);
                              v116._0_16_ = dat_1078120e0;
                              v49 = dat_107812078;
                              v48 = dat_107812070;
                              v47 = dat_107812068;
                              v46 = dat_107812060;
                              v45 = dat_107812058;
                              v98 = dat_107812050;
                              v99 = 0x107814a0d as *mut i64;
                              v101 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                              if v62 != 0 {
                                v104 = (v62 as i32) >> 0xd;
                                v91 = v104 + -1;
                                if 1 <= v104 { // branch-flip
                                  v104 = 0;
                                }
                                else {
                                  v104 = (1 - v104) as u32 / 400 + 1;
                                  v91 += v104 * 400;
                                  v104 *= -0x23ab1;
                                }
                                v53._8_8_ = dat_107812038 as *mut *const ();
                                v53._0_8_ = dat_107812030;
                                v57 = 0x1078123b0 as *mut u8;
                                v171 = 0x10 as *mut i64;
                                v58[0] = dat_107812040 as *mut u8;
                                v54._0_8_ = ((((((v72 >> 4 & 0x1ff) + v100 + -0xaf93b) - v12 / 100) + (v12 * 0x5b5 >> 2) + (v12 / 100 >> 2)) as i32) as i64 * 86400000) as [u8; 8];
                                v58[1] = dat_107812048;
                                v58[2] = dat_107812050;
                                v59 = dat_107812058;
                                v61 = 0x107bb7117 as *mut u8;
                                v172 = 0xe as *mut u8;
                                v60[0] = v85;
                                v60[1] = dat_107812060;
                                v60[2] = dat_107812068;
                                v102 = v54 as *mut u64;
                                v60[3] = dat_107812050;
                                v60[4] = dat_107812058;
                                v60[5] = 0x107bb7125 as *mut u8;
                                v60[6] = 0x11 as *mut u8;
                                v173 = dat_107812070;
                                v174 = dat_107812078;
                                v175 = dat_107812080;
                                v176 = dat_107812088;
                                v60[7] = ((((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v91 / 100) + (v91 * 0x5b5 >> 2) + (v91 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                                v177 = 0x107bb7136 as *mut u8;
                                v178 = 0xf as *mut u8;
                                v179 = v85;
                                v180 = v43;
                                v181 = v44;
                                v182 = dat_107812090;
                                v183 = dat_107812098;
                                v184 = 0x107bb7145 as *mut u8;
                                v185 = 0xf as *mut u8;
                                v186 = v85;
                                v187 = 0x4014000000000000 as *mut u8;
                                v188 = dat_1078120a0;
                                v189 = dat_1078120a8;
                                v190 = 0x4039000000000000;
                                v191 = 0x107bb7154 as *mut u8;
                                v192 = 0xf as *mut u8;
                                v193 = v85;
                                v194 = v43;
                                v195 = v44;
                                v196._8_8_ = dat_107812098 as u64;
                                v196._0_8_ = dat_107812090 as u64;
                                v197 = 0x107bb7163 as *mut u8;
                                v198 = 0xf;
                                v199 = v85;
                                v200 = 0x4014000000000000;
                                v201._8_8_ = dat_1078120a8 as u64;
                                v201._0_8_ = dat_1078120a0 as u64;
                                v202 = 0x4039000000000000 as *mut u8;
                                v203 = 0x107bb7172 as *mut u8;
                                v204 = 0x11 as *mut u8;
                                v205 = v85;
                                v206._8_8_ = dat_1078120b8;
                                v206._0_8_ = dat_1078120b0 as u64;
                                v207 = dat_1078120c0;
                                v208 = dat_1078120c8;
                                v209 = 0x107bb7183 as *mut u8;
                                v210 = 0x11;
                                v211._8_8_ = 0x4008000000000000;
                                v211._0_8_ = v85 as u64;
                                v212 = dat_1078120d0;
                                v213 = dat_1078120d8;
                                v214 = 0x402e000000000000 as *mut u8;
                                v215 = 0x107bb7194 as *mut u8;
                                v216._8_8_ = v110 as u64;
                                v216._0_8_ = 0xf;
                                v217 = dat_1078120b0;
                                v218 = dat_1078120b8;
                                v219 = dat_1078120c0;
                                v220 = dat_1078120c8;
                                v221._8_8_ = 0x10;
                                v221._0_8_ = 0x1078123c0;
                                v222 = v85;
                                v106 = 1;
                                v223 = 0x3ff0000000000000;
                                v224._0_16_ = dat_1078120e0;
                                v225 = 0x4014000000000000;
                                loop {
                                  v53._0_8_ = v106;
                                  if v102[-2] == 0 {
                                    break;
                                  }
                                  v128._0_8_ = v102[3];
                                  v128._8_8_ = 0;
                                  v134._0_8_ = v102[4];
                                  v134._8_8_ = 0;
                                  v117._0_8_ = v102[1];
                                  v117._8_8_ = 0;
                                  v123._0_8_ = v102[2];
                                  v123._8_8_ = 0;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v117._0_16_,v123._0_16_,v128._0_16_,v134._0_16_,&mut v55,_anthropicopencode_,9,v102[-2],v102[-1],_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,*v102,0);
                                  v102 = &mut v102[7];
                                  v106 += 1;
                                  if !(v106 != 0xc) {
                                    break;
                                  }
                                }
                                v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,3);
                                v51 = dat_107812118;
                                v50 = dat_107812110;
                                v99 = _anthropicopencode_ as *mut i64;
                                v101 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                if v62 != 0 {
                                  v104 = (v62 as i32) >> 0xd;
                                  v91 = v104 + -1;
                                  if 1 <= v104 { // branch-flip
                                    v104 = 0;
                                  }
                                  else {
                                    v104 = (1 - v104) as u32 / 400 + 1;
                                    v91 += v104 * 400;
                                    v104 *= -0x23ab1;
                                  }
                                  v53._8_8_ = dat_1078120f8 as *mut *const ();
                                  v53._0_8_ = dat_1078120f0;
                                  v106 = 1;
                                  v57 = 0x1 as *mut u8;
                                  v171 = v86 as *mut i64;
                                  v58[0] = 0xb as *mut u8;
                                  v54._0_8_ = 0x107bb71a3;
                                  v58[1] = v92;
                                  v58[2] = v43;
                                  v59 = v44;
                                  v61 = dat_107812100;
                                  v172 = dat_107812108;
                                  v60[0] = core::ptr::null_mut__;
                                  v60[2] = 0x107bb71a3 as *mut u8;
                                  v102 = &mut v54[8] as *mut u64;
                                  v60[3] = 0xb as *mut u8;
                                  v60[4] = v86;
                                  v60[5] = dat_107812110;
                                  v60[6] = dat_107812118;
                                  v60[7] = dat_107812120;
                                  v173 = dat_107812128;
                                  v174 = 0x1 as *mut u8;
                                  v175 = v107;
                                  v176 = 0x107bb71ae as *mut u8;
                                  v177 = 0xd as *mut u8;
                                  v179 = v153;
                                  v180 = v40;
                                  v181 = dat_107812130;
                                  v182 = dat_107812138;
                                  v178 = v92;
                                  v183 = core::ptr::null_mut__;
                                  v185 = 0x107bb71ae as *mut u8;
                                  v186 = 0xd as *mut u8;
                                  v188 = v48;
                                  v189 = v49;
                                  v190 = dat_107812140;
                                  v191 = dat_107812148;
                                  v187 = v107;
                                  v192 = 0x1 as *mut u8;
                                  v193 = v107;
                                  v194 = 0x107bb71bb as *mut u8;
                                  v195 = 0xc as *mut u8;
                                  v161 = SUB168(v116._0_16_,0);
                                  v162 = SUB168(v116._0_16_,8);
                                  v197 = v161;
                                  v198 = v162;
                                  v196._8_8_ = 0x3ff0000000000000;
                                  v196._0_8_ = v92 as u64;
                                  v199 = 0x4018000000000000 as *mut u8;
                                  v200 = 0;
                                  v201._8_8_ = 0x107bb71bb;
                                  v202 = 0xc as *mut u8;
                                  v203 = v107;
                                  v204 = v41;
                                  v205 = v42;
                                  v206._8_8_ = dat_107812158;
                                  v206._0_8_ = dat_107812150;
                                  v207 = core::ptr::null_mut__;
                                  v209 = 0x107bb71c7 as *mut u8;
                                  v210 = 9;
                                  v212 = dat_107812160;
                                  v213 = dat_107812168;
                                  v211._8_8_ = 0x4000000000000000;
                                  v211._0_8_ = v87;
                                  v214 = 0x4024000000000000 as *mut u8;
                                  v215 = core::ptr::null_mut__;
                                  v216._8_8_ = 0x107bb71d0;
                                  v217 = 0xa as *mut u8;
                                  v218 = v87;
                                  v219 = dat_107812170;
                                  v220 = dat_107812178;
                                  v221._8_8_ = dat_107812188;
                                  v221._0_8_ = dat_107812180;
                                  v222 = core::ptr::null_mut__;
                                  v224._8_8_ = 0xb;
                                  v224._0_8_ = 0x107bb71da;
                                  v225 = (((((v70 >> 4 & 0x1ff) + v160 + -0xaf93b) - v11 / 100) + (v11 * 0x5b5 >> 2) + (v11 / 100 >> 2)) as i32) as i64 * 86400000;
                                  v226 = 0x4000000000000000;
                                  v227._8_8_ = dat_107812198;
                                  v227._0_8_ = dat_107812190;
                                  v228 = 0x4024000000000000;
                                  v229 = 0;
                                  v231 = 0x107bb71e5 as *mut u8;
                                  v232 = 0xb as *mut u8;
                                  v233 = (((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v91 / 100) + (v91 * 0x5b5 >> 2) + (v91 / 100 >> 2)) as i32) as i64 * 86400000;
                                  v234 = v46;
                                  v235 = v47;
                                  v236 = v98;
                                  v237 = v45;
                                  loop {
                                    v53._0_8_ = v106;
                                    v87 = v102[-3];
                                    if v87 == 2 {
                                      break;
                                    }
                                    v143 = f64::from_bits(v102[4] as u64);
                                    v139 = f64::from_bits(v102[5] as u64);
                                    v149 = f64::from_bits(v102[2] as u64);
                                    v146 = f64::from_bits(v102[3] as u64);
                                    v141 = *v102;
                                    v145 = v102[1];
                                    v142 = v102[-2];
                                    v148 = v102[-1];
                                    v28._8_8_ = 0;
                                    v28._0_8_ = v149;
                                    v25._8_8_ = 0;
                                    v25._0_8_ = v146;
                                    v20._8_8_ = 0;
                                    v20._0_8_ = v143;
                                    v14._8_8_ = 0;
                                    v14._0_8_ = v139;
                                    __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v28._0_16_,v25._0_16_,v20._0_16_,v14._0_16_,&mut v55,0x107814a0d,6,v148,v141,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v145,v87,v142,0x107bb7326 as *mut u8,0x2e);
                                    v150 = 0;
                                    v151 = 0;
                                    v152 = 0;
                                    v135._0_8_ = v139 * 1.5;
                                    v135._8_8_ = 0;
                                    v29._8_8_ = 0;
                                    v29._0_8_ = v149 + v149;
                                    v31._8_8_ = 0;
                                    v31._0_8_ = v146 + v146;
                                    v33._8_8_ = 0;
                                    v33._0_8_ = v143 + v143;
                                    __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v29._0_16_,v31._0_16_,v33._0_16_,v135._0_16_,&mut v55,0x107814a0d,6,v148,v141,0x107813dca,0xc,v145,v87,v142,0x107bb7326 as *mut u8,0x2e);
                                    v136._0_8_ = v139 + v139;
                                    v136._8_8_ = 0;
                                    v30._8_8_ = v150;
                                    v30._0_8_ = v149 + v149;
                                    v32._8_8_ = v151;
                                    v32._0_8_ = v146 + v146;
                                    v34._8_8_ = v152;
                                    v34._0_8_ = v143 + v143;
                                    __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v30._0_16_,v32._0_16_,v34._0_16_,v136._0_16_,&mut v55,0x107814a0d,6,v148,v141,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v145,v87,v142,0x107bb7326 as *mut u8,0x2e);
                                    v118._0_8_ = v149 * 4.0;
                                    v118._8_8_ = 0;
                                    v124._0_8_ = v146 * 4.0;
                                    v124._8_8_ = 0;
                                    v129._0_8_ = v143 * 4.0;
                                    v129._8_8_ = 0;
                                    v137._0_8_ = v139 * 3.0;
                                    v137._8_8_ = 0;
                                    __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v118._0_16_,v124._0_16_,v129._0_16_,v137._0_16_,&mut v55,0x107814a0d,6,v148,v141,_fast_long_contextPickercandidatesdelta_app::default_visibility_settings::DefaultVisibilitySettingsViewdelta_app::production_database_settings::ProductionDatabaseSettingsViewSkillsdelta_app::global_rules_settings::GlobalRulesSettingsViewdelta_app::prepare_script_settings::PrepareScriptSettingsViewthread_view::agent_profiles_settings::AgentProfilesSettingsViewdelta_app::mcp_settings::McpSettingsPageChange_Build_IconchanneltaskbarAppearanceCould_not_attach_app_icon_settings_to_Appearance_settingsdelta_app::settings_windowUnreadable_local_historyMount_activeMissing_local_historyNo_workspace_or_mount_ownerProjectSyncNoticeProjects_Sync_to_the_CloudDelta_enables_real_time_sharing_of_threads_across_your_devices_with_collaborators__You_always_control_who_can_see_each_thread_and_its_code_got_itAdd_Project_to_ThreadAdd_Project_,0x11,v145,v87,v142,0x107bb7326 as *mut u8,0x2e);
                                    v102 = &mut v102[9];
                                    v106 += 1;
                                    if !(v106 != 0xb) {
                                      break;
                                    }
                                  }
                                  v141 = 0;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4000000000000000),ZEXT816(0x3fc999999999999a),ZEXT816(0x4004000000000000),ZEXT816(0x4024000000000000),&mut v55,_anthropicopencode_,9,0x107bb71f0 as *mut u8,0xf,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v85,1,v88,0x107bb71ff as *mut u8,0x1e);
                                  v153 = v110;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4008000000000000),ZEXT816(0x3fd3333333333333),ZEXT816(0x400e000000000000),ZEXT816(0x402e000000000000),&mut v55,_anthropicopencode_,9,0x107bb71f0 as *mut u8,0xf,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v88,1,v110,0x107bb71ff as *mut u8,0x1e);
                                  v15._8_8_ = v141;
                                  v15._0_8_ = 0x3fc999999999999a;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4000000000000000),v15._0_16_,ZEXT816(0x4004000000000000),ZEXT816(0x4024000000000000),&mut v55,_anthropicopencode_,9,0x107bb71f0 as *mut u8,0xf,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v110,0,v153,0x107bb71ff as *mut u8,0x1e);
                                  v98 = v274;
                                  v141 = v273;
                                  v142 = 0;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4024000000000000),ZEXT816(0x3ff0000000000000),ZEXT816(0x4029000000000000),ZEXT816(0x4049000000000000),&mut v55,_anthropicopencode_,9,0x107bb7136 as *mut u8,0xf,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v85,0,v153,v273,v274);
                                  v145 = 0;
                                  v148 = 0;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x403e000000000000),ZEXT816(0x4008000000000000),ZEXT816(0x4042c00000000000),ZEXT816(0x4062c00000000000),&mut v55,_anthropicopencode_,9,0x107bb7145 as *mut u8,0xf,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v85,0,v153,v141,v98);
                                  v21._8_8_ = v145;
                                  v21._0_8_ = 0x4042c00000000000;
                                  v26._8_8_ = v148;
                                  v26._0_8_ = 0x4062c00000000000;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x403e000000000000),ZEXT816(0x4008000000000000),v21._0_16_,v26._0_16_,&mut v55,_anthropicopencode_,9,0x107bb7154 as *mut u8,0xf,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v85,0,v153,v141,v98);
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x403e000000000000),ZEXT816(0),ZEXT816(0),ZEXT816(0x4066800000000000),&mut v55,0x107814a0d,6,0x107bb721d as *mut u8,0xb,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v105,0,v153,0x107bb7326 as *mut u8,0x2e);
                                  v145 = 0;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x3ffc000000000000),ZEXT816(0x3fc6666666666666),ZEXT816(0),ZEXT816(0x402c000000000000),&mut v55,0x107814a0d,6,0x107bb7228 as *mut u8,0xd,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v85,0,v153,0x107bb7326 as *mut u8,0x2e);
                                  v22._8_8_ = v145;
                                  v22._0_8_ = 0x3fc6666666666666;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x3ffc000000000000),v22._0_16_,ZEXT816(0),ZEXT816(0x402c000000000000),&mut v55,0x107814a0d,6,0x107bb7235 as *mut u8,7,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v85,0,v153,0x107bb7326 as *mut u8,0x2e);
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x3fd0000000000000),ZEXT816(0x3f9999999999999a),ZEXT816(0),ZEXT816(0x4000000000000000),&mut v55,0x107814a0d,6,0x107bb723c as *mut u8,10,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v85,0,v153,0x107bb7326 as *mut u8,0x2e);
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x3fa999999999999a),ZEXT816(0x3f747ae147ae147b),ZEXT816(0),ZEXT816(0x3fd999999999999a),&mut v55,0x107814a0d,6,0x107bb7246 as *mut u8,10,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v85,0,v153,0x107bb7326 as *mut u8,0x2e);
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4014000000000000),ZEXT816(0x3fe0000000000000),ZEXT816(0x4019000000000000),ZEXT816(0x4039000000000000),&mut v55,_anthropicopencode_,9,0x107bb7250 as *mut u8,0xd,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v97,0,v153,0x107bb71ff as *mut u8,0x1e);
                                  v16._8_8_ = v142;
                                  v16._0_8_ = 0x4049000000000000;
                                  __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4024000000000000),ZEXT816(0x3ff0000000000000),ZEXT816(0x4029000000000000),v16._0_16_,&mut v55,_anthropicopencode_,9,0x107bb7250 as *mut u8,0xd,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v97,0,v153,v141,v98);
                                  v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x16);
                                  v99 = _anthropicopencode_ as *mut i64;
                                  v101 = v97;
                                  if v62 != 0 {
                                    v104 = (v62 as i32) >> 0xd;
                                    v91 = v104 + -1;
                                    if 1 <= v104 { // branch-flip
                                      v104 = 0;
                                    }
                                    else {
                                      v104 = (1 - v104) as u32 / 400 + 1;
                                      v91 += v104 * 400;
                                      v104 *= -0x23ab1;
                                    }
                                    __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4010000000000000),ZEXT816(0x3fc999999999999a),ZEXT816(0x4014000000000000),ZEXT816(0x4034000000000000),&mut v55,_anthropicopencode_,9,0x107bb7354 as *mut u8,0xf,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,(((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v91 / 100) + (v91 * 0x5b5 >> 2) + (v91 / 100 >> 2)) as i32) as i64 * 86400000,0,v153,0x107bb71ff as *mut u8,0x1e);
                                    v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,0x16);
                                    if v62 != 0 {
                                      v104 = (v62 as i32) >> 0xd;
                                      v91 = v104 + -1;
                                      if 1 <= v104 { // branch-flip
                                        v104 = 0;
                                      }
                                      else {
                                        v104 = (1 - v104) as u32 / 400 + 1;
                                        v91 += v104 * 400;
                                        v104 *= -0x23ab1;
                                      }
                                      v141 = 0;
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4020000000000000),ZEXT816(0x3fd999999999999a),ZEXT816(0x4024000000000000),ZEXT816(0x4044000000000000),&mut v55,_anthropicopencode_,9,0x107bb7354 as *mut u8,0xf,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,(((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v91 / 100) + (v91 * 0x5b5 >> 2) + (v91 / 100 >> 2)) as i32) as i64 * 86400000,0,v153,0x107bb71ff as *mut u8,0x1e);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4029000000000000),ZEXT816(0x3ff4000000000000),ZEXT816(0),ZEXT816(0x4052c00000000000),&mut v55,0x107814a0d,6,0x107bb70b1 as *mut u8,7,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v111,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4014000000000000),ZEXT816(0x3fe0000000000000),ZEXT816(0),ZEXT816(0x403e000000000000),&mut v55,0x107814a0d,6,0x107bb7092 as *mut u8,7,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v105,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x400c000000000000),ZEXT816(0x3fd6666666666666),ZEXT816(0),ZEXT816(0x403c000000000000),&mut v55,0x107814a0d,6,0x107bb7228 as *mut u8,0xd,_fastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,v85,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4024000000000000),ZEXT816(0x3ff0000000000000),ZEXT816(0),ZEXT816(0x4046800000000000),&mut v55,0x107814a0d,6,0x107bb70b1 as *mut u8,7,0x107813dca,0xc,v111,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      v142 = 0;
                                      v145 = 0;
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x404e000000000000),ZEXT816(0),ZEXT816(0),ZEXT816(0x4070e00000000000),&mut v55,0x107814a0d,6,0x107bb70b8 as *mut u8,0xb,0x107813dca,0xc,v111,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4014000000000000),ZEXT816(0x3fe0000000000000),ZEXT816(0),ZEXT816(0x4036800000000000),&mut v55,0x107814a0d,6,0x107bb7092 as *mut u8,7,0x107813dca,0xc,v105,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      v23._8_8_ = v142;
                                      v23._0_8_ = 0x404e000000000000;
                                      v27._8_8_ = v145;
                                      v27._0_8_ = 0x4070e00000000000;
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(v23._0_16_,ZEXT816(0),ZEXT816(0),v27._0_16_,&mut v55,0x107814a0d,6,0x107bb721d as *mut u8,0xb,0x107813dca,0xc,v105,0,v153,0x107bb7326 as *mut u8,0x2e);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4000000000000000),ZEXT816(0x3fe0000000000000),ZEXT816(0x4000000000000000),ZEXT816(0x4018000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,_grok_4_7API_moderoleZ_aihighBackName_,8,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v96,0,v153,0x107bb7302 as *mut u8,0x24);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4010000000000000),ZEXT816(0x3ff0000000000000),ZEXT816(0x4010000000000000),ZEXT816(0x4028000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,_grok_4_7API_moderoleZ_aihighBackName_,8,0x107813dca,0xc,v96,0,v153,0x107bb7302 as *mut u8,0x24);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4000000000000000),ZEXT816(0x3fe0000000000000),ZEXT816(0x4000000000000000),ZEXT816(0x4018000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,_grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v96,0,v153,0x107bb7302 as *mut u8,0x24);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4010000000000000),ZEXT816(0x3ff0000000000000),ZEXT816(0x4010000000000000),ZEXT816(0x4028000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,_grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8,0x107813dca,0xc,v96,0,v153,0x107bb7302 as *mut u8,0x24);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4000000000000000),ZEXT816(0x3fd3333333333333),ZEXT816(0x4000000000000000),ZEXT816(0x4018000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,_grok_4_5grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v96,0,v153,0x107bb7302 as *mut u8,0x24);
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4010000000000000),ZEXT816(0x3fe3333333333333),ZEXT816(0x4010000000000000),ZEXT816(0x4028000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,_grok_4_5grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8,0x107813dca,0xc,v96,0,v153,0x107bb7302 as *mut u8,0x24);
                                      v101 = 0x107bb72f4 as *mut u8;
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x3ff0000000000000),ZEXT816(0x3fc999999999999a),ZEXT816(0),ZEXT816(0x4000000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,0x107bb72f4 as *mut u8,0xe,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v110,0,v153,0x107bb7302 as *mut u8,0x24);
                                      v17._8_8_ = v141;
                                      v17._0_8_ = 0x3fd999999999999a;
                                      __RNCNvNtCs8hsSsqM5tuH_9delta_app11model_usage11seed_prices0B5_(ZEXT816(0x4000000000000000),v17._0_16_,ZEXT816(0),ZEXT816(0x4010000000000000),&mut v55,_x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_,4,0x107bb72f4 as *mut u8,0xe,0x107813dca,0xc,v110,0,v153,0x107bb7302 as *mut u8,0x24);
                                      v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                      v99 = _x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen_Uuidcopy_ as *mut i64;
                                      if v62 != 0 {
                                        v104 = (v62 as i32) >> 0xd;
                                        v63 = v104 - 1;
                                        if 1 <= v104 { // branch-flip
                                          v104 = 0;
                                          v64 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                        }
                                        else {
                                          v104 = (1 - v104) as u32 / 400 + 1;
                                          v63 += v104 * 400;
                                          v104 *= -0x23ab1;
                                          v64 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                        }
                                        v101 = (v63 as u64) as *mut u8;
                                        if v64 != 0 {
                                          v91 = (v64 as i32) >> 0xd;
                                          v109 = v91 + -1;
                                          if 1 <= v91 { // branch-flip
                                            v91 = 0;
                                            v65 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                          }
                                          else {
                                            v91 = (1 - v91) as u32 / 400 + 1;
                                            v109 += v91 * 400;
                                            v91 *= -0x23ab1;
                                            v65 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                          }
                                          if v65 != 0 {
                                            v94 = (v65 as i32) >> 0xd;
                                            v66 = v94 - 1;
                                            if 1 <= v94 { // branch-flip
                                              v94 = 0;
                                              v67 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                            }
                                            else {
                                              v94 = (1 - v94) as u32 / 400 + 1;
                                              v66 += v94 * 400;
                                              v94 *= -0x23ab1;
                                              v67 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,2,0x13);
                                            }
                                            v99 = (v66 as u64) as *mut i64;
                                            if v67 != 0 {
                                              v112 = (v67 as i32) >> 0xd;
                                              v5 = v112 + -1;
                                              if 1 <= v112 { // branch-flip
                                                v37._12_4_ = 0;
                                                v37._0_12_ = v167._4_12_;
                                                v167._0_16_ = v37._0_16_ << 0x20;
                                                v68 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,2);
                                              }
                                              else {
                                                v112 = (1 - v112) as u32 / 400 + 1;
                                                v5 += v112 * 400;
                                                v167._0_4_ = v112 * -0x23ab1;
                                                v68 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,9,2);
                                              }
                                              if v68 != 0 {
                                                v112 = (v68 as i32) >> 0xd;
                                                v1 = v112 + -1;
                                                if 1 <= v112 { // branch-flip
                                                  v164 = 0;
                                                  v69 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                }
                                                else {
                                                  v164 = (1 - v112) as u32 / 400 + 1;
                                                  v1 += v164 * 400;
                                                  v164 *= -0x23ab1;
                                                  v69 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                }
                                                if v69 != 0 {
                                                  v112 = (v69 as i32) >> 0xd;
                                                  v6 = v112 + -1;
                                                  if 1 <= v112 { // branch-flip
                                                    v112 = 0;
                                                    v70 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                  }
                                                  else {
                                                    v112 = (1 - v112) as u32 / 400 + 1;
                                                    v6 += v112 * 400;
                                                    v112 *= -0x23ab1;
                                                    v70 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                  }
                                                  if v70 != 0 {
                                                    v2 = (v70 as i32) >> 0xd;
                                                    v7 = v2 + -1;
                                                    if 1 <= v2 { // branch-flip
                                                      v2 = 0;
                                                      v71 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                    }
                                                    else {
                                                      v2 = (1 - v2) as u32 / 400 + 1;
                                                      v7 += v2 * 400;
                                                      v2 *= -0x23ab1;
                                                      v71 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                    }
                                                    if v71 != 0 {
                                                      v8 = (v71 as i32) >> 0xd;
                                                      v9 = v8 + -1;
                                                      if 1 <= v8 { // branch-flip
                                                        v8 = 0;
                                                        v72 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                      }
                                                      else {
                                                        v8 = (1 - v8) as u32 / 400 + 1;
                                                        v9 += v8 * 400;
                                                        v8 *= -0x23ab1;
                                                        v72 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                      }
                                                      if v72 != 0 {
                                                        v103 = (v72 as i32) >> 0xd;
                                                        v10 = v103 + -1;
                                                        if 1 <= v103 { // branch-flip
                                                          v159 = 0;
                                                          v73 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                        }
                                                        else {
                                                          v159 = (1 - v103) as u32 / 400 + 1;
                                                          v10 += v159 * 400;
                                                          v159 *= -0x23ab1;
                                                          v73 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                        }
                                                        if v73 != 0 {
                                                          v103 = (v73 as i32) >> 0xd;
                                                          v113 = v103 + -1;
                                                          if 1 <= v103 { // branch-flip
                                                            v158 = 0;
                                                            v74 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                          }
                                                          else {
                                                            v158 = (1 - v103) as u32 / 400 + 1;
                                                            v113 += v158 * 400;
                                                            v158 *= -0x23ab1;
                                                            v74 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7eb,1,1);
                                                          }
                                                          if v74 != 0 {
                                                            v103 = (v74 as i32) >> 0xd;
                                                            v11 = v103 + -1;
                                                            if 1 <= v103 { // branch-flip
                                                              v103 = 0;
                                                              v75 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,5,0x13);
                                                            }
                                                            else {
                                                              v103 = (1 - v103) as u32 / 400 + 1;
                                                              v11 += v103 * 400;
                                                              v103 *= -0x23ab1;
                                                              v75 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,5,0x13);
                                                            }
                                                            if v75 != 0 {
                                                              v84 = (v75 as i32) >> 0xd;
                                                              v90 = v84 + -1;
                                                              if 1 <= v84 { // branch-flip
                                                                v155 = 0;
                                                                v76 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7e9,0xc,0x11);
                                                              }
                                                              else {
                                                                v155 = (1 - v84) as u32 / 400 + 1;
                                                                v90 += v155 * 400;
                                                                v155 *= -0x23ab1;
                                                                v76 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7e9,0xc,0x11);
                                                              }
                                                              if v76 != 0 {
                                                                v84 = (v76 as i32) >> 0xd;
                                                                v12 = v84 + -1;
                                                                if 1 <= v84 { // branch-flip
                                                                  v154 = 0;
                                                                  v77 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7e9,0xc,0x11);
                                                                }
                                                                else {
                                                                  v154 = (1 - v84) as u32 / 400 + 1;
                                                                  v12 += v154 * 400;
                                                                  v154 *= -0x23ab1;
                                                                  v77 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7e9,0xc,0x11);
                                                                }
                                                                if v77 != 0 {
                                                                  v108 = (((v12 * 0x5b5) as u32) as u64) as *mut ();
                                                                  v84 = (v77 as i32) >> 0xd;
                                                                  v83 = v84 + -1;
                                                                  if 1 <= v84 { // branch-flip
                                                                    v84 = 0;
                                                                  }
                                                                  else {
                                                                    v84 = (1 - v84) as u32 / 400 + 1;
                                                                    v83 += v84 * 400;
                                                                    v84 *= -0x23ab1;
                                                                  }
                                                                  v105 = 0;
                                                                  v53._8_8_ = dat_1078121a8 as *mut *const ();
                                                                  v53._0_8_ = dat_1078121a0;
                                                                  v99 = 0x107bb725d as *mut i64;
                                                                  v57 = core::ptr::null_mut__;
                                                                  v58[2] = 0x8 as *mut u8;
                                                                  v59 = ((((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v63 as i32 / 100) + (((v63 * 0x5b5) as i32) >> 2) + (v63 as i32 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                                                                  v58[0] = 0xe as *mut u8;
                                                                  v54._0_8_ = 0x107bb725d;
                                                                  v58[1] = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v61 = v48;
                                                                  v172 = v49;
                                                                  v60[0] = 0x4028000000000000 as *mut u8;
                                                                  v60[1] = core::ptr::null_mut__;
                                                                  v60[3] = 0x107bb726b as *mut u8;
                                                                  v60[4] = 0x16 as *mut u8;
                                                                  v60[5] = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v60[6] = 0x8 as *mut u8;
                                                                  v101 = v53;
                                                                  v173 = v48;
                                                                  v174 = v49;
                                                                  v60[7] = ((((((v64 >> 4 & 0x1ff) + v91 + -0xaf93b) - v109 / 100) + (v109 * 0x5b5 >> 2) + (v109 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                                                                  v175 = 0x4028000000000000 as *mut u8;
                                                                  v176 = core::ptr::null_mut__;
                                                                  v178 = 0x107bb725d as *mut u8;
                                                                  v179 = 0xe as *mut u8;
                                                                  v180 = 0x107813dca as *mut u8;
                                                                  v181 = 0xc as *mut u8;
                                                                  v182 = ((((((v65 >> 4 & 0x1ff) + v94 + -0xaf93b) - v66 as i32 / 100) + (((v66 * 0x5b5) as i32) >> 2) + (v66 as i32 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                                                                  v183 = v50;
                                                                  v184 = v51;
                                                                  v185 = 0x4032000000000000 as *mut u8;
                                                                  v186 = core::ptr::null_mut__;
                                                                  v188 = 0x107bb726b as *mut u8;
                                                                  v189 = 0x16 as *mut u8;
                                                                  v190 = 0x107813dca;
                                                                  v191 = 0xc as *mut u8;
                                                                  v192 = ((((((v67 >> 4 & 0x1ff) + v167._0_4_ + -0xaf93b) - v5 / 100) + (v5 * 0x5b5 >> 2) + (v5 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                                                                  v193 = 0x4010000000000000 as *mut u8;
                                                                  v194 = dat_1078121b0;
                                                                  v195 = dat_1078121b8;
                                                                  v196._8_8_ = (((((v69 >> 4 & 0x1ff) + v112 + -0xaf93b) - v6 / 100) + (v6 * 0x5b5 >> 2) + (v6 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v196._0_8_ = 1;
                                                                  v197 = 0x1078123d0 as *mut u8;
                                                                  v198 = 0x10;
                                                                  v199 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v200 = 8;
                                                                  v201._8_8_ = 0x3fe8000000000000;
                                                                  v201._0_8_ = (((((v68 >> 4 & 0x1ff) + v164 + -0xaf93b) - v1 / 100) + (v1 * 0x5b5 >> 2) + (v1 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v202 = dat_1078121c0;
                                                                  v203 = dat_1078121c8;
                                                                  v204 = core::ptr::null_mut__;
                                                                  v206._8_8_ = 0x10;
                                                                  v206._0_8_ = 0x1078123d0;
                                                                  v207 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v208 = 0x8 as *mut u8;
                                                                  v209 = ((((((v70 >> 4 & 0x1ff) + v2 + -0xaf93b) - v7 / 100) + (v7 * 0x5b5 >> 2) + (v7 / 100 >> 2)) as i32) as i64 * 86400000) as *mut u8;
                                                                  v211._0_16_ = dat_1078121d0;
                                                                  v210 = 0x3ff8000000000000;
                                                                  v212 = 0x1 as *mut u8;
                                                                  v213 = (((((v71 >> 4 & 0x1ff) + v8 + -0xaf93b) - v9 / 100) + (v9 * 0x5b5 >> 2) + (v9 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v214 = 0x1078123e0 as *mut u8;
                                                                  v215 = 0x10 as *mut u8;
                                                                  v216._8_8_ = 8;
                                                                  v216._0_8_ = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_ as u64;
                                                                  v217 = v110;
                                                                  v218 = 0x3fe8000000000000;
                                                                  v219 = dat_1078121c0;
                                                                  v220 = dat_1078121c8;
                                                                  v38._8_8_ = 0;
                                                                  v38._0_8_ = v221._8_8_;
                                                                  v221._0_16_ = v38._0_16_ << 0x40;
                                                                  v222 = 0x1078123e0 as *mut u8;
                                                                  v223 = 0x10;
                                                                  v224._8_8_ = 8;
                                                                  v224._0_8_ = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_ as u64;
                                                                  v225 = (((((v72 >> 4 & 0x1ff) + v159 + -0xaf93b) - v10 / 100) + (v10 * 0x5b5 >> 2) + (v10 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v226 = 0x3ff8000000000000;
                                                                  v227._0_16_ = dat_1078121d0;
                                                                  v228 = 1;
                                                                  v229 = (((((v73 >> 4 & 0x1ff) + v158 + -0xaf93b) - v113 / 100) + (v113 * 0x5b5 >> 2) + (v113 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v230 = 0x1078123f0;
                                                                  v231 = 0x10 as *mut u8;
                                                                  v232 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v233 = 8;
                                                                  v234 = v110;
                                                                  v235 = 0x3fe8000000000000 as *mut u8;
                                                                  v236 = dat_1078121c0;
                                                                  v237 = dat_1078121c8;
                                                                  v238 = 0;
                                                                  v239 = 0x1078123f0;
                                                                  v240 = 0x10;
                                                                  v241 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v242 = 8;
                                                                  v243 = (((((v74 >> 4 & 0x1ff) + v103 + -0xaf93b) - v11 / 100) + (v11 * 0x5b5 >> 2) + (v11 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v244 = 0x3ff8000000000000;
                                                                  v245._0_16_ = dat_1078121d0;
                                                                  v246 = 0;
                                                                  v247 = 0x107812400;
                                                                  v248 = 0x10;
                                                                  v249 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v250 = 8;
                                                                  v251 = (((((v75 >> 4 & 0x1ff) + v155 + -0xaf93b) - v90 / 100) + (v90 * 0x5b5 >> 2) + (v90 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v252 = 0x3ff8000000000000;
                                                                  v253 = dat_1078121e0;
                                                                  v254 = dat_1078121e8;
                                                                  v255 = 0;
                                                                  v256 = 0x107bb7281 as *mut u8;
                                                                  v257 = 0xe;
                                                                  v258 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v259 = 8;
                                                                  v260 = (((((v76 >> 4 & 0x1ff) + v154 + -0xaf93b) - v12 / 100) + (v12 * 0x5b5 >> 2) + (v12 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v261 = 0x3fe0000000000000;
                                                                  v262 = dat_1078121f0;
                                                                  v263 = dat_1078121f8;
                                                                  v264 = 0;
                                                                  v265 = 0x107bb728f as *mut u8;
                                                                  v266 = 0x16;
                                                                  v267 = _standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_;
                                                                  v268 = 8;
                                                                  v269 = (((((v77 >> 4 & 0x1ff) + v84 + -0xaf93b) - v83 / 100) + (v83 * 0x5b5 >> 2) + (v83 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                  v270 = 0x3fe0000000000000;
                                                                  v96 = 1;
                                                                  v271 = dat_1078121f0;
                                                                  v272 = dat_1078121f8;
                                                                  loop {
                                                                    v53._0_8_ = v96;
                                                                    v106 = *((&mut v57 as i64 + v105) as *mut i64);
                                                                    if v106 == 2 {
                                                                      break;
                                                                    }
                                                                    v87 = *(&mut v54[v105 + -8] as *mut i64);
                                                                    v81 = *(&mut v54[v105] as *mut *mut ());
                                                                    v101 = *(&mut v54[v105 + 8] as *mut *mut u8);
                                                                    v3 = *((v58 as i64 + v105 + 8) as *mut *mut ());
                                                                    v99 = *((v58 as i64 + v105 + 0x10) as *mut *mut i64);
                                                                    v88 = *((&mut v59 as i64 + v105) as *mut i64);
                                                                    v144 = *((v60 as i64 + v105 + -8) as *mut i64);
                                                                    v140 = *((v60 as i64 + v105) as *mut i64);
                                                                    v147 = *((&mut v61 as i64 + v105) as *mut i64);
                                                                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                    v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
                                                                    if v78 == core::ptr::null_mut__ {
                                                                      /* kuna: unstructured goto to label_100f17544 */ panic!("kuna: unstructured goto to label_100f17544");
                                                                    }
                                                                    *(&mut v78[1] as *mut u16) = 0x656c;
                                                                    *v78 = 0x676f6f67;
                                                                    if (v101 as i64) < 0 {
                                                                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v108);
                                                                      v167._0_8_ = v82 as [u8; 8];
// label_100f16ebc:
                                                                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v167._0_8_);
                                                                      break;
                                                                    }
                                                                    if v101 != core::ptr::null_mut__ { // branch-flip
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v108 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v101,1) as *mut ();
                                                                      if v108 == core::ptr::null_mut__ {
                                                                        /* kuna: unstructured goto to label_100f1755c */ panic!("kuna: unstructured goto to label_100f1755c");
                                                                      }
                                                                      memcpy(v108,v81,v101 as u64);
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f,1) as *mut [u8; 16];
                                                                      v116._0_16_ = s_107bb706a._571_16_;
                                                                      v122._0_16_ = s_107bb706a._587_16_;
                                                                      v133._0_16_ = s_107bb706a._603_16_;
                                                                      v39 = s_107bb706a._619_15_;
                                                                      v114 = v170;
                                                                    }
                                                                    else {
                                                                      v108 = 0x1 as *mut ();
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f,1) as *mut [u8; 16];
                                                                      v116._0_16_ = s_107bb706a._571_16_;
                                                                      v122._0_16_ = s_107bb706a._587_16_;
                                                                      v133._0_16_ = s_107bb706a._603_16_;
                                                                      v39 = s_107bb706a._619_15_;
                                                                      v114 = v170;
                                                                    }
                                                                    s_107bb706a._571_16_ = v116._0_16_;
                                                                    s_107bb706a._587_16_ = v122._0_16_;
                                                                    s_107bb706a._603_16_ = v133._0_16_;
                                                                    s_107bb706a._619_15_ = v39;
                                                                    v170 = v114;
                                                                    if v79 == core::ptr::null_mut__ {
                                                                      /* kuna: unstructured goto to label_100f17550 */ panic!("kuna: unstructured goto to label_100f17550");
                                                                    }
                                                                    v35[0xf] = s_107bb706a[0x27a];
                                                                    v35._0_15_ = v39;
                                                                    v79[2] = v133._0_16_;
                                                                    v79[3] = v35._0_16_;
                                                                    v36._1_15_ = s_107bb706a._635_15_;
                                                                    v36[0] = s_107bb706a[0x27a];
                                                                    *(&mut v79[3][0xf] as *mut [u8; 16]) = v36._0_16_;
                                                                    *v79 = v116._0_16_;
                                                                    v79[1] = v122._0_16_;
                                                                    if (v99 as i64) < 0 {
                                                                      /* kuna: unstructured goto to label_100f16ebc */ panic!("kuna: unstructured goto to label_100f16ebc");
                                                                    }
                                                                    if v99 != core::ptr::null_mut__ { // branch-flip
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v80 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v99,1) as *mut ();
                                                                      if v80 == core::ptr::null_mut__ {
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v99); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                                                                      }
                                                                      memcpy(v80,v3,v99 as u64);
                                                                      v114 = v170;
                                                                      if v170 == v55 {
// label_100f16b6c:
                                                                        v114 = v170;
                                                                        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8hsSsqM5tuH_9delta_app11model_usage10ModelPriceE8grow_oneBQ_(&mut v55);
                                                                      }
                                                                    }
                                                                    else {
                                                                      v80 = 0x1 as *mut ();
                                                                      if v114 == v55 {
                                                                        /* kuna: unstructured goto to label_100f16b6c */ panic!("kuna: unstructured goto to label_100f16b6c");
                                                                      }
                                                                    }
                                                                    v89 = (v169 + v114 * 0x88) as *mut i64;
                                                                    *v89 = v106;
                                                                    v89[1] = v87;
                                                                    v89[2] = 6;
                                                                    v89[3] = v78 as i64;
                                                                    v89[4] = 6;
                                                                    v89[5] = v101 as i64;
                                                                    v89[6] = v108 as i64;
                                                                    v89[7] = v101 as i64;
                                                                    v89[8] = 0x4f;
                                                                    v89[9] = v79 as i64;
                                                                    v89[10] = 0x4f;
                                                                    v89[0xb] = v99 as i64;
                                                                    v89[0xc] = v80 as i64;
                                                                    v89[0xd] = v99 as i64;
                                                                    v89[0xe] = v88;
                                                                    v89[0xf] = v147;
                                                                    *(&mut v89[0x10] as *mut u8) = 0;
                                                                    v170 = v114 + 1;
                                                                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                    v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
                                                                    if v78 == core::ptr::null_mut__ {
                                                                      /* kuna: unstructured goto to label_100f17544 */ panic!("kuna: unstructured goto to label_100f17544");
                                                                    }
                                                                    *(&mut v78[1] as *mut u16) = 0x656c;
                                                                    *v78 = 0x676f6f67;
                                                                    if v101 != core::ptr::null_mut__ { // branch-flip
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v108 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v101,1) as *mut ();
                                                                      if v108 == core::ptr::null_mut__ {
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v101); // return-dupe
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v99);
                                                                      }
                                                                      memcpy(v108,v81,v101 as u64);
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f,1) as *mut [u8; 16];
                                                                      v147 = v170;
                                                                    }
                                                                    else {
                                                                      v108 = 0x1 as *mut ();
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f,1) as *mut [u8; 16];
                                                                      v147 = v170;
                                                                    }
                                                                    v170 = v147;
                                                                    if v79 == core::ptr::null_mut__ {
                                                                      /* kuna: unstructured goto to label_100f17550 */ panic!("kuna: unstructured goto to label_100f17550");
                                                                    }
                                                                    v165 = SUB158(v39,0);
                                                                    v166 = SUB168(v35._0_16_,8);
                                                                    v167._0_8_ = SUB168(v133._0_16_,0);
                                                                    v168 = SUB168(v133._0_16_,8);
                                                                    *(v79[2] as *mut [u8; 8]) = v167._0_8_;
                                                                    *(&mut v79[2][8] as *mut u64) = v168;
                                                                    *(v79[3] as *mut u64) = v165;
                                                                    *(&mut v79[3][8] as *mut u64) = v166;
                                                                    *(&mut v79[3][0xf] as *mut [u8; 16]) = v36._0_16_;
                                                                    *v79 = v116._0_16_;
                                                                    v79[1] = v122._0_16_;
                                                                    if v99 != core::ptr::null_mut__ { // branch-flip
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v80 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v99,1) as *mut ();
                                                                      if v80 == core::ptr::null_mut__ {
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v99);
                                                                      }
                                                                      memcpy(v80,v3,v99 as u64);
                                                                      v147 = v170;
                                                                      if v170 == v55 {
// label_100f16cb4:
                                                                        v147 = v170;
                                                                        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8hsSsqM5tuH_9delta_app11model_usage10ModelPriceE8grow_oneBQ_(&mut v55);
                                                                      }
                                                                    }
                                                                    else {
                                                                      v80 = 0x1 as *mut ();
                                                                      if v147 == v55 {
                                                                        /* kuna: unstructured goto to label_100f16cb4 */ panic!("kuna: unstructured goto to label_100f16cb4");
                                                                      }
                                                                    }
                                                                    v89 = (v169 + v147 * 0x88) as *mut i64;
                                                                    *v89 = v106;
                                                                    v89[1] = v87;
                                                                    v89[2] = 6;
                                                                    v89[3] = v78 as i64;
                                                                    v89[4] = 6;
                                                                    v89[5] = v101 as i64;
                                                                    v89[6] = v108 as i64;
                                                                    v89[7] = v101 as i64;
                                                                    v89[8] = 0x4f;
                                                                    v89[9] = v79 as i64;
                                                                    v89[10] = 0x4f;
                                                                    v89[0xb] = v99 as i64;
                                                                    v89[0xc] = v80 as i64;
                                                                    v89[0xd] = v99 as i64;
                                                                    v89[0xe] = v88;
                                                                    v89[0xf] = v144;
                                                                    *(&mut v89[0x10] as *mut u8) = 1;
                                                                    v170 = v147 + 1;
                                                                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                    v78 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
                                                                    if v78 == core::ptr::null_mut__ {
                                                                      /* kuna: unstructured goto to label_100f17544 */ panic!("kuna: unstructured goto to label_100f17544");
                                                                    }
                                                                    *(&mut v78[1] as *mut u16) = 0x656c;
                                                                    *v78 = 0x676f6f67;
                                                                    if v101 != core::ptr::null_mut__ { // branch-flip
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v80 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v101,1) as *mut ();
                                                                      if v80 == core::ptr::null_mut__ {
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v101);
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v99);
                                                                      }
                                                                      memcpy(v80,v81,v101 as u64);
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f,1) as *mut [u8; 16];
                                                                      v108 = v80;
                                                                      v144 = v170;
                                                                    }
                                                                    else {
                                                                      v80 = 0x1 as *mut ();
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v79 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f,1) as *mut [u8; 16];
                                                                      v108 = 0x1 as *mut ();
                                                                      v144 = v170;
                                                                    }
                                                                    v170 = v144;
                                                                    if v79 == core::ptr::null_mut__ {
                                                                      /* kuna: unstructured goto to label_100f17550 */ panic!("kuna: unstructured goto to label_100f17550");
                                                                    }
                                                                    *(v79[2] as *mut [u8; 8]) = v167._0_8_;
                                                                    *(&mut v79[2][8] as *mut u64) = v168;
                                                                    *(v79[3] as *mut u64) = v165;
                                                                    *(&mut v79[3][8] as *mut u64) = v166;
                                                                    *(&mut v79[3][0xf] as *mut [u8; 16]) = v36._0_16_;
                                                                    *v79 = v116._0_16_;
                                                                    v79[1] = v122._0_16_;
                                                                    if v99 != core::ptr::null_mut__ { // branch-flip
                                                                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                                                                      v81 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v99,1) as *mut ();
                                                                      if v81 == core::ptr::null_mut__ {
                                                                        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v99);
                                                                      }
                                                                      memcpy(v81,v3,v99 as u64);
                                                                      v167._0_8_ = v81 as [u8; 8];
                                                                      v144 = v170;
                                                                      if v170 == v55 {
// label_100f16e10:
                                                                        v144 = v170;
                                                                        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8hsSsqM5tuH_9delta_app11model_usage10ModelPriceE8grow_oneBQ_(&mut v55);
                                                                      }
                                                                    }
                                                                    else {
                                                                      v81 = 0x1 as *mut ();
                                                                      v167._0_8_ = 1;
                                                                      if v144 == v55 {
                                                                        /* kuna: unstructured goto to label_100f16e10 */ panic!("kuna: unstructured goto to label_100f16e10");
                                                                      }
                                                                    }
                                                                    v89 = (v169 + v144 * 0x88) as *mut i64;
                                                                    *v89 = v106;
                                                                    v89[1] = v87;
                                                                    v89[2] = 6;
                                                                    v89[3] = v78 as i64;
                                                                    v89[4] = 6;
                                                                    v89[5] = v101 as i64;
                                                                    v89[6] = v80 as i64;
                                                                    v89[7] = v101 as i64;
                                                                    v89[8] = 0x4f;
                                                                    v89[9] = v79 as i64;
                                                                    v89[10] = 0x4f;
                                                                    v89[0xb] = v99 as i64;
                                                                    v89[0xc] = v81 as i64;
                                                                    v89[0xd] = v99 as i64;
                                                                    v89[0xe] = v88;
                                                                    v89[0xf] = v140;
                                                                    *(&mut v89[0x10] as *mut u8) = 3;
                                                                    v170 = v144 + 1;
                                                                    v96 += 1;
                                                                    v105 += 0x50;
                                                                    if !(v96 != 0xe) {
                                                                      break;
                                                                    }
                                                                  }
                                                                  if v52 != core::ptr::null_mut__ {
                                                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v273,v52,1);
                                                                  }
                                                                  v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,10,2);
                                                                  if v62 != 0 {
                                                                    v104 = (v62 as i32) >> 0xd;
                                                                    v91 = v104 + -1;
                                                                    if 1 <= v104 { // branch-flip
                                                                      v104 = 0;
                                                                    }
                                                                    else {
                                                                      v104 = (1 - v104) as u32 / 400 + 1;
                                                                      v91 += v104 * 400;
                                                                      v104 *= -0x23ab1;
                                                                    }
                                                                    v99 = ((((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v91 / 100) + (v91 * 0x5b5 >> 2) + (v91 / 100 >> 2)) as i32) as i64 * 86400000) as *mut i64;
                                                                    v101 = 0x109568f58 as *mut u8;
                                                                    v96 = 0x8a0;
                                                                    loop {
                                                                      v53._0_16_ = *(&mut v101[0x30] as *mut [u8; 16]);
                                                                      v57 = *(&mut v101[0x40] as *mut *mut u8);
                                                                      v171 = *(&mut v101[0x48] as *mut *mut i64);
                                                                      __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage13vendor_prices9add_rates(&mut v55,v53,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v99,v101,*(&mut v101[0x50] as *mut u64),*(&mut v101[0x58] as *mut u64));
                                                                      v101 = &mut v101[0x60];
                                                                      v96 -= 0x60;
                                                                      if !(v96 != 0) {
                                                                        break;
                                                                      }
                                                                    }
                                                                    v52 = _minimaxminimax_m3https___platform_minimax_io_docs_guides_pricing_paygo__verified_2026_10_02_minimax_m2_7minimax_m2_5kimi_k3https___platform_kimi_ai___public_pricing__verified_2026_10_02_kimi_k2_7_codehttps___platform_kimi_ai_docs_pricing_chat_k27_code_md__verified_2026_10_02_kimi_k2_6https___platform_kimi_ai_docs_pricing_chat_k26_md__verified_2026_10_02_qwen3_8_maxhttps___www_qwencloud_com_models_qwen3_8_max__verified_2026_10_02_qwen3_8_flashhttps___www_qwencloud_com_models_qwen3_8_flash__verified_2026_10_02_qwen3_7_maxhttps___www_qwencloud_com_models_qwen3_7_max__verified_2026_10_02_qwen3_7_plushttps___www_qwencloud_com_models_qwen3_7_plus__standard_rates__promotion_excluded__verified_2026_10_02_qwen3_6_plushttps___www_qwencloud_com_models_qwen3_6_plus__verified_2026_10_02_qwen3_5_plushttps___www_qwencloud_com_models_qwen3_5_plus__verified_2026_10_02_xiaomimimo_v2_5_prohttps___platform_xiaomimimo_com_static_docs_price_pay_as_you_go_md__verified_2026_10_02__cache_writes_are_limited_time_free_with_no_published_expiry_mimo_v2_5tencenthy4_previewhttps___intl_cloud_tencent_com_document_product_1300_78937__verified_2026_10_02_hy3longcatlongcat_2_0https___longcat_chat_platform_docs_pricing_long_cat_2_0__regular_rates__limited_time_promotion_excluded__verified_2026_10_02_muse_spark_1_3https___dev_meta_ai_docs_pricing_rate_limits__verified_2026_10_02_muse_spark_1_2muse_spark_1_3_contributormuse_spark_1_2_contributordeepseek_flashhttps___api_docs_deepseek_com_quick_start_pricing__peak_comparison_rates__time_of_day_discounts_excluded__verified_2026_10_02_deepseek_v4_prodeepseek_v4_1_flashzengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_;
                                                                    v273 = 7;
                                                                    v274 = _minimax_m3https___platform_minimax_io_docs_guides_pricing_paygo__verified_2026_10_02_minimax_m2_7minimax_m2_5kimi_k3https___platform_kimi_ai___public_pricing__verified_2026_10_02_kimi_k2_7_codehttps___platform_kimi_ai_docs_pricing_chat_k27_code_md__verified_2026_10_02_kimi_k2_6https___platform_kimi_ai_docs_pricing_chat_k26_md__verified_2026_10_02_qwen3_8_maxhttps___www_qwencloud_com_models_qwen3_8_max__verified_2026_10_02_qwen3_8_flashhttps___www_qwencloud_com_models_qwen3_8_flash__verified_2026_10_02_qwen3_7_maxhttps___www_qwencloud_com_models_qwen3_7_max__verified_2026_10_02_qwen3_7_plushttps___www_qwencloud_com_models_qwen3_7_plus__standard_rates__promotion_excluded__verified_2026_10_02_qwen3_6_plushttps___www_qwencloud_com_models_qwen3_6_plus__verified_2026_10_02_qwen3_5_plushttps___www_qwencloud_com_models_qwen3_5_plus__verified_2026_10_02_xiaomimimo_v2_5_prohttps___platform_xiaomimimo_com_static_docs_price_pay_as_you_go_md__verified_2026_10_02__cache_writes_are_limited_time_free_with_no_published_expiry_mimo_v2_5tencenthy4_previewhttps___intl_cloud_tencent_com_document_product_1300_78937__verified_2026_10_02_hy3longcatlongcat_2_0https___longcat_chat_platform_docs_pricing_long_cat_2_0__regular_rates__limited_time_promotion_excluded__verified_2026_10_02_muse_spark_1_3https___dev_meta_ai_docs_pricing_rate_limits__verified_2026_10_02_muse_spark_1_2muse_spark_1_3_contributormuse_spark_1_2_contributordeepseek_flashhttps___api_docs_deepseek_com_quick_start_pricing__peak_comparison_rates__time_of_day_discounts_excluded__verified_2026_10_02_deepseek_v4_prodeepseek_v4_1_flashzengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_;
                                                                    v275 = 10;
                                                                    v53._8_8_ = 0x3fbeb851eb851eb8 as *mut *const ();
                                                                    v53._0_8_ = 1;
                                                                    v57 = core::ptr::null_mut__;
                                                                    v54._0_16_ = dat_107812200;
                                                                    __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage13vendor_prices9add_rates(&mut v55,&mut v52,0x107813dca,0xc,v99,v53,_https___platform_minimax_io_docs_guides_pricing_paygo__verified_2026_10_02_minimax_m2_7minimax_m2_5kimi_k3https___platform_kimi_ai___public_pricing__verified_2026_10_02_kimi_k2_7_codehttps___platform_kimi_ai_docs_pricing_chat_k27_code_md__verified_2026_10_02_kimi_k2_6https___platform_kimi_ai_docs_pricing_chat_k26_md__verified_2026_10_02_qwen3_8_maxhttps___www_qwencloud_com_models_qwen3_8_max__verified_2026_10_02_qwen3_8_flashhttps___www_qwencloud_com_models_qwen3_8_flash__verified_2026_10_02_qwen3_7_maxhttps___www_qwencloud_com_models_qwen3_7_max__verified_2026_10_02_qwen3_7_plushttps___www_qwencloud_com_models_qwen3_7_plus__standard_rates__promotion_excluded__verified_2026_10_02_qwen3_6_plushttps___www_qwencloud_com_models_qwen3_6_plus__verified_2026_10_02_qwen3_5_plushttps___www_qwencloud_com_models_qwen3_5_plus__verified_2026_10_02_xiaomimimo_v2_5_prohttps___platform_xiaomimimo_com_static_docs_price_pay_as_you_go_md__verified_2026_10_02__cache_writes_are_limited_time_free_with_no_published_expiry_mimo_v2_5tencenthy4_previewhttps___intl_cloud_tencent_com_document_product_1300_78937__verified_2026_10_02_hy3longcatlongcat_2_0https___longcat_chat_platform_docs_pricing_long_cat_2_0__regular_rates__limited_time_promotion_excluded__verified_2026_10_02_muse_spark_1_3https___dev_meta_ai_docs_pricing_rate_limits__verified_2026_10_02_muse_spark_1_2muse_spark_1_3_contributormuse_spark_1_2_contributordeepseek_flashhttps___api_docs_deepseek_com_quick_start_pricing__peak_comparison_rates__time_of_day_discounts_excluded__verified_2026_10_02_deepseek_v4_prodeepseek_v4_1_flashzengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_,0x4b);
                                                                    v62 = __RNvMNtNtCs77YXHQgQ0SS_6chrono5naive4dateNtB2_9NaiveDate12from_ymd_opt(0x7ea,10,2);
                                                                    if v62 != 0 {
                                                                      v104 = (v62 as i32) >> 0xd;
                                                                      v91 = v104 + -1;
                                                                      if 1 <= v104 { // branch-flip
                                                                        v104 = 0;
                                                                      }
                                                                      else {
                                                                        v104 = (1 - v104) as u32 / 400 + 1;
                                                                        v91 += v104 * 400;
                                                                        v104 *= -0x23ab1;
                                                                      }
                                                                      v56[0] = (((((v62 >> 4 & 0x1ff) + v104 + -0xaf93b) - v91 / 100) + (v91 * 0x5b5 >> 2) + (v91 / 100 >> 2)) as i32) as i64 * 86400000;
                                                                      v52 = _zengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_;
                                                                      v273 = 3;
                                                                      v53._8_8_ = 0x107bb6703 as *mut *const ();
                                                                      v53._0_8_ = &mut v52 as u64;
                                                                      v171 = &mut v55;
                                                                      v57 = 0x8 as *mut u8;
                                                                      v54._0_8_ = v56 as [u8; 8];
                                                                      v99 = 0x109569818 as *mut i64;
                                                                      v96 = 0x1500;
                                                                      loop {
                                                                        v105 = *v99;
                                                                        v4 = v99[1];
                                                                        v106 = v99[-4];
                                                                        v125._0_8_ = v99[-3];
                                                                        v125._8_8_ = 0;
                                                                        v87 = v99[-2];
                                                                        v130._0_8_ = v99[-1];
                                                                        v130._8_8_ = 0;
                                                                        v119._0_8_ = f64::from_bits(v99[2] as u64);
                                                                        v119._8_8_ = 0;
                                                                        if 5 <= v4 {
                                                                          v88 = v105 + v4;
                                                                          if (f64::from_bits(v99[3] as u64) == 0.0 && (v119._0_8_ == 0.0 && (*((v88 + -5) as *mut i32) == 0x6572662d && *((v88 + -1) as *mut u8) == b'e'))) {
                                                                            v125._0_16_ = ZEXT816(0);
                                                                            v106 = 1;
                                                                            v87 = 1;
                                                                            v130._0_16_ = ZEXT816(0);
                                                                          }
                                                                        }
                                                                        v99 = &mut v99[8];
                                                                        __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(v119._0_16_,v125._0_16_,v130._0_16_,v53,v105,v4,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v106,v87);
                                                                        v96 -= 0x40;
                                                                        if !(v96 != 0) {
                                                                          break;
                                                                        }
                                                                      }
                                                                      v102 = 0x10956ad18 as *mut u64;
                                                                      v96 = 0x438;
                                                                      loop {
                                                                        v126._0_8_ = v102[-3];
                                                                        v126._8_8_ = 0;
                                                                        v131._0_8_ = v102[-1];
                                                                        v131._8_8_ = 0;
                                                                        v120._0_8_ = v102[3];
                                                                        v120._8_8_ = 0;
                                                                        v138._0_8_ = v102[4];
                                                                        v138._8_8_ = 0;
                                                                        __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(v120._0_16_,v126._0_16_,v131._0_16_,v138._0_16_,v53,*v102,v102[1],0x107813dca,0xc,v102[-4],v102[-2]);
                                                                        v102 = &mut v102[9];
                                                                        v96 -= 0x48;
                                                                        if !(v96 != 0) {
                                                                          break;
                                                                        }
                                                                      }
                                                                      v52 = _gomimo_v2_6_promimo_v2_6_flash_;
                                                                      v273 = 2;
                                                                      v53._8_8_ = _opencode_go_ as *mut *const ();
                                                                      v53._0_8_ = &mut v52 as u64;
                                                                      v171 = &mut v55;
                                                                      v57 = 0xb as *mut u8;
                                                                      v99 = 0x10956b150 as *mut i64;
                                                                      v96 = 0x840;
                                                                      v54._0_8_ = v56 as [u8; 8];
                                                                      loop {
                                                                        v105 = *v99;
                                                                        v4 = v99[1];
                                                                        v106 = v99[-4];
                                                                        v127._0_8_ = v99[-3];
                                                                        v127._8_8_ = 0;
                                                                        v87 = v99[-2];
                                                                        v132._0_8_ = v99[-1];
                                                                        v132._8_8_ = 0;
                                                                        v121._0_8_ = f64::from_bits(v99[2] as u64);
                                                                        v121._8_8_ = 0;
                                                                        if 5 <= v4 {
                                                                          v88 = v105 + v4;
                                                                          if (f64::from_bits(v99[3] as u64) == 0.0 && (v121._0_8_ == 0.0 && (*((v88 + -5) as *mut i32) == 0x6572662d && *((v88 + -1) as *mut u8) == b'e'))) {
                                                                            v127._0_16_ = ZEXT816(0);
                                                                            v106 = 1;
                                                                            v87 = 1;
                                                                            v132._0_16_ = ZEXT816(0);
                                                                          }
                                                                        }
                                                                        v99 = &mut v99[8];
                                                                        __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(v121._0_16_,v127._0_16_,v132._0_16_,v53,v105,v4,_standardIdentityActor_IDDisabledAllocErrBadInputFixArrayReservedFixExt16DiskFullNulError_,8,v106,v87);
                                                                        v96 -= 0x40;
                                                                        if !(v96 != 0) {
                                                                          break;
                                                                        }
                                                                      }
                                                                      v142 = 0;
                                                                      v141 = 0;
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x3fe3333333333333),ZEXT816(0x3fbeb851eb851eb8),v53,_minimax_m3https___platform_minimax_io_docs_guides_pricing_paygo__verified_2026_10_02_minimax_m2_7minimax_m2_5kimi_k3https___platform_kimi_ai___public_pricing__verified_2026_10_02_kimi_k2_7_codehttps___platform_kimi_ai_docs_pricing_chat_k27_code_md__verified_2026_10_02_kimi_k2_6https___platform_kimi_ai_docs_pricing_chat_k26_md__verified_2026_10_02_qwen3_8_maxhttps___www_qwencloud_com_models_qwen3_8_max__verified_2026_10_02_qwen3_8_flashhttps___www_qwencloud_com_models_qwen3_8_flash__verified_2026_10_02_qwen3_7_maxhttps___www_qwencloud_com_models_qwen3_7_max__verified_2026_10_02_qwen3_7_plushttps___www_qwencloud_com_models_qwen3_7_plus__standard_rates__promotion_excluded__verified_2026_10_02_qwen3_6_plushttps___www_qwencloud_com_models_qwen3_6_plus__verified_2026_10_02_qwen3_5_plushttps___www_qwencloud_com_models_qwen3_5_plus__verified_2026_10_02_xiaomimimo_v2_5_prohttps___platform_xiaomimimo_com_static_docs_price_pay_as_you_go_md__verified_2026_10_02__cache_writes_are_limited_time_free_with_no_published_expiry_mimo_v2_5tencenthy4_previewhttps___intl_cloud_tencent_com_document_product_1300_78937__verified_2026_10_02_hy3longcatlongcat_2_0https___longcat_chat_platform_docs_pricing_long_cat_2_0__regular_rates__limited_time_promotion_excluded__verified_2026_10_02_muse_spark_1_3https___dev_meta_ai_docs_pricing_rate_limits__verified_2026_10_02_muse_spark_1_2muse_spark_1_3_contributormuse_spark_1_2_contributordeepseek_flashhttps___api_docs_deepseek_com_quick_start_pricing__peak_comparison_rates__time_of_day_discounts_excluded__verified_2026_10_02_deepseek_v4_prodeepseek_v4_1_flashzengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_,10,0x107813dca,0xc,1,0);
                                                                      v18._8_8_ = v141;
                                                                      v18._0_8_ = 0x3fbeb851eb851eb8;
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x3ff3333333333333),v18._0_16_,ZEXT816(0x3ff8000000000000),ZEXT816(0x4013333333333333),v53,_qwen3_7_plushttps___www_qwencloud_com_models_qwen3_7_plus__standard_rates__promotion_excluded__verified_2026_10_02_qwen3_6_plushttps___www_qwencloud_com_models_qwen3_6_plus__verified_2026_10_02_qwen3_5_plushttps___www_qwencloud_com_models_qwen3_5_plus__verified_2026_10_02_xiaomimimo_v2_5_prohttps___platform_xiaomimimo_com_static_docs_price_pay_as_you_go_md__verified_2026_10_02__cache_writes_are_limited_time_free_with_no_published_expiry_mimo_v2_5tencenthy4_previewhttps___intl_cloud_tencent_com_document_product_1300_78937__verified_2026_10_02_hy3longcatlongcat_2_0https___longcat_chat_platform_docs_pricing_long_cat_2_0__regular_rates__limited_time_promotion_excluded__verified_2026_10_02_muse_spark_1_3https___dev_meta_ai_docs_pricing_rate_limits__verified_2026_10_02_muse_spark_1_2muse_spark_1_3_contributormuse_spark_1_2_contributordeepseek_flashhttps___api_docs_deepseek_com_quick_start_pricing__peak_comparison_rates__time_of_day_discounts_excluded__verified_2026_10_02_deepseek_v4_prodeepseek_v4_1_flashzengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_,0xc,0x107813dca,0xc,1,1);
                                                                      v141 = 0;
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x4000000000000000),ZEXT816(0x3fc999999999999a),ZEXT816(0x4004000000000000),ZEXT816(0x4018000000000000),v53,_qwen3_6_plushttps___www_qwencloud_com_models_qwen3_6_plus__verified_2026_10_02_qwen3_5_plushttps___www_qwencloud_com_models_qwen3_5_plus__verified_2026_10_02_xiaomimimo_v2_5_prohttps___platform_xiaomimimo_com_static_docs_price_pay_as_you_go_md__verified_2026_10_02__cache_writes_are_limited_time_free_with_no_published_expiry_mimo_v2_5tencenthy4_previewhttps___intl_cloud_tencent_com_document_product_1300_78937__verified_2026_10_02_hy3longcatlongcat_2_0https___longcat_chat_platform_docs_pricing_long_cat_2_0__regular_rates__limited_time_promotion_excluded__verified_2026_10_02_muse_spark_1_3https___dev_meta_ai_docs_pricing_rate_limits__verified_2026_10_02_muse_spark_1_2muse_spark_1_3_contributormuse_spark_1_2_contributordeepseek_flashhttps___api_docs_deepseek_com_quick_start_pricing__peak_comparison_rates__time_of_day_discounts_excluded__verified_2026_10_02_deepseek_v4_prodeepseek_v4_1_flashzengemini_3_5_flash_litegpt_5_3_codex_sparkdeepseek_v4_flashdeepseek_v4_flash_vision_expglm_5_3_flashglm_5_3glm_5_2glm_5_1glm_5kimi_k2_5big_pickledeepseek_v4_flash_freemuse_spark_1_3_contributor_freemuse_spark_1_2_contributor_freemimo_v2_6_flash_freelongcat_2_5_preview_freemimo_v2_5_freeling_3_0_flash_fin_freenemotron_3_ultra_freenemotron_3_5_lightning_freefledge_alpha_freeling_3_1_flash_freegomimo_v2_6_promimo_v2_6_flash_,0xc,0x107813dca,0xc,1,1);
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x3fd999999999999a),ZEXT816(0x3fa47ae147ae147b),ZEXT816(0x3fe0000000000000),ZEXT816(0x3ffccccccccccccd),v53,0x107bb71bb as *mut u8,0xc,0x107813dca,0xc,1,1);
                                                                      v24._8_8_ = v142;
                                                                      v24._0_8_ = 0x3fe3333333333333;
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x4010000000000000),v24._0_16_,v53,_grok_4_5grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8,0x107813dca,0xc,1,0);
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x4010000000000000),ZEXT816(0x3ff0000000000000),v53,_grok_4_7API_moderoleZ_aihighBackName_,8,0x107813dca,0xc,1,0);
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(ZEXT816(0x4010000000000000),ZEXT816(0x3ff0000000000000),v53,_grok_4_6grok_4_7API_moderoleZ_aihighBackName_,8,0x107813dca,0xc,1,0);
                                                                      v19._8_8_ = v141;
                                                                      v19._0_8_ = 0x3fc999999999999a;
                                                                      __RNCNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices11seed_prices0B7_(v19._0_16_,ZEXT816(0x3f947ae147ae147b),ZEXT816(0x3fd0000000000000),ZEXT816(0x3fe8000000000000),v53,0x107bb71d0 as *mut u8,10,0x107813dca,0xc,1,1);
                                                                      *a0 = v55;
                                                                      a0[1] = v169;
                                                                      a0[2] = v170;
                                                                      return;
                                                                    }
                                                                  }
                                                                }
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                    }
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107bb7e8f as *mut u8,0x1d,0x1095686c0);
// label_100f17544:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
// label_100f17550:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x4f);
// label_100f1755c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v101);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v99);
}