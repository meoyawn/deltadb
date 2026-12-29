// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103ac1de4; symbol: __RNvMNtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2_27NativeToolFormatterProvider15shell_formatter

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs5yj3heXl1W2_12delta_common16thread_formatterNtB2_27NativeToolFormatterProvider15shell_formatter(mut a0: *mut u32, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut (), mut a4: *mut ()) // return-dupe x3
{
  let mut v1: i32; // w8
  let mut v2: u8; // stack - 0x23f0 | stack - 0x2d50 | w19 | w8
  let mut v3: u8; // stack - 0x23b8 | stack - 0x2d34 | w11 | w8
  let mut v4: u8; // stack - 0x2380 | stack - 0x2d38 | w8
  let mut v5: u8; // stack - 0x2348 | stack - 0x2d3c | w8
  let mut v6: u8; // stack - 0x2310 | stack - 0x2d40 | w8
  let mut v7: u8; // stack - 0x22d8 | stack - 0x2d44 | w8
  let mut v8: u8; // stack - 0x22a0 | stack - 0x2d48 | w8
  let mut v9: u8; // stack - 0x2268 | stack - 0x2d4c | w8
  let mut v10: u8; // stack - 0x2230 | stack - 0x2d54 | w11 | w8
  let mut v11: u8; // stack - 0x2530 | w26
  let mut v12: [u8; 16]; // q2 | stack - 0x23d0 | stack - 0x23d8 | stack - 0x2c0
  let mut v13: [u8; 16]; // q2 | stack - 0x2148 | stack - 0x2150 | stack - 0x24ff
  let mut v14: [u8; 16]; // q1 | stack - 0x1648 | stack - 0x1650 | stack - 0xc60 | stack - 0xc70
  let mut v15: [[u8; 16]; 2]; // q0 | stack - 0x2d20 | stack - 0xc94 | stack - 0xc98 | stack - 0xc9c | stack - 0xca0 | x0
  let mut v16: [u8; 16]; // q0 | q2 | stack - 0x2ce0 | stack - 0xc40 | stack - 0xc94
  let mut v17: [u8; 16]; // q0 | q3 | stack - 0x2cc0 | stack - 0xc30 | stack - 0xc94
  let mut v18: [u8; 16]; // q0 | q3 | stack - 0x2120 | stack - 0x2ca0 | stack - 0xc94
  let mut v19: [u8; 16]; // q0 | stack - 0x2c40 | stack - 0xc94
  let mut v20: u64; // d0 | stack - 0x2240 | stack - 0x2ea0 | stack - 0xc80 | x8
  let mut v21: u64; // q0 | stack - 0x2248 | stack - 0x2e98 | stack - 0xc78 | x8 | x9
  let mut v22: u64; // stack - 0x2868 | stack - 0x2e90 | stack - 0x2f00 | x0 | x20
  let mut v23: u64; // stack - 0x2278 | stack - 0x2e88 | x8
  let mut v24: u64; // stack - 0x2280 | stack - 0x2e80 | x8 | x9
  let mut v25: u64; // stack - 0x2250 | stack - 0x2e78 | x8
  let mut v26: u64; // stack - 0x2270 | stack - 0x2e70 | x8
  let mut v27: u64; // stack - 0x22b0 | stack - 0x2e68 | x8
  let mut v28: u64; // stack - 0x22b8 | stack - 0x2e60 | x8 | x9
  let mut v29: u64; // stack - 0x2288 | stack - 0x2e58 | x8
  let mut v30: u64; // stack - 0x22a8 | stack - 0x2e50 | x8
  let mut v31: u64; // stack - 0x22e8 | stack - 0x2e48 | x8
  let mut v32: u64; // stack - 0x22f0 | stack - 0x2e40 | x8 | x9
  let mut v33: u64; // stack - 0x22c0 | stack - 0x2e38 | x8
  let mut v34: u64; // stack - 0x22e0 | stack - 0x2e30 | x8
  let mut v35: u64; // stack - 0x2320 | stack - 0x2e28 | x8
  let mut v36: u64; // stack - 0x2328 | stack - 0x2e20 | x8 | x9
  let mut v37: u64; // stack - 0x22f8 | stack - 0x2e18 | x8
  let mut v38: u64; // stack - 0x2318 | stack - 0x2e10 | x8
  let mut v39: u64; // stack - 0x2358 | stack - 0x2e08 | x8
  let mut v40: u64; // stack - 0x2360 | stack - 0x2e00 | x8 | x9
  let mut v41: u64; // stack - 0x2330 | stack - 0x2df8 | x8
  let mut v42: u64; // stack - 0x2350 | stack - 0x2df0 | x8
  let mut v43: u64; // stack - 0x2390 | stack - 0x2de8 | x8
  let mut v44: u64; // stack - 0x2398 | stack - 0x2de0 | x8
  let mut v45: u64; // stack - 0x23a0 | stack - 0x2dd8 | x13 | x9
  let mut v46: u64; // stack - 0x23c0 | stack - 0x2dd0 | x12 | x8
  let mut v47: u64; // stack - 0x2368 | stack - 0x2dc8 | x8
  let mut v48: u64; // stack - 0x2388 | stack - 0x2dc0 | x8
  let mut v49: u64; // stack - 0x23c8 | stack - 0x2db8 | x8
  let mut v50: u64; // stack - 0x23d0 | stack - 0x2db0 | x8
  let mut v51: u64; // stack - 0x23d8 | stack - 0x2da8 | x8 | x9
  let mut v52: u64; // stack - 0x23f8 | stack - 0x2da0 | x8
  let mut v53: i64; // stack - 0x1638 | stack - 0x1698
  let mut v54: i64; // stack - 0x1640
  let mut v55: i64; // stack - 0x1638
  let mut v56: u32; // stack - 0xc94 | stack - 0xca0
  let mut v57: u32; // stack - 0xc9c | stack - 0xca0
  let mut v58: u32; // stack - 0xc98 | stack - 0xc9c
  let mut v59: u32; // stack - 0xc94 | stack - 0xc98
  let mut v60: u32; // stack - 0xc90
  let mut v61: u32; // stack - 0xc8c
  let mut v62: *mut u64; // d0 | stack - 0x2060 | stack - 0x2238 | stack - 0x2b90 | stack - 0xca0 | x8
  let mut v63: u32; // stack - 0x2d58 | stack - 0xca0 | w8
  let mut v64: i64; // d0 | stack - 0x2cf8 | x8
  let mut v65: u64; // d0 | stack - 0x1660 | stack - 0x2a90
  let mut v66: [u8; 17]; // stack - 0x71
  let mut v67: [u8; 16]; // q0 | stack - 0x2890
  let mut v68: [u8; 768]; // stack - 0x2830
  let mut v69: *mut u64; // d0 | stack - 0x2060 | stack - 0x2b90
  let mut v70: u8; // stack - 0x2ba1 | w8
  let mut v71: [u8; 32]; // stack - 0x2080
  let mut v72: u64; // d1 | stack - 0x1680
  let mut v73: [u8; 8]; // stack - 0x16a0
  let mut v74: [u8; 16]; // q0 | stack - 0x21f0 | stack - 0xa0
  let mut v75: *mut (); // stack - 0x16a8
  let mut v76: u64; // d0 | stack - 0xc0
  let mut v77: u64; // d1 | stack - 0x2430
  let mut v78: i64; // d0 | stack - 0x2860 | stack - 0xe0
  let mut v79: u64; // d0 | stack - 0x120 | stack - 0x2270
  let mut v80: u64; // d0 | stack - 0x160 | stack - 0x22a8
  let mut v81: u64; // d0 | stack - 0x1a0 | stack - 0x22e0
  let mut v82: u64; // d0 | stack - 0x23f8 | stack - 0x2e0
  let mut v83: u64; // d0 | stack - 0x23c0 | stack - 0x2a0
  let mut v84: u64; // d0 | stack - 0x2388 | stack - 0x260
  let mut v85: u64; // d0 | stack - 0x220 | stack - 0x2350
  let mut v86: u64; // d0 | stack - 0x1e0 | stack - 0x2318
  let mut v87: u64; // stack - 0x2848 | stack - 0x2d80 | x8
  let mut v88: *mut *mut u64; // sp | stack - 0xc48
  let mut v89: i64; // stack - 0x1640 | stack - 0x1698 | stack - 0x2ce8 | tmp_ldxn | x0 | x19 | x25 | x9
  let mut v90: i64; // tmp_ldxn | x10 | x21 | x8 | x9
  let mut v91: u64; // d0 | q0 | stack - 0x1680 | stack - 0x2058 | stack - 0x2208 | stack - 0x2c31 | stack - 0x2c91 | stack - 0x2cb1 | stack - 0x2cd1 | stack - 0x2eb0 | stack - 0x2ec0 | stack - 0xc88 | stack - 0xc91 | x0 | x19 | x8
  let mut v92: u64; // d2 | stack - 0x1680 | stack - 0x2ef0 | stack - 0xc80 | x0 | x21 | x28
  let mut v93: i64; // stack - 0x1638 | stack - 0x1640 | x1 | x19
  let mut v94: *mut u64; // stack - 0x2238 | stack - 0x2ea8 | x8
  let mut v95: *mut u64; // x8
  let mut v96: u64; // d1 | stack - 0x1678 | stack - 0x2050 | stack - 0x2210 | stack - 0x2eb8 | x8
  let mut v97: u64; // q1 | q2 | stack - 0x2048 | stack - 0x2218 | stack - 0x2eb0 | stack - 0x2ec0 | stack - 0xc88 | x8 | x9
  let mut v98: u64; // stack - 0x21f8 | stack - 0x2d90 | stack - 0xc88 | x19 | x8
  let mut v99: *mut i64; // stack - 0x2200 | stack - 0x2d78 | x27 | x9
  let mut v100: *mut u64; // x9
  let mut v101: *mut i64; // x9
  let mut v102: u64; // x10
  let mut v103: u64; // q2 | stack - 0x1678 | stack - 0x2410 | stack - 0xc78 | x19
  let mut v104: u64; // stack - 0x2400 | stack - 0xc78 | x22
  let mut v105: u64; // stack - 0x2408 | stack - 0xc80 | x24
  let mut v106: *mut u64; // stack - 0x2190 | stack - 0x2d60 | x0 | x22 | x27
  let mut v107: [u8; 16]; // q0 | stack - 0x1670 | stack - 0x2be0 | stack - 0xc60 | stack - 0xca0 | x1:x0
  let mut v108: u64; // stack - 0x2ec0 | x8
  let mut v109: u64; // stack - 0x2eb8 | x8
  let mut v110: u64; // stack - 0x2eb0 | x8
  let mut v111: *mut u64; // stack - 0x2ea8 | x8
  let mut v112: u64; // stack - 0x2ea0 | x8
  let mut v113: u64; // stack - 0x2e98 | x8
  let mut v114: u64; // stack - 0x2e90 | x0
  let mut v115: u64; // stack - 0x2e88 | x8
  let mut v116: u64; // stack - 0x2e80 | x8
  let mut v117: u64; // stack - 0x2e78 | x8
  let mut v118: u64; // stack - 0x2e70 | x8
  let mut v119: u64; // stack - 0x2e68 | x8
  let mut v120: u64; // stack - 0x2e60 | x8
  let mut v121: u64; // stack - 0x2e58 | x8
  let mut v122: u64; // stack - 0x2e50 | x8
  let mut v123: u64; // stack - 0x2e48 | x8
  let mut v124: u64; // stack - 0x2e40 | x8
  let mut v125: u64; // stack - 0x2e38 | x8
  let mut v126: u64; // stack - 0x2e30 | x8
  let mut v127: u64; // stack - 0x2e28 | x8
  let mut v128: u64; // stack - 0x2e20 | x8
  let mut v129: u64; // stack - 0x2e18 | x8
  let mut v130: u64; // stack - 0x2e10 | x8
  let mut v131: u64; // stack - 0x2e08 | x8
  let mut v132: u64; // stack - 0x2e00 | x8
  let mut v133: u64; // stack - 0x2df8 | x8
  let mut v134: u64; // stack - 0x2df0 | x8
  let mut v135: u64; // stack - 0x2de8 | x8
  let mut v136: u64; // stack - 0x2de0 | x8
  let mut v137: u64; // stack - 0x2dd8 | x13
  let mut v138: u64; // stack - 0x2dd0 | x12
  let mut v139: u64; // stack - 0x2dc8 | x8
  let mut v140: u64; // stack - 0x2dc0 | x8
  let mut v141: u64; // stack - 0x2db8 | x8
  let mut v142: u64; // stack - 0x2db0 | x8
  let mut v143: u64; // stack - 0x2da8 | x8
  let mut v144: u64; // stack - 0x2da0 | x8
  let mut v145: u64; // stack - 0x2d80 | x8
  let mut v146: u32; // stack - 0x21c0 | stack - 0x2d58 | stack - 0xca0 | w8
  let mut v147: u64; // stack - 0x2870 | stack - 0x2d28 | stack - 0x2f08 | x11 | x9
  let mut v148: i64; // q0 | stack - 0x2cf0 | x8
  let mut v149: i64; // stack - 0x2ce8 | x25 | x8
  let mut v150: u64; // d1 | stack - 0x23ef | stack - 0x2ce0
  let mut v151: [u8; 7]; // stack - 0x2cd8
  let mut v152: u8; // stack - 0x2cd1 | stack - 0xc91
  let mut v153: [u8; 7]; // stack - 0x2cd0
  let mut v154: u64; // d1 | stack - 0x23b7 | stack - 0x2cc0
  let mut v155: [u8; 7]; // stack - 0x2cb8
  let mut v156: u8; // stack - 0x2cb1 | stack - 0xc91
  let mut v157: [u8; 7]; // stack - 0x2cb0
  let mut v158: u64; // d1 | stack - 0x237f | stack - 0x2ca0
  let mut v159: [u8; 7]; // stack - 0x2c98
  let mut v160: u8; // stack - 0x2c91 | stack - 0xc91
  let mut v161: [u8; 7]; // stack - 0x2c90
  let mut v162: u64; // d1 | stack - 0x2347 | stack - 0x2c80
  let mut v163: [u8; 7]; // stack - 0x2c78
  let mut v164: u8; // stack - 0x2c71
  let mut v165: [u8; 7]; // stack - 0x2c70
  let mut v166: u64; // d1 | stack - 0x230f | stack - 0x2c60
  let mut v167: [u8; 7]; // stack - 0x2c58
  let mut v168: u8; // stack - 0x2c51
  let mut v169: [u8; 7]; // stack - 0x2c50
  let mut v170: u64; // d1 | stack - 0x22d7 | stack - 0x2c40
  let mut v171: [u8; 7]; // stack - 0x2c38
  let mut v172: u8; // stack - 0x2c31 | stack - 0xc91
  let mut v173: [u8; 7]; // stack - 0x2c30
  let mut v174: u64; // d1 | stack - 0x229f | stack - 0x2c20
  let mut v175: [u8; 7]; // stack - 0x2c18
  let mut v176: u8; // stack - 0x2c11
  let mut v177: [u8; 7]; // stack - 0x2c10
  let mut v178: u64; // d1 | stack - 0x2267 | stack - 0x2c00
  let mut v179: [u8; 7]; // stack - 0x2bf8
  let mut v180: u8; // stack - 0x2bf1
  let mut v181: [u8; 7]; // stack - 0x2bf0
  let mut v182: u64; // d1 | stack - 0x222f | stack - 0x2be0
  let mut v183: [u8; 7]; // stack - 0x2bd8
  let mut v184: u8; // stack - 0x2bd1 | stack - 0xc91
  let mut v185: [u8; 7]; // stack - 0x2bd0
  let mut v186: u64; // d0 | d1 | stack - 0x21bc | stack - 0x2bc0
  let mut v187: u32; // stack - 0x2bb8 | stack - 0xc94
  let mut v188: u32; // stack - 0x2bb4 | stack - 0xc90
  let mut v189: u32; // stack - 0x2bb0 | stack - 0xc8c
  let mut v190: u64; // q0 | stack - 0x2bac | stack - 0xc88
  let mut v191: u64; // d0 | stack - 0x2ba0
  let mut v192: u64; // q0 | stack - 0x2b98
  let mut v193: u64; // q0 | stack - 0x2058 | stack - 0x2b88
  let mut v194: u64; // d1 | stack - 0x2050 | stack - 0x2b80
  let mut v195: u64; // q1 | stack - 0x2048 | stack - 0x2b78
  let mut v196: u64; // d0 | d2 | stack - 0x2040 | stack - 0x2b70
  let mut v197: u64; // q0 | q2 | stack - 0x2038 | stack - 0x2b68
  let mut v198: u64; // d1 | d3 | stack - 0x2030 | stack - 0x2b60
  let mut v199: u64; // q1 | q3 | stack - 0x2028 | stack - 0x2b58
  let mut v200: u64; // d0 | stack - 0x2020 | stack - 0x2b50
  let mut v201: u64; // q0 | stack - 0x2018 | stack - 0x2b48
  let mut v202: u64; // d1 | stack - 0x2010 | stack - 0x2b40
  let mut v203: u64; // q1 | stack - 0x2008 | stack - 0x2b38
  let mut v204: u64; // d0 | d2 | stack - 0x2000 | stack - 0x2b30
  let mut v205: u64; // q0 | q2 | stack - 0x1ff8 | stack - 0x2b28
  let mut v206: u64; // d1 | d3 | stack - 0x1ff0 | stack - 0x2b20
  let mut v207: u64; // q1 | q3 | stack - 0x1fe8 | stack - 0x2b18
  let mut v208: u64; // d0 | stack - 0x1fe0 | stack - 0x2b10
  let mut v209: u64; // q0 | stack - 0x1fd8 | stack - 0x2b08
  let mut v210: u64; // d1 | stack - 0x1fd0 | stack - 0x2b00
  let mut v211: u64; // q1 | stack - 0x1fc8 | stack - 0x2af8
  let mut v212: u64; // d0 | stack - 0x1fc0 | stack - 0x2af0
  let mut v213: u64; // q0 | stack - 0x1fb8 | stack - 0x2ae8
  let mut v214: u64; // d1 | stack - 0x1fb0 | stack - 0x2ae0
  let mut v215: u64; // q1 | stack - 0x1fa8 | stack - 0x2ad8
  let mut v216: u64; // d0 | stack - 0x1fa0 | stack - 0x2ad0
  let mut v217: u64; // q0 | stack - 0x1f98 | stack - 0x2ac8
  let mut v218: u64; // d1 | stack - 0x1f90 | stack - 0x2ac0
  let mut v219: u64; // q1 | stack - 0x1f88 | stack - 0x2ab8
  let mut v220: u64; // d0 | stack - 0x1f80 | stack - 0x2ab0
  let mut v221: u64; // q0 | stack - 0x1f78 | stack - 0x2aa8
  let mut v222: u64; // d1 | stack - 0x1f70 | stack - 0x2aa0
  let mut v223: u64; // q1 | stack - 0x1f68 | stack - 0x2a98
  let mut v224: u64; // d0 | stack - 0x1660 | stack - 0x2a90
  let mut v225: u64; // q0 | stack - 0x1658 | stack - 0x2a88
  let mut v226: u64; // d1 | stack - 0x1650 | stack - 0x2a80
  let mut v227: u64; // q1 | stack - 0x1648 | stack - 0x2a78
  let mut v228: i64; // d0 | d2 | stack - 0x1640 | stack - 0x2a70
  let mut v229: i64; // q0 | q2 | stack - 0x1638 | stack - 0x2a68
  let mut v230: u64; // d1 | d3 | stack - 0x1630 | stack - 0x2a60
  let mut v231: u64; // q1 | q3 | stack - 0x1628 | stack - 0x2a58
  let mut v232: u64; // d0 | stack - 0x1620 | stack - 0x2a50
  let mut v233: u64; // q0 | stack - 0x1618 | stack - 0x2a48
  let mut v234: u64; // d1 | stack - 0x1610 | stack - 0x2a40
  let mut v235: u64; // q1 | stack - 0x1608 | stack - 0x2a38
  let mut v236: u64; // d0 | d2 | stack - 0x1600 | stack - 0x2a30
  let mut v237: u64; // q0 | q2 | stack - 0x15f8 | stack - 0x2a28
  let mut v238: u64; // d1 | d3 | stack - 0x15f0 | stack - 0x2a20
  let mut v239: u64; // q1 | q3 | stack - 0x15e8 | stack - 0x2a18
  let mut v240: u64; // d0 | stack - 0x15e0 | stack - 0x2a10
  let mut v241: u64; // q0 | stack - 0x15d8 | stack - 0x2a08
  let mut v242: u64; // d1 | stack - 0x15d0 | stack - 0x2a00
  let mut v243: u64; // q1 | stack - 0x15c8 | stack - 0x29f8
  let mut v244: u64; // d0 | stack - 0x15c0 | stack - 0x29f0
  let mut v245: u64; // q0 | stack - 0x15b8 | stack - 0x29e8
  let mut v246: u64; // d1 | stack - 0x15b0 | stack - 0x29e0
  let mut v247: u64; // q1 | stack - 0x15a8 | stack - 0x29d8
  let mut v248: u64; // d0 | stack - 0x15a0 | stack - 0x29d0
  let mut v249: u64; // q0 | stack - 0x1598 | stack - 0x29c8
  let mut v250: u64; // d1 | stack - 0x1590 | stack - 0x29c0
  let mut v251: u64; // q1 | stack - 0x1588 | stack - 0x29b8
  let mut v252: u64; // d0 | stack - 0x1580 | stack - 0x29b0
  let mut v253: u64; // q0 | stack - 0x1578 | stack - 0x29a8
  let mut v254: u64; // d1 | stack - 0x1570 | stack - 0x29a0
  let mut v255: u64; // q1 | stack - 0x1568 | stack - 0x2998
  let mut v256: u64; // d0 | stack - 0x2990 | stack - 0xca0
  let mut v257: u64; // q0 | stack - 0x2988 | stack - 0xc98
  let mut v258: u64; // d1 | stack - 0x2980 | stack - 0xc90
  let mut v259: u64; // q1 | stack - 0x2978 | stack - 0xc88
  let mut v260: [u8; 16]; // q0 | stack - 0x2970
  let mut v261: [u8; 16]; // q1 | stack - 0x2960 | stack - 0xc70
  let mut v262: u64; // d0 | stack - 0x2950 | stack - 0xc60
  let mut v263: u64; // q0 | stack - 0x2948 | stack - 0xc58
  let mut v264: u64; // d1 | stack - 0x2940 | stack - 0xc50
  let mut v265: u64; // q1 | stack - 0x2938 | stack - 0xc48
  let mut v266: u64; // d0 | stack - 0x2930 | stack - 0xc40
  let mut v267: u64; // q0 | stack - 0x2928 | stack - 0xc38
  let mut v268: u64; // d1 | stack - 0x2920 | stack - 0xc30
  let mut v269: u64; // q1 | stack - 0x2918 | stack - 0xc28
  let mut v270: u64; // d0 | stack - 0x2910 | stack - 0xc20
  let mut v271: u64; // q0 | stack - 0x2908 | stack - 0xc18
  let mut v272: u64; // d1 | stack - 0x2900 | stack - 0xc10
  let mut v273: u64; // q1 | stack - 0x28f8 | stack - 0xc08
  let mut v274: u64; // d0 | stack - 0x28f0 | stack - 0xc00
  let mut v275: u64; // q0 | stack - 0x28e8 | stack - 0xbf8
  let mut v276: u64; // d1 | stack - 0x28e0 | stack - 0xbf0
  let mut v277: u64; // q1 | stack - 0x28d8 | stack - 0xbe8
  let mut v278: u64; // d0 | stack - 0x28d0 | stack - 0xbe0
  let mut v279: u64; // q0 | stack - 0x28c8 | stack - 0xbd8
  let mut v280: u64; // d1 | stack - 0x28c0 | stack - 0xbd0
  let mut v281: u64; // q1 | stack - 0x28b8 | stack - 0xbc8
  let mut v282: u64; // d0 | stack - 0x28b0 | stack - 0xbc0
  let mut v283: u64; // q0 | stack - 0x28a8 | stack - 0xbb8
  let mut v284: u64; // d1 | stack - 0x28a0 | stack - 0xbb0
  let mut v285: u64; // q1 | stack - 0x2898 | stack - 0xba8
  let mut v286: [u8; 16]; // q1 | stack - 0x2880
  let mut v287: u64; // stack - 0x2870 | stack - 0x2d28 | stack - 0x2f08 | x11 | x9
  let mut v288: u64; // stack - 0x2868 | stack - 0x2e90 | stack - 0x2f00 | x0 | x20
  let mut v289: i64; // d0 | stack - 0x2860 | stack - 0x2cf8
  let mut v290: i64; // q0 | stack - 0x2858 | stack - 0x2cf0
  let mut v291: i64; // stack - 0x2850 | stack - 0x2ce8 | x8
  let mut v292: u64; // d0 | stack - 0x2840 | stack - 0x2ba0
  let mut v293: u64; // q0 | stack - 0x2838 | stack - 0x2b98
  let mut v294: u8; // stack - 0x2530 | w26
  let mut v295: u64; // d1 | stack - 0x2180 | stack - 0x252f
  let mut v296: u64; // q1 | stack - 0x2178 | stack - 0x2527
  let mut v297: u64; // d2 | stack - 0x2170 | stack - 0x251f
  let mut v298: u64; // q2 | stack - 0x2168 | stack - 0x2517
  let mut v299: u64; // d1 | stack - 0x2160 | stack - 0x250f
  let mut v300: u64; // q1 | stack - 0x2158 | stack - 0x2507
  let mut v301: u64; // d1 | stack - 0x2140 | stack - 0x24ef
  let mut v302: u64; // q1 | stack - 0x2138 | stack - 0x24e7
  let mut v303: u64; // d2 | stack - 0x2130 | stack - 0x24df
  let mut v304: u64; // q2 | stack - 0x2128 | stack - 0x24d7
  let mut v305: u64; // d1 | stack - 0x2120 | stack - 0x24cf
  let mut v306: u64; // q1 | stack - 0x24c7
  let mut v307: u64; // d2 | stack - 0x2110 | stack - 0x24bf
  let mut v308: u64; // q2 | stack - 0x24b7
  let mut v309: u64; // d1 | stack - 0x24af
  let mut v310: u64; // q1 | stack - 0x24a7
  let mut v311: u64; // d2 | stack - 0x249f
  let mut v312: u64; // q2 | stack - 0x2497
  let mut v313: u64; // d1 | stack - 0x248f
  let mut v314: u64; // q1 | stack - 0x2487
  let mut v315: u64; // d2 | stack - 0x247f
  let mut v316: u64; // q2 | stack - 0x2477
  let mut v317: u64; // d1 | stack - 0x246f
  let mut v318: u64; // q1 | stack - 0x2467
  let mut v319: u64; // d2 | stack - 0x245f
  let mut v320: u64; // q2 | stack - 0x2457
  let mut v321: u64; // d1 | stack - 0x244f
  let mut v322: [u8; 7]; // stack - 0x2098 | stack - 0x2447
  let mut v323: u8; // stack - 0x2091 | stack - 0x2440
  let mut v324: [u8; 7]; // stack - 0x2090 | stack - 0x243f
  let mut v325: u64; // q0 | stack - 0x2089 | stack - 0x2438
  let mut v326: u64; // q1 | stack - 0x2428
  let mut v327: u64; // d0 | stack - 0x2420
  let mut v328: u64; // q0 | stack - 0x2418
  let mut v329: u64; // stack - 0x2410 | x19
  let mut v330: u64; // stack - 0x2408 | x24
  let mut v331: u64; // stack - 0x2400 | x22
  let mut v332: u64; // d0 | stack - 0x23f8 | stack - 0x2da0 | x8
  let mut v333: u8; // stack - 0x23f0 | stack - 0x2d50 | w19 | w8
  let mut v334: [u8; 7]; // stack - 0x23ef
  let mut v335: u8; // stack - 0x23e8
  let mut v336: [u8; 7]; // stack - 0x23e7 | stack - 0x2cd8
  let mut v337: u8; // stack - 0x23e0 | stack - 0x2cd1
  let mut v338: [u8; 7]; // stack - 0x23df | stack - 0x2cd0
  let mut v339: u64; // stack - 0x23d8 | stack - 0x2da8 | x8 | x9
  let mut v340: u64; // stack - 0x23d0 | stack - 0x2db0 | x8
  let mut v341: u64; // stack - 0x23c8 | stack - 0x2db8 | x8 | x9
  let mut v342: u64; // d0 | stack - 0x23c0 | stack - 0x2dd0 | x12 | x8
  let mut v343: u8; // stack - 0x23b8 | stack - 0x2d34 | w11 | w8
  let mut v344: [u8; 7]; // stack - 0x23b7
  let mut v345: u8; // stack - 0x23b0
  let mut v346: [u8; 7]; // stack - 0x23af | stack - 0x2cb8
  let mut v347: u8; // stack - 0x23a8 | stack - 0x2cb1
  let mut v348: [u8; 7]; // stack - 0x23a7 | stack - 0x2cb0
  let mut v349: u64; // d0 | stack - 0x23a0 | stack - 0x2dd8 | x13 | x9
  let mut v350: u64; // q0 | stack - 0x2398 | stack - 0x2de0 | x8
  let mut v351: u64; // stack - 0x2390 | stack - 0x2de8 | x8 | x9
  let mut v352: u64; // d0 | stack - 0x2388 | stack - 0x2dc0 | x8
  let mut v353: u8; // stack - 0x2380 | stack - 0x2d38 | w8
  let mut v354: [u8; 7]; // stack - 0x237f
  let mut v355: u8; // stack - 0x2378
  let mut v356: [u8; 7]; // stack - 0x2377 | stack - 0x2c98
  let mut v357: u8; // stack - 0x2370 | stack - 0x2c91
  let mut v358: [u8; 7]; // stack - 0x236f | stack - 0x2c90
  let mut v359: u64; // d0 | stack - 0x2368 | stack - 0x2dc8 | x8
  let mut v360: u64; // q0 | stack - 0x2360 | stack - 0x2e00 | x8 | x9
  let mut v361: u64; // stack - 0x2358 | stack - 0x2e08 | x8 | x9
  let mut v362: u64; // d0 | stack - 0x2350 | stack - 0x2df0 | x8
  let mut v363: u8; // stack - 0x2348 | stack - 0x2d3c | w8
  let mut v364: [u8; 7]; // stack - 0x2347
  let mut v365: u8; // stack - 0x2340
  let mut v366: [u8; 7]; // stack - 0x233f | stack - 0x2c78
  let mut v367: u8; // stack - 0x2338 | stack - 0x2c71
  let mut v368: [u8; 7]; // stack - 0x2337 | stack - 0x2c70
  let mut v369: u64; // d0 | stack - 0x2330 | stack - 0x2df8 | x8
  let mut v370: u64; // q0 | stack - 0x2328 | stack - 0x2e20 | x8 | x9
  let mut v371: u64; // stack - 0x2320 | stack - 0x2e28 | x8 | x9
  let mut v372: u64; // d0 | stack - 0x2318 | stack - 0x2e10 | x8
  let mut v373: u8; // stack - 0x2310 | stack - 0x2d40 | w8
  let mut v374: [u8; 7]; // stack - 0x230f
  let mut v375: u8; // stack - 0x2308
  let mut v376: [u8; 7]; // stack - 0x2307 | stack - 0x2c58
  let mut v377: u8; // stack - 0x2300 | stack - 0x2c51
  let mut v378: [u8; 7]; // stack - 0x22ff | stack - 0x2c50
  let mut v379: u64; // d0 | stack - 0x22f8 | stack - 0x2e18 | x8
  let mut v380: u64; // q0 | stack - 0x22f0 | stack - 0x2e40 | x8 | x9
  let mut v381: u64; // stack - 0x22e8 | stack - 0x2e48 | x8 | x9
  let mut v382: u64; // d0 | stack - 0x22e0 | stack - 0x2e30 | x8
  let mut v383: u8; // stack - 0x22d8 | stack - 0x2d44 | w8
  let mut v384: [u8; 7]; // stack - 0x22d7
  let mut v385: u8; // stack - 0x22d0
  let mut v386: [u8; 7]; // stack - 0x22cf | stack - 0x2c38
  let mut v387: u8; // stack - 0x22c8 | stack - 0x2c31
  let mut v388: [u8; 7]; // stack - 0x22c7 | stack - 0x2c30
  let mut v389: u64; // d0 | stack - 0x22c0 | stack - 0x2e38 | x8
  let mut v390: u64; // q0 | stack - 0x22b8 | stack - 0x2e60 | x8 | x9
  let mut v391: u64; // stack - 0x22b0 | stack - 0x2e68 | x8 | x9
  let mut v392: u64; // d0 | stack - 0x22a8 | stack - 0x2e50 | x8
  let mut v393: u8; // stack - 0x22a0 | stack - 0x2d48 | w8
  let mut v394: [u8; 7]; // stack - 0x229f
  let mut v395: u8; // stack - 0x2298
  let mut v396: [u8; 7]; // stack - 0x2297 | stack - 0x2c18
  let mut v397: u8; // stack - 0x2290 | stack - 0x2c11
  let mut v398: [u8; 7]; // stack - 0x228f | stack - 0x2c10
  let mut v399: u64; // d0 | stack - 0x2288 | stack - 0x2e58 | x8
  let mut v400: u64; // q0 | stack - 0x2280 | stack - 0x2e80 | x8 | x9
  let mut v401: u64; // stack - 0x2278 | stack - 0x2e88 | x8 | x9
  let mut v402: u64; // d0 | stack - 0x2270 | stack - 0x2e70 | x8
  let mut v403: u8; // stack - 0x2268 | stack - 0x2d4c | w8
  let mut v404: [u8; 7]; // stack - 0x2267
  let mut v405: u8; // stack - 0x2260
  let mut v406: [u8; 7]; // stack - 0x225f | stack - 0x2bf8
  let mut v407: u8; // stack - 0x2258 | stack - 0x2bf1
  let mut v408: [u8; 7]; // stack - 0x2257 | stack - 0x2bf0
  let mut v409: u64; // d0 | stack - 0x2250 | stack - 0x2e78 | x8
  let mut v410: u64; // q0 | stack - 0x2248 | stack - 0x2e98 | x8 | x9
  let mut v411: u64; // stack - 0x2240 | stack - 0x2ea0 | x8 | x9
  let mut v412: *mut u64; // d0 | stack - 0x2238 | stack - 0x2ea8 | x8
  let mut v413: u8; // stack - 0x2230 | stack - 0x2d54 | w11 | w8
  let mut v414: [u8; 7]; // stack - 0x222f
  let mut v415: u8; // stack - 0x2228
  let mut v416: [u8; 7]; // stack - 0x2227 | stack - 0x2bd8
  let mut v417: u8; // stack - 0x2220 | stack - 0x2bd1
  let mut v418: [u8; 7]; // stack - 0x221f | stack - 0x2bd0
  let mut v419: u64; // d0 | stack - 0x2218 | stack - 0x2eb0 | x8 | x9
  let mut v420: u64; // q0 | stack - 0x2210 | stack - 0x2eb8 | x8
  let mut v421: u64; // stack - 0x2208 | stack - 0x2ec0 | x8
  let mut v422: *mut i64; // stack - 0x2200 | stack - 0x2d78 | x27 | x9
  let mut v423: u64; // stack - 0x21f8 | stack - 0x2d90 | x19 | x8
  let mut v424: [u8; 16]; // q0 | stack - 0x21f0 | stack - 0x2890
  let mut v425: [u8; 16]; // q1 | stack - 0x21e0 | stack - 0x2880
  let mut v426: *mut u8; // stack - 0x21d0 | x8
  let mut v427: u64; // stack - 0x21c8 | stack - 0x2ef0 | x0 | x21 | x28
  let mut v428: u32; // stack - 0x21c0 | stack - 0x2d58 | stack - 0xca0 | w8
  let mut v429: u32; // stack - 0x21bc
  let mut v430: u32; // stack - 0x21b8
  let mut v431: u32; // stack - 0x21b4 | stack - 0x2bb8
  let mut v432: u32; // stack - 0x21b0 | stack - 0x2bb4
  let mut v433: u32; // stack - 0x21ac | stack - 0x2bb0
  let mut v434: u64; // q0 | q1 | stack - 0x21a8 | stack - 0x2bac
  let mut v435: u64; // stack - 0x21a0 | stack - 0x2d88 | stack - 0x2ee0 | x0 | x19 | x25
  let mut v436: u64; // stack - 0x2198 | stack - 0x2d70 | stack - 0x2ed8 | x1 | x26
  let mut v437: *mut u64; // stack - 0x2190 | stack - 0x2d60 | x0 | x22 | x27
  let mut v438: u64; // stack - 0x2188
  let mut v439: u64; // d0 | d1 | stack - 0x2180
  let mut v440: u64; // q0 | q1 | stack - 0x2178
  let mut v441: u64; // d1 | d2 | stack - 0x2170
  let mut v442: u64; // q1 | q2 | stack - 0x2168
  let mut v443: u64; // d1 | d3 | stack - 0x2160
  let mut v444: u64; // q1 | q3 | stack - 0x2158
  let mut v445: u64; // d4 | stack - 0x2150
  let mut v446: u64; // q4 | stack - 0x2148
  let mut v447: u64; // d0 | d1 | stack - 0x2140
  let mut v448: u64; // q0 | q1 | stack - 0x2138
  let mut v449: u64; // d1 | d2 | stack - 0x2130
  let mut v450: u64; // q1 | q2 | stack - 0x2128
  let mut v451: u64; // d1 | stack - 0x2120
  let mut v452: [u8; 7]; // stack - 0x2118
  let mut v453: u8; // stack - 0x2111
  let mut v454: u64; // d2 | stack - 0x2110
  let mut v455: [u8; 7]; // stack - 0x2108
  let mut v456: u8; // stack - 0x2101
  let mut v457: [u8; 7]; // stack - 0x2100
  let mut v458: u8; // stack - 0x20f9
  let mut v459: [u8; 7]; // stack - 0x20f8
  let mut v460: u8; // stack - 0x20f1
  let mut v461: [u8; 7]; // stack - 0x20f0
  let mut v462: u8; // stack - 0x20e9
  let mut v463: [u8; 7]; // stack - 0x20e8
  let mut v464: u8; // stack - 0x20e1
  let mut v465: [u8; 7]; // stack - 0x20e0
  let mut v466: u8; // stack - 0x20d9
  let mut v467: [u8; 7]; // stack - 0x20d8
  let mut v468: u8; // stack - 0x20d1
  let mut v469: [u8; 7]; // stack - 0x20d0
  let mut v470: u8; // stack - 0x20c9
  let mut v471: [u8; 7]; // stack - 0x20c8
  let mut v472: u8; // stack - 0x20c1
  let mut v473: [u8; 7]; // stack - 0x20c0
  let mut v474: u8; // stack - 0x20b9
  let mut v475: [u8; 7]; // stack - 0x20b8
  let mut v476: u8; // stack - 0x20b1
  let mut v477: [u8; 7]; // stack - 0x20b0
  let mut v478: u8; // stack - 0x20a9
  let mut v479: [u8; 7]; // stack - 0x20a8
  let mut v480: u8; // stack - 0x20a1
  let mut v481: [u8; 7]; // stack - 0x20a0
  let mut v482: u8; // stack - 0x2099
  let mut v483: [u8; 7]; // stack - 0x2098
  let mut v484: u8; // stack - 0x2091
  let mut v485: [u8; 7]; // stack - 0x2090
  let mut v486: u64; // q0 | stack - 0x2089
  let mut v487: *mut *const (); // q0 | stack - 0x2058 | stack - 0x2b88 | stack - 0xc98
  let mut v488: u64; // d1 | stack - 0x2050 | stack - 0x2b80 | stack - 0xc90
  let mut v489: u64; // q1 | stack - 0x2048 | stack - 0x2b78
  let mut v490: u64; // d0 | d2 | stack - 0x2040 | stack - 0x2218 | stack - 0x2b70
  let mut v491: u64; // q0 | q2 | stack - 0x2038 | stack - 0x2210 | stack - 0x2b68
  let mut v492: u64; // d1 | d3 | stack - 0x2030 | stack - 0x2208 | stack - 0x2b60 | x8
  let mut v493: u64; // q1 | q3 | stack - 0x2028 | stack - 0x2b58
  let mut v494: u64; // d0 | stack - 0x2020 | stack - 0x2b50
  let mut v495: u64; // q0 | stack - 0x2018 | stack - 0x2b48
  let mut v496: u64; // d1 | stack - 0x2010 | stack - 0x2b40
  let mut v497: u64; // q1 | stack - 0x2008 | stack - 0x2b38
  let mut v498: u64; // d0 | d2 | stack - 0x2000 | stack - 0x2b30
  let mut v499: u64; // q0 | q2 | stack - 0x1ff8 | stack - 0x2b28
  let mut v500: u64; // d1 | d3 | stack - 0x1ff0 | stack - 0x2b20
  let mut v501: u64; // q1 | q3 | stack - 0x1fe8 | stack - 0x2b18
  let mut v502: u64; // d0 | stack - 0x1fe0 | stack - 0x2b10
  let mut v503: u64; // q0 | stack - 0x1fd8 | stack - 0x2b08
  let mut v504: u64; // d1 | stack - 0x1fd0 | stack - 0x2b00
  let mut v505: u64; // q1 | stack - 0x1fc8 | stack - 0x2af8
  let mut v506: u64; // d0 | stack - 0x1fc0 | stack - 0x2af0
  let mut v507: u64; // q0 | stack - 0x1fb8 | stack - 0x2ae8
  let mut v508: u64; // d1 | stack - 0x1fb0 | stack - 0x2ae0
  let mut v509: u64; // q1 | stack - 0x1fa8 | stack - 0x2ad8
  let mut v510: u64; // d0 | stack - 0x1fa0 | stack - 0x2ad0
  let mut v511: u64; // q0 | stack - 0x1f98 | stack - 0x2ac8
  let mut v512: u64; // d1 | stack - 0x1f90 | stack - 0x2ac0
  let mut v513: u64; // q1 | stack - 0x1f88 | stack - 0x2ab8
  let mut v514: u64; // d0 | stack - 0x1f80 | stack - 0x2ab0
  let mut v515: u64; // q0 | stack - 0x1f78 | stack - 0x2aa8
  let mut v516: u64; // d1 | stack - 0x1f70 | stack - 0x2aa0
  let mut v517: u64; // q1 | stack - 0x1f68 | stack - 0x2a98
  let mut v518: i64; // stack - 0x1698 | x0
  let mut v519: u64; // q1 | stack - 0x1678
  let mut v520: [u8; 16]; // q2 | stack - 0x1670
  let mut v521: u64; // q0 | stack - 0x1658 | stack - 0x2a88
  let mut v522: u64; // d1 | stack - 0x1650 | stack - 0x2a80
  let mut v523: u64; // q1 | stack - 0x1648 | stack - 0x2a78
  let mut v524: i64; // d0 | d2 | stack - 0x1640 | stack - 0x2a70
  let mut v525: i64; // q0 | q2 | stack - 0x1638 | stack - 0x2a68
  let mut v526: u64; // d1 | d3 | stack - 0x1630 | stack - 0x2a60
  let mut v527: u64; // q1 | q3 | stack - 0x1628 | stack - 0x2a58
  let mut v528: u64; // d0 | stack - 0x1620 | stack - 0x2a50
  let mut v529: u64; // q0 | stack - 0x1618 | stack - 0x2a48
  let mut v530: u64; // d1 | stack - 0x1610 | stack - 0x2a40
  let mut v531: u64; // q1 | stack - 0x1608 | stack - 0x2a38
  let mut v532: u64; // d0 | d2 | stack - 0x1600 | stack - 0x2a30
  let mut v533: u64; // q0 | q2 | stack - 0x15f8 | stack - 0x2a28
  let mut v534: u64; // d1 | d3 | stack - 0x15f0 | stack - 0x2a20
  let mut v535: u64; // q1 | q3 | stack - 0x15e8 | stack - 0x2a18
  let mut v536: u64; // d0 | stack - 0x15e0 | stack - 0x2a10
  let mut v537: u64; // q0 | stack - 0x15d8 | stack - 0x2a08
  let mut v538: u64; // d1 | stack - 0x15d0 | stack - 0x2a00
  let mut v539: u64; // q1 | stack - 0x15c8 | stack - 0x29f8
  let mut v540: u64; // d0 | stack - 0x15c0 | stack - 0x29f0
  let mut v541: u64; // q0 | stack - 0x15b8 | stack - 0x29e8
  let mut v542: u64; // d1 | stack - 0x15b0 | stack - 0x29e0
  let mut v543: u64; // q1 | stack - 0x15a8 | stack - 0x29d8
  let mut v544: u64; // d0 | stack - 0x15a0 | stack - 0x29d0
  let mut v545: u64; // q0 | stack - 0x1598 | stack - 0x29c8
  let mut v546: u64; // d1 | stack - 0x1590 | stack - 0x29c0
  let mut v547: u64; // q1 | stack - 0x1588 | stack - 0x29b8
  let mut v548: u64; // d0 | stack - 0x1580 | stack - 0x29b0
  let mut v549: u64; // q0 | stack - 0x1578 | stack - 0x29a8
  let mut v550: u64; // d1 | stack - 0x1570 | stack - 0x29a0
  let mut v551: u64; // q1 | stack - 0x1568 | stack - 0x2998
  let mut v552: u64; // stack - 0x1060
  let mut v553: u32; // stack - 0xc9c
  let mut v554: u32; // stack - 0xc98
  let mut v555: u32; // stack - 0x2bd1 | stack - 0x2c31 | stack - 0x2c91 | stack - 0x2cb1 | stack - 0x2cd1 | stack - 0xc91 | stack - 0xc94
  let mut v556: u32; // stack - 0xc90
  let mut v557: u32; // stack - 0xc8c
  let mut v558: u64; // q0 | q1 | q2 | ram 0x1073976c8 | stack - 0x2048 | stack - 0x2978 | stack - 0xc88
  let mut v559: *mut u8; // d0 | d2 | stack - 0xc80
  let mut v560: u64; // d0 | q0 | q1 | q2 | ram 0x1073974e0 | stack - 0x1658 | stack - 0x1678 | stack - 0xc78
  let mut v561: [u8; 16]; // d1 | q0 | q1 | q2 | ram 0x1073974e8 | stack - 0x1670 | stack - 0x2960 | stack - 0xc70
  let mut v562: [u8; 16]; // d0 | q0 | ram 0x10829c078 | stack - 0xc58 | stack - 0xc60
  let mut v563: u64; // d1 | stack - 0x2940 | stack - 0xc50
  let mut v564: *mut u8; // q1 | stack - 0x2938 | stack - 0xc48
  let mut v565: [u8; 16]; // d0 | q0 | q2 | stack - 0xc40
  let mut v566: [u8; 16]; // d1 | q1 | q3 | stack - 0xc30
  let mut v567: u64; // d0 | stack - 0x2910 | stack - 0xc20
  let mut v568: u64; // q0 | stack - 0x2908 | stack - 0xc18
  let mut v569: u64; // d1 | stack - 0x2900 | stack - 0xc10
  let mut v570: u64; // q1 | stack - 0x28f8 | stack - 0xc08
  let mut v571: u64; // d0 | stack - 0x28f0 | stack - 0xc00
  let mut v572: u64; // q0 | stack - 0x28e8 | stack - 0xbf8
  let mut v573: u64; // d1 | stack - 0x28e0 | stack - 0xbf0
  let mut v574: u64; // q1 | stack - 0x28d8 | stack - 0xbe8
  let mut v575: u64; // d0 | stack - 0x28d0 | stack - 0xbe0
  let mut v576: u64; // q0 | stack - 0x28c8 | stack - 0xbd8
  let mut v577: u64; // d1 | stack - 0x28c0 | stack - 0xbd0
  let mut v578: u64; // q1 | stack - 0x28b8 | stack - 0xbc8
  let mut v579: u64; // d0 | stack - 0x28b0 | stack - 0xbc0
  let mut v580: u64; // q0 | stack - 0x28a8 | stack - 0xbb8
  let mut v581: u64; // d1 | stack - 0x28a0 | stack - 0xbb0
  let mut v582: u64; // q1 | stack - 0x2898 | stack - 0xba8
  let mut v583: u8; // stack - 0x2ba1 | stack - 0x2ee | w8
  let mut v584: u64; // q0 | stack - 0x2d8
  let mut v585: u64; // d1 | stack - 0x2d0
  let mut v586: u64; // q1 | stack - 0x2c8
  let mut v587: u64; // stack - 0x23c8 | stack - 0x2b0 | x9
  let mut v588: u64; // q0 | stack - 0x298
  let mut v589: u64; // d1 | stack - 0x290
  let mut v590: u64; // q1 | stack - 0x288
  let mut v591: u64; // d0 | stack - 0x23a0 | stack - 0x280
  let mut v592: u64; // q0 | stack - 0x2398 | stack - 0x278
  let mut v593: u64; // stack - 0x2390 | stack - 0x270 | x9
  let mut v594: u64; // q0 | stack - 0x258
  let mut v595: u64; // d1 | stack - 0x250
  let mut v596: u64; // q1 | stack - 0x248
  let mut v597: u64; // d0 | stack - 0x2368 | stack - 0x240
  let mut v598: u64; // q0 | stack - 0x2360 | stack - 0x238
  let mut v599: u64; // stack - 0x230 | stack - 0x2358 | x9
  let mut v600: u64; // q0 | stack - 0x218
  let mut v601: u64; // d1 | stack - 0x210
  let mut v602: u64; // q1 | stack - 0x208
  let mut v603: u64; // d0 | stack - 0x200 | stack - 0x2330
  let mut v604: u64; // q0 | stack - 0x1f8 | stack - 0x2328
  let mut v605: u64; // stack - 0x1f0 | stack - 0x2320 | x9
  let mut v606: u64; // q0 | stack - 0x1d8
  let mut v607: u64; // d1 | stack - 0x1d0
  let mut v608: u64; // q1 | stack - 0x1c8
  let mut v609: u64; // d0 | stack - 0x1c0 | stack - 0x22f8
  let mut v610: u64; // q0 | stack - 0x1b8 | stack - 0x22f0
  let mut v611: u64; // stack - 0x1b0 | stack - 0x22e8 | x9
  let mut v612: u64; // q0 | stack - 0x198
  let mut v613: u64; // d1 | stack - 0x190
  let mut v614: u64; // q1 | stack - 0x188
  let mut v615: u64; // d0 | stack - 0x180 | stack - 0x22c0
  let mut v616: u64; // q0 | stack - 0x178 | stack - 0x22b8
  let mut v617: u64; // stack - 0x170 | stack - 0x22b0 | x9
  let mut v618: u64; // q0 | stack - 0x158
  let mut v619: u64; // d1 | stack - 0x150
  let mut v620: u64; // q1 | stack - 0x148
  let mut v621: u64; // d0 | stack - 0x140 | stack - 0x2288
  let mut v622: u64; // q0 | stack - 0x138 | stack - 0x2280
  let mut v623: u64; // stack - 0x130 | stack - 0x2278 | x9
  let mut v624: u64; // q0 | stack - 0x118
  let mut v625: u64; // d1 | stack - 0x110
  let mut v626: u64; // q1 | stack - 0x108
  let mut v627: u64; // d0 | stack - 0x100 | stack - 0x2250
  let mut v628: u64; // q0 | stack - 0x2248 | stack - 0xf8
  let mut v629: u64; // stack - 0x2240 | stack - 0xf0 | x9
  let mut v630: i64; // q0 | stack - 0x2858 | stack - 0xd8
  let mut v631: i64; // stack - 0x2850 | stack - 0xd0 | x8
  let mut v632: u64; // q0 | stack - 0xb8
  let mut v633: u64; // d1 | stack - 0xb0
  let mut v634: u64; // q1 | stack - 0x21a8 | stack - 0xa8
  let mut v635: [u8; 16]; // q1 | stack - 0x21e0 | stack - 0x90
  
  v552 = 0;
  v88 = &mut v62;
  v62 = core::ptr::null_mut__;
  v90 = a2[0x96] + (*((a2[0x97] + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0);
  (**((a2[0x97] + 0x18) as *mut *mut *const ()))(&mut v63,v90 + 0x10);
  if CONCAT44(v555,v554) != -0x7babe41b2c9fd493 || CONCAT44(v553,v63) != 0xdb499d545873524 {
    if dat_109a3e0f8 != 0 {
      v62 = &mut a2[0x94];
      v487 = __RNvXsV_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCs5yj3heXl1W2_12delta_common;
      v65 = 0;
      v563 = 0x1093b9b96;
      v553 = 0;
      v63 = 0;
      v555 = 1;
      v554 = 0x829c294;
      v557 = ((dat_1073976c0 as u64) >> 0x20) as u32;
      v556 = dat_1073976c0 as u32;
      v558 = dat_1073976c8;
      v559 = _crates_delta_common_src_thread_formatter_rs_;
      v560 = dat_1073974e0;
      v561._8_8_ = _delta_common::thread_formatterunexpected_end_of_inputunexpected_end_of_input_while_reading_MessagePack_value_ as u64;
      v561._0_8_ = dat_1073974e8;
      v562._8_8_ = dat_10829c078;
      v562._0_8_ = 0x1e;
      v565._8_8_ = 0x109766d00;
      v565._0_8_ = &mut v65 as u64;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v66,&mut v63);
    }
    *a0 = 0;
    return;
  }
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v63,a1 as i64 + 8);
  v15[0]._4_4_ = v553;
  v15[0]._0_4_ = v63;
  v15[0]._8_4_ = v554;
  v15[0]._12_4_ = v555;
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&mut v63,a3);
  if *(&mut a2[0x98] as *mut u8) & 0xfd != 0 { // branch-flip
    v89 = *(*((a2 as i64 + 0x4c1) as *mut [u8; 16]) as *mut i64);
    v93 = *((a2 as i64 + 0x4c9) as *mut i64);
    v107 = *((a2 as i64 + 0x4c1) as *mut [u8; 16]);
    if v63 as u8 != b'\0' {
      if CONCAT17(v556 as u8,CONCAT43(v555,v554._1_3_)) == v93 && CONCAT17(v554 as u8,CONCAT43(v553,v63._1_3_)) == v89 {
        /* kuna: unstructured goto to label_103ac1ec8 */ panic!("kuna: unstructured goto to label_103ac1ec8");
      }
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v62,v15);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v65,&mut v62);
    v553 = ((v62 as u64) >> 0x20) as u32;
    v63 = SUB84(v62,0);
    v555 = ((v487 as u64) >> 0x20) as u32;
    v554 = SUB84(v487,0);
    v557 = ((v488 as u64) >> 0x20) as u32;
    v556 = v488 as u32;
    v558 = v489;
    v14._8_8_ = v523;
    v14._0_8_ = v522;
    v559 = v65 as *mut u8;
    v560 = v521;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v106 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
    if v106 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10829c38b,4,0x10829c400,0x36,0x109763a70); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v106[4] = CONCAT44(v557,v556);
    v106[5] = v558;
    v106[6] = v559 as u64;
    v106[7] = v560;
    v106[8] = v561._0_8_;
    v106[9] = v561._8_8_;
    v106[10] = v562._0_8_;
    v106[0xb] = v562._8_8_;
    *v106 = 1;
    v106[1] = 1;
    v106[2] = CONCAT44(v553,v63);
    v106[3] = CONCAT44(v555,v554);
    v106[0xc] = dat_10829c080;
    v106[0xd] = v89;
    v106[0xe] = v93;
  }
  else {
// label_103ac1ec8:
    v106 = core::ptr::null_mut__;
  }
  v64 = 0;
  v148 = 8;
  v149 = 0;
  if *((v90 + 0x70) as *mut u8) != 0xff {
    v91 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapmNtCs7898a2wKblg_16terminal_display16TerminalStyleRowE7changesCs5yj3heXl1W2_12delta_common(v90 + 0x68,a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *((v90 + 0x90) as *mut u8) != 0xff {
    v91 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapmNtCs7898a2wKblg_16terminal_display16TerminalStyleRowE7changesCs5yj3heXl1W2_12delta_common(v90 + 0x88,a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *((v90 + 0xb0) as *mut u8) != 0xff {
    v91 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v90 + 0xa8,a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *(&mut a2[0x85] as *mut u8) != 0xff {
    v91 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x84],a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *(&mut a2[0x89] as *mut u8) != 0xff {
    v91 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x88],a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *((v90 + 0xd0) as *mut u8) != 0xff {
    v91 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v90 + 200,a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *(&mut a2[0x8d] as *mut u8) != 0xff {
    v91 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x8c],a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  if *(&mut a2[0x91] as *mut u8) != 0xff {
    v91 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x90],a3);
    v89 = v149;
    if v149 == v64 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeEEE8grow_oneB1H_(&mut v64);
    }
    *((v148 + v89 * 8) as *mut u64) = v91;
    v149 = v89 + 1;
  }
  v2 = *((v90 + 0x70) as *mut u8);
  if v2 != 0xff { // branch-flip
    v144 = *((v90 + 0x68) as *mut u64);
    v107 = *((v90 + 0x71) as *mut [u8; 16]);
    v554 = SUB164(v107,8);
    v553 = SUB164(v107,4);
    v63 = SUB164(v107,0);
    v91 = *((v90 + 0x80) as *mut u64);
    v557._0_3_ = ((v91 as u64) >> 0x28) as [u8; 3];
    v556 = ((v91 as u64) >> 8) as u32;
    v555._0_3_ = SUB163(v107,0xc);
    v555._3_1_ = v91 as u8;
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v143 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v142 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v141 = *v94;
    v16._12_4_ = v555;
    v16._0_12_ = SUB1612(v107,0);
    v151 = SUB167(v16._0_16_,8);
    v150 = SUB168(v107,0);
    v153 = ((v91 as u64) >> 8) as [u8; 7];
    v3 = *((v90 + 0x90) as *mut u8);
    v152 = v555._3_1_;
    if v3 == 0xff {
      /* kuna: unstructured goto to label_103ac26f4 */ panic!("kuna: unstructured goto to label_103ac26f4");
    }
// label_103ac219c:
    v138 = *((v90 + 0x88) as *mut u64);
    v107 = *((v90 + 0x91) as *mut [u8; 16]);
    v554 = SUB164(v107,8);
    v553 = SUB164(v107,4);
    v63 = SUB164(v107,0);
    v91 = *((v90 + 0xa0) as *mut u64);
    v557._0_3_ = ((v91 as u64) >> 0x28) as [u8; 3];
    v556 = ((v91 as u64) >> 8) as u32;
    v555._0_3_ = SUB163(v107,0xc);
    v555._3_1_ = v91 as u8;
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v137 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v136 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v135 = *v94;
    v17._12_4_ = v555;
    v17._0_12_ = SUB1612(v107,0);
    v155 = SUB167(v17._0_16_,8);
    v154 = SUB168(v107,0);
    v157 = ((v91 as u64) >> 8) as [u8; 7];
    v4 = *((v90 + 0xb0) as *mut u8);
    v156 = v555._3_1_;
    if v4 == 0xff {
      /* kuna: unstructured goto to label_103ac2708 */ panic!("kuna: unstructured goto to label_103ac2708");
    }
// label_103ac2230:
    v140 = *((v90 + 0xa8) as *mut u64);
    v107 = *((v90 + 0xb1) as *mut [u8; 16]);
    v554 = SUB164(v107,8);
    v553 = SUB164(v107,4);
    v63 = SUB164(v107,0);
    v91 = *((v90 + 0xc0) as *mut u64);
    v557._0_3_ = ((v91 as u64) >> 0x28) as [u8; 3];
    v556 = ((v91 as u64) >> 8) as u32;
    v555._0_3_ = SUB163(v107,0xc);
    v555._3_1_ = v91 as u8;
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v139 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v132 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v131 = *v94;
    v18._12_4_ = v555;
    v18._0_12_ = SUB1612(v107,0);
    v159 = SUB167(v18._0_16_,8);
    v158 = SUB168(v107,0);
    v161 = ((v91 as u64) >> 8) as [u8; 7];
    v5 = *(&mut a2[0x85] as *mut u8);
    v160 = v555._3_1_;
    if v5 == 0xff {
      /* kuna: unstructured goto to label_103ac2718 */ panic!("kuna: unstructured goto to label_103ac2718");
    }
// label_103ac22c0:
    v134 = a2[0x84];
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v133 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v128 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v127 = *v94;
    v163 = SUB167(*((a2 as i64 + 0x429) as *mut [u8; 16]),8);
    v162 = SUB168(*((a2 as i64 + 0x429) as *mut [u8; 16]),0);
    v165 = ((a2[0x87] as u64) >> 8) as [u8; 7];
    v164 = a2[0x87] as u8;
    v6 = *(&mut a2[0x89] as *mut u8);
    if v6 == 0xff {
      /* kuna: unstructured goto to label_103ac2728 */ panic!("kuna: unstructured goto to label_103ac2728");
    }
// label_103ac2344:
    v130 = a2[0x88];
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v129 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v124 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v123 = *v94;
    v167 = SUB167(*((a2 as i64 + 0x449) as *mut [u8; 16]),8);
    v166 = SUB168(*((a2 as i64 + 0x449) as *mut [u8; 16]),0);
    v169 = ((a2[0x8b] as u64) >> 8) as [u8; 7];
    v168 = a2[0x8b] as u8;
    v7 = *((v90 + 0xd0) as *mut u8);
    if v7 == 0xff {
      /* kuna: unstructured goto to label_103ac2738 */ panic!("kuna: unstructured goto to label_103ac2738");
    }
// label_103ac23c8:
    v126 = *((v90 + 200) as *mut u64);
    v107 = *((v90 + 0xd1) as *mut [u8; 16]);
    v554 = SUB164(v107,8);
    v553 = SUB164(v107,4);
    v63 = SUB164(v107,0);
    v91 = *((v90 + 0xe0) as *mut u64);
    v557._0_3_ = ((v91 as u64) >> 0x28) as [u8; 3];
    v556 = ((v91 as u64) >> 8) as u32;
    v555._0_3_ = SUB163(v107,0xc);
    v555._3_1_ = v91 as u8;
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v125 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v120 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v119 = *v94;
    v19._12_4_ = v555;
    v19._0_12_ = SUB1612(v107,0);
    v171 = SUB167(v19._0_16_,8);
    v170 = SUB168(v107,0);
    v173 = ((v91 as u64) >> 8) as [u8; 7];
    v8 = *(&mut a2[0x8d] as *mut u8);
    v172 = v555._3_1_;
    if v8 == 0xff {
      /* kuna: unstructured goto to label_103ac2748 */ panic!("kuna: unstructured goto to label_103ac2748");
    }
// label_103ac2458:
    v122 = a2[0x8c];
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v121 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v116 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v115 = *v94;
    v175 = SUB167(*((a2 as i64 + 0x469) as *mut [u8; 16]),8);
    v174 = SUB168(*((a2 as i64 + 0x469) as *mut [u8; 16]),0);
    v177 = ((a2[0x8f] as u64) >> 8) as [u8; 7];
    v176 = a2[0x8f] as u8;
    v9 = *(&mut a2[0x91] as *mut u8);
    if v9 != 0xff {
      /* kuna: unstructured goto to label_103ac24dc */ panic!("kuna: unstructured goto to label_103ac24dc");
    }
// label_103ac2758:
    if *((v90 + 0x110) as *mut u8) == 0xff {
      /* kuna: unstructured goto to label_103ac2764 */ panic!("kuna: unstructured goto to label_103ac2764");
    }
// label_103ac255c:
    v114 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(v90 + 0x108,a3);
    v10 = *((v90 + 0x110) as *mut u8);
    if v10 != 0xff {
      v94 = *((v90 + 0x108) as *mut *mut u64);
      v557._0_3_ = ((*((v90 + 0x120) as *mut u64) as u64) >> 0x28) as [u8; 3];
      v556 = ((*((v90 + 0x120) as *mut u64) as u64) >> 8) as u32;
      v107 = *((v90 + 0x111) as *mut [u8; 16]);
      v555 = SUB164(v107,0xc);
      v56 = v555;
      v554 = SUB164(v107,8);
      v553 = SUB164(v107,4);
      v63 = SUB164(v107,0);
      v95 = *((a3 as i64 + 0x10) as *mut *mut u64);
      v99 = *v95 as *mut i64;
      v89 = *v99;
      *v99 = v89 + 1;
      if v89 < 0 {
        (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
        return;
      }
      v91 = *v95;
      v95 = *((a3 as i64 + 0x18) as *mut *mut u64);
      v100 = *v95 as *mut u64;
      v102 = *v100;
      *v100 = v102 + 1;
      if 0xffffffffffffffff <= v102 {
        (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
        return;
      }
      v96 = *v95;
      v95 = *((a3 as i64 + 0x20) as *mut *mut u64);
      v99 = *v95 as *mut i64;
      v89 = *v99;
      *v99 = v89 + 1;
      if v89 < 0 {
        (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
        return;
      }
      v97 = *v95;
      v183 = SUB167(v107,8);
      v182 = SUB168(v107,0);
      v555._3_1_ = SUB161(v107,0xf);
      v185 = (CONCAT35(v557 as [u8; 3],CONCAT41(v556,v555._3_1_)) >> 8) as [u8; 7];
      v147 = 1;
      v1 = *((v90 + 0x150) as *mut i32);
      /* kuna: unstructured goto to label_103ac2778 */ panic!("kuna: unstructured goto to label_103ac2778");
    }
    v147 = 1;
    v11 = 0xff;
    v10 = 0xff;
    if *((v90 + 0x150) as *mut i32) != 0 {
      /* kuna: unstructured goto to label_103ac285c */ panic!("kuna: unstructured goto to label_103ac285c");
    }
// label_103ac2614:
    v146 = 0;
    v107 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 as i64 + 0x28,*((a1 as i64 + 0x28) as *mut u32),*((a1 as i64 + 0x2c) as *mut u32));
    v93 = SUB168(v107,8);
    v89 = SUB168(v107,0);
  }
  else {
    v3 = *((v90 + 0x90) as *mut u8);
    if v3 != 0xff {
      /* kuna: unstructured goto to label_103ac219c */ panic!("kuna: unstructured goto to label_103ac219c");
    }
// label_103ac26f4:
    v4 = *((v90 + 0xb0) as *mut u8);
    if v4 != 0xff {
      /* kuna: unstructured goto to label_103ac2230 */ panic!("kuna: unstructured goto to label_103ac2230");
    }
// label_103ac2708:
    v5 = *(&mut a2[0x85] as *mut u8);
    if v5 != 0xff {
      /* kuna: unstructured goto to label_103ac22c0 */ panic!("kuna: unstructured goto to label_103ac22c0");
    }
// label_103ac2718:
    v6 = *(&mut a2[0x89] as *mut u8);
    if v6 != 0xff {
      /* kuna: unstructured goto to label_103ac2344 */ panic!("kuna: unstructured goto to label_103ac2344");
    }
// label_103ac2728:
    v7 = *((v90 + 0xd0) as *mut u8);
    if v7 != 0xff {
      /* kuna: unstructured goto to label_103ac23c8 */ panic!("kuna: unstructured goto to label_103ac23c8");
    }
// label_103ac2738:
    v8 = *(&mut a2[0x8d] as *mut u8);
    if v8 != 0xff {
      /* kuna: unstructured goto to label_103ac2458 */ panic!("kuna: unstructured goto to label_103ac2458");
    }
// label_103ac2748:
    v9 = *(&mut a2[0x91] as *mut u8);
    if v9 == 0xff {
      /* kuna: unstructured goto to label_103ac2758 */ panic!("kuna: unstructured goto to label_103ac2758");
    }
// label_103ac24dc:
    v118 = a2[0x90];
    v94 = *((a3 as i64 + 0x10) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v117 = *v94;
    v94 = *((a3 as i64 + 0x18) as *mut *mut u64);
    v100 = *v94 as *mut u64;
    v102 = *v100;
    *v100 = v102 + 1;
    if 0xffffffffffffffff <= v102 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v113 = *v94;
    v94 = *((a3 as i64 + 0x20) as *mut *mut u64);
    v99 = *v94 as *mut i64;
    v89 = *v99;
    *v99 = v89 + 1;
    if v89 < 0 {
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
    v112 = *v94;
    v179 = SUB167(*((a2 as i64 + 0x489) as *mut [u8; 16]),8);
    v178 = SUB168(*((a2 as i64 + 0x489) as *mut [u8; 16]),0);
    v181 = ((a2[0x93] as u64) >> 8) as [u8; 7];
    v180 = a2[0x93] as u8;
    if *((v90 + 0x110) as *mut u8) != 0xff {
      /* kuna: unstructured goto to label_103ac255c */ panic!("kuna: unstructured goto to label_103ac255c");
    }
// label_103ac2764:
    v147 = 0;
    v10 = 0xff;
    v1 = *((v90 + 0x150) as *mut i32);
// label_103ac2778:
    if v1 == 0 {
      /* kuna: unstructured goto to label_103ac2614 */ panic!("kuna: unstructured goto to label_103ac2614");
    }
// label_103ac285c:
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v63,v90 + 0x150);
    v146 = v63;
    v186 = CONCAT44(v554,v553);
    v187 = v555;
    v190 = v558;
    v189 = v557;
    v188 = v556;
    v107 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 as i64 + 0x28,*((a1 as i64 + 0x28) as *mut u32),*((a1 as i64 + 0x2c) as *mut u32));
    v93 = SUB168(v107,8);
    v89 = SUB168(v107,0);
  }
  if v89 != 0 {
    (**((v93 + 0x18) as *mut *mut *const ()))(&mut v63);
    if CONCAT44(v555,v554) == -0x7c2c26d3be020798 && CONCAT44(v553,v63) == -0x5a737e72ff623c4f {
      v107 = __RNvMNtCs8Xwf1g8Uyxg_8tools_ui22thread_terminal_layoutNtB2_20ThreadTerminalLayout19terminal_controller(v89,v90 + 0x10);
      v70 = *((v90 + 0x181) as *mut u8);
      if *((v90 + 0x10) as *mut i64) != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v63,v90 + 0x10);
        v145 = CONCAT44(v553,v63);
        v191 = CONCAT44(v555,v554);
        v192 = CONCAT44(v557,v556);
      }
      else {
        v145 = 0xffffffffffffffff;
      }
      v216 = a2[0x18];
      v217 = a2[0x19];
      v218 = a2[0x1a];
      v219 = a2[0x1b];
      v220 = a2[0x1c];
      v221 = a2[0x1d];
      v222 = a2[0x1e];
      v223 = a2[0x1f];
      v208 = a2[0x10];
      v209 = a2[0x11];
      v210 = a2[0x12];
      v211 = a2[0x13];
      v212 = a2[0x14];
      v213 = a2[0x15];
      v214 = a2[0x16];
      v215 = a2[0x17];
      v69 = *a2 as *mut u64;
      v193 = a2[1];
      v194 = a2[2];
      v195 = a2[3];
      v196 = a2[4];
      v197 = a2[5];
      v198 = a2[6];
      v199 = a2[7];
      v200 = a2[8];
      v201 = a2[9];
      v202 = a2[10];
      v203 = a2[0xb];
      v204 = a2[0xc];
      v205 = a2[0xd];
      v206 = a2[0xe];
      v207 = a2[0xf];
      v248 = a2[0x38];
      v249 = a2[0x39];
      v250 = a2[0x3a];
      v251 = a2[0x3b];
      v252 = a2[0x3c];
      v253 = a2[0x3d];
      v254 = a2[0x3e];
      v255 = a2[0x3f];
      v240 = a2[0x30];
      v241 = a2[0x31];
      v242 = a2[0x32];
      v243 = a2[0x33];
      v244 = a2[0x34];
      v245 = a2[0x35];
      v246 = a2[0x36];
      v247 = a2[0x37];
      v224 = a2[0x20];
      v225 = a2[0x21];
      v226 = a2[0x22];
      v227 = a2[0x23];
      v228 = a2[0x24];
      v229 = a2[0x25];
      v230 = a2[0x26];
      v231 = a2[0x27];
      v232 = a2[0x28];
      v233 = a2[0x29];
      v234 = a2[0x2a];
      v235 = a2[0x2b];
      v236 = a2[0x2c];
      v237 = a2[0x2d];
      v238 = a2[0x2e];
      v239 = a2[0x2f];
      v278 = a2[0x58];
      v279 = a2[0x59];
      v280 = a2[0x5a];
      v281 = a2[0x5b];
      v282 = a2[0x5c];
      v283 = a2[0x5d];
      v284 = a2[0x5e];
      v285 = a2[0x5f];
      v270 = a2[0x50];
      v271 = a2[0x51];
      v272 = a2[0x52];
      v273 = a2[0x53];
      v274 = a2[0x54];
      v275 = a2[0x55];
      v276 = a2[0x56];
      v277 = a2[0x57];
      v256 = a2[0x40];
      v257 = a2[0x41];
      v258 = a2[0x42];
      v259 = a2[0x43];
      v92 = *(*(&mut a2[0x44] as *mut [u8; 16]) as *mut u64);
      v103 = a2[0x45];
      v260._0_16_ = *(&mut a2[0x44] as *mut [u8; 16]);
      v261._0_16_ = *(&mut a2[0x46] as *mut [u8; 16]);
      v557 = ((v258 as u64) >> 0x20) as u32;
      v556 = v258 as u32;
      v553 = ((v256 as u64) >> 0x20) as u32;
      v63 = v256 as u32;
      v555 = ((v257 as u64) >> 0x20) as u32;
      v554 = v257 as u32;
      v262 = *(*(&mut a2[0x48] as *mut [u8; 16]) as *mut u64);
      v263 = a2[0x49];
      v14._0_16_ = *(&mut a2[0x48] as *mut [u8; 16]);
      v264 = a2[0x4a];
      v265 = a2[0x4b];
      v16._0_16_ = *(&mut a2[0x4c] as *mut [u8; 16]);
      v17._0_16_ = *(&mut a2[0x4e] as *mut [u8; 16]);
      v11 = *(&mut a2[0x60] as *mut u8);
      if v11 != 0xff {
        v473 = ((a2[0x78] as u64) >> 8) as [u8; 7];
        v472 = a2[0x78] as u8;
        v475 = ((a2[0x79] as u64) >> 8) as [u8; 7];
        v474 = a2[0x79] as u8;
        v477 = ((a2[0x7a] as u64) >> 8) as [u8; 7];
        v476 = a2[0x7a] as u8;
        v479 = ((a2[0x7b] as u64) >> 8) as [u8; 7];
        v478 = a2[0x7b] as u8;
        v481 = ((a2[0x7c] as u64) >> 8) as [u8; 7];
        v480 = a2[0x7c] as u8;
        v483 = ((a2[0x7d] as u64) >> 8) as [u8; 7];
        v482 = a2[0x7d] as u8;
        v486 = a2[0x7f];
        v485 = ((a2[0x7e] as u64) >> 8) as [u8; 7];
        v484 = a2[0x7e] as u8;
        v457 = ((a2[0x70] as u64) >> 8) as [u8; 7];
        v456 = a2[0x70] as u8;
        v459 = ((a2[0x71] as u64) >> 8) as [u8; 7];
        v458 = a2[0x71] as u8;
        v461 = ((a2[0x72] as u64) >> 8) as [u8; 7];
        v460 = a2[0x72] as u8;
        v463 = ((a2[0x73] as u64) >> 8) as [u8; 7];
        v462 = a2[0x73] as u8;
        v465 = ((a2[0x74] as u64) >> 8) as [u8; 7];
        v464 = a2[0x74] as u8;
        v467 = ((a2[0x75] as u64) >> 8) as [u8; 7];
        v466 = a2[0x75] as u8;
        v469 = ((a2[0x76] as u64) >> 8) as [u8; 7];
        v468 = a2[0x76] as u8;
        v471 = ((a2[0x77] as u64) >> 8) as [u8; 7];
        v470 = a2[0x77] as u8;
        v439 = *((a2 as i64 + 0x301) as *mut u64);
        v440 = *((a2 as i64 + 0x309) as *mut u64);
        v441 = *((a2 as i64 + 0x311) as *mut u64);
        v442 = *((a2 as i64 + 0x319) as *mut u64);
        v443 = *((a2 as i64 + 0x321) as *mut u64);
        v444 = *((a2 as i64 + 0x329) as *mut u64);
        v445 = *((a2 as i64 + 0x331) as *mut u64);
        v446 = *((a2 as i64 + 0x339) as *mut u64);
        v447 = *((a2 as i64 + 0x341) as *mut u64);
        v448 = *((a2 as i64 + 0x349) as *mut u64);
        v449 = *((a2 as i64 + 0x351) as *mut u64);
        v450 = *((a2 as i64 + 0x359) as *mut u64);
        v18._0_16_ = *((a2 as i64 + 0x361) as *mut [u8; 16]);
        v455 = SUB167(*(&mut a2[0x6e] as *mut [u8; 16]),9);
        v454 = SUB168(*(&mut a2[0x6e] as *mut [u8; 16]),1);
        v453 = SUB161(v18._0_16_,0xf);
        v452 = SUB167(v18._0_16_,8);
        v451 = SUB168(v18._0_16_,0);
      }
      v565._0_8_ = SUB168(v16._0_16_,0);
      v565._8_8_ = SUB168(v16._0_16_,8);
      v566._0_8_ = SUB168(v17._0_16_,0);
      v566._8_8_ = SUB168(v17._0_16_,8);
      v266 = v565._0_8_;
      v267 = v565._8_8_;
      v268 = v566._0_8_;
      v269 = v566._8_8_;
      v99 = a2[0x94] as *mut i64;
      v90 = *v99;
      *v99 = v90 + 1;
      v62 = v69;
      if 0 <= v90 {
        v98 = a2[0x95];
        v487 = v193 as *mut *const ();
        v92 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterNtNtCs8Xwf1g8Uyxg_8tools_ui14terminal_state23TerminalExecutionTimingE7changesCs5yj3heXl1W2_12delta_common(&mut a2[0x80],a3);
        v95 = *((a3 as i64 + 0x10) as *mut *mut u64);
        v101 = *v95 as *mut i64;
        v90 = *v101;
        *v101 = v90 + 1;
        if 0 <= v90 {
          v103 = *v95;
          v95 = *((a3 as i64 + 0x18) as *mut *mut u64);
          v101 = *v95 as *mut i64;
          v90 = *v101;
          *v101 = v90 + 1;
          if v90 != -1 {
            v105 = *v95;
            v95 = *((a3 as i64 + 0x20) as *mut *mut u64);
            v101 = *v95 as *mut i64;
            v90 = *v101;
            *v101 = v90 + 1;
            if 0 <= v90 {
              v104 = *v95;
              __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v67,a1 as i64 + 0x28);
              memcpy(v68,&mut v69,0x300);
              v317 = CONCAT17(v474,v473);
              v318 = CONCAT17(v476,v475);
              v319 = CONCAT17(v478,v477);
              v320 = CONCAT17(v480,v479);
              v321 = CONCAT17(v482,v481);
              v322 = v483;
              v309 = CONCAT17(v458,v457);
              v310 = CONCAT17(v460,v459);
              v311 = CONCAT17(v462,v461);
              v312 = CONCAT17(v464,v463);
              v313 = CONCAT17(v466,v465);
              v314 = CONCAT17(v468,v467);
              v315 = CONCAT17(v470,v469);
              v316 = CONCAT17(v472,v471);
              v301 = v447;
              v302 = v448;
              v303 = v449;
              v304 = v450;
              v306 = CONCAT17(v453,v452);
              v308 = CONCAT17(v456,v455);
              v305 = v451;
              v307 = v454;
              v295 = v439;
              v296 = v440;
              v297 = v441;
              v298 = v442;
              v13._8_8_ = v446;
              v13._0_8_ = v445;
              v299 = v443;
              v300 = v444;
              v102 = (v150 as u64) >> 0x38;
              v335 = v102 as u8;
              v334 = v150 as [u8; 7];
              v336 = v151;
              v102 = (v154 as u64) >> 0x38;
              v345 = v102 as u8;
              v344 = v154 as [u8; 7];
              v346 = v155;
              v102 = (v158 as u64) >> 0x38;
              v355 = v102 as u8;
              v354 = v158 as [u8; 7];
              v356 = v159;
              v102 = (v162 as u64) >> 0x38;
              v365 = v102 as u8;
              v364 = v162 as [u8; 7];
              v366 = v163;
              v102 = (v166 as u64) >> 0x38;
              v375 = v102 as u8;
              v374 = v166 as [u8; 7];
              v376 = v167;
              v102 = (v170 as u64) >> 0x38;
              v385 = v102 as u8;
              v384 = v170 as [u8; 7];
              v386 = v171;
              v102 = (v174 as u64) >> 0x38;
              v395 = v102 as u8;
              v394 = v174 as [u8; 7];
              v396 = v175;
              v102 = (v178 as u64) >> 0x38;
              v405 = v102 as u8;
              v404 = v178 as [u8; 7];
              v406 = v179;
              v102 = (v182 as u64) >> 0x38;
              v415 = v102 as u8;
              v414 = v182 as [u8; 7];
              v416 = v183;
              v102 = (v186 as u64) >> 0x20;
              v430 = v102 as u32;
              v429 = v186 as u32;
              v431 = v187;
              v324 = v485;
              v323 = v484;
              v325 = v486;
              v289 = v64;
              v290 = v148;
              v433 = v189;
              v432 = v188;
              v434 = v190;
              v292 = v191;
              v293 = v192;
              v77 = a2[0x80];
              v326 = a2[0x81];
              v327 = a2[0x82];
              v328 = a2[0x83];
              v424._0_16_ = v67._0_16_;
              v338 = v153;
              v337 = v152;
              v348 = v157;
              v347 = v156;
              v358 = v161;
              v357 = v160;
              v368 = v165;
              v367 = v164;
              v378 = v169;
              v377 = v168;
              v388 = v173;
              v387 = v172;
              v398 = v177;
              v397 = v176;
              v408 = v181;
              v407 = v180;
              v418 = v185;
              v417 = v184;
              v291 = v149;
              v87 = v145;
              v425._0_16_ = v286._0_16_;
              v426 = &mut v70;
              v427 = v92;
              v438 = 0x109764670;
              *((a4 as i64 + 0x568) as *mut i64) = *((a4 as i64 + 0x568) as *mut i64) + 1;
              v287 = v147;
              v288 = v22;
              v294 = v11;
              v329 = v103;
              v330 = v105;
              v331 = v104;
              v332 = v52;
              v333 = v2;
              v339 = v51;
              v340 = v50;
              v341 = v49;
              v342 = v46;
              v343 = v3;
              v349 = v45;
              v350 = v44;
              v351 = v43;
              v352 = v48;
              v353 = v4;
              v359 = v47;
              v360 = v40;
              v361 = v39;
              v362 = v42;
              v363 = v5;
              v369 = v41;
              v370 = v36;
              v371 = v35;
              v372 = v38;
              v373 = v6;
              v379 = v37;
              v380 = v32;
              v381 = v31;
              v382 = v34;
              v383 = v7;
              v389 = v33;
              v390 = v28;
              v391 = v27;
              v392 = v30;
              v393 = v8;
              v399 = v29;
              v400 = v24;
              v401 = v23;
              v402 = v26;
              v403 = v9;
              v409 = v25;
              v410 = v21;
              v411 = v20;
              v412 = v94;
              v413 = v10;
              v419 = v97;
              v420 = v96;
              v421 = v91;
              v422 = v99;
              v423 = v98;
              v428 = v146;
              v435 = SUB168(v107,0);
              v436 = SUB168(v107,8);
              v437 = v106;
              __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatter17TerminalFormatterECs5yj3heXl1W2_12delta_common(v71,a4 as i64 + 0x28);
              __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v72,v71);
              __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v73,v71);
              memcpy(&mut v65,v68,0x400);
              v584 = CONCAT71(v334,v333);
              v585 = CONCAT71(v336,v335);
              v586 = CONCAT71(v338,v337);
              v12._8_8_ = v340;
              v12._0_8_ = v339;
              v587 = v341;
              v593 = v351;
              v82 = v332;
              v588 = CONCAT71(v344,v343);
              v589 = CONCAT71(v346,v345);
              v590 = CONCAT71(v348,v347);
              v83 = v342;
              v591 = v349;
              v592 = v350;
              v594 = CONCAT71(v354,v353);
              v595 = CONCAT71(v356,v355);
              v596 = CONCAT71(v358,v357);
              v84 = v352;
              v597 = v359;
              v598 = v360;
              v599 = v361;
              v600 = CONCAT71(v364,v363);
              v601 = CONCAT71(v366,v365);
              v602 = CONCAT71(v368,v367);
              v85 = v362;
              v603 = v369;
              v604 = v370;
              v605 = v371;
              v606 = CONCAT71(v374,v373);
              v607 = CONCAT71(v376,v375);
              v608 = CONCAT71(v378,v377);
              v86 = v372;
              v609 = v379;
              v610 = v380;
              v611 = v381;
              v612 = CONCAT71(v384,v383);
              v613 = CONCAT71(v386,v385);
              v614 = CONCAT71(v388,v387);
              v81 = v382;
              v615 = v389;
              v616 = v390;
              v617 = v391;
              v618 = CONCAT71(v394,v393);
              v619 = CONCAT71(v396,v395);
              v620 = CONCAT71(v398,v397);
              v80 = v392;
              v621 = v399;
              v622 = v400;
              v623 = v401;
              v624 = CONCAT71(v404,v403);
              v625 = CONCAT71(v406,v405);
              v626 = CONCAT71(v408,v407);
              v79 = v402;
              v627 = v409;
              v628 = v410;
              v629 = v411;
              v78 = v289;
              v630 = v290;
              v631 = v291;
              v91 = CONCAT71(v414,v413);
              v96 = CONCAT71(v416,v415);
              v97 = CONCAT71(v418,v417);
              v62 = v412;
              v490 = v419;
              v491 = v420;
              v492 = v421;
              v76 = CONCAT44(v429,v428);
              v632 = CONCAT44(v431,v430);
              v633 = CONCAT44(v433,v432);
              v634 = v434;
              v74._0_16_ = v424._0_16_;
              v635._0_16_ = v425._0_16_;
              __RNvMs2_NtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatterNtB5_17TerminalFormatter21new_interactive_shell(&mut v63,&mut v65,v99,v98,&mut v82,&mut v83,&mut v84,&mut v85,&mut v86,&mut v81,&mut v80,&mut v79,&mut v78,&mut v62,v147,v22,&mut v77,v92,&mut v76,SUB168(v107,0),SUB168(v107,8),v74,&mut v75);
              v583 = v70;
              __RNvMs2_NtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatterNtB5_17TerminalFormatter35with_reservation_fallback_repo_name(&mut v65,&mut v63,&mut v87);
              __RNvMs2_NtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatterNtB5_17TerminalFormatter17with_owner_avatar(&mut v62,&mut v65,v106,0x109764670);
              if v518 != -1 {
                v90 = *((v518 + 8) as *mut i64);
                *((v518 + 8) as *mut i64) = v90 + -1;
                LORelease();
                if v90 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v518,0x50,8);
                }
              }
              if *((a4 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
                v91 = *((*((a4 as i64 + 0x140) as *mut i64) + *((a4 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
              }
              else {
                v91 = 0;
              }
              v559 = v72 as *mut u8;
              v560 = v519;
              v561._0_16_ = v520._0_16_;
              v557 = SUB164(dat_10829c020,0xc);
              v556 = SUB164(dat_10829c020,8);
              v555 = SUB164(dat_10829c020,4);
              v554 = SUB164(dat_10829c020,0);
              v63 = 5;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a4,&mut v63);
              __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8Xwf1g8Uyxg_8tools_ui18terminal_formatter17TerminalFormatterECs5yj3heXl1W2_12delta_common(a0,a4 as i64 + 0x28,v71,&mut v62);
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a4);
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v15);
              if v15[0]._8_8_ == -1 {
                return;
              }
              v90 = *((v15[0]._8_8_ + 8) as *mut i64);
              *((v15[0]._8_8_ + 8) as *mut i64) = v90 + -1;
              LORelease();
              if v90 != 1 {
                return;
              }
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[0]._8_8_,0x50,8);
              return;
            }
          }
        }
      }
      (*(SoftwareBreakpoint(1,0x103ac339c) as *mut *const ()))();
      return;
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10829c38b,4,0x10829c400,0x36,0x109763a70);
}