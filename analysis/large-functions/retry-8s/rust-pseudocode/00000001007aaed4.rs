// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1007aaed4; symbol: __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList21render_section_header

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList21render_section_header(mut a0: *mut u32, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut u64, mut a4: u32, mut a5: u64, mut a6: *mut i64)
{
  let mut v1: u32; // stack - 0x1150 | stack - 0x18cc | w21 | w24 | w8
  let mut v2: u32; // stack - 0x18f4 | w19 | w25
  let mut v3: u8; // stack - 0x1141 | stack - 0x1914 | w19
  let mut v4: *mut u8; // tmp
  let mut v5: [u8; 16]; // d2 | d3 | q0 | q2 | q3 | stack - 0x16e0 | stack - 0x1890 | stack - 0x1897 | stack - 0x1898 | w8
  let mut v6: [u8; 16]; // q0 | q3 | q4 | stack - 0x16e8 | stack - 0x16f0 | stack - 0x18c0
  let mut v7: [u8; 16]; // q0 | stack - 0x16b4 | stack - 0x16b8 | stack - 0x16bc | stack - 0x16c0
  let mut v8: [u8; 16]; // q1 | stack - 0x1180 | stack - 0x1187 | stack - 0x1188
  let mut v9: [u8; 16]; // q0 | stack - 0x1141 | stack - 0x1148 | stack - 0x114c | stack - 0x1150 | stack - 0x8f0
  let mut v10: [u8; 16]; // q0 | stack - 0x1141 | stack - 0x1148 | stack - 0x114c | stack - 0x1150
  let mut v11: [u8; 16]; // q0 | stack - 0x1141 | stack - 0x1148 | stack - 0x114c | stack - 0x1150 | stack - 0x8f0
  let mut v12: [u8; 16]; // q0 | stack - 0x1141 | stack - 0x1148 | stack - 0x114c | stack - 0x1150
  let mut v13: [u8; 16]; // d0 | d3 | q0 | q3 | stack - 0x1139 | stack - 0x113f | stack - 0x1140 | stack - 0x1141 | stack - 0x1148 | stack - 0x18a8 | stack - 0x18b0
  let mut v14: [u8; 16]; // q0 | stack - 0x1840 | stack - 0x8dc | stack - 0x8e0 | stack - 0x8e4 | stack - 0x8e8
  let mut v15: [u8; 7]; // stack - 0x1148
  let mut v16: u32; // stack - 0x16c0 | stack - 0x8f0 | w8
  let mut v17: u64; // stack - 0x1149 | stack - 0x114c | stack - 0x1150 | stack - 0x18cc | w21 | w24 | w25 | w8
  let mut v18: u32; // stack - 0x1150 | stack - 0x8f0 | w8
  let mut v19: u8; // stack - 0x1898 | w8
  let mut v20: [u8; 32]; // stack - 0x1830
  let mut v21: u8; // stack - 0x1188 | w8
  let mut v22: [u8; 8]; // stack - 0x578 | w8
  let mut v23: [u8; 200]; // stack - 0xd50
  let mut v24: [u8; 304]; // stack - 0x4f0
  let mut v25: [u8; 104]; // stack - 0xc88
  let mut v26: *mut [u8; 16]; // stack - 0x5b0 | x0 | x22 | x8
  let mut v27: u64; // d0 | stack - 0x17d0
  let mut v28: u64; // d0 | stack - 0x1149 | stack - 0x1790
  let mut v29: [u8; 16]; // q0 | stack - 0x16b9 | stack - 0x1770
  let mut v30: u64; // d2 | d3 | stack - 0x1750
  let mut v31: u64; // d0 | stack - 0x1730 | stack - 0x8e9
  let mut v32: u64; // d0 | stack - 0x1170
  let mut v33: [u8; 48]; // stack - 0x90
  let mut v34: bool; // stack - 0x1904 | tmpzr | w8 | zr
  let mut v35: u8; // b0 | d0 | h0 | h2 | s0 | stack - 0x192c | tmpzr | w10 | w13 | w15 | w8 | zr
  let mut v36: bool; // stack - 0x1954 | tmpzr | w8 | zr
  let mut v37: bool; // stack - 0xa71 | stack - 0xa73 | tmpzr | w10 | w19 | w9 | zr
  let mut v38: bool; // tmpzr | w12 | w24 | zr
  let mut v39: i64; // tmp_ldxn | x23 | x8 | x9
  let mut v40: i64; // stack - 0x19a0 | stack - 0x2c0 | stack - 0x8e8 | tmp_ldxn | x0 | x10 | x19 | x22 | x25 | x8 | x9
  let mut v41: i64; // tmp_ldxn | x13 | x19 | x26 | x8
  let mut v42: u64; // d1 | q1 | x0 | x1 | x12 | x9
  let mut v43: *mut (); // x0 | x19 | x26
  let mut v44: *mut u64; // stack - 0x8a8 | stack - 0x8f0 | x0 | x19 | x23 | x9
  let mut v45: *mut u64; // stack - 0x2b8 | stack - 0x2d8 | stack - 0x8e0 | x0 | x21 | x8
  let mut v46: i64; // x12 | x4 | x5
  let mut v47: u32; // w10 | w8
  let mut v48: i64; // stack - 0x18f0 | x26 | x3 | x8
  let mut v49: *mut [u8; 16]; // stack - 0x2e0 | x0 | x19 | x8
  let mut v50: u64; // d0 | q1 | stack - 0x1140 | stack - 0x8d8 | stack - 0xa74 | x8
  let mut v51: u8; // b0 | d0 | h0 | s0 | w10 | w11
  let mut v52: u64; // d1 | q0 | q2 | x0 | x10 | x11 | x8 | x9
  let mut v53: u64; // d2 | q1 | x1 | x12
  let mut v54: u64; // q2 | x12
  let mut v55: u64; // d2 | q3 | stack - 0x1938 | stack - 0x1960 | x10 | x12 | x13 | x16 | x8 | x9
  let mut v56: u64; // d0 | d1 | d2 | stack - 0x16c0 | stack - 0x1910 | x19 | x21 | x8
  let mut v57: *mut u8; // x19 | x22
  let mut v58: u64; // stack - 0x1148 | x20
  let mut v59: *mut u64; // stack - 0x18e8 | stack - 0x8a8 | x2 | x21 | x8
  let mut v60: *mut u8; // x19 | x22
  let mut v61: u32; // stack - 0x114c | w25
  let mut v62: *mut [u8; 16]; // stack - 0x2e0 | x0 | x22 | x25 | x8
  let mut v63: i64; // stack - 0x19a0 | x10 | x2 | x22 | x25 | x8
  let mut v64: u64; // d0 | q0 | q1 | stack - 0x1178 | stack - 0x16b8 | x0 | x10 | x19 | x26 | x27 | x8 | x9
  let mut v65: *mut u32; // stack - 0x19a8 | x0 | x19 | x21 | x22 | x26 | x27 | x28 | x3
  let mut v66: u32; // w21 | w27 | w28 | w9
  let mut v67: *mut u32; // stack - 0x19a8 | x0 | x19 | x21 | x22 | x26 | x27 | x28
  let mut v68: [u8; 16]; // d0 | q0
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: [u8; 16]; // d2 | q0 | q2 | q4 | stack - 0x1140 | stack - 0x16c0 | x1:x0
  let mut v71: u64; // q0 | stack - 0x8d0 | x9
  let mut v72: u8; // b2 | stack - 0x18d0 | w10 | w8 | w9
  let mut v73: u8; // b2 | s2 | stack - 0x19ac | w28
  let mut v74: u8; // h2 | s2
  let mut v75: u8; // d2 | s2
  let mut v76: u8; // d2 | s2
  let mut v77: u8; // d2
  let mut v78: u8; // d2
  let mut v79: u8; // d2
  let mut v80: u8; // d2
  let mut v81: u64; // stack - 0x1998 | x8
  let mut v82: u64; // stack - 0x1990 | x8 | x9
  let mut v83: u64; // stack - 0x1988 | x8 | x9
  let mut v84: u64; // stack - 0x1980 | x10 | x9
  let mut v85: u8; // stack - 0x1974 | w8
  let mut v86: u64; // stack - 0x1970 | x10 | x12 | x8 | x9
  let mut v87: u64; // stack - 0x1968 | x9
  let mut v88: u64; // stack - 0x1950 | x10 | x11
  let mut v89: u8; // stack - 0x1944 | w8
  let mut v90: u8; // stack - 0x1940 | tmpzr | w8 | zr
  let mut v91: u8; // stack - 0x192c | stack - 0x193c | tmpzr | w13 | w15 | w8 | zr
  let mut v92: u64; // stack - 0x1938 | x16 | x8
  let mut v93: u8; // stack - 0x192c | tmpzr | w13 | w15 | w8 | zr
  let mut v94: u16; // stack - 0x1928
  let mut v95: u16; // stack - 0x1924
  let mut v96: u64; // stack - 0x1920 | x8
  let mut v97: u8; // stack - 0x1914 | w19
  let mut v98: u32; // stack - 0x1908 | stack - 0x8f0 | w8
  let mut v99: u64; // stack - 0x1900 | x8
  let mut v100: u64; // d0 | stack - 0x18c0
  let mut v101: u64; // q0 | stack - 0x18b8
  let mut v102: [u8; 7]; // stack - 0x1897
  let mut v103: u64; // q0 | stack - 0x1890
  let mut v104: u64; // stack - 0x16d0 | stack - 0x1888 | x8
  let mut v105: u64; // d0 | stack - 0x1880
  let mut v106: u32; // stack - 0x1878 | stack - 0x8e4
  let mut v107: u32; // stack - 0x1874 | stack - 0x8e0
  let mut v108: u32; // stack - 0x1870 | stack - 0x8dc
  let mut v109: u64; // q0 | stack - 0x186c
  let mut v110: u64; // d2 | d3 | stack - 0x1860
  let mut v111: [u8; 7]; // stack - 0x1141 | stack - 0x1858
  let mut v112: u8; // stack - 0x1140 | stack - 0x1851
  let mut v113: [u8; 7]; // stack - 0x1850
  let mut v114: u32; // stack - 0x1810
  let mut v115: [u8; 16]; // q0 | stack - 0x180c
  let mut v116: u32; // stack - 0x17e8
  let mut v117: u64; // q0 | stack - 0x17c8
  let mut v118: u64; // stack - 0x17c0 | x8
  let mut v119: [u8; 16]; // q0 | q2 | stack - 0x17b0
  let mut v120: [u8; 16]; // q0 | q1 | stack - 0x17a0
  let mut v121: u64; // q0 | stack - 0x1141 | stack - 0x1788
  let mut v122: u64; // d1 | stack - 0x1139 | stack - 0x1780
  let mut v123: u64; // q1 | stack - 0x1131 | stack - 0x1778
  let mut v124: [u8; 16]; // q1 | stack - 0x16a9 | stack - 0x1760
  let mut v125: u64; // q2 | q3 | stack - 0x1748
  let mut v126: u64; // d3 | d4 | stack - 0x1740
  let mut v127: u64; // q3 | q4 | stack - 0x1738
  let mut v128: u64; // q0 | stack - 0x1728 | stack - 0x8e1
  let mut v129: u64; // d1 | stack - 0x1720 | stack - 0x8d9
  let mut v130: u64; // q1 | stack - 0x1718 | stack - 0x8d1
  let mut v131: [u8; 16]; // q0 | stack - 0x1710
  let mut v132: u64; // d0 | stack - 0x1180 | stack - 0x1700 | x8
  let mut v133: u64; // q0 | stack - 0x1178 | stack - 0x16f8 | x8
  let mut v134: u64; // d0 | stack - 0x16f0
  let mut v135: u64; // q0 | stack - 0x16e8
  let mut v136: u64; // stack - 0x16d0 | stack - 0x1888 | x8
  let mut v137: u32; // stack - 0x16b9 | stack - 0x16bc | stack - 0x8ec
  let mut v138: u32; // stack - 0x16b8 | stack - 0x8e8
  let mut v139: u32; // stack - 0x16b4 | stack - 0x8e4
  let mut v140: u32; // stack - 0x16b0 | stack - 0x8e0
  let mut v141: u32; // stack - 0x16a9 | stack - 0x16ac | stack - 0x8dc
  let mut v142: [u8; 7]; // stack - 0x16a8 | stack - 0x8d8
  let mut v143: u8; // stack - 0x16a1 | stack - 0x8d1
  let mut v144: [u8; 7]; // stack - 0x16a0
  let mut v145: [u8; 7]; // stack - 0x1187
  let mut v146: u64; // d0 | stack - 0x1180 | x8
  let mut v147: u64; // q0 | stack - 0x1178 | x19 | x8
  let mut v148: u64; // q0 | stack - 0x1168
  let mut v149: [u8; 16]; // q1 | stack - 0x1160
  let mut v150: [u8; 7]; // stack - 0x1148
  let mut v151: u8; // stack - 0x1141
  let mut v152: u8; // stack - 0x1140
  let mut v153: [u8; 6]; // stack - 0x113f
  let mut v154: u8; // stack - 0x1139
  let mut v155: [u8; 7]; // stack - 0x1138
  let mut v156: u8; // stack - 0x1131
  let mut v157: [u8; 7]; // stack - 0x1130
  let mut v158: u64; // stack - 0x1060
  let mut v159: i64; // stack - 0x4f8 | stack - 0xd58 | x26
  let mut v160: u64; // stack - 0xc20
  let mut v161: u64; // stack - 0xc10
  let mut v162: u64; // stack - 0xc08
  let mut v163: u64; // stack - 0xc00
  let mut v164: u32; // stack - 0xbf8
  let mut v165: u32; // stack - 0xbf0
  let mut v166: u8; // stack - 0xbd0
  let mut v167: u8; // stack - 0xbc8
  let mut v168: u8; // stack - 0xbc0
  let mut v169: u64; // stack - 0xbb8
  let mut v170: u64; // stack - 0xbb0
  let mut v171: u8; // stack - 0xba0
  let mut v172: u8; // stack - 0xb88
  let mut v173: u8; // stack - 0xb70
  let mut v174: u8; // stack - 0xb58
  let mut v175: u64; // stack - 0xb40
  let mut v176: u64; // stack - 0xb30
  let mut v177: u64; // stack - 0xb20
  let mut v178: u64; // stack - 0xb10
  let mut v179: [u8; 16]; // q0 | stack - 0xae0 | stack - 0xaf0 | stack - 0xb00
  let mut v180: [u8; 16]; // q0 | stack - 0xae0 | stack - 0xaf0 | stack - 0xb00
  let mut v181: [u8; 16]; // q0 | stack - 0xae0 | stack - 0xaf0 | stack - 0xb00
  let mut v182: u64; // stack - 0xad0
  let mut v183: u32; // stack - 0xac8
  let mut v184: u32; // stack - 0xab4
  let mut v185: u32; // stack - 0xaa0
  let mut v186: u8; // stack - 0xa9c
  let mut v187: u16; // stack - 0xa88
  let mut v188: u64; // d0 | ram 0x106fee0c0 | stack - 0xa74
  let mut v189: u64; // stack - 0xa68
  let mut v190: u32; // stack - 0x970
  let mut v191: u32; // stack - 0x968
  let mut v192: u32; // stack - 0x960
  let mut v193: u32; // stack - 0x94c
  let mut v194: u32; // stack - 0x938
  let mut v195: u32; // stack - 0x924
  let mut v196: u16; // stack - 0x910
  let mut v197: u32; // stack - 0x8fc
  let mut v198: u8; // stack - 0x8f8
  let mut v199: u32; // stack - 0x114c | stack - 0x8e9 | stack - 0x8ec
  let mut v200: u32; // stack - 0x8e8
  let mut v201: u32; // stack - 0x8e1 | stack - 0x8e4
  let mut v202: u32; // stack - 0x16b0 | stack - 0x8e0
  let mut v203: u32; // stack - 0x16ac | stack - 0x8d9 | stack - 0x8dc
  let mut v204: [u8; 7]; // stack - 0x8d8
  let mut v205: u8; // stack - 0x8d1
  let mut v206: u8; // stack - 0x1974 | stack - 0x8d0 | w8
  let mut v207: [u8; 6]; // stack - 0x8cf
  let mut v208: u8; // stack - 0x8c9
  let mut v209: *mut (); // stack - 0x8c8 | x0 | x19 | x26
  let mut v210: u64; // stack - 0x1900 | stack - 0x8c0 | x8
  let mut v211: *mut [u8; 16]; // stack - 0x8b8 | x0
  let mut v212: u64; // stack - 0x8b0
  let mut v213: *mut u64; // stack - 0x8a8 | x19 | x21
  let mut v214: u64; // stack - 0x8a0
  let mut v215: u32; // stack - 0x890
  let mut v216: u16; // stack - 0x884
  let mut v217: u8; // stack - 0x882
  let mut v218: u64; // stack - 0x5a8
  let mut v219: u8; // stack - 0x5a0 | w8
  let mut v220: i64; // stack - 0x570 | x26
  let mut v221: u8; // stack - 0x568
  let mut v222: u64; // stack - 0x560
  let mut v223: u64; // stack - 0x558
  let mut v224: i64; // stack - 0x4f8 | x26
  let mut v225: u64; // stack - 0x3c0
  let mut v226: u64; // stack - 0x3b0
  let mut v227: u64; // stack - 0x3a8
  let mut v228: u64; // stack - 0x3a0
  let mut v229: u32; // stack - 0x398
  let mut v230: u32; // stack - 0x390
  let mut v231: u8; // stack - 0x370
  let mut v232: u8; // stack - 0x368
  let mut v233: u8; // stack - 0x360
  let mut v234: u64; // stack - 0x358
  let mut v235: u64; // stack - 0x350
  let mut v236: u8; // stack - 0x340
  let mut v237: u8; // stack - 0x328
  let mut v238: u8; // stack - 0x310
  let mut v239: u8; // stack - 0x2f8
  let mut v240: *mut [u8; 16]; // stack - 0x2e0 | x0 | x19 | x25
  let mut v241: *mut u64; // stack - 0x2d8 | x21
  let mut v242: u64; // stack - 0x2d0
  let mut v243: i64; // stack - 0x2c0 | x19
  let mut v244: *mut u64; // stack - 0x2b8 | x21
  let mut v245: u64; // stack - 0x2b0
  let mut v246: [u8; 16]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x2a0
  let mut v247: [u8; 16]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x2a0
  let mut v248: [u8; 16]; // q0 | stack - 0x280 | stack - 0x290 | stack - 0x2a0
  let mut v249: u64; // stack - 0x270
  let mut v250: u32; // stack - 0x268
  let mut v251: u32; // stack - 0x254
  let mut v252: u32; // stack - 0x240
  let mut v253: u8; // stack - 0x23c
  let mut v254: u8; // stack - 0x228
  let mut v255: u64; // d0 | ram 0x106fee0c0 | stack - 0x214
  let mut v256: u64; // stack - 0x208
  let mut v257: u32; // stack - 0x110
  let mut v258: u32; // stack - 0x108
  let mut v259: u32; // stack - 0x100
  let mut v260: u32; // stack - 0xec
  let mut v261: u32; // stack - 0xd8
  let mut v262: u32; // stack - 0xc4
  let mut v263: u8; // stack - 0xb0
  let mut v264: u32; // stack - 0x9c
  let mut v265: u8; // stack - 0x98
  
  v158 = 0;
  v1 = *(&mut a6[1] as *mut u32);
  v2 = *((a6 as i64 + 0xc) as *mut u32);
  v58 = a6[2];
  if (v58 != 0xffffffffffffffff && (v39 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v39 + 1, v39 < 0)) {
    (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v6._0_16_ = *(&mut a6[3] as *mut [u8; 16]);
  v67 = *a2 as *mut u32;
  v39 = v67 as i64 - 2;
  if CARRY8(!(a2[1] + (v67 > (0x1 as *mut u32)) as u64),(v67 <= (0x1 as *mut u32)) as u64) {
    v39 = 7;
  }
  v56 = 0xffffffffffffffff;
  v66 = v67 as u32;
  if (v39 == 7 && (v67 as u64 & 1 == 0)) {
    v56 = a2[2];
    v64 = a2[3];
    v139 = (v64 >> 0x20) as u32;
    v138 = v64 as u32;
    v137 = (v56 >> 0x20) as u32;
    v16 = v56 as u32;
    if *((a1 as i64 + 0x168) as *mut i64) != 0 {
      v42 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsa65VZgGohNJ_7user_id6UserIdECs8hsSsqM5tuH_9delta_app(a1 as i64 + 0x170,&mut v16);
      v48 = 0;
      v40 = *((a1 as i64 + 0x150) as *mut i64);
      v52 = *((a1 as i64 + 0x158) as *mut u64);
      v51 = (v42 >> 0x39) as u8;
      v42 &= v52;
      v70._0_8_ = *((v40 + v42) as *mut u64);
      v70._8_8_ = 0;
      v55 = CONCAT17(-((v70._0_8_ >> 0x38) as u8 == v51),CONCAT16(-((v70._0_8_ >> 0x30) as u8 == v51),CONCAT15(-((v70._0_8_ >> 0x28) as u8 == v51),CONCAT14(-((v70._0_8_ >> 0x20) as u8 == v51),CONCAT13(-((v70._0_8_ >> 0x18) as u8 == v51),CONCAT12(-((v70._0_8_ >> 0x10) as u8 == v51),CONCAT11(-((v70._0_8_ >> 8) as u8 == v51),-(v70._0_8_ as u8 == v51)))))))) & 0x8080808080808080;
// label_1007aafe8:
      if v55 != 0 {
        v53 = (v55 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v55 >> 7 & 0xff00ff00ff00ff) << 8;
        v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
        v41 = v40 + (v42 + ((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) & v52) * -0x50;
        if v64 == *((v41 + -0x48) as *mut u64) && v56 == *((v41 + -0x50) as *mut u64) {
          v83 = *((v41 + -0x40) as *mut u64);
          v82 = *((v41 + -0x38) as *mut u64);
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,v41 + -0x30);
          if *((v41 + -0x18) as *mut i64) != -1 { // branch-flip
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,(v41 + -0x18) as *mut i64);
            v81 = CONCAT44(v199,v18);
            v134 = CONCAT44(v201,v200);
            v135 = CONCAT44(v203,v202);
          }
          else {
            v81 = 0xffffffffffffffff;
          }
          v56 = CONCAT44(v17._4_4_,v17 as u32);
          v13[7] = v151;
          v13._0_7_ = v150;
          v13[8] = v152;
          v13._9_6_ = v153;
          v13[0xf] = v154;
          /* kuna: unstructured goto to label_1007ab0d4 */ panic!("kuna: unstructured goto to label_1007ab0d4");
        }
        v55 = v55 - 1 & v55;
        /* kuna: unstructured goto to label_1007aafe8 */ panic!("kuna: unstructured goto to label_1007aafe8");
      }
      if NEON_umaxv(CONCAT17(-(SUB161(v70._0_16_,7) == 0xff),CONCAT16(-(SUB161(v70._0_16_,6) == 0xff),CONCAT15(-(SUB161(v70._0_16_,5) == 0xff),CONCAT14(-(SUB161(v70._0_16_,4) == 0xff),CONCAT13(-(SUB161(v70._0_16_,3) == 0xff),CONCAT12(-(SUB161(v70._0_16_,2) == 0xff),CONCAT11(-(SUB161(v70._0_16_,1) == 0xff),-(SUB161(v70._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v48 += 8;
        v42 = v42 + v48 & v52;
        v70._0_8_ = *((v40 + v42) as *mut u64);
        v70._8_8_ = 0;
        v55 = CONCAT17(-((v70._0_8_ >> 0x38) as u8 == v51),CONCAT16(-((v70._0_8_ >> 0x30) as u8 == v51),CONCAT15(-((v70._0_8_ >> 0x28) as u8 == v51),CONCAT14(-((v70._0_8_ >> 0x20) as u8 == v51),CONCAT13(-((v70._0_8_ >> 0x18) as u8 == v51),CONCAT12(-((v70._0_8_ >> 0x10) as u8 == v51),CONCAT11(-((v70._0_8_ >> 8) as u8 == v51),-(v70._0_8_ as u8 == v51)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1007aafe8 */ panic!("kuna: unstructured goto to label_1007aafe8");
      }
    }
    v56 = 0xffffffffffffffff;
  }
// label_1007ab0d4:
  v48 = *a6;
  __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList13section_label(&mut v19,a1,a2);
  if v39 != 3 || a4 & 0xff0000 != 0 { // branch-flip
    v34 = 0;
    if v39 == 3 {
      v98 = 0;
      /* kuna: unstructured goto to label_1007ab184 */ panic!("kuna: unstructured goto to label_1007ab184");
    }
    v98 = 0;
    v97 = 0xff;
    v3 = v97;
    v97 = 0xff;
    if *((a1 as i64 + 0x1c8) as *mut i64) == 0 {
      v47 = 0;
      /* kuna: unstructured goto to label_1007ab518 */ panic!("kuna: unstructured goto to label_1007ab518");
    }
  }
  else {
    if (*((a1 as i64 + 0x618) as *mut u8) != 0x2 || (*((a1 as i64 + 0x628) as *mut u64) != a2[3] || *((a1 as i64 + 0x620) as *mut u64) != a2[2])) {
      v98 = 0;
    }
    else {
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,a1 as i64 + 0x130);
      v105 = CONCAT44(v200,v199);
      v106 = v201;
      v109 = CONCAT17(v205,v204);
      v108 = v203;
      v107 = v202;
      v98 = v18;
    }
    v34 = v98 != 0;
// label_1007ab184:
    v70._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
    v139 = SUB164(v70._0_16_,0xc);
    v138 = SUB164(v70._0_16_,8);
    v137 = SUB164(v70._0_16_,4);
    v16 = SUB164(v70._0_16_,0);
    v70._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v48 + 0x28,*((a1 as i64 + 0x250) as *mut u32),*((a1 as i64 + 0x254) as *mut u32));
    if (SUB168(v70._0_16_,0) == 0 || ((**((SUB168(v70._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18), CONCAT44(v201,v200) != -0x65e1c290a944f065 || CONCAT44(v199,v18) != 0xb928a51cb515415)) {
      /* kuna: unstructured goto to label_1007ad6a8 */ panic!("kuna: unstructured goto to label_1007ad6a8");
    }
    __RNvMs1_NtCsf6Ugp14WWaS_9delta_app16repository_storeNtB5_15RepositoryStore4name(&mut v17,SUB168(v70._0_16_,0),&mut v16);
    v97 = (v17 as u32) as u8;
    if v17 as u32 & 0xff != 0xff { // branch-flip
      v9._4_4_ = v17._4_4_;
      v9._0_4_ = v17 as u32;
      v9._8_7_ = v150;
      v9[0xf] = v151;
      v201 = SUB164(v9._0_16_,0xc);
      v200 = v150 as u32;
      v199 = v17._4_4_;
      v18 = v17 as u32;
      v203 = (CONCAT17(v154,CONCAT61(v153,v152)) >> 0x20) as u32;
      v202 = CONCAT61(v153,v152) as u32;
      if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v18,&mut v19) == 0 {
        v111[6] = v151;
        v111._0_6_ = ((v150 as [u8; 7]) >> 8) as [u8; 6];
        v110 = CONCAT17(v150 as u8,CONCAT43(v17._4_4_,v17._1_3_));
        v113 = (CONCAT17(v154,CONCAT61(v153,v152)) >> 8) as [u8; 7];
        v112 = v152;
        /* kuna: unstructured goto to label_1007ab2a4 */ panic!("kuna: unstructured goto to label_1007ab2a4");
      }
      if 0x19 <= (v18 as u8) {
        v40 = *(CONCAT44(v201,v200) as *mut i64);
        *(CONCAT44(v201,v200) as *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v18 as u64 | 8);
          v97 = 0xff;
          v3 = v97;
          v97 = 0xff;
          if *((a1 as i64 + 0x1c8) as *mut i64) == 0 {
            v47 = 0;
            /* kuna: unstructured goto to label_1007ab518 */ panic!("kuna: unstructured goto to label_1007ab518");
          }
          /* kuna: unstructured goto to label_1007ab2b0 */ panic!("kuna: unstructured goto to label_1007ab2b0");
        }
      }
      v40 = *((a1 as i64 + 0x1c8) as *mut i64);
      v97 = 0xff;
    }
    else {
// label_1007ab2a4:
      v40 = *((a1 as i64 + 0x1c8) as *mut i64);
    }
    v47 = 0;
    v3 = v97;
    if v40 == 0 {
      /* kuna: unstructured goto to label_1007ab518 */ panic!("kuna: unstructured goto to label_1007ab518");
    }
  }
// label_1007ab2b0:
  v97 = v3;
  v52 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs8hsSsqM5tuH_9delta_app11thread_list10SectionKeyEB1J_(a1 as i64 + 0x1d0,a2);
  v40 = *((a1 as i64 + 0x1b0) as *mut i64);
  v55 = *((a1 as i64 + 0x1b8) as *mut u64);
  v51 = (v52 >> 0x39) as u8;
  v64 = a2[2];
  v47 = v64 as u32;
  if v47 != 3 { // branch-flip
    v41 = 0;
    v52 &= v55;
    v4 = (v40 + v52) as *mut u8;
    v72 = *v4;
    v35 = v4[1];
    v73 = v4[2];
    v74 = v4[3];
    v75 = v4[4];
    v76 = v4[5];
    v77 = v4[6];
    v79 = v4[7];
    v42 = CONCAT17(-(v79 == v51),CONCAT16(-(v77 == v51),CONCAT15(-(v76 == v51),CONCAT14(-(v75 == v51),CONCAT13(-(v74 == v51),CONCAT12(-(v73 == v51),CONCAT11(-(v35 == v51),-(v72 == v51)))))))) & 0x8080808080808080;
// label_1007ab40c:
    if v42 != 0 {
      v53 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
      v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
      v53 = v52 + ((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) & v55;
      v63 = v40 + v53 * -0x30;
      v65 = *((v63 + -0x30) as *mut *mut u32);
      v46 = v65 as i64 - 2;
      if CARRY8(!(*((v63 + -0x28) as *mut i64) + (v65 > (0x1 as *mut u32)) as u64),(v65 <= (0x1 as *mut u32)) as u64) {
        v46 = 7;
      }
      if v39 == v46 {
        v46 = -v53;
        if 6 <= v39 { // branch-flip
          if v39 != 6 { // branch-flip
            if v39 != 7 {
              /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
            }
            if v67 == v65 {
              if (v65 as u32 | v66) & 1 == 0 {
                /* kuna: unstructured goto to label_1007ab490 */ panic!("kuna: unstructured goto to label_1007ab490");
              }
              /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
            }
          }
          else if *((v63 + -0x20) as *mut u8) as u32 == v47 & 0xff {
            /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
          }
        }
        else if v39 != 3 { // branch-flip
          if (v39 != 5 || (*((v63 + -0x20) as *mut u32) == v47)) {
            /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
          }
        }
        else {
// label_1007ab490:
          if a2[3] == *((v63 + -0x18) as *mut u64) && v64 == *((v63 + -0x20) as *mut u64) {
            /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
          }
        }
      }
      v42 = v42 - 1 & v42;
      /* kuna: unstructured goto to label_1007ab40c */ panic!("kuna: unstructured goto to label_1007ab40c");
    }
    if NEON_umaxv(CONCAT17(-(v79 == 0xff),CONCAT16(-(v77 == 0xff),CONCAT15(-(v76 == 0xff),CONCAT14(-(v75 == 0xff),CONCAT13(-(v74 == 0xff),CONCAT12(-(v73 == 0xff),CONCAT11(-(v35 == 0xff),-(v72 == 0xff)))))))),1) & 1 == 0 {
      v41 += 8;
      v52 = v52 + v41 & v55;
      v4 = (v40 + v52) as *mut u8;
      v72 = *v4;
      v35 = v4[1];
      v73 = v4[2];
      v74 = v4[3];
      v75 = v4[4];
      v76 = v4[5];
      v77 = v4[6];
      v79 = v4[7];
      v42 = CONCAT17(-(v79 == v51),CONCAT16(-(v77 == v51),CONCAT15(-(v76 == v51),CONCAT14(-(v75 == v51),CONCAT13(-(v74 == v51),CONCAT12(-(v73 == v51),CONCAT11(-(v35 == v51),-(v72 == v51)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1007ab40c */ panic!("kuna: unstructured goto to label_1007ab40c");
    }
  }
  else {
    v41 = 0;
    v52 &= v55;
    v4 = (v40 + v52) as *mut u8;
    v72 = *v4;
    v35 = v4[1];
    v73 = v4[2];
    v74 = v4[3];
    v75 = v4[4];
    v76 = v4[5];
    v77 = v4[6];
    v79 = v4[7];
    v42 = CONCAT17(-(v79 == v51),CONCAT16(-(v77 == v51),CONCAT15(-(v76 == v51),CONCAT14(-(v75 == v51),CONCAT13(-(v74 == v51),CONCAT12(-(v73 == v51),CONCAT11(-(v35 == v51),-(v72 == v51)))))))) & 0x8080808080808080;
// label_1007ab300:
    if v42 != 0 {
      v53 = (v42 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v42 >> 7 & 0xff00ff00ff00ff) << 8;
      v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
      v53 = v52 + ((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) & v55;
      v63 = v40 + v53 * -0x30;
      v65 = *((v63 + -0x30) as *mut *mut u32);
      v46 = v65 as i64 - 2;
      if CARRY8(!(*((v63 + -0x28) as *mut i64) + (v65 > (0x1 as *mut u32)) as u64),(v65 <= (0x1 as *mut u32)) as u64) {
        v46 = 7;
      }
      if v39 == v46 {
        v46 = -v53;
        if 6 <= v39 { // branch-flip
          if v39 != 6 {
            if v39 != 7 {
              /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
            }
            if v67 == v65 {
              if (v65 as u32 | v66) & 1 == 0 {
                /* kuna: unstructured goto to label_1007ab390 */ panic!("kuna: unstructured goto to label_1007ab390");
              }
              /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
            }
          }
        }
        else if v39 != 3 { // branch-flip
          if (v39 != 5 || ((*((v63 + -0x20) as *mut i32) == 3 && (*((v63 + -0x1c) as *mut i32) == (v64 >> 0x20) as i32)))) {
            /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
          }
        }
        else {
// label_1007ab390:
          if a2[3] == *((v63 + -0x18) as *mut u64) && v64 == *((v63 + -0x20) as *mut u64) {
            /* kuna: unstructured goto to label_1007ab4f0 */ panic!("kuna: unstructured goto to label_1007ab4f0");
          }
        }
      }
      v42 = v42 - 1 & v42;
      /* kuna: unstructured goto to label_1007ab300 */ panic!("kuna: unstructured goto to label_1007ab300");
    }
    if NEON_umaxv(CONCAT17(-(v79 == 0xff),CONCAT16(-(v77 == 0xff),CONCAT15(-(v76 == 0xff),CONCAT14(-(v75 == 0xff),CONCAT13(-(v74 == 0xff),CONCAT12(-(v73 == 0xff),CONCAT11(-(v35 == 0xff),-(v72 == 0xff)))))))),1) & 1 == 0 {
      v41 += 8;
      v52 = v52 + v41 & v55;
      v4 = (v40 + v52) as *mut u8;
      v72 = *v4;
      v35 = v4[1];
      v73 = v4[2];
      v74 = v4[3];
      v75 = v4[4];
      v76 = v4[5];
      v77 = v4[6];
      v79 = v4[7];
      v42 = CONCAT17(-(v79 == v51),CONCAT16(-(v77 == v51),CONCAT15(-(v76 == v51),CONCAT14(-(v75 == v51),CONCAT13(-(v74 == v51),CONCAT12(-(v73 == v51),CONCAT11(-(v35 == v51),-(v72 == v51)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1007ab300 */ panic!("kuna: unstructured goto to label_1007ab300");
    }
  }
  v47 = 0;
// label_1007ab518:
  v51 = v47 as u8 & 1;
  if a4 & 1 != 0 { // branch-flip
    v96 = 0;
    v94 = 0x8d;
    v95 = 0x36;
  }
  else {
    if v47 & 1 != 0 { // branch-flip
      v64 = a2[2];
      v55 = v39 * 0x517cc1b727220a95;
      if 6 <= v39 { // branch-flip
        if v39 == 6 {
          v55 = v64 & 0xff ^ 0x1d91495d5987efdd;
          /* kuna: unstructured goto to label_1007ab640 */ panic!("kuna: unstructured goto to label_1007ab640");
        }
        if (v39 == 7 && (v55 = (v67 as u64 ^ 0x4d2980423dc94267) * 0x517cc1b727220a95, v67 as u64 & 1 == 0)) {
          /* kuna: unstructured goto to label_1007ab5fc */ panic!("kuna: unstructured goto to label_1007ab5fc");
        }
      }
      else if v39 != 3 { // branch-flip
        if v39 == 5 {
          v52 = v64 & 0xffffffff ^ 0xedf9127875469d32;
          v55 = v52 * 0x517cc1b727220a95;
          if v64 as i32 == 3 {
            v55 = (v55 >> 0x3b | v52 * 0x2f9836e4e44152a0) ^ v64 >> 0x20;
            v55 *= 0x517cc1b727220a95; // crossjump-dupe
          }
        }
      }
      else {
// label_1007ab5fc:
        v64 ^= v55 >> 0x3b | v55 << 5;
        v55 = a2[3] ^ (v64 * 0x517cc1b727220a95 >> 0x3b | v64 * 0x2f9836e4e44152a0);
// label_1007ab640:
        v55 *= 0x517cc1b727220a95;
      }
      v40 = ((a4 & 0xff0000 != 0) as u64 ^ (v55 >> 0x3b | v55 << 5)) * 0x517cc1b727220a95;
      v202 = CONCAT31(v202._1_3_,0x18);
      v208 = 0;
      v207 = 0;
      v206 = 0x19;
      v205 = 0;
      v204 = 0x107781109;
      v201 = ((v40 as u64) >> 0x20) as u32;
      v200 = v40 as u32;
      v18 = CONCAT31(v18._1_3_,5);
      __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList24render_running_indicator(&mut v17,&mut v18,a5,v48);
      __RNvXs3_NtCsknDSj2gI8Pz_4gpui4viewINtNtNtB7_3app10entity_map6EntityNtNtCs8hsSsqM5tuH_9delta_app11thread_list16RunningIndicatorENtNtB7_7element11IntoElement16into_any_elementB16_(&mut v18,&mut v17);
      v96 = CONCAT44(v199,v18);
      v14._4_4_ = v201;
      v14._0_4_ = v200;
      v14._8_4_ = v202;
      v14._12_4_ = v203;
    }
    else {
      if v47 >> 1 & 1 != 0 {
        v64 = a2[2];
        v55 = v39 * 0x517cc1b727220a95;
        if 6 <= v39 { // branch-flip
          if v39 == 6 {
            v55 = v64 & 0xff ^ 0x1d91495d5987efdd;
            /* kuna: unstructured goto to label_1007ab6d0 */ panic!("kuna: unstructured goto to label_1007ab6d0");
          }
          if (v39 == 7 && (v55 = (v67 as u64 ^ 0x4d2980423dc94267) * 0x517cc1b727220a95, v67 as u64 & 1 == 0)) {
            /* kuna: unstructured goto to label_1007ab628 */ panic!("kuna: unstructured goto to label_1007ab628");
          }
        }
        else if v39 != 3 { // branch-flip
          if v39 == 5 {
            v52 = v64 & 0xffffffff ^ 0xedf9127875469d32;
            v55 = v52 * 0x517cc1b727220a95;
            if v64 as i32 == 3 {
              v55 = (v55 >> 0x3b | v52 * 0x2f9836e4e44152a0) ^ v64 >> 0x20;
              v55 *= 0x517cc1b727220a95; // crossjump-dupe
            }
          }
        }
        else {
// label_1007ab628:
          v64 ^= v55 >> 0x3b | v55 << 5;
          v55 = a2[3] ^ (v64 * 0x517cc1b727220a95 >> 0x3b | v64 * 0x2f9836e4e44152a0);
// label_1007ab6d0:
          v55 *= 0x517cc1b727220a95;
        }
        __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v20,0x3c);
        v116 = 0x3f400000;
        v115._0_16_ = *((*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v48) as *mut i64) + 0x4ec) as *mut [u8; 16]);
        v114 = 4;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v21,0x107781052,6);
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v18,0x10952f138);
        if v22[0] != 0xff {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8hsSsqM5tuH_9delta_app(v22);
        }
        v22[0] = 0x5;
        v221 = 0x18;
        v222 = 0x1077810f1;
        v223 = 0x18;
        v220 = ((a4 & 0xff0000 != 0) as u64 ^ (v55 >> 0x3b | v55 << 5)) * 0x517cc1b727220a95;
        memcpy(&mut v17,&mut v18,0x3f8);
        memcpy(v23,v24,0x130);
        *((v224 + 0x1e8) as *mut u64) = 0x3fb0000000000001;
        *((v224 + 0x1f0) as *mut u64) = 0x3fb0000000000001;
        v159 = v224;
        *((v224 + 0x27c) as *mut u8) = 4;
        __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v18,v20,0x1095112a8);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v25,&mut v18);
        memcpy(&mut v16,&mut v17,0x530);
        if v21 != 0xff {
          memcpy(&mut v18,&mut v17,0x530);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
          if v62 == core::ptr::null_mut__ {
// label_1007ad678:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_1007ad684:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_1007ad690:
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10774caaa,0x34,0x1095169b0);
// label_1007ad6a8:
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bef6,0x2c,0x10952dc68);
            __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bf22,0x1f,0x10952dc68); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v67); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v68._8_8_ = 1;
          v68._0_8_ = 1;
          v8._1_7_ = v145;
          v8[0] = v21;
          v8._8_8_ = v146;
          *v62 = v68._0_16_;
          v62[1] = v8._0_16_;
          *(v62[2] as *mut u64) = v147;
          if (v219 != 0x2 && (v40 = *(*v26 as *mut i64) + -1, *(*v26 as *mut i64) = v40, v40 == 0)) {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v26);
          }
          v26 = v62;
          v218 = 0x109509f48;
          v219 = b'\0';
          memcpy(&mut v16,&mut v18,0x530);
        }
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs8hsSsqM5tuH_9delta_app(&mut v18,&mut v16);
        v96 = CONCAT44(v199,v18);
        v14._4_4_ = v201;
        v14._0_4_ = v200;
        v14._8_4_ = v202;
        v14._12_4_ = v203;
        v94 = 0x8a;
        v95 = 0x39;
        /* kuna: unstructured goto to label_1007ab8fc */ panic!("kuna: unstructured goto to label_1007ab8fc");
      }
      v96 = 0;
    }
    v94 = 0x8a;
    v95 = 0x39;
  }
// label_1007ab8fc:
  v62 = (v2 as u64) as *mut [u8; 16];
  v72 = *(&mut a3[1] as *mut u8) - 4;
  if *(&mut a3[1] as *mut u8) <= 3 {
    v72 = 1;
  }
  if (v72 != 0 && ((v72 != 3 || (*(a3 as *mut u8) & 1 == 0)))) {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v27,0x107781122,0xe);
    v64 = 0;
    v40 = *((a1 as i64 + 0x3f8) as *mut i64);
  }
  else {
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v27,0x107781130,0x15);
    v64 = 1;
    v40 = *((a1 as i64 + 0x3f8) as *mut i64);
  }
  v59 = a2;
  if v40 != 0 {
    v52 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs8hsSsqM5tuH_9delta_app11thread_list10SectionKeyEB1J_(a1 as i64 + 0x400,a2);
    v42 = *((a1 as i64 + 1000) as *mut u64);
    v40 = *((a1 as i64 + 0x3e0) as *mut i64);
    v35 = (v52 >> 0x39) as u8;
    v55 = a2[2];
    v47 = v55 as u32;
    if v47 != 3 { // branch-flip
      v41 = 0;
      v52 &= v42;
      v4 = (v40 + v52) as *mut u8;
      v73 = *v4;
      v74 = v4[1];
      v75 = v4[2];
      v76 = v4[3];
      v77 = v4[4];
      v79 = v4[5];
      v78 = v4[6];
      v80 = v4[7];
      v53 = CONCAT17(-(v80 == v35),CONCAT16(-(v78 == v35),CONCAT15(-(v79 == v35),CONCAT14(-(v77 == v35),CONCAT13(-(v76 == v35),CONCAT12(-(v75 == v35),CONCAT11(-(v74 == v35),-(v73 == v35)))))))) & 0x8080808080808080;
// label_1007abad4:
      if v53 != 0 {
        v54 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
        v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
        v54 = v52 + ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) & v42;
        v63 = v40 + v54 * -0x30;
        v65 = *((v63 + -0x30) as *mut *mut u32);
        v46 = v65 as i64 - 2;
        if CARRY8(!(*((v63 + -0x28) as *mut i64) + (v65 > (0x1 as *mut u32)) as u64),(v65 <= (0x1 as *mut u32)) as u64) {
          v46 = 7;
        }
        if v39 == v46 {
          v46 = -v54;
          if 6 <= v39 { // branch-flip
            if v39 != 6 { // branch-flip
              if v39 != 7 {
                /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
              }
              if v67 == v65 {
                if (v65 as u32 | v66) & 1 == 0 {
                  /* kuna: unstructured goto to label_1007abb58 */ panic!("kuna: unstructured goto to label_1007abb58");
                }
                /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
              }
            }
            else if *((v63 + -0x20) as *mut u8) as u32 == v47 & 0xff {
              /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
            }
          }
          else if v39 != 3 { // branch-flip
            if (v39 != 5 || (*((v63 + -0x20) as *mut u32) == v47)) {
              /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
            }
          }
          else {
// label_1007abb58:
            if a2[3] == *((v63 + -0x18) as *mut u64) && v55 == *((v63 + -0x20) as *mut u64) {
              /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
            }
          }
        }
        v53 = v53 - 1 & v53;
        /* kuna: unstructured goto to label_1007abad4 */ panic!("kuna: unstructured goto to label_1007abad4");
      }
      if NEON_umaxv(CONCAT17(-(v80 == 0xff),CONCAT16(-(v78 == 0xff),CONCAT15(-(v79 == 0xff),CONCAT14(-(v77 == 0xff),CONCAT13(-(v76 == 0xff),CONCAT12(-(v75 == 0xff),CONCAT11(-(v74 == 0xff),-(v73 == 0xff)))))))),1) & 1 == 0 {
        v41 += 8;
        v52 = v52 + v41 & v42;
        v4 = (v40 + v52) as *mut u8;
        v73 = *v4;
        v74 = v4[1];
        v75 = v4[2];
        v76 = v4[3];
        v77 = v4[4];
        v79 = v4[5];
        v78 = v4[6];
        v80 = v4[7];
        v53 = CONCAT17(-(v80 == v35),CONCAT16(-(v78 == v35),CONCAT15(-(v79 == v35),CONCAT14(-(v77 == v35),CONCAT13(-(v76 == v35),CONCAT12(-(v75 == v35),CONCAT11(-(v74 == v35),-(v73 == v35)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1007abad4 */ panic!("kuna: unstructured goto to label_1007abad4");
      }
    }
    else {
      v41 = 0;
      v52 &= v42;
      v4 = (v40 + v52) as *mut u8;
      v73 = *v4;
      v74 = v4[1];
      v75 = v4[2];
      v76 = v4[3];
      v77 = v4[4];
      v79 = v4[5];
      v78 = v4[6];
      v80 = v4[7];
      v53 = CONCAT17(-(v80 == v35),CONCAT16(-(v78 == v35),CONCAT15(-(v79 == v35),CONCAT14(-(v77 == v35),CONCAT13(-(v76 == v35),CONCAT12(-(v75 == v35),CONCAT11(-(v74 == v35),-(v73 == v35)))))))) & 0x8080808080808080;
// label_1007ab9c8:
      if v53 != 0 {
        v54 = (v53 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v53 >> 7 & 0xff00ff00ff00ff) << 8;
        v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
        v54 = v52 + ((LZCOUNT(v54 >> 0x20 | v54 << 0x20) as u64) >> 3) & v42;
        v63 = v40 + v54 * -0x30;
        v65 = *((v63 + -0x30) as *mut *mut u32);
        v46 = v65 as i64 - 2;
        if CARRY8(!(*((v63 + -0x28) as *mut i64) + (v65 > (0x1 as *mut u32)) as u64),(v65 <= (0x1 as *mut u32)) as u64) {
          v46 = 7;
        }
        if v39 == v46 {
          v46 = -v54;
          if 6 <= v39 { // branch-flip
            if v39 != 6 {
              if v39 != 7 {
                /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
              }
              if v67 == v65 {
                if (v65 as u32 | v66) & 1 == 0 {
                  /* kuna: unstructured goto to label_1007aba58 */ panic!("kuna: unstructured goto to label_1007aba58");
                }
                /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
              }
            }
          }
          else if v39 != 3 { // branch-flip
            if (v39 != 5 || ((*((v63 + -0x20) as *mut i32) == 3 && (*((v63 + -0x1c) as *mut i32) == (v55 >> 0x20) as i32)))) {
              /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
            }
          }
          else {
// label_1007aba58:
            if a2[3] == *((v63 + -0x18) as *mut u64) && v55 == *((v63 + -0x20) as *mut u64) {
              /* kuna: unstructured goto to label_1007abbd8 */ panic!("kuna: unstructured goto to label_1007abbd8");
            }
          }
        }
        v53 = v53 - 1 & v53;
        /* kuna: unstructured goto to label_1007ab9c8 */ panic!("kuna: unstructured goto to label_1007ab9c8");
      }
      if NEON_umaxv(CONCAT17(-(v80 == 0xff),CONCAT16(-(v78 == 0xff),CONCAT15(-(v79 == 0xff),CONCAT14(-(v77 == 0xff),CONCAT13(-(v76 == 0xff),CONCAT12(-(v75 == 0xff),CONCAT11(-(v74 == 0xff),-(v73 == 0xff)))))))),1) & 1 == 0 {
        v41 += 8;
        v52 = v52 + v41 & v42;
        v4 = (v40 + v52) as *mut u8;
        v73 = *v4;
        v74 = v4[1];
        v75 = v4[2];
        v76 = v4[3];
        v77 = v4[4];
        v79 = v4[5];
        v78 = v4[6];
        v80 = v4[7];
        v53 = CONCAT17(-(v80 == v35),CONCAT16(-(v78 == v35),CONCAT15(-(v79 == v35),CONCAT14(-(v77 == v35),CONCAT13(-(v76 == v35),CONCAT12(-(v75 == v35),CONCAT11(-(v74 == v35),-(v73 == v35)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1007ab9c8 */ panic!("kuna: unstructured goto to label_1007ab9c8");
      }
    }
  }
  v55 = 0;
  v35 = 0;
  v40 = *((a1 as i64 + 0x660) as *mut i64);
  v52 = *((v40 + 0x10) as *mut u64);
// label_1007abc6c:
  if 0x7fffffffffffffff <= v52 {
    /* kuna: unstructured goto to label_1007ad5fc */ panic!("kuna: unstructured goto to label_1007ad5fc");
  }
  *((v40 + 0x10) as *mut u64) = v52 + 1;
  v36 = 0;
  if *((v40 + 0x18) as *mut i64) != 0 {
    if 0x7fffffffffffffff <= *((*((v40 + 0x28) as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_1007ad608 */ panic!("kuna: unstructured goto to label_1007ad608");
    }
    v36 = *((*((v40 + 0x28) as *mut i64) + 0x18) as *mut i32) != 0;
  }
  *((v40 + 0x10) as *mut u64) = v52;
  v40 = *((a1 as i64 + 0x668) as *mut i64);
  v52 = *((v40 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v52 {
    /* kuna: unstructured goto to label_1007ad5fc */ panic!("kuna: unstructured goto to label_1007ad5fc");
  }
  *((v40 + 0x10) as *mut u64) = v52 + 1;
  v37 = 0;
  if *((v40 + 0x18) as *mut i64) != 0 {
    if 0x7fffffffffffffff <= *((*((v40 + 0x28) as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_1007ad608 */ panic!("kuna: unstructured goto to label_1007ad608");
    }
    v37 = *((*((v40 + 0x28) as *mut i64) + 0x18) as *mut i32) != 0;
  }
  *((v40 + 0x10) as *mut u64) = v52;
  v40 = *((a1 as i64 + 0x670) as *mut i64);
  v52 = *((v40 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v52 {
    /* kuna: unstructured goto to label_1007ad5fc */ panic!("kuna: unstructured goto to label_1007ad5fc");
  }
  *((v40 + 0x10) as *mut u64) = v52 + 1;
  v38 = 0;
  if *((v40 + 0x18) as *mut i64) != 0 {
    if 0x7fffffffffffffff <= *((*((v40 + 0x28) as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_1007ad608 */ panic!("kuna: unstructured goto to label_1007ad608");
    }
    v38 = *((*((v40 + 0x28) as *mut i64) + 0x18) as *mut i32) != 0;
  }
  *((v40 + 0x10) as *mut u64) = v52;
  v91 = v35;
  if 2 <= v72 as u32 - 1 {
    if v72 != 0 { // branch-flip
      if v35 != 0 { // branch-flip
        v91 = 1;
      }
      else {
        v91 = (v36 | v37) & *(a3 as *mut u8);
      }
    }
    else {
      v91 = v36 | v38;
    }
  }
  v59 = (a1 as i64 + 0x5d9) as *mut u64;
  v119._0_16_ = *((*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v48) as *mut i64) + 0x3ec) as *mut [u8; 16]);
  v120._0_16_ = *((*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v48) as *mut i64) + 0x5ec) as *mut [u8; 16]);
  if v39 != 3 { // branch-flip
    v89 = 0;
    v90 = 0;
  }
  else {
    v84 = a2[2];
    v88 = a2[3];
    if (*((a1 as i64 + 0x681) as *mut u8) != b'\0' || (*((a1 as i64 + 0x68a) as *mut u64) != v88 || *((a1 as i64 + 0x682) as *mut u64) != v84)) {
      v90 = 0;
    }
    else {
      v90 = *((v48 + 0x1d8) as *mut u8) != 0xfe;
    }
    v89 = 1;
  }
  v92 = v55;
  if v19 == 0x19 {
    /* kuna: unstructured goto to label_1007ad620 */ panic!("kuna: unstructured goto to label_1007ad620");
  }
  v5._1_7_ = v102;
  v5[0] = v19;
  v5._8_8_ = v103;
  v136 = v104;
  loop {
    if (v58 != 0xffffffffffffffff && (v40 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v40 + 1, v40 <= -1)) {
      (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
      return;
    }
    v70._0_16_ = *(&mut a6[3] as *mut [u8; 16]);
    v156 = SUB161(v70._0_16_,0xf);
    v155 = SUB167(v70._0_16_,8);
    v154 = SUB161(v70._0_16_,7);
    v153 = SUB166(v70._0_16_,1);
    v152 = SUB161(v70._0_16_,0);
    v61 = SUB84(v62,0);
    v151 = (v58 >> 0x38) as u8;
    v3 = v151;
    v150 = v58 as [u8; 7];
    v15 = v150;
    v17._0_4_ = v1;
    v17._4_4_ = v61;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v18,&mut v17);
    if v18 == 0 {
      /* kuna: unstructured goto to label_1007ad690 */ panic!("kuna: unstructured goto to label_1007ad690");
    }
    v138 = v200;
    v137 = v199;
    v139 = v201;
    v143 = v205;
    v142 = v204;
    v141 = v203;
    v140 = v202;
    v16 = v18;
    if v58 != 0xffffffffffffffff {
      v40 = *((v58 + 8) as *mut i64);
      *((v58 + 8) as *mut i64) = v40 + -1;
      LORelease();
      if v40 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v28,&mut v16);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
    v40 = CONCAT44(v139,v138);
    if v40 != -1 {
      v41 = *((v40 + 8) as *mut i64);
      *((v40 + 8) as *mut i64) = v41 + -1;
      LORelease();
      if v41 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
      }
    }
    if (v58 != 0xffffffffffffffff && (v40 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
      (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
      return;
    }
    v70._0_16_ = *(&mut a6[3] as *mut [u8; 16]);
    v156 = SUB161(v70._0_16_,0xf);
    v155 = SUB167(v70._0_16_,8);
    v154 = SUB161(v70._0_16_,7);
    v153 = SUB166(v70._0_16_,1);
    v152 = SUB161(v70._0_16_,0);
    v17._0_4_ = v1;
    v17._4_4_ = v61;
    v150 = v15;
    v151 = v3;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v18,&mut v17);
    if v18 == 0 {
      /* kuna: unstructured goto to label_1007ad690 */ panic!("kuna: unstructured goto to label_1007ad690");
    }
    v138 = v200;
    v137 = v199;
    v139 = v201;
    v143 = v205;
    v142 = v204;
    v141 = v203;
    v140 = v202;
    v16 = v18;
    if v58 != 0xffffffffffffffff {
      v40 = *((v58 + 8) as *mut i64);
      *((v58 + 8) as *mut i64) = v40 + -1;
      LORelease();
      if v40 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v29,&mut v16);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
    v40 = CONCAT44(v139,v138);
    if v40 != -1 {
      v41 = *((v40 + 8) as *mut i64);
      *((v40 + 8) as *mut i64) = v41 + -1;
      LORelease();
      if v41 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
      }
    }
    if ((v39 != 3 || (*((a1 as i64 + 0x5d8) as *mut u8) != 0x2)) || (v59[1] != v88 || *v59 != v84)) {
      v36 = 0;
    }
    else {
      v36 = *((v48 + 0x1d8) as *mut u8) != 0xfe;
    }
    if (v58 != 0xffffffffffffffff && (v40 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
      (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
      return;
    }
    v70._0_16_ = *(&mut a6[3] as *mut [u8; 16]);
    v156 = SUB161(v70._0_16_,0xf);
    v155 = SUB167(v70._0_16_,8);
    v154 = SUB161(v70._0_16_,7);
    v153 = SUB166(v70._0_16_,1);
    v152 = SUB161(v70._0_16_,0);
    v17._0_4_ = v1;
    v17._4_4_ = v61;
    v150 = v15;
    v151 = v3;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v18,&mut v17);
    if v18 == 0 {
      /* kuna: unstructured goto to label_1007ad690 */ panic!("kuna: unstructured goto to label_1007ad690");
    }
    v138 = v200;
    v137 = v199;
    v139 = v201;
    v143 = v205;
    v142 = v204;
    v141 = v203;
    v140 = v202;
    v16 = v18;
    if v58 != 0xffffffffffffffff {
      v40 = *((v58 + 8) as *mut i64);
      *((v58 + 8) as *mut i64) = v40 + -1;
      LORelease();
      if v40 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v30,&mut v16);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
    v40 = CONCAT44(v139,v138);
    if v40 != -1 {
      v41 = *((v40 + 8) as *mut i64);
      *((v40 + 8) as *mut i64) = v41 + -1;
      LORelease();
      if v41 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
      }
    }
    if (v58 != 0xffffffffffffffff && (v40 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
      (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
      return;
    }
    v70._0_16_ = *(&mut a6[3] as *mut [u8; 16]);
    v156 = SUB161(v70._0_16_,0xf);
    v155 = SUB167(v70._0_16_,8);
    v154 = SUB161(v70._0_16_,7);
    v153 = SUB166(v70._0_16_,1);
    v152 = SUB161(v70._0_16_,0);
    v17._0_4_ = v1;
    v17._4_4_ = v61;
    v150 = v15;
    v151 = v3;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v18,&mut v17);
    if v18 == 0 {
      /* kuna: unstructured goto to label_1007ad690 */ panic!("kuna: unstructured goto to label_1007ad690");
    }
    v138 = v200;
    v137 = v199;
    v139 = v201;
    v143 = v205;
    v142 = v204;
    v141 = v203;
    v140 = v202;
    v16 = v18;
    if v58 != 0xffffffffffffffff {
      v40 = *((v58 + 8) as *mut i64);
      *((v58 + 8) as *mut i64) = v40 + -1;
      LORelease();
      if v40 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
      }
    }
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v31,&mut v16);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
    v40 = CONCAT44(v139,v138);
    if v40 != -1 {
      v41 = *((v40 + 8) as *mut i64);
      *((v40 + 8) as *mut i64) = v41 + -1;
      LORelease();
      if v41 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
      }
    }
    if (v58 != 0xffffffffffffffff && (v40 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
      (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
      return;
    }
    v131._0_16_ = *(&mut a6[3] as *mut [u8; 16]);
    v55 = v39 * 0x517cc1b727220a95;
    v66 = v64 as u32;
    if v64 & 1 != 0 { // branch-flip
      v85 = 2;
      v99 = 0x107781160;
      v87 = 0x22;
      v86 = 0x18;
// label_1007ac350:
      if 6 <= v39 { // branch-flip
        if v39 != 6 {
          if (v39 == 7 && (v55 = (v67 as u64 ^ 0x4d2980423dc94267) * 0x517cc1b727220a95, v67 as u64 & 1 == 0)) {
            /* kuna: unstructured goto to label_1007ac3c0 */ panic!("kuna: unstructured goto to label_1007ac3c0");
          }
          /* kuna: unstructured goto to label_1007ac3f8 */ panic!("kuna: unstructured goto to label_1007ac3f8");
        }
        v55 = *(&mut a2[2] as *mut u8) as u64 ^ 0x1d91495d5987efdd;
      }
      else if v39 != 3 { // branch-flip
        if v39 != 5 {
          /* kuna: unstructured goto to label_1007ac3f8 */ panic!("kuna: unstructured goto to label_1007ac3f8");
        }
        v47 = *(&mut a2[2] as *mut u32);
        if v47 != 3 { // branch-flip
          v55 = 0xedf9127875469d32;
        }
        else {
          v47 = *((a2 as i64 + 0x14) as *mut u32);
          v55 = 0x28c3216b77ecf0b8;
        }
        v55 = v47 ^ v55;
      }
      else {
// label_1007ac3c0:
        v55 = a2[2] ^ (v55 >> 0x3b | v55 << 5);
        v55 = a2[3] ^ (v55 * 0x517cc1b727220a95 >> 0x3b | v55 * 0x2f9836e4e44152a0);
      }
      v55 *= 0x517cc1b727220a95;
    }
    else {
      v87 = 0x107781145;
      v85 = 5;
      v86 = v55;
      if 5 < v39 {
        if v39 == 6 {
          v52 = *(&mut a2[2] as *mut u8) as u64 ^ 0x1d91495d5987efdd;
          /* kuna: unstructured goto to label_1007ac338 */ panic!("kuna: unstructured goto to label_1007ac338");
        }
        v99 = 0x18;
        if v39 == 7 {
          v86 = (v67 as u64 ^ 0x4d2980423dc94267) * 0x517cc1b727220a95;
          if v67 as u64 & 1 != 0 {
            v55 = v67 as u64 ^ 0x4d2980423dc94267;
            /* kuna: unstructured goto to label_1007ac304 */ panic!("kuna: unstructured goto to label_1007ac304");
          }
          v52 = a2[3];
          v42 = a2[2] ^ (v86 >> 0x3b | (v67 as u64 ^ 0x4d2980423dc94267) * 0x2f9836e4e44152a0);
          /* kuna: unstructured goto to label_1007ac330 */ panic!("kuna: unstructured goto to label_1007ac330");
        }
        /* kuna: unstructured goto to label_1007ac350 */ panic!("kuna: unstructured goto to label_1007ac350");
      }
      if v39 == 3 {
        v52 = a2[3];
        v42 = a2[2] ^ 0x8ec8a4aeacc3f7fe;
// label_1007ac330:
        v42 *= 0x517cc1b727220a95;
// label_1007ac334:
        v52 ^= v42 >> 0x3b | v42 << 5;
// label_1007ac338:
        v85 = 5;
        v99 = 0x18;
        v87 = 0x107781145;
        v86 = v52 * 0x517cc1b727220a95;
        /* kuna: unstructured goto to label_1007ac350 */ panic!("kuna: unstructured goto to label_1007ac350");
      }
      v99 = 0x18;
      v87 = 0x107781145;
      if v39 != 5 {
        /* kuna: unstructured goto to label_1007ac350 */ panic!("kuna: unstructured goto to label_1007ac350");
      }
      v47 = *(&mut a2[2] as *mut u32);
      v86 = (v47 as u64 ^ 0xedf9127875469d32) * 0x517cc1b727220a95;
      if v47 == 3 {
        v52 = *((a2 as i64 + 0x14) as *mut u32) as u64;
        v42 = 0xc146190b5bbf6785;
        /* kuna: unstructured goto to label_1007ac334 */ panic!("kuna: unstructured goto to label_1007ac334");
      }
      v55 = v47 as u64 ^ 0xedf9127875469d32;
// label_1007ac304:
      v55 *= 0x517cc1b727220a95;
      v85 = 5;
      v87 = 0x107781145;
      v99 = 0x18;
    }
// label_1007ac3f8:
    if v72 == 0 {
      v66 = 1;
    }
    v73 = (v72 == 3) & *(a3 as *mut u8);
    if (v66 & 1 != 0 || (v73 != 0)) {
      v145 = 0;
      v21 = b'\0';
      v146 = 8;
      v147 = 0;
      if v64 & 1 != 0 {
        __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList18render_filter_menu(&mut v18,a1,a6);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtBZ_12context_menu11ContextMenuEECs8hsSsqM5tuH_9delta_app(&mut v17,&mut v18);
        v64 = v147;
        if v147 == CONCAT71(v145,v21) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v21);
        }
        v49 = (v146 + v64 * 0x18) as *mut [u8; 16];
        v10._4_4_ = v17._4_4_;
        v10._0_4_ = v17 as u32;
        v10._8_7_ = v150;
        v10[0xf] = v151;
        *v49 = v10._0_16_;
        *(v49[1] as *mut u64) = CONCAT17(v154,CONCAT61(v153,v152));
        v147 = v64 + 1;
      }
      v93 = v35;
      if v72 != 0 {
        if v73 != 0 {
// label_1007acb28:
          v67 = (v73 as u64) as *mut u32;
          v64 = 0;
          v40 = **((a1 as i64 + 0x668) as *mut *mut i64);
          **((a1 as i64 + 0x668) as *mut *mut i64) = v40 + 1;
          if v40 == -1 {
            (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
            return;
          }
          v59 = *((a1 as i64 + 0x668) as *mut *mut u64);
          __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v17,0x109536c60);
          v167 = 2;
          v168 = 0x18;
          v169 = 0x10776f3bc;
          v170 = 10;
          v186 = 5;
          v187 = CONCAT11(v187._1_1_,0xff);
          v183 = 0;
          v184 = 0;
          v164 = 0xffffffff;
          v165 = 0xffffffff;
          v160 = 0;
          v185 = 0x1010101;
          v171 = 0xff;
          v172 = 0xff;
          v173 = 0xff;
          v174 = 0xff;
          v175 = 0;
          v176 = 0;
          v188 = dat_106fee0c0;
          v177 = 0;
          v178 = 0;
          v161 = 0;
          v162 = 8;
          v163 = 0;
          v179._0_16_ = ZEXT816(0);
          v182 = 0;
          v166 = 2;
          v198 = 1;
          v197 = 0xffff00cb;
          v193 = 0;
          v194 = 0xffffffff;
          v195 = 0xffffffff;
          v189 = 0xfffffffffffffffd;
          v192 = 0;
          v190 = 0;
          v191 = 2;
          v40 = *((a1 as i64 + 0x668) as *mut i64);
          v52 = *((v40 + 0x10) as *mut u64);
          v180._0_16_ = v179._0_16_;
          v181._0_16_ = v179._0_16_;
          if 0x7fffffffffffffff <= v52 {
// label_1007ad5fc:
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109543a88);
            /* kuna: unstructured goto to label_1007ad608 */ panic!("kuna: unstructured goto to label_1007ad608");
          }
          *((v40 + 0x10) as *mut u64) = v52 + 1;
          v37 = 0;
          if *((v40 + 0x18) as *mut i64) != 0 {
            if 0x7fffffffffffffff <= *((*((v40 + 0x28) as *mut i64) + 0x10) as *mut u64) {
              /* kuna: unstructured goto to label_1007ad608 */ panic!("kuna: unstructured goto to label_1007ad608");
            }
            v37 = *((*((v40 + 0x28) as *mut i64) + 0x18) as *mut i32) != 0;
          }
          *((v40 + 0x10) as *mut u64) = v52;
          v188._2_6_ = ((dat_106fee0c0 as u64) >> 0x10) as [u8; 6];
          v188._0_1_ = dat_106fee0c0 as u8;
          v188._0_2_ = CONCAT11(v37,v188 as u8);
          v50 = v188;
          v188._4_4_ = ((dat_106fee0c0 as u64) >> 0x20) as u32;
          v188._0_3_ = v50 as [u8; 3];
          v188._0_4_ = CONCAT13(v37,v188 as [u8; 3]);
          v196 = 1;
          v187 = 1;
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v33,0x10776f3c6,6);
          memcpy(&mut v18,&mut v17,0x860);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x888,8) as *mut ();
          if v43 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1007ad654 */ panic!("kuna: unstructured goto to label_1007ad654");
          }
          memcpy(v43,&mut v18,0x878);
          *((v43 as i64 + 0x878) as *mut u64) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
          if v62 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1007ad660 */ panic!("kuna: unstructured goto to label_1007ad660");
          }
          v69._8_8_ = 1;
          v69._0_8_ = 1;
          *v62 = v69._0_16_;
          v18 = CONCAT31(v18._1_3_,2);
          v200 = CONCAT31(v200._1_3_,0x18);
          v203 = 1;
          v202 = 0x776f3ad;
          v205 = 0;
          v204 = 0xf;
          v209 = v43;
          v210 = 0x10953dc80;
          v211 = v62;
          v212 = 0x10953ddb0;
          v214 = 0;
          v215 = 0;
          v216 = 0;
          v217 = 0xff;
          v213 = v59;
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtBZ_12context_menu11ContextMenuEECs8hsSsqM5tuH_9delta_app(&mut v16,&mut v18);
          v64 = v147;
          if v147 == CONCAT71(v145,v21) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v21);
          }
          v45 = (v146 + v64 * 0x18) as *mut u64;
          *v45 = CONCAT44(v137,v16);
          v45[1] = CONCAT44(v139,v138);
          v45[2] = CONCAT44(v141,v140);
          v147 = v64 + 1;
        }
// label_1007acdb0:
        v62 = CONCAT71(v145,v21) as *mut [u8; 16];
        v132 = v146;
        v133 = v147;
        /* kuna: unstructured goto to label_1007acdc0 */ panic!("kuna: unstructured goto to label_1007acdc0");
      }
      v40 = *((a1 as i64 + 0x548) as *mut i64);
      if v40 != 0 { // branch-flip
        v57 = *((a1 as i64 + 0x540) as *mut *mut u8);
        v67 = (v40 * 0x28) as *mut u32;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v67,8);
        if v64 == 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v67);
        }
        v41 = 0;
        v63 = v40;
        loop {
          if v67 as i64 - v41 == 0 {
            break;
          }
          v60 = &mut v57[0x28];
          if *v57 != 0x19 { // branch-flip
            v17._4_4_ = ((*(v57 as *mut u64) as u64) >> 0x20) as u32;
            v17._0_4_ = *(v57 as *mut u64) as u32;
            v151 = ((*(&mut v57[8] as *mut u64) as u64) >> 0x38) as u8;
            v150 = *(&mut v57[8] as *mut u64) as [u8; 7];
            v50 = *(&mut v57[0x10] as *mut u64);
            v154 = ((v50 as u64) >> 0x38) as u8;
            v153 = ((v50 as u64) >> 8) as [u8; 6];
            v152 = v50 as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v17,v57);
          }
          v62 = (v64 + v41) as *mut [u8; 16];
          v50 = *(&mut v57[0x18] as *mut u64);
          v71 = *(&mut v57[0x20] as *mut u64);
          v205 = ((v50 as u64) >> 0x38) as u8;
          v204 = v50 as [u8; 7];
          v208 = ((v71 as u64) >> 0x38) as u8;
          v207 = ((v71 as u64) >> 8) as [u8; 6];
          v206 = v71 as u8;
          v203 = (CONCAT17(v154,CONCAT61(v153,v152)) >> 0x20) as u32;
          v202 = CONCAT61(v153,v152) as u32;
          v11._4_4_ = v17._4_4_;
          v11._0_4_ = v17 as u32;
          v11._8_7_ = v150;
          v11[0xf] = v151;
          v201 = SUB164(v11._0_16_,0xc);
          v200 = v150 as u32;
          v199 = v17._4_4_;
          v18 = v17 as u32;
          *v62 = v11._0_16_;
          *(v62[1] as *mut u64) = CONCAT44(v203,v202);
          *(&mut v62[1][8] as *mut u64) = v50;
          *(v62[2] as *mut u64) = v71;
          v41 += 0x28;
          v63 -= 1;
          v57 = v60;
          if !(v63 != 0) {
            break;
          }
        }
        v62 = (v2 as u64) as *mut [u8; 16];
      }
      else {
        v64 = 8;
      }
      if (v58 != 0xffffffffffffffff && (v41 = *((v58 + 8) as *mut i64), *((v58 + 8) as *mut i64) = v41 + 1, v41 < 0)) {
        (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
        return;
      }
      v67 = (v73 as u64) as *mut u32;
      if v40 == 0 {
        v70._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v48 + 0x28,*((a1 as i64 + 0x210) as *mut u32),*((a1 as i64 + 0x214) as *mut u32));
        if (SUB168(v70._0_16_,0) == 0 || ((**((SUB168(v70._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v18), CONCAT44(v201,v200) != 0xc9d60661509f9b0 || CONCAT44(v199,v18) != -0x7d03343d044ebdfb)) {
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776bf22,0x1f,0x10952dc68);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v67);
        }
        if *((SUB168(v70._0_16_,0) + 0x388) as *mut u8) & 1 == 0 {
          /* kuna: unstructured goto to label_1007ac844 */ panic!("kuna: unstructured goto to label_1007ac844");
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v18,0x109536c60);
        v232 = 2;
        v233 = 0x18;
        v234 = 0x1077811d5;
        v235 = 0xb;
        v253 = 5;
        v254 = 0xff;
        v250 = 0;
        v251 = 0;
        v229 = 0xffffffff;
        v230 = 0xffffffff;
        v225 = 0;
        v252 = 0x1010101;
        v236 = 0xff;
        v237 = 0xff;
        v238 = 0xff;
        v239 = 0xff;
        v240 = core::ptr::null_mut__;
        v242 = 0;
        v255 = dat_106fee0c0;
        v243 = 0;
        v245 = 0;
        v226 = 0;
        v227 = 8;
        v228 = 0;
        v246._0_16_ = ZEXT816(0);
        v249 = 0;
        v231 = 2;
        v265 = 1;
        v264 = 0xffff008b;
        v260 = 0;
        v261 = 0xffffffff;
        v262 = 0xffffffff;
        v263 = 0xff;
        v256 = 0xfffffffffffffffd;
        v259 = 0;
        v257 = 0;
        v258 = 2;
        v247._0_16_ = v246._0_16_;
        v248._0_16_ = v246._0_16_;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v17,0x10776db30,0xb);
        v45 = v241;
        v49 = v240;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v62 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v62 != core::ptr::null_mut__ {
          v12._4_4_ = v17._4_4_;
          v12._0_4_ = v17 as u32;
          v12._8_7_ = v150;
          v12[0xf] = v151;
          *v62 = v12._0_16_;
          *(v62[1] as *mut u64) = CONCAT17(v154,CONCAT61(v153,v152));
          if v49 != core::ptr::null_mut__ {
            if *v45 as *mut *const () != core::ptr::null_mut__ {
              (*(*v45 as *mut *const ()))(v49);
            }
            if v45[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v45[1],v45[2]);
            }
          }
          v45 = v244;
          v40 = v243;
          v240 = v62;
          v241 = 0x1095324f0 as *mut u64;
          if v243 != 0 {
            if *v244 as *mut *const () != core::ptr::null_mut__ {
              (*(*v244 as *mut *const ()))(v243);
            }
            if v45[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v45[1],v45[2]);
            }
          }
          v243 = 1;
          v244 = 0x109534610 as *mut u64;
          __RNvXsi_NtNtNtCsEUXNfmgVVH_2ui10components6button11icon_buttonNtB5_10IconButtonNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v16,&mut v18,0x109534640);
          if v58 != 0xffffffffffffffff {
            v40 = *((v58 + 8) as *mut i64);
            *((v58 + 8) as *mut i64) = v40 + -1;
            LORelease();
            if v40 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,0x50,8);
            }
          }
// label_1007acae8:
          v64 = v147;
          if v147 == CONCAT71(v145,v21) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&mut v21);
          }
          v49 = (v146 + v64 * 0x18) as *mut [u8; 16];
          v7._4_4_ = v137;
          v7._0_4_ = v16;
          v7._8_4_ = v138;
          v7._12_4_ = v139;
          *v49 = v7._0_16_;
          *(v49[1] as *mut u64) = CONCAT44(v141,v140);
          v147 = v64 + 1;
          if v67 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1007acb28 */ panic!("kuna: unstructured goto to label_1007acb28");
          }
          /* kuna: unstructured goto to label_1007acdb0 */ panic!("kuna: unstructured goto to label_1007acdb0");
        }
        /* kuna: unstructured goto to label_1007ad684 */ panic!("kuna: unstructured goto to label_1007ad684");
      }
// label_1007ac844:
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v32,a1 as i64 + 0x210);
      v52 = **((a1 as i64 + 0x670) as *mut *mut u64);
      **((a1 as i64 + 0x670) as *mut *mut u64) = v52 + 1;
      if 0xffffffffffffffff <= v52 {
        (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
        return;
      }
      v44 = *((a1 as i64 + 0x670) as *mut *mut u64);
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v17,0x109536c60);
      v167 = 2;
      v168 = 0x18;
      v169 = 0x1077811d5;
      v170 = 0xb;
      v186 = 5;
      v187 = CONCAT11(v187._1_1_,0xff);
      v183 = 0;
      v184 = 0;
      v164 = 0xffffffff;
      v165 = 0xffffffff;
      v160 = 0;
      v185 = 0x1010101;
      v171 = 0xff;
      v172 = 0xff;
      v173 = 0xff;
      v174 = 0xff;
      v175 = 0;
      v176 = 0;
      v188 = dat_106fee0c0;
      v177 = 0;
      v178 = 0;
      v161 = 0;
      v162 = 8;
      v163 = 0;
      v179._0_16_ = ZEXT816(0);
      v182 = 0;
      v166 = 2;
      v198 = 1;
      v197 = 0xffff008b;
      v193 = 0;
      v194 = 0xffffffff;
      v195 = 0xffffffff;
      v189 = 0xfffffffffffffffd;
      v192 = 0;
      v190 = 0;
      v191 = 2;
      v41 = *((a1 as i64 + 0x670) as *mut i64);
      v52 = *((v41 + 0x10) as *mut u64);
      v59 = &mut v17;
      v180._0_16_ = v179._0_16_;
      v181._0_16_ = v179._0_16_;
      if 0x7fffffffffffffff <= v52 {
        /* kuna: unstructured goto to label_1007ad5fc */ panic!("kuna: unstructured goto to label_1007ad5fc");
      }
      *((v41 + 0x10) as *mut u64) = v52 + 1;
      if *((v41 + 0x18) as *mut i64) == 0 {
        v37 = 0;
// label_1007ac9ac:
        *((v41 + 0x10) as *mut u64) = v52;
        v188._2_6_ = ((dat_106fee0c0 as u64) >> 0x10) as [u8; 6];
        v188._0_1_ = dat_106fee0c0 as u8;
        v188._0_2_ = CONCAT11(v37,v188 as u8);
        v50 = v188;
        v188._4_4_ = ((dat_106fee0c0 as u64) >> 0x20) as u32;
        v188._0_3_ = v50 as [u8; 3];
        v188._0_4_ = CONCAT13(v37,v188 as [u8; 3]);
        v196 = 1;
        v187 = 1;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v33,0x10776db30,0xb);
        memcpy(&mut v18,&mut v17,0x860);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x888,8) as *mut ();
        if v43 != core::ptr::null_mut__ {
          memcpy(v43,&mut v18,0x878);
          *((v43 as i64 + 0x878) as *mut u64) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut [u8; 16];
          if v49 != core::ptr::null_mut__ {
            *(*v49 as *mut u64) = 1;
            *(&mut (*v49)[8] as *mut u64) = 1;
            *(&mut v49[2][8] as *mut u64) = v32;
            *(v49[3] as *mut u64) = v148;
            *(v49[1] as *mut i64) = v40;
            *(&mut v49[1][8] as *mut u64) = v64;
            *(v49[2] as *mut i64) = v40;
            *(&mut v49[3][8] as *mut [u8; 16]) = v149._0_16_;
            *(&mut v49[4][8] as *mut u32) = v1;
            *(&mut v49[4][0xc] as *mut i32) = v62 as i32;
            *(v49[5] as *mut u64) = v58;
            *(&mut v49[5][8] as *mut [u8; 16]) = *(&mut a6[3] as *mut [u8; 16]);
            v18 = CONCAT31(v18._1_3_,2);
            v200 = CONCAT31(v200._1_3_,0x18);
            v203 = 1;
            v202 = 0x776b910;
            v205 = 0;
            v204 = 0x10;
            v209 = v43;
            v210 = 0x10953e1a0;
            v211 = v49;
            v212 = 0x10953e230;
            v214 = 0;
            v215 = 0;
            v216 = 0;
            v217 = 0xff;
            v213 = v44;
            __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_picker14WorktreePickerEEB20_(&mut v16,&mut v18);
            /* kuna: unstructured goto to label_1007acae8 */ panic!("kuna: unstructured goto to label_1007acae8");
          }
          /* kuna: unstructured goto to label_1007ad66c */ panic!("kuna: unstructured goto to label_1007ad66c");
        }
        /* kuna: unstructured goto to label_1007ad654 */ panic!("kuna: unstructured goto to label_1007ad654");
      }
      if *((*((v41 + 0x28) as *mut i64) + 0x10) as *mut u64) <= 0x7ffffffffffffffe {
        v37 = *((*((v41 + 0x28) as *mut i64) + 0x18) as *mut i32) != 0;
        /* kuna: unstructured goto to label_1007ac9ac */ panic!("kuna: unstructured goto to label_1007ac9ac");
      }
// label_1007ad608:
      v35 = v93;
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109542f38);
      v65 = a0;
    }
    else {
      v62 = 0xffffffffffffffff as *mut [u8; 16];
// label_1007acdc0:
      v64 = 0;
      v37 = v39 == 3;
      v38 = a4 & 0xff0000 != 0;
      a1 = (v38 as u64) as *mut ();
      v66 = a4 >> 8 & 1;
      v59 = (v66 as u64) as *mut u64;
      v3 = v66 as u8; // branch-flip
      v100 = SUB168(v6._0_16_,0);
      v101 = SUB168(v6._0_16_,8);
      v201._0_3_ = ((v31 as u64) >> 0x28) as [u8; 3];
      v199._3_1_ = v31 as u8;
      v200 = ((v31 as u64) >> 8) as u32;
      v203._0_3_ = ((v128 as u64) >> 0x28) as [u8; 3];
      v201._3_1_ = v128 as u8;
      v202 = ((v128 as u64) >> 8) as u32;
      v203._3_1_ = v129 as u8;
      v204 = ((v129 as u64) >> 8) as [u8; 7];
      v205 = v130 as u8;
      v206 = ((v130 as u64) >> 8) as u8;
      v207 = ((v130 as u64) >> 0x10) as [u8; 6];
      v17._7_1_ = v28 as u8;
      v150 = ((v28 as u64) >> 8) as [u8; 7];
      v151 = v121 as u8;
      v152 = ((v121 as u64) >> 8) as u8;
      v153 = ((v121 as u64) >> 0x10) as [u8; 6];
      v154 = v122 as u8;
      v155 = ((v122 as u64) >> 8) as [u8; 7];
      v156 = v123 as u8;
      v157 = ((v123 as u64) >> 8) as [u8; 7];
      v141._0_3_ = SUB163(v29._0_16_,0xd);
      v137._3_1_ = SUB161(v29._0_16_,0);
      v138 = SUB164(v29._0_16_,1);
      v139 = SUB164(v29._0_16_,5);
      v140 = SUB164(v29._0_16_,9);
      v141._3_1_ = SUB161(v124._0_16_,0);
      v143 = SUB161(v124._0_16_,8);
      v142 = SUB167(v124._0_16_,1);
      v144 = SUB167(v124._0_16_,9);
      v67 = a0;
      if 2 <= v72 {
        if v72 != 2 { // branch-flip
// label_1007ad308:
          v65 = &mut v16;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2b0,0x10) as *mut u64;
          if v44 != core::ptr::null_mut__ {
            *((v44 as i64 + 0x129) as *mut u64) = v84;
            *((v44 as i64 + 0x131) as *mut u64) = v88;
            *((v44 as i64 + 0x161) as *mut u64) = v84;
            *((v44 as i64 + 0x169) as *mut u64) = v88;
            *((v44 as i64 + 0x199) as *mut u64) = v84;
            *((v44 as i64 + 0x1a1) as *mut u64) = v88;
            *((v44 as i64 + 0x1d1) as *mut u64) = v84;
            *((v44 as i64 + 0x1d9) as *mut u64) = v88;
            *((v44 as i64 + 0x295) as *mut u64) = v84;
            *((v44 as i64 + 0x29d) as *mut u64) = v88;
            v44[4] = v83;
            v44[5] = v82;
            v44[6] = v56;
            v44[9] = v81;
            v56 = *a3;
            v64 = a3[1];
            v52 = a3[2];
            v42 = a3[3];
            v53 = a3[4];
            v54 = a3[5];
            *(&mut v44[0x18] as *mut u32) = v98;
            v44[0x1e] = v62 as u64;
            v44[0x21] = v30;
            v44[0x22] = v125;
            v44[0x23] = v126;
            v44[0x24] = v127;
            v44[0x2b] = CONCAT62(v207,CONCAT11(v206,v205));
            *((v44 as i64 + 0x139) as *mut u64) = CONCAT44(v199,v18);
            *((v44 as i64 + 0x141) as *mut u64) = CONCAT44(v201,v200);
            *((v44 as i64 + 0x149) as *mut u64) = CONCAT44(v203,v202);
            *((v44 as i64 + 0x151) as *mut u64) = CONCAT17(v205,v204);
            v44[0x32] = CONCAT71(v157,v156);
            *((v44 as i64 + 0x171) as *mut u64) = CONCAT44(v17._4_4_,v17 as u32);
            *((v44 as i64 + 0x179) as *mut u64) = CONCAT17(v151,v150);
            *((v44 as i64 + 0x181) as *mut u64) = CONCAT17(v154,CONCAT61(v153,v152));
            *((v44 as i64 + 0x189) as *mut u64) = CONCAT17(v156,v155);
            v44[0x39] = CONCAT71(v144,v143);
            *((v44 as i64 + 0x1a9) as *mut u64) = CONCAT44(v137,v16);
            *((v44 as i64 + 0x1b1) as *mut u64) = CONCAT44(v139,v138);
            *((v44 as i64 + 0x1b9) as *mut u64) = CONCAT44(v141,v140);
            *((v44 as i64 + 0x1c1) as *mut u64) = CONCAT17(v143,v142);
            *(&mut v44[0x3d] as *mut u8) = 5;
            v44[0x3e] = v55;
            *(&mut v44[0x3f] as *mut u8) = 0x18;
            v44[0x40] = 0x107781182;
            v44[0x41] = 0xf;
            v44[0x44] = v118;
            v44[0x47] = v136;
            v44[0x45] = v5._0_8_;
            v44[0x46] = v5._8_8_;
            v44[0x4a] = v104;
            *(&mut v44[0x4b] as *mut u8) = v97;
            v44[0x4d] = CONCAT71(v113,v112);
            *((v44 as i64 + 0x259) as *mut u64) = v110;
            *((v44 as i64 + 0x261) as *mut u64) = CONCAT17(v112,v111._0_7_);
            v44[0x4e] = v92;
            v44[0x4f] = v96;
            *(&mut v44[0x52] as *mut u16) = v94;
            *((v44 as i64 + 0x292) as *mut u16) = v95;
            *(&mut v44[0x25] as *mut u8) = v89;
            *(&mut v44[0x2c] as *mut u8) = v89;
            *(&mut v44[0x33] as *mut u8) = v89;
            *(&mut v44[0x3a] as *mut u8) = v89;
            *((v44 as i64 + 0x294) as *mut u8) = v89;
            *((v44 as i64 + 0x2a5) as *mut bool) = v34;
            *((v44 as i64 + 0x2a6) as *mut bool) = v38;
            *((v44 as i64 + 0x2a7) as *mut u8) = v3;
            *(&mut v44[0x55] as *mut u8) = v91;
            *((v44 as i64 + 0x2a9) as *mut bool) = v36;
            *((v44 as i64 + 0x2aa) as *mut bool) = v37;
            *((v44 as i64 + 0x2ab) as *mut bool) = v37;
            *((v44 as i64 + 0x2ac) as *mut u8) = v35;
            *((v44 as i64 + 0x2ad) as *mut u8) = v51;
            *((v44 as i64 + 0x2ae) as *mut u8) = v90;
            v55 = a2[1];
            v6._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
            *v44 = *a2;
            v44[1] = v55;
            *(&mut v44[2] as *mut [u8; 16]) = v6._0_16_;
            v44[7] = v13._0_8_;
            v44[8] = v13._8_8_;
            v6._8_8_ = v135;
            v6._0_8_ = v134;
            *(&mut v44[10] as *mut [u8; 16]) = v6._0_16_;
            v44[0xc] = v56;
            v44[0xd] = v64;
            v44[0xe] = v52;
            v44[0xf] = v42;
            v44[0x10] = v53;
            v44[0x11] = v54;
            *(&mut v44[0x12] as *mut u32) = v1;
            *((v44 as i64 + 0x94) as *mut u32) = v2;
            v44[0x13] = v58;
            v44[0x14] = v100;
            v44[0x15] = v101;
            *(&mut v44[0x16] as *mut [u8; 16]) = v119._0_16_;
            *((v44 as i64 + 0xc4) as *mut u64) = v105;
            *((v44 as i64 + 0xcc) as *mut u64) = CONCAT44(v107,v106);
            v44[0x1a] = CONCAT44(v108,v107);
            v44[0x1b] = v109;
            *(&mut v44[0x1c] as *mut [u8; 16]) = v120._0_16_;
            v44[0x1f] = v132;
            v44[0x20] = v133;
            v44[0x42] = v27;
            v44[0x43] = v117;
            v44[0x48] = CONCAT71(v102,v19);
            v44[0x49] = v103;
            *(&mut v44[0x50] as *mut [u8; 16]) = v14._0_16_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,0x10) as *mut u64;
            if v45 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1007ad648 */ panic!("kuna: unstructured goto to label_1007ad648");
            }
            v56 = *a2;
            v64 = a2[1];
            v55 = a2[2];
            v52 = a2[3];
            *v45 = 1;
            v45[1] = 1;
            v45[2] = v56;
            v45[3] = v64;
            v45[4] = v55;
            v45[5] = v52;
            *(&mut v45[6] as *mut u32) = v1;
            *((v45 as i64 + 0x34) as *mut u32) = v2;
            v45[7] = v58;
            *(&mut v45[8] as *mut [u8; 16]) = v131._0_16_;
            v199 = ((v44 as u64) >> 0x20) as u32;
            v18 = v44 as u32;
            v200 = 0x95063e0;
            v50 = 0x109506300;
            /* kuna: unstructured goto to label_1007ad594 */ panic!("kuna: unstructured goto to label_1007ad594");
          }
        }
        else {
          v65 = &mut v16;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2b0,0x10) as *mut u64;
          if v44 != core::ptr::null_mut__ {
            v64 = *a2;
            v52 = a2[1];
            v42 = a2[2];
            v53 = a2[3];
            v44[4] = v83;
            v44[5] = v82;
            v44[6] = v56;
            v44[9] = v81;
            v44[0x21] = v30;
            v44[0x22] = v125;
            v44[0x23] = v126;
            v44[0x24] = v127;
            v44[0x2b] = CONCAT62(v207,CONCAT11(v206,v205));
            *((v44 as i64 + 0x139) as *mut u64) = CONCAT44(v199,v18);
            *((v44 as i64 + 0x141) as *mut u64) = CONCAT44(v201,v200);
            *((v44 as i64 + 0x149) as *mut u64) = CONCAT44(v203,v202);
            *((v44 as i64 + 0x151) as *mut u64) = CONCAT17(v205,v204);
            v44[0x32] = CONCAT71(v157,v156);
            *((v44 as i64 + 0x171) as *mut u64) = CONCAT44(v17._4_4_,v17 as u32);
            *((v44 as i64 + 0x179) as *mut u64) = CONCAT17(v151,v150);
            *((v44 as i64 + 0x181) as *mut u64) = CONCAT17(v154,CONCAT61(v153,v152));
            *((v44 as i64 + 0x189) as *mut u64) = CONCAT17(v156,v155);
            v44[0x39] = CONCAT71(v144,v143);
            *((v44 as i64 + 0x1a9) as *mut u64) = CONCAT44(v137,v16);
            *((v44 as i64 + 0x1b1) as *mut u64) = CONCAT44(v139,v138);
            *((v44 as i64 + 0x1b9) as *mut u64) = CONCAT44(v141,v140);
            *((v44 as i64 + 0x1c1) as *mut u64) = CONCAT17(v143,v142);
            v44[0x45] = v5._0_8_;
            v44[0x46] = v5._8_8_;
            v44[0x4d] = CONCAT71(v113,v112);
            *((v44 as i64 + 0x259) as *mut u64) = v110;
            *((v44 as i64 + 0x261) as *mut u64) = CONCAT17(v112,v111._0_7_);
            v56 = *a3;
            v54 = a3[1];
            v6._0_16_ = *(&mut a3[2] as *mut [u8; 16]);
            v70._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
            *(&mut v44[0x18] as *mut u32) = v98;
            v44[0x1e] = v62 as u64;
            *(&mut v44[0x3d] as *mut u8) = 5;
            v44[0x3e] = v55;
            *((v44 as i64 + 0x129) as *mut u64) = v84;
            *((v44 as i64 + 0x131) as *mut u64) = v88;
            *((v44 as i64 + 0x161) as *mut u64) = v84;
            *((v44 as i64 + 0x169) as *mut u64) = v88;
            *((v44 as i64 + 0x199) as *mut u64) = v84;
            *((v44 as i64 + 0x1a1) as *mut u64) = v88;
            *((v44 as i64 + 0x1d1) as *mut u64) = v84;
            *((v44 as i64 + 0x1d9) as *mut u64) = v88;
            *((v44 as i64 + 0x295) as *mut u64) = v84;
            *((v44 as i64 + 0x29d) as *mut u64) = v88;
            *(&mut v44[0x3f] as *mut u8) = 0x18;
            v44[0x40] = 0x107781182;
            v44[0x41] = 0xf;
            v44[0x44] = v118;
            v44[0x47] = v136;
            v44[0x4a] = v104;
            *(&mut v44[0x4b] as *mut u8) = v97;
            v44[0x4e] = v92;
            v44[0x4f] = v96;
            *(&mut v44[0x52] as *mut u16) = v94;
            *((v44 as i64 + 0x292) as *mut u16) = v95;
            *(&mut v44[0x25] as *mut u8) = v89;
            *(&mut v44[0x2c] as *mut u8) = v89;
            *(&mut v44[0x33] as *mut u8) = v89;
            *(&mut v44[0x3a] as *mut u8) = v89;
            *((v44 as i64 + 0x294) as *mut u8) = v89;
            *((v44 as i64 + 0x2a5) as *mut bool) = v34;
            *((v44 as i64 + 0x2a6) as *mut bool) = v38;
            *((v44 as i64 + 0x2a7) as *mut u8) = v3;
            *(&mut v44[0x55] as *mut u8) = v91;
            *((v44 as i64 + 0x2a9) as *mut bool) = v36;
            *((v44 as i64 + 0x2aa) as *mut bool) = v37;
            *((v44 as i64 + 0x2ab) as *mut bool) = v37;
            *((v44 as i64 + 0x2ac) as *mut u8) = v35;
            *((v44 as i64 + 0x2ad) as *mut u8) = v51;
            *((v44 as i64 + 0x2ae) as *mut u8) = v90;
            *v44 = v64;
            v44[1] = v52;
            v44[2] = v42;
            v44[3] = v53;
            v44[7] = v13._0_8_;
            v44[8] = v13._8_8_;
            v44[10] = v134;
            v44[0xb] = v135;
            v44[0xc] = v56;
            v44[0xd] = v54;
            *(&mut v44[0xe] as *mut [u8; 16]) = v6._0_16_;
            *(&mut v44[0x10] as *mut [u8; 16]) = v70._0_16_;
            *(&mut v44[0x12] as *mut u32) = v1;
            *((v44 as i64 + 0x94) as *mut u32) = v2;
            v44[0x13] = v58;
            v44[0x14] = v100;
            v44[0x15] = v101;
            *(&mut v44[0x16] as *mut [u8; 16]) = v119._0_16_;
            *((v44 as i64 + 0xc4) as *mut u64) = v105;
            *((v44 as i64 + 0xcc) as *mut u64) = CONCAT44(v107,v106);
            v44[0x1a] = CONCAT44(v108,v107);
            v44[0x1b] = v109;
            *(&mut v44[0x1c] as *mut [u8; 16]) = v120._0_16_;
            v44[0x1f] = v132;
            v44[0x20] = v133;
            v44[0x42] = v27;
            v44[0x43] = v117;
            v44[0x48] = CONCAT71(v102,v19);
            v44[0x49] = v103;
            *(&mut v44[0x50] as *mut [u8; 16]) = v14._0_16_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
            if v45 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1007ad63c */ panic!("kuna: unstructured goto to label_1007ad63c");
            }
            *v45 = 1;
            v45[1] = 1;
            *(&mut v45[2] as *mut u32) = v1;
            *((v45 as i64 + 0x14) as *mut u32) = v2;
            v45[3] = v58;
            *(&mut v45[4] as *mut [u8; 16]) = v131._0_16_;
            v199 = ((v44 as u64) >> 0x20) as u32;
            v18 = v44 as u32;
            v200 = 0x9506400;
            v50 = 0x109506330;
            /* kuna: unstructured goto to label_1007ad594 */ panic!("kuna: unstructured goto to label_1007ad594");
          }
        }
      }
      else {
        if v72 != 0 {
          /* kuna: unstructured goto to label_1007ad308 */ panic!("kuna: unstructured goto to label_1007ad308");
        }
        v65 = &mut v16;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2b0,0x10) as *mut u64;
        if v44 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1007ace2c */ panic!("kuna: unstructured goto to label_1007ace2c");
        }
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x2b0);
    a0 = v65;
// label_1007ad620:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v5,&mut v19);
  }
// label_1007ab4f0:
  v47 = *((v40 + v46 * 0x30 + -0x10) as *mut u8) as u32;
  /* kuna: unstructured goto to label_1007ab518 */ panic!("kuna: unstructured goto to label_1007ab518");
// label_1007abbd8:
  v40 += v46 * 0x30;
  v44 = *((v40 + -0x10) as *mut *mut u64);
  v55 = *v44;
  *v44 = v55 + 1;
  if 0xffffffffffffffff <= v55 {
    (*(SoftwareBreakpoint(1,0x1007ad63c) as *mut *const ()))();
    return;
  }
  v55 = *((v40 + -0x10) as *mut u64);
  v52 = *((v55 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v52 {
    /* kuna: unstructured goto to label_1007ad5fc */ panic!("kuna: unstructured goto to label_1007ad5fc");
  }
  *((v55 + 0x10) as *mut u64) = v52 + 1;
  if *((v55 + 0x18) as *mut i64) != 0 { // branch-flip
    if 0x7fffffffffffffff <= *((*((v55 + 0x28) as *mut i64) + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_1007ad608 */ panic!("kuna: unstructured goto to label_1007ad608");
    }
    v35 = *((*((v55 + 0x28) as *mut i64) + 0x18) as *mut i32) != 0;
    *((v55 + 0x10) as *mut u64) = v52;
    v40 = *((a1 as i64 + 0x660) as *mut i64);
    v52 = *((v40 + 0x10) as *mut u64);
  }
  else {
    v35 = 0;
    *((v55 + 0x10) as *mut u64) = v52;
    v40 = *((a1 as i64 + 0x660) as *mut i64);
    v52 = *((v40 + 0x10) as *mut u64);
  }
  /* kuna: unstructured goto to label_1007abc6c */ panic!("kuna: unstructured goto to label_1007abc6c");
// label_1007ace2c:
  v64 = *a2;
  v52 = a2[1];
  v42 = a2[2];
  v53 = a2[3];
  v44[4] = v83;
  v44[5] = v82;
  v44[6] = v56;
  v44[9] = v81;
  v44[0x21] = v30;
  v44[0x22] = v125;
  v44[0x23] = v126;
  v44[0x24] = v127;
  v44[0x2b] = CONCAT62(v207,CONCAT11(v206,v205));
  *((v44 as i64 + 0x139) as *mut u64) = CONCAT44(v199,v18);
  *((v44 as i64 + 0x141) as *mut u64) = CONCAT44(v201,v200);
  *((v44 as i64 + 0x149) as *mut u64) = CONCAT44(v203,v202);
  *((v44 as i64 + 0x151) as *mut u64) = CONCAT17(v205,v204);
  v44[0x32] = CONCAT71(v157,v156);
  *((v44 as i64 + 0x171) as *mut u64) = CONCAT44(v17._4_4_,v17 as u32);
  *((v44 as i64 + 0x179) as *mut u64) = CONCAT17(v151,v150);
  *((v44 as i64 + 0x181) as *mut u64) = CONCAT17(v154,CONCAT61(v153,v152));
  *((v44 as i64 + 0x189) as *mut u64) = CONCAT17(v156,v155);
  v44[0x39] = CONCAT71(v144,v143);
  *((v44 as i64 + 0x1a9) as *mut u64) = CONCAT44(v137,v16);
  *((v44 as i64 + 0x1b1) as *mut u64) = CONCAT44(v139,v138);
  *((v44 as i64 + 0x1b9) as *mut u64) = CONCAT44(v141,v140);
  *((v44 as i64 + 0x1c1) as *mut u64) = CONCAT17(v143,v142);
  v44[0x45] = v5._0_8_;
  v44[0x46] = v5._8_8_;
  v44[0x4d] = CONCAT71(v113,v112);
  *((v44 as i64 + 0x259) as *mut u64) = v110;
  *((v44 as i64 + 0x261) as *mut u64) = CONCAT17(v112,v111._0_7_);
  v56 = *a3;
  v54 = a3[1];
  v6._0_16_ = *(&mut a3[2] as *mut [u8; 16]);
  v70._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
  *(&mut v44[0x18] as *mut u32) = v98;
  v44[0x1e] = v62 as u64;
  *(&mut v44[0x3d] as *mut u8) = 5;
  v44[0x3e] = v55;
  *((v44 as i64 + 0x129) as *mut u64) = v84;
  *((v44 as i64 + 0x131) as *mut u64) = v88;
  *((v44 as i64 + 0x161) as *mut u64) = v84;
  *((v44 as i64 + 0x169) as *mut u64) = v88;
  *((v44 as i64 + 0x199) as *mut u64) = v84;
  *((v44 as i64 + 0x1a1) as *mut u64) = v88;
  *((v44 as i64 + 0x1d1) as *mut u64) = v84;
  *((v44 as i64 + 0x1d9) as *mut u64) = v88;
  *((v44 as i64 + 0x295) as *mut u64) = v84;
  *((v44 as i64 + 0x29d) as *mut u64) = v88;
  *(&mut v44[0x3f] as *mut u8) = 0x18;
  v44[0x40] = 0x107781182;
  v44[0x41] = 0xf;
  v44[0x44] = v118;
  v44[0x47] = v136;
  v44[0x4a] = v104;
  *(&mut v44[0x4b] as *mut u8) = v97;
  v44[0x4e] = v92;
  v44[0x4f] = v96;
  *(&mut v44[0x52] as *mut u16) = v94;
  *((v44 as i64 + 0x292) as *mut u16) = v95;
  *(&mut v44[0x25] as *mut u8) = v89;
  *(&mut v44[0x2c] as *mut u8) = v89;
  *(&mut v44[0x33] as *mut u8) = v89;
  *(&mut v44[0x3a] as *mut u8) = v89;
  *((v44 as i64 + 0x294) as *mut u8) = v89;
  *((v44 as i64 + 0x2a5) as *mut bool) = v34;
  *((v44 as i64 + 0x2a6) as *mut bool) = v38;
  *((v44 as i64 + 0x2a7) as *mut u8) = v3;
  *(&mut v44[0x55] as *mut u8) = v91;
  *((v44 as i64 + 0x2a9) as *mut bool) = v36;
  *((v44 as i64 + 0x2aa) as *mut bool) = v37;
  *((v44 as i64 + 0x2ab) as *mut bool) = v37;
  *((v44 as i64 + 0x2ac) as *mut u8) = v35;
  *((v44 as i64 + 0x2ad) as *mut u8) = v51;
  *((v44 as i64 + 0x2ae) as *mut u8) = v90;
  *v44 = v64;
  v44[1] = v52;
  v44[2] = v42;
  v44[3] = v53;
  v44[7] = v13._0_8_;
  v44[8] = v13._8_8_;
  v44[10] = v134;
  v44[0xb] = v135;
  v44[0xc] = v56;
  v44[0xd] = v54;
  *(&mut v44[0xe] as *mut [u8; 16]) = v6._0_16_;
  *(&mut v44[0x10] as *mut [u8; 16]) = v70._0_16_;
  *(&mut v44[0x12] as *mut u32) = v1;
  *((v44 as i64 + 0x94) as *mut u32) = v2;
  v44[0x13] = v58;
  v44[0x14] = v100;
  v44[0x15] = v101;
  *(&mut v44[0x16] as *mut [u8; 16]) = v119._0_16_;
  *((v44 as i64 + 0xc4) as *mut u64) = v105;
  *((v44 as i64 + 0xcc) as *mut u64) = CONCAT44(v107,v106);
  v44[0x1a] = CONCAT44(v108,v107);
  v44[0x1b] = v109;
  *(&mut v44[0x1c] as *mut [u8; 16]) = v120._0_16_;
  v44[0x1f] = v132;
  v44[0x20] = v133;
  v44[0x42] = v27;
  v44[0x43] = v117;
  v44[0x48] = CONCAT71(v102,v19);
  v44[0x49] = v103;
  *(&mut v44[0x50] as *mut [u8; 16]) = v14._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
  if v45 != core::ptr::null_mut__ {
    *v45 = 1;
    v45[1] = 1;
    *(&mut v45[2] as *mut u32) = v1;
    *((v45 as i64 + 0x14) as *mut u32) = v2;
    v45[3] = v58;
    *(&mut v45[4] as *mut [u8; 16]) = v131._0_16_;
    v199 = ((v44 as u64) >> 0x20) as u32;
    v18 = v44 as u32;
    v200 = 0x9506420;
    v50 = 0x109506360;
// label_1007ad594:
    v201 = 1;
    v203 = ((v45 as u64) >> 0x20) as u32;
    v202 = SUB84(v45,0);
    v205 = 0;
    v204 = v50 as [u8; 7];
    v206 = v85;
    v209 = v86 as *mut ();
    v210 = v99;
    v211 = v87 as *mut [u8; 16];
    v212 = 0x1b;
    v213 = CONCAT62(v213._2_6_,0xffff) as *mut u64;
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components16right_click_menu14RightClickMenuNtNtBZ_12context_menu11ContextMenuEECs8hsSsqM5tuH_9delta_app(a0,&mut v18);
    return;
  }
// label_1007ad63c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_1007ad648:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x50);
// label_1007ad654:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x888);
// label_1007ad660:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1007ad66c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68);
  /* kuna: unstructured goto to label_1007ad678 */ panic!("kuna: unstructured goto to label_1007ad678");
}