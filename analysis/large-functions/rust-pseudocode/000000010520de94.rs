// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10520de94
// Symbol: __RNvMs2_NtCsd3o7nXBhynO_6thread13sender_draftsNtB7_10ThreadData17move_draft_before
// Demangled: <thread::ThreadData>::move_draft_before

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCsd3o7nXBhynO_6thread13sender_draftsNtB7_10ThreadData17move_draft_before(mut a0: *mut i64, mut a1: i64, mut a2: *mut u8, mut a3: u64, mut a4: u64) // return-dupe x3
{
  let mut v1: u8; // stack - 0x3510 | w8
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0x3288 | stack - 0x3290 | stack - 0x6a40 | stack - 0x6aa0 | stack - 0x7228 | stack - 0x7230
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0x3288 | stack - 0x3290 | stack - 0x37a8 | stack - 0x37b0 | stack - 0x6a58 | stack - 0x6a60 | stack - 0x6a7f | stack - 0x6a80 | stack - 0x6a87 | stack - 0x6a88 | stack - 0x6a8c | stack - 0x6a90 | stack - 0x7228 | stack - 0x7230 | stack - 0x77d8 | stack - 0x77e0 | stack - 0x7808 | x0 | x19 | x20 | x25 | x28 | x8 | x9
  let mut v4: [u8; 16]; // d1 | q1 | stack - 0x3278 | stack - 0x3280 | stack - 0x3798 | stack - 0x37a0 | stack - 0x6a74 | stack - 0x6a78 | stack - 0x6a7f | stack - 0x6a80 | w23 | w24 | x24
  let mut v5: [u8; 16]; // q0 | stack - 0x3290 | stack - 0x32e8 | stack - 0x32f0 | x1:x0
  let mut v6: [u8; 16]; // q1 | stack - 0x3280 | stack - 0x32d8 | stack - 0x32e0
  let mut v7: u8; // tmp
  let mut v8: u64; // stack - 0x6b00 | stack - 0x77c8 | x23 | x8
  let mut v9: u64; // stack - 0x6ae8 | stack - 0x6b00 | x22 | x24
  let mut v10: u64; // stack - 0x6ae0 | stack - 0x6af8 | x22 | x23
  let mut v11: u32; // stack - 0x6a78
  let mut v12: u32; // stack - 0x6a74
  let mut v13: [u8; 16]; // stack - 0x3290
  let mut v14: [u8; 1104]; // stack - 0x77b0
  let mut v15: u32; // stack - 0x6a78 | stack - 0x6a8f | stack - 0x6a90 | w8
  let mut v16: i64; // d0 | stack - 0x3290 | stack - 0x37b0 | stack - 0x6a78 | stack - 0x7230 | x22 | x8
  let mut v17: u64; // stack - 0x6af8 | x22 | x9
  let mut v18: i64; // d0 | stack - 0x7228 | stack - 0x7330 | w9
  let mut v19: u64; // d0 | stack - 0x71a8 | stack - 0x72b0 | w9
  let mut v20: *mut u8; // stack - 0x6af0 | x8
  let mut v21: *mut u8; // stack - 0x77b8 | x1 | x22 | x23
  let mut v22: u64; // stack - 0x6b00 | stack - 0x77c8 | x23 | x24 | x8
  let mut v23: i64; // stack - 0x3838 | x1
  let mut v24: i64; // stack - 0x3820 | stack - 0x6a80 | x8 | x9
  let mut v25: [i64; 2]; // stack - 0x3808 | x0 | x21 | x28
  let mut v26: i64; // stack - 0x6ad8 | x8
  let mut v27: i64; // stack - 0x6ac8 | x8
  let mut v28: i64; // stack - 0x6ab8 | x8
  let mut v29: u32; // stack - 0x3390 | stack - 0x37f5 | stack - 0x37f8 | w8
  let mut v30: [u8; 128]; // stack - 0x3510 | w8
  let mut v31: [u8; 8]; // stack - 0x6e10
  let mut v32: *mut i64; // d0 | stack - 0x3410 | stack - 0x37d8 | stack - 0x77e8 | x8 | x9
  let mut v33: [u8; 8]; // stack - 0x6df0
  let mut v34: i64; // d0 | stack - 0x3390 | stack - 0x6aa8 | w8
  let mut v35: u64; // d0 | stack - 0x3490
  let mut v36: *mut i64; // stack - 0x7128 | stack - 0x7340 | x8
  let mut v37: *mut u8; // stack - 0x3530 | stack - 0x37f0 | x19 | x22
  let mut v38: [u64; 9]; // d0 | d1 | q0 | q1 | stack - 0x354f | stack - 0x3557 | stack - 0x355f | stack - 0x3567 | stack - 0x356f | stack - 0x3577 | stack - 0x357f | stack - 0x3587 | stack - 0x358f | stack - 0x3590 | stack - 0x69af | stack - 0x69b7 | stack - 0x69bf | stack - 0x69c7 | stack - 0x69cf | stack - 0x69d7 | stack - 0x69df | stack - 0x69e7 | stack - 0x69ef
  let mut v39: u64; // q0 | stack - 0x3290 | stack - 0x6a60 | x1 | x25 | x28
  let mut v40: u64; // d0 | stack - 0x3290 | stack - 0x6a90 | stack - 0x77e0 | x0 | x1 | x2 | x9
  let mut v41: *mut u32; // x2
  let mut v42: *mut i64; // stack - 0x33f8 | stack - 0x3408 | x19 | x22 | x8
  let mut v43: i64; // stack - 0x3288 | stack - 0x3520 | stack - 0x3830 | stack - 0x6a78 | stack - 0x6a80 | stack - 0x6a88 | stack - 0x77d8 | stack - 0x7800 | stack - 0x7810 | tmp_ldxn | x0 | x10 | x19 | x20 | x22 | x8 | x9
  let mut v44: *mut u8; // stack - 0x3518 | stack - 0x3528 | stack - 0x77b8 | x0 | x19 | x23
  let mut v45: i64; // x19
  let mut v46: u64; // stack - 0x3288 | stack - 0x6a70 | stack - 0x6a88 | stack - 0x7228 | stack - 0x77d0 | stack - 0x77d8 | x0 | x19 | x20 | x21 | x8
  let mut v47: *mut u64; // x22
  let mut v48: *mut u8; // stack - 0x37f0 | x19 | x22
  let mut v49: u64; // x1 | x23
  let mut v50: *mut u64; // x23
  let mut v51: i64; // stack - 0x6a68 | stack - 0x7220 | x23
  let mut v52: *mut i64; // x23 | x9
  let mut v53: u64; // stack - 0x3800 | stack - 0x6a88 | stack - 0x6a90 | stack - 0x77f0 | x24 | x25
  let mut v54: *mut u8; // x24 | x25
  let mut v55: i64; // stack - 0x3280 | stack - 0x6a80 | x24
  let mut v56: *mut (); // x25
  let mut v57: u64; // d1
  let mut v58: u64; // q1
  let mut v59: u64; // d2 | q2
  let mut v60: u64; // d3 | q2
  let mut v61: u64; // q3
  let mut v62: i64; // stack - 0x6a48 | stack - 0x77f8 | x10 | x9
  let mut v63: u64; // d0 | stack - 0x7118 | stack - 0x7360
  let mut v64: [u8; 5]; // stack - 0x7110 | stack - 0x7358
  let mut v65: [u8; 3]; // stack - 0x710b | stack - 0x7353
  let mut v66: [u8; 5]; // stack - 0x7108 | stack - 0x7350
  let mut v67: u64; // stack - 0x7120 | stack - 0x7338 | x9
  let mut v68: i64; // q0 | stack - 0x7220 | stack - 0x7328
  let mut v69: u64; // d1 | stack - 0x7218 | stack - 0x7320
  let mut v70: u64; // q1 | stack - 0x7210 | stack - 0x7318
  let mut v71: u64; // d0 | stack - 0x71e8 | stack - 0x72f0
  let mut v72: u64; // q0 | stack - 0x71e0 | stack - 0x72e8
  let mut v73: u64; // d1 | stack - 0x71d8 | stack - 0x72e0
  let mut v74: u64; // q1 | stack - 0x71d0 | stack - 0x72d8
  let mut v75: u64; // d0 | stack - 0x71c8 | stack - 0x72d0
  let mut v76: u64; // q0 | stack - 0x71c0 | stack - 0x72c8
  let mut v77: u64; // d1 | stack - 0x71b8 | stack - 0x72c0
  let mut v78: u64; // q1 | stack - 0x71b0 | stack - 0x72b8
  let mut v79: u64; // q0 | stack - 0x71a0 | stack - 0x72a8
  let mut v80: u64; // d1 | stack - 0x7198 | stack - 0x72a0
  let mut v81: u64; // q1 | stack - 0x7190 | stack - 0x7298
  let mut v82: u64; // d0 | stack - 0x7188 | stack - 0x7290
  let mut v83: u64; // q0 | stack - 0x7180 | stack - 0x7288
  let mut v84: u64; // d1 | stack - 0x7178 | stack - 0x7280
  let mut v85: u64; // q1 | stack - 0x7170 | stack - 0x7278
  let mut v86: u64; // d0 | stack - 0x7168 | stack - 0x7270
  let mut v87: u64; // q0 | stack - 0x7160 | stack - 0x7268
  let mut v88: u64; // d1 | stack - 0x7158 | stack - 0x7260
  let mut v89: u64; // q1 | stack - 0x7150 | stack - 0x7258
  let mut v90: u64; // d0 | stack - 0x7148 | stack - 0x7250
  let mut v91: u64; // q0 | stack - 0x7140 | stack - 0x7248
  let mut v92: u64; // d1 | stack - 0x7138 | stack - 0x7240
  let mut v93: u64; // q1 | stack - 0x7130 | stack - 0x7238
  let mut v94: i64; // d0 | q0 | stack - 0x3288 | stack - 0x37a8 | stack - 0x6a70 | stack - 0x7228 | stack - 0x77d0 | x21 | x8
  let mut v95: i64; // d0 | d1 | q0 | stack - 0x37a0 | stack - 0x6a68 | stack - 0x7220 | x23
  let mut v96: i64; // d1 | q0 | q1 | stack - 0x3798 | stack - 0x7218
  let mut v97: i64; // d0 | q1 | stack - 0x3790 | stack - 0x7210
  let mut v98: i64; // q0 | stack - 0x3788 | stack - 0x7208
  let mut v99: i64; // d0 | stack - 0x3780 | stack - 0x7200
  let mut v100: i64; // q0 | stack - 0x3778 | stack - 0x71f8
  let mut v101: i64; // d0 | stack - 0x3770 | stack - 0x71f0
  let mut v102: i64; // d0 | q0 | stack - 0x3768 | stack - 0x71e8
  let mut v103: i64; // d0 | d1 | q0 | stack - 0x3760 | stack - 0x71e0
  let mut v104: i64; // d1 | q0 | q1 | stack - 0x3758 | stack - 0x71d8
  let mut v105: i64; // d0 | q1 | stack - 0x3750 | stack - 0x71d0
  let mut v106: i64; // d0 | q0 | stack - 0x3748 | stack - 0x71c8
  let mut v107: i64; // d0 | d1 | q0 | stack - 0x3740 | stack - 0x71c0
  let mut v108: i64; // d1 | q0 | q1 | stack - 0x3738 | stack - 0x71b8
  let mut v109: u64; // q1 | stack - 0x71b0
  let mut v110: u64; // d0 | stack - 0x71a8
  let mut v111: u64; // q0 | stack - 0x71a0
  let mut v112: u64; // d1 | stack - 0x7198
  let mut v113: u64; // q1 | stack - 0x7190
  let mut v114: u64; // d0 | stack - 0x7188
  let mut v115: u64; // q0 | stack - 0x7180
  let mut v116: u64; // d1 | stack - 0x7178
  let mut v117: u64; // q1 | stack - 0x7170
  let mut v118: u64; // d0 | stack - 0x7168
  let mut v119: u64; // q0 | stack - 0x7160
  let mut v120: u64; // d1 | stack - 0x7158
  let mut v121: u64; // q1 | stack - 0x7150
  let mut v122: u64; // d0 | stack - 0x7148
  let mut v123: u64; // q0 | stack - 0x7140
  let mut v124: u64; // d1 | stack - 0x7138
  let mut v125: u64; // q1 | stack - 0x7130
  let mut v126: *mut i64; // stack - 0x7128 | x8
  let mut v127: u64; // stack - 0x7120 | x9
  let mut v128: u64; // d0 | stack - 0x7118
  let mut v129: [u8; 5]; // stack - 0x7110
  let mut v130: [u8; 3]; // stack - 0x710b
  let mut v131: [u8; 5]; // stack - 0x7108
  let mut v132: u64; // stack - 0x7060
  let mut v133: u8; // stack - 0x6e08 | w8
  let mut v134: u8; // stack - 0x6de8 | w8
  let mut v135: u64; // stack - 0x6ae8 | stack - 0x6b00 | x22 | x24
  let mut v136: u64; // stack - 0x6ae0 | stack - 0x6af8 | x22 | x23
  let mut v137: u8; // stack - 0x6ad0 | w9
  let mut v138: u8; // stack - 0x6ac0 | stack - 0x732f | w9
  let mut v139: u8; // stack - 0x6ab0 | stack - 0x72af | w9
  let mut v140: u32; // stack - 0x3390 | stack - 0x6a2f | stack - 0x6aa8 | w8
  let mut v141: [u8; 3]; // stack - 0x6aa4
  let mut v142: u32; // stack - 0x6a74 | stack - 0x6a8c
  let mut v143: u8; // stack - 0x6a88
  let mut v144: [u8; 7]; // stack - 0x6a87
  let mut v145: u8; // stack - 0x6a80
  let mut v146: [u8; 7]; // stack - 0x6a7f
  let mut v147: u32; // stack - 0x6a78
  let mut v148: u32; // stack - 0x338d | stack - 0x37f5 | stack - 0x6a74 | w8
  let mut v149: u8; // stack - 0x6a70
  let mut v150: [u8; 7]; // stack - 0x6a6f
  let mut v151: u8; // stack - 0x6a68
  let mut v152: [u8; 7]; // stack - 0x6a67
  let mut v153: u8; // stack - 0x6a60
  let mut v154: [u8; 7]; // stack - 0x6a5f
  let mut v155: u8; // stack - 0x6a58
  let mut v156: [u8; 7]; // stack - 0x6a57
  let mut v157: u8; // stack - 0x6a50
  let mut v158: [u8; 7]; // stack - 0x6a4f
  let mut v159: u8; // stack - 0x6a48
  let mut v160: [u8; 7]; // stack - 0x6a47
  let mut v161: u8; // stack - 0x6a40
  let mut v162: [u8; 7]; // stack - 0x6a3f
  let mut v163: u8; // stack - 0x6a38
  let mut v164: [u8; 7]; // stack - 0x6a37
  let mut v165: u32; // stack - 0x6a30
  let mut v166: u32; // stack - 0x6a2c | w8
  let mut v167: u8; // stack - 0x6a28
  let mut v168: [u8; 7]; // stack - 0x6a27
  let mut v169: u8; // stack - 0x6a20
  let mut v170: [u8; 7]; // stack - 0x6a1f
  let mut v171: u8; // stack - 0x6a18
  let mut v172: [u8; 7]; // stack - 0x6a17
  let mut v173: u8; // stack - 0x6a10
  let mut v174: [u8; 7]; // stack - 0x6a0f
  let mut v175: u8; // stack - 0x6a08
  let mut v176: [u8; 7]; // stack - 0x6a07
  let mut v177: u8; // stack - 0x6a00
  let mut v178: [u8; 7]; // stack - 0x69ff
  let mut v179: u8; // stack - 0x69f8
  let mut v180: [u8; 7]; // stack - 0x69f7
  let mut v181: u8; // stack - 0x69f0
  let mut v182: [u8; 7]; // stack - 0x69ef
  let mut v183: u8; // stack - 0x69e8
  let mut v184: [u8; 7]; // stack - 0x69e7
  let mut v185: u8; // stack - 0x69e0
  let mut v186: [u8; 7]; // stack - 0x69df
  let mut v187: u8; // stack - 0x69d8
  let mut v188: [u8; 7]; // stack - 0x69d7
  let mut v189: u8; // stack - 0x69d0
  let mut v190: [u8; 7]; // stack - 0x69cf
  let mut v191: u8; // stack - 0x69c8
  let mut v192: [u8; 7]; // stack - 0x69c7
  let mut v193: u8; // stack - 0x69c0
  let mut v194: [u8; 7]; // stack - 0x69bf
  let mut v195: u8; // stack - 0x69b8
  let mut v196: [u8; 7]; // stack - 0x69b7
  let mut v197: u8; // stack - 0x69b0
  let mut v198: [u8; 7]; // stack - 0x69af
  let mut v199: u8; // stack - 0x69a8
  let mut v200: [u8; 7]; // stack - 0x3547 | stack - 0x69a7
  let mut v201: u8; // stack - 0x3540 | stack - 0x69a0
  let mut v202: [u8; 7]; // stack - 0x353f | stack - 0x699f
  let mut v203: u64; // d1 | q0 | stack - 0x3538 | stack - 0x3640 | stack - 0x6998
  let mut v204: u64; // q1 | stack - 0x3638 | stack - 0x6990
  let mut v205: *mut i64; // stack - 0x6988 | stack - 0x7340 | x8
  let mut v206: u64; // stack - 0x6980 | stack - 0x7338 | x9
  let mut v207: u64; // d0 | stack - 0x6978 | stack - 0x7360
  let mut v208: [u8; 5]; // stack - 0x6970 | stack - 0x7358
  let mut v209: [u8; 3]; // stack - 0x696b | stack - 0x7353
  let mut v210: [u8; 5]; // stack - 0x6968 | stack - 0x7350
  let mut v211: [u8; 3]; // stack - 0x6963
  let mut v212: *mut *mut u8; // stack - 0x6960 | x8
  let mut v213: *mut u64; // stack - 0x3860 | stack - 0x5f60 | stack - 0x77d0 | x11 | x21 | x24
  let mut v214: u8; // stack - 0x5f58
  let mut v215: *mut *mut u8; // stack - 0x3848 | stack - 0x5f50 | x22
  let mut v216: *mut u64; // stack - 0x3860 | stack - 0x5f60 | stack - 0x77d0 | x11 | x21 | x24
  let mut v217: u8; // stack - 0x3858
  let mut v218: *mut *mut u8; // stack - 0x3850 | x8
  let mut v219: *mut *mut u8; // stack - 0x3848 | stack - 0x5f50 | x22
  let mut v220: u64; // stack - 0x3840 | stack - 0x6a18 | x20 | x3
  let mut v221: i64; // stack - 0x3830 | stack - 0x6a80 | stack - 0x7810 | x0 | x8
  let mut v222: i64; // stack - 0x3828 | stack - 0x6a78 | stack - 0x7818 | x10 | x9
  let mut v223: i64; // stack - 0x3818 | stack - 0x6a88 | stack - 0x6a90 | x8
  let mut v224: i64; // stack - 0x3810 | x10
  let mut v225: u32; // stack - 0x37f4
  let mut v226: *mut u8; // stack - 0x37f0 | x19 | x22
  let mut v227: i64; // stack - 0x37e8 | stack - 0x7808 | x8 | x9
  let mut v228: u64; // stack - 0x37e0 | stack - 0x77f8 | x10 | x8
  let mut v229: *mut i64; // stack - 0x37d8 | stack - 0x77e8 | x8 | x9
  let mut v230: i64; // stack - 0x37d0 | stack - 0x77f0 | x8 | x9
  let mut v231: i64; // stack - 0x37c8 | stack - 0x77d8 | x9
  let mut v232: i64; // stack - 0x37c0 | stack - 0x77d0 | x28 | x8
  let mut v233: i64; // stack - 0x37b8 | stack - 0x77e0 | x8 | x9
  let mut v234: i64; // d0 | stack - 0x3290 | stack - 0x37b0
  let mut v235: i64; // q0 | stack - 0x3288 | stack - 0x37a8
  let mut v236: i64; // d1 | stack - 0x3280 | stack - 0x37a0
  let mut v237: i64; // q1 | stack - 0x3278 | stack - 0x3798
  let mut v238: i64; // d0 | stack - 0x3790
  let mut v239: i64; // q0 | stack - 0x3788
  let mut v240: i64; // d1 | stack - 0x3780
  let mut v241: i64; // q1 | stack - 0x3778
  let mut v242: i64; // d0 | stack - 0x3770
  let mut v243: i64; // q0 | stack - 0x3768
  let mut v244: i64; // d1 | stack - 0x3760
  let mut v245: i64; // q1 | stack - 0x3758
  let mut v246: i64; // d0 | stack - 0x3750
  let mut v247: i64; // q0 | stack - 0x3748
  let mut v248: i64; // d1 | stack - 0x3740
  let mut v249: i64; // q1 | stack - 0x3738
  let mut v250: u64; // d0 | stack - 0x3730 | stack - 0x6a88
  let mut v251: u64; // q0 | stack - 0x3728 | stack - 0x6a80
  let mut v252: u64; // d0 | stack - 0x3720 | stack - 0x6a78
  let mut v253: u64; // q0 | stack - 0x3718 | stack - 0x6a70
  let mut v254: u64; // d0 | stack - 0x3710 | stack - 0x6a68
  let mut v255: u64; // q0 | stack - 0x3708 | stack - 0x6a60
  let mut v256: u64; // d0 | stack - 0x3700 | stack - 0x6a58
  let mut v257: u64; // q0 | stack - 0x36f8 | stack - 0x6a50
  let mut v258: u64; // d0 | stack - 0x36f0 | stack - 0x6a48
  let mut v259: u64; // q0 | stack - 0x36e8 | stack - 0x6a40
  let mut v260: u64; // d1 | stack - 0x36e0 | stack - 0x6a38
  let mut v261: u64; // q1 | stack - 0x36d8 | stack - 0x6a30
  let mut v262: u64; // d0 | stack - 0x36d0 | stack - 0x6a28
  let mut v263: u64; // q0 | stack - 0x36c8 | stack - 0x6a20
  let mut v264: u64; // d1 | stack - 0x36c0 | stack - 0x6a18
  let mut v265: u64; // q1 | stack - 0x36b8 | stack - 0x6a10
  let mut v266: u64; // d0 | stack - 0x36b0 | stack - 0x6a08
  let mut v267: u64; // q0 | stack - 0x36a8 | stack - 0x6a00
  let mut v268: u64; // d1 | stack - 0x36a0 | stack - 0x69f8
  let mut v269: u64; // q1 | stack - 0x3698 | stack - 0x69f0
  let mut v270: u64; // d0 | stack - 0x3690 | stack - 0x69e8
  let mut v271: u64; // q0 | stack - 0x3688 | stack - 0x69e0
  let mut v272: u64; // d1 | stack - 0x3680 | stack - 0x69d8
  let mut v273: u64; // q1 | stack - 0x3678 | stack - 0x69d0
  let mut v274: u64; // d0 | stack - 0x3670 | stack - 0x69c8
  let mut v275: u64; // q0 | stack - 0x3668 | stack - 0x69c0
  let mut v276: u64; // d1 | stack - 0x3660 | stack - 0x69b8
  let mut v277: u64; // q1 | stack - 0x3658 | stack - 0x69b0
  let mut v278: u64; // d0 | stack - 0x3650 | stack - 0x69a8
  let mut v279: u64; // q0 | stack - 0x3648 | stack - 0x69a0
  let mut v280: u64; // d1 | stack - 0x3640
  let mut v281: u64; // q1 | stack - 0x3638
  let mut v282: u8; // stack - 0x3630 | stack - 0x6a90 | w25
  let mut v283: u64; // d0 | stack - 0x362f | stack - 0x6a8f
  let mut v284: u64; // q0 | stack - 0x3627 | stack - 0x6a87
  let mut v285: u64; // d1 | stack - 0x361f | stack - 0x6a7f
  let mut v286: u64; // q1 | stack - 0x3617 | stack - 0x6a77
  let mut v287: u64; // d0 | stack - 0x360f | stack - 0x6a6f
  let mut v288: u64; // q0 | stack - 0x3607 | stack - 0x6a67
  let mut v289: u64; // d1 | stack - 0x35ff | stack - 0x6a5f
  let mut v290: u64; // q1 | stack - 0x35f7 | stack - 0x6a57
  let mut v291: u64; // d0 | stack - 0x35ef | stack - 0x6a4f
  let mut v292: u64; // q0 | stack - 0x35e7 | stack - 0x6a47
  let mut v293: u64; // d1 | stack - 0x35df | stack - 0x6a3f
  let mut v294: u64; // q1 | stack - 0x35d7 | stack - 0x6a37
  let mut v295: u64; // d0 | stack - 0x35cf | stack - 0x6a2f
  let mut v296: u64; // q0 | stack - 0x35c7 | stack - 0x6a27
  let mut v297: u64; // d1 | stack - 0x35bf | stack - 0x6a1f
  let mut v298: u64; // q1 | stack - 0x35b7 | stack - 0x6a17
  let mut v299: u64; // d0 | stack - 0x35af | stack - 0x6a0f
  let mut v300: u64; // q0 | stack - 0x35a7 | stack - 0x6a07
  let mut v301: u64; // d1 | stack - 0x359f | stack - 0x69ff
  let mut v302: u64; // q1 | stack - 0x3597 | stack - 0x69f7
  let mut v303: [u8; 7]; // stack - 0x3547
  let mut v304: u8; // stack - 0x3540
  let mut v305: [u8; 7]; // stack - 0x353f
  let mut v306: u64; // q0 | stack - 0x3538
  let mut v307: *mut u8; // stack - 0x3518 | stack - 0x3528 | stack - 0x37f0 | x19 | x22
  let mut v308: i64; // stack - 0x3520 | stack - 0x7800 | x8
  let mut v309: *mut u8; // stack - 0x3518 | x19
  let mut v310: u64; // q0 | stack - 0x3488
  let mut v311: u64; // d1 | stack - 0x3480
  let mut v312: u64; // q1 | stack - 0x3478
  let mut v313: u64; // d2 | stack - 0x3470
  let mut v314: u64; // q2 | stack - 0x3468
  let mut v315: u64; // d3 | stack - 0x3460
  let mut v316: u64; // q3 | stack - 0x3458
  let mut v317: u64; // d0 | stack - 0x3450
  let mut v318: u64; // q0 | stack - 0x3448
  let mut v319: u64; // d1 | stack - 0x3440
  let mut v320: u64; // q1 | stack - 0x3438
  let mut v321: u64; // d2 | stack - 0x3430
  let mut v322: u64; // q2 | stack - 0x3428
  let mut v323: u64; // d3 | stack - 0x3420
  let mut v324: u64; // q3 | stack - 0x3418
  let mut v325: *mut i64; // q0 | stack - 0x33f8 | stack - 0x3408 | stack - 0x37d8 | stack - 0x77e8 | x19 | x8 | x9
  let mut v326: u64; // d1 | stack - 0x3400 | stack - 0x37e0 | stack - 0x77f8 | x10 | x8
  let mut v327: *mut i64; // q1 | stack - 0x33f8 | x19
  let mut v328: u64; // d0 | stack - 0x33f0
  let mut v329: u64; // q0 | stack - 0x33e8
  let mut v330: [u8; 16]; // q1 | stack - 0x33e0
  let mut v331: u64; // d0 | stack - 0x33d0
  let mut v332: u64; // q0 | stack - 0x33c8
  let mut v333: u64; // d1 | stack - 0x33c0
  let mut v334: u64; // q1 | stack - 0x33b8
  let mut v335: u64; // d0 | stack - 0x33b0
  let mut v336: u64; // q0 | stack - 0x33a8
  let mut v337: u64; // d1 | stack - 0x33a0
  let mut v338: u64; // q1 | stack - 0x3398
  let mut v339: i64; // q0 | stack - 0x3388
  let mut v340: i64; // d0 | d1 | stack - 0x3380
  let mut v341: i64; // q0 | q1 | stack - 0x3378
  let mut v342: i64; // d0 | d2 | stack - 0x3370
  let mut v343: i64; // q0 | q2 | stack - 0x3368
  let mut v344: [u8; 16]; // q0 | stack - 0x3360
  let mut v345: i64; // d0 | stack - 0x3350
  let mut v346: i64; // q0 | stack - 0x3348
  let mut v347: [u8; 16]; // q1 | stack - 0x3340
  let mut v348: [u8; 16]; // q2 | stack - 0x3330
  let mut v349: [u8; 16]; // q3 | stack - 0x3320
  let mut v350: i64; // d0 | stack - 0x3290 | stack - 0x3310 | stack - 0x37b0
  let mut v351: i64; // q0 | stack - 0x3288 | stack - 0x3308 | stack - 0x37a8
  let mut v352: i64; // d1 | stack - 0x3280 | stack - 0x3300 | stack - 0x37a0
  let mut v353: i64; // q1 | stack - 0x3278 | stack - 0x32f8 | stack - 0x3798
  let mut v354: i64; // d0 | stack - 0x32f0 | stack - 0x3790
  let mut v355: i64; // q0 | stack - 0x32e8 | stack - 0x3788
  let mut v356: i64; // d1 | stack - 0x32e0 | stack - 0x3780
  let mut v357: i64; // q1 | stack - 0x32d8 | stack - 0x3778
  let mut v358: i64; // d0 | stack - 0x32d0 | stack - 0x3770
  let mut v359: i64; // q0 | stack - 0x32c8 | stack - 0x3768
  let mut v360: i64; // d1 | stack - 0x32c0 | stack - 0x3760
  let mut v361: i64; // q1 | stack - 0x32b8 | stack - 0x3758
  let mut v362: i64; // d0 | stack - 0x32b0 | stack - 0x3750
  let mut v363: i64; // q0 | stack - 0x32a8 | stack - 0x3748
  let mut v364: i64; // d1 | stack - 0x32a0 | stack - 0x3740
  let mut v365: i64; // q1 | stack - 0x3298 | stack - 0x3738
  let mut v366: i64; // d0 | q0 | stack - 0x3270 | stack - 0x3790
  let mut v367: i64; // q0 | stack - 0x3268 | stack - 0x3788
  let mut v368: i64; // d1 | stack - 0x3260 | stack - 0x3780
  let mut v369: i64; // d0 | q1 | stack - 0x3258 | stack - 0x3778
  let mut v370: i64; // d0 | q0 | stack - 0x3250 | stack - 0x3770
  let mut v371: i64; // d0 | q0 | stack - 0x3248 | stack - 0x3768
  let mut v372: i64; // d1 | q0 | stack - 0x3240 | stack - 0x3760
  let mut v373: i64; // d0 | q1 | stack - 0x3238 | stack - 0x3758
  let mut v374: i64; // d0 | q0 | stack - 0x3230 | stack - 0x3750
  let mut v375: i64; // d0 | q0 | stack - 0x3228 | stack - 0x3748
  let mut v376: i64; // d1 | q0 | stack - 0x3220 | stack - 0x3740
  let mut v377: i64; // d0 | q1 | stack - 0x3218 | stack - 0x3738
  let mut v378: i64; // q0 | stack - 0x3210
  let mut v379: i64; // d0 | stack - 0x3208
  let mut v380: i64; // q0 | stack - 0x3200
  let mut v381: i64; // d0 | stack - 0x31f8
  let mut v382: i64; // q0 | stack - 0x31f0
  let mut v383: i64; // d0 | stack - 0x31e8
  let mut v384: i64; // q0 | stack - 0x31e0
  
  v132 = 0;
  v21 = a2;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot9from_data(v14,a1,a4);
  __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v15,v14,a2);
  if CONCAT44(v142,v15) != -1 {
    memcpy(v3,&mut v15,0x3220);
    v53 = (v4._8_4_ as u32) as u64;
    if v4._8_4_ != 0 {
      v42 = v38[(v4._8_4_ as u32) as u64 * 100 + 1] as *mut i64;
      if (*v42 != 1 || ((*(&mut v42[2] as *mut u32) as u64) <= v38[(v4._8_4_ as u32) as u64 * 100])) {
        v42 = core::ptr::null_mut__;
      }
      else {
        v42 = &mut v42[v38[(v4._8_4_ as u32) as u64 * 100] * 0xfe + 4];
      }
      v54 = v3;
      loop {
        if v54[0x30] != 0xff {
          (**((*(&mut v54[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v54[200] as *mut u64),*(&mut v54[0xb8] as *mut u64),*(&mut v54[0xc0] as *mut u64));
        }
        if *(&mut v54[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v54[0x318] as *mut u64) {
          (**((*(&mut v54[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v54[0x338] as *mut u64),*(&mut v54[0x328] as *mut u64),*(&mut v54[0x330] as *mut u64));
        }
        v54 = &mut v54[800];
        v53 -= 1;
        if !(v53 != 0) {
          break;
        }
      }
      if (v42 != core::ptr::null_mut__ && (__RNvXsp_NtCsd3o7nXBhynO_6thread15message_segmentNtB5_14MessageSegmentNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,v42), v16 != -1)) {
        if v16 == 0x1c {
          v63 = v128;
          v64 = v129;
          v66 = v131;
          v65 = v130;
          v36 = v126;
          v67 = v127;
          v86 = v118;
          v87 = v119;
          v88 = v120;
          v89 = v121;
          v90 = v122;
          v91 = v123;
          v92 = v124;
          v93 = v125;
          v19 = v110;
          v79 = v111;
          v80 = v112;
          v81 = v113;
          v82 = v114;
          v83 = v115;
          v84 = v116;
          v85 = v117;
          v71 = v102;
          v72 = v103;
          v73 = v104;
          v74 = v105;
          v75 = v106;
          v76 = v107;
          v77 = v108;
          v78 = v109;
          v18 = v94;
          v68 = v95;
          v69 = v96;
          v70 = v97;
          __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(&mut v15,v14,v21);
          if v15 & 1 != 0 { // branch-flip
            v22 = CONCAT44(v148,v147);
            v17 = CONCAT71(v154,v153);
            __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(&mut v15,v14,a3);
            v12 = v148;
            v11 = v147;
            if v15 & 1 == 0 {
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v3);
              v44 = 0x1090f17b1 as *mut u8;
              v41 = v3 as *mut u32;
              v40 = 0x2d;
              /* kuna: unstructured goto to label_10520f068 */ panic!("kuna: unstructured goto to label_10520f068");
            }
            v8 = v22;
            v53 = CONCAT44(v148,v147);
            if v22 < v53 {
              v40 = 0x1090f1818;
              v39 = 0x2c;
// label_10520eaf0:
              v43 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread(v40,v39);
              /* kuna: unstructured goto to label_10520eaf4 */ panic!("kuna: unstructured goto to label_10520eaf4");
            }
            __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v15,v14,a3);
            if CONCAT44(v142,v15) == -1 {
// label_10520eae4:
              v40 = 0x1090f17de;
              v39 = 0x3a;
              /* kuna: unstructured goto to label_10520eaf0 */ panic!("kuna: unstructured goto to label_10520eaf0");
            }
            memcpy(v3,&mut v15,0x3220);
            v49 = (v4._8_4_ as u32) as u64;
            if v4._8_4_ == 0 {
              /* kuna: unstructured goto to label_10520eae4 */ panic!("kuna: unstructured goto to label_10520eae4");
            }
            v42 = v38[(v4._8_4_ as u32) as u64 * 100 + 1] as *mut i64;
            if (*v42 != 1 || ((*(&mut v42[2] as *mut u32) as u64) <= v38[(v4._8_4_ as u32) as u64 * 100])) {
              v47 = core::ptr::null_mut__;
            }
            else {
              v47 = &mut v42[v38[(v4._8_4_ as u32) as u64 * 100] * 0xfe + 4] as *mut u64;
            }
            v54 = v3;
            loop {
              if v54[0x30] != 0xff {
                (**((*(&mut v54[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v54[200] as *mut u64),*(&mut v54[0xb8] as *mut u64),*(&mut v54[0xc0] as *mut u64));
              }
              if *(&mut v54[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v54[0x318] as *mut u64) {
                (**((*(&mut v54[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v54[0x338] as *mut u64),*(&mut v54[0x328] as *mut u64),*(&mut v54[0x330] as *mut u64));
              }
              v10 = v17;
              v9 = v22;
              v44 = v21;
              v54 = &mut v54[800];
              v49 -= 1;
              if !(v49 != 0) {
                break;
              }
            }
            if v47 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10520eae4 */ panic!("kuna: unstructured goto to label_10520eae4");
            }
            v43 = 0xf;
            if 0xf <= *v47 {
              v43 = *v47 - 0xf;
            }
            if v43 != 0xd { // branch-flip
              if (v43 != 0 || (v1 = *(&mut v47[0x35] as *mut u8), v1 == 0xff)) {
                /* kuna: unstructured goto to label_10520eae4 */ panic!("kuna: unstructured goto to label_10520eae4");
              }
              v43 = 0x1a8;
            }
            else {
              v1 = *(&mut v47[1] as *mut u8);
              v43 = 8;
            }
            if (v1 != 0x1 && ((v1 != 0x2 || (*((v47 as i64 + v43 + 1) as *mut u8) & 1 == 0)))) {
              /* kuna: unstructured goto to label_10520eae4 */ panic!("kuna: unstructured goto to label_10520eae4");
            }
            v20 = v14;
            v135 = v22;
            v136 = v17;
            v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v14,v21);
            v49 = SUB168(v5._0_16_,8);
            if ((SUB168(v5._0_16_,0) != 1 || (v49 < v9)) || (v10 < v49)) {
// label_10520efb4:
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v15);
              v44 = _an_anchor_inside_a_moved_draft_no_longer_resolves_within_it_;
              v41 = &mut v15;
              v40 = 0x3b;
              /* kuna: unstructured goto to label_10520f068 */ panic!("kuna: unstructured goto to label_10520f068");
            }
            v137 = *v44;
            if (v137 != b'\0' && (v137 != 0x1)) {
              v137 = v44[1];
            }
            v26 = v49 - v9;
            v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v20,&mut v18);
            v49 = SUB168(v5._0_16_,8);
            if SUB168(v5._0_16_,0) != 1 {
              /* kuna: unstructured goto to label_10520efb4 */ panic!("kuna: unstructured goto to label_10520efb4");
            }
            v10 = v136;
            v9 = v135;
            if (v49 < v135 || (v136 < v49)) {
              /* kuna: unstructured goto to label_10520efb4 */ panic!("kuna: unstructured goto to label_10520efb4");
            }
            v138 = 0;
            if v18 as u8 != b'\0' {
              if v18 as u8 != 0x2 { // branch-flip
                v138 = 1;
              }
              else {
                v138 = v18._1_1_;
              }
            }
            v27 = v49 - v135;
            v5._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v20,&mut v19);
            v49 = SUB168(v5._0_16_,8);
            if ((SUB168(v5._0_16_,0) != 1 || (v49 < v9)) || (v10 < v49)) {
              /* kuna: unstructured goto to label_10520efb4 */ panic!("kuna: unstructured goto to label_10520efb4");
            }
            if v19 as u8 != b'\0' { // branch-flip
              if v19 as u8 != 0x2 { // branch-flip
                v139 = 1;
              }
              else {
                v139 = v19._1_1_;
              }
            }
            else {
              v139 = 0;
            }
            v28 = v49 - v9;
            v43 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderNtNtB8_9allocator12ArcAllocatorE3getB1b_EB26_(*((__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderINtB5_9HashStoreBU_B1u_EE7adapterB1w_(a1 + 0x618,a4) + 0x20) as *mut u64),v21);
            if v43 != 0 {
              __RNvMs0_NtCsd3o7nXBhynO_6thread13sender_draftsNtB5_10Relocation13capture_range(&mut v15,&mut v20,v43);
              v62 = CONCAT44(v142,v15);
              v16 = CONCAT71(v144,v143);
              v3[8] = v145;
              v3._0_8_ = v16;
              v3._9_7_ = v146;
              v225._0_3_ = ((v148 as u32) >> 8) as [u8; 3];
              v29._0_3_ = (v147 >> 8) as [u8; 3];
              v29._3_1_ = v148 as u8;
              if v147 & 0xff != 2 {
                v7 = v147 as u8;
                v94 = v3._8_8_;
                v34._0_7_ = CONCAT43(v148,v29 as [u8; 3]);
                /* kuna: unstructured goto to label_10520e3dc */ panic!("kuna: unstructured goto to label_10520e3dc");
              }
              a0[1] = v62;
              /* kuna: unstructured goto to label_10520eafc */ panic!("kuna: unstructured goto to label_10520eafc");
            }
            v7 = 2;
// label_10520e3dc:
            v2._8_8_ = v94;
            v2._0_8_ = v16;
            v141 = ((v34 as u64) >> 0x20) as [u8; 3];
            v140 = v34 as u32;
            __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot47source_segments_with_offsets_starting_at_offset(&mut v15,v14,v8);
            v217 = 0;
            v218 = &mut v21;
            v216 = &mut v17;
            v219 = &mut v20;
            v220 = a4;
            __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtB2_6filter6FilterINtNtB2_10take_while9TakeWhileINtNtNtB4_7sources7from_fn6FromFnNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB2B_14ThreadSnapshot47source_segments_with_offsets_starting_at_offset0ENCNvMs2_NtB2D_13sender_draftsNtB2D_10ThreadData17move_draft_befores_0ENCB4t_s0_0ENCB4t_s1_0ENtB4z_15CapturedSegmentINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B6l_IB6j_INtNtCshxvaOLs88l5_5alloc3vec3VecB5V_EB75_EINtNtNtB4_6traits7collect12FromIteratorIB6j_B5V_B75_EE9from_iterBQ_E0B7R_EB2D_(v3,&mut v15);
            v6._0_16_ = v4._0_16_;
            v5._0_16_ = v3._0_16_;
            v40 = v3._0_8_;
            v43 = v3._8_8_;
            if v3._0_8_ == -1 {
              a0[1] = v3._8_8_;
              /* kuna: unstructured goto to label_10520eafc */ panic!("kuna: unstructured goto to label_10520eafc");
            }
            v55 = v4._0_8_;
            __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtCs4f27QHmVCtk_11comment_set20IndexedCommentMemberNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(&mut v15,__RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillE5typedCsd3o7nXBhynO_6thread(a1 + 0x4f8,a4));
            v3._4_4_ = v142;
            v3._0_4_ = v15;
            v3[8] = v143;
            v3._9_7_ = v144;
            v4._1_7_ = v146;
            v4[0] = v145;
            v4._8_4_ = v147;
            v4._12_4_ = v148;
            __RNvMsJ_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_18OrderedMapSnapshotNtNtB9_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillE19entries_from_offsetCsd3o7nXBhynO_6thread(&mut v15,v3,v8,v14);
            v214 = 0;
            v213 = &mut v17;
            v215 = &mut v20;
            __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtB2_10take_while9TakeWhileINtNtNtB4_7sources7from_fn6FromFnNCNvMsJ_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB2f_18OrderedMapSnapshotNtNtB2j_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillE19entries_from_offset0ENCNvMs2_NtCsd3o7nXBhynO_6thread13sender_draftsNtB4Z_10ThreadData17move_draft_befores2_0ENCB4R_s3_0ETB3h_NtB4X_16RelativePositionB3S_EINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B71_IB6Z_INtNtCshxvaOLs88l5_5alloc3vec3VecB6q_EB7L_EINtNtNtB4_6traits7collect12FromIteratorIB6Z_B6q_B7L_EE9from_iterBQ_E0B8x_EB4Z_(&mut v16,&mut v15);
            v46 = v94;
            if v16 != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtCs3D23YHuNlAj_7deltadb6client3map18OrderedMapSnapshotNtNtBI_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillEECsd3o7nXBhynO_6thread(v3);
              __RNvMsf_CsiugNVz9J4Up_9redactionNtB5_14RedactionIndex4iter(&mut v15,__RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtCsiugNVz9J4Up_9redaction21RedactionOccurrenceIdNtBW_9RedactionNtBW_14RedactionIndexE7adapterCsd3o7nXBhynO_6thread(a1 + 0x4b8,a4) + 0x20);
              v209 = ((v14 as u64) >> 0x28) as [u8; 3];
              v208 = SUB85(v14,0);
              v211 = ((&mut v22 as u64) >> 0x28) as [u8; 3];
              v210 = SUB85(&mut v22,0);
              v212 = &mut v20;
              __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtB2_6filter6FilterIBR_INtNtNtB4_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB2b_5BTreeNtCsiugNVz9J4Up_9redaction16IndexedRedactionNtNtB2d_9allocator11RcAllocatorE4iter0ENCNvMsf_B35_NtB35_14RedactionIndex4iter0ENCNvMs2_NtCsd3o7nXBhynO_6thread13sender_draftsNtB5d_10ThreadData17move_draft_befores4_0ENCB55_s5_0ETNtB35_21RedactionOccurrenceIdINtNtNtB6_3ops5range5RangeNtB5b_16RelativePositionENtB35_9RedactionEINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B8h_IB8f_INtNtCshxvaOLs88l5_5alloc3vec3VecB6E_EB91_EINtNtNtB4_6traits7collect12FromIteratorIB8f_B6E_B91_EE9from_iterBQ_E0B9N_EB5d_(v3,&mut v15);
              v13 = v3._0_16_;
              v39 = v3._0_8_;
              if v3._0_8_ != -1 { // branch-flip
                __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&mut v23,v14,v22,v17);
                memcpy(&mut v15,v14,0x450);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(&mut v15);
                v142 = v12;
                v15 = v11;
                v144 = (v53 >> 8) as [u8; 7];
                v143 = v11 as u8;
                v146 = ((v221 as u64) >> 8) as [u8; 7];
                v145 = v221 as u8;
                v148 = ((v222 as u64) >> 0x20) as u32;
                v147 = v222 as u32;
                __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v3,a4);
                __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej1_ECsd3o7nXBhynO_6thread(&mut v24,a1,v3,&mut v15,a4);
                v168 = ((v25 as u64) >> 8) as [u8; 7];
                v167 = SUB81(v25,0);
                v170 = ((&mut v26 as u64) >> 8) as [u8; 7];
                v169 = SUB81(&mut v26,0);
                v172 = ((a4 as u64) >> 8) as [u8; 7];
                v171 = a4 as u8;
                v174 = ((&mut v27 as u64) >> 8) as [u8; 7];
                v173 = SUB81(&mut v27,0);
                v176 = ((&mut v28 as u64) >> 8) as [u8; 7];
                v175 = SUB81(&mut v28,0);
                v164 = SUB167(v2._0_16_,9);
                v163 = SUB161(v2._0_16_,8);
                v162 = SUB167(v2._0_16_,1);
                v161 = SUB161(v2._0_16_,0);
                v165._1_3_ = v140 as [u8; 3];
                v165 = CONCAT31(v165._1_3_,v7);
                v166 = CONCAT31(v141,v140._3_1_);
                v142 = SUB164(v5._0_16_,4);
                v15 = SUB164(v5._0_16_,0);
                v144 = SUB167(v5._0_16_,9);
                v143 = SUB161(v5._0_16_,8);
                v146 = SUB167(v6._0_16_,1);
                v145 = SUB161(v6._0_16_,0);
                v148 = ((v16 as u64) >> 0x20) as u32;
                v147 = v16 as u32;
                v150 = (v46 >> 8) as [u8; 7];
                v149 = v46 as u8;
                v152 = ((v95 as u64) >> 8) as [u8; 7];
                v151 = v95 as u8;
                v154 = SUB167(v13,1);
                v153 = SUB161(v13,0);
                v156 = SUB167(v13,9);
                v155 = SUB161(v13,8);
                v160 = ((v62 as u64) >> 8) as [u8; 7];
                v159 = v62 as u8;
                v158 = SUB167(v4._0_16_,1);
                v157 = SUB161(v4._0_16_,0);
                v25[0] = a1;
                __RNCNvMs2_NtCsd3o7nXBhynO_6thread13sender_draftsNtB9_10ThreadData17move_draft_befores6_0B9_(&mut v29,&mut v15);
                v43 = CONCAT44(v225,v29);
                if v43 != -1 {
                  v358 = v242;
                  v359 = v243;
                  v360 = v244;
                  v361 = v245;
                  v362 = v246;
                  v363 = v247;
                  v364 = v248;
                  v365 = v249;
                  v350 = v234;
                  v351 = v235;
                  v352 = v236;
                  v353 = v237;
                  v354 = v238;
                  v355 = v239;
                  v356 = v240;
                  v357 = v241;
                  v192 = ((v274 as u64) >> 8) as [u8; 7];
                  v191 = v274 as u8;
                  v194 = ((v275 as u64) >> 8) as [u8; 7];
                  v193 = v275 as u8;
                  v196 = ((v276 as u64) >> 8) as [u8; 7];
                  v195 = v276 as u8;
                  v198 = ((v277 as u64) >> 8) as [u8; 7];
                  v197 = v277 as u8;
                  v200 = ((v278 as u64) >> 8) as [u8; 7];
                  v199 = v278 as u8;
                  v202 = ((v279 as u64) >> 8) as [u8; 7];
                  v201 = v279 as u8;
                  v203 = v280;
                  v204 = v281;
                  v176 = ((v266 as u64) >> 8) as [u8; 7];
                  v175 = v266 as u8;
                  v178 = ((v267 as u64) >> 8) as [u8; 7];
                  v177 = v267 as u8;
                  v180 = ((v268 as u64) >> 8) as [u8; 7];
                  v179 = v268 as u8;
                  v182 = ((v269 as u64) >> 8) as [u8; 7];
                  v181 = v269 as u8;
                  v184 = ((v270 as u64) >> 8) as [u8; 7];
                  v183 = v270 as u8;
                  v186 = ((v271 as u64) >> 8) as [u8; 7];
                  v185 = v271 as u8;
                  v188 = ((v272 as u64) >> 8) as [u8; 7];
                  v187 = v272 as u8;
                  v190 = ((v273 as u64) >> 8) as [u8; 7];
                  v189 = v273 as u8;
                  v160 = ((v258 as u64) >> 8) as [u8; 7];
                  v159 = v258 as u8;
                  v162 = ((v259 as u64) >> 8) as [u8; 7];
                  v161 = v259 as u8;
                  v164 = ((v260 as u64) >> 8) as [u8; 7];
                  v163 = v260 as u8;
                  v166 = ((v261 as u64) >> 0x20) as u32;
                  v165 = v261 as u32;
                  v168 = ((v262 as u64) >> 8) as [u8; 7];
                  v167 = v262 as u8;
                  v170 = ((v263 as u64) >> 8) as [u8; 7];
                  v169 = v263 as u8;
                  v172 = ((v264 as u64) >> 8) as [u8; 7];
                  v171 = v264 as u8;
                  v174 = ((v265 as u64) >> 8) as [u8; 7];
                  v173 = v265 as u8;
                  v144 = ((v250 as u64) >> 8) as [u8; 7];
                  v143 = v250 as u8;
                  v146 = ((v251 as u64) >> 8) as [u8; 7];
                  v145 = v251 as u8;
                  v148 = ((v252 as u64) >> 0x20) as u32;
                  v147 = v252 as u32;
                  v150 = ((v253 as u64) >> 8) as [u8; 7];
                  v149 = v253 as u8;
                  v152 = ((v254 as u64) >> 8) as [u8; 7];
                  v151 = v254 as u8;
                  v154 = ((v255 as u64) >> 8) as [u8; 7];
                  v153 = v255 as u8;
                  v156 = ((v256 as u64) >> 8) as [u8; 7];
                  v155 = v256 as u8;
                  v158 = ((v257 as u64) >> 8) as [u8; 7];
                  v157 = v257 as u8;
                  v370 = v242;
                  v371 = v243;
                  v372 = v244;
                  v373 = v245;
                  v374 = v246;
                  v375 = v247;
                  v376 = v248;
                  v377 = v249;
                  v3._8_8_ = v235;
                  v3._0_8_ = v234;
                  v4._8_8_ = v237;
                  v4._0_8_ = v236;
                  v367 = v239;
                  v366 = v238;
                  v369 = v241;
                  v368 = v240;
                  __RNvMse_NtCsd3o7nXBhynO_6thread9subagentsNtB7_10ThreadData21move_composer_segment(a1,v21,v3,a4);
                  v207 = v63;
                  v208 = v64;
                  v210 = v66;
                  v209 = v65;
                  v206 = v67;
                  v205 = v36;
                  v142 = 0;
                  v15 = 0x1c;
                  v101 = v242;
                  v102 = v243;
                  v103 = v244;
                  v104 = v245;
                  v105 = v246;
                  v106 = v247;
                  v107 = v248;
                  v108 = v249;
                  v16 = v234;
                  v94 = v235;
                  v95 = v236;
                  v96 = v237;
                  v98 = v239;
                  v97 = v238;
                  v100 = v241;
                  v99 = v240;
                  __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertB1C_(v3,a1 + 0x50,&mut v16,&mut v15,a4);
                  if v3._0_8_ != -1 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v3);
                  }
                  if v282 != 0xff {
                    v191 = SUB81(v38._33_8_,7);
                    v190 = v38._33_8_ as [u8; 7];
                    v193 = SUB81(v38._41_8_,7);
                    v192 = v38._41_8_ as [u8; 7];
                    v195 = SUB81(v38._49_8_,7);
                    v194 = v38._49_8_ as [u8; 7];
                    v197 = SUB81(v38._57_8_,7);
                    v196 = v38._57_8_ as [u8; 7];
                    v199 = ((v38._65_8_ as u64) >> 0x38) as u8;
                    v198 = v38._65_8_ as [u8; 7];
                    v200 = v303;
                    v202 = v305;
                    v201 = v304;
                    v203 = v306;
                    v175 = ((v299 as u64) >> 0x38) as u8;
                    v174 = v299 as [u8; 7];
                    v177 = ((v300 as u64) >> 0x38) as u8;
                    v176 = v300 as [u8; 7];
                    v179 = ((v301 as u64) >> 0x38) as u8;
                    v178 = v301 as [u8; 7];
                    v181 = (v302 >> 0x38) as u8;
                    v180 = v302 as [u8; 7];
                    v183 = SUB81(v38._1_8_,7);
                    v182 = v38._1_8_ as [u8; 7];
                    v185 = SUB81(v38._9_8_,7);
                    v184 = v38._9_8_ as [u8; 7];
                    v187 = SUB81(v38._17_8_,7);
                    v186 = v38._17_8_ as [u8; 7];
                    v189 = SUB81(v38._25_8_,7);
                    v188 = v38._25_8_ as [u8; 7];
                    v159 = ((v291 as u64) >> 0x38) as u8;
                    v158 = v291 as [u8; 7];
                    v161 = ((v292 as u64) >> 0x38) as u8;
                    v160 = v292 as [u8; 7];
                    v163 = ((v293 as u64) >> 0x38) as u8;
                    v162 = v293 as [u8; 7];
                    v165._0_1_ = ((v294 as u64) >> 0x38) as u8;
                    v164 = v294 as [u8; 7];
                    v167 = ((v295 as u64) >> 0x38) as u8;
                    v166 = ((v295 as u64) >> 0x18) as u32;
                    v165._1_3_ = v295 as [u8; 3];
                    v169 = ((v296 as u64) >> 0x38) as u8;
                    v168 = v296 as [u8; 7];
                    v171 = ((v297 as u64) >> 0x38) as u8;
                    v170 = v297 as [u8; 7];
                    v173 = ((v298 as u64) >> 0x38) as u8;
                    v172 = v298 as [u8; 7];
                    v143 = ((v283 as u64) >> 0x38) as u8;
                    v142 = ((v283 as u64) >> 0x18) as u32;
                    v15._1_3_ = v283 as [u8; 3];
                    v145 = ((v284 as u64) >> 0x38) as u8;
                    v144 = v284 as [u8; 7];
                    v147._0_1_ = ((v285 as u64) >> 0x38) as u8;
                    v146 = v285 as [u8; 7];
                    v149 = ((v286 as u64) >> 0x38) as u8;
                    v148 = ((v286 as u64) >> 0x18) as u32;
                    v147._1_3_ = v286 as [u8; 3];
                    v151 = ((v287 as u64) >> 0x38) as u8;
                    v150 = v287 as [u8; 7];
                    v153 = ((v288 as u64) >> 0x38) as u8;
                    v152 = v288 as [u8; 7];
                    v155 = ((v289 as u64) >> 0x38) as u8;
                    v154 = v289 as [u8; 7];
                    v157 = ((v290 as u64) >> 0x38) as u8;
                    v156 = v290 as [u8; 7];
                    v15 = CONCAT31(v15._1_3_,v282);
                    v101 = v242;
                    v102 = v243;
                    v103 = v244;
                    v104 = v245;
                    v105 = v246;
                    v106 = v247;
                    v107 = v248;
                    v108 = v249;
                    v16 = v234;
                    v94 = v235;
                    v95 = v236;
                    v96 = v237;
                    v98 = v239;
                    v97 = v238;
                    v100 = v241;
                    v99 = v240;
                    __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_3MapNtNtB9_13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderE6insertB1s_(v3,a1 + 0x618,&mut v16,&mut v15,a4);
                  }
                  v37 = v226;
                  v307 = v226;
                  v44 = &mut v226[v227 * 0x6d8];
                  v308 = v43;
                  v309 = v44;
                  if v227 != 0 {
                    v50 = (v30 as u64 | 1) as *mut u64;
                    v48 = v226;
                    loop {
                      v1 = *v48;
                      if v1 == 0xff {
                        v44 = &mut v48[0x6d8];
                        break;
                      }
                      v40 = *(&mut v48[1] as *mut u64);
                      v39 = *(&mut v48[9] as *mut u64);
                      v57 = *(&mut v48[0x11] as *mut u64);
                      v58 = *(&mut v48[0x19] as *mut u64);
                      v59 = *(&mut v48[0x29] as *mut u64);
                      v60 = *(&mut v48[0x31] as *mut u64);
                      v61 = *(&mut v48[0x39] as *mut u64);
                      v50[4] = *(&mut v48[0x21] as *mut u64);
                      v50[5] = v59;
                      v50[6] = v60;
                      v50[7] = v61;
                      *v50 = v40;
                      v50[1] = v39;
                      v50[2] = v57;
                      v50[3] = v58;
                      v40 = *(&mut v48[0x41] as *mut u64);
                      v39 = *(&mut v48[0x49] as *mut u64);
                      v57 = *(&mut v48[0x51] as *mut u64);
                      v58 = *(&mut v48[0x59] as *mut u64);
                      v59 = *(&mut v48[0x61] as *mut u64);
                      v60 = *(&mut v48[0x69] as *mut u64);
                      v61 = *(&mut v48[0x78] as *mut u64);
                      *((v50 as i64 + 0x6f) as *mut u64) = *(&mut v48[0x70] as *mut u64);
                      *((v50 as i64 + 0x77) as *mut u64) = v61;
                      v50[10] = v57;
                      v50[0xb] = v58;
                      v50[0xc] = v59;
                      v50[0xd] = v60;
                      v50[8] = v40;
                      v50[9] = v39;
                      v35 = *(&mut v48[0x80] as *mut u64);
                      v310 = *(&mut v48[0x88] as *mut u64);
                      v311 = *(&mut v48[0x90] as *mut u64);
                      v312 = *(&mut v48[0x98] as *mut u64);
                      v313 = *(&mut v48[0xa0] as *mut u64);
                      v314 = *(&mut v48[0xa8] as *mut u64);
                      v315 = *(&mut v48[0xb0] as *mut u64);
                      v316 = *(&mut v48[0xb8] as *mut u64);
                      v317 = *(&mut v48[0xc0] as *mut u64);
                      v318 = *(&mut v48[200] as *mut u64);
                      v319 = *(&mut v48[0xd0] as *mut u64);
                      v320 = *(&mut v48[0xd8] as *mut u64);
                      v321 = *(&mut v48[0xe0] as *mut u64);
                      v322 = *(&mut v48[0xe8] as *mut u64);
                      v323 = *(&mut v48[0xf0] as *mut u64);
                      v324 = *(&mut v48[0xf8] as *mut u64);
                      v30[0] = v1;
                      memcpy(&mut v16,&mut v48[0x100],0x4d8);
                      v331 = *(&mut v48[0x618] as *mut u64);
                      v332 = *(&mut v48[0x620] as *mut u64);
                      v333 = *(&mut v48[0x628] as *mut u64);
                      v334 = *(&mut v48[0x630] as *mut u64);
                      v335 = *(&mut v48[0x638] as *mut u64);
                      v336 = *(&mut v48[0x640] as *mut u64);
                      v337 = *(&mut v48[0x648] as *mut u64);
                      v338 = *(&mut v48[0x650] as *mut u64);
                      v32 = *(&mut v48[0x5d8] as *mut *mut i64);
                      v325 = *(&mut v48[0x5e0] as *mut *mut i64);
                      v326 = *(&mut v48[0x5e8] as *mut u64);
                      v327 = *(&mut v48[0x5f0] as *mut *mut i64);
                      v328 = *(&mut v48[0x5f8] as *mut u64);
                      v329 = *(&mut v48[0x600] as *mut u64);
                      v330._0_16_ = *(&mut v48[0x608] as *mut [u8; 16]);
                      v345 = *(&mut v48[0x698] as *mut i64);
                      v346 = *(&mut v48[0x6a0] as *mut i64);
                      v347._0_16_ = *(&mut v48[0x6a8] as *mut [u8; 16]);
                      v348._0_16_ = *(&mut v48[0x6b8] as *mut [u8; 16]);
                      v349._0_16_ = *(&mut v48[0x6c8] as *mut [u8; 16]);
                      v34 = *(&mut v48[0x658] as *mut i64);
                      v339 = *(&mut v48[0x660] as *mut i64);
                      v340 = *(&mut v48[0x668] as *mut i64);
                      v341 = *(&mut v48[0x670] as *mut i64);
                      v342 = *(&mut v48[0x678] as *mut i64);
                      v343 = *(&mut v48[0x680] as *mut i64);
                      v344._0_16_ = *(&mut v48[0x688] as *mut [u8; 16]);
                      if v133 != 0xff {
                        __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_13buffer_anchor12BufferAnchorEE3setCsd3o7nXBhynO_6thread(v31,&mut v32,a4);
                      }
                      if v134 != 0xff {
                        __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_13buffer_anchor12BufferAnchorEE3setCsd3o7nXBhynO_6thread(v33,&mut v34,a4);
                      }
                      __RNvMsA_Csd3o7nXBhynO_6threadNtB5_10ThreadData12move_segment(a1,v30,&mut v35,a4);
                      memcpy((&mut v15 as u64 | 8) as *mut (),&mut v16,0x4d8);
                      v142 = 0;
                      v15 = 0x13;
                      __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertB1C_(v3,a1 + 0x50,&mut v35,&mut v15,a4);
                      if v3._0_8_ != -1 {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v3);
                      }
                      v48 = &mut v48[0x6d8];
                      if !(v48 != v44) {
                        break;
                      }
                    }
                    v307 = v44;
                  }
                  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorBX_NtNtCsd3o7nXBhynO_6thread15message_segment16InteractiveShellINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EB2R_EENtNtNtB2W_3ops4drop4Drop4dropB1X_(&mut v37);
                  v43 = v230 * 0x1b8;
                  v32 = v229;
                  v325 = v229;
                  v42 = &mut v229[v230 * 0x37];
                  v326 = v228;
                  v327 = v42;
                  if v230 != 0 {
                    v52 = &mut v229[0x20];
                    loop {
                      if *v52 == 2 {
                        v42 = &mut v52[0x17];
                        break;
                      }
                      v34 = v52[-0x20];
                      v339 = v52[-0x1f];
                      v340 = v52[-0x1e];
                      v341 = v52[-0x1d];
                      v342 = v52[-0x1c];
                      v343 = v52[-0x1b];
                      v344._0_16_ = *(&mut v52[-0x1a] as *mut [u8; 16]);
                      v345 = v52[-0x18];
                      v346 = v52[-0x17];
                      v347._0_16_ = *(&mut v52[-0x16] as *mut [u8; 16]);
                      v348._0_16_ = *(&mut v52[-0x14] as *mut [u8; 16]);
                      v349._0_16_ = *(&mut v52[-0x12] as *mut [u8; 16]);
                      v101 = v52[-8];
                      v102 = v52[-7];
                      v103 = v52[-6];
                      v104 = v52[-5];
                      v105 = v52[-4];
                      v106 = v52[-3];
                      v107 = v52[-2];
                      v108 = v52[-1];
                      v16 = v52[-0x10];
                      v94 = v52[-0xf];
                      v95 = v52[-0xe];
                      v96 = v52[-0xd];
                      v97 = v52[-0xc];
                      v98 = v52[-0xb];
                      v99 = v52[-10];
                      v100 = v52[-9];
                      v377 = v52[0xf];
                      v378 = v52[0x10];
                      v379 = v52[0x11];
                      v380 = v52[0x12];
                      v381 = v52[0x13];
                      v382 = v52[0x14];
                      v383 = v52[0x15];
                      v384 = v52[0x16];
                      v369 = v52[7];
                      v370 = v52[8];
                      v371 = v52[9];
                      v372 = v52[10];
                      v373 = v52[0xb];
                      v374 = v52[0xc];
                      v375 = v52[0xd];
                      v376 = v52[0xe];
                      v3._8_8_ = v52[1];
                      v3._0_8_ = *v52;
                      v4._0_16_ = *(&mut v52[2] as *mut [u8; 16]);
                      v366 = v52[4];
                      v368 = SUB168(*(&mut v52[5] as *mut [u8; 16]),8);
                      v367 = SUB168(*(&mut v52[5] as *mut [u8; 16]),0);
                      __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillE6removeCsd3o7nXBhynO_6thread(&mut v15,a1 + 0x4f8,&mut v34,a4);
                      if CONCAT44(v142,v15) != 2 {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillECsd3o7nXBhynO_6thread(&mut v15);
                      }
                      __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillE6insertCsd3o7nXBhynO_6thread(&mut v15,a1 + 0x4f8,&mut v16,v3,a4);
                      if CONCAT44(v142,v15) != 2 {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillECsd3o7nXBhynO_6thread(&mut v15);
                      }
                      v52 = &mut v52[0x37];
                      v43 -= 0x1b8;
                      if !(v43 != 0) {
                        break;
                      }
                    }
                    v325 = v42;
                  }
                  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorBX_NtCswNYa5su7Pa_12agent_skills5SkillEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsd3o7nXBhynO_6thread(&mut v32);
                  if v233 != 0 {
                    v43 = v233 * 0x128;
                    v56 = (v232 + 0x11) as *mut ();
                    loop {
                      if *((v56 as i64 + -1) as *mut u8) == 0xff {
                        break;
                      }
                      v16 = *((v56 as i64 + -0x11) as *mut i64);
                      v94 = *((v56 as i64 + -9) as *mut i64);
                      v15 = CONCAT31(v15._1_3_,*((v56 as i64 + -1) as *mut u8));
                      memcpy((&mut v15 as u64 | 1) as *mut (),v56,0x117);
                      __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtCsiugNVz9J4Up_9redaction21RedactionOccurrenceIdNtB12_9RedactionNtB12_14RedactionIndexE6removeCsd3o7nXBhynO_6thread(a1 + 0x4b8,&mut v16,a4);
                      v3._8_8_ = v94;
                      v3._0_8_ = v16;
                      __RNvMsh_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_12ProjectedMapNtCsiugNVz9J4Up_9redaction21RedactionOccurrenceIdNtB12_9RedactionNtB12_14RedactionIndexE6insertCsd3o7nXBhynO_6thread(a1 + 0x4b8,v3,&mut v15,a4);
                      v56 = (v56 as i64 + 0x128) as *mut ();
                      v43 -= 0x128;
                      if !(v43 != 0) {
                        break;
                      }
                    }
                  }
                  if v231 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v232,v231 * 0x128,8);
                  }
                  v142 = (v222 + v8 >> 0x20) as u32;
                  v15 = (v222 + v8) as u32;
                  v144 = (v17 + v222 >> 8) as [u8; 7];
                  v143 = (v17 + v222) as u8;
                  v146 = 0;
                  v145 = 1;
                  v148 = 0;
                  v147 = 0;
                  __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&mut v16,a4);
                  __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej1_ECsd3o7nXBhynO_6thread(v3,a1,&mut v16,&mut v15,a4);
                  if v3._0_8_ != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._8_8_,v3._0_8_ << 4,8);
                  }
                  a0[8] = v358;
                  a0[9] = v359;
                  a0[10] = v360;
                  a0[0xb] = v361;
                  a0[0xc] = v362;
                  a0[0xd] = v363;
                  a0[0xe] = v364;
                  a0[0xf] = v365;
                  *a0 = v350;
                  a0[1] = v351;
                  a0[2] = v352;
                  a0[3] = v353;
                  v5._8_8_ = v355;
                  v5._0_8_ = v354;
                  v6._8_8_ = v357;
                  v6._0_8_ = v356;
                  *(&mut a0[4] as *mut [u8; 16]) = v5._0_16_;
                  *(&mut a0[6] as *mut [u8; 16]) = v6._0_16_;
                  if v24 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v223,v24 << 4,8);
                  }
                  if v23 == 0 {
                    return;
                  }
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v221,v23,1);
                  return;
                }
                v43 = v223 + v224 * 0x10;
                v142 = ((v223 as u64) >> 0x20) as u32;
                v15 = v223 as u32;
                v144 = ((v223 as u64) >> 8) as [u8; 7];
                v143 = v223 as u8;
                v146 = ((v24 as u64) >> 8) as [u8; 7];
                v145 = v24 as u8;
                v148 = ((v43 as u64) >> 0x20) as u32;
                v147 = v43 as u32;
                __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&mut v16,a4);
                __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterINtNtNtB1d_3ops5range5RangejEENCNvMs2_NtCsd3o7nXBhynO_6thread13sender_draftsNtB3k_10ThreadData17move_draft_befores7_0EEB3k_(v3,a1,&mut v16,&mut v15,a4);
                if v3._0_8_ != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._8_8_,v3._0_8_ << 4,8);
                }
                a0[1] = v226 as i64;
                *(a0 as *mut u8) = 0xff;
                if v23 != 0 {
                  v40 = 1;
                  v43 = v221;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v23,v40); // crossjump-dupe
                }
              }
              else {
                a0[1] = v3._8_8_;
                *(a0 as *mut u8) = 0xff;
                if v95 != 0 {
                  v45 = v46 + 0x90;
                  v51 = v95;
                  loop {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillECsd3o7nXBhynO_6thread(v45);
                    v45 += 0x148;
                    v51 -= 1;
                    if !(v51 != 0) {
                      break;
                    }
                  }
                }
                if v16 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v16 * 0x148,8);
                }
                if v55 != 0 {
                  v46 = v43;
                  loop {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v46);
                    v46 += 0x860;
                    v55 -= 1;
                    if !(v55 != 0) {
                      break;
                    }
                  }
                }
                if v40 != 0 {
                  v23 = v40 * 0x860;
                  v40 = 0x10;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v23,v40);
                }
              }
              if v36 != core::ptr::null_mut__ {
                v43 = *v36;
                *v36 = v43 + -1;
                LORelease();
                if v43 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v36);
                }
              }
              if v39 != -1 {
                return;
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v14); // return-dupe
              return;
            }
            a0[1] = v94;
            *(a0 as *mut u8) = 0xff;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtCs3D23YHuNlAj_7deltadb6client3map18OrderedMapSnapshotNtNtBI_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillEECsd3o7nXBhynO_6thread(v3);
            if v55 != 0 {
              v46 = v43;
              loop {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v46);
                v46 += 0x860;
                v55 -= 1;
                if !(v55 != 0) {
                  break;
                }
              }
            }
            if v40 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v40 * 0x860,0x10);
            }
          }
          else {
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v3);
            v44 = 0x1090f1786 as *mut u8;
            v41 = v3 as *mut u32;
            v40 = 0x2b;
// label_10520f068:
            v43 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread(v44,v40,v41);
// label_10520eaf4:
            a0[1] = v43;
// label_10520eafc:
            *(a0 as *mut u8) = 0xff;
          }
          if v36 != core::ptr::null_mut__ {
            v43 = *v36;
            *v36 = v43 + -1;
            LORelease();
            if v43 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v36);
            }
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v14);
          return;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(&mut v16);
      }
    }
  }
  a0[1] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread(0x1090f1844,0x28);
  *(a0 as *mut u8) = 0xff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v14);
  return;
}