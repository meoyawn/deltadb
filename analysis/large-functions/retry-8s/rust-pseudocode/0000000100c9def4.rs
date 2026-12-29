// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c9def4; symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow3new

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow3new(mut a0: *mut (), mut a1: *mut u64, mut a2: i64, mut a3: *mut i64) // return-dupe x2
{
  let mut v1: u32; // stack - 0x103c | stack - 0x1f0c | stack - 0x20f4 | w8
  let mut v2: u64; // stack - 0x14a0 | stack - 0x2160 | x11 | x26
  let mut v3: u64; // stack - 0x1498 | stack - 0x2158 | x11 | x23
  let mut v4: u8; // stack - 0x11c6 | stack - 0x2144 | w11 | w19
  let mut v5: u8; // w19
  let mut v6: u64; // tmp
  let mut v7: [u8; 16]; // q0 | stack - 0x13e0 | stack - 0x20a8 | stack - 0x20b0
  let mut v8: [u8; 16]; // q1 | stack - 0x13d0 | stack - 0x2098 | stack - 0x20a0
  let mut v9: [u8; 16]; // d1 | q0 | q1 | stack - 0x103c | stack - 0x1040 | stack - 0x1044 | stack - 0x1048 | stack - 0x1070
  let mut v10: [u8; 16]; // q2 | stack - 0x1030 | stack - 0x1038 | stack - 0x1060 | stack - 0x10a0 | stack - 0x1ee0 | stack - 0x90 | stack - 0x98
  let mut v11: [u8; 16]; // q1 | q4 | stack - 0x1028 | stack - 0x1608
  let mut v12: [u8; 16]; // q0 | stack - 0x1010
  let mut v13: [u8; 16]; // q0 | stack - 0x2020 | stack - 0xfd4 | stack - 0xfd8 | stack - 0xfdc | stack - 0xfe0 | x0
  let mut v14: [u8; 16]; // q1 | stack - 0xfd4 | stack - 0xfd8 | stack - 0xfdc | stack - 0xfe0
  let mut v15: [u8; 16]; // d1 | q0 | q1 | stack - 0x1090 | stack - 0xfd4 | stack - 0xfd8 | stack - 0xfdc | stack - 0xfe0
  let mut v16: [u8; 16]; // q0 | stack - 0xfd4 | stack - 0xfd8 | stack - 0xfdc | stack - 0xfe0
  let mut v17: [u8; 16]; // q1 | stack - 0x2010 | stack - 0xfc8 | stack - 0xfd0
  let mut v18: [u8; 16]; // q0 | stack - 0xfc8 | stack - 0xfd0
  let mut v19: [u8; 16]; // q2 | stack - 0xfc8 | stack - 0xfd0
  let mut v20: *mut u64; // stack - 0x15a0 | stack - 0x2178 | x11 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0xfb8 | stack - 0xfbf | stack - 0xfc0 | stack - 0xfe0 | x1:x0
  let mut v22: [u8; 16]; // q1 | stack - 0xfb8 | stack - 0xfbf | stack - 0xfc0
  let mut v23: [u8; 16]; // q0 | stack - 0x90 | stack - 0x98 | stack - 0xc0
  let mut v24: [u8; 16]; // q3 | stack - 0x1068 | stack - 0x15f8 | x1:x0
  let mut v25: u32; // stack - 0x1048 | stack - 0x1f10 | w25
  let mut v26: u32; // stack - 0x1048 | stack - 0x1f10 | stack - 0xfe0
  let mut v27: u32; // stack - 0x1044 | stack - 0x1f0c | w26
  let mut v28: u32; // stack - 0x1044 | stack - 0x1f0c | stack - 0xfdc
  let mut v29: u32; // s8 | stack - 0x1048 | stack - 0x1f10 | stack - 0xfe0
  let mut v30: u64; // d0 | d1 | stack - 0x20f0 | w2
  let mut v31: [u8; 16]; // q0 | stack - 0x1138
  let mut v32: u64; // d0 | d1 | stack - 0x2060
  let mut v33: i64; // d0 | d1 | stack - 0xa0 | stack - 0xa8 | stack - 0xfc0 | x9
  let mut v34: u32; // stack - 0x1048 | stack - 0x1f10 | stack - 0xfe0 | w25
  let mut v35: u8; // b8 | stack - 0x1f08
  let mut v36: u32; // stack - 0x1040 | stack - 0x1048 | stack - 0x1f10 | stack - 0x2110 | stack - 0xfe0 | w20 | w8
  let mut v37: u32; // s0 | stack - 0xfd8
  let mut v38: u64; // d1 | stack - 0x2000
  let mut v39: u64; // d1 | stack - 0x1fe0
  let mut v40: u64; // d1 | stack - 0x1fc0
  let mut v41: u32; // stack - 0x1040 | stack - 0x1f10 | stack - 0x2110 | w20 | w8
  let mut v42: [u8; 16]; // d0 | d1 | q0 | q1 | q2 | ram 0x106fe7028 | stack - 0x1030 | stack - 0x1038 | stack - 0x1ef0 | stack - 0x1ef8 | stack - 0x90 | stack - 0x98 | stack - 0xfb0
  let mut v43: u64; // d0 | q0 | q1 | ram 0x106fe7018 | stack - 0x13f0 | stack - 0xfc8
  let mut v44: u64; // d1 | stack - 0x1fa0
  let mut v45: u64; // d1 | stack - 0x1f80
  let mut v46: [u8; 16]; // d1 | q0 | q1 | stack - 0x1f60
  let mut v47: [u8; 16]; // q0 | stack - 0x2080 | x0
  let mut v48: [u8; 32]; // stack - 0x10d0
  let mut v49: i64; // d1 | stack - 0x10b0
  let mut v50: u64; // d1 | stack - 0x1f40
  let mut v51: i64; // d0 | q0 | q1 | ram 0x106fe7020 | stack - 0x1f00 | stack - 0xa0 | stack - 0xfb8 | x19
  let mut v52: u64; // d2 | stack - 0x11b8
  let mut v53: u64; // d1 | stack - 0x1558 | stack - 0x1fc0
  let mut v54: u64; // d1 | stack - 0x1070 | stack - 0x15e0
  let mut v55: u64; // d1 | stack - 0x1538 | stack - 0x1f80
  let mut v56: u64; // d1 | stack - 0x1450 | stack - 0x1f40
  let mut v57: u64; // d1 | stack - 0x14c0 | stack - 0x20f0
  let mut v58: [u8; 17]; // stack - 0x81
  let mut v59: bool; // tmpzr | zr
  let mut v60: i64; // stack - 0x1038 | stack - 0x1f08 | stack - 0x2118 | tmp_ldxn | x20 | x25 | x26 | x8 | x9
  let mut v61: i64; // q0 | stack - 0x1ce0 | stack - 0x1f00 | stack - 0xfd0 | tmp_ldxn | x0 | x10 | x19 | x8
  let mut v62: *mut u64; // x0 | x19 | x28 | x8
  let mut v63: *mut u64; // x0
  let mut v64: *mut [u8; 16]; // x0 | x26
  let mut v65: *mut u32; // x0 | x23 | x26
  let mut v66: *mut (); // x0 | x19
  let mut v67: u64; // x12 | x8
  let mut v68: *mut i64; // x0 | x19 | x25 | x9
  let mut v69: u64; // x9
  let mut v70: i64; // stack - 0x1618 | stack - 0x1648 | stack - 0x1c70 | stack - 0x1cd8 | tmp_ldxn | x1 | x10 | x27 | x8
  let mut v71: u64; // x11
  let mut v72: i64; // x13
  let mut v73: *mut u64; // stack - 0x15a0 | stack - 0x1610 | stack - 0x2120 | x20 | x25
  let mut v74: i64; // stack - 0x1048 | stack - 0x1f10 | stack - 0xfe0 | x22
  let mut v75: u32; // s0 | s8 | stack - 0x1040 | stack - 0x1f10 | stack - 0x2110 | w20 | w8
  let mut v76: f32; // s0 | s1 | s8 | w8 | w9
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d2 | q0 | q2 | stack - 0x2110 | stack - 0xfe0 | x1:x0
  let mut v79: u8; // b8 | stack - 0x16a0 | stack - 0x1f08 | stack - 0xfc0 | w26
  let mut v80: f32; // s0 | s1 | s8 | w8 | w9
  let mut v81: [u8; 7]; // d8 | stack - 0x1f07 | stack - 0xfbf
  let mut v82: u64; // d0 | stack - 0x2110
  let mut v83: u64; // q0 | stack - 0x2108
  let mut v84: u64; // q0 | q1 | stack - 0x20e8
  let mut v85: u64; // d1 | d2 | stack - 0x20e0
  let mut v86: u64; // q1 | q2 | stack - 0x20d8
  let mut v87: u64; // d0 | d1 | stack - 0x20d0
  let mut v88: u64; // q0 | q1 | stack - 0x20c8
  let mut v89: u64; // d1 | d2 | stack - 0x20c0
  let mut v90: u64; // q1 | q2 | stack - 0x20b8
  let mut v91: u64; // d0 | stack - 0x20b0
  let mut v92: u64; // q0 | stack - 0x20a8
  let mut v93: u64; // d1 | stack - 0x20a0
  let mut v94: u64; // q1 | stack - 0x2098
  let mut v95: u64; // stack - 0x2090 | x8 | x9
  let mut v96: [u8; 16]; // q1 | stack - 0x2070
  let mut v97: u64; // q0 | q1 | stack - 0x2058
  let mut v98: [u8; 16]; // d2 | q1 | q2 | stack - 0x2050
  let mut v99: [u8; 16]; // d1 | q0 | q1 | stack - 0x2040
  let mut v100: u64; // stack - 0x2030 | x12 | x8
  let mut v101: u64; // q1 | stack - 0x1ff8
  let mut v102: u64; // d2 | stack - 0x1ff0
  let mut v103: u64; // q2 | stack - 0x1fe8
  let mut v104: u64; // q1 | stack - 0x1fd8
  let mut v105: [u8; 16]; // q2 | stack - 0x1fd0
  let mut v106: u64; // q1 | stack - 0x1fb8
  let mut v107: u64; // d2 | stack - 0x1fb0
  let mut v108: u64; // q2 | stack - 0x1fa8
  let mut v109: u64; // q1 | stack - 0x1f98
  let mut v110: u64; // d2 | stack - 0x1f90
  let mut v111: u64; // q2 | stack - 0x1f88
  let mut v112: u64; // q1 | stack - 0x1f78
  let mut v113: u64; // d2 | stack - 0x1f70
  let mut v114: u64; // q2 | stack - 0x1f68
  let mut v115: [u8; 16]; // d2 | q1 | q2 | stack - 0x1f50
  let mut v116: u64; // q1 | stack - 0x1f38
  let mut v117: u64; // d2 | stack - 0x1f30
  let mut v118: u64; // q2 | stack - 0x1f28
  let mut v119: [u8; 7]; // stack - 0x1f20
  let mut v120: u8; // stack - 0x1f08 | stack - 0x1f19
  let mut v121: [u8; 7]; // stack - 0x1f07 | stack - 0x1f18
  let mut v122: u32; // stack - 0x103c | stack - 0x1044 | stack - 0x1f0c | stack - 0x20f4 | stack - 0xfdc | w8
  let mut v123: [u8; 7]; // d8 | stack - 0x1f07
  let mut v124: i64; // stack - 0x1f00 | x0 | x19
  let mut v125: u64; // d0 | stack - 0x1ef8
  let mut v126: i64; // d1 | stack - 0x1070 | stack - 0x10b0 | stack - 0x1ef0 | stack - 0xa8
  let mut v127: i64; // q1 | stack - 0x1068 | stack - 0x10a8 | stack - 0x1ee8 | stack - 0xa0
  let mut v128: u64; // stack - 0x1ed0
  let mut v129: u64; // stack - 0x1eb8
  let mut v130: u64; // stack - 0x1ea0
  let mut v131: u64; // stack - 0x1e88
  let mut v132: u64; // stack - 0x1e70
  let mut v133: u64; // stack - 0x1e58
  let mut v134: u64; // stack - 0x1e40
  let mut v135: u64; // stack - 0x1e28
  let mut v136: u64; // stack - 0x1e10
  let mut v137: u64; // stack - 0x1df8
  let mut v138: u64; // stack - 0x1de0
  let mut v139: u64; // stack - 0x1d90
  let mut v140: u64; // stack - 0x1d58
  let mut v141: u64; // stack - 0x1d38
  let mut v142: u64; // stack - 0x1d18
  let mut v143: u64; // stack - 0x1d10
  let mut v144: u64; // stack - 0x1d08
  let mut v145: u64; // d1 | ram 0x109547ce0 | stack - 0x1d00
  let mut v146: u64; // q1 | ram 0x109547ce8 | stack - 0x1cf8
  let mut v147: u64; // d2 | ram 0x109547cf0 | stack - 0x1cf0
  let mut v148: u64; // q2 | ram 0x109547cf8 | stack - 0x1ce8
  let mut v149: i64; // stack - 0x1ce0 | x0 | x19
  let mut v150: i64; // stack - 0x1618 | stack - 0x1648 | stack - 0x1c70 | stack - 0x1cd8 | x1 | x27
  let mut v151: u64; // stack - 0x1cd0
  let mut v152: u64; // stack - 0x1cc8
  let mut v153: u64; // stack - 0x1cc0
  let mut v154: u64; // stack - 0x1cb8
  let mut v155: u64; // stack - 0x1cb0
  let mut v156: u64; // stack - 0x1ca8
  let mut v157: u64; // stack - 0x1ca0
  let mut v158: u64; // d1 | ram 0x109547ce0 | stack - 0x1c98
  let mut v159: u64; // q1 | ram 0x109547ce8 | stack - 0x1c90
  let mut v160: u64; // d2 | ram 0x109547cf0 | stack - 0x1c88
  let mut v161: u64; // q2 | ram 0x109547cf8 | stack - 0x1c80
  let mut v162: i64; // stack - 0x1c78 | stack - 0x2120 | x11 | x8
  let mut v163: i64; // stack - 0x1618 | stack - 0x1648 | stack - 0x1c70 | stack - 0x1cd8 | x1 | x27
  let mut v164: u64; // stack - 0x1c68
  let mut v165: u64; // stack - 0x1c60
  let mut v166: u64; // stack - 0x1c58
  let mut v167: u64; // stack - 0x1c50
  let mut v168: u64; // stack - 0x1c48
  let mut v169: u64; // stack - 0x1c40
  let mut v170: u64; // stack - 0x1c38
  let mut v171: u64; // stack - 0x1c30
  let mut v172: u64; // stack - 0x1c28
  let mut v173: u64; // stack - 0x1c20
  let mut v174: u64; // stack - 0x1c18
  let mut v175: u64; // stack - 0x1c10
  let mut v176: u64; // stack - 0x1c08
  let mut v177: u64; // stack - 0x1c00
  let mut v178: u64; // stack - 0x1bf8
  let mut v179: u64; // stack - 0x1bf0
  let mut v180: u64; // stack - 0x1be8
  let mut v181: u64; // stack - 0x1be0
  let mut v182: u64; // stack - 0x1bd8
  let mut v183: u64; // stack - 0x1bd0
  let mut v184: u64; // stack - 0x1bc8
  let mut v185: u32; // stack - 0x1b90
  let mut v186: u64; // d1 | stack - 0x1b88
  let mut v187: u64; // q1 | stack - 0x1b80
  let mut v188: i64; // d2 | stack - 0x1038 | stack - 0x1b78
  let mut v189: u64; // q2 | stack - 0x1030 | stack - 0x1b70
  let mut v190: u8; // stack - 0x1b60
  let mut v191: u8; // stack - 0x1b08
  let mut v192: u8; // stack - 0x1ab8
  let mut v193: u8; // stack - 0x1a58
  let mut v194: u8; // stack - 0x1928
  let mut v195: u8; // stack - 0x18e8
  let mut v196: u8; // stack - 0x18a8
  let mut v197: u8; // stack - 0x1888
  let mut v198: u8; // stack - 0x1868
  let mut v199: u8; // stack - 0x1848
  let mut v200: u8; // stack - 0x1828
  let mut v201: u8; // stack - 0x1808
  let mut v202: u8; // stack - 0x17e8
  let mut v203: u8; // stack - 0x17c8
  let mut v204: u8; // stack - 0x17a8
  let mut v205: u8; // stack - 0x1788
  let mut v206: u8; // stack - 0x1730
  let mut v207: u8; // stack - 0x16c7
  let mut v208: u8; // stack - 0x16c0
  let mut v209: u8; // stack - 0x16b0
  let mut v210: u8; // stack - 0x16a0 | w26
  let mut v211: [u8; 7]; // stack - 0x169f | stack - 0x1f20
  let mut v212: u8; // stack - 0x1698 | stack - 0x1f19
  let mut v213: [u8; 7]; // stack - 0x1697 | stack - 0x1f18
  let mut v214: u8; // stack - 0x1690
  let mut v215: u8; // stack - 0x1680
  let mut v216: u64; // d1 | ram 0x109547ce0 | stack - 0x1670
  let mut v217: u64; // q1 | ram 0x109547ce8 | stack - 0x1668
  let mut v218: u64; // d2 | ram 0x109547cf0 | stack - 0x1660
  let mut v219: u64; // q2 | ram 0x109547cf8 | stack - 0x1658
  let mut v220: i64; // stack - 0x1650 | x21
  let mut v221: i64; // stack - 0x1618 | stack - 0x1648 | stack - 0x1c70 | stack - 0x1cd8 | x1 | x27
  let mut v222: u64; // d1 | ram 0x109547ce0 | stack - 0x1640
  let mut v223: u64; // q1 | ram 0x109547ce8 | stack - 0x1638
  let mut v224: u64; // d2 | ram 0x109547cf0 | stack - 0x1630
  let mut v225: u64; // q2 | ram 0x109547cf8 | stack - 0x1628
  let mut v226: i64; // stack - 0x1620 | x23
  let mut v227: i64; // stack - 0x1618 | stack - 0x1648 | stack - 0x1c70 | stack - 0x1cd8 | x1 | x27
  let mut v228: *mut u64; // stack - 0x1610 | stack - 0x2120 | x20 | x25
  let mut v229: [u8; 16]; // q4 | stack - 0x1608
  let mut v230: [u8; 16]; // q3 | stack - 0x15f8
  let mut v231: *mut u64; // stack - 0x15e8 | x0 | x28
  let mut v232: u64; // q1 | stack - 0x1068 | stack - 0x15d8
  let mut v233: u64; // d2 | stack - 0x1060 | stack - 0x15d0
  let mut v234: u64; // q2 | stack - 0x1058 | stack - 0x15c8
  let mut v235: i64; // d1 | stack - 0x15c0 | stack - 0xa8
  let mut v236: i64; // q1 | stack - 0x15b8 | stack - 0xa0
  let mut v237: i64; // d2 | stack - 0x15b0 | stack - 0x98
  let mut v238: i64; // q2 | stack - 0x15a8 | stack - 0x90
  let mut v239: *mut u64; // stack - 0x15a0 | stack - 0x2178 | x11 | x20 | x8
  let mut v240: u64; // d1 | stack - 0x1090 | stack - 0x1598
  let mut v241: u64; // q1 | stack - 0x1088 | stack - 0x1590
  let mut v242: u64; // d2 | stack - 0x1080 | stack - 0x1588
  let mut v243: u64; // q2 | stack - 0x1078 | stack - 0x1580
  let mut v244: u64; // d1 | stack - 0x1578 | stack - 0x2000
  let mut v245: u64; // q1 | stack - 0x1570 | stack - 0x1ff8
  let mut v246: u64; // d2 | stack - 0x1568 | stack - 0x1ff0
  let mut v247: u64; // q2 | stack - 0x1560 | stack - 0x1fe8
  let mut v248: u64; // q1 | stack - 0x1550 | stack - 0x1fb8
  let mut v249: u64; // d2 | stack - 0x1548 | stack - 0x1fb0
  let mut v250: u64; // q2 | stack - 0x1540 | stack - 0x1fa8
  let mut v251: u64; // q1 | stack - 0x1530 | stack - 0x1f78
  let mut v252: u64; // d2 | stack - 0x1528 | stack - 0x1f70
  let mut v253: u64; // q2 | stack - 0x1520 | stack - 0x1f68
  let mut v254: u64; // d1 | stack - 0x1518 | stack - 0x1fa0
  let mut v255: u64; // q1 | stack - 0x1510 | stack - 0x1f98
  let mut v256: u64; // d2 | stack - 0x1508 | stack - 0x1f90
  let mut v257: u64; // q2 | stack - 0x1500 | stack - 0x1f88
  let mut v258: u64; // d1 | stack - 0x14f8 | stack - 0x2060
  let mut v259: u64; // q1 | stack - 0x14f0 | stack - 0x2058
  let mut v260: u64; // d2 | stack - 0x14e8 | stack - 0x2050
  let mut v261: u64; // q2 | stack - 0x14e0 | stack - 0x2048
  let mut v262: u64; // d1 | stack - 0x14d8 | stack - 0x2040
  let mut v263: u64; // q1 | stack - 0x14d0 | stack - 0x2038
  let mut v264: u64; // stack - 0x14c8 | stack - 0x2030 | x12
  let mut v265: u64; // q1 | stack - 0x14b8 | stack - 0x20e8
  let mut v266: u64; // d2 | stack - 0x14b0 | stack - 0x20e0
  let mut v267: u64; // q2 | stack - 0x14a8 | stack - 0x20d8
  let mut v268: u64; // stack - 0x14a0 | stack - 0x2160 | x11 | x26
  let mut v269: u64; // stack - 0x1498 | stack - 0x2158 | x11 | x23
  let mut v270: u64; // d1 | stack - 0x1490 | stack - 0x20d0
  let mut v271: u64; // q1 | stack - 0x1488 | stack - 0x20c8
  let mut v272: u64; // d2 | stack - 0x1480 | stack - 0x20c0
  let mut v273: u64; // q2 | stack - 0x1478 | stack - 0x20b8
  let mut v274: u64; // d1 | stack - 0x1470 | stack - 0x1f60
  let mut v275: u64; // q1 | stack - 0x1468 | stack - 0x1f58
  let mut v276: u64; // d2 | stack - 0x1460 | stack - 0x1f50
  let mut v277: u64; // q2 | stack - 0x1458 | stack - 0x1f48
  let mut v278: u64; // q1 | stack - 0x1448 | stack - 0x1f38
  let mut v279: u64; // d2 | stack - 0x1440 | stack - 0x1f30
  let mut v280: u64; // q2 | stack - 0x1438 | stack - 0x1f28
  let mut v281: *mut [u8; 16]; // stack - 0x1430 | x0 | x26
  let mut v282: u64; // d1 | stack - 0x1428 | stack - 0x1fe0
  let mut v283: u64; // q1 | stack - 0x1420 | stack - 0x1fd8
  let mut v284: [u8; 16]; // q2 | stack - 0x1418 | stack - 0x1fd0
  let mut v285: u64; // d0 | stack - 0x1408 | stack - 0xfe0
  let mut v286: u64; // q0 | stack - 0x1400 | stack - 0xfd8
  let mut v287: i64; // d1 | stack - 0x13f8 | stack - 0xfd0
  let mut v288: u64; // q1 | stack - 0x13f0 | stack - 0xfc8
  let mut v289: u64; // stack - 0x13e8 | stack - 0xfc0 | x11 | x8
  let mut v290: u64; // stack - 0x13c0 | stack - 0x2090 | x9
  let mut v291: u64; // stack - 0x13b8
  let mut v292: u64; // stack - 0x13b0
  let mut v293: u32; // stack - 0x13a8
  let mut v294: u64; // stack - 0x1388 | stack - 0x2168 | x0 | x11
  let mut v295: u64; // stack - 0x1380 | stack - 0x2170 | x1 | x11
  let mut v296: u32; // stack - 0x1378
  let mut v297: u32; // stack - 0x1358
  let mut v298: u32; // stack - 0x1338
  let mut v299: u32; // stack - 0x1318
  let mut v300: u32; // stack - 0x12f8
  let mut v301: u32; // stack - 0x12d8
  let mut v302: u32; // stack - 0x12b8
  let mut v303: u32; // stack - 0x1298
  let mut v304: u32; // stack - 0x1278
  let mut v305: u32; // stack - 0x1258
  let mut v306: u32; // stack - 0x1238
  let mut v307: u32; // stack - 0x1218
  let mut v308: u32; // stack - 0x11f8
  let mut v309: u32; // stack - 0x11d8
  let mut v310: u8; // stack - 0x11d0
  let mut v311: f32; // s8 | stack - 0x11cc
  let mut v312: u16; // stack - 0x11c8
  let mut v313: u8; // stack - 0x11c6 | stack - 0x2144 | w11 | w19
  let mut v314: u64; // d1 | ram 0x10780c240 | stack - 0x11c5
  let mut v315: u64; // q2 | stack - 0x11b0
  let mut v316: [u8; 16]; // q3 | stack - 0x11a8
  let mut v317: [u8; 16]; // q0 | stack - 0x1198
  let mut v318: [u8; 16]; // q2 | stack - 0x1188
  let mut v319: [u8; 16]; // q1 | stack - 0x1178
  let mut v320: u64; // d2 | stack - 0x1168
  let mut v321: u64; // q2 | stack - 0x1160
  let mut v322: u64; // d3 | stack - 0x1158
  let mut v323: u64; // q3 | stack - 0x1150
  let mut v324: [u8; 16]; // q4 | stack - 0x1148
  let mut v325: [u8; 16]; // q2 | stack - 0x1128
  let mut v326: [u8; 16]; // q1 | stack - 0x1118
  let mut v327: u64; // d0 | stack - 0x1108
  let mut v328: u64; // q0 | stack - 0x1100
  let mut v329: u64; // d0 | stack - 0x10f8
  let mut v330: u64; // q0 | stack - 0x10f0
  let mut v331: u64; // d2 | stack - 0x10e8
  let mut v332: u64; // q2 | stack - 0x10e0
  let mut v333: u64; // stack - 0x10d8 | x8
  let mut v334: i64; // q1 | stack - 0x10a8
  let mut v335: [u8; 16]; // q2 | stack - 0x10a0
  let mut v336: [u8; 16]; // d2 | q1 | q2 | stack - 0x1080 | stack - 0xfc8 | stack - 0xfd0
  let mut v337: [u8; 16]; // d2 | q1 | q2 | stack - 0x1030 | stack - 0x1038 | stack - 0x1060
  let mut v338: u32; // stack - 0x1044 | stack - 0x1f0c | stack - 0xfdc | w26
  let mut v339: u32; // stack - 0x103c | stack - 0x1f0c | stack - 0x20f4 | w8
  let mut v340: i64; // d1 | d2 | stack - 0x1038 | stack - 0x1f08 | stack - 0x2118 | x0 | x25 | x26 | x8
  let mut v341: u64; // q1 | q2 | stack - 0x1030
  let mut v342: u64; // stack - 0x1028
  let mut v343: *mut u8; // stack - 0x1020 | x8
  let mut v344: *mut u64; // stack - 0x1018 | x20
  let mut v345: i64; // stack - 0x1010 | stack - 0x2188 | x1 | x24 | x27
  let mut v346: u64; // d0 | stack - 0x1008
  let mut v347: u64; // q0 | stack - 0x1000
  let mut v348: u64; // d1 | stack - 0xff8
  let mut v349: u64; // q1 | stack - 0xff0
  let mut v350: u64; // stack - 0xfe8 | x9
  let mut v351: u32; // s8 | stack - 0x1044 | stack - 0x1f0c | stack - 0xfdc
  let mut v352: u32; // s0 | stack - 0xfd4
  let mut v353: i64; // d0 | d1 | ram 0x106fe7010 | stack - 0x13f8 | stack - 0xfd0 | x0 | x10
  let mut v354: u8; // b8 | stack - 0xfc0
  let mut v355: [u8; 7]; // d8 | stack - 0xfbf
  let mut v356: u64; // d0 | stack - 0xfa0 | x8
  let mut v357: u64; // d0 | q0 | ram 0x10780c248 | stack - 0xf98
  let mut v358: u64; // d2 | stack - 0xf90
  let mut v359: u64; // q2 | stack - 0xf88
  let mut v360: *mut u32; // stack - 0xf80 | x8
  let mut v361: u64; // stack - 0xf78
  let mut v362: i64; // d0 | stack - 0xa8 | stack - 0xd0
  let mut v363: i64; // q0 | stack - 0xa0 | stack - 0xc8
  let mut v364: i64; // q0 | q1 | stack - 0xa0 | stack - 0xa8 | x9
  let mut v365: i64; // d2 | stack - 0x98 | x8
  let mut v366: i64; // q2 | stack - 0x90 | x10
  
  v24._8_8_ = 0;
  v24._0_8_ = v9._8_8_;
  v9._0_16_ = v24._0_16_ << 0x40;
  v73 = *a1 as *mut u64;
  v11._0_16_ = *(&mut a1[9] as *mut [u8; 16]);
  v24._0_16_ = *(&mut a1[0xb] as *mut [u8; 16]);
  v30 = a1[0xd];
  v84 = a1[0xe];
  v85 = a1[0xf];
  v86 = a1[0x10];
  v2 = a1[0x11];
  v3 = a1[0x12];
  v87 = a1[0x13];
  v88 = a1[0x14];
  v89 = a1[0x15];
  v90 = a1[0x16];
  v91 = a1[0x22];
  v92 = a1[0x23];
  v93 = a1[0x24];
  v94 = a1[0x25];
  v95 = a1[0x26];
  v47._0_16_ = *(&mut a1[1] as *mut [u8; 16]);
  v96._0_16_ = *(&mut a1[3] as *mut [u8; 16]);
  v4 = *(&mut a1[0x27] as *mut u8);
  v74 = *a3;
  v75 = __RNvCse8sEpx4w0MC_14delta_settings14code_font_size(v74);
  v37 = __RNvCse8sEpx4w0MC_14delta_settings12ui_font_size(v74);
  v29 = v75;
  v351 = v75;
  v352 = v37;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCsNfHbTgLyfQ_16buffer_font_size22AdjustedBufferFontSizeECs8hsSsqM5tuH_9delta_app(v74,&mut v29);
  v78._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMse_BV_BT_3new0EBV_(a3,&mut v30);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
  v78._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE9subscribeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNtB1J_17CloudSessionEventNCNvMse_BV_BT_3news_0EBV_(a3,&mut v30);
  __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
  v67 = v73[2];
  v68 = *((v67 + 0x2f0) as *mut *mut i64);
  v60 = *v68;
  *v68 = v60 + 1;
  if v60 < 0 {
    (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v78._0_16_ = *((v67 + 0x2f0) as *mut [u8; 16]);
  v75 = *(&mut a3[1] as *mut u32);
  v1 = *((a3 as i64 + 0xc) as *mut u32);
  v60 = a3[2];
  if (v60 != -1 && (v61 = *((v60 + 8) as *mut i64), *((v60 + 8) as *mut i64) = v61 + 1, v61 < 0)) {
    (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
    return;
  }
  v21._0_16_ = *((a2 + 0x1a20) as *mut [u8; 16]);
  v352 = SUB164(v21._0_16_,0xc);
  v37 = SUB164(v21._0_16_,8);
  v351 = SUB164(v21._0_16_,4);
  v29 = SUB164(v21._0_16_,0);
  v43 = SUB168(*((a2 + 0x1a30) as *mut [u8; 16]),8);
  v353 = SUB168(*((a2 + 0x1a30) as *mut [u8; 16]),0);
  v355 = ((*((a2 + 0x1a40) as *mut u64) as u64) >> 8) as [u8; 7];
  v354 = *((a2 + 0x1a40) as *mut u64) as u8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v31,v74,0x109552ad8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x288,8) as *mut u64;
  if v62 != core::ptr::null_mut__ { // branch-flip
    *v62 = CONCAT44(v351,v29);
    v62[1] = CONCAT44(v352,v37);
    v62[2] = v353;
    v62[3] = v43;
    v82 = SUB168(v78._0_16_,0);
    v83 = SUB168(v78._0_16_,8);
    v62[5] = v82;
    v62[6] = v83;
    v61 = a3[4];
    v62[9] = a3[3];
    v62[10] = v61;
    v62[0x11] = v327;
    v62[0x12] = v328;
    v62[0x13] = v329;
    v62[0x14] = v330;
    v62[0x15] = v331;
    v62[0x16] = v332;
    *(&mut v62[0xb] as *mut [u8; 16]) = v31._0_16_;
    v62[4] = CONCAT71(v355,v354);
    *(&mut v62[7] as *mut u32) = v75;
    *((v62 as i64 + 0x3c) as *mut u32) = v1;
    v62[8] = v60;
    v62[0x17] = v333;
    *(&mut v62[0xd] as *mut [u8; 16]) = v325._0_16_;
    *(&mut v62[0xf] as *mut [u8; 16]) = v326._0_16_;
    *(&mut v62[0x50] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v63 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v63 == core::ptr::null_mut__ {
// label_100c9f7e4:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      /* kuna: unstructured goto to label_100c9f7f0 */ panic!("kuna: unstructured goto to label_100c9f7f0");
    }
    *v63 = v62 as u64;
    v63[1] = 0x109547c00;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v29,v74 + 0x298,v63,0x109547000,0x109552ad8);
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&mut v29);
    v32 = a1[0x1b];
    v97 = a1[0x1c];
    v98._0_16_ = *(&mut a1[0x1d] as *mut [u8; 16]);
    v99._0_16_ = *(&mut a1[0x1f] as *mut [u8; 16]);
    v100 = a1[0x21];
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,&mut v32);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCsf6Ugp14WWaS_9delta_app11auto_update17GlobalAutoUpdaterECs8hsSsqM5tuH_9delta_app(v74,&mut v29);
    v78._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE9subscribeNtNtCsf6Ugp14WWaS_9delta_app11auto_update11AutoUpdaterNtCs5yj3heXl1W2_12delta_common11ErrorReportNCNvMse_BV_BT_3news1_0EBV_(a3,&mut v32);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCs5yj3heXl1W2_12delta_common14network_status19GlobalNetworkStatusECs8hsSsqM5tuH_9delta_app(v74,&mut a1[0x17]);
    v27 = v122;
    v25 = v36;
    v36 = v74 as u32;
    v26 = v36;
    v122 = ((v74 as u64) >> 0x20) as u32;
    v28 = v122;
    if *((v74 + 0x408) as *mut i64) != 0 {
      v61 = 0;
      v69 = *((v74 + 0x3f8) as *mut u64);
      v70 = *((v74 + 0x3f0) as *mut i64);
      v21._0_16_ = ZEXT816(0x6464646464646464);
      v71 = v69 & 0xc8e34b7b0e18f0f8;
      v78._0_8_ = *((v70 + v71) as *mut u64);
      v78._8_8_ = 0;
      v67 = CONCAT17(-((v78._0_8_ >> 0x38) as u8 == SUB161(v21._0_16_,7)),CONCAT16(-((v78._0_8_ >> 0x30) as u8 == SUB161(v21._0_16_,6)),CONCAT15(-((v78._0_8_ >> 0x28) as u8 == SUB161(v21._0_16_,5)),CONCAT14(-((v78._0_8_ >> 0x20) as u8 == SUB161(v21._0_16_,4)),CONCAT13(-((v78._0_8_ >> 0x18) as u8 == SUB161(v21._0_16_,3)),CONCAT12(-((v78._0_8_ >> 0x10) as u8 == SUB161(v21._0_16_,2)),CONCAT11(-((v78._0_8_ >> 8) as u8 == SUB161(v21._0_16_,1)),-(v78._0_8_ as u8 == SUB161(v21._0_16_,0))))))))) & 0x8080808080808080;
// label_100c9e1d4:
      if v67 != 0 {
        v6 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
        v72 = v70 + (v71 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v69) * -0x20;
        if *((v72 + -0x18) as *mut i64) == -0x371cb484f1e70f08 && *((v72 + -0x20) as *mut i64) == 0x113603be14d2715f {
          v36 = v25;
          v122 = v27;
          (**((*((v72 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v29,*((v72 + -0x10) as *mut u64));
          if CONCAT44(v352,v37) == -0x371cb484f1e70f08 && CONCAT44(v351,v29) == 0x113603be14d2715f {
            /* kuna: unstructured goto to label_100c9e360 */ panic!("kuna: unstructured goto to label_100c9e360");
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
          /* kuna: unstructured goto to label_100c9e300 */ panic!("kuna: unstructured goto to label_100c9e300");
        }
        v67 = v67 - 1 & v67;
        /* kuna: unstructured goto to label_100c9e1d4 */ panic!("kuna: unstructured goto to label_100c9e1d4");
      }
      if NEON_umaxv(CONCAT17(-(SUB161(v78._0_16_,7) == 0xff),CONCAT16(-(SUB161(v78._0_16_,6) == 0xff),CONCAT15(-(SUB161(v78._0_16_,5) == 0xff),CONCAT14(-(SUB161(v78._0_16_,4) == 0xff),CONCAT13(-(SUB161(v78._0_16_,3) == 0xff),CONCAT12(-(SUB161(v78._0_16_,2) == 0xff),CONCAT11(-(SUB161(v78._0_16_,1) == 0xff),-(SUB161(v78._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v61 += 8;
        v71 = v71 + v61 & v69;
        v78._0_8_ = *((v70 + v71) as *mut u64);
        v78._8_8_ = 0;
        v67 = CONCAT17(-((v78._0_8_ >> 0x38) as u8 == SUB161(v21._0_16_,7)),CONCAT16(-((v78._0_8_ >> 0x30) as u8 == SUB161(v21._0_16_,6)),CONCAT15(-((v78._0_8_ >> 0x28) as u8 == SUB161(v21._0_16_,5)),CONCAT14(-((v78._0_8_ >> 0x20) as u8 == SUB161(v21._0_16_,4)),CONCAT13(-((v78._0_8_ >> 0x18) as u8 == SUB161(v21._0_16_,3)),CONCAT12(-((v78._0_8_ >> 0x10) as u8 == SUB161(v21._0_16_,2)),CONCAT11(-((v78._0_8_ >> 8) as u8 == SUB161(v21._0_16_,1)),-(v78._0_8_ as u8 == SUB161(v21._0_16_,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_100c9e1d4 */ panic!("kuna: unstructured goto to label_100c9e1d4");
      }
    }
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8IpwkmZUuEM_11thread_view20background_terminals19BackgroundTerminalsECs8hsSsqM5tuH_9delta_app(&mut v33,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut v33);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v35,&mut v33);
    __RNvMs_NtCs8IpwkmZUuEM_11thread_view20background_terminalsNtB4_19BackgroundTerminals3new(&mut v29);
    if v124 != -1 {
      v61 = *((v124 + 8) as *mut i64);
      *((v124 + 8) as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v125 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
// label_100c9e300:
      v125 = 0;
    }
    v126 = CONCAT44(v338,v34);
    v127 = CONCAT44(v339,v41);
    v10._8_8_ = v341;
    v10._0_8_ = v340;
    v124 = SUB168(dat_107805ef0,8);
    v123 = SUB167(dat_107805ef0,1);
    v35 = SUB161(dat_107805ef0,0);
    v36 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v36);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8IpwkmZUuEM_11thread_view20background_terminals19BackgroundTerminalsECs8hsSsqM5tuH_9delta_app(&mut v36,v74 + 0x28,&mut v33,&mut v29);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCs8IpwkmZUuEM_11thread_view20background_terminals25GlobalBackgroundTerminalsECs8hsSsqM5tuH_9delta_app(v74,&mut v36);
// label_100c9e360:
    v78._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v74 + 0x28,v47._0_4_,v47._4_4_);
    if (SUB168(v78._0_16_,0) == 0 || ((**((SUB168(v78._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v29), CONCAT44(v352,v37) != 0xc9d60661509f9b0 || CONCAT44(v351,v29) != -0x7d03343d044ebdfb)) {
      /* kuna: unstructured goto to label_100c9f878 */ panic!("kuna: unstructured goto to label_100c9f878");
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,SUB168(v78._0_16_,0) + 0x570);
    v13._4_4_ = v351;
    v13._0_4_ = v29;
    v13._8_4_ = v37;
    v13._12_4_ = v352;
    v17._8_8_ = v43;
    v17._0_8_ = v353;
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCsf6Ugp14WWaS_9delta_app11auto_update12VersionStripECs8hsSsqM5tuH_9delta_app(v9,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v9);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v37,v9);
    v29 = v26;
    v351 = v28;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v36,&mut v32);
    __RNvMs6_NtCsf6Ugp14WWaS_9delta_app11auto_updateNtB5_12VersionStrip3new(&mut v33,&mut v36,&mut v29);
    if v353 != -1 {
      v61 = *((v353 + 8) as *mut i64);
      *((v353 + 8) as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v353,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v43 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v43 = 0;
    }
    v51 = CONCAT44(v339,v41);
    v42._8_8_ = v341;
    v42._0_8_ = v340;
    v355 = (CONCAT44(v338,v34) >> 8) as [u8; 7];
    v354 = v34 as u8;
    v353 = SUB168(dat_107805fa0,8);
    v352 = SUB164(dat_107805fa0,4);
    v37 = SUB164(dat_107805fa0,0);
    v29 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v29);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCsf6Ugp14WWaS_9delta_app11auto_update12VersionStripECs8hsSsqM5tuH_9delta_app(&mut v38,v74 + 0x28,v9,&mut v33);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    v78._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE7observeNtNtCsf6Ugp14WWaS_9delta_app11auto_update12VersionStripNCNvMse_BV_BT_3news4_0EBV_(a3,&mut v38);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs8hsSsqM5tuH_9delta_app33ConnectionStatusToastUpdateActionEB18_(v15,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v15);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v35,v15);
    v36 = v26;
    v122 = v28;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut v32);
    v27 = v338;
    v25 = v34;
    v61 = v124;
    if (v124 != -1 && (v70 = *((v124 + 8) as *mut i64), *((v124 + 8) as *mut i64) = v70 + 1, v70 < 0)) {
      (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
      return;
    }
    v79 = v35;
    v81 = v123;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v29,&mut v34);
    v355 = v81;
    v354 = v79;
    v51 = v61;
    v42._8_8_ = v126;
    v42._0_8_ = v125;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
    if v62 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c9f7fc */ panic!("kuna: unstructured goto to label_100c9f7fc");
    }
    *v62 = CONCAT44(v351,v29);
    v62[1] = CONCAT44(v352,v37);
    v62[2] = v353;
    v62[3] = v43;
    v21._1_7_ = v355;
    v21[0] = v354;
    v21._8_8_ = v51;
    *(&mut v62[4] as *mut [u8; 16]) = v21._0_16_;
    *(&mut v62[6] as *mut [u8; 16]) = v42._0_16_;
    v78._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(v74,v25,v27,v62,0x109555338);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
    v9._4_4_ = v338;
    v9._0_4_ = v34;
    v9._8_4_ = v41;
    v9._12_4_ = v339;
    v337._8_8_ = v341;
    v337._0_8_ = v340;
    if v61 != -1 {
      v70 = *((v61 + 8) as *mut i64);
      *((v61 + 8) as *mut i64) = v70 + -1;
      LORelease();
      if v70 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v43 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v43 = 0;
    }
    v42._8_8_ = v366;
    v42._0_8_ = v365;
    v355 = ((v33 as u64) >> 8) as [u8; 7];
    v354 = v33 as u8;
    v51 = v364;
    v353 = SUB168(dat_107806060,8);
    v352 = SUB164(dat_107806060,4);
    v37 = SUB164(dat_107806060,0);
    v29 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v29);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs8hsSsqM5tuH_9delta_app33ConnectionStatusToastUpdateActionEB17_(&mut v39,v74 + 0x28,v15,v9);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app8titlebar15StatusIndicatorEB1a_(&mut v33,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,&mut v33);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v35,&mut v33);
    v351 = 0;
    v29 = 0;
    v352 = 0;
    v37 = 8;
    v353 = 0;
    v354 = 2;
    v122 = v28;
    if v124 != -1 {
      v61 = *((v124 + 8) as *mut i64);
      *((v124 + 8) as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        v36 = v26;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v125 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v125 = 0;
    }
    v124 = SUB168(dat_107806040,8);
    v123 = SUB167(dat_107806040,1);
    v35 = SUB161(dat_107806040,0);
    v36 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v36);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app8titlebar15StatusIndicatorEB19_(&mut v40,v74 + 0x28,&mut v33,&mut v29);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtNtCs8hsSsqM5tuH_9delta_app8titlebar16application_menu15ApplicationMenuEB1c_(v15,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,v15);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v41,v15);
    v34 = v26;
    v338 = v28;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App9get_menus(&mut v29,v74);
    v59 = CONCAT44(v351,v29) != -1;
    v61 = 0;
    if v59 {
      v61 = v353;
    }
    v365 = 0;
    if v59 {
      v365 = CONCAT44(v351,v29);
    }
    v33 = 8;
    if v59 {
      v33 = CONCAT44(v352,v37);
    }
    v366 = v33 + v61 * 0x38;
    v143 = 0;
    v364 = v33;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtNtCs8hsSsqM5tuH_9delta_app8titlebar16application_menu9MenuEntryj8_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1Z_8adapters3map3MapINtNtB31_6filter6FilterINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtNtNtCsknDSj2gI8Pz_4gpui8platform8app_menu9OwnedMenuENCNvMBL_NtBL_15ApplicationMenu3new0ENCB5t_s_0EEBP_(&mut v36,&mut v33);
    memcpy(&mut v42[8],&mut v36,0x208);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v43,v74,s_10956d4e8);
    v351 = 0xffffffff;
    v29 = 0xffffffff;
    if v340 != -1 {
      v61 = *((v340 + 8) as *mut i64);
      *((v340 + 8) as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v340,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v125 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v125 = 0;
    }
    v126 = v9._0_8_;
    v127 = v9._8_8_;
    v10._0_16_ = v337._0_16_;
    v124 = SUB168(dat_107806050,8);
    v123 = SUB167(dat_107806050,1);
    v35 = SUB161(dat_107806050,0);
    v36 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v36);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtNtCs8hsSsqM5tuH_9delta_app8titlebar16application_menu15ApplicationMenuEB1b_(&mut v44,v74 + 0x28,v15,&mut v29);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    v78._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v74 + 0x28,v30 & 0xffffffff,v30._4_4_);
    if (SUB168(v78._0_16_,0) == 0 || ((**((SUB168(v78._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v29), CONCAT44(v352,v37) != 0x22a9e62a4aef519b || CONCAT44(v351,v29) != 0x24dcddb6fbfbadb6)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x26,0x1095468c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,SUB168(v78._0_16_,0) + 0x260);
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common5inbox5InboxECs8hsSsqM5tuH_9delta_app(v9,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v9);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v35,v9);
    v36 = v26;
    v122 = v28;
    __RNvMNtCs5yj3heXl1W2_12delta_common5inboxNtB2_5Inbox3new(&mut v29,&mut v34,&mut v36);
    if v124 != -1 {
      v61 = *((v124 + 8) as *mut i64);
      *((v124 + 8) as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v125 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v125 = 0;
    }
    v10._8_8_ = v366;
    v10._0_8_ = v365;
    v126 = v33;
    v127 = v364;
    v124 = SUB168(dat_107806030,8);
    v123 = SUB167(dat_107806030,1);
    v35 = SUB161(dat_107806030,0);
    v36 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v36);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common5inbox5InboxECs8hsSsqM5tuH_9delta_app(&mut v45,v74 + 0x28,v9,&mut v29);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    v46._0_16_ = *(&mut a1[5] as *mut [u8; 16]);
    v115._0_16_ = *(&mut a1[7] as *mut [u8; 16]);
    v78._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE7observeNtNtCsd3o7nXBhynO_6thread11actor_cache10ActorCacheNCNvMse_BV_BT_3news9_0EBV_(a3,v46);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
    v78._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE25observe_window_activationNCNvMse_BV_BT_3newsa_0EBV_(a3,a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v78._0_16_,0),SUB168(v78._0_16_,8));
    if (v60 != -1 && (v61 = *((v60 + 8) as *mut i64), *((v60 + 8) as *mut i64) = v61 + 1, v61 < 0)) {
      (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
      return;
    }
    v342 = SUB168(*(&mut a3[3] as *mut [u8; 16]),8);
    v341 = SUB168(*(&mut a3[3] as *mut [u8; 16]),0);
    v338 = ((v47 as u64) >> 0x20) as u32;
    v34 = SUB84(v47,0);
    v343 = v13;
    *((v74 + 0x568) as *mut i64) = *((v74 + 0x568) as *mut i64) + 1;
    v41 = v75;
    v339 = v1;
    v340 = v60;
    v344 = &mut v45;
    v345 = a2;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app11thread_list10ThreadListEB1a_(v48,v74 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v49,v48);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v35,v48);
    v36 = v26;
    v122 = v28;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v15,v47);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,v13);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,&mut v45);
    __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList3new(&mut v29,v15,&mut v41,v9,&mut v33,a2,&mut v36);
    if v124 != -1 {
      v61 = *((v124 + 8) as *mut i64);
      *((v124 + 8) as *mut i64) = v61 + -1;
      LORelease();
      if v61 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v124,0x50,8);
      }
    }
    if *((v74 + 0x148) as *mut i64) != 0 { // branch-flip
      v125 = *((*((v74 + 0x140) as *mut i64) + *((v74 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v125 = 0;
    }
    v126 = v49;
    v127 = v334;
    v10._0_16_ = v335._0_16_;
    v124 = SUB168(dat_107805f10,8);
    v123 = SUB167(dat_107805f10,1);
    v35 = SUB161(dat_107805f10,0);
    v36 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v74,&mut v36);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app11thread_list10ThreadListEB19_(&mut v50,v74 + 0x28,v48,&mut v29);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v74);
    v78._0_16_ = *((a2 + 0x1a20) as *mut [u8; 16]);
    v352 = SUB164(v78._0_16_,0xc);
    v37 = SUB164(v78._0_16_,8);
    v351 = SUB164(v78._0_16_,4);
    v29 = SUB164(v78._0_16_,0);
    v43 = SUB168(*((a2 + 0x1a30) as *mut [u8; 16]),8);
    v353 = SUB168(*((a2 + 0x1a30) as *mut [u8; 16]),0);
    v355 = ((*((a2 + 0x1a40) as *mut u64) as u64) >> 8) as [u8; 7];
    v354 = *((a2 + 0x1a40) as *mut u64) as u8;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v51,&mut v50);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v64 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c9f808 */ panic!("kuna: unstructured goto to label_100c9f808");
    }
    *(v64[2] as *mut u64) = CONCAT71(v355,v354);
    *(&mut v64[2][8] as *mut i64) = v51;
    *(v64[3] as *mut u64) = v42._0_8_;
    *(&mut v64[3][8] as *mut u64) = v42._8_8_;
    *(v64[4] as *mut u64) = v356;
    v18._8_8_ = v43;
    v18._0_8_ = v353;
    v14._4_4_ = v351;
    v14._0_4_ = v29;
    v14._8_4_ = v37;
    v14._12_4_ = v352;
    *v64 = v14._0_16_;
    v64[1] = v18._0_16_;
    v78._0_16_ = __RNvNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB7_3App18observe_keystrokes5inner(v74 + 0x370,v64,0x1095575d0);
    v67 = *v73;
    *v73 = v67 + 1;
    if (0xffffffffffffffff <= v67 || ((v60 != -1 && (v61 = *((v60 + 8) as *mut i64), *((v60 + 8) as *mut i64) = v61 + 1, v61 < 0)))) {
      (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
      return;
    }
    v125 = SUB168(*(&mut a3[3] as *mut [u8; 16]),8);
    v124 = SUB168(*(&mut a3[3] as *mut [u8; 16]),0);
    v123 = ((v60 as u64) >> 8) as [u8; 7];
    v35 = v60 as u8;
    v36 = v75;
    v122 = v1;
    __RNvMs_NtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkoutsNtB4_21IdleSubagentCheckouts15register_window(&mut v29,v73,&mut v36,v74);
    v15._4_4_ = v351;
    v15._0_4_ = v29;
    v15._8_4_ = v37;
    v15._12_4_ = v352;
    v336._8_8_ = v43;
    v336._0_8_ = v353;
    v20 = CONCAT71(v355,v354) as *mut u64;
    v21._0_16_ = __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore11take_events(&mut v20[2]);
    if SUB168(v21._0_16_,0) == 1 {
      if (v60 != -1 && (v61 = *((v60 + 8) as *mut i64), *((v60 + 8) as *mut i64) = v61 + 1, v61 < 0)) {
        (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
        return;
      }
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v29,v74,0x109550eb0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x200,8) as *mut u32;
      if v65 != core::ptr::null_mut__ {
        v61 = a3[4];
        *(&mut v65[4] as *mut i64) = a3[3];
        *(&mut v65[6] as *mut i64) = v61;
        v22._1_7_ = v355;
        v22[0] = v354;
        v22._8_8_ = v51;
        *(&mut v65[0x16] as *mut u64) = v42._0_8_;
        *(&mut v65[0x18] as *mut u64) = v42._8_8_;
        *(&mut v65[0x1a] as *mut u64) = v356;
        *(&mut v65[0x1c] as *mut u64) = v357;
        *(&mut v65[0x1e] as *mut u64) = v358;
        *(&mut v65[0x20] as *mut u64) = v359;
        v16._4_4_ = v351;
        v16._0_4_ = v29;
        v16._8_4_ = v37;
        v16._12_4_ = v352;
        v19._8_8_ = v43;
        v19._0_8_ = v353;
        *(&mut v65[10] as *mut [u8; 16]) = v16._0_16_;
        *(&mut v65[0xe] as *mut [u8; 16]) = v19._0_16_;
        *v65 = v75;
        v65[1] = v1;
        *(&mut v65[2] as *mut i64) = v60;
        *(&mut v65[8] as *mut i64) = SUB168(v21._0_16_,8);
        *(&mut v65[0x22] as *mut *mut u32) = v360;
        *(&mut v65[0x12] as *mut [u8; 16]) = v22._0_16_;
        *(&mut v65[0x7e] as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v62 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100c9f7e4 */ panic!("kuna: unstructured goto to label_100c9f7e4");
        }
        *v62 = v65 as u64;
        v62[1] = 0x109547020;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v36,v74 + 0x298,v62,0x109547000,0x109550eb0);
        v79 = v36 as u8;
        v119 = CONCAT43(v122,v36._1_3_);
        v121 = v123;
        v120 = v35;
        /* kuna: unstructured goto to label_100c9ee50 */ panic!("kuna: unstructured goto to label_100c9ee50");
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x200);
// label_100c9f86c:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0xfd0);
// label_100c9f878:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x26,0x1095468c0);
    }
    v79 = 0xff;
// label_100c9ee50:
    v21._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v74 + 0x28,v47._0_4_,v47._4_4_);
    v61 = SUB168(v21._0_16_,0);
    if (v61 == 0 || ((**((SUB168(v21._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v29), CONCAT44(v352,v37) != 0xc9d60661509f9b0 || CONCAT44(v351,v29) != -0x7d03343d044ebdfb)) {
      /* kuna: unstructured goto to label_100c9f878 */ panic!("kuna: unstructured goto to label_100c9f878");
    }
    if *((v61 + 0x318) as *mut i32) != 1 { // branch-flip
      v76 = *((a2 + 0x1b38) as *mut f32) / 4.2360682;
      if (((v76).to_bits() ^ ((((v76).to_bits() as i32) >> 0x1f) as u32) >> 1) as i32) <= 0x43700000 {
        v76 = 240.0;
      }
      v80 = 600.0;
      if (((v76).to_bits() ^ ((((v76).to_bits() as i32) >> 0x1f) as u32) >> 1) as i32) <= 0x44160000 {
        v80 = v76;
      }
    }
    else {
      v80 = *((v61 + 0x31c) as *mut f32);
    }
    v21._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v74 + 0x28,v47._0_4_,v47._4_4_);
    if (SUB168(v21._0_16_,0) == 0 || ((**((SUB168(v21._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v29), CONCAT44(v352,v37) != 0xc9d60661509f9b0 || CONCAT44(v351,v29) != -0x7d03343d044ebdfb)) {
      /* kuna: unstructured goto to label_100c9f878 */ panic!("kuna: unstructured goto to label_100c9f878");
    }
    v5 = *((SUB168(v21._0_16_,0) + 900) as *mut u8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
    if v64 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c9f814 */ panic!("kuna: unstructured goto to label_100c9f814");
    }
    v77._8_8_ = 1;
    v77._0_8_ = 1;
    *v64 = v77._0_16_;
    *(v64[1] as *mut u32) = v5 ^ 1;
    *(&mut v64[1][4] as *mut f32) = v80;
    v21._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE11on_app_quitNCNvMse_BV_BT_16prepare_for_quits1_0B1M_EBV_(a3);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v21._0_16_,0),SUB168(v21._0_16_,8));
    v68 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v68[2] as *mut u8) != 0x1 { // branch-flip
      v21._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v70 = SUB168(v21._0_16_,8);
      v61 = SUB168(v21._0_16_,0);
      v68[1] = v70;
      *(&mut v68[2] as *mut u8) = 1;
    }
    else {
      v61 = *v68;
      v70 = v68[1];
    }
    *v68 = v61 + 4;
    __RNvMNtCscs23McpvJh7_8language17language_registryNtB2_16LanguageRegistry3new(&mut v52);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x90,8) as *mut u64;
    if v62 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100c9f820 */ panic!("kuna: unstructured goto to label_100c9f820");
    }
    v62[0xc] = v320;
    v62[0xd] = v321;
    v62[0xe] = v322;
    v62[0xf] = v323;
    *(&mut v62[0x10] as *mut [u8; 16]) = v324._0_16_;
    *v62 = 1;
    v62[1] = 1;
    v62[2] = v52;
    v62[3] = v315;
    *(&mut v62[4] as *mut [u8; 16]) = v316._0_16_;
    *(&mut v62[6] as *mut [u8; 16]) = v317._0_16_;
    *(&mut v62[8] as *mut [u8; 16]) = v318._0_16_;
    *(&mut v62[10] as *mut [u8; 16]) = v319._0_16_;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,v47);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v13);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v34,v74,0x109552af0);
    v285 = *(*((a2 + 0x1a20) as *mut [u8; 16]) as *mut u64);
    v286 = *((a2 + 0x1a28) as *mut u64);
    v287 = *((a2 + 0x1a30) as *mut i64);
    v288 = *((a2 + 0x1a38) as *mut u64);
    v351 = ((v285 as u64) >> 0x20) as u32;
    v29 = v285 as u32;
    v352 = ((v286 as u64) >> 0x20) as u32;
    v37 = v286 as u32;
    v289 = *((a2 + 0x1a40) as *mut u64);
    v355 = ((v289 as u64) >> 8) as [u8; 7];
    v354 = v289 as u8;
    v143 = 0x10;
    v144 = 0;
    v145 = dat_109547ce0;
    v146 = dat_109547ce8;
    v147 = dat_109547cf0;
    v148 = dat_109547cf8;
    v151 = 0;
    v152 = 8;
    v153 = 0;
    v154 = 0;
    v291 = 10;
    v216 = dat_109547ce0;
    v217 = dat_109547ce8;
    v218 = dat_109547cf0;
    v219 = dat_109547cf8;
    v222 = dat_109547ce0;
    v223 = dat_109547ce8;
    v224 = dat_109547cf0;
    v225 = dat_109547cf8;
    v190 = 2;
    v191 = 2;
    v208 = 0xff;
    v312 = 0;
    v207 = 2;
    v192 = 2;
    v193 = 2;
    v209 = 0xff;
    v194 = 2;
    v155 = 0;
    v156 = 0x10;
    v157 = 0;
    v158 = dat_109547ce0;
    v159 = dat_109547ce8;
    v160 = dat_109547cf0;
    v161 = dat_109547cf8;
    v292 = 0;
    v231 = v62;
    v233 = v337._0_8_;
    v234 = v337._8_8_;
    v54 = v9._0_8_;
    v232 = v9._8_8_;
    v237 = v365;
    v238 = v366;
    v235 = v33;
    v236 = v364;
    v240 = v15._0_8_;
    v241 = v15._8_8_;
    v242 = v336._0_8_;
    v243 = v336._8_8_;
    v211 = v119;
    v213 = v121;
    v212 = v120;
    v244 = v38;
    v245 = v101;
    v246 = v102;
    v247 = v103;
    v53 = v40;
    v248 = v106;
    v249 = v107;
    v250 = v108;
    v55 = v45;
    v251 = v112;
    v252 = v113;
    v253 = v114;
    v254 = v44;
    v255 = v109;
    v256 = v110;
    v257 = v111;
    v258 = v32;
    v259 = v97;
    v260 = v98._0_8_;
    v261 = v98._8_8_;
    v262 = v99._0_8_;
    v263 = v99._8_8_;
    v264 = v100;
    v266 = v85;
    v267 = v86;
    v57 = v30;
    v265 = v84;
    v272 = v89;
    v273 = v90;
    v270 = v87;
    v271 = v88;
    v276 = v115._0_8_;
    v277 = v115._8_8_;
    v274 = v46._0_8_;
    v275 = v46._8_8_;
    v279 = v117;
    v280 = v118;
    v56 = v50;
    v278 = v116;
    v164 = 0;
    v165 = 8;
    v166 = 0;
    v167 = 0;
    v168 = 0;
    v169 = 8;
    v293 = 0;
    v170 = 0;
    v171 = 0;
    v172 = 8;
    v195 = 2;
    v196 = 2;
    v185 = 0;
    v311 = v80;
    v281 = v64;
    v309 = 0;
    v310 = 0;
    v296 = 0;
    v297 = 0;
    v122 = 0;
    v36 = 0;
    v124 = 0;
    v214 = 0xff;
    v215 = 0xff;
    v184 = 0xffffffffffffffff;
    v298 = 0;
    v127 = 0;
    v128 = 0;
    v299 = 0;
    v186 = CONCAT44(v338,v34);
    v187 = CONCAT44(v339,v41);
    v188 = v340;
    v189 = v341;
    v142 = 0;
    v141 = 0;
    v282 = v39;
    v283 = v104;
    v284._0_16_ = v105._0_16_;
    v300 = 0;
    v301 = 0;
    v197 = 2;
    v302 = 0;
    v198 = 2;
    v129 = 0;
    v130 = 0;
    v303 = 0;
    v173 = 0;
    v174 = 0;
    v175 = 8;
    v176 = 0;
    v199 = 2;
    v304 = 0;
    v200 = 2;
    v177 = 0;
    v178 = 8;
    v305 = 0;
    v314 = dat_10780c240;
    v201 = 2;
    v131 = 0;
    v132 = 0;
    v306 = 0;
    v202 = 2;
    v203 = 2;
    v133 = 0;
    v134 = 0;
    v307 = 0;
    v204 = 2;
    v308 = 0;
    v179 = 0;
    v180 = 0;
    v181 = 8;
    v182 = 0;
    v183 = 0;
    v205 = 2;
    v135 = 0;
    v136 = 0;
    v7._8_8_ = v92;
    v7._0_8_ = v91;
    v8._8_8_ = v94;
    v8._0_8_ = v93;
    v290 = v95;
    v138 = 2;
    v137 = 0;
    v140 = 0xffffffffffffffff;
    v139 = 2;
    v206 = 2;
    v149 = v61;
    v150 = v70;
    v162 = v61 + 3;
    v163 = v70;
    v210 = v79;
    v220 = v61 + 1;
    v221 = v70;
    v226 = v61 + 2;
    v227 = v70;
    v228 = v73;
    v229._0_16_ = v11._0_16_;
    v230._0_16_ = v24._0_16_;
    v239 = v20;
    v268 = v2;
    v269 = v3;
    v294 = SUB168(v78._0_16_,0);
    v295 = SUB168(v78._0_16_,8);
    v313 = v4;
    v353 = v287;
    v43 = v288;
    v24._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtNtBV_8titlebar15StatusIndicatorNtB1N_20OperationStatusEventNCNvMse_BV_BT_3newsf_0EBV_(a3,&mut v53,a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v24._0_16_,0),SUB168(v24._0_16_,8));
    v24._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE9subscribeNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceNtB1J_14WorkspaceEventNCNvMse_BV_BT_3newsg_0EBV_(a3,&mut v54);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v24._0_16_,0),SUB168(v24._0_16_,8));
    v24._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtNtCs5yj3heXl1W2_12delta_common5inbox5InboxNtB1N_10InboxEventNCNvMse_BV_BT_3newsh_0EBV_(a3,&mut v55,a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v24._0_16_,0),SUB168(v24._0_16_,8));
    v24._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtNtBV_11thread_list10ThreadListNtB1N_15ThreadListEventNCNvMse_BV_BT_3newsi_0EBV_(a3,&mut v56,a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v24._0_16_,0),SUB168(v24._0_16_,8));
    v24._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE12subscribe_inNtNtCsf6Ugp14WWaS_9delta_app9workspace9WorkspaceNtB1N_14WorkspaceEventNCNvMse_BV_BT_3newsj_0EBV_(a3,v47,a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v24._0_16_,0),SUB168(v24._0_16_,8));
    v24._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8hsSsqM5tuH_9delta_app11DeltaWindowE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMse_BV_BT_3newsk_0EBV_(a3,&mut v57);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v24._0_16_,0),SUB168(v24._0_16_,8));
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow16cache_local_user(&mut v36,a3);
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow28sync_connection_status_toast(&mut v36,a3);
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow37sync_auth_onboarding_screen_telemetry(&mut v36,a3);
    v24._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v74 + 0x28,v54 & 0xffffffff,v54._4_4_);
    if (SUB168(v24._0_16_,0) == 0 || ((**((SUB168(v24._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v29), CONCAT44(v352,v37) != 0xc9d60661509f9b0 || CONCAT44(v351,v29) != -0x7d03343d044ebdfb)) {
      /* kuna: unstructured goto to label_100c9f878 */ panic!("kuna: unstructured goto to label_100c9f878");
    }
    if *((SUB168(v24._0_16_,0) + 0x6f8) as *mut u8) & 1 != 0 { // branch-flip
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,&mut v54);
      v73 = v239;
      v67 = *v239;
      *v239 = v67 + 1;
      if (0xffffffffffffffff <= v67 || ((v60 != -1 && (v61 = *((v60 + 8) as *mut i64), *((v60 + 8) as *mut i64) = v61 + 1, v61 < 0)))) {
        (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
        return;
      }
      v362 = v33;
      v363 = v364;
      v23._8_8_ = v366;
      v23._0_8_ = v365;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v34,v74,0x1095529d0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v66 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xfd0,0x10) as *mut ();
      if v66 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100c9f86c */ panic!("kuna: unstructured goto to label_100c9f86c");
      }
      memcpy(v66,&mut v29,0xf30);
      *((v66 as i64 + 0xf30) as *mut *mut u64) = v73;
      *((v66 as i64 + 0xf38) as *mut u32) = v75;
      *((v66 as i64 + 0xf3c) as *mut u32) = v1;
      *((v66 as i64 + 0xf40) as *mut i64) = v60;
      v61 = a3[4];
      *((v66 as i64 + 0xf48) as *mut i64) = a3[3];
      *((v66 as i64 + 0xf50) as *mut i64) = v61;
      *((v66 as i64 + 0xf98) as *mut u64) = v346;
      *((v66 as i64 + 4000) as *mut u64) = v347;
      *((v66 as i64 + 0xfa8) as *mut u64) = v348;
      *((v66 as i64 + 0xfb0) as *mut u64) = v349;
      *((v66 as i64 + 0xfb8) as *mut u64) = v350;
      *((v66 as i64 + 0xf58) as *mut u64) = CONCAT44(v338,v34);
      *((v66 as i64 + 0xf60) as *mut u64) = CONCAT44(v339,v41);
      *((v66 as i64 + 0xf68) as *mut i64) = v340;
      *((v66 as i64 + 0xf70) as *mut u64) = v341;
      v11._8_8_ = v343 as u64;
      v11._0_8_ = v342;
      v12._8_8_ = v345;
      v12._0_8_ = v344 as u64;
      *((v66 as i64 + 0xf78) as *mut [u8; 16]) = v11._0_16_;
      *((v66 as i64 + 0xf88) as *mut [u8; 16]) = v12._0_16_;
      *((v66 as i64 + 0xfc0) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v62 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100c9f7e4 */ panic!("kuna: unstructured goto to label_100c9f7e4");
      }
      *v62 = v66 as u64;
      v62[1] = 0x109547720;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECs8hsSsqM5tuH_9delta_app(&mut v29,v74 + 0x298,v62,0x109547180,0x1095529d0);
      __RNvXNtCsknDSj2gI8Pz_4gpui8executorINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEINtB2_7TaskExtuB1Q_E18detach_and_log_errCs8hsSsqM5tuH_9delta_app(&mut v29,v74,0x1095529e8);
    }
    else if 2 <= dat_109a3e0f8 {
      v338 = 0;
      v34 = 0;
      v356 = 9;
      v358 = 0x10780ab2f;
      v359 = 0x93;
      v351 = 0;
      v29 = 0;
      v352 = 1;
      v37 = 0x7806481;
      v353 = dat_106fe7010;
      v43 = dat_106fe7018;
      v355 = 0x1093620;
      v354 = 0x10;
      v51 = dat_106fe7020;
      v42._8_8_ = 0x107806481;
      v42._0_8_ = dat_106fe7028;
      v357 = dat_10780c248;
      v360 = &mut v34;
      v361 = 0x10953c088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v58,&mut v29);
    }
    if (v60 != -1 && (v61 = *((v60 + 8) as *mut i64), *((v60 + 8) as *mut i64) = v61 + 1, v61 < 0)) {
      (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
      return;
    }
    v68 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App14default_globalNtNtCsf6Ugp14WWaS_9delta_app11auto_update17AutoRestartChecksECs8hsSsqM5tuH_9delta_app(v74) as *mut i64;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v65 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u32;
    if v65 != core::ptr::null_mut__ {
      *v65 = v75;
      v65[1] = v1;
      *(&mut v65[2] as *mut i64) = v60;
      *(&mut v65[4] as *mut [u8; 16]) = *(&mut a3[3] as *mut [u8; 16]);
      v60 = v68[2];
      if v60 == *v68 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_5boxed3BoxDNtNtCsf6Ugp14WWaS_9delta_app11auto_update26RegisteredAutoRestartCheckEL_EE8grow_oneB19_(v68);
      }
      v62 = (v68[1] + v60 * 0x10) as *mut u64;
      *v62 = v65 as u64;
      v62[1] = 0x10950a470;
      v68[2] = v60 + 1;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow19update_window_title(&mut v36,a2,v74);
      memcpy(a0,&mut v36,0xd58);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v13);
      if v13._8_8_ != -1 {
        v60 = *((v13._8_8_ + 8) as *mut i64);
        *((v13._8_8_ + 8) as *mut i64) = v60 + -1;
        LORelease();
        if v60 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,0x50,8);
        }
      }
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v47);
      if v47._8_8_ == -1 {
        return;
      }
      v60 = *((v47._8_8_ + 8) as *mut i64);
      *((v47._8_8_ + 8) as *mut i64) = v60 + -1;
      LORelease();
      if v60 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47._8_8_,0x50,8);
      return;
    }
  }
  else {
// label_100c9f7f0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x288);
// label_100c9f7fc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
// label_100c9f808:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_100c9f814:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_100c9f820:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x90);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
  (*(SoftwareBreakpoint(1,0x100c9f83c) as *mut *const ()))();
  return;
}