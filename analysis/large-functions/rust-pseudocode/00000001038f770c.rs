// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1038f770c
// Symbol: __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme23apply_diff_color_scheme
// Demangled: delta_common::delta_theme::apply_diff_color_scheme

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common11delta_theme23apply_diff_color_scheme(mut a0: *mut i64, mut a1: u64, mut a2: u64) -> *mut i64
{
  let mut v1: u8; // w2
  let mut v2: u8; // stack - 0x2284 | w20 | w8
  let mut v3: u8; // w27
  let mut v4: [u8; 16]; // q0 | stack - 0x2170 | stack - 0x2173 | stack - 0x2178
  let mut v5: u64; // x23 | x24
  let mut v6: *mut *const (); // pc
  let mut v7: i32; // stack - 0x2274 | w8
  let mut v8: i64; // d0 | stack - 0x1558
  let mut v9: u64; // d0 | stack - 0xbd0 | stack - 0xbec
  let mut v10: [u8; 264]; // stack - 0x2168
  let mut v11: i64; // d0 | stack - 0x14e0
  let mut v12: u64; // d0 | stack - 0x1840 | stack - 0xbfc
  let mut v13: *mut i64; // stack - 0x2280 | x0 | x19 | x8
  let mut v14: i64; // d0 | stack - 0x1540 | stack - 0x2180
  let mut v15: i64; // tmp_ldxn | x8
  let mut v16: *mut (); // x0 | x20
  let mut v17: *mut i64; // x0 | x19
  let mut v18: i64; // tmp_ldxn | x26 | x8
  let mut v19: u64; // x21
  let mut v20: *mut (); // x22
  let mut v21: *mut i64; // x22
  let mut v22: u64; // x23
  let mut v23: u64; // x23 | x24
  let mut v24: *mut i64; // x25
  let mut v25: u64; // stack - 0x2270
  let mut v26: u64; // stack - 0x2268
  let mut v27: u64; // stack - 0x2260
  let mut v28: u64; // stack - 0x2258
  let mut v29: u64; // stack - 0x2250
  let mut v30: u64; // stack - 0x2248
  let mut v31: u64; // stack - 0x2240
  let mut v32: u64; // stack - 0x2238
  let mut v33: [u8; 16]; // stack - 0x2230
  let mut v34: [u8; 16]; // stack - 0x2220
  let mut v35: u64; // d1 | stack - 0x21f0 | stack - 0x2270
  let mut v36: u64; // q1 | stack - 0x21e8 | stack - 0x2268
  let mut v37: u64; // d0 | stack - 0x21e0 | stack - 0x2260
  let mut v38: u64; // q0 | stack - 0x21d8 | stack - 0x2258
  let mut v39: u64; // d1 | stack - 0x21d0 | stack - 0x2250
  let mut v40: u64; // q1 | stack - 0x21c8 | stack - 0x2248
  let mut v41: u64; // d0 | stack - 0x21c0 | stack - 0x2240
  let mut v42: u64; // q0 | stack - 0x21b8 | stack - 0x2238
  let mut v43: [u8; 16]; // q1 | stack - 0x21b0 | stack - 0x2230
  let mut v44: [u8; 16]; // q0 | stack - 0x21a0 | stack - 0x2220
  let mut v45: [u8; 3]; // stack - 0x2183
  let mut v46: [u8; 5]; // stack - 0x2180
  let mut v47: [u8; 3]; // stack - 0x217b
  let mut v48: [u8; 5]; // stack - 0x2178
  let mut v49: [u8; 3]; // stack - 0x2173
  let mut v50: i64; // stack - 0x1530 | stack - 0x2170 | x8
  let mut v51: u64; // stack - 0x2060
  let mut v52: u64; // d1 | stack - 0x1b44 | stack - 0x21f0
  let mut v53: u64; // q1 | stack - 0x1b3c | stack - 0x21e8
  let mut v54: u64; // d0 | stack - 0x1b14 | stack - 0x21e0
  let mut v55: u64; // q0 | stack - 0x1b0c | stack - 0x21d8
  let mut v56: u64; // d1 | stack - 0x1904 | stack - 0x21d0
  let mut v57: u64; // q1 | stack - 0x18fc | stack - 0x21c8
  let mut v58: u64; // d0 | stack - 0x18f4 | stack - 0x21c0
  let mut v59: u64; // q0 | stack - 0x18ec | stack - 0x21b8
  let mut v60: [u8; 16]; // q1 | stack - 0x18a4 | stack - 0x21b0
  let mut v61: [u8; 16]; // q0 | stack - 0x1894 | stack - 0x21a0
  let mut v62: i64; // d0 | d1 | stack - 0x1558 | stack - 0x1860
  let mut v63: i64; // q0 | q1 | stack - 0x1550 | stack - 0x1858
  let mut v64: i64; // stack - 0x1548 | stack - 0x1850 | x8
  let mut v65: u64; // q0 | stack - 0x1838 | stack - 0xbf4
  let mut v66: i64; // d0 | stack - 0x1520 | stack - 0x15a0 | stack - 0xc0c
  let mut v67: i64; // q0 | stack - 0x1518 | stack - 0x1598 | stack - 0xc04
  let mut v68: i64; // d1 | stack - 0x1510 | stack - 0x1590
  let mut v69: i64; // q1 | stack - 0x1508 | stack - 0x1588
  let mut v70: i64; // d0 | stack - 0x1500 | stack - 0x1580
  let mut v71: i64; // q0 | stack - 0x14f8 | stack - 0x1578
  let mut v72: i64; // d1 | stack - 0x14f0 | stack - 0x1570
  let mut v73: i64; // q1 | stack - 0x14e8 | stack - 0x1568
  let mut v74: i64; // q0 | stack - 0x1550
  let mut v75: i64; // stack - 0x1548 | x8
  let mut v76: i64; // q0 | stack - 0x1538 | stack - 0x2178
  let mut v77: i64; // stack - 0x1530 | x8
  let mut v78: i64; // d0 | stack - 0x1520
  let mut v79: i64; // q0 | stack - 0x1518
  let mut v80: i64; // d1 | stack - 0x1510
  let mut v81: i64; // q1 | stack - 0x1508
  let mut v82: i64; // d0 | stack - 0x1500
  let mut v83: i64; // q0 | stack - 0x14f8
  let mut v84: i64; // d1 | stack - 0x14f0
  let mut v85: i64; // q1 | stack - 0x14e8
  let mut v86: i64; // q0 | stack - 0x14d8
  let mut v87: u32; // stack - 0x14d0 | w8
  let mut v88: u64; // d0 | stack - 0x14cc | stack - 0x930
  let mut v89: u64; // q0 | stack - 0x14c4 | stack - 0x928
  let mut v90: u64; // d0 | stack - 0x14bc | stack - 0x920
  let mut v91: u64; // q0 | stack - 0x14b4 | stack - 0x918
  let mut v92: u64; // d0 | stack - 0x14ac | stack - 0x910
  let mut v93: u64; // q0 | stack - 0x14a4 | stack - 0x908
  let mut v94: u64; // d0 | stack - 0x149c | stack - 0x900
  let mut v95: u64; // q0 | stack - 0x1494 | stack - 0x8f8
  let mut v96: u64; // d0 | stack - 0x148c | stack - 0x8f0
  let mut v97: u64; // q0 | stack - 0x1484 | stack - 0x8e8
  let mut v98: u64; // d0 | stack - 0x147c | stack - 0x8e0
  let mut v99: u64; // q0 | stack - 0x1474 | stack - 0x8d8
  let mut v100: u64; // d0 | stack - 0x146c | stack - 0x8d0
  let mut v101: u64; // q0 | stack - 0x1464 | stack - 0x8c8
  let mut v102: u64; // d0 | stack - 0x145c | stack - 0x8c0
  let mut v103: u64; // q0 | stack - 0x1454 | stack - 0x8b8
  let mut v104: u64; // d0 | stack - 0x144c | stack - 0x8b0
  let mut v105: u64; // q0 | stack - 0x1444 | stack - 0x8a8
  let mut v106: u64; // d0 | stack - 0x143c | stack - 0x8a0
  let mut v107: u64; // q0 | stack - 0x1434 | stack - 0x898
  let mut v108: u64; // d0 | stack - 0x142c | stack - 0x890
  let mut v109: u64; // q0 | stack - 0x1424 | stack - 0x888
  let mut v110: u64; // d0 | stack - 0x141c | stack - 0x880
  let mut v111: u64; // q0 | stack - 0x1414 | stack - 0x878
  let mut v112: u64; // d0 | stack - 0x140c | stack - 0x870
  let mut v113: u64; // q0 | stack - 0x1404 | stack - 0x868
  let mut v114: u64; // d0 | stack - 0x13fc | stack - 0x860
  let mut v115: u64; // q0 | stack - 0x13f4 | stack - 0x858
  let mut v116: u64; // d0 | stack - 0x13ec | stack - 0x850
  let mut v117: u64; // q0 | stack - 0x13e4 | stack - 0x848
  let mut v118: u64; // d0 | stack - 0x13dc | stack - 0x840
  let mut v119: u64; // q0 | stack - 0x13d4 | stack - 0x838
  let mut v120: u64; // d0 | stack - 0x13cc | stack - 0x830
  let mut v121: u64; // q0 | stack - 0x13c4 | stack - 0x828
  let mut v122: u64; // d0 | stack - 0x13bc | stack - 0x820
  let mut v123: u64; // q0 | stack - 0x13b4 | stack - 0x818
  let mut v124: u64; // d0 | stack - 0x13ac | stack - 0x810
  let mut v125: u64; // q0 | stack - 0x13a4 | stack - 0x808
  let mut v126: u64; // d0 | stack - 0x139c | stack - 0x800
  let mut v127: u64; // q0 | stack - 0x1394 | stack - 0x7f8
  let mut v128: u64; // d0 | stack - 0x138c | stack - 0x7f0
  let mut v129: u64; // q0 | stack - 0x1384 | stack - 0x7e8
  let mut v130: u64; // d0 | stack - 0x137c | stack - 0x7e0
  let mut v131: u64; // q0 | stack - 0x1374 | stack - 0x7d8
  let mut v132: u64; // d0 | stack - 0x136c | stack - 0x7d0
  let mut v133: u64; // q0 | stack - 0x1364 | stack - 0x7c8
  let mut v134: u64; // d0 | stack - 0x135c | stack - 0x7c0
  let mut v135: u64; // q0 | stack - 0x1354 | stack - 0x7b8
  let mut v136: u64; // d0 | stack - 0x134c | stack - 0x7b0
  let mut v137: u64; // q0 | stack - 0x1344 | stack - 0x7a8
  let mut v138: u64; // d0 | stack - 0x133c | stack - 0x7a0
  let mut v139: u64; // q0 | stack - 0x1334 | stack - 0x798
  let mut v140: u64; // d0 | stack - 0x132c | stack - 0x790
  let mut v141: u64; // q0 | stack - 0x1324 | stack - 0x788
  let mut v142: u64; // d0 | stack - 0x131c | stack - 0x780
  let mut v143: u64; // q0 | stack - 0x1314 | stack - 0x778
  let mut v144: u64; // d0 | stack - 0x130c | stack - 0x770
  let mut v145: u64; // q0 | stack - 0x1304 | stack - 0x768
  let mut v146: u64; // d0 | stack - 0x12fc | stack - 0x760
  let mut v147: u64; // q0 | stack - 0x12f4 | stack - 0x758
  let mut v148: u64; // d0 | stack - 0x12ec | stack - 0x750
  let mut v149: u64; // q0 | stack - 0x12e4 | stack - 0x748
  let mut v150: u64; // d0 | stack - 0x12dc | stack - 0x740
  let mut v151: u64; // q0 | stack - 0x12d4 | stack - 0x738
  let mut v152: u64; // d0 | stack - 0x12cc | stack - 0x730
  let mut v153: u64; // q0 | stack - 0x12c4 | stack - 0x728
  let mut v154: u64; // d0 | stack - 0x12bc | stack - 0x720
  let mut v155: u64; // q0 | stack - 0x12b4 | stack - 0x718
  let mut v156: u64; // d0 | stack - 0x12ac | stack - 0x710
  let mut v157: u64; // q0 | stack - 0x12a4 | stack - 0x708
  let mut v158: u64; // d0 | stack - 0x129c | stack - 0x700
  let mut v159: u64; // q0 | stack - 0x1294 | stack - 0x6f8
  let mut v160: u64; // d0 | stack - 0x128c | stack - 0x6f0
  let mut v161: u64; // q0 | stack - 0x1284 | stack - 0x6e8
  let mut v162: u64; // d0 | stack - 0x127c | stack - 0x6e0
  let mut v163: u64; // q0 | stack - 0x1274 | stack - 0x6d8
  let mut v164: u64; // d0 | stack - 0x126c | stack - 0x6d0
  let mut v165: u64; // q0 | stack - 0x1264 | stack - 0x6c8
  let mut v166: u64; // d0 | stack - 0x125c | stack - 0x6c0
  let mut v167: u64; // q0 | stack - 0x1254 | stack - 0x6b8
  let mut v168: u64; // d0 | stack - 0x124c | stack - 0x6b0
  let mut v169: u64; // q0 | stack - 0x1244 | stack - 0x6a8
  let mut v170: u64; // d0 | stack - 0x123c | stack - 0x6a0
  let mut v171: u64; // q0 | stack - 0x1234 | stack - 0x698
  let mut v172: u64; // d0 | stack - 0x122c | stack - 0x690
  let mut v173: u64; // q0 | stack - 0x1224 | stack - 0x688
  let mut v174: u64; // d0 | stack - 0x121c | stack - 0x680
  let mut v175: u64; // q0 | stack - 0x1214 | stack - 0x678
  let mut v176: u64; // d0 | stack - 0x120c | stack - 0x670
  let mut v177: u64; // q0 | stack - 0x1204 | stack - 0x668
  let mut v178: u64; // d0 | stack - 0x11fc | stack - 0x660
  let mut v179: u64; // q0 | stack - 0x11f4 | stack - 0x658
  let mut v180: u64; // d0 | stack - 0x11ec | stack - 0x650
  let mut v181: u64; // q0 | stack - 0x11e4 | stack - 0x648
  let mut v182: u64; // d0 | stack - 0x11dc | stack - 0x640
  let mut v183: u64; // q0 | stack - 0x11d4 | stack - 0x638
  let mut v184: u64; // d0 | stack - 0x11cc | stack - 0x630
  let mut v185: u64; // q0 | stack - 0x11c4 | stack - 0x628
  let mut v186: u64; // d0 | stack - 0x11bc | stack - 0x620
  let mut v187: u64; // q0 | stack - 0x11b4 | stack - 0x618
  let mut v188: u64; // d0 | stack - 0x11ac | stack - 0x610
  let mut v189: u64; // q0 | stack - 0x11a4 | stack - 0x608
  let mut v190: u64; // d0 | stack - 0x119c | stack - 0x600
  let mut v191: u64; // q0 | stack - 0x1194 | stack - 0x5f8
  let mut v192: u64; // d0 | stack - 0x118c | stack - 0x5f0
  let mut v193: u64; // q0 | stack - 0x1184 | stack - 0x5e8
  let mut v194: u64; // d0 | stack - 0x117c | stack - 0x5e0
  let mut v195: u64; // q0 | stack - 0x1174 | stack - 0x5d8
  let mut v196: u64; // d0 | stack - 0x116c | stack - 0x5d0
  let mut v197: u64; // q0 | stack - 0x1164 | stack - 0x5c8
  let mut v198: u64; // d0 | stack - 0x115c | stack - 0x5c0
  let mut v199: u64; // q0 | stack - 0x1154 | stack - 0x5b8
  let mut v200: u64; // d0 | stack - 0x114c | stack - 0x5b0
  let mut v201: u64; // q0 | stack - 0x1144 | stack - 0x5a8
  let mut v202: u64; // d0 | stack - 0x113c | stack - 0x5a0
  let mut v203: u64; // q0 | stack - 0x1134 | stack - 0x598
  let mut v204: u64; // d0 | stack - 0x112c | stack - 0x590
  let mut v205: u64; // q0 | stack - 0x1124 | stack - 0x588
  let mut v206: u64; // d0 | stack - 0x111c | stack - 0x580
  let mut v207: u64; // q0 | stack - 0x1114 | stack - 0x578
  let mut v208: u64; // d0 | stack - 0x110c | stack - 0x570
  let mut v209: u64; // q0 | stack - 0x1104 | stack - 0x568
  let mut v210: u64; // d0 | stack - 0x10fc | stack - 0x560
  let mut v211: u64; // q0 | stack - 0x10f4 | stack - 0x558
  let mut v212: u64; // d0 | stack - 0x10ec | stack - 0x550
  let mut v213: u64; // q0 | stack - 0x10e4 | stack - 0x548
  let mut v214: u64; // d0 | stack - 0x10dc | stack - 0x540
  let mut v215: u64; // q0 | stack - 0x10d4 | stack - 0x538
  let mut v216: u64; // d0 | stack - 0x10cc | stack - 0x530
  let mut v217: u64; // q0 | stack - 0x10c4 | stack - 0x528
  let mut v218: u64; // d0 | stack - 0x10bc | stack - 0x520
  let mut v219: u64; // q0 | stack - 0x10b4 | stack - 0x518
  let mut v220: u64; // d0 | stack - 0x10ac | stack - 0x510
  let mut v221: u64; // q0 | stack - 0x10a4 | stack - 0x508
  let mut v222: u64; // d0 | stack - 0x109c | stack - 0x500
  let mut v223: u64; // q0 | stack - 0x1094 | stack - 0x4f8
  let mut v224: u64; // d0 | stack - 0x108c | stack - 0x4f0
  let mut v225: u64; // q0 | stack - 0x1084 | stack - 0x4e8
  let mut v226: u64; // d0 | stack - 0x107c | stack - 0x4e0
  let mut v227: u64; // q0 | stack - 0x1074 | stack - 0x4d8
  let mut v228: u64; // d0 | stack - 0x106c | stack - 0x4d0
  let mut v229: u32; // stack - 0x1064
  let mut v230: u32; // stack - 0x1060
  let mut v231: u32; // stack - 0x105c
  let mut v232: u32; // stack - 0x1058
  let mut v233: u64; // q0 | stack - 0x1054 | stack - 0x4b8
  let mut v234: u64; // d0 | stack - 0x104c | stack - 0x4b0
  let mut v235: u64; // q0 | stack - 0x1044 | stack - 0x4a8
  let mut v236: u64; // d0 | stack - 0x103c | stack - 0x4a0
  let mut v237: u64; // q0 | stack - 0x1034 | stack - 0x498
  let mut v238: u64; // d0 | stack - 0x102c | stack - 0x490
  let mut v239: u64; // q0 | stack - 0x1024 | stack - 0x488
  let mut v240: u64; // d0 | stack - 0x101c | stack - 0x480
  let mut v241: u64; // q0 | stack - 0x1014 | stack - 0x478
  let mut v242: u64; // d0 | stack - 0x100c | stack - 0x470
  let mut v243: u64; // q0 | stack - 0x1004 | stack - 0x468
  let mut v244: u64; // d0 | stack - 0x460 | stack - 0xffc
  let mut v245: u64; // q0 | stack - 0x458 | stack - 0xff4
  let mut v246: u64; // d0 | stack - 0x450 | stack - 0xfec
  let mut v247: u64; // q0 | stack - 0x448 | stack - 0xfe4
  let mut v248: u64; // d0 | stack - 0x440 | stack - 0xfdc
  let mut v249: u64; // q0 | stack - 0x438 | stack - 0xfd4
  let mut v250: u64; // d0 | stack - 0x430 | stack - 0xfcc
  let mut v251: u64; // q0 | stack - 0x428 | stack - 0xfc4
  let mut v252: u64; // d0 | stack - 0x420 | stack - 0xfbc
  let mut v253: u64; // q0 | stack - 0x418 | stack - 0xfb4
  let mut v254: u64; // d0 | stack - 0x410 | stack - 0xfac
  let mut v255: u64; // q0 | stack - 0x408 | stack - 0xfa4
  let mut v256: u64; // d0 | stack - 0x400 | stack - 0xf9c
  let mut v257: u64; // q0 | stack - 0x3f8 | stack - 0xf94
  let mut v258: u64; // d0 | stack - 0x3f0 | stack - 0xf8c
  let mut v259: u64; // q0 | stack - 0x3e8 | stack - 0xf84
  let mut v260: u64; // d0 | stack - 0x3e0 | stack - 0xf7c
  let mut v261: u64; // q0 | stack - 0x3d8 | stack - 0xf74
  let mut v262: u64; // d0 | stack - 0x3d0 | stack - 0xf6c
  let mut v263: u64; // q0 | stack - 0x3c8 | stack - 0xf64
  let mut v264: u64; // d0 | stack - 0x3c0 | stack - 0xf5c
  let mut v265: u64; // q0 | stack - 0x3b8 | stack - 0xf54
  let mut v266: u64; // d0 | stack - 0x3b0 | stack - 0xf4c
  let mut v267: u64; // q0 | stack - 0x3a8 | stack - 0xf44
  let mut v268: u64; // d0 | stack - 0x3a0 | stack - 0xf3c
  let mut v269: u64; // q0 | stack - 0x398 | stack - 0xf34
  let mut v270: u64; // d0 | stack - 0x390 | stack - 0xf2c
  let mut v271: u64; // q0 | stack - 0x388 | stack - 0xf24
  let mut v272: u64; // d0 | stack - 0x380 | stack - 0xf1c
  let mut v273: u64; // q0 | stack - 0x378 | stack - 0xf14
  let mut v274: u64; // d0 | stack - 0x370 | stack - 0xf0c
  let mut v275: u64; // q0 | stack - 0x368 | stack - 0xf04
  let mut v276: u64; // d0 | stack - 0x360 | stack - 0xefc
  let mut v277: u64; // q0 | stack - 0x358 | stack - 0xef4
  let mut v278: u64; // d0 | stack - 0x350 | stack - 0xeec
  let mut v279: u64; // q0 | stack - 0x348 | stack - 0xee4
  let mut v280: u64; // d0 | stack - 0x340 | stack - 0xedc
  let mut v281: u64; // q0 | stack - 0x338 | stack - 0xed4
  let mut v282: u64; // d0 | stack - 0x330 | stack - 0xecc
  let mut v283: u64; // q0 | stack - 0x328 | stack - 0xec4
  let mut v284: u64; // d0 | stack - 0x320 | stack - 0xebc
  let mut v285: u64; // q0 | stack - 0x318 | stack - 0xeb4
  let mut v286: u64; // d0 | stack - 0x310 | stack - 0xeac
  let mut v287: u64; // q0 | stack - 0x308 | stack - 0xea4
  let mut v288: u64; // d0 | stack - 0x300 | stack - 0xe9c
  let mut v289: u64; // q0 | stack - 0x2f8 | stack - 0xe94
  let mut v290: u64; // d0 | stack - 0x2f0 | stack - 0xe8c
  let mut v291: u64; // q0 | stack - 0x2e8 | stack - 0xe84
  let mut v292: u64; // d0 | stack - 0x2e0 | stack - 0xe7c
  let mut v293: u64; // q0 | stack - 0x2d8 | stack - 0xe74
  let mut v294: u64; // d0 | stack - 0x2d0 | stack - 0xe6c
  let mut v295: u64; // q0 | stack - 0x2c8 | stack - 0xe64
  let mut v296: u64; // d0 | stack - 0x2c0 | stack - 0xe5c
  let mut v297: u64; // q0 | stack - 0x2b8 | stack - 0xe54
  let mut v298: u64; // d0 | stack - 0x2b0 | stack - 0xe4c
  let mut v299: u64; // q0 | stack - 0x2a8 | stack - 0xe44
  let mut v300: u64; // d0 | stack - 0x2a0 | stack - 0xe3c
  let mut v301: u64; // q0 | stack - 0x298 | stack - 0xe34
  let mut v302: u64; // d0 | stack - 0x290 | stack - 0xe2c
  let mut v303: u64; // q0 | stack - 0x288 | stack - 0xe24
  let mut v304: u64; // d0 | stack - 0x280 | stack - 0xe1c
  let mut v305: u64; // q0 | stack - 0x278 | stack - 0xe14
  let mut v306: u64; // d0 | stack - 0x270 | stack - 0xe0c
  let mut v307: u64; // q0 | stack - 0x268 | stack - 0xe04
  let mut v308: u64; // d0 | stack - 0x260 | stack - 0xdfc
  let mut v309: u64; // q0 | stack - 0x258 | stack - 0xdf4
  let mut v310: u64; // d0 | stack - 0x250 | stack - 0xdec
  let mut v311: u64; // q0 | stack - 0x248 | stack - 0xde4
  let mut v312: u64; // d0 | stack - 0x240 | stack - 0xddc
  let mut v313: u64; // q0 | stack - 0x238 | stack - 0xdd4
  let mut v314: u64; // d0 | stack - 0x230 | stack - 0xdcc
  let mut v315: u64; // q0 | stack - 0x228 | stack - 0xdc4
  let mut v316: u64; // d0 | stack - 0x220 | stack - 0xdbc
  let mut v317: u64; // q0 | stack - 0x218 | stack - 0xdb4
  let mut v318: u64; // d0 | stack - 0x210 | stack - 0xdac
  let mut v319: u64; // q0 | stack - 0x208 | stack - 0xda4
  let mut v320: u64; // d0 | stack - 0x200 | stack - 0xd9c
  let mut v321: u64; // q0 | stack - 0x1f8 | stack - 0xd94
  let mut v322: u64; // d0 | stack - 0x1f0 | stack - 0xd8c
  let mut v323: u64; // q0 | stack - 0x1e8 | stack - 0xd84
  let mut v324: u64; // d0 | stack - 0x1e0 | stack - 0xd7c
  let mut v325: u64; // q0 | stack - 0x1d8 | stack - 0xd74
  let mut v326: u64; // d0 | stack - 0x1d0 | stack - 0xd6c
  let mut v327: u64; // q0 | stack - 0x1c8 | stack - 0xd64
  let mut v328: u64; // d0 | stack - 0x1c0 | stack - 0xd5c
  let mut v329: u64; // q0 | stack - 0x1b8 | stack - 0xd54
  let mut v330: u64; // d0 | stack - 0x1b0 | stack - 0xd4c
  let mut v331: u64; // q0 | stack - 0x1a8 | stack - 0xd44
  let mut v332: u64; // d0 | stack - 0x1a0 | stack - 0xd3c
  let mut v333: u64; // q0 | stack - 0x198 | stack - 0xd34
  let mut v334: u64; // d0 | stack - 0x190 | stack - 0xd2c
  let mut v335: u64; // q0 | stack - 0x188 | stack - 0xd24
  let mut v336: u64; // d0 | stack - 0x180 | stack - 0xd1c
  let mut v337: u64; // q0 | stack - 0x178 | stack - 0xd14
  let mut v338: u64; // d0 | stack - 0x170 | stack - 0xd0c
  let mut v339: u64; // q0 | stack - 0x168 | stack - 0xd04
  let mut v340: u64; // d0 | stack - 0x160 | stack - 0xcfc
  let mut v341: u64; // q0 | stack - 0x158 | stack - 0xcf4
  let mut v342: u64; // d0 | stack - 0x150 | stack - 0xcec
  let mut v343: u64; // q0 | stack - 0x148 | stack - 0xce4
  let mut v344: u64; // d0 | stack - 0x140 | stack - 0xcdc
  let mut v345: u64; // q0 | stack - 0x138 | stack - 0xcd4
  let mut v346: u64; // d0 | stack - 0x130 | stack - 0xccc
  let mut v347: u64; // q0 | stack - 0x128 | stack - 0xcc4
  let mut v348: u64; // d0 | stack - 0x120 | stack - 0xcbc
  let mut v349: u64; // q0 | stack - 0x118 | stack - 0xcb4
  let mut v350: u64; // d1 | stack - 0x110 | stack - 0xcac
  let mut v351: u64; // q1 | stack - 0x108 | stack - 0xca4
  let mut v352: u64; // d0 | stack - 0x100 | stack - 0xc9c
  let mut v353: u64; // q0 | stack - 0xc94 | stack - 0xf8
  let mut v354: u64; // d1 | stack - 0xc8c | stack - 0xf0
  let mut v355: u64; // q1 | stack - 0xc84 | stack - 0xe8
  let mut v356: u64; // d0 | stack - 0xc7c | stack - 0xe0
  let mut v357: u64; // q0 | stack - 0xc74 | stack - 0xd8
  let mut v358: u64; // d1 | stack - 0xc6c | stack - 0xd0
  let mut v359: u64; // q1 | stack - 0xc64 | stack - 0xc8
  let mut v360: u64; // d0 | stack - 0xc0 | stack - 0xc5c
  let mut v361: u64; // q0 | stack - 0xb8 | stack - 0xc54
  let mut v362: u64; // d1 | stack - 0xb0 | stack - 0xc4c
  let mut v363: u64; // q1 | stack - 0xa8 | stack - 0xc44
  let mut v364: u64; // d0 | stack - 0xa0 | stack - 0xc3c
  let mut v365: u64; // q0 | stack - 0x98 | stack - 0xc34
  let mut v366: u64; // d1 | stack - 0x90 | stack - 0xc2c
  let mut v367: u64; // q1 | stack - 0x88 | stack - 0xc24
  let mut v368: u64; // d0 | stack - 0x80 | stack - 0xc1c
  let mut v369: u64; // q0 | stack - 0x78 | stack - 0xc14
  let mut v370: i64; // d0 | stack - 0x15a0 | stack - 0xc0c
  let mut v371: i64; // q0 | stack - 0x1598 | stack - 0xc04
  let mut v372: u64; // d0 | stack - 0x1840 | stack - 0xbfc
  let mut v373: u64; // q0 | stack - 0x1838 | stack - 0xbf4
  let mut v374: u64; // d0 | stack - 0xbd0 | stack - 0xbec
  let mut v375: u64; // q0 | stack - 0xbc8 | stack - 0xbe4
  let mut v376: u64; // q0 | stack - 0xbc8 | stack - 0xbe4
  let mut v377: u64; // d0 | stack - 0x14cc | stack - 0x930
  let mut v378: u64; // q0 | stack - 0x14c4 | stack - 0x928
  let mut v379: u64; // d0 | stack - 0x14bc | stack - 0x920
  let mut v380: u64; // q0 | stack - 0x14b4 | stack - 0x918
  let mut v381: u64; // d0 | stack - 0x14ac | stack - 0x910
  let mut v382: u64; // q0 | stack - 0x14a4 | stack - 0x908
  let mut v383: u64; // d0 | stack - 0x149c | stack - 0x900
  let mut v384: u64; // q0 | stack - 0x1494 | stack - 0x8f8
  let mut v385: u64; // d0 | stack - 0x148c | stack - 0x8f0
  let mut v386: u64; // q0 | stack - 0x1484 | stack - 0x8e8
  let mut v387: u64; // d0 | stack - 0x147c | stack - 0x8e0
  let mut v388: u64; // q0 | stack - 0x1474 | stack - 0x8d8
  let mut v389: u64; // d0 | stack - 0x146c | stack - 0x8d0
  let mut v390: u64; // q0 | stack - 0x1464 | stack - 0x8c8
  let mut v391: u64; // d0 | stack - 0x145c | stack - 0x8c0
  let mut v392: u64; // q0 | stack - 0x1454 | stack - 0x8b8
  let mut v393: u64; // d0 | stack - 0x144c | stack - 0x8b0
  let mut v394: u64; // q0 | stack - 0x1444 | stack - 0x8a8
  let mut v395: u64; // d0 | stack - 0x143c | stack - 0x8a0
  let mut v396: u64; // q0 | stack - 0x1434 | stack - 0x898
  let mut v397: u64; // d0 | stack - 0x142c | stack - 0x890
  let mut v398: u64; // q0 | stack - 0x1424 | stack - 0x888
  let mut v399: u64; // d0 | stack - 0x141c | stack - 0x880
  let mut v400: u64; // q0 | stack - 0x1414 | stack - 0x878
  let mut v401: u64; // d0 | stack - 0x140c | stack - 0x870
  let mut v402: u64; // q0 | stack - 0x1404 | stack - 0x868
  let mut v403: u64; // d0 | stack - 0x13fc | stack - 0x860
  let mut v404: u64; // q0 | stack - 0x13f4 | stack - 0x858
  let mut v405: u64; // d0 | stack - 0x13ec | stack - 0x850
  let mut v406: u64; // q0 | stack - 0x13e4 | stack - 0x848
  let mut v407: u64; // d0 | stack - 0x13dc | stack - 0x840
  let mut v408: u64; // q0 | stack - 0x13d4 | stack - 0x838
  let mut v409: u64; // d0 | stack - 0x13cc | stack - 0x830
  let mut v410: u64; // q0 | stack - 0x13c4 | stack - 0x828
  let mut v411: u64; // d0 | stack - 0x13bc | stack - 0x820
  let mut v412: u64; // q0 | stack - 0x13b4 | stack - 0x818
  let mut v413: u64; // d0 | stack - 0x13ac | stack - 0x810
  let mut v414: u64; // q0 | stack - 0x13a4 | stack - 0x808
  let mut v415: u64; // d0 | stack - 0x139c | stack - 0x800
  let mut v416: u64; // q0 | stack - 0x1394 | stack - 0x7f8
  let mut v417: u64; // d0 | stack - 0x138c | stack - 0x7f0
  let mut v418: u64; // q0 | stack - 0x1384 | stack - 0x7e8
  let mut v419: u64; // d0 | stack - 0x137c | stack - 0x7e0
  let mut v420: u64; // q0 | stack - 0x1374 | stack - 0x7d8
  let mut v421: u64; // d0 | stack - 0x136c | stack - 0x7d0
  let mut v422: u64; // q0 | stack - 0x1364 | stack - 0x7c8
  let mut v423: u64; // d0 | stack - 0x135c | stack - 0x7c0
  let mut v424: u64; // q0 | stack - 0x1354 | stack - 0x7b8
  let mut v425: u64; // d0 | stack - 0x134c | stack - 0x7b0
  let mut v426: u64; // q0 | stack - 0x1344 | stack - 0x7a8
  let mut v427: u64; // d0 | stack - 0x133c | stack - 0x7a0
  let mut v428: u64; // q0 | stack - 0x1334 | stack - 0x798
  let mut v429: u64; // d0 | stack - 0x132c | stack - 0x790
  let mut v430: u64; // q0 | stack - 0x1324 | stack - 0x788
  let mut v431: u64; // d0 | stack - 0x131c | stack - 0x780
  let mut v432: u64; // q0 | stack - 0x1314 | stack - 0x778
  let mut v433: u64; // d0 | stack - 0x130c | stack - 0x770
  let mut v434: u64; // q0 | stack - 0x1304 | stack - 0x768
  let mut v435: u64; // d0 | stack - 0x12fc | stack - 0x760
  let mut v436: u64; // q0 | stack - 0x12f4 | stack - 0x758
  let mut v437: u64; // d0 | stack - 0x12ec | stack - 0x750
  let mut v438: u64; // q0 | stack - 0x12e4 | stack - 0x748
  let mut v439: u64; // d0 | stack - 0x12dc | stack - 0x740
  let mut v440: u64; // q0 | stack - 0x12d4 | stack - 0x738
  let mut v441: u64; // d0 | stack - 0x12cc | stack - 0x730
  let mut v442: u64; // q0 | stack - 0x12c4 | stack - 0x728
  let mut v443: u64; // d0 | stack - 0x12bc | stack - 0x720
  let mut v444: u64; // q0 | stack - 0x12b4 | stack - 0x718
  let mut v445: u64; // d0 | stack - 0x12ac | stack - 0x710
  let mut v446: u64; // q0 | stack - 0x12a4 | stack - 0x708
  let mut v447: u64; // d0 | stack - 0x129c | stack - 0x700
  let mut v448: u64; // q0 | stack - 0x1294 | stack - 0x6f8
  let mut v449: u64; // d0 | stack - 0x128c | stack - 0x6f0
  let mut v450: u64; // q0 | stack - 0x1284 | stack - 0x6e8
  let mut v451: u64; // d0 | stack - 0x127c | stack - 0x6e0
  let mut v452: u64; // q0 | stack - 0x1274 | stack - 0x6d8
  let mut v453: u64; // d0 | stack - 0x126c | stack - 0x6d0
  let mut v454: u64; // q0 | stack - 0x1264 | stack - 0x6c8
  let mut v455: u64; // d0 | stack - 0x125c | stack - 0x6c0
  let mut v456: u64; // q0 | stack - 0x1254 | stack - 0x6b8
  let mut v457: u64; // d0 | stack - 0x124c | stack - 0x6b0
  let mut v458: u64; // q0 | stack - 0x1244 | stack - 0x6a8
  let mut v459: u64; // d0 | stack - 0x123c | stack - 0x6a0
  let mut v460: u64; // q0 | stack - 0x1234 | stack - 0x698
  let mut v461: u64; // d0 | stack - 0x122c | stack - 0x690
  let mut v462: u64; // q0 | stack - 0x1224 | stack - 0x688
  let mut v463: u64; // d0 | stack - 0x121c | stack - 0x680
  let mut v464: u64; // q0 | stack - 0x1214 | stack - 0x678
  let mut v465: u64; // d0 | stack - 0x120c | stack - 0x670
  let mut v466: u64; // q0 | stack - 0x1204 | stack - 0x668
  let mut v467: u64; // d0 | stack - 0x11fc | stack - 0x660
  let mut v468: u64; // q0 | stack - 0x11f4 | stack - 0x658
  let mut v469: u64; // d0 | stack - 0x11ec | stack - 0x650
  let mut v470: u64; // q0 | stack - 0x11e4 | stack - 0x648
  let mut v471: u64; // d0 | stack - 0x11dc | stack - 0x640
  let mut v472: u64; // q0 | stack - 0x11d4 | stack - 0x638
  let mut v473: u64; // d0 | stack - 0x11cc | stack - 0x630
  let mut v474: u64; // q0 | stack - 0x11c4 | stack - 0x628
  let mut v475: u64; // d0 | stack - 0x11bc | stack - 0x620
  let mut v476: u64; // q0 | stack - 0x11b4 | stack - 0x618
  let mut v477: u64; // d0 | stack - 0x11ac | stack - 0x610
  let mut v478: u64; // q0 | stack - 0x11a4 | stack - 0x608
  let mut v479: u64; // d0 | stack - 0x119c | stack - 0x600
  let mut v480: u64; // q0 | stack - 0x1194 | stack - 0x5f8
  let mut v481: u64; // d0 | stack - 0x118c | stack - 0x5f0
  let mut v482: u64; // q0 | stack - 0x1184 | stack - 0x5e8
  let mut v483: u64; // d0 | stack - 0x117c | stack - 0x5e0
  let mut v484: u64; // q0 | stack - 0x1174 | stack - 0x5d8
  let mut v485: u64; // d0 | stack - 0x116c | stack - 0x5d0
  let mut v486: u64; // q0 | stack - 0x1164 | stack - 0x5c8
  let mut v487: u64; // d0 | stack - 0x115c | stack - 0x5c0
  let mut v488: u64; // q0 | stack - 0x1154 | stack - 0x5b8
  let mut v489: u64; // d0 | stack - 0x114c | stack - 0x5b0
  let mut v490: u64; // q0 | stack - 0x1144 | stack - 0x5a8
  let mut v491: u64; // d0 | stack - 0x113c | stack - 0x5a0
  let mut v492: u64; // q0 | stack - 0x1134 | stack - 0x598
  let mut v493: u64; // d0 | stack - 0x112c | stack - 0x590
  let mut v494: u64; // q0 | stack - 0x1124 | stack - 0x588
  let mut v495: u64; // d0 | stack - 0x111c | stack - 0x580
  let mut v496: u64; // q0 | stack - 0x1114 | stack - 0x578
  let mut v497: u64; // d0 | stack - 0x110c | stack - 0x570
  let mut v498: u64; // q0 | stack - 0x1104 | stack - 0x568
  let mut v499: u64; // d0 | stack - 0x10fc | stack - 0x560
  let mut v500: u64; // q0 | stack - 0x10f4 | stack - 0x558
  let mut v501: u64; // d0 | stack - 0x10ec | stack - 0x550
  let mut v502: u64; // q0 | stack - 0x10e4 | stack - 0x548
  let mut v503: u64; // d0 | stack - 0x10dc | stack - 0x540
  let mut v504: u64; // q0 | stack - 0x10d4 | stack - 0x538
  let mut v505: u64; // d0 | stack - 0x10cc | stack - 0x530
  let mut v506: u64; // q0 | stack - 0x10c4 | stack - 0x528
  let mut v507: u64; // d0 | stack - 0x10bc | stack - 0x520
  let mut v508: u64; // q0 | stack - 0x10b4 | stack - 0x518
  let mut v509: u64; // d0 | stack - 0x10ac | stack - 0x510
  let mut v510: u64; // q0 | stack - 0x10a4 | stack - 0x508
  let mut v511: u64; // d0 | stack - 0x109c | stack - 0x500
  let mut v512: u64; // q0 | stack - 0x1094 | stack - 0x4f8
  let mut v513: u64; // d0 | stack - 0x108c | stack - 0x4f0
  let mut v514: u64; // q0 | stack - 0x1084 | stack - 0x4e8
  let mut v515: u64; // d0 | stack - 0x107c | stack - 0x4e0
  let mut v516: u64; // q0 | stack - 0x1074 | stack - 0x4d8
  let mut v517: u64; // d0 | stack - 0x106c | stack - 0x4d0
  let mut v518: u64; // q0 | stack - 0x1064 | stack - 0x4c8
  let mut v519: u64; // d0 | stack - 0x105c | stack - 0x4c0
  let mut v520: u64; // q0 | stack - 0x1054 | stack - 0x4b8
  let mut v521: u64; // d0 | stack - 0x104c | stack - 0x4b0
  let mut v522: u64; // q0 | stack - 0x1044 | stack - 0x4a8
  let mut v523: u64; // d0 | stack - 0x103c | stack - 0x4a0
  let mut v524: u64; // q0 | stack - 0x1034 | stack - 0x498
  let mut v525: u64; // d0 | stack - 0x102c | stack - 0x490
  let mut v526: u64; // q0 | stack - 0x1024 | stack - 0x488
  let mut v527: u64; // d0 | stack - 0x101c | stack - 0x480
  let mut v528: u64; // q0 | stack - 0x1014 | stack - 0x478
  let mut v529: u64; // d0 | stack - 0x100c | stack - 0x470
  let mut v530: u64; // q0 | stack - 0x1004 | stack - 0x468
  let mut v531: u64; // d0 | stack - 0x460 | stack - 0xffc
  let mut v532: u64; // q0 | stack - 0x458 | stack - 0xff4
  let mut v533: u64; // d0 | stack - 0x450 | stack - 0xfec
  let mut v534: u64; // q0 | stack - 0x448 | stack - 0xfe4
  let mut v535: u64; // d0 | stack - 0x440 | stack - 0xfdc
  let mut v536: u64; // q0 | stack - 0x438 | stack - 0xfd4
  let mut v537: u64; // d0 | stack - 0x430 | stack - 0xfcc
  let mut v538: u64; // q0 | stack - 0x428 | stack - 0xfc4
  let mut v539: u64; // d0 | stack - 0x420 | stack - 0xfbc
  let mut v540: u64; // q0 | stack - 0x418 | stack - 0xfb4
  let mut v541: u64; // d0 | stack - 0x410 | stack - 0xfac
  let mut v542: u64; // q0 | stack - 0x408 | stack - 0xfa4
  let mut v543: u64; // d0 | stack - 0x400 | stack - 0xf9c
  let mut v544: u64; // q0 | stack - 0x3f8 | stack - 0xf94
  let mut v545: u64; // d0 | stack - 0x3f0 | stack - 0xf8c
  let mut v546: u64; // q0 | stack - 0x3e8 | stack - 0xf84
  let mut v547: u64; // d0 | stack - 0x3e0 | stack - 0xf7c
  let mut v548: u64; // q0 | stack - 0x3d8 | stack - 0xf74
  let mut v549: u64; // d0 | stack - 0x3d0 | stack - 0xf6c
  let mut v550: u64; // q0 | stack - 0x3c8 | stack - 0xf64
  let mut v551: u64; // d0 | stack - 0x3c0 | stack - 0xf5c
  let mut v552: u64; // q0 | stack - 0x3b8 | stack - 0xf54
  let mut v553: u64; // d0 | stack - 0x3b0 | stack - 0xf4c
  let mut v554: u64; // q0 | stack - 0x3a8 | stack - 0xf44
  let mut v555: u64; // d0 | stack - 0x3a0 | stack - 0xf3c
  let mut v556: u64; // q0 | stack - 0x398 | stack - 0xf34
  let mut v557: u64; // d0 | stack - 0x390 | stack - 0xf2c
  let mut v558: u64; // q0 | stack - 0x388 | stack - 0xf24
  let mut v559: u64; // d0 | stack - 0x380 | stack - 0xf1c
  let mut v560: u64; // q0 | stack - 0x378 | stack - 0xf14
  let mut v561: u64; // d0 | stack - 0x370 | stack - 0xf0c
  let mut v562: u64; // q0 | stack - 0x368 | stack - 0xf04
  let mut v563: u64; // d0 | stack - 0x360 | stack - 0xefc
  let mut v564: u64; // q0 | stack - 0x358 | stack - 0xef4
  let mut v565: u64; // d0 | stack - 0x350 | stack - 0xeec
  let mut v566: u64; // q0 | stack - 0x348 | stack - 0xee4
  let mut v567: u64; // d0 | stack - 0x340 | stack - 0xedc
  let mut v568: u64; // q0 | stack - 0x338 | stack - 0xed4
  let mut v569: u64; // d0 | stack - 0x330 | stack - 0xecc
  let mut v570: u64; // q0 | stack - 0x328 | stack - 0xec4
  let mut v571: u64; // d0 | stack - 0x320 | stack - 0xebc
  let mut v572: u64; // q0 | stack - 0x318 | stack - 0xeb4
  let mut v573: u64; // d0 | stack - 0x310 | stack - 0xeac
  let mut v574: u64; // q0 | stack - 0x308 | stack - 0xea4
  let mut v575: u64; // d0 | stack - 0x300 | stack - 0xe9c
  let mut v576: u64; // q0 | stack - 0x2f8 | stack - 0xe94
  let mut v577: u64; // d0 | stack - 0x2f0 | stack - 0xe8c
  let mut v578: u64; // q0 | stack - 0x2e8 | stack - 0xe84
  let mut v579: u64; // d0 | stack - 0x2e0 | stack - 0xe7c
  let mut v580: u64; // q0 | stack - 0x2d8 | stack - 0xe74
  let mut v581: u64; // d0 | stack - 0x2d0 | stack - 0xe6c
  let mut v582: u64; // q0 | stack - 0x2c8 | stack - 0xe64
  let mut v583: u64; // d0 | stack - 0x2c0 | stack - 0xe5c
  let mut v584: u64; // q0 | stack - 0x2b8 | stack - 0xe54
  let mut v585: u64; // d0 | stack - 0x2b0 | stack - 0xe4c
  let mut v586: u64; // q0 | stack - 0x2a8 | stack - 0xe44
  let mut v587: u64; // d0 | stack - 0x2a0 | stack - 0xe3c
  let mut v588: u64; // q0 | stack - 0x298 | stack - 0xe34
  let mut v589: u64; // d0 | stack - 0x290 | stack - 0xe2c
  let mut v590: u64; // q0 | stack - 0x288 | stack - 0xe24
  let mut v591: u64; // d0 | stack - 0x280 | stack - 0xe1c
  let mut v592: u64; // q0 | stack - 0x278 | stack - 0xe14
  let mut v593: u64; // d0 | stack - 0x270 | stack - 0xe0c
  let mut v594: u64; // q0 | stack - 0x268 | stack - 0xe04
  let mut v595: u64; // d0 | stack - 0x260 | stack - 0xdfc
  let mut v596: u64; // q0 | stack - 0x258 | stack - 0xdf4
  let mut v597: u64; // d0 | stack - 0x250 | stack - 0xdec
  let mut v598: u64; // q0 | stack - 0x248 | stack - 0xde4
  let mut v599: u64; // d0 | stack - 0x240 | stack - 0xddc
  let mut v600: u64; // q0 | stack - 0x238 | stack - 0xdd4
  let mut v601: u64; // d0 | stack - 0x230 | stack - 0xdcc
  let mut v602: u64; // q0 | stack - 0x228 | stack - 0xdc4
  let mut v603: u64; // d0 | stack - 0x220 | stack - 0xdbc
  let mut v604: u64; // q0 | stack - 0x218 | stack - 0xdb4
  let mut v605: u64; // d0 | stack - 0x210 | stack - 0xdac
  let mut v606: u64; // q0 | stack - 0x208 | stack - 0xda4
  let mut v607: u64; // d0 | stack - 0x200 | stack - 0xd9c
  let mut v608: u64; // q0 | stack - 0x1f8 | stack - 0xd94
  let mut v609: u64; // d0 | stack - 0x1f0 | stack - 0xd8c
  let mut v610: u64; // q0 | stack - 0x1e8 | stack - 0xd84
  let mut v611: u64; // d0 | stack - 0x1e0 | stack - 0xd7c
  let mut v612: u64; // q0 | stack - 0x1d8 | stack - 0xd74
  let mut v613: u64; // d0 | stack - 0x1d0 | stack - 0xd6c
  let mut v614: u64; // q0 | stack - 0x1c8 | stack - 0xd64
  let mut v615: u64; // d0 | stack - 0x1c0 | stack - 0xd5c
  let mut v616: u64; // q0 | stack - 0x1b8 | stack - 0xd54
  let mut v617: u64; // d0 | stack - 0x1b0 | stack - 0xd4c
  let mut v618: u64; // q0 | stack - 0x1a8 | stack - 0xd44
  let mut v619: u64; // d0 | stack - 0x1a0 | stack - 0xd3c
  let mut v620: u64; // q0 | stack - 0x198 | stack - 0xd34
  let mut v621: u64; // d0 | stack - 0x190 | stack - 0xd2c
  let mut v622: u64; // q0 | stack - 0x188 | stack - 0xd24
  let mut v623: u64; // d0 | stack - 0x180 | stack - 0xd1c
  let mut v624: u64; // q0 | stack - 0x178 | stack - 0xd14
  let mut v625: u64; // d0 | stack - 0x170 | stack - 0xd0c
  let mut v626: u64; // q0 | stack - 0x168 | stack - 0xd04
  let mut v627: u64; // d0 | stack - 0x160 | stack - 0xcfc
  let mut v628: u64; // q0 | stack - 0x158 | stack - 0xcf4
  let mut v629: u64; // d0 | stack - 0x150 | stack - 0xcec
  let mut v630: u64; // q0 | stack - 0x148 | stack - 0xce4
  let mut v631: u64; // d0 | stack - 0x140 | stack - 0xcdc
  let mut v632: u64; // q0 | stack - 0x138 | stack - 0xcd4
  let mut v633: u64; // d0 | stack - 0x130 | stack - 0xccc
  let mut v634: u64; // q0 | stack - 0x128 | stack - 0xcc4
  let mut v635: u64; // d0 | stack - 0x120 | stack - 0xcbc
  let mut v636: u64; // q0 | stack - 0x118 | stack - 0xcb4
  let mut v637: u64; // d1 | stack - 0x110 | stack - 0xcac
  let mut v638: u64; // q1 | stack - 0x108 | stack - 0xca4
  let mut v639: u64; // d0 | stack - 0x100 | stack - 0xc9c
  let mut v640: u64; // q0 | stack - 0xc94 | stack - 0xf8
  let mut v641: u64; // d1 | stack - 0xc8c | stack - 0xf0
  let mut v642: u64; // q1 | stack - 0xc84 | stack - 0xe8
  let mut v643: u64; // d0 | stack - 0xc7c | stack - 0xe0
  let mut v644: u64; // q0 | stack - 0xc74 | stack - 0xd8
  let mut v645: u64; // d1 | stack - 0xc6c | stack - 0xd0
  let mut v646: u64; // q1 | stack - 0xc64 | stack - 0xc8
  let mut v647: u64; // d0 | stack - 0xc0 | stack - 0xc5c
  let mut v648: u64; // q0 | stack - 0xb8 | stack - 0xc54
  let mut v649: u64; // d1 | stack - 0xb0 | stack - 0xc4c
  let mut v650: u64; // q1 | stack - 0xa8 | stack - 0xc44
  let mut v651: u64; // d0 | stack - 0xa0 | stack - 0xc3c
  let mut v652: u64; // q0 | stack - 0x98 | stack - 0xc34
  let mut v653: u64; // d1 | stack - 0x90 | stack - 0xc2c
  let mut v654: u64; // q1 | stack - 0x88 | stack - 0xc24
  let mut v655: u64; // d0 | stack - 0x80 | stack - 0xc1c
  let mut v656: u64; // q0 | stack - 0x78 | stack - 0xc14
  
  v231 = 0;
  v230 = 0;
  v51 = 0;
  v1 = *(&mut a0[0x188] as *mut u8);
  v18 = v1 as u64 - 0x17;
  if v1 <= 0x17 {
    v18 = 0;
  }
  v13 = a0; // branch-flip
  if v18 != 0 {
    if v18 != 1 { // branch-flip
      __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override(&mut v7,a1,a0[0x189] + 0x10,a0[0x18a],a2);
      v35 = v25;
      v36 = v26;
      v37 = v27;
      v38 = v28;
      v39 = v29;
      v40 = v30;
      v41 = v31;
      v42 = v32;
      v43._0_16_ = v33._0_16_;
      v44._0_16_ = v34._0_16_;
    }
    else {
      __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override(&mut v7,a1,a0[0x189],a0[0x18a],a2);
      v35 = v25;
      v36 = v26;
      v37 = v27;
      v38 = v28;
      v39 = v29;
      v40 = v30;
      v41 = v31;
      v42 = v32;
      v43._0_16_ = v33._0_16_;
      v44._0_16_ = v34._0_16_;
    }
  }
  else {
    __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override(&mut v7,a1,a0 as i64 + 0xc41,v1,a2);
    v35 = v25;
    v36 = v26;
    v37 = v27;
    v38 = v28;
    v39 = v29;
    v40 = v30;
    v41 = v31;
    v42 = v32;
    v43._0_16_ = v33._0_16_;
    v44._0_16_ = v34._0_16_;
  }
  if v7 != 1 {
    return a0;
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut a0[2]);
  if *(&mut a0[0x188] as *mut u8) != 0x19 { // branch-flip
    v14 = a0[0x188];
    v76 = a0[0x189];
    v77 = a0[0x18a];
  }
  else {
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,&mut a0[0x188]);
  }
  v2 = *(&mut a0[0x18b] as *mut u8);
  v3 = *((a0 as i64 + 0xc3c) as *mut u8);
  v78 = a0[0xb];
  v79 = a0[0xc];
  v80 = a0[0xd];
  v81 = a0[0xe];
  v82 = a0[0xf];
  v83 = a0[0x10];
  v84 = a0[0x11];
  v85 = a0[0x12];
  v24 = a0[8] as *mut i64;
  v18 = *v24;
  *v24 = v18 + 1;
  if 0 <= v18 {
    v18 = a0[9];
    v88 = *((a0 as i64 + 0x34c) as *mut u64);
    v89 = *((a0 as i64 + 0x354) as *mut u64);
    v90 = *((a0 as i64 + 0x35c) as *mut u64);
    v91 = *((a0 as i64 + 0x364) as *mut u64);
    v92 = *((a0 as i64 + 0x36c) as *mut u64);
    v93 = *((a0 as i64 + 0x374) as *mut u64);
    v94 = *((a0 as i64 + 0x37c) as *mut u64);
    v95 = *((a0 as i64 + 900) as *mut u64);
    v96 = *((a0 as i64 + 0x38c) as *mut u64);
    v97 = *((a0 as i64 + 0x394) as *mut u64);
    v98 = *((a0 as i64 + 0x39c) as *mut u64);
    v99 = *((a0 as i64 + 0x3a4) as *mut u64);
    v100 = *((a0 as i64 + 0x3ac) as *mut u64);
    v101 = *((a0 as i64 + 0x3b4) as *mut u64);
    v102 = *((a0 as i64 + 0x3bc) as *mut u64);
    v103 = *((a0 as i64 + 0x3c4) as *mut u64);
    v104 = *((a0 as i64 + 0x3cc) as *mut u64);
    v105 = *((a0 as i64 + 0x3d4) as *mut u64);
    v106 = *((a0 as i64 + 0x3dc) as *mut u64);
    v107 = *((a0 as i64 + 0x3e4) as *mut u64);
    v108 = *((a0 as i64 + 0x3ec) as *mut u64);
    v109 = *((a0 as i64 + 0x3f4) as *mut u64);
    v110 = *((a0 as i64 + 0x3fc) as *mut u64);
    v111 = *((a0 as i64 + 0x404) as *mut u64);
    v112 = *((a0 as i64 + 0x40c) as *mut u64);
    v113 = *((a0 as i64 + 0x414) as *mut u64);
    v114 = *((a0 as i64 + 0x41c) as *mut u64);
    v115 = *((a0 as i64 + 0x424) as *mut u64);
    v116 = *((a0 as i64 + 0x42c) as *mut u64);
    v117 = *((a0 as i64 + 0x434) as *mut u64);
    v118 = *((a0 as i64 + 0x43c) as *mut u64);
    v119 = *((a0 as i64 + 0x444) as *mut u64);
    v120 = *((a0 as i64 + 0x44c) as *mut u64);
    v121 = *((a0 as i64 + 0x454) as *mut u64);
    v122 = *((a0 as i64 + 0x45c) as *mut u64);
    v123 = *((a0 as i64 + 0x464) as *mut u64);
    v124 = *((a0 as i64 + 0x46c) as *mut u64);
    v125 = *((a0 as i64 + 0x474) as *mut u64);
    v126 = *((a0 as i64 + 0x47c) as *mut u64);
    v127 = *((a0 as i64 + 0x484) as *mut u64);
    v128 = *((a0 as i64 + 0x48c) as *mut u64);
    v129 = *((a0 as i64 + 0x494) as *mut u64);
    v130 = *((a0 as i64 + 0x49c) as *mut u64);
    v131 = *((a0 as i64 + 0x4a4) as *mut u64);
    v132 = *((a0 as i64 + 0x4ac) as *mut u64);
    v133 = *((a0 as i64 + 0x4b4) as *mut u64);
    v134 = *((a0 as i64 + 0x4bc) as *mut u64);
    v135 = *((a0 as i64 + 0x4c4) as *mut u64);
    v136 = *((a0 as i64 + 0x4cc) as *mut u64);
    v137 = *((a0 as i64 + 0x4d4) as *mut u64);
    v138 = *((a0 as i64 + 0x4dc) as *mut u64);
    v139 = *((a0 as i64 + 0x4e4) as *mut u64);
    v140 = *((a0 as i64 + 0x4ec) as *mut u64);
    v141 = *((a0 as i64 + 0x4f4) as *mut u64);
    v142 = *((a0 as i64 + 0x4fc) as *mut u64);
    v143 = *((a0 as i64 + 0x504) as *mut u64);
    v144 = *((a0 as i64 + 0x50c) as *mut u64);
    v145 = *((a0 as i64 + 0x514) as *mut u64);
    v146 = *((a0 as i64 + 0x51c) as *mut u64);
    v147 = *((a0 as i64 + 0x524) as *mut u64);
    v148 = *((a0 as i64 + 0x52c) as *mut u64);
    v149 = *((a0 as i64 + 0x534) as *mut u64);
    v150 = *((a0 as i64 + 0x53c) as *mut u64);
    v151 = *((a0 as i64 + 0x544) as *mut u64);
    v152 = *((a0 as i64 + 0x54c) as *mut u64);
    v153 = *((a0 as i64 + 0x554) as *mut u64);
    v154 = *((a0 as i64 + 0x55c) as *mut u64);
    v155 = *((a0 as i64 + 0x564) as *mut u64);
    v156 = *((a0 as i64 + 0x56c) as *mut u64);
    v157 = *((a0 as i64 + 0x574) as *mut u64);
    v158 = *((a0 as i64 + 0x57c) as *mut u64);
    v159 = *((a0 as i64 + 0x584) as *mut u64);
    v160 = *((a0 as i64 + 0x58c) as *mut u64);
    v161 = *((a0 as i64 + 0x594) as *mut u64);
    v162 = *((a0 as i64 + 0x59c) as *mut u64);
    v163 = *((a0 as i64 + 0x5a4) as *mut u64);
    v164 = *((a0 as i64 + 0x5ac) as *mut u64);
    v165 = *((a0 as i64 + 0x5b4) as *mut u64);
    v166 = *((a0 as i64 + 0x5bc) as *mut u64);
    v167 = *((a0 as i64 + 0x5c4) as *mut u64);
    v168 = *((a0 as i64 + 0x5cc) as *mut u64);
    v169 = *((a0 as i64 + 0x5d4) as *mut u64);
    v170 = *((a0 as i64 + 0x5dc) as *mut u64);
    v171 = *((a0 as i64 + 0x5e4) as *mut u64);
    v172 = *((a0 as i64 + 0x5ec) as *mut u64);
    v173 = *((a0 as i64 + 0x5f4) as *mut u64);
    v174 = *((a0 as i64 + 0x5fc) as *mut u64);
    v175 = *((a0 as i64 + 0x604) as *mut u64);
    v176 = *((a0 as i64 + 0x60c) as *mut u64);
    v177 = *((a0 as i64 + 0x614) as *mut u64);
    v178 = *((a0 as i64 + 0x61c) as *mut u64);
    v179 = *((a0 as i64 + 0x624) as *mut u64);
    v180 = *((a0 as i64 + 0x62c) as *mut u64);
    v181 = *((a0 as i64 + 0x634) as *mut u64);
    v182 = *((a0 as i64 + 0x63c) as *mut u64);
    v183 = *((a0 as i64 + 0x644) as *mut u64);
    v184 = *((a0 as i64 + 0x64c) as *mut u64);
    v185 = *((a0 as i64 + 0x654) as *mut u64);
    v186 = *((a0 as i64 + 0x65c) as *mut u64);
    v187 = *((a0 as i64 + 0x664) as *mut u64);
    v188 = *((a0 as i64 + 0x66c) as *mut u64);
    v189 = *((a0 as i64 + 0x674) as *mut u64);
    v190 = *((a0 as i64 + 0x67c) as *mut u64);
    v191 = *((a0 as i64 + 0x684) as *mut u64);
    v192 = *((a0 as i64 + 0x68c) as *mut u64);
    v193 = *((a0 as i64 + 0x694) as *mut u64);
    v194 = *((a0 as i64 + 0x69c) as *mut u64);
    v195 = *((a0 as i64 + 0x6a4) as *mut u64);
    v196 = *((a0 as i64 + 0x6ac) as *mut u64);
    v197 = *((a0 as i64 + 0x6b4) as *mut u64);
    v198 = *((a0 as i64 + 0x6bc) as *mut u64);
    v199 = *((a0 as i64 + 0x6c4) as *mut u64);
    v200 = *((a0 as i64 + 0x6cc) as *mut u64);
    v201 = *((a0 as i64 + 0x6d4) as *mut u64);
    v202 = *((a0 as i64 + 0x6dc) as *mut u64);
    v203 = *((a0 as i64 + 0x6e4) as *mut u64);
    v204 = *((a0 as i64 + 0x6ec) as *mut u64);
    v205 = *((a0 as i64 + 0x6f4) as *mut u64);
    v206 = *((a0 as i64 + 0x6fc) as *mut u64);
    v207 = *((a0 as i64 + 0x704) as *mut u64);
    v208 = *((a0 as i64 + 0x70c) as *mut u64);
    v209 = *((a0 as i64 + 0x714) as *mut u64);
    v210 = *((a0 as i64 + 0x71c) as *mut u64);
    v211 = *((a0 as i64 + 0x724) as *mut u64);
    v212 = *((a0 as i64 + 0x72c) as *mut u64);
    v213 = *((a0 as i64 + 0x734) as *mut u64);
    v214 = *((a0 as i64 + 0x73c) as *mut u64);
    v215 = *((a0 as i64 + 0x744) as *mut u64);
    v216 = *((a0 as i64 + 0x74c) as *mut u64);
    v217 = *((a0 as i64 + 0x754) as *mut u64);
    v218 = *((a0 as i64 + 0x75c) as *mut u64);
    v219 = *((a0 as i64 + 0x764) as *mut u64);
    v220 = *((a0 as i64 + 0x76c) as *mut u64);
    v221 = *((a0 as i64 + 0x774) as *mut u64);
    v222 = *((a0 as i64 + 0x77c) as *mut u64);
    v223 = *((a0 as i64 + 0x784) as *mut u64);
    v224 = *((a0 as i64 + 0x78c) as *mut u64);
    v225 = *((a0 as i64 + 0x794) as *mut u64);
    v226 = *((a0 as i64 + 0x79c) as *mut u64);
    v227 = *((a0 as i64 + 0x7a4) as *mut u64);
    v228 = *((a0 as i64 + 0x7ac) as *mut u64);
    v518 = *((a0 as i64 + 0x7b4) as *mut u64);
    v519 = *((a0 as i64 + 0x7bc) as *mut u64);
    v233 = *((a0 as i64 + 0x7c4) as *mut u64);
    v234 = *((a0 as i64 + 0x7cc) as *mut u64);
    v235 = *((a0 as i64 + 0x7d4) as *mut u64);
    v236 = *((a0 as i64 + 0x7dc) as *mut u64);
    v237 = *((a0 as i64 + 0x7e4) as *mut u64);
    v238 = *((a0 as i64 + 0x7ec) as *mut u64);
    v239 = *((a0 as i64 + 0x7f4) as *mut u64);
    v240 = *((a0 as i64 + 0x7fc) as *mut u64);
    v241 = *((a0 as i64 + 0x804) as *mut u64);
    v242 = *((a0 as i64 + 0x80c) as *mut u64);
    v243 = *((a0 as i64 + 0x814) as *mut u64);
    v244 = *((a0 as i64 + 0x81c) as *mut u64);
    v245 = *((a0 as i64 + 0x824) as *mut u64);
    v246 = *((a0 as i64 + 0x82c) as *mut u64);
    v247 = *((a0 as i64 + 0x834) as *mut u64);
    v248 = *((a0 as i64 + 0x83c) as *mut u64);
    v249 = *((a0 as i64 + 0x844) as *mut u64);
    v250 = *((a0 as i64 + 0x84c) as *mut u64);
    v251 = *((a0 as i64 + 0x854) as *mut u64);
    v252 = *((a0 as i64 + 0x85c) as *mut u64);
    v253 = *((a0 as i64 + 0x864) as *mut u64);
    v254 = *((a0 as i64 + 0x86c) as *mut u64);
    v255 = *((a0 as i64 + 0x874) as *mut u64);
    v256 = *((a0 as i64 + 0x87c) as *mut u64);
    v257 = *((a0 as i64 + 0x884) as *mut u64);
    v258 = *((a0 as i64 + 0x88c) as *mut u64);
    v259 = *((a0 as i64 + 0x894) as *mut u64);
    v260 = *((a0 as i64 + 0x89c) as *mut u64);
    v261 = *((a0 as i64 + 0x8a4) as *mut u64);
    v262 = *((a0 as i64 + 0x8ac) as *mut u64);
    v263 = *((a0 as i64 + 0x8b4) as *mut u64);
    v264 = *((a0 as i64 + 0x8bc) as *mut u64);
    v265 = *((a0 as i64 + 0x8c4) as *mut u64);
    v266 = *((a0 as i64 + 0x8cc) as *mut u64);
    v267 = *((a0 as i64 + 0x8d4) as *mut u64);
    v268 = *((a0 as i64 + 0x8dc) as *mut u64);
    v269 = *((a0 as i64 + 0x8e4) as *mut u64);
    v270 = *((a0 as i64 + 0x8ec) as *mut u64);
    v271 = *((a0 as i64 + 0x8f4) as *mut u64);
    v272 = *((a0 as i64 + 0x8fc) as *mut u64);
    v273 = *((a0 as i64 + 0x904) as *mut u64);
    v274 = *((a0 as i64 + 0x90c) as *mut u64);
    v275 = *((a0 as i64 + 0x914) as *mut u64);
    v276 = *((a0 as i64 + 0x91c) as *mut u64);
    v277 = *((a0 as i64 + 0x924) as *mut u64);
    v278 = *((a0 as i64 + 0x92c) as *mut u64);
    v279 = *((a0 as i64 + 0x934) as *mut u64);
    v280 = *((a0 as i64 + 0x93c) as *mut u64);
    v281 = *((a0 as i64 + 0x944) as *mut u64);
    v282 = *((a0 as i64 + 0x94c) as *mut u64);
    v283 = *((a0 as i64 + 0x954) as *mut u64);
    v284 = *((a0 as i64 + 0x95c) as *mut u64);
    v285 = *((a0 as i64 + 0x964) as *mut u64);
    v286 = *((a0 as i64 + 0x96c) as *mut u64);
    v287 = *((a0 as i64 + 0x974) as *mut u64);
    v288 = *((a0 as i64 + 0x97c) as *mut u64);
    v289 = *((a0 as i64 + 0x984) as *mut u64);
    v290 = *((a0 as i64 + 0x98c) as *mut u64);
    v291 = *((a0 as i64 + 0x994) as *mut u64);
    v292 = *((a0 as i64 + 0x99c) as *mut u64);
    v293 = *((a0 as i64 + 0x9a4) as *mut u64);
    v294 = *((a0 as i64 + 0x9ac) as *mut u64);
    v295 = *((a0 as i64 + 0x9b4) as *mut u64);
    v296 = *((a0 as i64 + 0x9bc) as *mut u64);
    v297 = *((a0 as i64 + 0x9c4) as *mut u64);
    v298 = *((a0 as i64 + 0x9cc) as *mut u64);
    v299 = *((a0 as i64 + 0x9d4) as *mut u64);
    v300 = *((a0 as i64 + 0x9dc) as *mut u64);
    v301 = *((a0 as i64 + 0x9e4) as *mut u64);
    v302 = *((a0 as i64 + 0x9ec) as *mut u64);
    v303 = *((a0 as i64 + 0x9f4) as *mut u64);
    v304 = *((a0 as i64 + 0x9fc) as *mut u64);
    v305 = *((a0 as i64 + 0xa04) as *mut u64);
    v306 = *((a0 as i64 + 0xa0c) as *mut u64);
    v307 = *((a0 as i64 + 0xa14) as *mut u64);
    v308 = *((a0 as i64 + 0xa1c) as *mut u64);
    v309 = *((a0 as i64 + 0xa24) as *mut u64);
    v310 = *((a0 as i64 + 0xa2c) as *mut u64);
    v311 = *((a0 as i64 + 0xa34) as *mut u64);
    v312 = *((a0 as i64 + 0xa3c) as *mut u64);
    v313 = *((a0 as i64 + 0xa44) as *mut u64);
    v314 = *((a0 as i64 + 0xa4c) as *mut u64);
    v315 = *((a0 as i64 + 0xa54) as *mut u64);
    v316 = *((a0 as i64 + 0xa5c) as *mut u64);
    v317 = *((a0 as i64 + 0xa64) as *mut u64);
    v318 = *((a0 as i64 + 0xa6c) as *mut u64);
    v319 = *((a0 as i64 + 0xa74) as *mut u64);
    v320 = *((a0 as i64 + 0xa7c) as *mut u64);
    v321 = *((a0 as i64 + 0xa84) as *mut u64);
    v322 = *((a0 as i64 + 0xa8c) as *mut u64);
    v323 = *((a0 as i64 + 0xa94) as *mut u64);
    v324 = *((a0 as i64 + 0xa9c) as *mut u64);
    v325 = *((a0 as i64 + 0xaa4) as *mut u64);
    v326 = *((a0 as i64 + 0xaac) as *mut u64);
    v327 = *((a0 as i64 + 0xab4) as *mut u64);
    v328 = *((a0 as i64 + 0xabc) as *mut u64);
    v329 = *((a0 as i64 + 0xac4) as *mut u64);
    v330 = *((a0 as i64 + 0xacc) as *mut u64);
    v331 = *((a0 as i64 + 0xad4) as *mut u64);
    v332 = *((a0 as i64 + 0xadc) as *mut u64);
    v333 = *((a0 as i64 + 0xae4) as *mut u64);
    v334 = *((a0 as i64 + 0xaec) as *mut u64);
    v335 = *((a0 as i64 + 0xaf4) as *mut u64);
    v336 = *((a0 as i64 + 0xafc) as *mut u64);
    v337 = *((a0 as i64 + 0xb04) as *mut u64);
    v338 = *((a0 as i64 + 0xb0c) as *mut u64);
    v339 = *((a0 as i64 + 0xb14) as *mut u64);
    v340 = *((a0 as i64 + 0xb1c) as *mut u64);
    v341 = *((a0 as i64 + 0xb24) as *mut u64);
    v342 = *((a0 as i64 + 0xb2c) as *mut u64);
    v343 = *((a0 as i64 + 0xb34) as *mut u64);
    v344 = *((a0 as i64 + 0xb3c) as *mut u64);
    v345 = *((a0 as i64 + 0xb44) as *mut u64);
    v346 = *((a0 as i64 + 0xb4c) as *mut u64);
    v347 = *((a0 as i64 + 0xb54) as *mut u64);
    v348 = *((a0 as i64 + 0xb5c) as *mut u64);
    v349 = *((a0 as i64 + 0xb64) as *mut u64);
    v350 = *((a0 as i64 + 0xb6c) as *mut u64);
    v351 = *((a0 as i64 + 0xb74) as *mut u64);
    v352 = *((a0 as i64 + 0xb7c) as *mut u64);
    v353 = *((a0 as i64 + 0xb84) as *mut u64);
    v354 = *((a0 as i64 + 0xb8c) as *mut u64);
    v355 = *((a0 as i64 + 0xb94) as *mut u64);
    v356 = *((a0 as i64 + 0xb9c) as *mut u64);
    v357 = *((a0 as i64 + 0xba4) as *mut u64);
    v358 = *((a0 as i64 + 0xbac) as *mut u64);
    v359 = *((a0 as i64 + 0xbb4) as *mut u64);
    v360 = *((a0 as i64 + 0xbbc) as *mut u64);
    v361 = *((a0 as i64 + 0xbc4) as *mut u64);
    v362 = *((a0 as i64 + 0xbcc) as *mut u64);
    v363 = *((a0 as i64 + 0xbd4) as *mut u64);
    v364 = *((a0 as i64 + 0xbdc) as *mut u64);
    v365 = *((a0 as i64 + 0xbe4) as *mut u64);
    v366 = *((a0 as i64 + 0xbec) as *mut u64);
    v367 = *((a0 as i64 + 0xbf4) as *mut u64);
    v368 = *((a0 as i64 + 0xbfc) as *mut u64);
    v369 = *((a0 as i64 + 0xc04) as *mut u64);
    v66 = *((a0 as i64 + 0xc0c) as *mut i64);
    v67 = *((a0 as i64 + 0xc14) as *mut i64);
    v12 = *((a0 as i64 + 0xc1c) as *mut u64);
    v65 = *((a0 as i64 + 0xc24) as *mut u64);
    v374 = *((a0 as i64 + 0xc2c) as *mut u64);
    v375 = *((a0 as i64 + 0xc34) as *mut u64);
    v230 = ((v518 as u64) >> 0x20) as u32;
    v229 = v518 as u32;
    v232 = ((v519 as u64) >> 0x20) as u32;
    v231 = v519 as u32;
    v11 = a0[0x67];
    v86 = a0[0x68];
    v87 = *(&mut a0[0x69] as *mut u32);
    v370 = v66;
    v371 = v67;
    v372 = v12;
    v373 = v65;
    v9 = v374;
    v376 = v375;
    v377 = v88;
    v378 = v89;
    v379 = v90;
    v380 = v91;
    v381 = v92;
    v382 = v93;
    v383 = v94;
    v384 = v95;
    v385 = v96;
    v386 = v97;
    v387 = v98;
    v388 = v99;
    v389 = v100;
    v390 = v101;
    v391 = v102;
    v392 = v103;
    v393 = v104;
    v394 = v105;
    v395 = v106;
    v396 = v107;
    v397 = v108;
    v398 = v109;
    v399 = v110;
    v400 = v111;
    v401 = v112;
    v402 = v113;
    v403 = v114;
    v404 = v115;
    v405 = v116;
    v406 = v117;
    v407 = v118;
    v408 = v119;
    v409 = v120;
    v410 = v121;
    v411 = v122;
    v412 = v123;
    v413 = v124;
    v414 = v125;
    v415 = v126;
    v416 = v127;
    v417 = v128;
    v418 = v129;
    v419 = v130;
    v420 = v131;
    v421 = v132;
    v422 = v133;
    v423 = v134;
    v424 = v135;
    v425 = v136;
    v426 = v137;
    v427 = v138;
    v428 = v139;
    v429 = v140;
    v430 = v141;
    v431 = v142;
    v432 = v143;
    v433 = v144;
    v434 = v145;
    v435 = v146;
    v436 = v147;
    v437 = v148;
    v438 = v149;
    v439 = v150;
    v440 = v151;
    v441 = v152;
    v442 = v153;
    v443 = v154;
    v444 = v155;
    v445 = v156;
    v446 = v157;
    v447 = v158;
    v448 = v159;
    v449 = v160;
    v450 = v161;
    v451 = v162;
    v452 = v163;
    v453 = v164;
    v454 = v165;
    v455 = v166;
    v456 = v167;
    v457 = v168;
    v458 = v169;
    v459 = v170;
    v460 = v171;
    v461 = v172;
    v462 = v173;
    v463 = v174;
    v464 = v175;
    v465 = v176;
    v466 = v177;
    v467 = v178;
    v468 = v179;
    v469 = v180;
    v470 = v181;
    v471 = v182;
    v472 = v183;
    v473 = v184;
    v474 = v185;
    v475 = v186;
    v476 = v187;
    v477 = v188;
    v478 = v189;
    v479 = v190;
    v480 = v191;
    v481 = v192;
    v482 = v193;
    v483 = v194;
    v484 = v195;
    v485 = v196;
    v486 = v197;
    v487 = v198;
    v488 = v199;
    v489 = v200;
    v490 = v201;
    v491 = v202;
    v492 = v203;
    v493 = v204;
    v494 = v205;
    v495 = v206;
    v496 = v207;
    v497 = v208;
    v498 = v209;
    v499 = v210;
    v500 = v211;
    v501 = v212;
    v502 = v213;
    v503 = v214;
    v504 = v215;
    v505 = v216;
    v506 = v217;
    v507 = v218;
    v508 = v219;
    v509 = v220;
    v510 = v221;
    v511 = v222;
    v512 = v223;
    v513 = v224;
    v514 = v225;
    v515 = v226;
    v516 = v227;
    v517 = v228;
    v520 = v233;
    v521 = v234;
    v522 = v235;
    v523 = v236;
    v524 = v237;
    v525 = v238;
    v526 = v239;
    v527 = v240;
    v528 = v241;
    v529 = v242;
    v530 = v243;
    v531 = v244;
    v532 = v245;
    v533 = v246;
    v534 = v247;
    v535 = v248;
    v536 = v249;
    v537 = v250;
    v538 = v251;
    v539 = v252;
    v540 = v253;
    v541 = v254;
    v542 = v255;
    v543 = v256;
    v544 = v257;
    v545 = v258;
    v546 = v259;
    v547 = v260;
    v548 = v261;
    v549 = v262;
    v550 = v263;
    v551 = v264;
    v552 = v265;
    v553 = v266;
    v554 = v267;
    v555 = v268;
    v556 = v269;
    v557 = v270;
    v558 = v271;
    v559 = v272;
    v560 = v273;
    v561 = v274;
    v562 = v275;
    v563 = v276;
    v564 = v277;
    v565 = v278;
    v566 = v279;
    v567 = v280;
    v568 = v281;
    v569 = v282;
    v570 = v283;
    v571 = v284;
    v572 = v285;
    v573 = v286;
    v574 = v287;
    v575 = v288;
    v576 = v289;
    v577 = v290;
    v578 = v291;
    v579 = v292;
    v580 = v293;
    v581 = v294;
    v582 = v295;
    v583 = v296;
    v584 = v297;
    v585 = v298;
    v586 = v299;
    v587 = v300;
    v588 = v301;
    v589 = v302;
    v590 = v303;
    v591 = v304;
    v592 = v305;
    v593 = v306;
    v594 = v307;
    v595 = v308;
    v596 = v309;
    v597 = v310;
    v598 = v311;
    v599 = v312;
    v600 = v313;
    v601 = v314;
    v602 = v315;
    v603 = v316;
    v604 = v317;
    v605 = v318;
    v606 = v319;
    v607 = v320;
    v608 = v321;
    v609 = v322;
    v610 = v323;
    v611 = v324;
    v612 = v325;
    v613 = v326;
    v614 = v327;
    v615 = v328;
    v616 = v329;
    v617 = v330;
    v618 = v331;
    v619 = v332;
    v620 = v333;
    v621 = v334;
    v622 = v335;
    v623 = v336;
    v624 = v337;
    v625 = v338;
    v626 = v339;
    v627 = v340;
    v628 = v341;
    v629 = v342;
    v630 = v343;
    v631 = v344;
    v632 = v345;
    v633 = v346;
    v634 = v347;
    v635 = v348;
    v636 = v349;
    v637 = v350;
    v638 = v351;
    v639 = v352;
    v640 = v353;
    v641 = v354;
    v642 = v355;
    v643 = v356;
    v644 = v357;
    v645 = v358;
    v646 = v359;
    v647 = v360;
    v648 = v361;
    v649 = v362;
    v650 = v363;
    v651 = v364;
    v652 = v365;
    v653 = v366;
    v654 = v367;
    v655 = v368;
    v656 = v369;
    memcpy(&mut v9,&mut a0[0x13],0x2a0);
    v23 = a0[7];
    v19 = v23 * 0x30;
    if v23 <= 0x2aaaaaaaaaaaaaa {
      /* kuna: unstructured goto to label_1038f85b4 */ panic!("kuna: unstructured goto to label_1038f85b4");
    }
    v22 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v19);
// label_1038f85b4:
      v20 = a0[6] as *mut ();
      if v19 == 0 {
        v16 = 0x4 as *mut ();
        v5 = 0;
        break;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v22 = 4;
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,4) as *mut ();
      v5 = v23;
      if !(v16 == core::ptr::null_mut__) {
        break;
      }
    }
    if v23 != 0 {
      memcpy(v16,v20,v19);
    }
    v21 = a0[10] as *mut i64;
    v15 = *v21;
    *v21 = v15 + 1;
    if 0 <= v15 {
      v66 = v78;
      v67 = v79;
      v68 = v80;
      v69 = v81;
      v70 = v82;
      v71 = v83;
      v72 = v84;
      v73 = v85;
      memcpy(v10,&mut v11,0x904);
      memcpy(&mut v12,&mut v9,0x2a0);
      v62 = v8;
      v63 = v74;
      v64 = v75;
      v47 = ((v14 as u64) >> 0x28) as [u8; 3];
      v46 = v14 as [u8; 5];
      v49 = ((v76 as u64) >> 0x28) as [u8; 3];
      v48 = v76 as [u8; 5];
      v50 = v77;
      v52 = v35;
      v53 = v36;
      v54 = v37;
      v55 = v38;
      v56 = v39;
      v57 = v40;
      v58 = v41;
      v59 = v42;
      v60._0_16_ = v43._0_16_;
      v61._0_16_ = v44._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc60,8) as *mut i64;
      if v17 != core::ptr::null_mut__ {
        *v17 = 1;
        v17[1] = 1;
        v17[2] = v62;
        v17[3] = v63;
        v17[0xb] = v66;
        v17[0xc] = v67;
        v17[0xd] = v68;
        v17[0xe] = v69;
        v17[0xf] = v70;
        v17[0x10] = v71;
        v17[4] = v64;
        v17[5] = v5;
        v17[6] = v16 as i64;
        v17[7] = v23;
        v17[8] = v24 as i64;
        v17[9] = v18;
        v17[10] = v21 as i64;
        v17[0x11] = v72;
        v17[0x12] = v73;
        memcpy(&mut v17[0x13],&mut v12,0x2a0);
        memcpy(&mut v17[0x67],v10,0x904);
        *((v17 as i64 + 0xc3c) as *mut u8) = v3;
        *((v17 as i64 + 0xc3d) as *mut u64) = CONCAT53(v46,v45);
        *((v17 as i64 + 0xc45) as *mut u64) = CONCAT53(v48,v47);
        v4._5_3_ = v49;
        v4._0_5_ = v48;
        v4._8_8_ = v50;
        *(&mut v17[0x189] as *mut [u8; 16]) = v4._0_16_;
        *(&mut v17[0x18b] as *mut u8) = v2;
        v18 = *v13;
        *v13 = v18 + -1;
        LORelease();
        if v18 != 1 {
          return v17;
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCsl6pDUPZQ0oq_5theme5ThemeE9drop_slowBI_(&mut v13);
        return v17;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc60);
    }
  }
  v6 = SoftwareBreakpoint(1,0x1038f87c0) as *mut *const (); // jump-as-call
  return (*v6)() as *mut i64;
}