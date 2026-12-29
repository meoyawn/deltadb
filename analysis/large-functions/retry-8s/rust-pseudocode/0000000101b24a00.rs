// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101b24a00; symbol: __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace3new(mut a0: *mut *mut *mut *mut *mut i64, mut a1: *mut *mut *mut *mut *mut i64, mut a2: u64, mut a3: u64, mut a4: *mut i64)
{
  let mut v1: *mut i64; // x8
  let mut v2: i64; // stack - 0xe0 | x20
  let mut v3: u32; // s0 | s1 | s8 | stack - 0xfdc | stack - 0xfe4 | w9
  let mut v4: u8; // w24 | w27 | w9
  let mut v5: [u8; 16]; // d1 | q1 | q5 | ram 0x1095da6d0 | ram 0x1095da6d8 | stack - 0x12c8 | stack - 0x12d0 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v6: [u8; 16]; // q0 | q4 | ram 0x1095da6c8 | stack - 0x12b8 | stack - 0x12bc | stack - 0x12c0 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v7: [u8; 16]; // q0 | q1 | stack - 0xa37 | stack - 0xa38 | stack - 0xef0
  let mut v8: [u8; 16]; // q0 | stack - 0xa37 | stack - 0xa38 | x1:x0
  let mut v9: [u8; 16]; // q0 | q1 | stack - 0xa27 | stack - 0xa28 | stack - 0xa2f | stack - 0xa30 | stack - 0xee0
  let mut v10: [u8; 16]; // q1 | stack - 0xa27 | stack - 0xa28 | stack - 0xa2f | stack - 0xa30
  let mut v11: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x107bba660 | ram 0x107bba668 | stack - 0xa27 | stack - 0xa28 | stack - 0xa2f | stack - 0xa30 | stack - 0xe18 | stack - 0xe20 | stack - 0xe7 | stack - 0xe8 | stack - 0xec | stack - 0xf0 | stack - 0xf50 | x20
  let mut v12: bool; // tmp
  let mut v13: *mut u64; // x10
  let mut v14: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x10d8 | stack - 0xa40 | x20 | x27 | x8
  let mut v15: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x1290 | stack - 0x12a0 | stack - 0xa28 | stack - 0xa40 | stack - 0xe30 | x0 | x19 | x22 | x8
  let mut v16: *mut *mut *mut *mut *mut i64; // stack - 0x12a0 | stack - 0xa40 | x20 | x22 | x8
  let mut v17: [*mut *mut *mut *mut *mut i64; 2]; // d0 | q0 | stack - 0x1290 | stack - 0xe8 | stack - 0xf0 | x22
  let mut v18: u8; // stack - 0x1220 | stack - 0xa30
  let mut v19: u64; // stack - 0xe20 | stack - 0xf50 | x20
  let mut v20: u32; // stack - 0xf0
  let mut v21: [u8; 8]; // stack - 0x340
  let mut v22: [*mut *mut *mut *mut i64; 2]; // stack - 0x81
  let mut v23: u64; // d0 | stack - 0x328
  let mut v24: i64; // d0 | stack - 0x2c0 | stack - 0x2e0
  let mut v25: i64; // d0 | stack - 0x2c0 | stack - 0x2e0 | x8
  let mut v26: [u8; 16]; // stack - 0x2a0
  let mut v27: *mut *mut *mut *mut i64; // stack - 0x160 | w8 | x1 | x19
  let mut v28: *mut *mut *mut *mut i64; // d0 | stack - 0xa70 | stack - 0xc00 | x8
  let mut v29: *mut *mut *mut *mut i64; // d0 | stack - 0xe90 | x8
  let mut v30: u64; // d0 | d1 | stack - 0x1d0 | stack - 0xcf0
  let mut v31: u64; // d1 | stack - 0x230 | stack - 0x250 | x9
  let mut v32: u64; // d0 | d1 | d3 | stack - 0x1180 | stack - 0x1d0 | stack - 0xd0 | stack - 0xf0
  let mut v33: u8; // stack - 0xe8
  let mut v34: [u8; 16]; // q0 | stack - 0x158 | stack - 0xec8 | stack - 0xed0 | x8
  let mut v35: *mut *mut *mut *mut i64; // d0 | stack - 0x1230 | stack - 0xa70
  let mut v36: u64; // d0 | stack - 0x328 | stack - 0x898
  let mut v37: i64; // d2 | stack - 0x970 | stack - 0xc50
  let mut v38: [u8; 16]; // q2 | stack - 0x200 | stack - 0xbd0
  let mut v39: [u8; 16]; // q1 | q2 | stack - 0x200 | stack - 0xbd0 | stack - 0xf28
  let mut v40: *mut *mut *mut *mut *mut i64; // stack - 0x1298 | stack - 0xe30 | stack - 0xfa0 | x0 | x19
  let mut v41: *mut [u8; 16]; // x0 | x19
  let mut v42: *mut *mut *mut *mut *mut i64; // stack - 0x1298 | stack - 0xe30 | stack - 0xfa0 | x0 | x10 | x19 | x24 | x8
  let mut v43: i32; // stack - 0xfe0 | w8 | w9
  let mut v44: i64; // x0 | x10 | x11 | x20 | x22 | x28 | x9
  let mut v45: *mut *mut *mut i64; // x9
  let mut v46: *mut u64; // x10 | x12
  let mut v47: u64; // stack - 0xe8 | x11 | x21 | x28
  let mut v48: u64; // x12
  let mut v49: u64; // x1 | x12 | x13
  let mut v50: *mut *mut *mut *mut i64; // stack - 0x160 | x19 | x8
  let mut v51: *mut u64; // x20
  let mut v52: *mut *mut *mut *mut *mut i64; // stack - 0x1290 | stack - 0x12a0 | stack - 0xa28 | stack - 0xe30 | x22
  let mut v53: *mut *mut *mut *mut *mut i64; // stack - 0x1010 | x26
  let mut v54: *mut *mut *mut *mut *mut i64; // stack - 0x1298 | stack - 0x1308 | stack - 0x6e0 | stack - 0xa40 | stack - 0xe28 | stack - 0xe30 | stack - 0xfa0 | x0 | x10 | x19 | x20 | x21 | x24 | x27 | x8
  let mut v55: i64; // stack - 0x12a8 | stack - 0xf0 | x20 | x28
  let mut v56: i64; // stack - 0x1040 | stack - 0xf0 | tmp_ldxn | x1 | x11 | x19 | x24 | x28 | x8
  let mut v57: [u8; 16]; // x1:x0
  let mut v58: u64; // stack - 0x1000 | stack - 0x1368 | stack - 0x150 | stack - 0xa30 | x10 | x8
  let mut v59: *mut [u8; 16]; // stack - 0x1038 | stack - 0x1360 | x11
  let mut v60: u64; // stack - 0x1008 | stack - 0x1358 | x10
  let mut v61: u8; // stack - 0x1350 | stack - 0xf5c | w11 | w8
  let mut v62: u32; // stack - 0x132c | stack - 0xf68 | w10 | w9
  let mut v63: u32; // stack - 0x1328 | stack - 0xff0 | w10 | w8
  let mut v64: u32; // stack - 0x1324 | stack - 0xff8 | w11 | w9
  let mut v65: u64; // stack - 0x1320 | stack - 0x210 | stack - 0xf70 | x8 | x9
  let mut v66: u64; // stack - 0x1318 | stack - 0xf78 | x10 | x11
  let mut v67: i64; // stack - 0x1310 | stack - 0xf80 | x10 | x9
  let mut v68: *mut *mut *mut *mut *mut i64; // stack - 0x1308 | x19 | x27 | x8
  let mut v69: u64; // stack - 0x1300 | x1 | x25 | x8
  let mut v70: u64; // stack - 0x12f8 | x2 | x20 | x24
  let mut v71: i64; // stack - 0x1040 | stack - 0x12e8 | x1 | x10
  let mut v72: i64; // d1 | ram 0x1095da6d0 | stack - 0x12d0
  let mut v73: u64; // q1 | ram 0x1095da6d8 | stack - 0x12c8
  let mut v74: u32; // stack - 0x12c0
  let mut v75: u32; // stack - 0x12bc
  let mut v76: u64; // q0 | ram 0x1095da6c8 | stack - 0x12b8
  let mut v77: *mut *mut *mut *mut *mut i64; // stack - 0x1298 | stack - 0xa38 | x0 | x19 | x23 | x27
  let mut v78: i64; // d1 | stack - 0x1280
  let mut v79: u64; // q1 | stack - 0x1278
  let mut v80: u64; // d0 | stack - 0x1270 | stack - 0xd0
  let mut v81: u64; // q0 | stack - 0x1268 | stack - 0xc8
  let mut v82: u64; // d1 | stack - 0x1260 | stack - 0xc0
  let mut v83: u64; // q1 | stack - 0x1258 | stack - 0xb8
  let mut v84: u64; // d0 | stack - 0x1250
  let mut v85: u64; // q0 | stack - 0x1248
  let mut v86: u64; // d1 | stack - 0x1240
  let mut v87: u64; // q1 | stack - 0x1238
  let mut v88: *mut *mut *mut *mut i64; // d0 | stack - 0x1230 | x9
  let mut v89: u8; // stack - 0x1228 | w8
  let mut v90: [u8; 7]; // stack - 0x1227
  let mut v91: u8; // stack - 0x1220
  let mut v92: [u8; 7]; // stack - 0x121f
  let mut v93: u8; // stack - 0x1218
  let mut v94: [u8; 7]; // stack - 0x1217
  let mut v95: u64; // d2 | stack - 0x1210
  let mut v96: u8; // stack - 0x1208
  let mut v97: [u8; 7]; // stack - 0x1207
  let mut v98: u64; // d3 | stack - 0x1200
  let mut v99: u64; // q3 | stack - 0x11f8
  let mut v100: u64; // d0 | stack - 0x11f0
  let mut v101: u64; // q0 | stack - 0x11e8
  let mut v102: u64; // d1 | stack - 0x11e0
  let mut v103: u64; // q1 | stack - 0x11d8
  let mut v104: u64; // d0 | ram 0x1095da6c0 | stack - 0x11d0 | stack - 0x12c0
  let mut v105: u64; // q0 | ram 0x1095da6c8 | stack - 0x11c8
  let mut v106: i64; // d1 | ram 0x1095da6d0 | stack - 0x11c0
  let mut v107: u64; // q1 | ram 0x1095da6d8 | stack - 0x11b8
  let mut v108: u64; // d0 | stack - 0x11b0
  let mut v109: u64; // q0 | stack - 0x11a8
  let mut v110: u64; // d1 | stack - 0x11a0
  let mut v111: u64; // q1 | stack - 0x1198
  let mut v112: u64; // d2 | stack - 0x1190
  let mut v113: u64; // q2 | stack - 0x1188
  let mut v114: u64; // d3 | stack - 0x1180
  let mut v115: u64; // q3 | stack - 0x1178
  let mut v116: i64; // d0 | stack - 0x1170
  let mut v117: u64; // q0 | stack - 0x1168
  let mut v118: u64; // d1 | stack - 0x1160
  let mut v119: u64; // q1 | stack - 0x1158
  let mut v120: u64; // d2 | stack - 0x1150
  let mut v121: u64; // q2 | stack - 0x1148
  let mut v122: u64; // stack - 0x1140 | x9
  let mut v123: u64; // d0 | stack - 0x1138
  let mut v124: u64; // q0 | stack - 0x1130
  let mut v125: u64; // stack - 0x1128 | x10
  let mut v126: u64; // d0 | stack - 0x1120
  let mut v127: u64; // q0 | stack - 0x1118
  let mut v128: u64; // stack - 0x1110 | x10
  let mut v129: u64; // d0 | stack - 0x1108
  let mut v130: u64; // q0 | stack - 0x1100
  let mut v131: u64; // stack - 0x10f8 | x11
  let mut v132: u64; // d0 | stack - 0x10f0
  let mut v133: u64; // q0 | stack - 0x10e8
  let mut v134: u64; // stack - 0x10e0 | x10
  let mut v135: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x10d8
  let mut v136: u64; // q0 | stack - 0x10d0 | stack - 0xa38
  let mut v137: u64; // d1 | stack - 0x10c8 | stack - 0xa30
  let mut v138: u64; // q1 | stack - 0x10c0 | stack - 0xa28
  let mut v139: u64; // d0 | stack - 0x10b8
  let mut v140: u64; // q0 | stack - 0x10b0 | stack - 0xa18
  let mut v141: u64; // d1 | stack - 0x10a8
  let mut v142: u64; // q1 | stack - 0x10a0
  let mut v143: u64; // d2 | stack - 0x1098
  let mut v144: u64; // q2 | stack - 0x1090
  let mut v145: [u8; 16]; // q3 | stack - 0x1088
  let mut v146: u64; // d0 | stack - 0x1078
  let mut v147: u64; // q0 | stack - 0x1070
  let mut v148: u64; // d1 | stack - 0x1068
  let mut v149: u64; // q1 | stack - 0x1060
  let mut v150: [u8; 16]; // q2 | stack - 0x1058
  let mut v151: u64; // stack - 0x1048 | x11
  let mut v152: i64; // stack - 0x1040 | x1 | x10 | x24
  let mut v153: *mut [u8; 16]; // stack - 0x1038 | x0 | x11 | x19 | x8
  let mut v154: i64; // d0 | stack - 0x1030 | x8
  let mut v155: u64; // q0 | stack - 0x1028
  let mut v156: u64; // d1 | stack - 0x1020
  let mut v157: u64; // q1 | stack - 0x1018
  let mut v158: *mut *mut *mut *mut *mut i64; // stack - 0x1010 | x26
  let mut v159: u64; // stack - 0x1008 | x10
  let mut v160: u64; // stack - 0x1000 | x10
  let mut v161: u32; // stack - 0xff8 | w11
  let mut v162: u32; // stack - 0xff0 | w10
  let mut v163: u32; // stack - 0xfe8 | w9
  let mut v164: u32; // s1 | s8 | stack - 0xfe4
  let mut v165: i32; // stack - 0xfe0 | w8
  let mut v166: u32; // s0 | s8 | stack - 0xfdc
  let mut v167: *mut *mut *mut i64; // d0 | stack - 0xfd8
  let mut v168: u64; // q0 | stack - 0xfd0
  let mut v169: u64; // d1 | stack - 0xfc8
  let mut v170: u64; // q1 | stack - 0xfc0
  let mut v171: u64; // d0 | stack - 0xfb8
  let mut v172: u64; // q0 | stack - 0xfb0
  let mut v173: u64; // stack - 0xfa8 | x10
  let mut v174: *mut *mut *mut *mut *mut i64; // stack - 0xfa0 | x19
  let mut v175: u64; // d0 | stack - 0xf98
  let mut v176: u64; // q0 | stack - 0xf90
  let mut v177: u64; // stack - 0xf88 | x8
  let mut v178: i64; // stack - 0xf80 | x9
  let mut v179: u64; // stack - 0xf78 | x10
  let mut v180: u64; // stack - 0xf70 | x9
  let mut v181: u32; // stack - 0xf68 | w10
  let mut v182: u8; // stack - 0xf62 | w8
  let mut v183: u8; // stack - 0xf5e | w9
  let mut v184: u8; // stack - 0x1350 | stack - 0xf5c | w11
  let mut v185: *mut *mut *mut *mut i64; // stack - 0xf48 | x21 | x8
  let mut v186: u64; // stack - 0xf40 | x24 | x8
  let mut v187: i64; // stack - 0xf38 | x8
  let mut v188: i64; // stack - 0xf30 | x10
  let mut v189: [u8; 16]; // q1 | stack - 0xf28
  let mut v190: [u8; 16]; // q0 | stack - 0xf18
  let mut v191: u64; // d1 | stack - 0xbb0 | stack - 0xf08
  let mut v192: u64; // q1 | stack - 0xba8 | stack - 0xf00
  let mut v193: u64; // stack - 0xef8 | x11
  let mut v194: u64; // d0 | stack - 0x11d0 | stack - 0xed0
  let mut v195: u64; // q0 | stack - 0x11c8 | stack - 0xec8
  let mut v196: i64; // d1 | stack - 0x11c0 | stack - 0xec0
  let mut v197: u64; // q1 | stack - 0x11b8 | stack - 0xeb8
  let mut v198: [u8; 16]; // d0 | q0 | stack - 0xb88 | stack - 0xb90 | stack - 0xeb0
  let mut v199: u64; // stack - 0xb80 | stack - 0xea0 | x8 | x9
  let mut v200: *mut *const (); // q0 | stack - 0xe88
  let mut v201: u64; // d1 | stack - 0x230 | stack - 0xe80
  let mut v202: u64; // q1 | stack - 0x228 | stack - 0xe78
  let mut v203: u64; // d0 | stack - 0x220 | stack - 0xe70
  let mut v204: u64; // q0 | stack - 0x218 | stack - 0xe68
  let mut v205: u64; // stack - 0x210 | stack - 0xe60 | x8
  let mut v206: u64; // d0 | stack - 0xb68 | stack - 0xe50
  let mut v207: u64; // q0 | stack - 0xb60 | stack - 0xe48
  let mut v208: u64; // stack - 0xb58 | stack - 0xe40 | x8
  let mut v209: *mut *mut *mut *mut *mut i64; // q0 | stack - 0x1298 | stack - 0x1308 | stack - 0xa40 | stack - 0xe28 | x27 | x8
  let mut v210: [u8; 16]; // d0 | q0 | q1 | ram 0x107397610 | stack - 0xa17 | stack - 0xa18 | stack - 0xd8 | stack - 0xe0 | stack - 0xe08 | stack - 0xe10
  let mut v211: u64; // d0 | d1 | q0 | ram 0x107397618 | stack - 0xa10 | stack - 0xd0 | stack - 0xe00
  let mut v212: u64; // q0 | q1 | stack - 0xa08 | stack - 0xc8 | stack - 0xdf8
  let mut v213: u64; // d1 | d2 | stack - 0xa00 | stack - 0xc0 | stack - 0xdf0
  let mut v214: u64; // d0 | q1 | q2 | ram 0x107dc9f00 | stack - 0x9f8 | stack - 0xb8 | stack - 0xde8
  let mut v215: [u8; 16]; // d0 | q0 | q3 | stack - 0x9f0 | stack - 0xa8 | stack - 0xb0 | stack - 0xdd8 | stack - 0xde0
  let mut v216: *mut u64; // d0 | stack - 0xdd0 | x8
  let mut v217: u64; // q0 | q1 | stack - 0x98 | stack - 0x9d8 | stack - 0xdc8
  let mut v218: u64; // d1 | stack - 0x9d0 | stack - 0xdc0
  let mut v219: u64; // q1 | stack - 0x9c8 | stack - 0xdb8
  let mut v220: [u8; 16]; // q2 | stack - 0x9c0 | stack - 0xdb0
  let mut v221: u64; // stack - 0x9b0 | stack - 0xda0 | x8 | x9
  let mut v222: u64; // d0 | stack - 0xb30 | stack - 0xd90
  let mut v223: u64; // q0 | stack - 0xb28 | stack - 0xd88
  let mut v224: u64; // stack - 0xb20 | stack - 0xd80 | x8
  let mut v225: u64; // d0 | stack - 0xbb0 | stack - 0xd70
  let mut v226: u64; // q0 | stack - 0xba8 | stack - 0xd68
  let mut v227: u64; // stack - 0xba0 | stack - 0xd60 | x8 | x9
  let mut v228: u64; // d0 | stack - 0xb10 | stack - 0xd50
  let mut v229: u64; // q0 | stack - 0xb08 | stack - 0xd48
  let mut v230: u64; // stack - 0xb00 | stack - 0xd40 | x8
  let mut v231: u64; // d0 | stack - 0xaf0 | stack - 0xd30
  let mut v232: u64; // q0 | stack - 0xae8 | stack - 0xd28
  let mut v233: u64; // stack - 0xae0 | stack - 0xd20 | x8 | x9
  let mut v234: u64; // d0 | stack - 0xb50 | stack - 0xd10
  let mut v235: u64; // q0 | stack - 0xb48 | stack - 0xd08
  let mut v236: u64; // stack - 0xb40 | stack - 0xd00 | x8
  let mut v237: u64; // q0 | q1 | stack - 0x1c8 | stack - 0xce8
  let mut v238: i64; // d0 | d1 | stack - 0x1c0 | stack - 0xce0
  let mut v239: u64; // q0 | q1 | stack - 0x1b8 | stack - 0xcd8
  let mut v240: u64; // d0 | d2 | stack - 0x1b0 | stack - 0xcd0
  let mut v241: u64; // q0 | q2 | stack - 0x1a8 | stack - 0xcc8
  let mut v242: u64; // d1 | d3 | stack - 0x1a0 | stack - 0xcc0
  let mut v243: u64; // q1 | q3 | stack - 0x198 | stack - 0xcb8
  let mut v244: u64; // stack - 0x190 | stack - 0xcb0 | x8
  let mut v245: u64; // d0 | stack - 0xad0 | stack - 0xca0
  let mut v246: u64; // q0 | stack - 0xac8 | stack - 0xc98
  let mut v247: u64; // d1 | stack - 0xac0 | stack - 0xc90
  let mut v248: u64; // q1 | stack - 0xab8 | stack - 0xc88
  let mut v249: u64; // d0 | d2 | stack - 0xab0 | stack - 0xc80
  let mut v250: u64; // q0 | q2 | stack - 0xaa8 | stack - 0xc78
  let mut v251: i64; // d0 | stack - 0x2c0 | stack - 0x2e0 | stack - 0xc70
  let mut v252: u64; // q0 | ram 0x1095da6c8 | stack - 0x12b8 | stack - 0x2b8 | stack - 0xc68
  let mut v253: i64; // d1 | d2 | ram 0x1095da6d0 | stack - 0x12d0 | stack - 0x2b0 | stack - 0xc60
  let mut v254: u64; // q1 | q2 | ram 0x1095da6d8 | stack - 0x12c8 | stack - 0x2a8 | stack - 0xc58
  let mut v255: i64; // d0 | d2 | stack - 0x2c0 | stack - 0x2e0 | stack - 0xc50
  let mut v256: u64; // q0 | q2 | ram 0x1095da6c8 | stack - 0x12b8 | stack - 0x2d8 | stack - 0xc48
  let mut v257: i64; // d1 | ram 0x1095da6d0 | stack - 0x12d0 | stack - 0x2d0 | stack - 0xc40
  let mut v258: u64; // q1 | ram 0x1095da6d8 | stack - 0x12c8 | stack - 0x2c8 | stack - 0xc38
  let mut v259: [u8; 16]; // d0 | q0 | q1 | stack - 0xa98 | stack - 0xaa0 | stack - 0xc30
  let mut v260: u64; // d0 | d1 | stack - 0xa90 | stack - 0xc20
  let mut v261: u64; // q0 | q1 | stack - 0xa88 | stack - 0xc18
  let mut v262: u64; // d0 | stack - 0xa80 | stack - 0xc10
  let mut v263: u64; // q0 | stack - 0xa78 | stack - 0xc08
  let mut v264: u64; // q0 | stack - 0xa18 | stack - 0xa68 | stack - 0xbf8
  let mut v265: u64; // d1 | stack - 0xa60 | stack - 0xbf0
  let mut v266: u64; // q1 | stack - 0xa58 | stack - 0xbe8
  let mut v267: u64; // d0 | stack - 0xa50 | stack - 0xbe0
  let mut v268: u64; // q0 | stack - 0xa48 | stack - 0xbd8
  let mut v269: [u8; 16]; // q0 | q1 | stack - 0xbc0 | stack - 0xf18
  let mut v270: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1e0 | stack - 0xba8 | stack - 0xbb0 | stack - 0xf00 | stack - 0xf08
  let mut v271: u64; // stack - 0xba0 | stack - 0xef8 | x11 | x8
  let mut v272: u64; // d0 | stack - 0xb90 | stack - 0xf98
  let mut v273: u64; // q0 | stack - 0xb88 | stack - 0xf90
  let mut v274: u64; // stack - 0xb80 | stack - 0xf88 | x8
  let mut v275: i64; // d0 | stack - 0x1030 | stack - 0xb70
  let mut v276: u64; // d0 | q0 | stack - 0x1028 | stack - 0xb68
  let mut v277: u64; // d1 | q0 | stack - 0x1020 | stack - 0xb60
  let mut v278: u64; // q1 | stack - 0x1018 | stack - 0xb58 | x8
  let mut v279: u64; // d0 | stack - 0x10f0 | stack - 0xb50
  let mut v280: u64; // q0 | stack - 0x10e8 | stack - 0xb48
  let mut v281: u64; // stack - 0x10e0 | stack - 0xb40 | x10 | x8
  let mut v282: u64; // d0 | stack - 0x1108 | stack - 0xb30
  let mut v283: u64; // q0 | stack - 0x1100 | stack - 0xb28
  let mut v284: u64; // stack - 0x10f8 | stack - 0xb20 | x11 | x8
  let mut v285: u64; // d0 | stack - 0x1120 | stack - 0xb10
  let mut v286: u64; // q0 | stack - 0x1118 | stack - 0xb08
  let mut v287: u64; // stack - 0x1110 | stack - 0xb00 | x10 | x8
  let mut v288: u64; // d0 | stack - 0x1138 | stack - 0xaf0
  let mut v289: u64; // q0 | stack - 0x1130 | stack - 0xae8
  let mut v290: u64; // stack - 0x1128 | stack - 0xae0 | x10 | x8
  let mut v291: u64; // d0 | stack - 0x11b0 | stack - 0xad0
  let mut v292: u64; // q0 | stack - 0x11a8 | stack - 0xac8
  let mut v293: u64; // d1 | stack - 0x11a0 | stack - 0xac0
  let mut v294: u64; // q1 | stack - 0x1198 | stack - 0xab8
  let mut v295: u64; // d0 | d2 | stack - 0x1190 | stack - 0xab0
  let mut v296: u64; // q0 | q2 | stack - 0x1188 | stack - 0xaa8
  let mut v297: u64; // d3 | stack - 0x1200 | stack - 0xaa0
  let mut v298: u64; // q3 | stack - 0x11f8 | stack - 0xa98
  let mut v299: u64; // d0 | stack - 0x11f0 | stack - 0xa90
  let mut v300: u64; // q0 | stack - 0x11e8 | stack - 0xa88
  let mut v301: u64; // d0 | d1 | stack - 0x11e0 | stack - 0xa80
  let mut v302: u64; // q0 | q1 | stack - 0x11d8 | stack - 0xa78
  let mut v303: u64; // q0 | stack - 0xa68
  let mut v304: u64; // d1 | stack - 0xa60
  let mut v305: u64; // q1 | stack - 0xa58
  let mut v306: u64; // d0 | d2 | stack - 0x1210 | stack - 0xa50
  let mut v307: u64; // q0 | q2 | stack - 0xa48
  let mut v308: u8; // stack - 0x1228 | stack - 0xa38 | w8
  let mut v309: [u8; 7]; // stack - 0x1227 | stack - 0xa37
  let mut v310: [u8; 7]; // stack - 0x121f | stack - 0xa2f
  let mut v311: u8; // stack - 0x1218 | stack - 0xa28
  let mut v312: [u8; 7]; // stack - 0x1217 | stack - 0xa27
  let mut v313: *mut *mut *mut *mut i64; // d0 | stack - 0xa20 | stack - 0xc00 | stack - 0xe10
  let mut v314: u8; // stack - 0x1208 | stack - 0xa18
  let mut v315: [u8; 7]; // stack - 0x1207 | stack - 0xa17
  let mut v316: u64; // d1 | stack - 0x10a8 | stack - 0xa10 | stack - 0xbf0
  let mut v317: u64; // q1 | stack - 0x10a0 | stack - 0xa08 | stack - 0xbe8
  let mut v318: u64; // d0 | d2 | stack - 0x1098 | stack - 0xa00 | stack - 0xbe0
  let mut v319: u64; // q0 | q2 | stack - 0x1090 | stack - 0x9f8 | stack - 0xbd8
  let mut v320: [u8; 16]; // q3 | stack - 0x1088 | stack - 0x9f0
  let mut v321: u64; // d0 | d2 | stack - 0x1078 | stack - 0x290 | stack - 0x9e0
  let mut v322: u64; // q0 | q2 | stack - 0x1070 | stack - 0x288 | stack - 0x9d8
  let mut v323: u64; // d0 | d1 | stack - 0x1068 | stack - 0x280 | stack - 0x9d0
  let mut v324: u64; // q0 | q1 | stack - 0x1060 | stack - 0x278 | stack - 0x9c8
  let mut v325: [u8; 16]; // q2 | stack - 0x1058 | stack - 0x9c0
  let mut v326: u64; // d3 | stack - 0x1048 | stack - 0x9b0 | x11 | x8
  let mut v327: u64; // q3 | stack - 0x258 | stack - 0x9a8
  let mut v328: u64; // d0 | stack - 0x9a0 | stack - 0xc30
  let mut v329: u64; // q0 | stack - 0x998 | stack - 0xc28
  let mut v330: u64; // d1 | stack - 0x990 | stack - 0xc20
  let mut v331: u64; // q1 | stack - 0x988 | stack - 0xc18
  let mut v332: u64; // d0 | stack - 0x980 | stack - 0xc10
  let mut v333: u64; // q0 | stack - 0x978 | stack - 0xc08
  let mut v334: u64; // q2 | stack - 0x968 | stack - 0xc48
  let mut v335: i64; // d1 | stack - 0x960 | stack - 0xc40
  let mut v336: u64; // q1 | stack - 0x958 | stack - 0xc38
  let mut v337: i64; // d0 | stack - 0x950 | stack - 0xc70
  let mut v338: u64; // q0 | stack - 0x948 | stack - 0xc68
  let mut v339: i64; // d2 | stack - 0x940 | stack - 0xc60
  let mut v340: u64; // q2 | stack - 0x938 | stack - 0xc58
  let mut v341: u64; // d0 | stack - 0x910 | stack - 0xca0
  let mut v342: u64; // q0 | stack - 0x908 | stack - 0xc98
  let mut v343: u64; // d1 | stack - 0x900 | stack - 0xc90
  let mut v344: u64; // q1 | stack - 0x8f8 | stack - 0xc88
  let mut v345: u64; // d2 | stack - 0x8f0 | stack - 0xc80
  let mut v346: u64; // q2 | stack - 0x8e8 | stack - 0xc78
  let mut v347: u64; // d0 | stack - 0x8e0 | stack - 0xcf0
  let mut v348: u64; // q0 | stack - 0x8d8 | stack - 0xce8
  let mut v349: i64; // d1 | stack - 0x8d0 | stack - 0xce0
  let mut v350: u64; // q1 | stack - 0x8c8 | stack - 0xcd8
  let mut v351: u64; // d2 | stack - 0x8c0 | stack - 0xcd0
  let mut v352: u64; // q2 | stack - 0x8b8 | stack - 0xcc8
  let mut v353: u64; // d3 | stack - 0x8b0 | stack - 0xcc0
  let mut v354: u64; // q3 | stack - 0x8a8 | stack - 0xcb8
  let mut v355: u64; // stack - 0x8a0 | stack - 0xcb0 | x8
  let mut v356: i64; // q0 | stack - 0x320 | stack - 0x890
  let mut v357: i64; // d1 | stack - 0x318 | stack - 0x888
  let mut v358: u64; // q1 | stack - 0x310 | stack - 0x880
  let mut v359: u64; // d2 | stack - 0x308 | stack - 0x878
  let mut v360: u64; // q2 | stack - 0x300 | stack - 0x870
  let mut v361: u64; // d3 | stack - 0x2f8 | stack - 0x868
  let mut v362: u64; // q3 | stack - 0x2f0 | stack - 0x860
  let mut v363: u64; // stack - 0x2e8 | stack - 0x858 | x10
  let mut v364: u64; // d0 | stack - 0x850 | stack - 0xd10
  let mut v365: u64; // q0 | stack - 0x848 | stack - 0xd08
  let mut v366: u64; // stack - 0x840 | stack - 0xd00 | x8
  let mut v367: u64; // d0 | stack - 0x838 | stack - 0xd30
  let mut v368: u64; // q0 | stack - 0x830 | stack - 0xd28
  let mut v369: u64; // stack - 0x828 | stack - 0xd20 | x9
  let mut v370: u64; // d0 | stack - 0x820 | stack - 0xd50
  let mut v371: u64; // q0 | stack - 0x818 | stack - 0xd48
  let mut v372: u64; // stack - 0x810 | stack - 0xd40 | x8
  let mut v373: u64; // d0 | stack - 0x808 | stack - 0xd70
  let mut v374: u64; // q0 | stack - 0x800 | stack - 0xd68
  let mut v375: u64; // stack - 0x7f8 | stack - 0xd60 | x9
  let mut v376: u64; // d0 | stack - 0x7f0 | stack - 0xd90
  let mut v377: u64; // q0 | stack - 0x7e8 | stack - 0xd88
  let mut v378: u64; // stack - 0x7e0 | stack - 0xd80 | x8
  let mut v379: *mut *mut *mut *mut *mut i64; // d0 | stack - 0x7d8 | stack - 0xe30
  let mut v380: *mut *mut *mut *mut i64; // stack - 0x7d0
  let mut v381: u64; // d1 | stack - 0x7c8 | stack - 0xe20
  let mut v382: u64; // q1 | stack - 0x7c0 | stack - 0xe18
  let mut v383: u64; // d0 | stack - 0x7b8 | stack - 0xe10
  let mut v384: u64; // q0 | stack - 0x7b0 | stack - 0xe08
  let mut v385: u64; // d1 | stack - 0x7a8 | stack - 0xe00
  let mut v386: u64; // q1 | stack - 0x7a0 | stack - 0xdf8
  let mut v387: u64; // d2 | stack - 0x798 | stack - 0xdf0
  let mut v388: u64; // q2 | stack - 0x790 | stack - 0xde8
  let mut v389: [u8; 16]; // q3 | stack - 0x788 | stack - 0xde0
  let mut v390: u64; // stack - 0x778
  let mut v391: u64; // q0 | stack - 0x770 | stack - 0xdc8
  let mut v392: u64; // d1 | stack - 0x768 | stack - 0xdc0
  let mut v393: u64; // q1 | stack - 0x760 | stack - 0xdb8
  let mut v394: [u8; 16]; // q2 | stack - 0x758 | stack - 0xdb0
  let mut v395: u64; // stack - 0x748 | stack - 0xda0 | x9
  let mut v396: u64; // d0 | stack - 0x740 | stack - 0xe50
  let mut v397: u64; // q0 | stack - 0x738 | stack - 0xe48
  let mut v398: u64; // stack - 0x730 | stack - 0xe40 | x8
  let mut v399: u32; // stack - 0x1324 | stack - 0x728 | stack - 0xff8 | w11 | w9
  let mut v400: u32; // stack - 0x1328 | stack - 0x720 | stack - 0xff0 | w10 | w8
  let mut v401: *mut *mut *mut i64; // stack - 0x718
  let mut v402: u64; // stack - 0x710
  let mut v403: u64; // d1 | stack - 0x708 | stack - 0xe80
  let mut v404: u64; // q1 | stack - 0x700 | stack - 0xe78
  let mut v405: u64; // d0 | stack - 0x6f8 | stack - 0xe70
  let mut v406: u64; // q0 | stack - 0x6f0 | stack - 0xe68
  let mut v407: u64; // stack - 0x6e8 | stack - 0xe60 | x8
  let mut v408: *mut *mut *mut *mut *mut i64; // stack - 0x1298 | stack - 0x6e0 | stack - 0xe30 | stack - 0xfa0 | x0 | x10 | x19 | x21 | x24 | x8
  let mut v409: u64; // d0 | stack - 0x6d8 | stack - 0xeb0
  let mut v410: u64; // q0 | stack - 0x6d0 | stack - 0xea8
  let mut v411: u64; // stack - 0x6c8 | stack - 0xea0 | x9
  let mut v412: u32; // stack - 0x132c | stack - 0x6c0 | stack - 0xf68 | w10 | w9
  let mut v413: u8; // stack - 0x6b5
  let mut v414: u64; // stack - 0x6b0
  let mut v415: u8; // stack - 0x528
  let mut v416: *mut *mut *mut *mut i64; // d0 | stack - 0x500
  let mut v417: *mut *mut *mut *mut i64; // q0 | stack - 0x4f8
  let mut v418: *mut *mut *mut *mut i64; // d1 | stack - 0x4f0
  let mut v419: *mut *mut *mut *mut i64; // q1 | stack - 0x4e8
  let mut v420: u64; // stack - 0x1300 | stack - 0x4e0 | x1 | x25 | x8
  let mut v421: u64; // stack - 0x12f8 | stack - 0x4d8 | x2 | x20 | x24
  let mut v422: *mut *mut *mut *mut i64; // d0 | stack - 0x4d0 | stack - 0xa70
  let mut v423: u64; // q0 | stack - 0x4c8 | stack - 0xa68
  let mut v424: u64; // d1 | stack - 0x4c0 | stack - 0xa60
  let mut v425: u64; // q1 | stack - 0x4b8 | stack - 0xa58
  let mut v426: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v427: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v428: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v429: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v430: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v431: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v432: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v433: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v434: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v435: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v436: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v437: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v438: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v439: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v440: [u8; 16]; // q4 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470 | stack - 0x490 | stack - 0x4b0 | stack - 0x930
  let mut v441: [u8; 16]; // q5 | stack - 0x3c0 | stack - 0x3e0 | stack - 0x400 | stack - 0x420 | stack - 0x440 | stack - 0x460 | stack - 0x480 | stack - 0x4a0 | stack - 0x920
  let mut v442: u64; // stack - 0x12d8 | stack - 0x3b0 | x0 | x9
  let mut v443: u64; // stack - 0x12e0 | stack - 0x3a8 | x1 | x8
  let mut v444: [u8; 16]; // q1 | stack - 0x3a0 | stack - 0xef0
  let mut v445: [u8; 16]; // q0 | stack - 0x390 | stack - 0xee0
  let mut v446: u64; // stack - 0x380
  let mut v447: u32; // stack - 0x350
  let mut v448: u8; // stack - 0x347
  let mut v449: u64; // stack - 0x338 | x0
  let mut v450: u64; // stack - 0x330 | x1
  let mut v451: i64; // q0 | stack - 0x320 | x8
  let mut v452: i64; // d1 | stack - 0x318 | x9
  let mut v453: u64; // q1 | stack - 0x310
  let mut v454: u64; // d2 | stack - 0x308
  let mut v455: u64; // q2 | stack - 0x300
  let mut v456: u64; // d3 | stack - 0x2f8
  let mut v457: u64; // q3 | stack - 0x2f0
  let mut v458: u64; // stack - 0x2e8 | x10
  let mut v459: u64; // q0 | ram 0x1095da6c8 | stack - 0x12b8 | stack - 0x2d8
  let mut v460: i64; // d1 | ram 0x1095da6d0 | stack - 0x12d0 | stack - 0x2d0
  let mut v461: u64; // q1 | ram 0x1095da6d8 | stack - 0x12c8 | stack - 0x2c8
  let mut v462: u64; // q0 | ram 0x1095da6c8 | stack - 0x12b8 | stack - 0x2b8
  let mut v463: i64; // d1 | ram 0x1095da6d0 | stack - 0x12d0 | stack - 0x2b0 | x9
  let mut v464: u64; // q1 | ram 0x1095da6d8 | stack - 0x12c8 | stack - 0x2a8
  let mut v465: u64; // d2 | stack - 0x290
  let mut v466: u64; // q2 | stack - 0x288
  let mut v467: u64; // d0 | stack - 0x280
  let mut v468: u64; // q0 | stack - 0x278
  let mut v469: u8; // stack - 0x260 | w8
  let mut v470: [u8; 7]; // stack - 0x25f
  let mut v471: u64; // q3 | stack - 0x258
  let mut v472: u64; // q1 | stack - 0x248
  let mut v473: *mut *mut *mut i64; // d0 | stack - 0x240 | stack - 0xfd8
  let mut v474: u64; // q0 | stack - 0x1318 | stack - 0x238 | stack - 0xf78 | stack - 0xfd0 | x10 | x11
  let mut v475: u64; // d1 | stack - 0x230 | stack - 0x250 | stack - 0xfc8 | x9
  let mut v476: u64; // q1 | stack - 0x228 | stack - 0xfc0
  let mut v477: i64; // d0 | stack - 0x1310 | stack - 0x220 | stack - 0xf80 | stack - 0xfb8 | x10 | x9
  let mut v478: u64; // q0 | stack - 0x1318 | stack - 0x218 | stack - 0xf78 | stack - 0xfb0 | x10 | x11
  let mut v479: u64; // stack - 0x1320 | stack - 0x210 | stack - 0xf70 | stack - 0xfa8 | x10 | x8 | x9
  let mut v480: u64; // d1 | stack - 0x1f0
  let mut v481: u64; // q1 | stack - 0x1e8
  let mut v482: [u8; 16]; // q0 | stack - 0x1e0 | stack - 0xbb0
  let mut v483: u64; // q0 | q1 | q3 | stack - 0x1178 | stack - 0x1c8 | stack - 0xc8 | stack - 0xe8
  let mut v484: i64; // d0 | d1 | stack - 0x1170 | stack - 0x1c0
  let mut v485: u64; // q0 | q1 | stack - 0x1168 | stack - 0x1b8
  let mut v486: u64; // d0 | d1 | stack - 0x1160 | stack - 0x1b0
  let mut v487: u64; // q0 | q1 | stack - 0x1158 | stack - 0x1a8
  let mut v488: u64; // d1 | d2 | stack - 0x1150 | stack - 0x1a0
  let mut v489: u64; // q1 | q2 | stack - 0x1148 | stack - 0x198
  let mut v490: u64; // d0 | stack - 0x1140 | stack - 0x190 | x8 | x9
  let mut v491: u64; // q0 | stack - 0x188
  let mut v492: u64; // d1 | stack - 0x180
  let mut v493: u64; // q1 | stack - 0x178
  let mut v494: u8; // stack - 0x170
  let mut v495: u8; // stack - 0x16f
  let mut v496: u8; // stack - 0x16e
  let mut v497: [u8; 5]; // stack - 0x16d
  let mut v498: [u8; 16]; // q1 | stack - 0x148 | stack - 0xeb8 | stack - 0xec0 | x1 | x22
  let mut v499: i64; // stack - 0x130 | x1
  let mut v500: u64; // stack - 0x128
  let mut v501: u64; // stack - 0x120
  let mut v502: i64; // stack - 0x118 | x1
  let mut v503: u64; // stack - 0x110
  let mut v504: u32; // stack - 0xec
  let mut v505: [u8; 7]; // stack - 0xe7
  let mut v506: i64; // d1 | stack - 0x1280 | stack - 0x1c0 | stack - 0xe0 | x0 | x20 | x9
  let mut v507: u64; // d0 | q1 | stack - 0x1278 | stack - 0x1b8 | stack - 0xd8
  let mut v508: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1268 | stack - 0x1270 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0xc8 | stack - 0xd0
  let mut v509: [u8; 16]; // d1 | q0 | q1 | q2 | stack - 0x1258 | stack - 0x1260 | stack - 0x198 | stack - 0x1a0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0xb8 | stack - 0xc0
  let mut v510: u64; // d0 | stack - 0x1250 | stack - 0x190 | stack - 0xb0 | stack - 0xde0
  let mut v511: u64; // q0 | stack - 0x1248 | stack - 0x188 | stack - 0xa8 | stack - 0xdd8
  let mut v512: u64; // d1 | stack - 0x1240 | stack - 0x180 | stack - 0xa0
  let mut v513: u64; // q1 | stack - 0x1238 | stack - 0x178 | stack - 0x98
  let mut v514: u64; // stack - 0x90 | x8
  
  v147 = 0;
  v52 = &mut v14 as *mut *mut *mut *mut *mut i64;
  v57 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMsa_BV_BT_3new0EBX_(a4);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v57,0),SUB168(v57,8));
  v57 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceE14observe_globalNtNtCs5yj3heXl1W2_12delta_common13feature_flags12FeatureFlagsNCNvMsa_BV_BT_3news_0EBX_(a4);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v57,0),SUB168(v57,8));
  v57 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceE9subscribeNtBV_14WorkspaceStoreNtBV_19WorkspaceStoreEventNCNvMsa_BV_BT_3news0_0EBX_(a4,a1);
  v55 = *a4;
  v15 = CONCAT71(v15._1_7_,1) as *mut *mut *mut *mut *mut i64;
  v309 = 0xffffffffffffff;
  v308 = 0xff;
  v14 = 0xffffffffffffffff as *mut *mut *mut *mut *mut i64;
  v16 = &mut v15 as *mut *mut *mut *mut *mut i64;
  v77 = a1;
  v17[0] = v52;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v55,a1,0x107dca34d,0x24,&mut v16,0x1095da868);
  v54 = v14;
  v40 = CONCAT71(v309,v308) as *mut *mut *mut *mut *mut i64;
  if v14 as u64 & v40 as u64 != 0xffffffffffffffff { // branch-flip
    memcpy(v17,&mut v18,0x3a0);
    v56 = v152;
    v16 = v54;
    v69 = a2;
    v70 = a3;
    v77 = v40;
    if (v152 != -1 && (v154 == 0x20)) {
      v7._0_16_ = *v153;
      v9._0_16_ = v153[1];
    }
    else {
      v40 = __RNvNtNtCs77UFKVQlO0I_4rand4rngs6thread3rng() as *mut *mut *mut *mut *mut i64;
      v44 = 0;
      v15 = v40;
      v50 = v40[0x2a];
      v53 = &mut v14 as *mut *mut *mut *mut *mut i64;
      loop {
        if (0x40 as *mut *mut *mut *mut i64) <= v50 {
          __RNvXs2_NtNtCs77UFKVQlO0I_4rand4rngs9reseedingINtB5_13ReseedingCoreNtNtCsEQAqx59iEE_11rand_chacha6chacha12ChaCha12CoreNtNtCsgJ8uYsmVZoK_9rand_core2os5OsRngENtNtB1V_5block12BlockRngCore8generateCsf6Ugp14WWaS_9delta_app(&mut v40[0x22],&mut v40[2]);
          v50 = core::ptr::null_mut__;
        }
        v3 = *((v40 as i64 + v50 as i64 * 4 + 0x10) as *mut u32);
        v50 = (v50 as i64 + 1) as *mut *mut *mut *mut i64;
        v40[0x2a] = v50;
        *((v53 as i64 + v44) as *mut u8) = v3 as u8;
        v44 += 1;
        if !(v44 != 0x20) {
          break;
        }
      }
      v50 = *v40;
      *v40 = (v50 as i64 + -1) as *mut *mut *mut *mut i64;
      if (v50 as i64 + -1) as *mut *mut *mut *mut i64 == core::ptr::null_mut__ {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell10UnsafeCellINtNtNtCs77UFKVQlO0I_4rand4rngs9reseeding12ReseedingRngNtNtCsEQAqx59iEE_11rand_chacha6chacha12ChaCha12CoreNtNtCsgJ8uYsmVZoK_9rand_core2os5OsRngEEE9drop_slowB1p_(&mut v15);
      }
      v7[8] = v308;
      v7._0_8_ = v14 as u64;
      v7._9_7_ = v309;
      v9._1_7_ = v310;
      v9[0] = v18;
      v9[8] = v311;
      v9._9_7_ = v312;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,1) as *mut [u8; 16];
      if v41 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_101b25bf8 */ panic!("kuna: unstructured goto to label_101b25bf8");
      }
      v8[8] = v308;
      v8._0_8_ = v14 as u64;
      v8._9_7_ = v309;
      v10._1_7_ = v310;
      v10[0] = v18;
      v10[8] = v311;
      v10._9_7_ = v312;
      *v41 = v8._0_16_;
      v41[1] = v10._0_16_;
      if (v56 != -1 && (v152 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v153,v152,1);
      }
      v152 = 0x20;
      v153 = v41;
      v154 = 0x20;
    }
    v40 = &mut v16 as *mut *mut *mut *mut *mut i64;
    v43 = 2;
    if v163 & 1 == 0 {
      v43 = -1;
    }
    v3 = v164;
    if v165 != -1 {
      v3 = v166;
      v43 = v165;
    }
    v4 = v183 << 1 ^ 2;
    if v182 != b'\0' {
      v4 = 1;
    }
    if v89 != 0x2 {
      v18 = v91;
      v309 = v90;
      v311 = v93;
      v310 = v92;
      v313 = v95 as *mut *mut *mut *mut i64;
      v312 = v94;
      v315 = v97;
      v314 = v96;
      v14 = v88 as *mut *mut *mut *mut *mut i64;
      v308 = v89;
      v8._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadE12get_index_ofBO_EB1o_(&mut v19,&mut v14);
      v49 = SUB168(v8._0_16_,8);
      if SUB168(v8._0_16_,0) & 1 != 0 {
        if v186 <= v49 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v49,v186,0x1095fa508); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        if *(&mut v185[v49 * 0xb8 + 0x93] as *mut i32) == -1 {
          *(&mut v185[v49 * 0xb8 + 0x93] as *mut i32) = v43;
          *((v185 as i64 + v49 * 0x5c0 + 0x49c) as *mut u32) = v3;
        }
        if (*((v185 as i64 + v49 * 0x5c0 + 0x56b) as *mut u8) & 1 == 0 && (*((v185 as i64 + v49 * 0x5c0 + 0x56c) as *mut u8) & 1 == 0)) {
          *((v185 as i64 + v49 * 0x5c0 + 0x56b) as *mut u8) = v4 & 1;
          *((v185 as i64 + v49 * 0x5c0 + 0x56c) as *mut bool) = v4 != 2;
        }
      }
    }
    v165 = -1;
    v163 = 0;
    v182 = b'\0';
    v183 = b'\0';
    v20 &= 0xffffff00;
    v14 = &mut v15 as *mut *mut *mut *mut *mut i64;
    v309 = ((a1 as u64) >> 8) as [u8; 7];
    v308 = a1 as u8;
    v310 = ((&mut v20 as u64) >> 8) as [u8; 7];
    v18 = SUB81(&mut v20,0);
    v15 = v40;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v55,a1,0x107dca34d,0x24,&mut v14,0x1095db558);
    if v20 & 1 == 0 {
      /* kuna: unstructured goto to label_101b25bac */ panic!("kuna: unstructured goto to label_101b25bac");
    }
    v54 = v77;
    v52 = v16;
    v194 = v104;
    v195 = v105;
    v196 = v106;
    v197 = v107;
    v72 = dat_1095da6d0;
    v73 = dat_1095da6d8;
    v75 = ((dat_1095da6c0 as u64) >> 0x20) as u32;
    v74 = dat_1095da6c0 as u32;
    v76 = dat_1095da6c8;
    v104 = dat_1095da6c0;
    v105 = dat_1095da6c8;
    v106 = dat_1095da6d0;
    v107 = dat_1095da6d8;
    v67 = v178;
    v65 = v180;
    v66 = v179;
    v178 = 0;
    v180 = 0;
    v508._8_8_ = v81;
    v508._0_8_ = v80;
    v509._8_8_ = v83;
    v509._0_8_ = v82;
    v510 = v84;
    v511 = v85;
    v512 = v86;
    v513 = v87;
    v504 = ((v17[0] as u64) >> 0x20) as u32;
    v20 = v17[0] as u32;
    v505 = ((v17[1] as u64) >> 8) as [u8; 7];
    v33 = v17[1] as u8;
    v506 = v78;
    v507 = v79;
    v303 = CONCAT71(v90,v89);
    v304 = CONCAT71(v92,v91);
    v305 = CONCAT71(v94,v93);
    v307 = CONCAT71(v97,v96);
    v306 = v95;
    v35 = v88;
    v301 = v102;
    v302 = v103;
    v299 = v100;
    v300 = v101;
    v297 = v98;
    v298 = v99;
    v295 = v112;
    v296 = v113;
    v293 = v110;
    v294 = v111;
    v291 = v108;
    v292 = v109;
    v490 = v122;
    v488 = v120;
    v489 = v121;
    v486 = v118;
    v487 = v119;
    v32 = v114;
    v483 = v115;
    v484 = v116;
    v485 = v117;
    v290 = v125;
    v288 = v123;
    v289 = v124;
    v287 = v128;
    v285 = v126;
    v286 = v127;
    v284 = v131;
    v282 = v129;
    v283 = v130;
    v281 = v134;
    v279 = v132;
    v280 = v133;
    v310 = ((v137 as u64) >> 8) as [u8; 7];
    v18 = v137 as u8;
    v312 = ((v138 as u64) >> 8) as [u8; 7];
    v311 = v138 as u8;
    v14 = v135;
    v309 = ((v136 as u64) >> 8) as [u8; 7];
    v308 = v136 as u8;
    v320._0_16_ = v145._0_16_;
    v318 = v143;
    v319 = v144;
    v316 = v141;
    v317 = v142;
    v313 = v139 as *mut *mut *mut *mut i64;
    v315 = ((v140 as u64) >> 8) as [u8; 7];
    v314 = v140 as u8;
    v326 = v151;
    v325._0_16_ = v150._0_16_;
    v323 = v148;
    v324 = v149;
    v321 = v146;
    v322 = v147;
    v71 = v152;
    v275 = v154;
    v276 = v155;
    v277 = v156;
    v278 = v157;
    v59 = v153;
    v60 = v159;
    v58 = v160;
    v63 = v162;
    v64 = v161;
    v479 = v173;
    v477 = v171;
    v478 = v172;
    v475 = v169;
    v476 = v170;
    v31 = CONCAT44(v164,v163);
    v472 = CONCAT44(v166,v165);
    v473 = v167;
    v474 = v168;
    v272 = v175;
    v273 = v176;
    v274 = v177;
    v62 = v181;
    v271 = v193;
    v270._8_8_ = v192;
    v270._0_8_ = v191;
    v269._0_16_ = v190._0_16_;
    v39._0_16_ = v189._0_16_;
    if v188 != 0 {
      v44 = v188 * 8 + 8;
      v56 = v188 + v44 + 9;
      if v56 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v187 - v44,v56,8);
      }
    }
    v15 = v185 as *mut *mut *mut *mut *mut i64;
    v209 = v185 as *mut *mut *mut *mut *mut i64;
    v11._8_8_ = &mut v185[v186 * 0xb8] as u64;
    v11._0_8_ = v19;
    __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterINtCsdUSM20XaA0S_8indexmap6BucketNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEENvMs0_B2o_B2l_9key_valueETB2S_B3o_EEB3s_(v21,&mut v15);
    v15 = v22;
    v40 = v174;
    v53 = v158;
    v68 = a0;
    v61 = v184;
    if v450 <= 1 {
      /* kuna: unstructured goto to label_101b24fc0 */ panic!("kuna: unstructured goto to label_101b24fc0");
    }
  }
  else {
// label_101b25bac:
    v8._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095da738);
    v450 = SUB168(v8._0_16_,8);
    v449 = SUB168(v8._0_16_,0);
    v54 = a0;
  }
  if 0x15 <= v450 {
    /* kuna: unstructured goto to label_101b25c04 */ panic!("kuna: unstructured goto to label_101b25c04");
  }
  __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyyNCNvB1V_30workspace_state_from_persisted0E0EB1X_(v449,v450,1,&mut v15);
// label_101b24fc0:
  loop {
    __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1k_EE9from_iterINtNtCshxvaOLs88l5_5alloc3vec3VecB3b_EEB1o_(&mut v23,v21);
    v56 = v452 * 0x5c0;
    v13 = (v451 + 0x28) as *mut u64;
    v44 = v56;
    v49 = v48;
    loop {
      v47 = v44;
      v46 = v13;
      if v47 == 0 {
        /* kuna: unstructured goto to label_101b25020 */ panic!("kuna: unstructured goto to label_101b25020");
      }
      v49 = v46[-1];
      v44 = v47 + -0x5c0;
      v13 = &mut v46[0xb8];
      if !(v49 != 1) {
        break;
      }
    }
    v49 = *v46;
    while v44 != 0 {
      if v13[-1] == 1 {
        if v49 <= *v13 {
          v49 = *v13;
        }
      }
      v13 = &mut v13[0xb8];
      v44 -= 0x5c0;
    }
// label_101b25020:
    v42 = (v49 + 1) as *mut *mut *mut *mut *mut i64;
    if v49 == 0xffffffffffffffff {
      v42 = 0xffffffffffffffff as *mut *mut *mut *mut *mut i64;
    }
    v24 = CONCAT44(v75,v74);
    v459 = v76;
    v460 = v72;
    v461 = v73;
    v462 = v76;
    v463 = v72;
    v464 = v73;
    v25 = v24;
    if v452 != 0 {
      v51 = (v451 + 1000) as *mut u64;
      loop {
        v15 = v51[0x33] as *mut *mut *mut *mut i64;
        v209 = v51[0x34] as u64;
        v11._0_16_ = *(&mut v51[0x35] as *mut [u8; 16]);
        v210._0_16_ = *(&mut v51[0x37] as *mut [u8; 16]);
        __RNvNtCsf6Ugp14WWaS_9delta_app9workspace20index_reference_rows(&mut v24,&mut v25,&mut v15,*v51,v51[1]);
        v51 = &mut v51[0xb8];
        v56 -= 0x5c0;
        if !(v56 != 0) {
          break;
        }
      }
    }
    if v52 != 0x2 as *mut *mut *mut *mut *mut i64 || v54 != core::ptr::null_mut__ { // branch-flip
      v211 = v508._0_8_;
      v212 = v508._8_8_;
      v213 = v509._0_8_;
      v214 = v509._8_8_;
      v215._0_8_ = v510;
      v215._8_8_ = v511;
      v216 = v512 as *mut u64;
      v217 = v513;
      v11._4_4_ = v504;
      v11._0_4_ = v20;
      v11[8] = v33;
      v11._9_7_ = v505;
      v210._8_8_ = v507;
      v210._0_8_ = v506;
      v15 = v52;
      v209 = v54;
      __RNvMsg_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_10StoredUser9into_user(v26,&mut v15);
      if (v469 != 0x2 && (v53 != 0xffffffffffffffff as *mut *mut *mut *mut *mut i64)) {
        __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v27,v60,v58);
        if v27 as u8 != 0x1 {
// label_101b25210:
          v58 = v34._8_8_;
          a0 = 0x1 as *mut *mut *mut *mut *mut i64;
          v52 = v498._0_8_ as *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_101b25220 */ panic!("kuna: unstructured goto to label_101b25220");
        }
        v28 = (&mut v27 as u64 | 1) as *mut *mut *mut i64;
        if dat_109a3e0f8 != 0 {
          v29 = &mut v28 as *mut *mut *mut *mut i64;
          v200 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
          v30 = 0;
          v212 = 0x107dca07a;
          v213 = 0x14;
          v215._8_8_ = &mut v29 as u64;
          v215._0_8_ = 0x109380f10;
          v15 = core::ptr::null_mut__;
          v209 = 0x107dca07a as *mut *mut *mut *mut *mut i64;
          v11._8_8_ = dat_107bba668;
          v11._0_8_ = dat_107bba660;
          v210._8_8_ = dat_107397610;
          v210._0_8_ = _crates_delta_app_src_workspace_rs_ as u64;
          v211 = dat_107397618;
          v214 = dat_107dc9f00;
          v216 = &mut v30;
          v217 = 0x1095f6280;
          __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v22,&mut v15);
          if v27 as u64 & 1 == 0 {
            /* kuna: unstructured goto to label_101b25210 */ panic!("kuna: unstructured goto to label_101b25210");
          }
        }
      }
      a0 = core::ptr::null_mut__;
    }
    else {
      a0 = core::ptr::null_mut__;
      v469 = 0x2;
    }
// label_101b25220:
    v255 = v24;
    v256 = v459;
    v257 = v460;
    v258 = v461;
    v251 = v25;
    v252 = v462;
    v253 = v463;
    v254 = v464;
    v28 = v35;
    v264 = v303;
    v265 = v304;
    v266 = v305;
    v267 = v306;
    v268 = v307;
    v209 = CONCAT71(v309,v308) as *mut *mut *mut *mut i64;
    v11._1_7_ = v310;
    v11[0] = v18;
    v11._9_7_ = v312;
    v11[8] = v311;
    v15 = v14;
    v210._9_7_ = v315;
    v210[8] = v314;
    v215._0_16_ = v320._0_16_;
    v213 = v318;
    v214 = v319;
    v211 = v316;
    v212 = v317;
    v210._0_8_ = v313 as u64;
    v221 = v326;
    v220._0_16_ = v325._0_16_;
    v218 = v323;
    v219 = v324;
    v216 = v321 as *mut u64;
    v217 = v322;
    if v42 <= v40 {
      v42 = v40;
    }
    v54 = v40;
    if v47 != 0 {
      v54 = v42;
    }
    v240 = v486;
    v241 = v487;
    v242 = v488;
    v243 = v489;
    v244 = v490;
    v238 = v484;
    v239 = v485;
    v30 = v32;
    v237 = v483;
    v29 = v473 as *mut *mut *mut *mut i64;
    v200 = v474 as *mut *const ();
    v201 = v475;
    v202 = v476;
    v203 = v477;
    v204 = v478;
    v205 = v479;
    v245 = v291;
    v246 = v292;
    v247 = v293;
    v248 = v294;
    v249 = v295;
    v250 = v296;
    v234 = v279;
    v235 = v280;
    v236 = v281;
    v231 = v288;
    v232 = v289;
    v233 = v290;
    v230 = v287;
    v228 = v285;
    v229 = v286;
    v227 = v271;
    v225 = v270._0_8_;
    v226 = v270._8_8_;
    v208 = v278;
    v206 = v276;
    v207 = v277;
    v262 = v301;
    v263 = v302;
    v259._8_8_ = v298;
    v259._0_8_ = v297;
    v260 = v299;
    v261 = v300;
    v222 = v282;
    v223 = v283;
    v224 = v284;
    v198._8_8_ = v273;
    v198._0_8_ = v272;
    v199 = v274;
    if ((v71 - 1) as u64) <= 0xfffffffffffffffd {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v71,1);
    }
    if ((v53 as i64 - 1) as u64) <= 0xfffffffffffffffd {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v53,1);
    }
    v27 = core::ptr::null_mut__;
    v498._8_8_ = 0;
    v501 = 0;
    while  {
      __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE10dying_nextCsf6Ugp14WWaS_9delta_app(&mut v25,&mut v27);
      v25 != 0
    } {
      v1 = (v25 + v463 * 0x20) as *mut i64;
      v56 = *v1;
      if v56 != -1 && v56 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[1],v56,1);
      }
    }
    v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v55 + 0x28,*(a1 as *mut u32),*((a1 as i64 + 4) as *mut u32));
    v42 = SUB168(v8._0_16_,0);
    if v42 != core::ptr::null_mut__ {
      (**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v14);
      v40 = v42;
      if CONCAT71(v309,v308) == 0x435605a6c08eab79 && v14 == 0x9663aad6b6178c99 as *mut *mut *mut *mut *mut i64 {
        /* kuna: unstructured goto to label_101b25480 */ panic!("kuna: unstructured goto to label_101b25480");
      }
    }
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dca34d,0x24,s_1095da370);
// label_101b25bf8:
    v8._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
    v450 = SUB168(v8._0_16_,8);
    v449 = SUB168(v8._0_16_,0);
    v54 = a0;
// label_101b25c04:
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace12StoredThreadENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyyNCNvB1y_30workspace_state_from_persisted0E0INtNtB2v_3vec3VecBZ_EEB1A_(v449,v450,&mut v15);
  }
// label_101b25480:
  v45 = *v42[0x106];
  *v42[0x106] = (v45 as i64 + 1) as *mut *mut *mut i64;
  if (0xffffffffffffffff as *mut *mut *mut i64) <= v45 {
    (*(SoftwareBreakpoint(1,0x101b25bd4) as *mut *const ()))(); // jump-as-call
    return;
  }
  v50 = v42[0x106];
  v34._8_8_ = v195;
  v34._0_8_ = v194;
  v498._8_8_ = v197;
  v498._0_8_ = v196;
  *((v55 + 0x568) as *mut i64) = *((v55 + 0x568) as *mut i64) + 1;
  v27 = v50;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCsf6Ugp14WWaS_9delta_app16repository_store15RepositoryStoreEB1a_(&mut v31,v55 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v32,&mut v31);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v33,&mut v31);
  v504 = ((v55 as u64) >> 0x20) as u32;
  v20 = v55 as u32;
  __RNvMs1_NtCsf6Ugp14WWaS_9delta_app16repository_storeNtB5_15RepositoryStore3new(&mut v14,v50,v34,&mut v20);
  if v506 != -1 {
    v56 = *((v506 + 8) as *mut i64);
    *((v506 + 8) as *mut i64) = v56 + -1;
    LORelease();
    if v56 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v506,0x50,8);
    }
  }
  if *((v55 + 0x148) as *mut i64) != 0 { // branch-flip
    v507 = *((*((v55 + 0x140) as *mut i64) + *((v55 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v507 = 0;
  }
  v509._8_8_ = v485;
  v509._0_8_ = v484;
  v508._8_8_ = v483;
  v508._0_8_ = v32;
  v506 = SUB168(dat_106fe7260,8);
  v505 = SUB167(dat_106fe7260,1);
  v33 = SUB161(dat_106fe7260,0);
  v20 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v55,&mut v20);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCsf6Ugp14WWaS_9delta_app16repository_store15RepositoryStoreEB19_(&mut v35,v55 + 0x28,&mut v31,&mut v14);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v55);
  v416 = *a1;
  v417 = a1[1];
  v418 = a1[2];
  v419 = a1[3];
  v420 = v69;
  v421 = v70;
  v309 = 0;
  v308 = 0;
  v312 = ((v52 as u64) >> 8) as [u8; 7];
  v311 = SUB81(v52,0);
  v310 = ((v58 as u64) >> 8) as [u8; 7];
  v18 = v58 as u8;
  v313 = v28;
  v315 = ((v264 as u64) >> 8) as [u8; 7];
  v314 = v264 as u8;
  v316 = v265;
  v317 = v266;
  v318 = v267;
  v319 = v268;
  v326 = CONCAT71(v470,v469);
  v327 = v471;
  v323 = v467;
  v324 = v468;
  v321 = v465;
  v322 = v466;
  v328 = v259._0_8_;
  v329 = v259._8_8_;
  v330 = v260;
  v331 = v261;
  v332 = v262;
  v333 = v263;
  v37 = v255;
  v334 = v256;
  v335 = v257;
  v336 = v258;
  v337 = v251;
  v338 = v252;
  v339 = v253;
  v340 = v254;
  v5._8_8_ = v73;
  v5._0_8_ = v72;
  v6._4_4_ = v75;
  v6._0_4_ = v74;
  v6._8_8_ = v76;
  v345 = v249;
  v346 = v250;
  v343 = v247;
  v344 = v248;
  v341 = v245;
  v342 = v246;
  v353 = v242;
  v354 = v243;
  v351 = v240;
  v352 = v241;
  v347 = v30;
  v348 = v237;
  v349 = v238;
  v350 = v239;
  v359 = v454;
  v360 = v455;
  v361 = v456;
  v362 = v457;
  v36 = v23;
  v356 = v451;
  v357 = v452;
  v358 = v453;
  v355 = v244;
  v363 = v458;
  v366 = v236;
  v364 = v234;
  v365 = v235;
  v367 = v231;
  v368 = v232;
  v369 = v233;
  v372 = v230;
  v370 = v228;
  v371 = v229;
  v373 = v225;
  v374 = v226;
  v375 = v227;
  v378 = v224;
  v376 = v222;
  v377 = v223;
  v379 = v15;
  v380 = v209 as *mut *mut *mut *mut i64;
  v381 = v11._0_8_;
  v382 = v11._8_8_;
  v387 = v213;
  v388 = v214;
  v389._0_16_ = v215._0_16_;
  v383 = v210._0_8_;
  v384 = v210._8_8_;
  v385 = v211;
  v386 = v212;
  v392 = v218;
  v393 = v219;
  v394._0_16_ = v220._0_16_;
  v390 = v216 as u64;
  v391 = v217;
  v395 = v221;
  v396 = v206;
  v397 = v207;
  v398 = v208;
  v399 = v64;
  v400 = v63;
  v401 = v29 as *mut *mut *mut i64;
  v402 = v200 as u64;
  v403 = v201;
  v404 = v202;
  v405 = v203;
  v406 = v204;
  v407 = v205;
  v409 = v198._0_8_;
  v410 = v198._8_8_;
  v411 = v199;
  v412 = v62;
  v422 = v35;
  v423 = v303;
  v424 = v304;
  v425 = v305;
  v414 = 2;
  v415 = 2;
  v445._0_16_ = v9._0_16_;
  v444._0_16_ = v7._0_16_;
  v446 = 0;
  v447 = 0xffffffff;
  v448 = 0;
  if v67 == 0 {
    v65 = 0;
  }
  v31 = (v67 != 0) as u64;
  v472 = 0;
  v473 = v67 as *mut *mut *mut i64;
  v474 = v66;
  v476 = 0;
  v477 = v67;
  v478 = v66;
  v14 = a0;
  v408 = v54;
  v413 = (v61 ^ 0xff) & 1;
  v426._0_16_ = v6._0_16_;
  v427._0_16_ = v5._0_16_;
  v428._0_16_ = v6._0_16_;
  v429._0_16_ = v5._0_16_;
  v430._0_16_ = v6._0_16_;
  v431._0_16_ = v5._0_16_;
  v432._0_16_ = v6._0_16_;
  v433._0_16_ = v5._0_16_;
  v434._0_16_ = v6._0_16_;
  v435._0_16_ = v5._0_16_;
  v436._0_16_ = v6._0_16_;
  v437._0_16_ = v5._0_16_;
  v438._0_16_ = v6._0_16_;
  v439._0_16_ = v5._0_16_;
  v440._0_16_ = v6._0_16_;
  v441._0_16_ = v5._0_16_;
  v442 = SUB168(v57,0);
  v443 = SUB168(v57,8);
  v475 = v31;
  v479 = v65;
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE10dying_nextCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v31);
  v56 = CONCAT44(v504,v20);
  if v56 != 0 { // branch-flip
    v12 = 0;
    loop {
      loop {
        v44 = v56 + v506 * 0x30;
        v480 = *(*((v44 + 0x170) as *mut [u8; 16]) as *mut u64);
        v481 = *((v44 + 0x178) as *mut u64);
        v482._0_16_ = *((v44 + 0x180) as *mut [u8; 16]);
        v38._0_16_ = *((v44 + 0x160) as *mut [u8; 16]);
        v1 = (v56 + v506 * 0x20) as *mut i64;
        v56 = *v1;
        if v56 == -2 {
          /* kuna: unstructured goto to label_101b25af4 */ panic!("kuna: unstructured goto to label_101b25af4");
        }
        v47 = v1[1];
        v2 = v1[2];
        v4 = *(&mut v1[3] as *mut u8);
        v39._0_16_ = v38._0_16_;
        v269._0_16_ = *((v44 + 0x170) as *mut [u8; 16]);
        v270._0_16_ = v482._0_16_;
        v44 = __RNvNtCsf6Ugp14WWaS_9delta_app9workspace23subthread_reference_mut(&mut v36,&mut v37,v38);
        if (v44 == 0 || (v56 == -1 && v4 == 2)) {
          break;
        }
        v494 = 2;
        v32 = 0xffffffffffffffff;
        v488 = 0xffffffffffffffff;
        v496 = 0;
        if v4 != 2 {
          v33 = v4 & 1;
          v504 = 0xffffffff;
          v20 = 0xffffffff;
          __RNvMs2_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_23PendingSubthreadChanges3add(&mut v32,&mut v20,v44);
        }
        if v56 != -1 {
          v504 = ((v56 as u64) >> 0x20) as u32;
          v20 = v56 as u32;
          v505 = (v47 >> 8) as [u8; 7];
          v33 = v47 as u8;
          v506 = v2;
          __RNvMs2_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_23PendingSubthreadChanges3add(&mut v32,&mut v20,v44);
        }
        v510 = v490;
        v511 = v491;
        v512 = v492;
        v513 = v493;
        v514 = CONCAT53(v497,CONCAT12(v496,CONCAT11(v495,v494)));
        v504 = ((v32 as u64) >> 0x20) as u32;
        v20 = v32 as u32;
        v505 = ((v483 as u64) >> 8) as [u8; 7];
        v33 = v483 as u8;
        v506 = v484;
        v507 = v485;
        v509._8_8_ = v489;
        v509._0_8_ = v488;
        v508._8_8_ = v487;
        v508._0_8_ = v486;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsf6Ugp14WWaS_9delta_app9workspace23PendingSubthreadChangesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1n_(&mut v27,v6,v39,&mut v20);
        if v27 != 0xfffffffffffffffe as *mut *mut *mut *mut i64 {
          if v27 != 0xffffffffffffffff as *mut *mut *mut *mut i64 {
            if v27 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34._0_8_,v27,1);
            }
            if v498._0_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v498._8_8_,v498._0_8_,1);
            }
          }
          if v499 != -1 {
            if v499 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v500,v499,1);
            }
            if v502 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v503,v502,1);
            }
          }
        }
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE10dying_nextCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v31);
        v56 = CONCAT44(v504,v20);
        if v56 == 0 {
          /* kuna: unstructured goto to label_101b25af4 */ panic!("kuna: unstructured goto to label_101b25af4");
        }
      }
      if ((v56 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v56,1);
      }
      __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE10dying_nextCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v31);
      v56 = CONCAT44(v504,v20);
      v12 = 1;
      if !(v56 != 0) {
        break;
      }
    }
  }
  else {
    v12 = 0;
  }
// label_101b25af4:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE10dying_nextCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v31);
  v56 = CONCAT44(v504,v20);
  while v56 != 0 {
    v1 = (v56 + v506 * 0x20) as *mut i64;
    v56 = *v1;
    if v56 != -1 && v56 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[1],v56,1);
    }
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE10dying_nextCsf6Ugp14WWaS_9delta_app(&mut v20,&mut v31);
    v56 = CONCAT44(v504,v20);
  }
  if v12 {
    __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace30save_pending_subthread_changes(&mut v14,v55);
  }
  __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace18rebuild_secret_set(&mut v14,v55);
  memcpy(v68,&mut v14,0x700);
  return;
}