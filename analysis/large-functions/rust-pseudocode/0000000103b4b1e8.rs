// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103b4b1e8
// Symbol: __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex5empty
// Demangled: <delta_common::action_groups::ActionGroupIndex>::empty

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex5empty(mut a0: *mut u64, mut a1: *mut (), mut a2: u8)
{
  let mut v1: [u8; 16]; // q3 | stack - 0x490
  let mut v2: [u8; 16]; // stack - 0x4c0
  let mut v3: [u8; 16]; // stack - 0x4b0
  let mut v4: u64; // d0 | stack - 0x11a0 | stack - 0x860
  let mut v5: u64; // q0 | stack - 0x1198 | stack - 0x11e8 | stack - 0x858
  let mut v6: u64; // d1 | stack - 0x1190 | stack - 0x850
  let mut v7: u64; // q1 | stack - 0x1188 | stack - 0x11d8 | stack - 0x848
  let mut v8: u64; // d0 | stack - 0x1230 | stack - 0x4c0 | stack - 0xf0
  let mut v9: u64; // q0 | stack - 0x1228 | stack - 0x4b8 | stack - 0xe8
  let mut v10: u64; // d1 | stack - 0x1220 | stack - 0x4b0 | stack - 0xe0
  let mut v11: u64; // q1 | stack - 0x1218 | stack - 0x4a8 | stack - 0xd8
  let mut v12: u64; // d0 | d1 | stack - 0x1130 | stack - 0x11f0 | stack - 0x1350 | stack - 0xb0
  let mut v13: i64; // tmp_ldxn | x8
  let mut v14: u64; // d0 | stack - 0x110 | stack - 0x1718 | stack - 0x470 | stack - 0x840 | x0 | x8
  let mut v15: *mut [u8; 16]; // x0 | x21
  let mut v16: *mut u64; // x0 | x23
  let mut v17: u64; // x8 | x9
  let mut v18: u64; // d0 | d1 | ram 0x109766cb0 | stack - 0x1140 | stack - 0x1310 | stack - 0x1740 | stack - 0x480 | x8
  let mut v19: u64; // stack - 0x10f0 | stack - 0x11b0 | stack - 0x70 | x8 | x9
  let mut v20: *mut i64; // x20
  let mut v21: u64; // x22
  let mut v22: *mut u64; // x24
  let mut v23: *mut u64; // x25
  let mut v24: *mut u64; // x26
  let mut v25: u64; // x27
  let mut v26: u64; // x28
  let mut v27: u64; // d0 | q0 | q1 | ram 0x109766cb8 | stack - 0x1160 | stack - 0x1330 | stack - 0x1738 | stack - 0x4a0
  let mut v28: u64; // d0 | d1 | stack - 0x1170 | stack - 0x1340 | stack - 0x4b0
  let mut v29: u64; // d0 | d1 | ram 0x109766cc0 | stack - 0x130 | stack - 0x1730 | stack - 0x450 | stack - 0x500
  let mut v30: u64; // d0 | d1 | q0 | q1 | ram 0x109766cc8 | stack - 0x150 | stack - 0x1728 | stack - 0x430 | stack - 0x520
  let mut v31: u64; // d0 | d1 | stack - 0x170 | stack - 0x410 | stack - 0x540
  let mut v32: u64; // d0 | d1 | stack - 0x190 | stack - 0x3f0 | stack - 0x560
  let mut v33: u64; // d0 | d1 | stack - 0x1b0 | stack - 0x3d0 | stack - 0x580
  let mut v34: u64; // d0 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x5a0
  let mut v35: u64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x5c0
  let mut v36: u64; // d0 | stack - 0x210 | stack - 0x370 | stack - 0x5e0
  let mut v37: u64; // d0 | stack - 0x230 | stack - 0x350 | stack - 0x600
  let mut v38: u64; // d0 | stack - 0x250 | stack - 0x330 | stack - 0x620
  let mut v39: u64; // d0 | stack - 0x270 | stack - 0x310 | stack - 0x640
  let mut v40: u64; // d0 | stack - 0x290 | stack - 0x2f0 | stack - 0x660
  let mut v41: u64; // d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x680
  let mut v42: u64; // d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x6a0
  let mut v43: u64; // d0 | stack - 0x290 | stack - 0x2f0 | stack - 0x6c0
  let mut v44: u64; // d0 | stack - 0x270 | stack - 0x310 | stack - 0x6e0
  let mut v45: u64; // d0 | stack - 0x250 | stack - 0x330 | stack - 0x700
  let mut v46: u64; // d0 | stack - 0x230 | stack - 0x350 | stack - 0x720
  let mut v47: u64; // d0 | stack - 0x210 | stack - 0x370 | stack - 0x740
  let mut v48: u64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x760
  let mut v49: u64; // d0 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x780
  let mut v50: u64; // d0 | stack - 0x1b0 | stack - 0x3d0 | stack - 0x7a0
  let mut v51: u64; // d0 | stack - 0x190 | stack - 0x3f0 | stack - 0x7c0
  let mut v52: u64; // d0 | stack - 0x170 | stack - 0x410 | stack - 0x7e0
  let mut v53: u64; // d0 | stack - 0x150 | stack - 0x430 | stack - 0x800
  let mut v54: u64; // d0 | stack - 0x130 | stack - 0x450 | stack - 0x820
  let mut v55: u64; // d0 | d2 | stack - 0x1110 | stack - 0x11d0 | stack - 0x90
  let mut v56: u64; // d0 | d1 | stack - 0x1120 | stack - 0x11e0 | stack - 0xa0
  let mut v57: u64; // d0 | stack - 0x1180 | stack - 0x1210 | stack - 0xd0
  let mut v58: u64; // d0 | d1 | stack - 0x1240 | stack - 0x870
  let mut v59: u64; // d0 | d1 | stack - 0x1260 | stack - 0x890
  let mut v60: u64; // d0 | d1 | stack - 0x1280 | stack - 0x8b0
  let mut v61: u64; // d0 | stack - 0x12b0 | stack - 0x8e0
  let mut v62: u64; // d0 | stack - 0x12d0 | stack - 0x900
  let mut v63: u64; // d0 | stack - 0x12f0 | stack - 0x920
  let mut v64: u64; // d0 | stack - 0x1110 | stack - 0x1330
  let mut v65: u64; // d0 | d2 | stack - 0x10f0 | stack - 0x1310
  let mut v66: u64; // d0 | stack - 0x1130 | stack - 0x1350
  let mut v67: u64; // d0 | stack - 0x1370 | stack - 0x940
  let mut v68: u64; // d0 | stack - 0x1390 | stack - 0x960
  let mut v69: u64; // d0 | stack - 0x13b0 | stack - 0x980
  let mut v70: u64; // d0 | stack - 0x13d0 | stack - 0x9a0
  let mut v71: u64; // d0 | stack - 0x13f0 | stack - 0x9c0
  let mut v72: u64; // d0 | stack - 0x1410 | stack - 0x9e0
  let mut v73: u64; // d0 | stack - 0x1430 | stack - 0xa00
  let mut v74: u64; // d0 | stack - 0x1450 | stack - 0xa20
  let mut v75: u64; // d0 | stack - 0x1470 | stack - 0xa40
  let mut v76: u64; // d0 | stack - 0x1490 | stack - 0xa60
  let mut v77: u64; // d0 | stack - 0x14b0 | stack - 0xa80
  let mut v78: u64; // d0 | stack - 0x14d0 | stack - 0xaa0
  let mut v79: u64; // d0 | stack - 0x14f0 | stack - 0xac0
  let mut v80: u64; // d0 | stack - 0x1510 | stack - 0xae0
  let mut v81: u64; // d0 | stack - 0x1530 | stack - 0xb00
  let mut v82: u64; // d0 | stack - 0x1550 | stack - 0xb20
  let mut v83: u64; // d0 | stack - 0x1570 | stack - 0xb40
  let mut v84: u64; // d0 | stack - 0x1590 | stack - 0xb60
  let mut v85: u64; // d0 | stack - 0x15b0 | stack - 0xb80
  let mut v86: u64; // d0 | stack - 0x15d0 | stack - 0xba0
  let mut v87: u64; // d0 | stack - 0x15f0 | stack - 0xbc0
  let mut v88: u64; // d0 | stack - 0x1610 | stack - 0xbe0
  let mut v89: u64; // d0 | stack - 0x1630 | stack - 0xc00
  let mut v90: u64; // d0 | stack - 0x1650 | stack - 0xc20
  let mut v91: u64; // d0 | stack - 0x1670 | stack - 0xc40
  let mut v92: u64; // d0 | stack - 0x1690 | stack - 0xc60
  let mut v93: u64; // d0 | stack - 0x16b0 | stack - 0xc80
  let mut v94: u64; // d0 | stack - 0x16d0 | stack - 0xca0
  let mut v95: u64; // d0 | stack - 0x16f0 | stack - 0xcc0
  let mut v96: u64; // d0 | stack - 0x1710 | stack - 0xce0
  let mut v97: [u8; 16]; // d0 | q0 | q2 | stack - 0x4a0
  let mut v98: [u8; 16]; // q0 | stack - 0x11f0 | stack - 0x860
  let mut v99: u64; // q0 | stack - 0x1158 | stack - 0x1328 | stack - 0x498
  let mut v100: u64; // q0 | q1 | stack - 0x1168 | stack - 0x1338 | stack - 0x4a8
  let mut v101: u64; // q0 | stack - 0x108 | stack - 0x468 | stack - 0x4d8
  let mut v102: u64; // q0 | stack - 0x128 | stack - 0x448 | stack - 0x4f8
  let mut v103: u64; // q0 | q1 | stack - 0x148 | stack - 0x428 | stack - 0x518
  let mut v104: u64; // q0 | q1 | stack - 0x168 | stack - 0x408 | stack - 0x538
  let mut v105: u64; // q0 | q1 | stack - 0x188 | stack - 0x3e8 | stack - 0x558
  let mut v106: u64; // q0 | q1 | stack - 0x1a8 | stack - 0x3c8 | stack - 0x578
  let mut v107: u64; // q0 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x598
  let mut v108: u64; // q0 | stack - 0x1e8 | stack - 0x388 | stack - 0x5b8
  let mut v109: u64; // q0 | stack - 0x208 | stack - 0x368 | stack - 0x5d8
  let mut v110: u64; // q0 | stack - 0x228 | stack - 0x348 | stack - 0x5f8
  let mut v111: u64; // q0 | stack - 0x248 | stack - 0x328 | stack - 0x618
  let mut v112: u64; // q0 | stack - 0x268 | stack - 0x308 | stack - 0x638
  let mut v113: u64; // q0 | stack - 0x288 | stack - 0x2e8 | stack - 0x658
  let mut v114: u64; // q0 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x678
  let mut v115: u64; // q0 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x698
  let mut v116: u64; // q0 | stack - 0x288 | stack - 0x2e8 | stack - 0x6b8
  let mut v117: u64; // q0 | stack - 0x268 | stack - 0x308 | stack - 0x6d8
  let mut v118: u64; // q0 | stack - 0x248 | stack - 0x328 | stack - 0x6f8
  let mut v119: u64; // q0 | stack - 0x228 | stack - 0x348 | stack - 0x718
  let mut v120: u64; // q0 | stack - 0x208 | stack - 0x368 | stack - 0x738
  let mut v121: u64; // q0 | stack - 0x1e8 | stack - 0x388 | stack - 0x758
  let mut v122: u64; // q0 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x778
  let mut v123: u64; // q0 | stack - 0x1a8 | stack - 0x3c8 | stack - 0x798
  let mut v124: u64; // q0 | stack - 0x188 | stack - 0x3e8 | stack - 0x7b8
  let mut v125: u64; // q0 | stack - 0x168 | stack - 0x408 | stack - 0x7d8
  let mut v126: u64; // q0 | stack - 0x148 | stack - 0x428 | stack - 0x7f8
  let mut v127: u64; // q0 | stack - 0x128 | stack - 0x448 | stack - 0x818
  let mut v128: u64; // q0 | stack - 0x108 | stack - 0x468 | stack - 0x838
  let mut v129: u64; // q0 | q2 | stack - 0x1108 | stack - 0x11c8 | stack - 0x88
  let mut v130: u64; // q0 | q1 | stack - 0x1118 | stack - 0x11d8 | stack - 0x98
  let mut v131: u64; // q0 | stack - 0x1178 | stack - 0x1208 | stack - 0xc8
  let mut v132: u64; // q0 | q1 | stack - 0x1238 | stack - 0x868
  let mut v133: u64; // q0 | q1 | stack - 0x1258 | stack - 0x888
  let mut v134: u64; // q0 | q1 | stack - 0x1278 | stack - 0x8a8
  let mut v135: u64; // q0 | stack - 0x12a8 | stack - 0x8d8
  let mut v136: u64; // q0 | stack - 0x12c8 | stack - 0x8f8
  let mut v137: u64; // q0 | stack - 0x12e8 | stack - 0x918
  let mut v138: u64; // q0 | stack - 0x1108 | stack - 0x1328
  let mut v139: u64; // q0 | q2 | stack - 0x10e8 | stack - 0x1308
  let mut v140: u64; // q0 | stack - 0x1128 | stack - 0x1348
  let mut v141: u64; // q0 | stack - 0x1368 | stack - 0x938
  let mut v142: u64; // q0 | stack - 0x1388 | stack - 0x958
  let mut v143: u64; // q0 | stack - 0x13a8 | stack - 0x978
  let mut v144: u64; // q0 | stack - 0x13c8 | stack - 0x998
  let mut v145: u64; // q0 | stack - 0x13e8 | stack - 0x9b8
  let mut v146: u64; // q0 | stack - 0x1408 | stack - 0x9d8
  let mut v147: u64; // q0 | stack - 0x1428 | stack - 0x9f8
  let mut v148: u64; // q0 | stack - 0x1448 | stack - 0xa18
  let mut v149: u64; // q0 | stack - 0x1468 | stack - 0xa38
  let mut v150: u64; // q0 | stack - 0x1488 | stack - 0xa58
  let mut v151: u64; // q0 | stack - 0x14a8 | stack - 0xa78
  let mut v152: u64; // q0 | stack - 0x14c8 | stack - 0xa98
  let mut v153: u64; // q0 | stack - 0x14e8 | stack - 0xab8
  let mut v154: u64; // q0 | stack - 0x1508 | stack - 0xad8
  let mut v155: u64; // q0 | stack - 0x1528 | stack - 0xaf8
  let mut v156: u64; // q0 | stack - 0x1548 | stack - 0xb18
  let mut v157: u64; // q0 | stack - 0x1568 | stack - 0xb38
  let mut v158: u64; // q0 | stack - 0x1588 | stack - 0xb58
  let mut v159: u64; // q0 | stack - 0x15a8 | stack - 0xb78
  let mut v160: u64; // q0 | stack - 0x15c8 | stack - 0xb98
  let mut v161: u64; // q0 | stack - 0x15e8 | stack - 0xbb8
  let mut v162: u64; // q0 | stack - 0x1608 | stack - 0xbd8
  let mut v163: u64; // q0 | stack - 0x1628 | stack - 0xbf8
  let mut v164: u64; // q0 | stack - 0x1648 | stack - 0xc18
  let mut v165: u64; // q0 | stack - 0x1668 | stack - 0xc38
  let mut v166: u64; // q0 | stack - 0x1688 | stack - 0xc58
  let mut v167: u64; // q0 | stack - 0x16a8 | stack - 0xc78
  let mut v168: u64; // q0 | stack - 0x16c8 | stack - 0xc98
  let mut v169: u64; // q0 | stack - 0x16e8 | stack - 0xcb8
  let mut v170: u64; // q0 | stack - 0x1708 | stack - 0xcd8
  let mut v171: u64; // d1 | stack - 0x1150 | stack - 0x1320 | stack - 0x490
  let mut v172: u64; // d0 | d1 | stack - 0x1180 | stack - 0x1350 | stack - 0x4c0
  let mut v173: u64; // d1 | stack - 0x100 | stack - 0x460 | stack - 0x4d0
  let mut v174: u64; // d1 | stack - 0x120 | stack - 0x440 | stack - 0x4f0
  let mut v175: u64; // d0 | d1 | stack - 0x140 | stack - 0x420 | stack - 0x510
  let mut v176: u64; // d0 | d1 | stack - 0x160 | stack - 0x400 | stack - 0x530
  let mut v177: u64; // d0 | d1 | stack - 0x180 | stack - 0x3e0 | stack - 0x550
  let mut v178: u64; // d0 | d1 | stack - 0x1a0 | stack - 0x3c0 | stack - 0x570
  let mut v179: u64; // d1 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x590
  let mut v180: u64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0x5b0
  let mut v181: u64; // d1 | stack - 0x200 | stack - 0x360 | stack - 0x5d0
  let mut v182: u64; // d1 | stack - 0x220 | stack - 0x340 | stack - 0x5f0
  let mut v183: u64; // d1 | stack - 0x240 | stack - 0x320 | stack - 0x610
  let mut v184: u64; // d1 | stack - 0x260 | stack - 0x300 | stack - 0x630
  let mut v185: u64; // d1 | stack - 0x280 | stack - 0x2e0 | stack - 0x650
  let mut v186: u64; // d1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x670
  let mut v187: u64; // d1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x690
  let mut v188: u64; // d1 | stack - 0x280 | stack - 0x2e0 | stack - 0x6b0
  let mut v189: u64; // d1 | stack - 0x260 | stack - 0x300 | stack - 0x6d0
  let mut v190: u64; // d1 | stack - 0x240 | stack - 0x320 | stack - 0x6f0
  let mut v191: u64; // d1 | stack - 0x220 | stack - 0x340 | stack - 0x710
  let mut v192: u64; // d1 | stack - 0x200 | stack - 0x360 | stack - 0x730
  let mut v193: u64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0x750
  let mut v194: u64; // d1 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x770
  let mut v195: u64; // d1 | stack - 0x1a0 | stack - 0x3c0 | stack - 0x790
  let mut v196: u64; // d1 | stack - 0x180 | stack - 0x3e0 | stack - 0x7b0
  let mut v197: u64; // d1 | stack - 0x160 | stack - 0x400 | stack - 0x7d0
  let mut v198: u64; // d1 | stack - 0x140 | stack - 0x420 | stack - 0x7f0
  let mut v199: u64; // d1 | stack - 0x120 | stack - 0x440 | stack - 0x810
  let mut v200: u64; // d1 | stack - 0x100 | stack - 0x460 | stack - 0x830
  let mut v201: u64; // d1 | d3 | stack - 0x1100 | stack - 0x11c0 | stack - 0x80
  let mut v202: u64; // d0 | d1 | stack - 0x1130 | stack - 0x11f0 | stack - 0xb0
  let mut v203: u64; // d1 | stack - 0x1170 | stack - 0x1200 | stack - 0xc0
  let mut v204: u64; // d0 | d1 | stack - 0x1250 | stack - 0x880
  let mut v205: u64; // d0 | d1 | stack - 0x1270 | stack - 0x8a0
  let mut v206: u64; // d0 | d1 | stack - 0x1290 | stack - 0x8c0
  let mut v207: u64; // d1 | stack - 0x12a0 | stack - 0x8d0
  let mut v208: u64; // d1 | stack - 0x12c0 | stack - 0x8f0
  let mut v209: u64; // d1 | stack - 0x12e0 | stack - 0x910
  let mut v210: u64; // d1 | stack - 0x1100 | stack - 0x1320
  let mut v211: u64; // d1 | d3 | stack - 0x10e0 | stack - 0x1300
  let mut v212: u64; // d1 | stack - 0x1120 | stack - 0x1340
  let mut v213: u64; // d1 | stack - 0x1360 | stack - 0x930
  let mut v214: u64; // d1 | stack - 0x1380 | stack - 0x950
  let mut v215: u64; // d1 | stack - 0x13a0 | stack - 0x970
  let mut v216: u64; // d1 | stack - 0x13c0 | stack - 0x990
  let mut v217: u64; // d1 | stack - 0x13e0 | stack - 0x9b0
  let mut v218: u64; // d1 | stack - 0x1400 | stack - 0x9d0
  let mut v219: u64; // d1 | stack - 0x1420 | stack - 0x9f0
  let mut v220: u64; // d1 | stack - 0x1440 | stack - 0xa10
  let mut v221: u64; // d1 | stack - 0x1460 | stack - 0xa30
  let mut v222: u64; // d1 | stack - 0x1480 | stack - 0xa50
  let mut v223: u64; // d1 | stack - 0x14a0 | stack - 0xa70
  let mut v224: u64; // d1 | stack - 0x14c0 | stack - 0xa90
  let mut v225: u64; // d1 | stack - 0x14e0 | stack - 0xab0
  let mut v226: u64; // d1 | stack - 0x1500 | stack - 0xad0
  let mut v227: u64; // d1 | stack - 0x1520 | stack - 0xaf0
  let mut v228: u64; // d1 | stack - 0x1540 | stack - 0xb10
  let mut v229: u64; // d1 | stack - 0x1560 | stack - 0xb30
  let mut v230: u64; // d1 | stack - 0x1580 | stack - 0xb50
  let mut v231: u64; // d1 | stack - 0x15a0 | stack - 0xb70
  let mut v232: u64; // d1 | stack - 0x15c0 | stack - 0xb90
  let mut v233: u64; // d1 | stack - 0x15e0 | stack - 0xbb0
  let mut v234: u64; // d1 | stack - 0x1600 | stack - 0xbd0
  let mut v235: u64; // d1 | stack - 0x1620 | stack - 0xbf0
  let mut v236: u64; // d1 | stack - 0x1640 | stack - 0xc10
  let mut v237: u64; // d1 | stack - 0x1660 | stack - 0xc30
  let mut v238: u64; // d1 | stack - 0x1680 | stack - 0xc50
  let mut v239: u64; // d1 | stack - 0x16a0 | stack - 0xc70
  let mut v240: u64; // d1 | stack - 0x16c0 | stack - 0xc90
  let mut v241: u64; // d1 | stack - 0x16e0 | stack - 0xcb0
  let mut v242: u64; // d1 | stack - 0x1700 | stack - 0xcd0
  let mut v243: [u8; 16]; // q1 | stack - 0x11e0 | stack - 0x850
  let mut v244: u64; // q1 | stack - 0x1148 | stack - 0x1318 | stack - 0x488
  let mut v245: u64; // q0 | q1 | stack - 0x1178 | stack - 0x1348 | stack - 0x4b8
  let mut v246: u64; // q1 | stack - 0x458 | stack - 0x4c8 | stack - 0xf8
  let mut v247: u64; // q1 | stack - 0x118 | stack - 0x438 | stack - 0x4e8
  let mut v248: u64; // q0 | q1 | stack - 0x138 | stack - 0x418 | stack - 0x508
  let mut v249: u64; // q0 | q1 | stack - 0x158 | stack - 0x3f8 | stack - 0x528
  let mut v250: u64; // q0 | q1 | stack - 0x178 | stack - 0x3d8 | stack - 0x548
  let mut v251: u64; // q0 | q1 | stack - 0x198 | stack - 0x3b8 | stack - 0x568
  let mut v252: u64; // q1 | stack - 0x1b8 | stack - 0x398 | stack - 0x588
  let mut v253: u64; // q1 | stack - 0x1d8 | stack - 0x378 | stack - 0x5a8
  let mut v254: u64; // q1 | stack - 0x1f8 | stack - 0x358 | stack - 0x5c8
  let mut v255: u64; // q1 | stack - 0x218 | stack - 0x338 | stack - 0x5e8
  let mut v256: u64; // q1 | stack - 0x238 | stack - 0x318 | stack - 0x608
  let mut v257: u64; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0x628
  let mut v258: u64; // q1 | stack - 0x278 | stack - 0x2d8 | stack - 0x648
  let mut v259: u64; // q1 | stack - 0x298 | stack - 0x2b8 | stack - 0x668
  let mut v260: u64; // q1 | stack - 0x298 | stack - 0x2b8 | stack - 0x688
  let mut v261: u64; // q1 | stack - 0x278 | stack - 0x2d8 | stack - 0x6a8
  let mut v262: u64; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0x6c8
  let mut v263: u64; // q1 | stack - 0x238 | stack - 0x318 | stack - 0x6e8
  let mut v264: u64; // q1 | stack - 0x218 | stack - 0x338 | stack - 0x708
  let mut v265: u64; // q1 | stack - 0x1f8 | stack - 0x358 | stack - 0x728
  let mut v266: u64; // q1 | stack - 0x1d8 | stack - 0x378 | stack - 0x748
  let mut v267: u64; // q1 | stack - 0x1b8 | stack - 0x398 | stack - 0x768
  let mut v268: u64; // q1 | stack - 0x198 | stack - 0x3b8 | stack - 0x788
  let mut v269: u64; // q1 | stack - 0x178 | stack - 0x3d8 | stack - 0x7a8
  let mut v270: u64; // q1 | stack - 0x158 | stack - 0x3f8 | stack - 0x7c8
  let mut v271: u64; // q1 | stack - 0x138 | stack - 0x418 | stack - 0x7e8
  let mut v272: u64; // q1 | stack - 0x118 | stack - 0x438 | stack - 0x808
  let mut v273: u64; // q1 | stack - 0x458 | stack - 0x828 | stack - 0xf8
  let mut v274: u64; // q1 | q3 | stack - 0x10f8 | stack - 0x11b8 | stack - 0x78
  let mut v275: u64; // q0 | q1 | stack - 0x1128 | stack - 0x11e8 | stack - 0xa8
  let mut v276: u64; // q1 | stack - 0x1168 | stack - 0x11f8 | stack - 0xb8
  let mut v277: u64; // q0 | q1 | stack - 0x1248 | stack - 0x878
  let mut v278: u64; // q0 | q1 | stack - 0x1268 | stack - 0x898
  let mut v279: u64; // q0 | q1 | stack - 0x1288 | stack - 0x8b8
  let mut v280: u64; // q1 | stack - 0x1298 | stack - 0x8c8
  let mut v281: u64; // q1 | stack - 0x12b8 | stack - 0x8e8
  let mut v282: u64; // q1 | stack - 0x12d8 | stack - 0x908
  let mut v283: u64; // q1 | stack - 0x10f8 | stack - 0x1318
  let mut v284: u64; // q1 | q3 | stack - 0x10d8 | stack - 0x12f8
  let mut v285: u64; // q1 | stack - 0x1118 | stack - 0x1338
  let mut v286: u64; // q1 | stack - 0x1358 | stack - 0x928
  let mut v287: u64; // q1 | stack - 0x1378 | stack - 0x948
  let mut v288: u64; // q1 | stack - 0x1398 | stack - 0x968
  let mut v289: u64; // q1 | stack - 0x13b8 | stack - 0x988
  let mut v290: u64; // q1 | stack - 0x13d8 | stack - 0x9a8
  let mut v291: u64; // q1 | stack - 0x13f8 | stack - 0x9c8
  let mut v292: u64; // q1 | stack - 0x1418 | stack - 0x9e8
  let mut v293: u64; // q1 | stack - 0x1438 | stack - 0xa08
  let mut v294: u64; // q1 | stack - 0x1458 | stack - 0xa28
  let mut v295: u64; // q1 | stack - 0x1478 | stack - 0xa48
  let mut v296: u64; // q1 | stack - 0x1498 | stack - 0xa68
  let mut v297: u64; // q1 | stack - 0x14b8 | stack - 0xa88
  let mut v298: u64; // q1 | stack - 0x14d8 | stack - 0xaa8
  let mut v299: u64; // q1 | stack - 0x14f8 | stack - 0xac8
  let mut v300: u64; // q1 | stack - 0x1518 | stack - 0xae8
  let mut v301: u64; // q1 | stack - 0x1538 | stack - 0xb08
  let mut v302: u64; // q1 | stack - 0x1558 | stack - 0xb28
  let mut v303: u64; // q1 | stack - 0x1578 | stack - 0xb48
  let mut v304: u64; // q1 | stack - 0x1598 | stack - 0xb68
  let mut v305: u64; // q1 | stack - 0x15b8 | stack - 0xb88
  let mut v306: u64; // q1 | stack - 0x15d8 | stack - 0xba8
  let mut v307: u64; // q1 | stack - 0x15f8 | stack - 0xbc8
  let mut v308: u64; // q1 | stack - 0x1618 | stack - 0xbe8
  let mut v309: u64; // q1 | stack - 0x1638 | stack - 0xc08
  let mut v310: u64; // q1 | stack - 0x1658 | stack - 0xc28
  let mut v311: u64; // q1 | stack - 0x1678 | stack - 0xc48
  let mut v312: u64; // q1 | stack - 0x1698 | stack - 0xc68
  let mut v313: u64; // q1 | stack - 0x16b8 | stack - 0xc88
  let mut v314: u64; // q1 | stack - 0x16d8 | stack - 0xca8
  let mut v315: u64; // q1 | stack - 0x16f8 | stack - 0xcc8
  let mut v316: u64; // q0 | q1 | stack - 0x1128 | stack - 0x11e8 | stack - 0x1348 | stack - 0xa8
  let mut v317: u64; // d0 | d1 | stack - 0x1120 | stack - 0x11e0 | stack - 0x1340 | stack - 0xa0
  let mut v318: u64; // q0 | q1 | stack - 0x1118 | stack - 0x11d8 | stack - 0x1338 | stack - 0x98
  let mut v319: u64; // d0 | d2 | stack - 0x1110 | stack - 0x11d0 | stack - 0x1330 | stack - 0x90
  let mut v320: u64; // q0 | q2 | stack - 0x1108 | stack - 0x11c8 | stack - 0x1328 | stack - 0x88
  let mut v321: u64; // d1 | d3 | stack - 0x1100 | stack - 0x11c0 | stack - 0x1320 | stack - 0x80
  let mut v322: u64; // q1 | q3 | stack - 0x10f8 | stack - 0x11b8 | stack - 0x1318 | stack - 0x78
  let mut v323: u64; // d0 | d2 | stack - 0x10f0 | stack - 0x11b0 | stack - 0x1310 | stack - 0x70 | x8 | x9
  let mut v324: u64; // q0 | q2 | stack - 0x10e8 | stack - 0x1308
  let mut v325: u64; // d1 | d3 | stack - 0x10e0 | stack - 0x1300
  let mut v326: u64; // q1 | q3 | stack - 0x10d8 | stack - 0x12f8
  let mut v327: u64; // stack - 0x1060
  let mut v328: u64; // d0 | stack - 0x1710 | stack - 0xce0
  let mut v329: u64; // q0 | stack - 0x1708 | stack - 0xcd8
  let mut v330: u64; // d1 | stack - 0x1700 | stack - 0xcd0
  let mut v331: u64; // q1 | stack - 0x16f8 | stack - 0xcc8
  let mut v332: u64; // d0 | stack - 0x16f0 | stack - 0xcc0
  let mut v333: u64; // q0 | stack - 0x16e8 | stack - 0xcb8
  let mut v334: u64; // d1 | stack - 0x16e0 | stack - 0xcb0
  let mut v335: u64; // q1 | stack - 0x16d8 | stack - 0xca8
  let mut v336: u64; // d0 | stack - 0x16d0 | stack - 0xca0
  let mut v337: u64; // q0 | stack - 0x16c8 | stack - 0xc98
  let mut v338: u64; // d1 | stack - 0x16c0 | stack - 0xc90
  let mut v339: u64; // q1 | stack - 0x16b8 | stack - 0xc88
  let mut v340: u64; // d0 | stack - 0x16b0 | stack - 0xc80
  let mut v341: u64; // q0 | stack - 0x16a8 | stack - 0xc78
  let mut v342: u64; // d1 | stack - 0x16a0 | stack - 0xc70
  let mut v343: u64; // q1 | stack - 0x1698 | stack - 0xc68
  let mut v344: u64; // d0 | stack - 0x1690 | stack - 0xc60
  let mut v345: u64; // q0 | stack - 0x1688 | stack - 0xc58
  let mut v346: u64; // d1 | stack - 0x1680 | stack - 0xc50
  let mut v347: u64; // q1 | stack - 0x1678 | stack - 0xc48
  let mut v348: u64; // d0 | stack - 0x1670 | stack - 0xc40
  let mut v349: u64; // q0 | stack - 0x1668 | stack - 0xc38
  let mut v350: u64; // d1 | stack - 0x1660 | stack - 0xc30
  let mut v351: u64; // q1 | stack - 0x1658 | stack - 0xc28
  let mut v352: u64; // d0 | stack - 0x1650 | stack - 0xc20
  let mut v353: u64; // q0 | stack - 0x1648 | stack - 0xc18
  let mut v354: u64; // d1 | stack - 0x1640 | stack - 0xc10
  let mut v355: u64; // q1 | stack - 0x1638 | stack - 0xc08
  let mut v356: u64; // d0 | stack - 0x1630 | stack - 0xc00
  let mut v357: u64; // q0 | stack - 0x1628 | stack - 0xbf8
  let mut v358: u64; // d1 | stack - 0x1620 | stack - 0xbf0
  let mut v359: u64; // q1 | stack - 0x1618 | stack - 0xbe8
  let mut v360: u64; // d0 | stack - 0x1610 | stack - 0xbe0
  let mut v361: u64; // q0 | stack - 0x1608 | stack - 0xbd8
  let mut v362: u64; // d1 | stack - 0x1600 | stack - 0xbd0
  let mut v363: u64; // q1 | stack - 0x15f8 | stack - 0xbc8
  let mut v364: u64; // d0 | stack - 0x15f0 | stack - 0xbc0
  let mut v365: u64; // q0 | stack - 0x15e8 | stack - 0xbb8
  let mut v366: u64; // d1 | stack - 0x15e0 | stack - 0xbb0
  let mut v367: u64; // q1 | stack - 0x15d8 | stack - 0xba8
  let mut v368: u64; // d0 | stack - 0x15d0 | stack - 0xba0
  let mut v369: u64; // q0 | stack - 0x15c8 | stack - 0xb98
  let mut v370: u64; // d1 | stack - 0x15c0 | stack - 0xb90
  let mut v371: u64; // q1 | stack - 0x15b8 | stack - 0xb88
  let mut v372: u64; // d0 | stack - 0x15b0 | stack - 0xb80
  let mut v373: u64; // q0 | stack - 0x15a8 | stack - 0xb78
  let mut v374: u64; // d1 | stack - 0x15a0 | stack - 0xb70
  let mut v375: u64; // q1 | stack - 0x1598 | stack - 0xb68
  let mut v376: u64; // d0 | stack - 0x1590 | stack - 0xb60
  let mut v377: u64; // q0 | stack - 0x1588 | stack - 0xb58
  let mut v378: u64; // d1 | stack - 0x1580 | stack - 0xb50
  let mut v379: u64; // q1 | stack - 0x1578 | stack - 0xb48
  let mut v380: u64; // d0 | stack - 0x1570 | stack - 0xb40
  let mut v381: u64; // q0 | stack - 0x1568 | stack - 0xb38
  let mut v382: u64; // d1 | stack - 0x1560 | stack - 0xb30
  let mut v383: u64; // q1 | stack - 0x1558 | stack - 0xb28
  let mut v384: u64; // d0 | stack - 0x1550 | stack - 0xb20
  let mut v385: u64; // q0 | stack - 0x1548 | stack - 0xb18
  let mut v386: u64; // d1 | stack - 0x1540 | stack - 0xb10
  let mut v387: u64; // q1 | stack - 0x1538 | stack - 0xb08
  let mut v388: u64; // d0 | stack - 0x1530 | stack - 0xb00
  let mut v389: u64; // q0 | stack - 0x1528 | stack - 0xaf8
  let mut v390: u64; // d1 | stack - 0x1520 | stack - 0xaf0
  let mut v391: u64; // q1 | stack - 0x1518 | stack - 0xae8
  let mut v392: u64; // d0 | stack - 0x1510 | stack - 0xae0
  let mut v393: u64; // q0 | stack - 0x1508 | stack - 0xad8
  let mut v394: u64; // d1 | stack - 0x1500 | stack - 0xad0
  let mut v395: u64; // q1 | stack - 0x14f8 | stack - 0xac8
  let mut v396: u64; // d0 | stack - 0x14f0 | stack - 0xac0
  let mut v397: u64; // q0 | stack - 0x14e8 | stack - 0xab8
  let mut v398: u64; // d1 | stack - 0x14e0 | stack - 0xab0
  let mut v399: u64; // q1 | stack - 0x14d8 | stack - 0xaa8
  let mut v400: u64; // d0 | stack - 0x14d0 | stack - 0xaa0
  let mut v401: u64; // q0 | stack - 0x14c8 | stack - 0xa98
  let mut v402: u64; // d1 | stack - 0x14c0 | stack - 0xa90
  let mut v403: u64; // q1 | stack - 0x14b8 | stack - 0xa88
  let mut v404: u64; // d0 | stack - 0x14b0 | stack - 0xa80
  let mut v405: u64; // q0 | stack - 0x14a8 | stack - 0xa78
  let mut v406: u64; // d1 | stack - 0x14a0 | stack - 0xa70
  let mut v407: u64; // q1 | stack - 0x1498 | stack - 0xa68
  let mut v408: u64; // d0 | stack - 0x1490 | stack - 0xa60
  let mut v409: u64; // q0 | stack - 0x1488 | stack - 0xa58
  let mut v410: u64; // d1 | stack - 0x1480 | stack - 0xa50
  let mut v411: u64; // q1 | stack - 0x1478 | stack - 0xa48
  let mut v412: u64; // d0 | stack - 0x1470 | stack - 0xa40
  let mut v413: u64; // q0 | stack - 0x1468 | stack - 0xa38
  let mut v414: u64; // d1 | stack - 0x1460 | stack - 0xa30
  let mut v415: u64; // q1 | stack - 0x1458 | stack - 0xa28
  let mut v416: u64; // d0 | stack - 0x1450 | stack - 0xa20
  let mut v417: u64; // q0 | stack - 0x1448 | stack - 0xa18
  let mut v418: u64; // d1 | stack - 0x1440 | stack - 0xa10
  let mut v419: u64; // q1 | stack - 0x1438 | stack - 0xa08
  let mut v420: u64; // d0 | stack - 0x1430 | stack - 0xa00
  let mut v421: u64; // q0 | stack - 0x1428 | stack - 0x9f8
  let mut v422: u64; // d1 | stack - 0x1420 | stack - 0x9f0
  let mut v423: u64; // q1 | stack - 0x1418 | stack - 0x9e8
  let mut v424: u64; // d0 | stack - 0x1410 | stack - 0x9e0
  let mut v425: u64; // q0 | stack - 0x1408 | stack - 0x9d8
  let mut v426: u64; // d1 | stack - 0x1400 | stack - 0x9d0
  let mut v427: u64; // q1 | stack - 0x13f8 | stack - 0x9c8
  let mut v428: u64; // d0 | stack - 0x13f0 | stack - 0x9c0
  let mut v429: u64; // q0 | stack - 0x13e8 | stack - 0x9b8
  let mut v430: u64; // d1 | stack - 0x13e0 | stack - 0x9b0
  let mut v431: u64; // q1 | stack - 0x13d8 | stack - 0x9a8
  let mut v432: u64; // d0 | stack - 0x13d0 | stack - 0x9a0
  let mut v433: u64; // q0 | stack - 0x13c8 | stack - 0x998
  let mut v434: u64; // d1 | stack - 0x13c0 | stack - 0x990
  let mut v435: u64; // q1 | stack - 0x13b8 | stack - 0x988
  let mut v436: u64; // d0 | stack - 0x13b0 | stack - 0x980
  let mut v437: u64; // q0 | stack - 0x13a8 | stack - 0x978
  let mut v438: u64; // d1 | stack - 0x13a0 | stack - 0x970
  let mut v439: u64; // q1 | stack - 0x1398 | stack - 0x968
  let mut v440: u64; // d0 | stack - 0x1390 | stack - 0x960
  let mut v441: u64; // q0 | stack - 0x1388 | stack - 0x958
  let mut v442: u64; // d1 | stack - 0x1380 | stack - 0x950
  let mut v443: u64; // q1 | stack - 0x1378 | stack - 0x948
  let mut v444: u64; // d0 | stack - 0x1370 | stack - 0x940
  let mut v445: u64; // q0 | stack - 0x1368 | stack - 0x938
  let mut v446: u64; // d1 | stack - 0x1360 | stack - 0x930
  let mut v447: u64; // q1 | stack - 0x1358 | stack - 0x928
  let mut v448: u64; // d0 | stack - 0x12f0 | stack - 0x920
  let mut v449: u64; // q0 | stack - 0x12e8 | stack - 0x918
  let mut v450: u64; // d1 | stack - 0x12e0 | stack - 0x910
  let mut v451: u64; // q1 | stack - 0x12d8 | stack - 0x908
  let mut v452: u64; // d0 | stack - 0x12d0 | stack - 0x900
  let mut v453: u64; // q0 | stack - 0x12c8 | stack - 0x8f8
  let mut v454: u64; // d1 | stack - 0x12c0 | stack - 0x8f0
  let mut v455: u64; // q1 | stack - 0x12b8 | stack - 0x8e8
  let mut v456: u64; // d0 | stack - 0x12b0 | stack - 0x8e0
  let mut v457: u64; // q0 | stack - 0x12a8 | stack - 0x8d8
  let mut v458: u64; // d1 | stack - 0x12a0 | stack - 0x8d0
  let mut v459: u64; // q1 | stack - 0x1298 | stack - 0x8c8
  let mut v460: u64; // d0 | d1 | stack - 0x1290 | stack - 0x8c0
  let mut v461: u64; // q0 | q1 | stack - 0x1288 | stack - 0x8b8
  let mut v462: u64; // d0 | d1 | stack - 0x1280 | stack - 0x8b0
  let mut v463: u64; // q0 | q1 | stack - 0x1278 | stack - 0x8a8
  let mut v464: u64; // d0 | d1 | stack - 0x1270 | stack - 0x8a0
  let mut v465: u64; // q0 | q1 | stack - 0x1268 | stack - 0x898
  let mut v466: u64; // d0 | d1 | stack - 0x1260 | stack - 0x890
  let mut v467: u64; // q0 | q1 | stack - 0x1258 | stack - 0x888
  let mut v468: u64; // d0 | d1 | stack - 0x1250 | stack - 0x880
  let mut v469: u64; // q0 | q1 | stack - 0x1248 | stack - 0x878
  let mut v470: u64; // d0 | d1 | stack - 0x1240 | stack - 0x870
  let mut v471: u64; // q0 | q1 | stack - 0x1238 | stack - 0x868
  let mut v472: [u8; 16]; // d0 | q0 | stack - 0x1198 | stack - 0x11a0 | stack - 0x11e8 | stack - 0x11f0 | stack - 0x860
  let mut v473: [u8; 16]; // d1 | q1 | stack - 0x1188 | stack - 0x1190 | stack - 0x11d8 | stack - 0x11e0 | stack - 0x850
  let mut v474: u64; // d0 | stack - 0x110 | stack - 0x470 | stack - 0x840
  let mut v475: u64; // q0 | stack - 0x108 | stack - 0x468 | stack - 0x838
  let mut v476: u64; // d1 | stack - 0x100 | stack - 0x460 | stack - 0x830
  let mut v477: u64; // q1 | stack - 0x458 | stack - 0x828 | stack - 0xf8
  let mut v478: u64; // d0 | stack - 0x130 | stack - 0x450 | stack - 0x820
  let mut v479: u64; // q0 | stack - 0x128 | stack - 0x448 | stack - 0x818
  let mut v480: u64; // d1 | stack - 0x120 | stack - 0x440 | stack - 0x810
  let mut v481: u64; // q1 | stack - 0x118 | stack - 0x438 | stack - 0x808
  let mut v482: u64; // d0 | stack - 0x150 | stack - 0x430 | stack - 0x800
  let mut v483: u64; // q0 | stack - 0x148 | stack - 0x428 | stack - 0x7f8
  let mut v484: u64; // d1 | stack - 0x140 | stack - 0x420 | stack - 0x7f0
  let mut v485: u64; // q1 | stack - 0x138 | stack - 0x418 | stack - 0x7e8
  let mut v486: u64; // d0 | stack - 0x170 | stack - 0x410 | stack - 0x7e0
  let mut v487: u64; // q0 | stack - 0x168 | stack - 0x408 | stack - 0x7d8
  let mut v488: u64; // d1 | stack - 0x160 | stack - 0x400 | stack - 0x7d0
  let mut v489: u64; // q1 | stack - 0x158 | stack - 0x3f8 | stack - 0x7c8
  let mut v490: u64; // d0 | stack - 0x190 | stack - 0x3f0 | stack - 0x7c0
  let mut v491: u64; // q0 | stack - 0x188 | stack - 0x3e8 | stack - 0x7b8
  let mut v492: u64; // d1 | stack - 0x180 | stack - 0x3e0 | stack - 0x7b0
  let mut v493: u64; // q1 | stack - 0x178 | stack - 0x3d8 | stack - 0x7a8
  let mut v494: u64; // d0 | stack - 0x1b0 | stack - 0x3d0 | stack - 0x7a0
  let mut v495: u64; // q0 | stack - 0x1a8 | stack - 0x3c8 | stack - 0x798
  let mut v496: u64; // d1 | stack - 0x1a0 | stack - 0x3c0 | stack - 0x790
  let mut v497: u64; // q1 | stack - 0x198 | stack - 0x3b8 | stack - 0x788
  let mut v498: u64; // d0 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x780
  let mut v499: u64; // q0 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x778
  let mut v500: u64; // d1 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x770
  let mut v501: u64; // q1 | stack - 0x1b8 | stack - 0x398 | stack - 0x768
  let mut v502: u64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x760
  let mut v503: u64; // q0 | stack - 0x1e8 | stack - 0x388 | stack - 0x758
  let mut v504: u64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0x750
  let mut v505: u64; // q1 | stack - 0x1d8 | stack - 0x378 | stack - 0x748
  let mut v506: u64; // d0 | stack - 0x210 | stack - 0x370 | stack - 0x740
  let mut v507: u64; // q0 | stack - 0x208 | stack - 0x368 | stack - 0x738
  let mut v508: u64; // d1 | stack - 0x200 | stack - 0x360 | stack - 0x730
  let mut v509: u64; // q1 | stack - 0x1f8 | stack - 0x358 | stack - 0x728
  let mut v510: u64; // d0 | stack - 0x230 | stack - 0x350 | stack - 0x720
  let mut v511: u64; // q0 | stack - 0x228 | stack - 0x348 | stack - 0x718
  let mut v512: u64; // d1 | stack - 0x220 | stack - 0x340 | stack - 0x710
  let mut v513: u64; // q1 | stack - 0x218 | stack - 0x338 | stack - 0x708
  let mut v514: u64; // d0 | stack - 0x250 | stack - 0x330 | stack - 0x700
  let mut v515: u64; // q0 | stack - 0x248 | stack - 0x328 | stack - 0x6f8
  let mut v516: u64; // d1 | stack - 0x240 | stack - 0x320 | stack - 0x6f0
  let mut v517: u64; // q1 | stack - 0x238 | stack - 0x318 | stack - 0x6e8
  let mut v518: u64; // d0 | stack - 0x270 | stack - 0x310 | stack - 0x6e0
  let mut v519: u64; // q0 | stack - 0x268 | stack - 0x308 | stack - 0x6d8
  let mut v520: u64; // d1 | stack - 0x260 | stack - 0x300 | stack - 0x6d0
  let mut v521: u64; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0x6c8
  let mut v522: u64; // d0 | stack - 0x290 | stack - 0x2f0 | stack - 0x6c0
  let mut v523: u64; // q0 | stack - 0x288 | stack - 0x2e8 | stack - 0x6b8
  let mut v524: u64; // d1 | stack - 0x280 | stack - 0x2e0 | stack - 0x6b0
  let mut v525: u64; // q1 | stack - 0x278 | stack - 0x2d8 | stack - 0x6a8
  let mut v526: u64; // d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x6a0
  let mut v527: u64; // q0 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x698
  let mut v528: u64; // d1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x690
  let mut v529: u64; // q1 | stack - 0x298 | stack - 0x2b8 | stack - 0x688
  let mut v530: u64; // d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x680
  let mut v531: u64; // q0 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x678
  let mut v532: u64; // d1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x670
  let mut v533: u64; // q1 | stack - 0x298 | stack - 0x2b8 | stack - 0x668
  let mut v534: u64; // d0 | stack - 0x290 | stack - 0x2f0 | stack - 0x660
  let mut v535: u64; // q0 | stack - 0x288 | stack - 0x2e8 | stack - 0x658
  let mut v536: u64; // d1 | stack - 0x280 | stack - 0x2e0 | stack - 0x650
  let mut v537: u64; // q1 | stack - 0x278 | stack - 0x2d8 | stack - 0x648
  let mut v538: u64; // d0 | stack - 0x270 | stack - 0x310 | stack - 0x640
  let mut v539: u64; // q0 | stack - 0x268 | stack - 0x308 | stack - 0x638
  let mut v540: u64; // d1 | stack - 0x260 | stack - 0x300 | stack - 0x630
  let mut v541: u64; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0x628
  let mut v542: u64; // d0 | stack - 0x250 | stack - 0x330 | stack - 0x620
  let mut v543: u64; // q0 | stack - 0x248 | stack - 0x328 | stack - 0x618
  let mut v544: u64; // d1 | stack - 0x240 | stack - 0x320 | stack - 0x610
  let mut v545: u64; // q1 | stack - 0x238 | stack - 0x318 | stack - 0x608
  let mut v546: u64; // d0 | stack - 0x230 | stack - 0x350 | stack - 0x600
  let mut v547: u64; // q0 | stack - 0x228 | stack - 0x348 | stack - 0x5f8
  let mut v548: u64; // d1 | stack - 0x220 | stack - 0x340 | stack - 0x5f0
  let mut v549: u64; // q1 | stack - 0x218 | stack - 0x338 | stack - 0x5e8
  let mut v550: u64; // d0 | stack - 0x210 | stack - 0x370 | stack - 0x5e0
  let mut v551: u64; // q0 | stack - 0x208 | stack - 0x368 | stack - 0x5d8
  let mut v552: u64; // d1 | stack - 0x200 | stack - 0x360 | stack - 0x5d0
  let mut v553: u64; // q1 | stack - 0x1f8 | stack - 0x358 | stack - 0x5c8
  let mut v554: u64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x5c0
  let mut v555: u64; // q0 | stack - 0x1e8 | stack - 0x388 | stack - 0x5b8
  let mut v556: u64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0x5b0
  let mut v557: u64; // q1 | stack - 0x1d8 | stack - 0x378 | stack - 0x5a8
  let mut v558: u64; // d0 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x5a0
  let mut v559: u64; // q0 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x598
  let mut v560: u64; // d1 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x590
  let mut v561: u64; // q1 | stack - 0x1b8 | stack - 0x398 | stack - 0x588
  let mut v562: u64; // d0 | d1 | stack - 0x1b0 | stack - 0x3d0 | stack - 0x580
  let mut v563: u64; // q0 | q1 | stack - 0x1a8 | stack - 0x3c8 | stack - 0x578
  let mut v564: u64; // d0 | d1 | stack - 0x1a0 | stack - 0x3c0 | stack - 0x570
  let mut v565: u64; // q0 | q1 | stack - 0x198 | stack - 0x3b8 | stack - 0x568
  let mut v566: u64; // d0 | d1 | stack - 0x190 | stack - 0x3f0 | stack - 0x560
  let mut v567: u64; // q0 | q1 | stack - 0x188 | stack - 0x3e8 | stack - 0x558
  let mut v568: u64; // d0 | d1 | stack - 0x180 | stack - 0x3e0 | stack - 0x550
  let mut v569: u64; // q0 | q1 | stack - 0x178 | stack - 0x3d8 | stack - 0x548
  let mut v570: u64; // d0 | d1 | stack - 0x170 | stack - 0x410 | stack - 0x540
  let mut v571: u64; // q0 | q1 | stack - 0x168 | stack - 0x408 | stack - 0x538
  let mut v572: u64; // d0 | d1 | stack - 0x160 | stack - 0x400 | stack - 0x530
  let mut v573: u64; // q0 | q1 | stack - 0x158 | stack - 0x3f8 | stack - 0x528
  let mut v574: u64; // d0 | d1 | stack - 0x150 | stack - 0x430 | stack - 0x520
  let mut v575: u64; // q0 | q1 | stack - 0x148 | stack - 0x428 | stack - 0x518
  let mut v576: u64; // d0 | d1 | stack - 0x140 | stack - 0x420 | stack - 0x510
  let mut v577: u64; // q0 | q1 | stack - 0x138 | stack - 0x418 | stack - 0x508
  let mut v578: u64; // d0 | stack - 0x130 | stack - 0x450 | stack - 0x500
  let mut v579: u64; // q0 | stack - 0x128 | stack - 0x448 | stack - 0x4f8
  let mut v580: u64; // d1 | stack - 0x120 | stack - 0x440 | stack - 0x4f0
  let mut v581: u64; // q1 | stack - 0x118 | stack - 0x438 | stack - 0x4e8
  let mut v582: u64; // d0 | stack - 0x110 | stack - 0x470 | stack - 0x4e0
  let mut v583: u64; // q0 | stack - 0x108 | stack - 0x468 | stack - 0x4d8
  let mut v584: u64; // d1 | stack - 0x100 | stack - 0x460 | stack - 0x4d0
  let mut v585: u64; // q1 | stack - 0x458 | stack - 0x4c8 | stack - 0xf8
  let mut v586: [u8; 16]; // d0 | q0 | stack - 0x1228 | stack - 0x1230 | stack - 0x4b8 | stack - 0x4c0 | stack - 0xe8 | stack - 0xf0
  let mut v587: [u8; 16]; // d1 | q1 | stack - 0x1218 | stack - 0x1220 | stack - 0x4a8 | stack - 0x4b0 | stack - 0xd8 | stack - 0xe0
  let mut v588: [u8; 16]; // q2 | stack - 0x4a0
  let mut v589: [u8; 16]; // q3 | stack - 0x490
  let mut v590: u64; // stack - 0x1140 | stack - 0x1310 | stack - 0x480 | x8
  let mut v591: u64; // d0 | stack - 0x110 | stack - 0x470 | stack - 0x4e0
  let mut v592: u64; // q0 | stack - 0x108 | stack - 0x468 | stack - 0x4d8
  let mut v593: u64; // d1 | stack - 0x100 | stack - 0x460 | stack - 0x4d0
  let mut v594: u64; // q1 | stack - 0x458 | stack - 0x4c8 | stack - 0xf8
  let mut v595: u64; // d0 | stack - 0x130 | stack - 0x450 | stack - 0x500
  let mut v596: u64; // q0 | stack - 0x128 | stack - 0x448 | stack - 0x4f8
  let mut v597: u64; // d1 | stack - 0x120 | stack - 0x440 | stack - 0x4f0
  let mut v598: u64; // q1 | stack - 0x118 | stack - 0x438 | stack - 0x4e8
  let mut v599: u64; // d0 | d1 | stack - 0x150 | stack - 0x430 | stack - 0x520
  let mut v600: u64; // q0 | q1 | stack - 0x148 | stack - 0x428 | stack - 0x518
  let mut v601: u64; // d0 | d1 | stack - 0x140 | stack - 0x420 | stack - 0x510
  let mut v602: u64; // q0 | q1 | stack - 0x138 | stack - 0x418 | stack - 0x508
  let mut v603: u64; // d0 | d1 | stack - 0x170 | stack - 0x410 | stack - 0x540
  let mut v604: u64; // q0 | q1 | stack - 0x168 | stack - 0x408 | stack - 0x538
  let mut v605: u64; // d0 | d1 | stack - 0x160 | stack - 0x400 | stack - 0x530
  let mut v606: u64; // q0 | q1 | stack - 0x158 | stack - 0x3f8 | stack - 0x528
  let mut v607: u64; // d0 | d1 | stack - 0x190 | stack - 0x3f0 | stack - 0x560
  let mut v608: u64; // q0 | q1 | stack - 0x188 | stack - 0x3e8 | stack - 0x558
  let mut v609: u64; // d0 | d1 | stack - 0x180 | stack - 0x3e0 | stack - 0x550
  let mut v610: u64; // q0 | q1 | stack - 0x178 | stack - 0x3d8 | stack - 0x548
  let mut v611: u64; // d0 | d1 | stack - 0x1b0 | stack - 0x3d0 | stack - 0x580
  let mut v612: u64; // q0 | q1 | stack - 0x1a8 | stack - 0x3c8 | stack - 0x578
  let mut v613: u64; // d0 | d1 | stack - 0x1a0 | stack - 0x3c0 | stack - 0x570
  let mut v614: u64; // q0 | q1 | stack - 0x198 | stack - 0x3b8 | stack - 0x568
  let mut v615: u64; // d0 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x5a0
  let mut v616: u64; // q0 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x598
  let mut v617: u64; // d1 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x590
  let mut v618: u64; // q1 | stack - 0x1b8 | stack - 0x398 | stack - 0x588
  let mut v619: u64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x5c0
  let mut v620: u64; // q0 | stack - 0x1e8 | stack - 0x388 | stack - 0x5b8
  let mut v621: u64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0x5b0
  let mut v622: u64; // q1 | stack - 0x1d8 | stack - 0x378 | stack - 0x5a8
  let mut v623: u64; // d0 | stack - 0x210 | stack - 0x370 | stack - 0x5e0
  let mut v624: u64; // q0 | stack - 0x208 | stack - 0x368 | stack - 0x5d8
  let mut v625: u64; // d1 | stack - 0x200 | stack - 0x360 | stack - 0x5d0
  let mut v626: u64; // q1 | stack - 0x1f8 | stack - 0x358 | stack - 0x5c8
  let mut v627: u64; // d0 | stack - 0x230 | stack - 0x350 | stack - 0x600
  let mut v628: u64; // q0 | stack - 0x228 | stack - 0x348 | stack - 0x5f8
  let mut v629: u64; // d1 | stack - 0x220 | stack - 0x340 | stack - 0x5f0
  let mut v630: u64; // q1 | stack - 0x218 | stack - 0x338 | stack - 0x5e8
  let mut v631: u64; // d0 | stack - 0x250 | stack - 0x330 | stack - 0x620
  let mut v632: u64; // q0 | stack - 0x248 | stack - 0x328 | stack - 0x618
  let mut v633: u64; // d1 | stack - 0x240 | stack - 0x320 | stack - 0x610
  let mut v634: u64; // q1 | stack - 0x238 | stack - 0x318 | stack - 0x608
  let mut v635: u64; // d0 | stack - 0x270 | stack - 0x310 | stack - 0x640
  let mut v636: u64; // q0 | stack - 0x268 | stack - 0x308 | stack - 0x638
  let mut v637: u64; // d1 | stack - 0x260 | stack - 0x300 | stack - 0x630
  let mut v638: u64; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0x628
  let mut v639: u64; // d0 | stack - 0x290 | stack - 0x2f0 | stack - 0x660
  let mut v640: u64; // q0 | stack - 0x288 | stack - 0x2e8 | stack - 0x658
  let mut v641: u64; // d1 | stack - 0x280 | stack - 0x2e0 | stack - 0x650
  let mut v642: u64; // q1 | stack - 0x278 | stack - 0x2d8 | stack - 0x648
  let mut v643: u64; // d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x680
  let mut v644: u64; // q0 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x678
  let mut v645: u64; // d1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x670
  let mut v646: u64; // q1 | stack - 0x298 | stack - 0x2b8 | stack - 0x668
  let mut v647: u64; // d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x6a0
  let mut v648: u64; // q0 | stack - 0x2a8 | stack - 0x2c8 | stack - 0x698
  let mut v649: u64; // d1 | stack - 0x2a0 | stack - 0x2c0 | stack - 0x690
  let mut v650: u64; // q1 | stack - 0x298 | stack - 0x2b8 | stack - 0x688
  let mut v651: u64; // d0 | stack - 0x290 | stack - 0x2f0 | stack - 0x6c0
  let mut v652: u64; // q0 | stack - 0x288 | stack - 0x2e8 | stack - 0x6b8
  let mut v653: u64; // d1 | stack - 0x280 | stack - 0x2e0 | stack - 0x6b0
  let mut v654: u64; // q1 | stack - 0x278 | stack - 0x2d8 | stack - 0x6a8
  let mut v655: u64; // d0 | stack - 0x270 | stack - 0x310 | stack - 0x6e0
  let mut v656: u64; // q0 | stack - 0x268 | stack - 0x308 | stack - 0x6d8
  let mut v657: u64; // d1 | stack - 0x260 | stack - 0x300 | stack - 0x6d0
  let mut v658: u64; // q1 | stack - 0x258 | stack - 0x2f8 | stack - 0x6c8
  let mut v659: u64; // d0 | stack - 0x250 | stack - 0x330 | stack - 0x700
  let mut v660: u64; // q0 | stack - 0x248 | stack - 0x328 | stack - 0x6f8
  let mut v661: u64; // d1 | stack - 0x240 | stack - 0x320 | stack - 0x6f0
  let mut v662: u64; // q1 | stack - 0x238 | stack - 0x318 | stack - 0x6e8
  let mut v663: u64; // d0 | stack - 0x230 | stack - 0x350 | stack - 0x720
  let mut v664: u64; // q0 | stack - 0x228 | stack - 0x348 | stack - 0x718
  let mut v665: u64; // d1 | stack - 0x220 | stack - 0x340 | stack - 0x710
  let mut v666: u64; // q1 | stack - 0x218 | stack - 0x338 | stack - 0x708
  let mut v667: u64; // d0 | stack - 0x210 | stack - 0x370 | stack - 0x740
  let mut v668: u64; // q0 | stack - 0x208 | stack - 0x368 | stack - 0x738
  let mut v669: u64; // d1 | stack - 0x200 | stack - 0x360 | stack - 0x730
  let mut v670: u64; // q1 | stack - 0x1f8 | stack - 0x358 | stack - 0x728
  let mut v671: u64; // d0 | stack - 0x1f0 | stack - 0x390 | stack - 0x760
  let mut v672: u64; // q0 | stack - 0x1e8 | stack - 0x388 | stack - 0x758
  let mut v673: u64; // d1 | stack - 0x1e0 | stack - 0x380 | stack - 0x750
  let mut v674: u64; // q1 | stack - 0x1d8 | stack - 0x378 | stack - 0x748
  let mut v675: u64; // d0 | stack - 0x1d0 | stack - 0x3b0 | stack - 0x780
  let mut v676: u64; // q0 | stack - 0x1c8 | stack - 0x3a8 | stack - 0x778
  let mut v677: u64; // d1 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x770
  let mut v678: u64; // q1 | stack - 0x1b8 | stack - 0x398 | stack - 0x768
  let mut v679: u64; // d0 | stack - 0x1b0 | stack - 0x3d0 | stack - 0x7a0
  let mut v680: u64; // q0 | stack - 0x1a8 | stack - 0x3c8 | stack - 0x798
  let mut v681: u64; // d1 | stack - 0x1a0 | stack - 0x3c0 | stack - 0x790
  let mut v682: u64; // q1 | stack - 0x198 | stack - 0x3b8 | stack - 0x788
  let mut v683: u64; // d0 | d1 | stack - 0x190 | stack - 0x3f0 | stack - 0x7c0
  let mut v684: u64; // q0 | q1 | stack - 0x188 | stack - 0x3e8 | stack - 0x7b8
  let mut v685: u64; // d0 | d1 | stack - 0x180 | stack - 0x3e0 | stack - 0x7b0
  let mut v686: u64; // q0 | q1 | stack - 0x178 | stack - 0x3d8 | stack - 0x7a8
  let mut v687: u64; // d0 | d1 | stack - 0x170 | stack - 0x410 | stack - 0x7e0
  let mut v688: u64; // q0 | q1 | stack - 0x168 | stack - 0x408 | stack - 0x7d8
  let mut v689: u64; // d0 | d1 | stack - 0x160 | stack - 0x400 | stack - 0x7d0
  let mut v690: u64; // q0 | q1 | stack - 0x158 | stack - 0x3f8 | stack - 0x7c8
  let mut v691: u64; // d0 | d1 | stack - 0x150 | stack - 0x430 | stack - 0x800
  let mut v692: u64; // q0 | q1 | stack - 0x148 | stack - 0x428 | stack - 0x7f8
  let mut v693: u64; // d0 | d1 | stack - 0x140 | stack - 0x420 | stack - 0x7f0
  let mut v694: u64; // q0 | q1 | stack - 0x138 | stack - 0x418 | stack - 0x7e8
  let mut v695: u64; // d0 | d1 | stack - 0x130 | stack - 0x450 | stack - 0x820
  let mut v696: u64; // q0 | q1 | stack - 0x128 | stack - 0x448 | stack - 0x818
  let mut v697: u64; // d0 | d1 | stack - 0x120 | stack - 0x440 | stack - 0x810
  let mut v698: u64; // q0 | q1 | stack - 0x118 | stack - 0x438 | stack - 0x808
  let mut v699: u64; // d0 | stack - 0x110 | stack - 0x470 | stack - 0x840
  let mut v700: u64; // q0 | stack - 0x108 | stack - 0x468 | stack - 0x838
  let mut v701: u64; // d1 | stack - 0x100 | stack - 0x460 | stack - 0x830
  let mut v702: u64; // q1 | stack - 0x458 | stack - 0x828 | stack - 0xf8
  let mut v703: u64; // d0 | stack - 0x1230 | stack - 0x4c0 | stack - 0xf0
  let mut v704: u64; // q0 | stack - 0x1228 | stack - 0x4b8 | stack - 0xe8
  let mut v705: u64; // d1 | stack - 0x1220 | stack - 0x4b0 | stack - 0xe0
  let mut v706: u64; // q1 | stack - 0x1218 | stack - 0x4a8 | stack - 0xd8
  let mut v707: u64; // d0 | stack - 0x1180 | stack - 0x1210 | stack - 0xd0
  let mut v708: u64; // q0 | stack - 0x1178 | stack - 0x1208 | stack - 0xc8
  let mut v709: u64; // d1 | stack - 0x1170 | stack - 0x1200 | stack - 0xc0
  let mut v710: u64; // q1 | stack - 0x1168 | stack - 0x11f8 | stack - 0xb8
  let mut v711: u64; // d0 | d1 | stack - 0x1130 | stack - 0x11f0 | stack - 0xb0
  let mut v712: u64; // q0 | q1 | stack - 0x1128 | stack - 0x11e8 | stack - 0xa8
  let mut v713: u64; // d0 | d1 | stack - 0x1120 | stack - 0x11e0 | stack - 0xa0
  let mut v714: u64; // q0 | q1 | stack - 0x1118 | stack - 0x11d8 | stack - 0x98
  let mut v715: u64; // d0 | d2 | stack - 0x1110 | stack - 0x11d0 | stack - 0x90
  let mut v716: u64; // q0 | q2 | stack - 0x1108 | stack - 0x11c8 | stack - 0x88
  let mut v717: u64; // d1 | d3 | stack - 0x1100 | stack - 0x11c0 | stack - 0x80
  let mut v718: u64; // q1 | q3 | stack - 0x10f8 | stack - 0x11b8 | stack - 0x78
  let mut v719: u64; // stack - 0x10f0 | stack - 0x11b0 | stack - 0x70 | x8 | x9
  
  v327 = 0;
  v22 = *((a1 as i64 + 0x58) as *mut *mut u64);
  if v22 != core::ptr::null_mut__ {
    v17 = *v22;
    *v22 = v17 + 1;
    if 0xffffffffffffffff <= v17 {
      (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  v27 = *(*((a1 as i64 + 0x30) as *mut [u8; 16]) as *mut u64);
  v99 = *((a1 as i64 + 0x38) as *mut u64);
  v97._0_16_ = *((a1 as i64 + 0x30) as *mut [u8; 16]);
  v171 = *(*((a1 as i64 + 0x40) as *mut [u8; 16]) as *mut u64);
  v244 = *((a1 as i64 + 0x48) as *mut u64);
  v1 = *((a1 as i64 + 0x40) as *mut [u8; 16]);
  v18 = *((a1 as i64 + 0x50) as *mut u64);
  v172 = *(*((a1 as i64 + 0x10) as *mut [u8; 16]) as *mut u64);
  v245 = *((a1 as i64 + 0x18) as *mut u64);
  v2 = *((a1 as i64 + 0x10) as *mut [u8; 16]);
  v28 = *(*((a1 as i64 + 0x20) as *mut [u8; 16]) as *mut u64);
  v100 = *((a1 as i64 + 0x28) as *mut u64);
  v3 = *((a1 as i64 + 0x20) as *mut [u8; 16]);
  v591 = *((a1 as i64 + 0x60) as *mut u64);
  v101 = *((a1 as i64 + 0x68) as *mut u64);
  v173 = *((a1 as i64 + 0x70) as *mut u64);
  v246 = *((a1 as i64 + 0x78) as *mut u64);
  v29 = *((a1 as i64 + 0x80) as *mut u64);
  v102 = *((a1 as i64 + 0x88) as *mut u64);
  v174 = *((a1 as i64 + 0x90) as *mut u64);
  v247 = *((a1 as i64 + 0x98) as *mut u64);
  v30 = *((a1 as i64 + 0xa0) as *mut u64);
  v103 = *((a1 as i64 + 0xa8) as *mut u64);
  v175 = *((a1 as i64 + 0xb0) as *mut u64);
  v248 = *((a1 as i64 + 0xb8) as *mut u64);
  v31 = *((a1 as i64 + 0xc0) as *mut u64);
  v104 = *((a1 as i64 + 200) as *mut u64);
  v176 = *((a1 as i64 + 0xd0) as *mut u64);
  v249 = *((a1 as i64 + 0xd8) as *mut u64);
  v32 = *((a1 as i64 + 0xe0) as *mut u64);
  v105 = *((a1 as i64 + 0xe8) as *mut u64);
  v177 = *((a1 as i64 + 0xf0) as *mut u64);
  v250 = *((a1 as i64 + 0xf8) as *mut u64);
  v33 = *((a1 as i64 + 0x100) as *mut u64);
  v106 = *((a1 as i64 + 0x108) as *mut u64);
  v178 = *((a1 as i64 + 0x110) as *mut u64);
  v251 = *((a1 as i64 + 0x118) as *mut u64);
  v34 = *((a1 as i64 + 0x120) as *mut u64);
  v107 = *((a1 as i64 + 0x128) as *mut u64);
  v179 = *((a1 as i64 + 0x130) as *mut u64);
  v252 = *((a1 as i64 + 0x138) as *mut u64);
  v35 = *((a1 as i64 + 0x140) as *mut u64);
  v108 = *((a1 as i64 + 0x148) as *mut u64);
  v180 = *((a1 as i64 + 0x150) as *mut u64);
  v253 = *((a1 as i64 + 0x158) as *mut u64);
  v36 = *((a1 as i64 + 0x160) as *mut u64);
  v109 = *((a1 as i64 + 0x168) as *mut u64);
  v181 = *((a1 as i64 + 0x170) as *mut u64);
  v254 = *((a1 as i64 + 0x178) as *mut u64);
  v37 = *((a1 as i64 + 0x180) as *mut u64);
  v110 = *((a1 as i64 + 0x188) as *mut u64);
  v182 = *((a1 as i64 + 400) as *mut u64);
  v255 = *((a1 as i64 + 0x198) as *mut u64);
  v38 = *((a1 as i64 + 0x1a0) as *mut u64);
  v111 = *((a1 as i64 + 0x1a8) as *mut u64);
  v183 = *((a1 as i64 + 0x1b0) as *mut u64);
  v256 = *((a1 as i64 + 0x1b8) as *mut u64);
  v39 = *((a1 as i64 + 0x1c0) as *mut u64);
  v112 = *((a1 as i64 + 0x1c8) as *mut u64);
  v184 = *((a1 as i64 + 0x1d0) as *mut u64);
  v257 = *((a1 as i64 + 0x1d8) as *mut u64);
  v40 = *((a1 as i64 + 0x1e0) as *mut u64);
  v113 = *((a1 as i64 + 0x1e8) as *mut u64);
  v185 = *((a1 as i64 + 0x1f0) as *mut u64);
  v258 = *((a1 as i64 + 0x1f8) as *mut u64);
  v41 = *((a1 as i64 + 0x200) as *mut u64);
  v114 = *((a1 as i64 + 0x208) as *mut u64);
  v186 = *((a1 as i64 + 0x210) as *mut u64);
  v259 = *((a1 as i64 + 0x218) as *mut u64);
  v42 = *((a1 as i64 + 0x220) as *mut u64);
  v115 = *((a1 as i64 + 0x228) as *mut u64);
  v187 = *((a1 as i64 + 0x230) as *mut u64);
  v260 = *((a1 as i64 + 0x238) as *mut u64);
  v43 = *((a1 as i64 + 0x240) as *mut u64);
  v116 = *((a1 as i64 + 0x248) as *mut u64);
  v188 = *((a1 as i64 + 0x250) as *mut u64);
  v261 = *((a1 as i64 + 600) as *mut u64);
  v44 = *((a1 as i64 + 0x260) as *mut u64);
  v117 = *((a1 as i64 + 0x268) as *mut u64);
  v189 = *((a1 as i64 + 0x270) as *mut u64);
  v262 = *((a1 as i64 + 0x278) as *mut u64);
  v45 = *((a1 as i64 + 0x280) as *mut u64);
  v118 = *((a1 as i64 + 0x288) as *mut u64);
  v190 = *((a1 as i64 + 0x290) as *mut u64);
  v263 = *((a1 as i64 + 0x298) as *mut u64);
  v46 = *((a1 as i64 + 0x2a0) as *mut u64);
  v119 = *((a1 as i64 + 0x2a8) as *mut u64);
  v191 = *((a1 as i64 + 0x2b0) as *mut u64);
  v264 = *((a1 as i64 + 0x2b8) as *mut u64);
  v47 = *((a1 as i64 + 0x2c0) as *mut u64);
  v120 = *((a1 as i64 + 0x2c8) as *mut u64);
  v192 = *((a1 as i64 + 0x2d0) as *mut u64);
  v265 = *((a1 as i64 + 0x2d8) as *mut u64);
  v48 = *((a1 as i64 + 0x2e0) as *mut u64);
  v121 = *((a1 as i64 + 0x2e8) as *mut u64);
  v193 = *((a1 as i64 + 0x2f0) as *mut u64);
  v266 = *((a1 as i64 + 0x2f8) as *mut u64);
  v49 = *((a1 as i64 + 0x300) as *mut u64);
  v122 = *((a1 as i64 + 0x308) as *mut u64);
  v194 = *((a1 as i64 + 0x310) as *mut u64);
  v267 = *((a1 as i64 + 0x318) as *mut u64);
  v50 = *((a1 as i64 + 800) as *mut u64);
  v123 = *((a1 as i64 + 0x328) as *mut u64);
  v195 = *((a1 as i64 + 0x330) as *mut u64);
  v268 = *((a1 as i64 + 0x338) as *mut u64);
  v51 = *((a1 as i64 + 0x340) as *mut u64);
  v124 = *((a1 as i64 + 0x348) as *mut u64);
  v196 = *((a1 as i64 + 0x350) as *mut u64);
  v269 = *((a1 as i64 + 0x358) as *mut u64);
  v52 = *((a1 as i64 + 0x360) as *mut u64);
  v125 = *((a1 as i64 + 0x368) as *mut u64);
  v197 = *((a1 as i64 + 0x370) as *mut u64);
  v270 = *((a1 as i64 + 0x378) as *mut u64);
  v53 = *((a1 as i64 + 0x380) as *mut u64);
  v126 = *((a1 as i64 + 0x388) as *mut u64);
  v198 = *((a1 as i64 + 0x390) as *mut u64);
  v271 = *((a1 as i64 + 0x398) as *mut u64);
  v54 = *((a1 as i64 + 0x3a0) as *mut u64);
  v127 = *((a1 as i64 + 0x3a8) as *mut u64);
  v199 = *((a1 as i64 + 0x3b0) as *mut u64);
  v272 = *((a1 as i64 + 0x3b8) as *mut u64);
  v14 = *((a1 as i64 + 0x3c0) as *mut u64);
  v128 = *((a1 as i64 + 0x3c8) as *mut u64);
  v200 = *((a1 as i64 + 0x3d0) as *mut u64);
  v273 = *((a1 as i64 + 0x3d8) as *mut u64);
  v98 = *((a1 as i64 + 0x3e0) as *mut [u8; 16]);
  v243 = *((a1 as i64 + 0x3f0) as *mut [u8; 16]);
  v23 = *((a1 as i64 + 0x448) as *mut *mut u64);
  if v23 != core::ptr::null_mut__ {
    v17 = *v23;
    *v23 = v17 + 1;
    if 0xffffffffffffffff <= v17 {
      (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))();
      return;
    }
  }
  v55 = *((a1 as i64 + 0x420) as *mut u64);
  v129 = *((a1 as i64 + 0x428) as *mut u64);
  v201 = *((a1 as i64 + 0x430) as *mut u64);
  v274 = *((a1 as i64 + 0x438) as *mut u64);
  v19 = *((a1 as i64 + 0x440) as *mut u64);
  v202 = *((a1 as i64 + 0x400) as *mut u64);
  v275 = *((a1 as i64 + 0x408) as *mut u64);
  v56 = *((a1 as i64 + 0x410) as *mut u64);
  v130 = *((a1 as i64 + 0x418) as *mut u64);
  v57 = *((a1 as i64 + 0x450) as *mut u64);
  v131 = *((a1 as i64 + 0x458) as *mut u64);
  v203 = *((a1 as i64 + 0x460) as *mut u64);
  v276 = *((a1 as i64 + 0x468) as *mut u64);
  v586._0_16_ = *((a1 as i64 + 0x470) as *mut [u8; 16]);
  v587._0_16_ = *((a1 as i64 + 0x480) as *mut [u8; 16]);
  v12 = v202;
  v316 = v275;
  v317 = v56;
  v318 = v130;
  v319 = v55;
  v320 = v129;
  v321 = v201;
  v322 = v274;
  v323 = v19;
  if 0x7fffffffffffffff <= *((a1 as i64 + 0x490) as *mut u64) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1097676a0);
  }
  else {
    *((a1 as i64 + 0x490) as *mut u64) = *((a1 as i64 + 0x490) as *mut u64) + 1;
    v24 = *((a1 as i64 + 0x498) as *mut *mut u64);
    v20 = *((a1 as i64 + 0x4a0) as *mut *mut i64);
    if v20 != core::ptr::null_mut__ {
      v13 = *v20;
      *v20 = v13 + 1;
      if v13 < 0 {
        (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))();
        return;
      }
    }
    v17 = *v24;
    *v24 = v17 + 1;
    if 0xffffffffffffffff <= v17 {
      (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))();
      return;
    }
    *((a1 as i64 + 0x490) as *mut i64) = *((a1 as i64 + 0x490) as *mut i64) + -1;
    v8 = v586._0_8_;
    v9 = v586._8_8_;
    v10 = v587._0_8_;
    v11 = v587._8_8_;
    v703 = v586._0_8_;
    v704 = v586._8_8_;
    v705 = v587._0_8_;
    v706 = v587._8_8_;
    v204 = *((a1 as i64 + 0x4a8) as *mut u64);
    v277 = *((a1 as i64 + 0x4b0) as *mut u64);
    v58 = *((a1 as i64 + 0x4b8) as *mut u64);
    v132 = *((a1 as i64 + 0x4c0) as *mut u64);
    v205 = *((a1 as i64 + 0x4c8) as *mut u64);
    v278 = *((a1 as i64 + 0x4d0) as *mut u64);
    v59 = *((a1 as i64 + 0x4d8) as *mut u64);
    v133 = *((a1 as i64 + 0x4e0) as *mut u64);
    v206 = *((a1 as i64 + 0x4e8) as *mut u64);
    v279 = *((a1 as i64 + 0x4f0) as *mut u64);
    v60 = *((a1 as i64 + 0x4f8) as *mut u64);
    v134 = *((a1 as i64 + 0x500) as *mut u64);
    v61 = *((a1 as i64 + 0x508) as *mut u64);
    v135 = *((a1 as i64 + 0x510) as *mut u64);
    v207 = *((a1 as i64 + 0x518) as *mut u64);
    v280 = *((a1 as i64 + 0x520) as *mut u64);
    v62 = *((a1 as i64 + 0x528) as *mut u64);
    v136 = *((a1 as i64 + 0x530) as *mut u64);
    v208 = *((a1 as i64 + 0x538) as *mut u64);
    v281 = *((a1 as i64 + 0x540) as *mut u64);
    v63 = *((a1 as i64 + 0x548) as *mut u64);
    v137 = *((a1 as i64 + 0x550) as *mut u64);
    v209 = *((a1 as i64 + 0x558) as *mut u64);
    v282 = *((a1 as i64 + 0x560) as *mut u64);
    v64 = *((a1 as i64 + 0x588) as *mut u64);
    v138 = *((a1 as i64 + 0x590) as *mut u64);
    v210 = *((a1 as i64 + 0x598) as *mut u64);
    v283 = *((a1 as i64 + 0x5a0) as *mut u64);
    v65 = *((a1 as i64 + 0x5a8) as *mut u64);
    v139 = *((a1 as i64 + 0x5b0) as *mut u64);
    v211 = *((a1 as i64 + 0x5b8) as *mut u64);
    v284 = *((a1 as i64 + 0x5c0) as *mut u64);
    v66 = *((a1 as i64 + 0x568) as *mut u64);
    v140 = *((a1 as i64 + 0x570) as *mut u64);
    v212 = *((a1 as i64 + 0x578) as *mut u64);
    v285 = *((a1 as i64 + 0x580) as *mut u64);
    v67 = *((a1 as i64 + 0x5c8) as *mut u64);
    v141 = *((a1 as i64 + 0x5d0) as *mut u64);
    v213 = *((a1 as i64 + 0x5d8) as *mut u64);
    v286 = *((a1 as i64 + 0x5e0) as *mut u64);
    v68 = *((a1 as i64 + 0x5e8) as *mut u64);
    v142 = *((a1 as i64 + 0x5f0) as *mut u64);
    v214 = *((a1 as i64 + 0x5f8) as *mut u64);
    v287 = *((a1 as i64 + 0x600) as *mut u64);
    v69 = *((a1 as i64 + 0x608) as *mut u64);
    v143 = *((a1 as i64 + 0x610) as *mut u64);
    v215 = *((a1 as i64 + 0x618) as *mut u64);
    v288 = *((a1 as i64 + 0x620) as *mut u64);
    v70 = *((a1 as i64 + 0x628) as *mut u64);
    v144 = *((a1 as i64 + 0x630) as *mut u64);
    v216 = *((a1 as i64 + 0x638) as *mut u64);
    v289 = *((a1 as i64 + 0x640) as *mut u64);
    v71 = *((a1 as i64 + 0x648) as *mut u64);
    v145 = *((a1 as i64 + 0x650) as *mut u64);
    v217 = *((a1 as i64 + 0x658) as *mut u64);
    v290 = *((a1 as i64 + 0x660) as *mut u64);
    v72 = *((a1 as i64 + 0x668) as *mut u64);
    v146 = *((a1 as i64 + 0x670) as *mut u64);
    v218 = *((a1 as i64 + 0x678) as *mut u64);
    v291 = *((a1 as i64 + 0x680) as *mut u64);
    v73 = *((a1 as i64 + 0x688) as *mut u64);
    v147 = *((a1 as i64 + 0x690) as *mut u64);
    v219 = *((a1 as i64 + 0x698) as *mut u64);
    v292 = *((a1 as i64 + 0x6a0) as *mut u64);
    v74 = *((a1 as i64 + 0x6a8) as *mut u64);
    v148 = *((a1 as i64 + 0x6b0) as *mut u64);
    v220 = *((a1 as i64 + 0x6b8) as *mut u64);
    v293 = *((a1 as i64 + 0x6c0) as *mut u64);
    v75 = *((a1 as i64 + 0x6c8) as *mut u64);
    v149 = *((a1 as i64 + 0x6d0) as *mut u64);
    v221 = *((a1 as i64 + 0x6d8) as *mut u64);
    v294 = *((a1 as i64 + 0x6e0) as *mut u64);
    v76 = *((a1 as i64 + 0x6e8) as *mut u64);
    v150 = *((a1 as i64 + 0x6f0) as *mut u64);
    v222 = *((a1 as i64 + 0x6f8) as *mut u64);
    v295 = *((a1 as i64 + 0x700) as *mut u64);
    v77 = *((a1 as i64 + 0x708) as *mut u64);
    v151 = *((a1 as i64 + 0x710) as *mut u64);
    v223 = *((a1 as i64 + 0x718) as *mut u64);
    v296 = *((a1 as i64 + 0x720) as *mut u64);
    v78 = *((a1 as i64 + 0x728) as *mut u64);
    v152 = *((a1 as i64 + 0x730) as *mut u64);
    v224 = *((a1 as i64 + 0x738) as *mut u64);
    v297 = *((a1 as i64 + 0x740) as *mut u64);
    v79 = *((a1 as i64 + 0x748) as *mut u64);
    v153 = *((a1 as i64 + 0x750) as *mut u64);
    v225 = *((a1 as i64 + 0x758) as *mut u64);
    v298 = *((a1 as i64 + 0x760) as *mut u64);
    v80 = *((a1 as i64 + 0x768) as *mut u64);
    v154 = *((a1 as i64 + 0x770) as *mut u64);
    v226 = *((a1 as i64 + 0x778) as *mut u64);
    v299 = *((a1 as i64 + 0x780) as *mut u64);
    v81 = *((a1 as i64 + 0x788) as *mut u64);
    v155 = *((a1 as i64 + 0x790) as *mut u64);
    v227 = *((a1 as i64 + 0x798) as *mut u64);
    v300 = *((a1 as i64 + 0x7a0) as *mut u64);
    v82 = *((a1 as i64 + 0x7a8) as *mut u64);
    v156 = *((a1 as i64 + 0x7b0) as *mut u64);
    v228 = *((a1 as i64 + 0x7b8) as *mut u64);
    v301 = *((a1 as i64 + 0x7c0) as *mut u64);
    v83 = *((a1 as i64 + 0x7c8) as *mut u64);
    v157 = *((a1 as i64 + 2000) as *mut u64);
    v229 = *((a1 as i64 + 0x7d8) as *mut u64);
    v302 = *((a1 as i64 + 0x7e0) as *mut u64);
    v84 = *((a1 as i64 + 0x7e8) as *mut u64);
    v158 = *((a1 as i64 + 0x7f0) as *mut u64);
    v230 = *((a1 as i64 + 0x7f8) as *mut u64);
    v303 = *((a1 as i64 + 0x800) as *mut u64);
    v85 = *((a1 as i64 + 0x808) as *mut u64);
    v159 = *((a1 as i64 + 0x810) as *mut u64);
    v231 = *((a1 as i64 + 0x818) as *mut u64);
    v304 = *((a1 as i64 + 0x820) as *mut u64);
    v86 = *((a1 as i64 + 0x828) as *mut u64);
    v160 = *((a1 as i64 + 0x830) as *mut u64);
    v232 = *((a1 as i64 + 0x838) as *mut u64);
    v305 = *((a1 as i64 + 0x840) as *mut u64);
    v87 = *((a1 as i64 + 0x848) as *mut u64);
    v161 = *((a1 as i64 + 0x850) as *mut u64);
    v233 = *((a1 as i64 + 0x858) as *mut u64);
    v306 = *((a1 as i64 + 0x860) as *mut u64);
    v88 = *((a1 as i64 + 0x868) as *mut u64);
    v162 = *((a1 as i64 + 0x870) as *mut u64);
    v234 = *((a1 as i64 + 0x878) as *mut u64);
    v307 = *((a1 as i64 + 0x880) as *mut u64);
    v89 = *((a1 as i64 + 0x888) as *mut u64);
    v163 = *((a1 as i64 + 0x890) as *mut u64);
    v235 = *((a1 as i64 + 0x898) as *mut u64);
    v308 = *((a1 as i64 + 0x8a0) as *mut u64);
    v90 = *((a1 as i64 + 0x8a8) as *mut u64);
    v164 = *((a1 as i64 + 0x8b0) as *mut u64);
    v236 = *((a1 as i64 + 0x8b8) as *mut u64);
    v309 = *((a1 as i64 + 0x8c0) as *mut u64);
    v91 = *((a1 as i64 + 0x8c8) as *mut u64);
    v165 = *((a1 as i64 + 0x8d0) as *mut u64);
    v237 = *((a1 as i64 + 0x8d8) as *mut u64);
    v310 = *((a1 as i64 + 0x8e0) as *mut u64);
    v92 = *((a1 as i64 + 0x8e8) as *mut u64);
    v166 = *((a1 as i64 + 0x8f0) as *mut u64);
    v238 = *((a1 as i64 + 0x8f8) as *mut u64);
    v311 = *((a1 as i64 + 0x900) as *mut u64);
    v93 = *((a1 as i64 + 0x908) as *mut u64);
    v167 = *((a1 as i64 + 0x910) as *mut u64);
    v239 = *((a1 as i64 + 0x918) as *mut u64);
    v312 = *((a1 as i64 + 0x920) as *mut u64);
    v94 = *((a1 as i64 + 0x928) as *mut u64);
    v168 = *((a1 as i64 + 0x930) as *mut u64);
    v240 = *((a1 as i64 + 0x938) as *mut u64);
    v313 = *((a1 as i64 + 0x940) as *mut u64);
    v95 = *((a1 as i64 + 0x948) as *mut u64);
    v169 = *((a1 as i64 + 0x950) as *mut u64);
    v241 = *((a1 as i64 + 0x958) as *mut u64);
    v314 = *((a1 as i64 + 0x960) as *mut u64);
    v96 = *((a1 as i64 + 0x968) as *mut u64);
    v170 = *((a1 as i64 + 0x970) as *mut u64);
    v242 = *((a1 as i64 + 0x978) as *mut u64);
    v315 = *((a1 as i64 + 0x980) as *mut u64);
    v13 = **((a1 as i64 + 0x988) as *mut *mut i64);
    **((a1 as i64 + 0x988) as *mut *mut i64) = v13 + 1;
    v12 = v66;
    v316 = v140;
    v317 = v212;
    v318 = v285;
    v319 = v64;
    v320 = v138;
    v321 = v210;
    v322 = v283;
    v323 = v65;
    v324 = v139;
    v325 = v211;
    v326 = v284;
    v328 = v96;
    v329 = v170;
    v330 = v242;
    v331 = v315;
    v332 = v95;
    v333 = v169;
    v334 = v241;
    v335 = v314;
    v336 = v94;
    v337 = v168;
    v338 = v240;
    v339 = v313;
    v340 = v93;
    v341 = v167;
    v342 = v239;
    v343 = v312;
    v344 = v92;
    v345 = v166;
    v346 = v238;
    v347 = v311;
    v348 = v91;
    v349 = v165;
    v350 = v237;
    v351 = v310;
    v352 = v90;
    v353 = v164;
    v354 = v236;
    v355 = v309;
    v356 = v89;
    v357 = v163;
    v358 = v235;
    v359 = v308;
    v360 = v88;
    v361 = v162;
    v362 = v234;
    v363 = v307;
    v364 = v87;
    v365 = v161;
    v366 = v233;
    v367 = v306;
    v368 = v86;
    v369 = v160;
    v370 = v232;
    v371 = v305;
    v372 = v85;
    v373 = v159;
    v374 = v231;
    v375 = v304;
    v376 = v84;
    v377 = v158;
    v378 = v230;
    v379 = v303;
    v380 = v83;
    v381 = v157;
    v382 = v229;
    v383 = v302;
    v384 = v82;
    v385 = v156;
    v386 = v228;
    v387 = v301;
    v388 = v81;
    v389 = v155;
    v390 = v227;
    v391 = v300;
    v392 = v80;
    v393 = v154;
    v394 = v226;
    v395 = v299;
    v396 = v79;
    v397 = v153;
    v398 = v225;
    v399 = v298;
    v400 = v78;
    v401 = v152;
    v402 = v224;
    v403 = v297;
    v404 = v77;
    v405 = v151;
    v406 = v223;
    v407 = v296;
    v408 = v76;
    v409 = v150;
    v410 = v222;
    v411 = v295;
    v412 = v75;
    v413 = v149;
    v414 = v221;
    v415 = v294;
    v416 = v74;
    v417 = v148;
    v418 = v220;
    v419 = v293;
    v420 = v73;
    v421 = v147;
    v422 = v219;
    v423 = v292;
    v424 = v72;
    v425 = v146;
    v426 = v218;
    v427 = v291;
    v428 = v71;
    v429 = v145;
    v430 = v217;
    v431 = v290;
    v432 = v70;
    v433 = v144;
    v434 = v216;
    v435 = v289;
    v436 = v69;
    v437 = v143;
    v438 = v215;
    v439 = v288;
    v440 = v68;
    v441 = v142;
    v442 = v214;
    v443 = v287;
    v444 = v67;
    v445 = v141;
    v446 = v213;
    v447 = v286;
    v448 = v63;
    v449 = v137;
    v450 = v209;
    v451 = v282;
    v452 = v62;
    v453 = v136;
    v454 = v208;
    v455 = v281;
    v456 = v61;
    v457 = v135;
    v458 = v207;
    v459 = v280;
    v460 = v206;
    v461 = v279;
    v462 = v60;
    v463 = v134;
    v464 = v205;
    v465 = v278;
    v466 = v59;
    v467 = v133;
    v468 = v204;
    v469 = v277;
    v470 = v58;
    v471 = v132;
    v472._0_16_ = v98;
    v473._0_16_ = v243;
    v474 = v14;
    v475 = v128;
    v476 = v200;
    v477 = v273;
    v478 = v54;
    v479 = v127;
    v480 = v199;
    v481 = v272;
    v482 = v53;
    v483 = v126;
    v484 = v198;
    v485 = v271;
    v486 = v52;
    v487 = v125;
    v488 = v197;
    v489 = v270;
    v490 = v51;
    v491 = v124;
    v492 = v196;
    v493 = v269;
    v494 = v50;
    v495 = v123;
    v496 = v195;
    v497 = v268;
    v498 = v49;
    v499 = v122;
    v500 = v194;
    v501 = v267;
    v502 = v48;
    v503 = v121;
    v504 = v193;
    v505 = v266;
    v506 = v47;
    v507 = v120;
    v508 = v192;
    v509 = v265;
    v510 = v46;
    v511 = v119;
    v512 = v191;
    v513 = v264;
    v514 = v45;
    v515 = v118;
    v516 = v190;
    v517 = v263;
    v518 = v44;
    v519 = v117;
    v520 = v189;
    v521 = v262;
    v522 = v43;
    v523 = v116;
    v524 = v188;
    v525 = v261;
    v526 = v42;
    v527 = v115;
    v528 = v187;
    v529 = v260;
    v530 = v41;
    v531 = v114;
    v532 = v186;
    v533 = v259;
    v534 = v40;
    v535 = v113;
    v536 = v185;
    v537 = v258;
    v538 = v39;
    v539 = v112;
    v540 = v184;
    v541 = v257;
    v542 = v38;
    v543 = v111;
    v544 = v183;
    v545 = v256;
    v546 = v37;
    v547 = v110;
    v548 = v182;
    v549 = v255;
    v550 = v36;
    v551 = v109;
    v552 = v181;
    v553 = v254;
    v554 = v35;
    v555 = v108;
    v556 = v180;
    v557 = v253;
    v558 = v34;
    v559 = v107;
    v560 = v179;
    v561 = v252;
    v562 = v33;
    v563 = v106;
    v564 = v178;
    v565 = v251;
    v566 = v32;
    v567 = v105;
    v568 = v177;
    v569 = v250;
    v570 = v31;
    v571 = v104;
    v572 = v176;
    v573 = v249;
    v574 = v30;
    v575 = v103;
    v576 = v175;
    v577 = v248;
    v578 = v29;
    v579 = v102;
    v580 = v174;
    v581 = v247;
    v582 = v591;
    v583 = v101;
    v584 = v173;
    v585 = v246;
    v586._0_16_ = v2;
    v587._0_16_ = v3;
    v588._0_16_ = v97._0_16_;
    v589._0_16_ = v1;
    v590 = v18;
    if v13 < 0 {
      (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))();
      return;
    }
    v26 = *((a1 as i64 + 0x988) as *mut u64);
    v17 = **((a1 as i64 + 0x990) as *mut *mut u64);
    **((a1 as i64 + 0x990) as *mut *mut u64) = v17 + 1;
    if 0xffffffffffffffff <= v17 {
      (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))();
      return;
    }
    v25 = *((a1 as i64 + 0x990) as *mut u64);
    v13 = **((a1 as i64 + 0x998) as *mut *mut i64);
    **((a1 as i64 + 0x998) as *mut *mut i64) = v13 + 1;
    if v13 < 0 {
      (*(SoftwareBreakpoint(1,0x103b4c218) as *mut *const ()))();
      return;
    }
    v21 = *((a1 as i64 + 0x998) as *mut u64);
    v472._0_8_ = SUB168(v98,0);
    v4 = v472._0_8_;
    v472._8_8_ = SUB168(v98,8);
    v5 = v472._8_8_;
    v473._0_8_ = SUB168(v243,0);
    v6 = v473._0_8_;
    v473._8_8_ = SUB168(v243,8);
    v7 = v473._8_8_;
    v14 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread18transcript_changes(a1);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(&mut v12,a1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x260,8) as *mut [u8; 16];
    if v15 != core::ptr::null_mut__ {
      v97._8_8_ = 1;
      v97._0_8_ = 1;
      *v15 = v97._0_16_;
      *(v15[1] as *mut u64) = 1;
      *(&mut v15[0x25][8] as *mut u64) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x440,8) as *mut u64;
      v30 = dat_109766cc8;
      v29 = dat_109766cc0;
      if v16 != core::ptr::null_mut__ {
        *v16 = 1;
        v16[1] = 1;
        v16[2] = 1;
        v16[0x87] = 0;
        a0[4] = v27;
        a0[5] = v99;
        a0[6] = v171;
        a0[7] = v244;
        *a0 = v172;
        a0[1] = v245;
        a0[2] = v28;
        a0[3] = v100;
        a0[8] = v18;
        a0[9] = v22 as u64;
        a0[10] = v699;
        a0[0xb] = v700;
        a0[0xc] = v701;
        a0[0xd] = v702;
        a0[0xe] = v695;
        a0[0xf] = v696;
        a0[0x10] = v697;
        a0[0x11] = v698;
        a0[0x12] = v691;
        a0[0x13] = v692;
        a0[0x14] = v693;
        a0[0x15] = v694;
        a0[0x16] = v687;
        a0[0x17] = v688;
        a0[0x18] = v689;
        a0[0x19] = v690;
        a0[0x1a] = v683;
        a0[0x1b] = v684;
        a0[0x1c] = v685;
        a0[0x1d] = v686;
        a0[0x1e] = v679;
        a0[0x1f] = v680;
        a0[0x20] = v681;
        a0[0x21] = v682;
        a0[0x22] = v675;
        a0[0x23] = v676;
        a0[0x24] = v677;
        a0[0x25] = v678;
        a0[0x26] = v671;
        a0[0x27] = v672;
        a0[0x28] = v673;
        a0[0x29] = v674;
        a0[0x2a] = v667;
        a0[0x2b] = v668;
        a0[0x2c] = v669;
        a0[0x2d] = v670;
        a0[0x2e] = v663;
        a0[0x2f] = v664;
        a0[0x30] = v665;
        a0[0x31] = v666;
        a0[0x32] = v659;
        a0[0x33] = v660;
        a0[0x34] = v661;
        a0[0x35] = v662;
        a0[0x36] = v655;
        a0[0x37] = v656;
        a0[0x38] = v657;
        a0[0x39] = v658;
        a0[0x3a] = v651;
        a0[0x3b] = v652;
        a0[0x3c] = v653;
        a0[0x3d] = v654;
        a0[0x3e] = v647;
        a0[0x3f] = v648;
        a0[0x40] = v649;
        a0[0x41] = v650;
        a0[0x42] = v643;
        a0[0x43] = v644;
        a0[0x44] = v645;
        a0[0x45] = v646;
        a0[0x46] = v639;
        a0[0x47] = v640;
        a0[0x48] = v641;
        a0[0x49] = v642;
        a0[0x4a] = v635;
        a0[0x4b] = v636;
        a0[0x4c] = v637;
        a0[0x4d] = v638;
        a0[0x4e] = v631;
        a0[0x4f] = v632;
        a0[0x50] = v633;
        a0[0x51] = v634;
        a0[0x52] = v627;
        a0[0x53] = v628;
        a0[0x54] = v629;
        a0[0x55] = v630;
        a0[0x56] = v623;
        a0[0x57] = v624;
        a0[0x58] = v625;
        a0[0x59] = v626;
        a0[0x5a] = v619;
        a0[0x5b] = v620;
        a0[0x5c] = v621;
        a0[0x5d] = v622;
        a0[0x5e] = v615;
        a0[0x5f] = v616;
        a0[0x60] = v617;
        a0[0x61] = v618;
        a0[0x62] = v611;
        a0[99] = v612;
        a0[100] = v613;
        a0[0x65] = v614;
        a0[0x66] = v607;
        a0[0x67] = v608;
        a0[0x68] = v609;
        a0[0x69] = v610;
        a0[0x6a] = v603;
        a0[0x6b] = v604;
        a0[0x6c] = v605;
        a0[0x6d] = v606;
        a0[0x6e] = v599;
        a0[0x6f] = v600;
        a0[0x70] = v601;
        a0[0x71] = v602;
        a0[0x72] = v595;
        a0[0x73] = v596;
        a0[0x74] = v597;
        a0[0x75] = v598;
        a0[0x76] = v591;
        a0[0x77] = v592;
        a0[0x78] = v593;
        a0[0x79] = v594;
        a0[0x7a] = v4;
        a0[0x7b] = v5;
        a0[0x7c] = v6;
        a0[0x7d] = v7;
        a0[0x86] = v19;
        a0[0x84] = v201;
        a0[0x85] = v274;
        a0[0x82] = v55;
        a0[0x83] = v129;
        a0[0x7e] = v202;
        a0[0x7f] = v275;
        a0[0x80] = v56;
        a0[0x81] = v130;
        a0[0x87] = v23 as u64;
        a0[0x8a] = v203;
        a0[0x8b] = v276;
        a0[0x88] = v57;
        a0[0x89] = v131;
        a0[0x8e] = v10;
        a0[0x8f] = v11;
        a0[0x8c] = v8;
        a0[0x8d] = v9;
        a0[0x90] = 0;
        a0[0x91] = v24 as u64;
        a0[0x92] = v20 as u64;
        a0[0x93] = v204;
        a0[0x94] = v277;
        a0[0x95] = v58;
        a0[0x96] = v132;
        a0[0x97] = v205;
        a0[0x98] = v278;
        a0[0x99] = v59;
        a0[0x9a] = v133;
        a0[0x9b] = v206;
        a0[0x9c] = v279;
        a0[0x9d] = v60;
        a0[0x9e] = v134;
        a0[0x9f] = v61;
        a0[0xa0] = v135;
        a0[0xa1] = v207;
        a0[0xa2] = v280;
        a0[0xa3] = v62;
        a0[0xa4] = v136;
        a0[0xa5] = v208;
        a0[0xa6] = v281;
        a0[0xa7] = v63;
        a0[0xa8] = v137;
        a0[0xa9] = v209;
        a0[0xaa] = v282;
        a0[0xab] = v66;
        a0[0xac] = v140;
        a0[0xad] = v212;
        a0[0xae] = v285;
        a0[0xb3] = v65;
        a0[0xb4] = v139;
        a0[0xb5] = v211;
        a0[0xb6] = v284;
        a0[0xaf] = v64;
        a0[0xb0] = v138;
        a0[0xb1] = v210;
        a0[0xb2] = v283;
        a0[0xb7] = v67;
        a0[0xb8] = v141;
        a0[0xb9] = v213;
        a0[0xba] = v286;
        a0[0xbb] = v68;
        a0[0xbc] = v142;
        a0[0xbd] = v214;
        a0[0xbe] = v287;
        a0[0xbf] = v69;
        a0[0xc0] = v143;
        a0[0xc1] = v215;
        a0[0xc2] = v288;
        a0[0xc3] = v70;
        a0[0xc4] = v144;
        a0[0xc5] = v216;
        a0[0xc6] = v289;
        a0[199] = v71;
        a0[200] = v145;
        a0[0xc9] = v217;
        a0[0xca] = v290;
        a0[0xcb] = v72;
        a0[0xcc] = v146;
        a0[0xcd] = v218;
        a0[0xce] = v291;
        a0[0xcf] = v73;
        a0[0xd0] = v147;
        a0[0xd1] = v219;
        a0[0xd2] = v292;
        a0[0xd3] = v74;
        a0[0xd4] = v148;
        a0[0xd5] = v220;
        a0[0xd6] = v293;
        a0[0xd7] = v75;
        a0[0xd8] = v149;
        a0[0xd9] = v221;
        a0[0xda] = v294;
        a0[0xdb] = v76;
        a0[0xdc] = v150;
        a0[0xdd] = v222;
        a0[0xde] = v295;
        a0[0xdf] = v77;
        a0[0xe0] = v151;
        a0[0xe1] = v223;
        a0[0xe2] = v296;
        a0[0xe3] = v78;
        a0[0xe4] = v152;
        a0[0xe5] = v224;
        a0[0xe6] = v297;
        a0[0xe7] = v79;
        a0[0xe8] = v153;
        a0[0xe9] = v225;
        a0[0xea] = v298;
        a0[0xeb] = v80;
        a0[0xec] = v154;
        a0[0xed] = v226;
        a0[0xee] = v299;
        a0[0xef] = v81;
        a0[0xf0] = v155;
        a0[0xf1] = v227;
        a0[0xf2] = v300;
        a0[0xf3] = v82;
        a0[0xf4] = v156;
        a0[0xf5] = v228;
        a0[0xf6] = v301;
        a0[0xf7] = v83;
        a0[0xf8] = v157;
        a0[0xf9] = v229;
        a0[0xfa] = v302;
        a0[0xfb] = v84;
        a0[0xfc] = v158;
        a0[0xfd] = v230;
        a0[0xfe] = v303;
        a0[0xff] = v85;
        a0[0x100] = v159;
        a0[0x101] = v231;
        a0[0x102] = v304;
        a0[0x103] = v86;
        a0[0x104] = v160;
        a0[0x105] = v232;
        a0[0x106] = v305;
        a0[0x107] = v87;
        a0[0x108] = v161;
        a0[0x109] = v233;
        a0[0x10a] = v306;
        a0[0x10b] = v88;
        a0[0x10c] = v162;
        a0[0x10d] = v234;
        a0[0x10e] = v307;
        a0[0x10f] = v89;
        a0[0x110] = v163;
        a0[0x111] = v235;
        a0[0x112] = v308;
        a0[0x113] = v90;
        a0[0x114] = v164;
        a0[0x115] = v236;
        a0[0x116] = v309;
        a0[0x117] = v91;
        a0[0x118] = v165;
        a0[0x119] = v237;
        a0[0x11a] = v310;
        a0[0x11b] = v92;
        a0[0x11c] = v166;
        a0[0x11d] = v238;
        a0[0x11e] = v311;
        a0[0x11f] = v93;
        a0[0x120] = v167;
        a0[0x121] = v239;
        a0[0x122] = v312;
        a0[0x123] = v94;
        a0[0x124] = v168;
        a0[0x125] = v240;
        a0[0x126] = v313;
        a0[0x127] = v95;
        a0[0x128] = v169;
        a0[0x129] = v241;
        a0[0x12a] = v314;
        a0[299] = v96;
        a0[300] = v170;
        a0[0x12d] = v242;
        a0[0x12e] = v315;
        a0[0x12f] = v26;
        a0[0x130] = v25;
        a0[0x131] = v21;
        a0[0x133] = 0;
        v27 = dat_109766cb8;
        v18 = dat_109766cb0;
        a0[0x136] = dat_109766cc0;
        a0[0x137] = dat_109766cc8;
        a0[0x134] = v18;
        a0[0x135] = v27;
        a0[0x138] = 0;
        a0[0x139] = v18;
        a0[0x13a] = v27;
        a0[0x13b] = dat_109766cc0;
        a0[0x13c] = dat_109766cc8;
        *(&mut a0[0x1d1] as *mut u8) = a2;
        a0[0x132] = v14;
        a0[0x13d] = 0;
        memcpy(&mut a0[0x13e],&mut v12,0x450);
        a0[0x1c8] = 0;
        a0[0x1c9] = v18;
        a0[0x1ca] = v27;
        a0[0x1cb] = v29;
        a0[0x1cc] = v30;
        a0[0x1cd] = 0;
        a0[0x1ce] = v15 as u64;
        a0[0x1cf] = 0;
        a0[0x1d0] = v16 as u64;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x440); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x260);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x440);
}