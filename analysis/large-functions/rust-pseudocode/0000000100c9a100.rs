// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c9a100
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow33open_subthread_with_parent_scroll
// Demangled: <delta_app::DeltaWindow>::open_subthread_with_parent_scroll

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow33open_subthread_with_parent_scroll(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: u32, mut a4: u8, mut a5: i32, mut a6: *mut u32, mut a7: *mut i64) // return-dupe x11
{
  let mut v1: *mut [u8; 16]; // tmp
  let mut v2: u8; // stack - 0x1640 | stack - 0x3fd0 | w8
  let mut v3: u8; // stack - 0x1698 | stack - 0x4168 | w15 | w8
  let mut v4: u8; // tmp
  let mut v5: [u8; 16]; // d1 | q1 | stack - 0x1570 | stack - 0x1680 | stack - 0x3fff | stack - 0x40f8 | stack - 0x4100
  let mut v6: [u8; 16]; // q0 | q1 | q2 | stack - 0x1580 | stack - 0x1680 | stack - 0x16a0 | stack - 0x3ff0 | stack - 0x3ff8 | stack - 0x3fff | stack - 0x4010 | stack - 0x4020 | x1:x0
  let mut v7: [u8; 16]; // q1 | stack - 0x1668 | stack - 0x3fff
  let mut v8: [u8; 16]; // q0 | q2 | stack - 0x1570 | stack - 0x1668
  let mut v9: *mut i64; // x8
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x1560 | stack - 0x1574 | stack - 0x1578 | stack - 0x4010 | stack - 0x4020 | stack - 0x4027 | x1:x0
  let mut v11: [u8; 16]; // q0 | stack - 0x1574 | stack - 0x1578 | stack - 0x4027
  let mut v12: [u8; 16]; // q1 | stack - 0x1520 | stack - 0x1540 | stack - 0x1561 | stack - 0x1563 | stack - 0x1564 | stack - 0x1568 | stack - 0x156c | stack - 0x1570
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x1504 | stack - 0x1559 | stack - 0x1560 | stack - 0x1580
  let mut v14: [u8; 16]; // q0 | stack - 0x1524 | stack - 0x1528 | stack - 0x152c | stack - 0x1530 | stack - 0x3f10 | x0
  let mut v15: [u8; 16]; // q1 | stack - 0x1518 | stack - 0x151c | stack - 0x1520 | stack - 0x3f00
  let mut v16: [u8; 16]; // stack - 0x1680 | stack - 0x2aff
  let mut v17: u8; // stack - 0x16a0
  let mut v18: [u8; 7]; // stack - 0x169f
  let mut v19: [u8; 7]; // stack - 0x1697
  let mut v20: u8; // stack - 0x1690
  let mut v21: [u8; 7]; // stack - 0x168f
  let mut v22: u8; // stack - 0x1688
  let mut v23: [u8; 8]; // d0 | q0 | stack - 0x2b00 | stack - 0x4030 | w8 | x8
  let mut v24: [u8; 8]; // stack - 0x169f | stack - 0x16a0 | stack - 0x4007 | stack - 0x4008 | w8
  let mut v25: u8; // stack - 0x4030 | w22 | w8
  let mut v26: u32; // stack - 0x1550 | stack - 0x1580 | w8
  let mut v27: u32; // stack - 0x1530 | stack - 0x1550 | stack - 0x1578 | w1 | w23 | w8
  let mut v28: u32; // stack - 0x1578 | stack - 0x1580 | w8
  let mut v29: i64; // d0 | stack - 0x16d0
  let mut v30: *mut u32; // d0 | stack - 0x1510 | stack - 0x152c | stack - 0x1670 | stack - 0x3ee8 | stack - 0x3f30 | stack - 0x4140 | x22 | x28 | x6 | x8
  let mut v31: u8; // stack - 0x16e0 | w8
  let mut v32: u8; // stack - 0x163f | stack - 0x3fcf | stack - 0x4132 | stack - 0x4154 | w26 | w4 | w8
  let mut v33: u8; // stack - 0x16d9 | stack - 0x4131
  let mut v34: u8; // stack - 0x16d9 | stack - 0x4131
  let mut v35: u64; // d0 | stack - 0x14f0
  let mut v36: [u8; 1120]; // stack - 0x14d0
  let mut v37: u8; // stack - 0x3ff0
  let mut v38: bool; // tmpzr | w25 | zr
  let mut v39: i64; // stack - 0x1678 | stack - 0x4150 | tmp_ldxn | x10 | x11 | x24 | x8 | x9
  let mut v40: i64; // stack - 0x1697 | stack - 0x4178 | tmp_ldxn | x0 | x25 | x26 | x8 | x9
  let mut v41: i64; // stack - 0x1680 | stack - 0x4148 | tmp_ldxn | x0 | x10 | x22 | x8 | x9
  let mut v42: i64; // tmp_ldxn | x20 | x8
  let mut v43: *mut (); // x0 | x22
  let mut v44: *mut u64; // x0
  let mut v45: u64; // x1
  let mut v46: u64; // q1 | stack - 0x4028 | x1
  let mut v47: u64; // x8
  let mut v48: u64; // x8
  let mut v49: i64; // stack - 0x1568 | tmp_ldxn | x0 | x1 | x10 | x19 | x23 | x8
  let mut v50: u32; // w11 | w25
  let mut v51: u32; // stack - 0x1578 | stack - 0x4140 | w11 | w23
  let mut v52: u8; // stack - 0x4030 | w22
  let mut v53: *mut u8; // x22
  let mut v54: *mut u32; // stack - 0x1510 | stack - 0x1670 | stack - 0x3ee8 | stack - 0x3f30 | stack - 0x4140 | x22 | x28 | x6 | x8
  let mut v55: u64; // d0 | stack - 0x1640
  let mut v56: i64; // d8
  let mut v57: i64; // stack - 0x168f | stack - 0x4030 | stack - 0x4170 | x10 | x11 | x16 | x8 | x9
  let mut v58: i64; // stack - 0x4168 | x10 | x11 | x12
  let mut v59: i64; // stack - 0x16a0 | stack - 0x4160 | x10 | x14 | x8 | x9
  let mut v60: *mut u32; // stack - 0x1670 | stack - 0x3f30 | stack - 0x4140 | w8 | x22 | x28 | x6 | x8
  let mut v61: u64; // d0 | stack - 0x402f | stack - 0x4130
  let mut v62: u64; // q0 | stack - 0x4027 | stack - 0x4128
  let mut v63: u64; // d1 | stack - 0x401f | stack - 0x4120
  let mut v64: u64; // q1 | stack - 0x4017 | stack - 0x4118
  let mut v65: u64; // d0 | stack - 0x4110
  let mut v66: u64; // q0 | stack - 0x4108
  let mut v67: u64; // d1 | stack - 0x4100
  let mut v68: u64; // q1 | stack - 0x40f8
  let mut v69: u64; // d0 | stack - 0x3fef | stack - 0x40f0
  let mut v70: u64; // q0 | stack - 0x3fe7 | stack - 0x40e8
  let mut v71: u64; // d1 | stack - 0x3fdf | stack - 0x40e0
  let mut v72: u64; // q1 | stack - 0x3fd7 | stack - 0x40d8
  let mut v73: u64; // d0 | stack - 0x3fcf | stack - 0x40d0
  let mut v74: u64; // q0 | stack - 0x3fc7 | stack - 0x40c8
  let mut v75: u64; // d1 | stack - 0x3fbf | stack - 0x40c0
  let mut v76: u64; // q1 | stack - 0x3fb7 | stack - 0x40b8
  let mut v77: u64; // d0 | stack - 0x3faf | stack - 0x40b0
  let mut v78: u64; // q0 | stack - 0x3fa7 | stack - 0x40a8
  let mut v79: u64; // d1 | stack - 0x3f9f | stack - 0x40a0
  let mut v80: u64; // q1 | stack - 0x3f97 | stack - 0x4098
  let mut v81: u64; // d0 | stack - 0x3f8f | stack - 0x4090
  let mut v82: u64; // q0 | stack - 0x3f87 | stack - 0x4088
  let mut v83: u64; // d1 | stack - 0x3f7f | stack - 0x4080
  let mut v84: u64; // q1 | stack - 0x3f77 | stack - 0x4078
  let mut v85: u64; // d0 | stack - 0x3f6f | stack - 0x4070
  let mut v86: u64; // q0 | stack - 0x3f67 | stack - 0x4068
  let mut v87: u64; // d1 | stack - 0x3f5f | stack - 0x4060
  let mut v88: u64; // q1 | stack - 0x3f57 | stack - 0x4058
  let mut v89: u64; // d0 | stack - 0x3f4f | stack - 0x4050
  let mut v90: [u8; 7]; // stack - 0x4048
  let mut v91: u8; // stack - 0x4041
  let mut v92: [u8; 7]; // stack - 0x4040
  let mut v93: u64; // q0 | stack - 0x4039
  let mut v94: [u8; 7]; // stack - 0x402f
  let mut v95: u8; // stack - 0x4028 | w8
  let mut v96: [u8; 7]; // stack - 0x4027
  let mut v97: u8; // stack - 0x4020
  let mut v98: [u8; 7]; // stack - 0x401f
  let mut v99: u8; // stack - 0x4018
  let mut v100: i32; // stack - 0x1570 | stack - 0x1688 | stack - 0x4017 | w12
  let mut v101: u32; // stack - 0x156c | stack - 0x1684 | stack - 0x4013
  let mut v102: [u8; 7]; // stack - 0x1563 | stack - 0x1564 | stack - 0x1568 | stack - 0x400f
  let mut v103: u8; // stack - 0x1561 | stack - 0x4008
  let mut v104: [u8; 7]; // stack - 0x1560 | stack - 0x4007
  let mut v105: u8; // stack - 0x1640 | stack - 0x4000 | w11
  let mut v106: [u8; 7]; // stack - 0x3fff
  let mut v107: u64; // stack - 0x1638 | stack - 0x1690 | stack - 0x3ff8 | x8
  let mut v108: [u8; 7]; // stack - 0x3fef
  let mut v109: u8; // stack - 0x3fe8
  let mut v110: [u8; 7]; // stack - 0x3fe7
  let mut v111: u8; // stack - 0x1561 | stack - 0x3fe0
  let mut v112: [u8; 7]; // stack - 0x1560 | stack - 0x3fdf
  let mut v113: u8; // stack - 0x3fd8
  let mut v114: [u8; 7]; // stack - 0x3fd7
  let mut v115: u8; // stack - 0x1640 | stack - 0x3fd0
  let mut v116: u8; // stack - 0x163f | stack - 0x1640 | stack - 0x3fcf | stack - 0x4132 | stack - 0x4154 | w26 | w4 | w8
  let mut v117: [u8; 6]; // stack - 0x3fce
  let mut v118: u8; // stack - 0x3fc8
  let mut v119: [u8; 7]; // stack - 0x3fc7
  let mut v120: u8; // stack - 0x3fc0
  let mut v121: [u8; 7]; // stack - 0x3fbf
  let mut v122: u8; // stack - 0x3fb8
  let mut v123: [u8; 7]; // stack - 0x3fb7
  let mut v124: u8; // stack - 0x3fb0
  let mut v125: [u8; 7]; // stack - 0x3faf
  let mut v126: u8; // stack - 0x3fa8
  let mut v127: [u8; 7]; // stack - 0x3fa7
  let mut v128: u8; // stack - 0x3fa0
  let mut v129: [u8; 7]; // stack - 0x3f9f
  let mut v130: u8; // stack - 0x3f98
  let mut v131: [u8; 7]; // stack - 0x3f97
  let mut v132: u8; // stack - 0x3f90
  let mut v133: [u8; 7]; // stack - 0x3f8f
  let mut v134: u8; // stack - 0x3f88
  let mut v135: [u8; 7]; // stack - 0x3f87
  let mut v136: u8; // stack - 0x3f80
  let mut v137: [u8; 7]; // stack - 0x3f7f
  let mut v138: u8; // stack - 0x3f78
  let mut v139: [u8; 7]; // stack - 0x3f77
  let mut v140: u8; // stack - 0x3f70
  let mut v141: [u8; 7]; // stack - 0x3f6f
  let mut v142: u8; // stack - 0x3f68
  let mut v143: [u8; 7]; // stack - 0x3f67
  let mut v144: u8; // stack - 0x3f60
  let mut v145: [u8; 7]; // stack - 0x3f5f
  let mut v146: u8; // stack - 0x3f58
  let mut v147: [u8; 7]; // stack - 0x3f57
  let mut v148: u8; // stack - 0x3f50
  let mut v149: [u8; 7]; // stack - 0x3f4f
  let mut v150: u8; // stack - 0x3f48
  let mut v151: [u8; 7]; // stack - 0x15b8 | stack - 0x3f47 | stack - 0x4048
  let mut v152: u8; // stack - 0x15b1 | stack - 0x3f40 | stack - 0x4041
  let mut v153: [u8; 7]; // stack - 0x15b0 | stack - 0x3f3f | stack - 0x4040
  let mut v154: u64; // q0 | stack - 0x3f38 | stack - 0x4039
  let mut v155: *mut u32; // stack - 0x1510 | stack - 0x1670 | stack - 0x3ee8 | stack - 0x3f30 | stack - 0x4140 | x22 | x28 | x6 | x8
  let mut v156: *mut u8; // stack - 0x3f20 | x8
  let mut v157: *mut [u8; 16]; // stack - 0x2b00 | stack - 0x3f18 | x2 | x21
  let mut v158: *mut u8; // stack - 0x3ef0 | x8
  let mut v159: *mut u32; // stack - 0x1510 | stack - 0x1670 | stack - 0x3ee8 | stack - 0x3f30 | stack - 0x4140 | x22 | x28 | x6 | x8
  let mut v160: u64; // stack - 0x3070
  let mut v161: *mut u32; // q0 | stack - 0x2af8 | x8 | x9
  let mut v162: [u8; 16]; // q1 | stack - 0x2af0 | stack - 0x4020
  let mut v163: [u8; 16]; // q2 | stack - 0x2ae0 | stack - 0x4010
  let mut v164: [u8; 16]; // q3 | stack - 0x2ad0 | stack - 0x4000
  let mut v165: [u8; 16]; // q4 | stack - 0x2ac0 | stack - 0x3ff0
  let mut v166: [u8; 16]; // q5 | stack - 0x2ab0 | stack - 0x3fe0
  let mut v167: u64; // stack - 0x2070
  let mut v168: u16; // stack - 0x16df
  let mut v169: u32; // stack - 0x16dd | w8
  let mut v170: u32; // stack - 0x1687 | stack - 0x16d8 | w8
  let mut v171: [u8; 3]; // stack - 0x16d4
  let mut v172: i64; // q0 | stack - 0x16c8 | x0
  let mut v173: [u8; 16]; // d1 | q1 | stack - 0x16c0 | stack - 0x2af0
  let mut v174: [u8; 16]; // d0 | q0 | stack - 0x16b0
  let mut v175: u8; // stack - 0x1698 | stack - 0x4000 | stack - 0x4168 | w15 | w8
  let mut v176: [u8; 7]; // stack - 0x1697 | stack - 0x3fff
  let mut v177: u8; // stack - 0x1690
  let mut v178: [u8; 7]; // stack - 0x168f
  let mut v179: u32; // stack - 0x1687 | stack - 0x1688
  let mut v180: u32; // stack - 0x1684 | stack - 0x16dd | w8
  let mut v181: [u8; 16]; // q0 | q1 | stack - 0x1680 | stack - 0x400f
  let mut v182: *mut u32; // d0 | d1 | stack - 0x1670 | stack - 0x3f30 | stack - 0x4030 | stack - 0x4140 | x22 | x28 | x6 | x8
  let mut v183: u64; // q0 | q1 | stack - 0x1668 | stack - 0x4028
  let mut v184: [u8; 16]; // d0 | q0 | q1 | stack - 0x1660
  let mut v185: [u8; 16]; // d1 | q0 | q1 | stack - 0x1650 | stack - 0x4010
  let mut v186: u8; // stack - 0x1640 | stack - 0x3fd0
  let mut v187: u8; // stack - 0x163f | stack - 0x3fcf | stack - 0x4132 | stack - 0x4154 | w26 | w4 | w8
  let mut v188: [u8; 6]; // stack - 0x163e
  let mut v189: u64; // q0 | stack - 0x1638 | stack - 0x3fc7
  let mut v190: u64; // d0 | d1 | stack - 0x1630 | stack - 0x3fbf | stack - 0x3ff0
  let mut v191: u64; // q0 | q1 | stack - 0x1628 | stack - 0x3fb7 | stack - 0x3fe8
  let mut v192: u64; // d0 | d1 | stack - 0x1620 | stack - 0x3faf | stack - 0x3fe0
  let mut v193: u64; // q0 | q1 | stack - 0x1618 | stack - 0x3fa7 | stack - 0x3fd8
  let mut v194: u64; // d1 | stack - 0x1610 | stack - 0x3f9f | stack - 0x3fd0
  let mut v195: u64; // q1 | stack - 0x1608 | stack - 0x3f97 | stack - 0x3fc8
  let mut v196: u64; // d0 | stack - 0x1600 | stack - 0x3f8f | stack - 0x3fc0
  let mut v197: u64; // q0 | stack - 0x15f8 | stack - 0x3f87 | stack - 0x3fb8
  let mut v198: u64; // d0 | d1 | stack - 0x15f0 | stack - 0x3f7f | stack - 0x3fb0
  let mut v199: u64; // q0 | q1 | stack - 0x15e8 | stack - 0x3f77 | stack - 0x3fa8
  let mut v200: u64; // d0 | d1 | stack - 0x15e0 | stack - 0x3f6f | stack - 0x3fa0
  let mut v201: u64; // q0 | q1 | stack - 0x15d8 | stack - 0x3f67 | stack - 0x3f98
  let mut v202: u64; // d1 | stack - 0x15d0 | stack - 0x3f5f | stack - 0x3f90
  let mut v203: u64; // q1 | stack - 0x15c8 | stack - 0x3f57 | stack - 0x3f88
  let mut v204: u64; // d0 | stack - 0x15c0 | stack - 0x3f4f | stack - 0x3f80
  let mut v205: [u8; 7]; // stack - 0x15b8
  let mut v206: u8; // stack - 0x15b1
  let mut v207: [u8; 7]; // stack - 0x15b0
  let mut v208: u8; // stack - 0x15a9
  let mut v209: [u8; 7]; // stack - 0x15a8
  let mut v210: u8; // stack - 0x15a1
  let mut v211: u64; // d1 | stack - 0x15a0 | stack - 0x3f60
  let mut v212: u64; // q1 | stack - 0x1598 | stack - 0x3f58
  let mut v213: u64; // d0 | stack - 0x1590 | stack - 0x3f50
  let mut v214: u64; // q0 | stack - 0x1588 | stack - 0x3f48
  let mut v215: u32; // stack - 0x1574 | stack - 0x157c
  let mut v216: u32; // stack - 0x1578 | stack - 0x1580 | w23 | w8
  let mut v217: u32; // stack - 0x1574 | stack - 0x157c
  let mut v218: u32; // stack - 0x1570
  let mut v219: u32; // stack - 0x156c
  let mut v220: u32; // stack - 0x1568
  let mut v221: u8; // stack - 0x1564
  let mut v222: u16; // stack - 0x1563
  let mut v223: u8; // stack - 0x1561 | stack - 0x3fe0
  let mut v224: [u8; 7]; // stack - 0x1560 | stack - 0x3fdf
  let mut v225: u8; // stack - 0x1559
  let mut v226: i64; // stack - 0x1558 | x9
  let mut v227: u32; // stack - 0x154c | stack - 0x157c
  let mut v228: i64; // q0 | stack - 0x1548 | x0
  let mut v229: u32; // stack - 0x152c | stack - 0x154c | w2
  let mut v230: u32; // stack - 0x1528
  let mut v231: u32; // stack - 0x1508 | stack - 0x1524 | stack - 0x156c
  let mut v232: u32; // stack - 0x1504 | stack - 0x1520 | stack - 0x1568
  let mut v233: u32; // stack - 0x1500 | stack - 0x151c
  let mut v234: u64; // q0 | stack - 0x1518
  let mut v235: u32; // stack - 0x1508 | stack - 0x156c
  let mut v236: u32; // stack - 0x1504 | stack - 0x1568
  let mut v237: u32; // stack - 0x1500
  let mut v238: u32; // stack - 0x14fc
  let mut v239: u32; // stack - 0x14f8
  let mut v240: u64; // q0 | stack - 0x14e8
  let mut v241: u64; // d1 | stack - 0x14e0
  let mut v242: u64; // q1 | stack - 0x14d8
  let mut v243: u64; // stack - 0x1070
  let mut v244: i64; // d0 | stack - 0x16d0 | stack - 0xb0
  let mut v245: i64; // q0 | stack - 0x16c8 | stack - 0xa8
  let mut v246: u64; // d1 | stack - 0x16c0 | stack - 0xa0
  let mut v247: u64; // q1 | stack - 0x16b8 | stack - 0x98
  let mut v248: u64; // d0 | stack - 0x16b0 | stack - 0x90
  let mut v249: u64; // q0 | stack - 0x16a8 | stack - 0x88
  
  v243 = 0;
  v167 = 0;
  v160 = 0;
  v85 = 0;
  v32 = a4;
  v33 = a5 as u8;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x850);
  *((a0 as i64 + 0x850) as *mut u8) = 0xff;
  v1 = &mut a1[2];
  v41 = *(*v1 as *mut i64);
  v39 = *(&mut a1[2][8] as *mut i64);
  v16._0_16_ = *v1;
  v5._0_16_ = *v1;
  v6._0_16_ = *v1;
  v59 = *(a2[2] as *mut i64);
  v58 = *(&mut a2[2][8] as *mut i64);
  v60 = a6;
  if ((v39 != v58 || v41 != v59 || (*(*a1 as *mut i64) != *(*a2 as *mut i64))) || ((*a1)[8] != (*a2)[8])) {
// label_100c9a21c:
    v54 = ((a3 ^ 1) as u64) as *mut u32;
    if (a5 == 0 || ((a3 ^ 1) & 1 == 0)) {
      /* kuna: unstructured goto to label_100c9a280 */ panic!("kuna: unstructured goto to label_100c9a280");
    }
    v23._0_8_ = a2 as [u8; 8];
    v24[0] = 0;
    v94 = ((v23 as u64) >> 8) as [u8; 7];
    v25 = b'\0';
    v96 = (((a0 as i64 + 0xac0) as u64) >> 8) as [u8; 7];
    v95 = (a0 as i64 + 0xac0) as u8;
    v98 = ((v24 as u64) >> 8) as [u8; 7];
    v97 = SUB81(v24,0);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,a0 as i64 + 0xac0,_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v25,0x10954a1f0);
    if v24[0] & 1 != 0 {
      a3 = 0;
      v54 = 0x1 as *mut u32;
      /* kuna: unstructured goto to label_100c9a280 */ panic!("kuna: unstructured goto to label_100c9a280");
    }
    /* kuna: unstructured goto to label_100c9b9b0 */ panic!("kuna: unstructured goto to label_100c9b9b0");
  }
  if (*a1)[8] & 1 != 0 { // branch-flip
    if *(&mut a1[1][1] as *mut i64) != *(&mut a2[1][1] as *mut i64) || *(&mut (*a1)[9] as *mut i64) != *(&mut (*a2)[9] as *mut i64) {
      /* kuna: unstructured goto to label_100c9a21c */ panic!("kuna: unstructured goto to label_100c9a21c");
    }
  }
  else if (*(&mut (*a1)[9] as *mut i64) != *(&mut (*a2)[9] as *mut i64) || *(&mut a1[1][1] as *mut i64) != *(&mut a2[1][1] as *mut i64)) || *(&mut a1[1][9] as *mut i32) != *(&mut a2[1][9] as *mut i32) {
    /* kuna: unstructured goto to label_100c9a21c */ panic!("kuna: unstructured goto to label_100c9a21c");
  }
  v54 = core::ptr::null_mut__;
  a3 = 1;
// label_100c9a280:
  v10._0_16_ = a2[1];
  v94 = ((*(*a2 as *mut u64) as u64) >> 8) as [u8; 7];
  v25 = *(*a2 as *mut u64) as u8;
  v96 = ((*(&mut (*a2)[8] as *mut u64) as u64) >> 8) as [u8; 7];
  v95 = *(&mut (*a2)[8] as *mut u64) as u8;
  v101._0_3_ = SUB163(v10._0_16_,0xd);
  v100 = SUB164(v10._0_16_,9);
  v99 = SUB161(v10._0_16_,8);
  v98 = SUB167(v10._0_16_,1);
  v97 = SUB161(v10._0_16_,0);
  v10._0_16_ = a2[2];
  v104 = SUB167(v10._0_16_,9);
  v103 = SUB161(v10._0_16_,8);
  v102._0_7_ = SUB167(v10._0_16_,1);
  v101._3_1_ = SUB161(v10._0_16_,0);
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25ensure_native_thread_view(&mut v26,a0,&mut v25,a6,a7);
  if v26 != 0 { // branch-flip
    v231 = ((v228 as u64) >> 0x20) as u32;
    v230 = v228 as u32;
    v229 = v227;
    v27 = v26;
    v234 = SUB168(v12._0_16_,8);
    v233 = SUB164(v12._0_16_,4);
    v232 = SUB164(v12._0_16_,0);
    v116 = 2;
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v25);
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,v27,v229);
    if (SUB168(v6._0_16_,0) != 0 && ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v25), CONCAT71(v96,v95) == 0x622b2340d1d71ebf && CONCAT71(v94,v25) == -0x5a1f0f1fd87d22d2)) {
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v25,SUB168(v6._0_16_,0));
      if CONCAT71(v94,v25) != 1 { // branch-flip
        if CONCAT71(v94,v25) != 3 { // branch-flip
          v51 = 2;
          v50 = 2;
        }
        else {
          (**((CONCAT71(v96,v95) + 0x20) as *mut *mut *const ()))(CONCAT71(v102._0_7_,v101._3_1_),CONCAT71(v98,v97),CONCAT35(v101 as [u8; 3],CONCAT41(v100,v99)));
          v50 = 2;
          v51 = 2;
        }
      }
      else {
        v57 = CONCAT71(v104,v103);
        v51 = v105 as u32;
        v6._7_8_ = v107;
        v6._0_7_ = v106;
        v6[0xf] = v37;
        v217 = SUB164(v6._0_16_,0xc);
        v216 = ((v107 as u64) >> 8) as u32;
        v215 = CONCAT13(v107 as u8,SUB73(v106,4));
        v28 = v106 as u32;
        v219 = (CONCAT17(v109,v108) >> 0x20) as u32;
        v218 = v108 as u32;
        v222 = ((v110 as [u8; 7]) >> 0x28) as u16;
        v221 = ((v110 as [u8; 7]) >> 0x20) as u8;
        v220 = v110 as u32;
        v50 = v51;
        v223 = v111;
        v224 = v112;
      }
      if a3 != 0 {
        v2 = *((a0 as i64 + 0x4b8) as *mut u8);
        if v2 != 2 { // branch-flip
          if ((*((a0 as i64 + 0x4d8) as *mut i64) != v58 || *((a0 as i64 + 0x4d0) as *mut i64) != v59 || (*((a0 as i64 + 0x4b0) as *mut i64) != *(*a2 as *mut i64))) || (v2 != (*a2)[8])) {
// label_100c9a6e0:
            v25 = 0xfe;
          }
          else {
            if v2 & 1 != 0 { // branch-flip
              if *((a0 as i64 + 0x4c1) as *mut i64) != *(&mut a2[1][1] as *mut i64) || *((a0 as i64 + 0x4b9) as *mut i64) != *(&mut (*a2)[9] as *mut i64) {
                /* kuna: unstructured goto to label_100c9a6e0 */ panic!("kuna: unstructured goto to label_100c9a6e0");
              }
            }
            else if (*((a0 as i64 + 0x4b9) as *mut i64) != *(&mut (*a2)[9] as *mut i64) || *((a0 as i64 + 0x4c1) as *mut i64) != *(&mut a2[1][1] as *mut i64)) || *((a0 as i64 + 0x4c9) as *mut i32) != *(&mut a2[1][9] as *mut i32) {
              /* kuna: unstructured goto to label_100c9a6e0 */ panic!("kuna: unstructured goto to label_100c9a6e0");
            }
            v25 = *((a0 as i64 + 0x4e0) as *mut u8);
            v93 = *((a0 as i64 + 0x5d8) as *mut u64);
            v92 = ((*((a0 as i64 + 0x5d0) as *mut u64) as u64) >> 8) as [u8; 7];
            v85 = *((a0 as i64 + 0x5a1) as *mut u64);
            v86 = *((a0 as i64 + 0x5a9) as *mut u64);
            v87 = *((a0 as i64 + 0x5b1) as *mut u64);
            v88 = *((a0 as i64 + 0x5b9) as *mut u64);
            v89 = *((a0 as i64 + 0x5c1) as *mut u64);
            v91 = ((*((a0 as i64 + 0x5c9) as *mut u64) as u64) >> 0x38) as u8;
            v90 = *((a0 as i64 + 0x5c9) as *mut u64) as [u8; 7];
            v77 = *((a0 as i64 + 0x561) as *mut u64);
            v78 = *((a0 as i64 + 0x569) as *mut u64);
            v79 = *((a0 as i64 + 0x571) as *mut u64);
            v80 = *((a0 as i64 + 0x579) as *mut u64);
            v81 = *((a0 as i64 + 0x581) as *mut u64);
            v82 = *((a0 as i64 + 0x589) as *mut u64);
            v83 = *((a0 as i64 + 0x591) as *mut u64);
            v84 = *((a0 as i64 + 0x599) as *mut u64);
            v69 = *((a0 as i64 + 0x521) as *mut u64);
            v70 = *((a0 as i64 + 0x529) as *mut u64);
            v71 = *((a0 as i64 + 0x531) as *mut u64);
            v72 = *((a0 as i64 + 0x539) as *mut u64);
            v73 = *((a0 as i64 + 0x541) as *mut u64);
            v74 = *((a0 as i64 + 0x549) as *mut u64);
            v75 = *((a0 as i64 + 0x551) as *mut u64);
            v76 = *((a0 as i64 + 0x559) as *mut u64);
            v61 = *((a0 as i64 + 0x4e1) as *mut u64);
            v62 = *((a0 as i64 + 0x4e9) as *mut u64);
            v63 = *((a0 as i64 + 0x4f1) as *mut u64);
            v64 = *((a0 as i64 + 0x4f9) as *mut u64);
            v65 = *((a0 as i64 + 0x501) as *mut u64);
            v66 = *((a0 as i64 + 0x509) as *mut u64);
            v67 = *((a0 as i64 + 0x511) as *mut u64);
            v68 = *((a0 as i64 + 0x519) as *mut u64);
            *((a0 as i64 + 0x4b8) as *mut u8) = 2;
          }
        }
        else {
          v25 = 0xfe;
        }
        a1 = v24 as *mut [u8; 16];
        v142 = ((v85 as u64) >> 0x38) as u8;
        v141 = v85 as [u8; 7];
        v144 = ((v86 as u64) >> 0x38) as u8;
        v143 = v86 as [u8; 7];
        v146 = ((v87 as u64) >> 0x38) as u8;
        v145 = v87 as [u8; 7];
        v148 = ((v88 as u64) >> 0x38) as u8;
        v147 = v88 as [u8; 7];
        v150 = ((v89 as u64) >> 0x38) as u8;
        v149 = v89 as [u8; 7];
        v151 = v90;
        v153 = v92;
        v152 = v91;
        v154 = v93;
        v126 = ((v77 as u64) >> 0x38) as u8;
        v125 = v77 as [u8; 7];
        v128 = ((v78 as u64) >> 0x38) as u8;
        v127 = v78 as [u8; 7];
        v130 = ((v79 as u64) >> 0x38) as u8;
        v129 = v79 as [u8; 7];
        v132 = ((v80 as u64) >> 0x38) as u8;
        v131 = v80 as [u8; 7];
        v134 = ((v81 as u64) >> 0x38) as u8;
        v133 = v81 as [u8; 7];
        v136 = ((v82 as u64) >> 0x38) as u8;
        v135 = v82 as [u8; 7];
        v138 = ((v83 as u64) >> 0x38) as u8;
        v137 = v83 as [u8; 7];
        v140 = ((v84 as u64) >> 0x38) as u8;
        v139 = v84 as [u8; 7];
        v109 = ((v69 as u64) >> 0x38) as u8;
        v108 = v69 as [u8; 7];
        v111 = ((v70 as u64) >> 0x38) as u8;
        v110 = v70 as [u8; 7];
        v113 = ((v71 as u64) >> 0x38) as u8;
        v112 = v71 as [u8; 7];
        v115 = ((v72 as u64) >> 0x38) as u8;
        v114 = v72 as [u8; 7];
        v118 = ((v73 as u64) >> 0x38) as u8;
        v117 = ((v73 as u64) >> 8) as [u8; 6];
        v116 = v73 as u8;
        v120 = ((v74 as u64) >> 0x38) as u8;
        v119 = v74 as [u8; 7];
        v122 = ((v75 as u64) >> 0x38) as u8;
        v121 = v75 as [u8; 7];
        v124 = ((v76 as u64) >> 0x38) as u8;
        v123 = v76 as [u8; 7];
        v95 = ((v61 as u64) >> 0x38) as u8;
        v94 = v61 as [u8; 7];
        v97 = ((v62 as u64) >> 0x38) as u8;
        v96 = v62 as [u8; 7];
        v99 = ((v63 as u64) >> 0x38) as u8;
        v98 = v63 as [u8; 7];
        v101 = ((v64 as u64) >> 0x20) as u32;
        v100 = v64 as i32;
        v5._8_8_ = v68;
        v5._0_8_ = v67;
        v105 = ((v66 as u64) >> 0x38) as u8;
        v104 = SUB87(v66,0);
        v103 = ((v65 as u64) >> 0x38) as u8;
        v102._0_7_ = SUB87(v65,0);
        v37 = ((v68 as u64) >> 0x38) as u8;
        v107 = SUB168(v5._0_16_,7);
        v106 = SUB87(v67,0);
        v24[0] = 0;
        v161 = &mut v27;
        v23._0_8_ = &mut v25 as [u8; 8];
        v162._0_8_ = v24 as u64;
        v155 = a6;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,&mut v27,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,v23,0x10954a7e0);
        v54 = a6;
        if v24[0] & 1 != 0 {
          if v25 == 0xff {
            v46 = CONCAT35(v101 as [u8; 3],CONCAT41(v100,v99));
            if 0xd <= v46 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v96,v95),v46,1);
            }
          }
          v24[0] = 1;
          v16[0xf] = 0;
          v16._0_15_ = v23._1_15_;
          v23._0_16_ = v16._0_16_ << 8;
          v94 = ((v24 as u64) >> 8) as [u8; 7];
          v25 = v24 as u8;
          v96 = (((a0 as i64 + 0xac0) as u64) >> 8) as [u8; 7];
          v95 = (a0 as i64 + 0xac0) as u8;
          v98 = ((v23 as u64) >> 8) as [u8; 7];
          v97 = 0;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,a0 as i64 + 0xac0,_delta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x22,&mut v25,0x10954a218);
          if v23[0] & 1 != 0 {
            v6._0_16_ = a2[1];
            v94 = ((*(*a2 as *mut u64) as u64) >> 8) as [u8; 7];
            v25 = *(*a2 as *mut u64) as u8;
            v96 = ((*(&mut (*a2)[8] as *mut u64) as u64) >> 8) as [u8; 7];
            v95 = *(&mut (*a2)[8] as *mut u64) as u8;
            v101._0_3_ = SUB163(v6._0_16_,0xd);
            v100 = SUB164(v6._0_16_,9);
            v99 = SUB161(v6._0_16_,8);
            v98 = SUB167(v6._0_16_,1);
            v97 = SUB161(v6._0_16_,0);
            v6._0_16_ = a2[2];
            v104 = SUB167(v6._0_16_,9);
            v103 = SUB161(v6._0_16_,8);
            v102._0_7_ = SUB167(v6._0_16_,1);
            v101._3_1_ = SUB161(v6._0_16_,0);
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v25,a6,a7);
            if v50 != 2 {
              v94 = ((v57 as u64) >> 8) as [u8; 7];
              v25 = v57 as u8;
              v95 = v50 as u8;
              v10._8_4_ = v216;
              v10._0_8_ = CONCAT44(v215,v28);
              v10._12_4_ = v217;
              v99 = ((v217 as u32) >> 0x18) as u8;
              v98 = SUB167(v10._0_16_,8);
              v97 = ((v215 as u32) >> 0x18) as u8;
              v96 = CONCAT44(v215,v28) as [u8; 7];
              v102[4] = v221;
              v102._0_4_ = v220;
              v102._5_2_ = v222;
              v101 = v219;
              v100 = v218;
              v104 = v224;
              v103 = v223;
              __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity17ReviewOpenedEventNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1H_11DeltaWindow33open_subthread_with_parent_scrollsc_0EB1H_(a2,&mut v25);
            }
// label_100c9ac10:
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v27);
            v41 = CONCAT44(v231,v230);
            if v41 == -1 {
              return;
            }
            v39 = *((v41 + 8) as *mut i64);
            *((v41 + 8) as *mut i64) = v39 + -1;
            LORelease();
            if v39 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,0x50,8);
              return;
            }
            return;
          }
        }
// label_100c9b9b0:
        loop {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10);
          a6 = v54;
// label_100c9b9bc:
          v38 = 0;
          if *((a0 as i64 + 0x489) as *mut i64) == *(&mut (*a2)[9] as *mut i64) && *((a0 as i64 + 0x491) as *mut i64) == *(&mut a2[1][1] as *mut i64) {
            v38 = *((a0 as i64 + 0x499) as *mut i32) == *(&mut a2[1][9] as *mut i32);
          }
// label_100c9b9e0:
          v2 = *((a0 as i64 + 0x4b8) as *mut u8);
          if v2 != 2 { // branch-flip
// label_100c9ad90:
            if ((*((a0 as i64 + 0x4d8) as *mut i64) != v58 || *((a0 as i64 + 0x4d0) as *mut i64) != v59 || (*((a0 as i64 + 0x4b0) as *mut i64) != *(*a2 as *mut i64))) || (v2 != (*a2)[8])) {
              /* kuna: unstructured goto to label_100c9ae14 */ panic!("kuna: unstructured goto to label_100c9ae14");
            }
            if v2 & 1 == 0 {
              if (*((a0 as i64 + 0x4b9) as *mut i64) == *(&mut (*a2)[9] as *mut i64) && *((a0 as i64 + 0x4c1) as *mut i64) == *(&mut a2[1][1] as *mut i64)) && *((a0 as i64 + 0x4c9) as *mut i32) == *(&mut a2[1][9] as *mut i32) {
                /* kuna: unstructured goto to label_100c9b270 */ panic!("kuna: unstructured goto to label_100c9b270");
              }
              /* kuna: unstructured goto to label_100c9ae14 */ panic!("kuna: unstructured goto to label_100c9ae14");
            }
            if *((a0 as i64 + 0x4c1) as *mut i64) != *(&mut a2[1][1] as *mut i64) || *((a0 as i64 + 0x4b9) as *mut i64) != *(&mut (*a2)[9] as *mut i64) {
              /* kuna: unstructured goto to label_100c9ae14 */ panic!("kuna: unstructured goto to label_100c9ae14");
            }
// label_100c9b270:
            v52 = *((a0 as i64 + 0x4e0) as *mut u8);
            v207 = ((*((a0 as i64 + 0x5d0) as *mut u64) as u64) >> 8) as [u8; 7];
            v209 = ((*((a0 as i64 + 0x5d8) as *mut u64) as u64) >> 8) as [u8; 7];
            v208 = *((a0 as i64 + 0x5d8) as *mut u64) as u8;
            v200 = *((a0 as i64 + 0x5a1) as *mut u64);
            v201 = *((a0 as i64 + 0x5a9) as *mut u64);
            v202 = *((a0 as i64 + 0x5b1) as *mut u64);
            v203 = *((a0 as i64 + 0x5b9) as *mut u64);
            v204 = *((a0 as i64 + 0x5c1) as *mut u64);
            v206 = ((*((a0 as i64 + 0x5c9) as *mut u64) as u64) >> 0x38) as u8;
            v205 = *((a0 as i64 + 0x5c9) as *mut u64) as [u8; 7];
            v192 = *((a0 as i64 + 0x561) as *mut u64);
            v193 = *((a0 as i64 + 0x569) as *mut u64);
            v194 = *((a0 as i64 + 0x571) as *mut u64);
            v195 = *((a0 as i64 + 0x579) as *mut u64);
            v196 = *((a0 as i64 + 0x581) as *mut u64);
            v197 = *((a0 as i64 + 0x589) as *mut u64);
            v198 = *((a0 as i64 + 0x591) as *mut u64);
            v199 = *((a0 as i64 + 0x599) as *mut u64);
            v184._0_16_ = *((a0 as i64 + 0x521) as *mut [u8; 16]);
            v185._0_16_ = *((a0 as i64 + 0x531) as *mut [u8; 16]);
            v55 = *((a0 as i64 + 0x541) as *mut u64);
            v189 = *((a0 as i64 + 0x549) as *mut u64);
            v190 = *((a0 as i64 + 0x551) as *mut u64);
            v191 = *((a0 as i64 + 0x559) as *mut u64);
            v188 = ((v55 as u64) >> 0x10) as [u8; 6];
            v187 = ((v55 as u64) >> 8) as u8;
            v186 = v55 as u8;
            v24._1_7_ = SUB87((*((a0 as i64 + 0x4e1) as *mut u64) as u64) >> 8,0);
            v24[0] = *((a0 as i64 + 0x4e1) as *mut u64) as u8;
            v176 = SUB87((*((a0 as i64 + 0x4e9) as *mut u64) as u64) >> 8,0);
            v175 = *((a0 as i64 + 0x4e9) as *mut u64) as u8;
            v178 = ((*((a0 as i64 + 0x4f1) as *mut u64) as u64) >> 8) as [u8; 7];
            v177 = *((a0 as i64 + 0x4f1) as *mut u64) as u8;
            v180 = ((*((a0 as i64 + 0x4f9) as *mut u64) as u64) >> 0x20) as u32;
            v179 = *((a0 as i64 + 0x4f9) as *mut u64) as u32;
            v181._0_16_ = *((a0 as i64 + 0x501) as *mut [u8; 16]);
            v182 = *((a0 as i64 + 0x511) as *mut *mut u32);
            v183 = *((a0 as i64 + 0x519) as *mut u64);
            *((a0 as i64 + 0x4b8) as *mut u8) = 2;
            v54 = a6;
          }
          else {
// label_100c9ae14:
            v52 = 0xfe;
            v54 = a6;
          }
          v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,v27,v229);
          if (SUB168(v6._0_16_,0) == 0 || ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v25), CONCAT71(v96,v95) != 0x622b2340d1d71ebf || CONCAT71(v94,v25) != -0x5a1f0f1fd87d22d2)) {
            /* kuna: unstructured goto to label_100c9ba20 */ panic!("kuna: unstructured goto to label_100c9ba20");
          }
          __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(v23,SUB168(v6._0_16_,0));
          if v38 {
            v31 = 0;
            v94 = ((&mut v30 as u64) >> 8) as [u8; 7];
            v25 = &mut v30 as u8;
            v96 = ((&mut v27 as u64) >> 8) as [u8; 7];
            v95 = &mut v27 as u8;
            v98 = ((&mut v31 as u64) >> 8) as [u8; 7];
            v97 = SUB81(&mut v31,0);
            v30 = v54;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,&mut v27,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v25,0x10954a768);
            if v31 & 1 == 0 {
              /* kuna: unstructured goto to label_100c9b9b0 */ panic!("kuna: unstructured goto to label_100c9b9b0");
            }
          }
          if v52 != 0xfe {
            v142 = ((v200 as u64) >> 0x38) as u8;
            v141 = v200 as [u8; 7];
            v144 = ((v201 as u64) >> 0x38) as u8;
            v143 = v201 as [u8; 7];
            v146 = ((v202 as u64) >> 0x38) as u8;
            v145 = v202 as [u8; 7];
            v148 = ((v203 as u64) >> 0x38) as u8;
            v147 = v203 as [u8; 7];
            v150 = ((v204 as u64) >> 0x38) as u8;
            v149 = v204 as [u8; 7];
            v151 = v205;
            v154 = CONCAT71(v209,v208);
            v153 = v207;
            v152 = v206;
            v126 = ((v192 as u64) >> 0x38) as u8;
            v125 = v192 as [u8; 7];
            v128 = ((v193 as u64) >> 0x38) as u8;
            v127 = v193 as [u8; 7];
            v130 = ((v194 as u64) >> 0x38) as u8;
            v129 = v194 as [u8; 7];
            v132 = ((v195 as u64) >> 0x38) as u8;
            v131 = v195 as [u8; 7];
            v134 = ((v196 as u64) >> 0x38) as u8;
            v133 = v196 as [u8; 7];
            v136 = ((v197 as u64) >> 0x38) as u8;
            v135 = v197 as [u8; 7];
            v138 = ((v198 as u64) >> 0x38) as u8;
            v137 = v198 as [u8; 7];
            v140 = ((v199 as u64) >> 0x38) as u8;
            v139 = v199 as [u8; 7];
            v109 = SUB161(v184._0_16_,7);
            v108 = SUB167(v184._0_16_,0);
            v111 = SUB161(v184._0_16_,0xf);
            v110 = SUB167(v184._0_16_,8);
            v113 = SUB161(v185._0_16_,7);
            v112 = SUB167(v185._0_16_,0);
            v115 = SUB161(v185._0_16_,0xf);
            v114 = SUB167(v185._0_16_,8);
            v118 = ((v188 as [u8; 6]) >> 0x28) as u8;
            v117 = (CONCAT62(v188,CONCAT11(v187,v186)) >> 8) as [u8; 6];
            v116 = v186;
            v120 = ((v189 as u64) >> 0x38) as u8;
            v119 = v189 as [u8; 7];
            v122 = ((v190 as u64) >> 0x38) as u8;
            v121 = v190 as [u8; 7];
            v124 = ((v191 as u64) >> 0x38) as u8;
            v123 = v191 as [u8; 7];
            v95 = SUB71(v24._1_7_,6);
            v94 = CONCAT71(v24._1_7_,v24[0]) as [u8; 7];
            v97 = SUB71(v176,6);
            v96 = CONCAT71(v176,v175) as [u8; 7];
            v99 = ((v178 as [u8; 7]) >> 0x30) as u8;
            v98 = CONCAT71(v178,v177) as [u8; 7];
            v101 = v180;
            v100 = v179;
            v7._8_8_ = v183;
            v7._0_8_ = v182 as u64;
            v105 = SUB161(v181._0_16_,0xf);
            v104 = SUB167(v181._0_16_,8);
            v103 = SUB161(v181._0_16_,7);
            v102._0_7_ = SUB167(v181._0_16_,0);
            v37 = ((v183 as u64) >> 0x38) as u8;
            v107 = SUB168(v7._0_16_,7);
            v106 = SUB87(v182,0);
            v31 = 0;
            v30 = &mut v25 as *mut u32;
            v236 = ((&mut v27 as u64) >> 0x20) as u32;
            v235 = SUB84(&mut v27,0);
            v238 = ((&mut v31 as u64) >> 0x20) as u32;
            v237 = SUB84(&mut v31,0);
            v25 = v52;
            v155 = v54;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,&mut v27,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v30,0x10954a790);
            if v31 & 1 == 0 {
              /* kuna: unstructured goto to label_100c9b9b0 */ panic!("kuna: unstructured goto to label_100c9b9b0");
            }
            if v25 == 0xff {
              v46 = CONCAT35(v101 as [u8; 3],CONCAT41(v100,v99));
              if 0xd <= v46 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v96,v95),v46,1);
              }
            }
          }
          memcpy(&mut v25,v23,0x110);
          v14._4_4_ = v229;
          v14._0_4_ = v27;
          v14._8_4_ = v230;
          v14._12_4_ = v231;
          v15._4_4_ = v233;
          v15._0_4_ = v232;
          v15._8_8_ = v234;
          v156 = &mut v32;
          v158 = &mut v33;
          v31 = 0;
          v236 = ((&mut v29 as u64) >> 0x20) as u32;
          v235 = SUB84(&mut v29,0);
          v238 = ((&mut v31 as u64) >> 0x20) as u32;
          v237 = SUB84(&mut v31,0);
          v157 = a2;
          v159 = v54;
          v30 = &mut v25 as *mut u32;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,&mut v29,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v30,0x10954a7b8);
          if !(v31 & 1 == 0) {
            break;
          }
        }
        v40 = CONCAT71(v94,v25);
        if v40 != -2 {
          if (v40 != -1 && (v40 == 3)) {
            (**((CONCAT71(v96,v95) + 0x20) as *mut *mut *const ()))(CONCAT71(v102._0_7_,v101._3_1_),CONCAT71(v98,v97),CONCAT35(v101 as [u8; 3],CONCAT41(v100,v99)));
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v14);
          if v14._8_8_ != -1 {
            v40 = *((v14._8_8_ + 8) as *mut i64);
            *((v14._8_8_ + 8) as *mut i64) = v40 + -1;
            LORelease();
            if v40 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14._8_8_,0x50,8);
            }
          }
        }
        v6._0_16_ = a2[1];
        v94 = ((*(*a2 as *mut u64) as u64) >> 8) as [u8; 7];
        v25 = *(*a2 as *mut u64) as u8;
        v96 = ((*(&mut (*a2)[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v95 = *(&mut (*a2)[8] as *mut u64) as u8;
        v101._0_3_ = SUB163(v6._0_16_,0xd);
        v100 = SUB164(v6._0_16_,9);
        v99 = SUB161(v6._0_16_,8);
        v98 = SUB167(v6._0_16_,1);
        v97 = SUB161(v6._0_16_,0);
        v6._0_16_ = a2[2];
        v104 = SUB167(v6._0_16_,9);
        v103 = SUB161(v6._0_16_,8);
        v102._0_7_ = SUB167(v6._0_16_,1);
        v101._3_1_ = SUB161(v6._0_16_,0);
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow20engage_loaded_thread(a0,&mut v25,a7);
        v2 = *((a0 as i64 + 0x458) as *mut u8);
        if (((v2 != 2 && (*((a0 as i64 + 0x478) as *mut i64) == v39 && *((a0 as i64 + 0x470) as *mut i64) == v41)) && (*((a0 as i64 + 0x450) as *mut i64) == *(*a1 as *mut i64))) && (v2 == (*a1)[8])) {
          if v2 & 1 != 0 { // branch-flip
            if *((a0 as i64 + 0x461) as *mut i64) != *(&mut a1[1][1] as *mut i64) || *((a0 as i64 + 0x459) as *mut i64) != *(&mut (*a1)[9] as *mut i64) {
              /* kuna: unstructured goto to label_100c9b1f0 */ panic!("kuna: unstructured goto to label_100c9b1f0");
            }
          }
          else if (*((a0 as i64 + 0x459) as *mut i64) != *(&mut (*a1)[9] as *mut i64) || *((a0 as i64 + 0x461) as *mut i64) != *(&mut a1[1][1] as *mut i64)) || *((a0 as i64 + 0x469) as *mut i32) != *(&mut a1[1][9] as *mut i32) {
            /* kuna: unstructured goto to label_100c9b1f0 */ panic!("kuna: unstructured goto to label_100c9b1f0");
          }
          if ((*((a0 as i64 + 0x4a8) as *mut i64) == v58 && *((a0 as i64 + 0x4a0) as *mut i64) == v59 && (*((a0 as i64 + 0x480) as *mut i64) == *(*a2 as *mut i64))) && (*((a0 as i64 + 0x488) as *mut u8) == (*a2)[8])) {
            if *((a0 as i64 + 0x488) as *mut u8) & 1 != 0 { // branch-flip
              if *((a0 as i64 + 0x491) as *mut i64) != *(&mut a2[1][1] as *mut i64) || *((a0 as i64 + 0x489) as *mut i64) != *(&mut (*a2)[9] as *mut i64) {
                /* kuna: unstructured goto to label_100c9b1f0 */ panic!("kuna: unstructured goto to label_100c9b1f0");
              }
            }
            else if (*((a0 as i64 + 0x489) as *mut i64) != *(&mut (*a2)[9] as *mut i64) || *((a0 as i64 + 0x491) as *mut i64) != *(&mut a2[1][1] as *mut i64)) || *((a0 as i64 + 0x499) as *mut i32) != *(&mut a2[1][9] as *mut i32) {
              /* kuna: unstructured goto to label_100c9b1f0 */ panic!("kuna: unstructured goto to label_100c9b1f0");
            }
            *((a0 as i64 + 0x458) as *mut u8) = 2;
          }
        }
// label_100c9b1f0:
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v29);
        if v172 != -1 {
          v41 = *((v172 + 8) as *mut i64);
          *((v172 + 8) as *mut i64) = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v172,0x50,8);
          }
        }
        if v60 as i32 != 2 {
          v94 = ((v57 as u64) >> 8) as [u8; 7];
          v25 = v57 as u8;
          v95 = SUB81(v60,0);
          v11._8_4_ = v216;
          v11._0_8_ = CONCAT44(v215,v28);
          v11._12_4_ = v217;
          v99 = ((v217 as u32) >> 0x18) as u8;
          v98 = SUB167(v11._0_16_,8);
          v97 = ((v215 as u32) >> 0x18) as u8;
          v96 = CONCAT44(v215,v28) as [u8; 7];
          v102[4] = v221;
          v102._0_4_ = v220;
          v102._5_2_ = v222;
          v101 = v219;
          v100 = v218;
          v104 = v224;
          v103 = v223;
          __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity17ReviewOpenedEventNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1H_11DeltaWindow33open_subthread_with_parent_scrollsc_0EB1H_(a2,&mut v25);
          return;
        }
        return;
      }
      v60 = (v51 as u64) as *mut u32;
      v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,*((a0 as i64 + 0x930) as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
      v40 = SUB168(v6._0_16_,0);
      if v40 != 0 {
        (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v23);
        if v161 == 0xc9d60661509f9b0 as *mut u32 && v23._0_8_ == 0x82fccbc2fbb14205 {
          v6._0_16_ = *((v40 + 0x30) as *mut [u8; 16]);
          v46 = *((v40 + 0x28) as *mut u64);
          v100 = SUB164(v6._0_16_,9);
          v97 = SUB161(v6._0_16_,0);
          v96 = (v46 >> 8) as [u8; 7];
          v95 = v46 as u8;
          if ((v95 != 2 && (*((v40 + 0x48) as *mut i64) == v39 && *((v40 + 0x40) as *mut i64) == v41)) && ((*((v40 + 0x20) as *mut i64) == *(*a1 as *mut i64) && (v95 == (*a1)[8])))) {
            if v46 & 1 != 0 { // branch-flip
              if SUB168(v6._0_16_,1) != *(&mut a1[1][1] as *mut i64) || CONCAT17(v97,v96) != *(&mut (*a1)[9] as *mut i64) {
                /* kuna: unstructured goto to label_100c9aad4 */ panic!("kuna: unstructured goto to label_100c9aad4");
              }
            }
            else if (CONCAT17(v97,v96) != *(&mut (*a1)[9] as *mut i64) || SUB168(v6._0_16_,1) != *(&mut a1[1][1] as *mut i64)) || v100 != *(&mut a1[1][9] as *mut i32) {
              /* kuna: unstructured goto to label_100c9aad4 */ panic!("kuna: unstructured goto to label_100c9aad4");
            }
          }
          else {
// label_100c9aad4:
            v6._0_16_ = a1[1];
            v94 = ((*(*a1 as *mut u64) as u64) >> 8) as [u8; 7];
            v25 = *(*a1 as *mut u64) as u8;
            v96 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
            v95 = *(&mut (*a1)[8] as *mut u64) as u8;
            v101._0_3_ = SUB163(v6._0_16_,0xd);
            v100 = SUB164(v6._0_16_,9);
            v99 = SUB161(v6._0_16_,8);
            v98 = SUB167(v6._0_16_,1);
            v97 = SUB161(v6._0_16_,0);
            v6._0_16_ = a1[2];
            v104 = SUB167(v6._0_16_,9);
            v103 = SUB161(v6._0_16_,8);
            v102._0_7_ = SUB167(v6._0_16_,1);
            v101._3_1_ = SUB161(v6._0_16_,0);
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v25,a6,a7);
          }
          v6._0_16_ = a1[1];
          v94 = ((*(*a1 as *mut u64) as u64) >> 8) as [u8; 7];
          v25 = *(*a1 as *mut u64) as u8;
          v96 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
          v95 = *(&mut (*a1)[8] as *mut u64) as u8;
          v101._0_3_ = SUB163(v6._0_16_,0xd);
          v100 = SUB164(v6._0_16_,9);
          v99 = SUB161(v6._0_16_,8);
          v98 = SUB167(v6._0_16_,1);
          v97 = SUB161(v6._0_16_,0);
          v6._0_16_ = a1[2];
          v104 = SUB167(v6._0_16_,9);
          v103 = SUB161(v6._0_16_,8);
          v102._0_7_ = SUB167(v6._0_16_,1);
          v101._3_1_ = SUB161(v6._0_16_,0);
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25ensure_native_thread_view(v23,a0,&mut v25,a6,a7);
          if v23._0_4_ != 0 {
            v29 = v23._0_8_ as i64;
            v172 = v161 as i64;
            v173._0_16_ = v162._0_16_;
            v6._0_16_ = a2[1];
            v94 = ((*(*a2 as *mut u64) as u64) >> 8) as [u8; 7];
            v25 = *(*a2 as *mut u64) as u8;
            v96 = ((*(&mut (*a2)[8] as *mut u64) as u64) >> 8) as [u8; 7];
            v95 = *(&mut (*a2)[8] as *mut u64) as u8;
            v101._0_3_ = SUB163(v6._0_16_,0xd);
            v100 = SUB164(v6._0_16_,9);
            v99 = SUB161(v6._0_16_,8);
            v98 = SUB167(v6._0_16_,1);
            v97 = SUB161(v6._0_16_,0);
            v6._0_16_ = a2[2];
            v104 = SUB167(v6._0_16_,9);
            v103 = SUB161(v6._0_16_,8);
            v102._0_7_ = SUB167(v6._0_16_,1);
            v101._3_1_ = SUB161(v6._0_16_,0);
            __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow27change_thread_archive_state(a0,&mut v25,0,a6,a7);
            v2 = *((a0 as i64 + 0x458) as *mut u8);
            if ((v2 != 2 && (*((a0 as i64 + 0x478) as *mut i64) == v39 && *((a0 as i64 + 0x470) as *mut i64) == v41)) && ((*((a0 as i64 + 0x450) as *mut i64) == *(*a1 as *mut i64) && (v2 == (*a1)[8])))) {
              if v2 & 1 != 0 { // branch-flip
                if *((a0 as i64 + 0x461) as *mut i64) != *(&mut a1[1][1] as *mut i64) || *((a0 as i64 + 0x459) as *mut i64) != *(&mut (*a1)[9] as *mut i64) {
                  /* kuna: unstructured goto to label_100c9ad80 */ panic!("kuna: unstructured goto to label_100c9ad80");
                }
              }
              else if (*((a0 as i64 + 0x459) as *mut i64) != *(&mut (*a1)[9] as *mut i64) || *((a0 as i64 + 0x461) as *mut i64) != *(&mut a1[1][1] as *mut i64)) || *((a0 as i64 + 0x469) as *mut i32) != *(&mut a1[1][9] as *mut i32) {
                /* kuna: unstructured goto to label_100c9ad80 */ panic!("kuna: unstructured goto to label_100c9ad80");
              }
              if ((*((a0 as i64 + 0x4a8) as *mut i64) == v58 && *((a0 as i64 + 0x4a0) as *mut i64) == v59 && (*((a0 as i64 + 0x480) as *mut i64) == *(*a2 as *mut i64))) && (*((a0 as i64 + 0x488) as *mut u8) == (*a2)[8])) {
                if *((a0 as i64 + 0x488) as *mut u8) == 0 {
                  /* kuna: unstructured goto to label_100c9b9bc */ panic!("kuna: unstructured goto to label_100c9b9bc");
                }
                v38 = *((a0 as i64 + 0x489) as *mut i64) == *(&mut (*a2)[9] as *mut i64) && *((a0 as i64 + 0x491) as *mut i64) == *(&mut a2[1][1] as *mut i64);
                /* kuna: unstructured goto to label_100c9b9e0 */ panic!("kuna: unstructured goto to label_100c9b9e0");
              }
            }
// label_100c9ad80:
            v38 = 0;
            v2 = *((a0 as i64 + 0x4b8) as *mut u8);
            if v2 == 2 {
              /* kuna: unstructured goto to label_100c9ae14 */ panic!("kuna: unstructured goto to label_100c9ae14");
            }
            /* kuna: unstructured goto to label_100c9ad90 */ panic!("kuna: unstructured goto to label_100c9ad90");
          }
          v23._0_16_ = *a1;
          v162._0_16_ = a1[1];
          v163._0_16_ = a1[2];
          v164._0_16_ = *a2;
          v165._0_16_ = a2[1];
          v166._0_16_ = a2[2];
          v96 = SUB167(v23._0_16_,9);
          v95 = SUB161(v23._0_16_,8);
          v94 = SUB167(v23._0_16_,1);
          v25 = SUB161(v23._0_16_,0);
          v101._0_3_ = SUB163(v162._0_16_,0xd);
          v100 = SUB164(v162._0_16_,9);
          v99 = SUB161(v162._0_16_,8);
          v98 = SUB167(v162._0_16_,1);
          v97 = SUB161(v162._0_16_,0);
          v110 = SUB167(v165._0_16_,9);
          v109 = SUB161(v165._0_16_,8);
          v108 = SUB167(v165._0_16_,1);
          v37 = SUB161(v165._0_16_,0);
          v114 = SUB167(v166._0_16_,9);
          v113 = SUB161(v166._0_16_,8);
          v112 = SUB167(v166._0_16_,1);
          v111 = SUB161(v166._0_16_,0);
          v104 = SUB167(v163._0_16_,9);
          v103 = SUB161(v163._0_16_,8);
          v102._0_7_ = SUB167(v163._0_16_,1);
          v101._3_1_ = SUB161(v163._0_16_,0);
          v107 = SUB168(v164._0_16_,8);
          v106 = SUB167(v164._0_16_,1);
          v105 = SUB161(v164._0_16_,0);
          v115 = 0;
          v116 = a4;
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v25);
          /* kuna: unstructured goto to label_100c9ac10 */ panic!("kuna: unstructured goto to label_100c9ac10");
        }
      }
    }
    else {
// label_100c9ba20:
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,0x1095468c0);
    }
// label_100c9ba44:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1f,0x1095468c0);
    v46 = v45;
    v47 = v48;
// label_100c9ba68:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v47,0x10957fe08);
  }
  else {
    v2 = a3 as u8;
    if v54 as u64 & 1 == 0 {
      v23._0_16_ = *a1;
      v162._0_16_ = a1[1];
      v163._0_16_ = a1[2];
      v164._0_16_ = *a2;
      v165._0_16_ = a2[1];
      v166._0_16_ = a2[2];
      v96 = SUB167(v23._0_16_,9);
      v95 = SUB161(v23._0_16_,8);
      v94 = SUB167(v23._0_16_,1);
      v25 = SUB161(v23._0_16_,0);
      v101._0_3_ = SUB163(v162._0_16_,0xd);
      v100 = SUB164(v162._0_16_,9);
      v99 = SUB161(v162._0_16_,8);
      v98 = SUB167(v162._0_16_,1);
      v97 = SUB161(v162._0_16_,0);
      v110 = SUB167(v165._0_16_,9);
      v109 = SUB161(v165._0_16_,8);
      v108 = SUB167(v165._0_16_,1);
      v37 = SUB161(v165._0_16_,0);
      v114 = SUB167(v166._0_16_,9);
      v113 = SUB161(v166._0_16_,8);
      v112 = SUB167(v166._0_16_,1);
      v111 = SUB161(v166._0_16_,0);
      v104 = SUB167(v163._0_16_,9);
      v103 = SUB161(v163._0_16_,8);
      v102._0_7_ = SUB167(v163._0_16_,1);
      v101._3_1_ = SUB161(v163._0_16_,0);
      v107 = SUB168(v164._0_16_,8);
      v106 = SUB167(v164._0_16_,1);
      v105 = SUB161(v164._0_16_,0);
      v115 = v2;
      v116 = a4;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v25);
      v6._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a2);
      v46 = SUB168(v6._0_16_,8);
      if SUB168(v6._0_16_,0) != 1 {
// label_100c9a620:
        if __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a2) == 1 {
          return;
        }
        v6._0_16_ = a2[1];
        v94 = ((*(*a2 as *mut u64) as u64) >> 8) as [u8; 7];
        v25 = *(*a2 as *mut u64) as u8;
        v96 = ((*(&mut (*a2)[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v95 = *(&mut (*a2)[8] as *mut u64) as u8;
        v101._0_3_ = SUB163(v6._0_16_,0xd);
        v100 = SUB164(v6._0_16_,9);
        v99 = SUB161(v6._0_16_,8);
        v98 = SUB167(v6._0_16_,1);
        v97 = SUB161(v6._0_16_,0);
        v6._0_16_ = a2[2];
        v104 = SUB167(v6._0_16_,9);
        v103 = SUB161(v6._0_16_,8);
        v102._0_7_ = SUB167(v6._0_16_,1);
        v101._3_1_ = SUB161(v6._0_16_,0);
        if __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow17start_thread_load(a0,&mut v25,a6,a7) & 1 == 0 {
          v116 = 2;
          __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v25);
          return;
        }
        return;
      }
      v47 = *((a0 as i64 + 0x208) as *mut u64);
      if v46 < v47 {
        if (*((*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut i64) == 5 && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12shift_removeBO_EB1m_(&mut v25,a0 as i64 + 0x1f8,a2), CONCAT71(v94,v25) != -1)) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs8hsSsqM5tuH_9delta_app11ThreadStateEBD_(&mut v25);
        }
        /* kuna: unstructured goto to label_100c9a620 */ panic!("kuna: unstructured goto to label_100c9a620");
      }
      /* kuna: unstructured goto to label_100c9ba68 */ panic!("kuna: unstructured goto to label_100c9ba68");
    }
    v10._0_16_ = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsd3o7nXBhynO_6thread8ThreadIdNtCs8hsSsqM5tuH_9delta_app11ThreadStateE12get_index_ofBO_EB1m_(a0 as i64 + 0x1f8,a1);
    v46 = SUB168(v10._0_16_,8);
    if SUB168(v10._0_16_,0) != 1 {
// label_100c9a3e4:
      v23._0_16_ = *a1;
      v162._0_16_ = a1[1];
      v163._0_16_ = a1[2];
      v164._0_16_ = *a2;
      v165._0_16_ = a2[1];
      v166._0_16_ = a2[2];
      v96 = SUB167(v23._0_16_,9);
      v95 = SUB161(v23._0_16_,8);
      v94 = SUB167(v23._0_16_,1);
      v25 = SUB161(v23._0_16_,0);
      v101._0_3_ = SUB163(v162._0_16_,0xd);
      v100 = SUB164(v162._0_16_,9);
      v99 = SUB161(v162._0_16_,8);
      v98 = SUB167(v162._0_16_,1);
      v97 = SUB161(v162._0_16_,0);
      v110 = SUB167(v165._0_16_,9);
      v109 = SUB161(v165._0_16_,8);
      v108 = SUB167(v165._0_16_,1);
      v37 = SUB161(v165._0_16_,0);
      v114 = SUB167(v166._0_16_,9);
      v113 = SUB161(v166._0_16_,8);
      v112 = SUB167(v166._0_16_,1);
      v111 = SUB161(v166._0_16_,0);
      v104 = SUB167(v163._0_16_,9);
      v103 = SUB161(v163._0_16_,8);
      v102._0_7_ = SUB167(v163._0_16_,1);
      v101._3_1_ = SUB161(v163._0_16_,0);
      v107 = SUB168(v164._0_16_,8);
      v106 = SUB167(v164._0_16_,1);
      v105 = SUB161(v164._0_16_,0);
      v115 = v2;
      v116 = a4;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v25);
      v6._0_16_ = a1[1];
      v94 = ((*(*a1 as *mut u64) as u64) >> 8) as [u8; 7];
      v25 = *(*a1 as *mut u64) as u8;
      v96 = ((*(&mut (*a1)[8] as *mut u64) as u64) >> 8) as [u8; 7];
      v95 = *(&mut (*a1)[8] as *mut u64) as u8;
      v101._0_3_ = SUB163(v6._0_16_,0xd);
      v100 = SUB164(v6._0_16_,9);
      v99 = SUB161(v6._0_16_,8);
      v98 = SUB167(v6._0_16_,1);
      v97 = SUB161(v6._0_16_,0);
      v6._0_16_ = a1[2];
      v104 = SUB167(v6._0_16_,9);
      v103 = SUB161(v6._0_16_,8);
      v102._0_7_ = SUB167(v6._0_16_,1);
      v101._3_1_ = SUB161(v6._0_16_,0);
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,&mut v25,a6,a7);
      return;
    }
    v47 = *((a0 as i64 + 0x208) as *mut u64);
    if v47 <= v46 {
      /* kuna: unstructured goto to label_100c9ba68 */ panic!("kuna: unstructured goto to label_100c9ba68");
    }
    if 2 <= *((*((a0 as i64 + 0x200) as *mut i64) + v46 * 0x1570) as *mut u64) {
      /* kuna: unstructured goto to label_100c9a3e4 */ panic!("kuna: unstructured goto to label_100c9a3e4");
    }
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25);
    memcpy(v23,&mut v25,0x1420);
    v59 = *(*a1 as *mut i64);
    v3 = (*a1)[8];
    v58._4_4_ = ((v58 as u64) >> 0x20) as u32;
    v58 = CONCAT44(v58._4_4_,v3 as u32);
    v57 = *(&mut a1[1][1] as *mut i64);
    v40 = *(&mut (*a1)[9] as *mut i64);
    v53 = &mut a1[1][9];
    v168 = ((*(v53 as *mut u32) as u32) >> 8) as u16;
    v31 = *(v53 as *mut u32) as u8;
    v169 = *(&mut a1[1][0xc] as *mut u32);
    v171 = ((*(&mut a1[1][0xc] as *mut u32) as u32) >> 8) as [u8; 3];
    v170._0_3_ = *(v53 as *mut u32) as [u8; 3];
    v170._3_1_ = *(&mut a1[1][0xc] as *mut u32) as u8;
    v29 = *(*a2 as *mut i64);
    v172 = *(&mut (*a2)[8] as *mut i64);
    v173._0_16_ = a2[1];
    v174._0_16_ = a2[2];
    v34 = a5 as u8;
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread8children(&mut v25,v23);
    v49 = CONCAT71(v96,v95) + CONCAT71(v98,v97) * 0x120;
    v215 = ((v96 as [u8; 7]) >> 0x18) as u32;
    v28 = CONCAT71(v96,v95) as u32;
    v219 = ((v94 as [u8; 7]) >> 0x18) as u32;
    v218 = CONCAT71(v94,v25) as u32;
    v223 = ((v49 as u64) >> 0x38) as u8;
    v222 = ((v49 as u64) >> 0x28) as u16;
    v221 = ((v49 as u64) >> 0x20) as u8;
    v220 = v49 as u32;
    v216 = v28;
    v217 = v215;
    __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtB10_10subthreads15ThreadReferenceEENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvB27_4find5checkBX_NCNvMse_Cs8hsSsqM5tuH_9delta_appNtB3J_11DeltaWindow26open_loading_subthread_tab0E0INtNtNtB2f_3ops12control_flow11ControlFlowBX_EEB3J_(&mut v25,&mut v28,&mut v29);
    if CONCAT71(v106,v105) == -1 {
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtBZ_10subthreads15ThreadReferenceEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28);
      v116 = 2;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,&mut v25);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v23); // return-dupe
      return;
    }
    memcpy(v24,&mut v25,0x120);
    v141 = (CONCAT17(v208,v207) >> 8) as [u8; 7];
    v140 = v207 as u8;
    v143 = (CONCAT17(v210,v209) >> 8) as [u8; 7];
    v142 = v209 as u8;
    v145 = ((v211 as u64) >> 8) as [u8; 7];
    v144 = v211 as u8;
    v147 = ((v212 as u64) >> 8) as [u8; 7];
    v146 = v212 as u8;
    v149 = ((v213 as u64) >> 8) as [u8; 7];
    v148 = v213 as u8;
    v151 = ((v214 as u64) >> 8) as [u8; 7];
    v150 = v214 as u8;
    v125 = ((v198 as u64) >> 8) as [u8; 7];
    v124 = v198 as u8;
    v127 = ((v199 as u64) >> 8) as [u8; 7];
    v126 = v199 as u8;
    v129 = ((v200 as u64) >> 8) as [u8; 7];
    v128 = v200 as u8;
    v131 = ((v201 as u64) >> 8) as [u8; 7];
    v130 = v201 as u8;
    v133 = ((v202 as u64) >> 8) as [u8; 7];
    v132 = v202 as u8;
    v135 = ((v203 as u64) >> 8) as [u8; 7];
    v134 = v203 as u8;
    v137 = ((v204 as u64) >> 8) as [u8; 7];
    v136 = v204 as u8;
    v139 = (CONCAT17(v206,v205) >> 8) as [u8; 7];
    v138 = v205 as u8;
    v108 = ((v190 as u64) >> 8) as [u8; 7];
    v37 = v190 as u8;
    v110 = ((v191 as u64) >> 8) as [u8; 7];
    v109 = v191 as u8;
    v112 = ((v192 as u64) >> 8) as [u8; 7];
    v111 = v192 as u8;
    v114 = ((v193 as u64) >> 8) as [u8; 7];
    v113 = v193 as u8;
    v117 = ((v194 as u64) >> 0x10) as [u8; 6];
    v116 = ((v194 as u64) >> 8) as u8;
    v115 = v194 as u8;
    v119 = ((v195 as u64) >> 8) as [u8; 7];
    v118 = v195 as u8;
    v121 = ((v196 as u64) >> 8) as [u8; 7];
    v120 = v196 as u8;
    v123 = ((v197 as u64) >> 8) as [u8; 7];
    v122 = v197 as u8;
    v94 = ((v182 as u64) >> 8) as [u8; 7];
    v25 = v182 as u8;
    v96 = ((v183 as u64) >> 8) as [u8; 7];
    v95 = v183 as u8;
    v98 = SUB167(v184._0_16_,1);
    v97 = SUB161(v184._0_16_,0);
    v101._0_3_ = SUB163(v184._0_16_,0xd);
    v100 = SUB164(v184._0_16_,9);
    v99 = SUB161(v184._0_16_,8);
    v104 = SUB167(v185._0_16_,9);
    v103 = SUB161(v185._0_16_,8);
    v102._0_7_ = SUB167(v185._0_16_,1);
    v101._3_1_ = SUB161(v185._0_16_,0);
    v107 = v189;
    v106 = SUB87(CONCAT62(v188,CONCAT11(v187,v186)) >> 8,0);
    v105 = v186;
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtCsd3o7nXBhynO_6thread8ThreadIdNtNtBZ_10subthreads15ThreadReferenceEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28);
    v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,*((a0 as i64 + 0x930) as *mut u32),*((a0 as i64 + 0x934) as *mut u32));
    v49 = SUB168(v10._0_16_,0);
    if (v49 == 0 || ((**((SUB168(v10._0_16_,8) + 0x18) as *mut *mut *const ()))(v24), CONCAT71(v176,v175) != 0xc9d60661509f9b0 || CONCAT71(v24._1_7_,v24[0]) != -0x7d03343d044ebdfb)) {
      /* kuna: unstructured goto to label_100c9ba44 */ panic!("kuna: unstructured goto to label_100c9ba44");
    }
    v8._0_16_ = *((v49 + 0x30) as *mut [u8; 16]);
    v10._0_16_ = *((v49 + 0x40) as *mut [u8; 16]);
    v13._0_16_ = *((v49 + 0x20) as *mut [u8; 16]);
    v223 = SUB161(v8._0_16_,0xf);
    v222 = SUB162(v8._0_16_,0xd);
    v221 = SUB161(v8._0_16_,0xc);
    v220 = SUB164(v8._0_16_,8);
    v219 = SUB164(v8._0_16_,4);
    v218 = SUB164(v8._0_16_,0);
    v226 = SUB168(v10._0_16_,8);
    v225 = SUB161(v10._0_16_,7);
    v224 = SUB167(v10._0_16_,0);
    v217 = SUB164(v13._0_16_,0xc);
    v216 = SUB164(v13._0_16_,8);
    v215 = SUB164(v13._0_16_,4);
    v28 = SUB164(v13._0_16_,0);
    v24._1_7_ = SUB87((v59 as u64) >> 8,0);
    v18 = v24._1_7_;
    v24[0] = v59 as u8;
    v17 = v24[0];
    v179._0_1_ = ((v57 as u64) >> 0x38) as u8;
    v22 = v179 as u8;
    v178 = v57 as [u8; 7];
    v21 = v178;
    v177 = ((v40 as u64) >> 0x38) as u8;
    v20 = v177;
    v176 = SUB87(v40,0);
    v19 = v176;
    v179._1_3_ = *(v53 as *mut u32) as [u8; 3];
    v180 = *(&mut a1[1][0xc] as *mut u32);
    v216._0_1_ = SUB161(v13._0_16_,8);
    v38 = v216 as u8 != 2;
    if (v38 && (((v226 == v39 && SUB168(v10._0_16_,0) == v41 && (SUB168(v13._0_16_,0) == v59)) && (v38 = v216 as u8 == v3 & 1, v38)))) {
      v4 = v216 as u8 & 1;
      v218._0_1_ = SUB161(v8._0_16_,0); // branch-flip
      if v4 != 0 {
        v49 = CONCAT17(v218 as u8,SUB167(v13._0_16_,9));
        if SUB168(v8._0_16_,1) != v57 || v49 != v40 {
          /* kuna: unstructured goto to label_100c9b2fc */ panic!("kuna: unstructured goto to label_100c9b2fc");
        }
      }
      else {
        v49 = CONCAT17(v218 as u8,SUB167(v13._0_16_,9));
        if (v49 != v40 || SUB168(v8._0_16_,1) != v57) || SUB164(v8._0_16_,9) != CONCAT13(v180 as u8,v179._1_3_) {
          /* kuna: unstructured goto to label_100c9b2fc */ panic!("kuna: unstructured goto to label_100c9b2fc");
        }
      }
    }
    else {
// label_100c9b2fc:
      v187 = 2;
      v175 = v3;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,v24);
      v179._1_3_ = *(v53 as *mut u32) as [u8; 3];
      v179 = CONCAT31(v179._1_3_,v22);
      v180 = *(&mut a1[1][0xc] as *mut u32);
      v24[0] = v17;
      v24._1_7_ = v18;
      v175 = v3;
      v176 = v19;
      v177 = v20;
      v178 = v21;
      v181._0_16_ = v6._0_16_;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow13select_thread(a0,v24,a6,a7);
    }
    v179._1_3_ = v170 as [u8; 3];
    v179 = CONCAT31(v179._1_3_,v22);
    v180 = CONCAT31(v171,v170._3_1_);
    a1 = v24 as *mut [u8; 16];
    v24[0] = v17;
    v24._1_7_ = v18;
    v175 = v3;
    v176 = v19;
    v177 = v20;
    v178 = v21;
    v181._0_16_ = v5._0_16_;
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25ensure_native_thread_view(&mut v28,a0,v24,a6,a7);
    if v28 == 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtCsd3o7nXBhynO_6thread10ThreadDataEECs8hsSsqM5tuH_9delta_app(&mut v37);
      if CONCAT71(v104,v103) != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v106,v105),CONCAT71(v104,v103),1);
      }
// label_100c9b910:
      if CONCAT71(v94,v25) == 3 {
        (**((CONCAT71(v96,v95) + 0x20) as *mut *mut *const ()))(CONCAT71(v102._0_7_,v101._3_1_),CONCAT71(v98,v97),CONCAT35(v101 as [u8; 3],CONCAT41(v100,v99)));
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECs8hsSsqM5tuH_9delta_app(v23);
      return;
    }
    v228 = CONCAT44(v217,v216);
    v12._4_4_ = v219;
    v12._0_4_ = v218;
    v12._8_4_ = v220;
    v12[0xc] = v221;
    v12._13_2_ = v222;
    v12[0xf] = v223;
    v227 = v215;
    v26 = v28;
    v176 = v106;
    v175 = v105;
    v24._1_7_ = v104;
    v24[0] = v103;
    v178 = ((v107 as u64) >> 8) as [u8; 7];
    v177 = v107 as u8;
    v180 = ((&mut v29 as u64) >> 0x20) as u32;
    v179 = SUB84(&mut v29,0);
    v181._8_8_ = &mut v34 as u64;
    v181._0_8_ = &mut v25 as u64;
    v215 = 0;
    v28 = 0;
    v229 = ((a1 as u64) >> 0x20) as u32;
    v27 = a1 as u32;
    v231 = ((&mut v26 as u64) >> 0x20) as u32;
    v230 = SUB84(&mut v26,0);
    v233 = ((&mut v28 as u64) >> 0x20) as u32;
    v232 = SUB84(&mut v28,0);
    v182 = a6;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,&mut v26,_delta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x2f,&mut v27,0x10954a3d0);
    v51 = v216;
    v54 = &mut v28;
    if v28 & 1 == 0 {
      /* kuna: unstructured goto to label_100c9b9b0 */ panic!("kuna: unstructured goto to label_100c9b9b0");
    }
    a1 = (v216 as u64) as *mut [u8; 16];
    v30 = CONCAT44(v218,v217) as *mut u32;
    v235 = v219;
    v55 = CONCAT17(v223,CONCAT25(v222,CONCAT14(v221,v220)));
    v13._8_7_ = v224;
    v13._0_8_ = v55;
    v13[0xf] = v225;
    v239 = SUB164(v13._0_16_,0xc);
    v238 = v224 as u32;
    v237 = ((v55 as u64) >> 0x20) as u32;
    v236 = v220;
    v49 = CONCAT71(v24._1_7_,v24[0]);
    if (v49 != -1 && (v49 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v176,v175),v49,1);
    }
    if v51 == 0 {
      v187 = 2;
      __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,v24);
// label_100c9b8c8:
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v26);
      if v228 != -1 {
        v41 = *((v228 + 8) as *mut i64);
        *((v228 + 8) as *mut i64) = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v228,0x50,8);
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtCsd3o7nXBhynO_6thread10ThreadDataEECs8hsSsqM5tuH_9delta_app(&mut v37);
      /* kuna: unstructured goto to label_100c9b910 */ panic!("kuna: unstructured goto to label_100c9b910");
    }
    v27 = v51;
    v230 = ((v30 as u64) >> 0x20) as u32;
    v229 = SUB84(v30,0);
    v231 = v235;
    v234 = CONCAT44(v239,v238);
    v233 = v237;
    v232 = v236;
    v179 = CONCAT31(CONCAT21(v168,v31),v22);
    v180 = v169;
    v182 = *(*a2 as *mut *mut u32);
    v183 = *(&mut (*a2)[8] as *mut u64);
    v184._0_16_ = a2[1];
    v185._0_16_ = a2[2];
    v24[0] = v17;
    v24._1_7_ = v18;
    v175 = v3;
    v176 = v19;
    v177 = v20;
    v178 = v21;
    v181._0_16_ = v16._0_16_;
    v186 = v2;
    v187 = a4;
    __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31set_pending_subthread_selection(a0,v24);
    a2 = v24 as *mut [u8; 16];
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a7 + 0x28,a1,v229);
    v49 = SUB168(v6._0_16_,0);
    if (v49 != 0 && ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v24), CONCAT71(v176,v175) == -0xca58544660c4f9 && CONCAT71(v24._1_7_,v24[0]) == 0x230aacb6a52ee843)) {
      if (*((v49 + 0xd0) as *mut i32) != 0 || ((*((v49 + 0xf0) as *mut i64) == 0 && (*((v49 + 0xf8) as *mut i64) == 0)))) {
        v6._0_16_ = __RNvMs0_NtCsbUEgOCc5a7I_12futures_util9abortableNtB5_11AbortHandle8new_pair();
        a0 = SUB168(v6._0_16_,8);
        v215 = SUB164(v6._0_16_,4);
        v28 = SUB164(v6._0_16_,0);
        v30 = (v30 as u64 & 0xffffffffffffff00) as *mut u32;
        v24._1_7_ = SUB87((&mut v28 as u64) >> 8,0);
        v24[0] = &mut v28 as u8;
        v176 = SUB87((&mut v27 as u64) >> 8,0);
        v175 = &mut v27 as u8;
        v178 = ((&mut v30 as u64) >> 8) as [u8; 7];
        v177 = SUB81(&mut v30,0);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a7,&mut v27,_pane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1d,v24,0x109549e08);
        if v30 as u64 & 1 != 0 {
          v9 = CONCAT44(v215,v28) as *mut i64;
          if v9 != core::ptr::null_mut__ {
            v49 = *v9;
            *v9 = v49 + -1;
            LORelease();
            if v49 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbUEgOCc5a7I_12futures_util9abortable10AbortInnerE9drop_slowCs6GMvA002GQE_4pane(&mut v28);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v35,&mut v27);
          memcpy(v36,v23,0x1420);
          v244 = v29;
          v245 = v172;
          v246 = v173._0_8_;
          v247 = v173._8_8_;
          v248 = v174._0_8_;
          v249 = v174._8_8_;
          v56 = a7[1];
          v6._0_16_ = *(&mut a7[3] as *mut [u8; 16]);
          v176 = SUB167(v6._0_16_,9);
          v175 = SUB161(v6._0_16_,8);
          v24._1_7_ = SUB167(v6._0_16_,1);
          v24[0] = SUB161(v6._0_16_,0);
          v49 = a7[2];
          if (v49 == -1 || (v42 = *((v49 + 8) as *mut i64), *((v49 + 8) as *mut i64) = v42 + 1, 0 <= v42)) {
            v30 = SUB168(v6._0_16_,0);
            v236 = SUB164(v6._0_16_,0xc);
            v235 = SUB164(v6._0_16_,8);
            v42 = *a7;
            v6._0_16_ = *(&mut a6[0x688] as *mut [u8; 16]);
            v5._0_16_ = *(&mut a6[0x68c] as *mut [u8; 16]);
            v217 = SUB164(v6._0_16_,0xc);
            v216 = SUB164(v6._0_16_,8);
            v215 = SUB164(v6._0_16_,4);
            v28 = SUB164(v6._0_16_,0);
            v223 = SUB161(v5._0_16_,0xf);
            v222 = SUB162(v5._0_16_,0xd);
            v221 = SUB161(v5._0_16_,0xc);
            v220 = SUB164(v5._0_16_,8);
            v219 = SUB164(v5._0_16_,4);
            v218 = SUB164(v5._0_16_,0);
            v225 = ((*(&mut a6[0x690] as *mut u64) as u64) >> 0x38) as u8;
            v224 = *(&mut a6[0x690] as *mut u64) as [u8; 7];
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v24,v42,0x1095524f0);
            v43 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x6320) as *mut ();
            memcpy(v43,v36,0x1450);
            *((v43 as i64 + 0x1450) as *mut i64) = v59;
            *((v43 as i64 + 0x1458) as *mut u8) = v3;
            *((v43 as i64 + 0x1461) as *mut i64) = v57;
            *((v43 as i64 + 0x1469) as *mut u32) = v170;
            *((v43 as i64 + 0x1459) as *mut i64) = v40;
            *((v43 as i64 + 0x146c) as *mut u32) = CONCAT31(v171,v170._3_1_);
            *((v43 as i64 + 0x1478) as *mut i64) = v39;
            *((v43 as i64 + 0x1470) as *mut i64) = v41;
            *((v43 as i64 + 0x1480) as *mut *mut ()) = a0;
            *((v43 as i64 + 0x1488) as *mut u64) = v35;
            *((v43 as i64 + 0x1490) as *mut u64) = v240;
            *((v43 as i64 + 0x1498) as *mut u64) = v241;
            *((v43 as i64 + 0x14a0) as *mut u64) = v242;
            *((v43 as i64 + 0x14a8) as *mut u8) = a4;
            *((v43 as i64 + 0x14b0) as *mut i64) = v56;
            *((v43 as i64 + 0x14b8) as *mut i64) = v49;
            *((v43 as i64 + 0x14c0) as *mut *mut u32) = v30;
            *((v43 as i64 + 0x14c8) as *mut u64) = CONCAT44(v236,v235);
            *((v43 as i64 + 0x14d0) as *mut u64) = CONCAT44(v215,v28);
            *((v43 as i64 + 0x14d8) as *mut u64) = CONCAT44(v217,v216);
            *((v43 as i64 + 0x14e0) as *mut u64) = CONCAT44(v219,v218);
            *((v43 as i64 + 0x14e8) as *mut u64) = CONCAT17(v223,CONCAT25(v222,CONCAT14(v221,v220)));
            *((v43 as i64 + 0x14f0) as *mut u64) = CONCAT17(v225,v224);
            *((v43 as i64 + 0x1538) as *mut u64) = v184._0_8_;
            *((v43 as i64 + 0x1540) as *mut u64) = v184._8_8_;
            *((v43 as i64 + 0x1548) as *mut u64) = v185._0_8_;
            *((v43 as i64 + 0x1550) as *mut u64) = v185._8_8_;
            *((v43 as i64 + 0x1558) as *mut u64) = CONCAT62(v188,CONCAT11(v187,v186));
            *((v43 as i64 + 0x14f8) as *mut u64) = CONCAT71(v24._1_7_,v24[0]);
            *((v43 as i64 + 0x1500) as *mut u64) = CONCAT71(v176,v175);
            *((v43 as i64 + 0x1508) as *mut u64) = CONCAT71(v178,v177);
            *((v43 as i64 + 0x1510) as *mut u64) = CONCAT44(v180,v179);
            v8._8_8_ = v183;
            v8._0_8_ = v182 as u64;
            *((v43 as i64 + 0x1518) as *mut [u8; 16]) = v181._0_16_;
            *((v43 as i64 + 0x1528) as *mut [u8; 16]) = v8._0_16_;
            *((v43 as i64 + 0x6318) as *mut u8) = 0;
            v44 = __RNvNtCshxvaOLs88l5_5alloc5boxed14box_new_uninit(0x10) as *mut u64;
            *v44 = v43 as u64;
            v44[1] = 0x109547b20;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(v24,v42 + 0x298,v44,0x109547000,0x1095524f0);
            __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(v24);
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v27);
            v41 = CONCAT44(v231,v230);
            if v41 != -1 {
              v39 = *((v41 + 8) as *mut i64);
              *((v41 + 8) as *mut i64) = v39 + -1;
              LORelease();
              if v39 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,0x50,8);
              }
            }
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v26);
            if v228 != -1 {
              v41 = *((v228 + 8) as *mut i64);
              *((v228 + 8) as *mut i64) = v41 + -1;
              LORelease();
              if v41 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v228,0x50,8);
              }
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtCsd3o7nXBhynO_6thread10ThreadDataEECs8hsSsqM5tuH_9delta_app(&mut v37);
            if CONCAT71(v94,v25) == 3 {
              (**((CONCAT71(v96,v95) + 0x20) as *mut *mut *const ()))(CONCAT71(v102._0_7_,v101._3_1_),CONCAT71(v98,v97),CONCAT35(v101 as [u8; 3],CONCAT41(v100,v99)));
              return;
            }
            return;
          }
          (*(SoftwareBreakpoint(1,0x100c9baa4) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        /* kuna: unstructured goto to label_100c9b9b0 */ panic!("kuna: unstructured goto to label_100c9b9b0");
      }
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v27);
      v41 = CONCAT44(v231,v230);
      if v41 != -1 {
        v39 = *((v41 + 8) as *mut i64);
        *((v41 + 8) as *mut i64) = v39 + -1;
        LORelease();
        if v39 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,0x50,8);
        }
      }
      /* kuna: unstructured goto to label_100c9b8c8 */ panic!("kuna: unstructured goto to label_100c9b8c8");
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadViewdelta_app::DeltaWindowdelta_common::onboarding::LlmProviderOnboardingdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::network_status::NetworkStatusdelta_common::cloud_runner_session::CloudRunnerSessiondelta_common::inbox::InboxPopoverdelta_common::toast::StatusToastpane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,4,_pane::loading_tab::LoadingTabthread_view::subthread_picker::SubthreadPickerthread_view::background_terminals::BackgroundTerminalsdelta_app::tag_picker::TagPickerdelta_app::thread_list::ThreadListdelta_app::askpass_modal::AskPassModaldelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::thread_details::ThreadDetailsModaldelta_app::command_palette::CommandPalettedelta_app::thread_switcher::ThreadSwitcherdelta_app::keyboard_shortcuts::KeyboardShortcutsModaldelta_app::native_thread_view::NativeThreadViewdelta_app::invite_members_modal::InviteMembersModalthread::actor_cache::ActorCachedelta_app::auto_update::AutoUpdaterdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts_,0x1d,0x1095468c0);
  (*(SoftwareBreakpoint(1,0x100c9baa4) as *mut *const ()))();
  return;
}