// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10263f8cc; symbol: __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView35open_interactive_shell_with_prefill

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView35open_interactive_shell_with_prefill(mut a0: i64, mut a1: *mut i64, mut a2: u64, mut a3: *mut u64) // return-dupe x2
{
  let mut v1: u32; // w8 | w9
  let mut v2: *mut *const (); // pc | x9
  let mut v3: u8; // stack - 0x1f1f | stack - 0x1f20 | w22 | w26
  let mut v4: u8; // w8
  let mut v5: [u8; 16]; // d0 | d2 | q0 | q2 | stack - 0x1530 | stack - 0x1538 | stack - 0x153f | stack - 0x1540 | stack - 0x1f00 | stack - 0x26f8 | stack - 0x2700 | stack - 0x294e | stack - 0x2950 | stack - 0x2dd0 | x26 | x8
  let mut v6: [u8; 16]; // d1 | d3 | q1 | q3 | stack - 0x1520 | stack - 0x1528 | stack - 0x152f | stack - 0x1530 | stack - 0x1ef0 | stack - 0x26e8 | stack - 0x26f0 | stack - 0x293e | stack - 0x2940 | stack - 0x2dc0
  let mut v7: [u8; 16]; // q0 | stack - 0x289e | stack - 0x28a0 | stack - 0x28a5 | stack - 0x28a6 | stack - 0x28a7 | stack - 0x28a8
  let mut v8: [u8; 16]; // d4 | q1 | q4 | stack - 0x122f | stack - 0x1be7 | stack - 0x1bef | stack - 0x23e8 | stack - 0x23f0
  let mut v9: [u8; 16]; // q0 | q1 | stack - 0x1170 | stack - 0x1530 | stack - 0x1b28 | stack - 0x2329 | stack - 0x2330 | stack - 0x2331 | x1:x0
  let mut v10: [u8; 16]; // q0 | stack - 0x1540 | stack - 0x251f | x1:x0
  let mut v11: [*mut *mut *mut *mut *mut *mut u8; 37]; // stack - 0x2f20
  let mut v12: u8; // stack - 0x1f20 | stack - 0x2970 | w26
  let mut v13: u8; // stack - 0x1560 | stack - 0x1f20 | stack - 0x2620 | w26
  let mut v14: *mut *mut *mut *mut *mut *mut *mut u8; // d0 | stack - 0x14e0 | stack - 0x296e | stack - 0x2d70 | x8
  let mut v15: *mut *mut *mut *mut *mut *mut *mut u8; // d0 | stack - 0x2320 | stack - 0x2d70 | x1 | x20 | x24 | x8
  let mut v16: u8; // stack - 0x2620
  let mut v17: u8; // stack - 0x28a8 | w8
  let mut v18: [u8; 8]; // q0 | stack - 0x2520 | w8 | x8
  let mut v19: u64; // d0 | stack - 0x1e20 | stack - 0x2620
  let mut v20: u64; // d0 | stack - 0x1da0 | stack - 0x25a0
  let mut v21: u64; // d0 | stack - 0x1510 | stack - 0x28e0
  let mut v22: i64; // stack - 0x28c0 | x1
  let mut v23: u8; // stack - 0x1518
  let mut v24: u8; // stack - 0x1500
  let mut v25: *mut u64; // stack - 0x28f0 | x23 | x27 | x8
  let mut v26: i64; // q1 | stack - 0x1548 | stack - 0x1f08 | stack - 0x2708 | stack - 0x2dd8 | x8
  let mut v27: u8; // stack - 0x1510
  let mut v28: u8; // stack - 0x1508
  let mut v29: [u8; 8]; // stack - 0x27b0
  let mut v30: *mut i64; // stack - 0x28d0 | x0 | x25 | x28 | x8
  let mut v31: u8; // stack - 0x1550
  let mut v32: *mut i64; // stack - 0x2520 | stack - 0x2f30 | x1 | x22 | x25 | x8
  let mut v33: u8; // stack - 0x1f20 | stack - 0x2970 | w26
  let mut v34: [u8; 17]; // stack - 0x81
  let mut v35: *mut *mut *mut *mut *mut u8; // tmp_ldxn | x8
  let mut v36: i64; // stack - 0x1558 | stack - 0x1ef8 | stack - 0x28e8 | tmp_ldxn | x0 | x1 | x21 | x22 | x25 | x26 | x8 | x9
  let mut v37: u32; // w0 | w24
  let mut v38: u32; // w0
  let mut v39: i32; // w0
  let mut v40: u64; // d8 | x0 | x21
  let mut v41: *mut u64; // x0 | x23
  let mut v42: u64; // d0 | stack - 0x28a6 | stack - 0x28c8 | stack - 0x2f48 | x0 | x21 | x9
  let mut v43: *mut i64; // x0 | x24
  let mut v44: *mut i64; // stack - 0x2520 | stack - 0x28a8 | stack - 0x28d0 | stack - 0x2f30 | x0 | x19 | x25 | x28 | x8
  let mut v45: u64; // x1
  let mut v46: *mut *mut *mut *mut *mut *mut *mut u8; // stack - 0x2320 | x1 | x20
  let mut v47: i64; // x1 | x10 | x23 | x8
  let mut v48: u64; // x8
  let mut v49: i64; // x26 | x9
  let mut v50: u64; // stack - 0x2f40 | x21 | x22 | x23 | x8 | x9
  let mut v51: u64; // q0 | x0 | x21 | x22 | x23 | x27 | x8 | x9
  let mut v52: *mut u64; // stack - 0x2520 | stack - 0x28f0 | x23 | x27 | x8
  let mut v53: *mut *mut *mut *mut *mut *mut *mut u8; // stack - 0x2320 | x1 | x24
  let mut v54: i64; // tmp_ldxn | x24 | x8
  let mut v55: u8; // stack - 0x1560 | stack - 0x2f34 | w26 | w8
  let mut v56: u8; // stack - 0x1f20 | w26
  let mut v57: u64; // stack - 0x2f60 | x0 | x3
  let mut v58: u64; // stack - 0x2518 | stack - 0x2f28 | x2
  let mut v59: u8; // stack - 0x2df8
  let mut v60: u64; // d0 | stack - 0x2df0
  let mut v61: i64; // q0 | stack - 0x1f18 | stack - 0x2de8
  let mut v62: i64; // d1 | stack - 0x1f10 | stack - 0x2de0
  let mut v63: i64; // q1 | stack - 0x1f08 | stack - 0x2dd8
  let mut v64: [u8; 16]; // q0 | stack - 0x1f00 | stack - 0x2dd0
  let mut v65: [u8; 16]; // q1 | stack - 0x1ef0 | stack - 0x2dc0
  let mut v66: i64; // d0 | stack - 0x1ee0 | stack - 0x2db0
  let mut v67: i64; // q0 | stack - 0x1ed8 | stack - 0x2da8
  let mut v68: i64; // d1 | stack - 0x1ed0 | stack - 0x2da0
  let mut v69: i64; // q1 | stack - 0x1ec8 | stack - 0x2d98
  let mut v70: i64; // d0 | stack - 0x1ec0 | stack - 0x2d90
  let mut v71: [u8; 7]; // stack - 0x14f7 | stack - 0x1eb8 | stack - 0x2d88
  let mut v72: u8; // stack - 0x14f0 | stack - 0x1eb1 | stack - 0x2d81
  let mut v73: [u8; 7]; // stack - 0x14ef | stack - 0x1eb0 | stack - 0x2d80
  let mut v74: u64; // q0 | stack - 0x14e8 | stack - 0x1ea9 | stack - 0x2d79
  let mut v75: [u8; 5]; // stack - 0x2d68
  let mut v76: [u8; 3]; // stack - 0x2d63
  let mut v77: [u8; 5]; // stack - 0x2d60
  let mut v78: [u8; 3]; // stack - 0x2d5b
  let mut v79: u64; // q1 | stack - 0x2956 | stack - 0x2d58
  let mut v80: [u8; 16]; // q0 | stack - 0x294e | stack - 0x2d50
  let mut v81: [u8; 16]; // q1 | stack - 0x293e | stack - 0x2d40
  let mut v82: u64; // d0 | stack - 0x292e | stack - 0x2d30
  let mut v83: u64; // q0 | stack - 0x2926 | stack - 0x2d28
  let mut v84: u64; // d1 | stack - 0x291e | stack - 0x2d20
  let mut v85: u64; // q1 | stack - 0x2916 | stack - 0x2d18
  let mut v86: u64; // d0 | stack - 0x290e | stack - 0x2d10
  let mut v87: [u8; 6]; // stack - 0x2d08
  let mut v88: u16; // stack - 0x2d02
  let mut v89: [u8; 6]; // stack - 0x2d00
  let mut v90: u64; // q0 | stack - 0x2cfa
  let mut v91: u8; // stack - 0x296f
  let mut v92: [u8; 6]; // stack - 0x296e
  let mut v93: u16; // stack - 0x2968
  let mut v94: [u8; 6]; // stack - 0x2966
  let mut v95: u16; // stack - 0x2960
  let mut v96: [u8; 6]; // stack - 0x295e
  let mut v97: u16; // stack - 0x2958
  let mut v98: [u8; 6]; // stack - 0x2956
  let mut v99: u16; // stack - 0x2950
  let mut v100: [u8; 14]; // stack - 0x294e
  let mut v101: u16; // stack - 0x2940
  let mut v102: [u8; 14]; // stack - 0x293e
  let mut v103: u16; // stack - 0x2930
  let mut v104: [u8; 6]; // stack - 0x292e
  let mut v105: u16; // stack - 0x2928
  let mut v106: [u8; 6]; // stack - 0x2926
  let mut v107: u16; // stack - 0x2920
  let mut v108: [u8; 6]; // stack - 0x291e
  let mut v109: u16; // stack - 0x2918
  let mut v110: [u8; 6]; // stack - 0x2916
  let mut v111: u16; // stack - 0x2910
  let mut v112: [u8; 6]; // stack - 0x290e
  let mut v113: u16; // stack - 0x2908
  let mut v114: [u8; 6]; // stack - 0x2906 | stack - 0x2d08
  let mut v115: u16; // stack - 0x2900 | stack - 0x2d02
  let mut v116: [u8; 6]; // stack - 0x28fe | stack - 0x2d00
  let mut v117: u64; // q0 | q1 | stack - 0x1ea8 | stack - 0x28f8 | stack - 0x2cfa
  let mut v118: i64; // stack - 0x28e8 | x25 | x8
  let mut v119: u64; // q0 | stack - 0x1508 | stack - 0x28d8
  let mut v120: u64; // stack - 0x28c8 | stack - 0x2f48 | x1 | x23 | x8 | x9
  let mut v121: u64; // stack - 0x28b8 | x23
  let mut v122: u64; // stack - 0x28b0
  let mut v123: u8; // stack - 0x28a7 | w9
  let mut v124: u8; // stack - 0x28a6
  let mut v125: [u8; 5]; // stack - 0x28a5
  let mut v126: u16; // stack - 0x28a0
  let mut v127: [u8; 6]; // stack - 0x289e
  let mut v128: u16; // stack - 0x2898
  let mut v129: u64; // d0 | stack - 0x2896
  let mut v130: u64; // q0 | stack - 0x288e
  let mut v131: u64; // d0 | stack - 0x2886
  let mut v132: u64; // q0 | stack - 0x287e
  let mut v133: [u8; 16]; // q0 | stack - 0x2876
  let mut v134: u64; // d0 | stack - 0x2866
  let mut v135: u64; // q0 | stack - 0x285e
  let mut v136: u64; // d0 | stack - 0x2856
  let mut v137: u64; // q0 | stack - 0x284e
  let mut v138: u64; // d0 | stack - 0x2846
  let mut v139: [u8; 6]; // stack - 0x283e
  let mut v140: u16; // stack - 0x2838
  let mut v141: [u8; 6]; // stack - 0x2836
  let mut v142: u64; // q0 | stack - 0x14e8 | stack - 0x2830
  let mut v143: u8; // stack - 0x27a8 | w8
  let mut v144: [u8; 16]; // q0 | stack - 0x2730
  let mut v145: u64; // d0 | stack - 0x1560 | stack - 0x2720
  let mut v146: i64; // q0 | stack - 0x1558 | stack - 0x1f18 | stack - 0x2718
  let mut v147: i64; // d1 | stack - 0x1550 | stack - 0x1f10 | stack - 0x2710
  let mut v148: i64; // q1 | stack - 0x1548 | stack - 0x1f08 | stack - 0x2708
  let mut v149: u64; // d0 | d2 | stack - 0x1540 | stack - 0x1f00 | stack - 0x2700
  let mut v150: u64; // q0 | q2 | stack - 0x1ef8 | stack - 0x26f8
  let mut v151: u64; // d1 | d3 | stack - 0x1530 | stack - 0x1ef0 | stack - 0x26f0
  let mut v152: u64; // q1 | q3 | stack - 0x1ee8 | stack - 0x26e8
  let mut v153: i64; // d0 | stack - 0x1520 | stack - 0x1ee0 | stack - 0x26e0
  let mut v154: i64; // q0 | stack - 0x1518 | stack - 0x1ed8 | stack - 0x26d8
  let mut v155: i64; // d1 | stack - 0x1510 | stack - 0x1ed0 | stack - 0x26d0
  let mut v156: i64; // q1 | stack - 0x1508 | stack - 0x1ec8 | stack - 0x26c8
  let mut v157: i64; // d0 | d2 | stack - 0x1500 | stack - 0x1ec0 | stack - 0x26c0
  let mut v158: u64; // q0 | q2 | stack - 0x14f8 | stack - 0x26b8
  let mut v159: u64; // d1 | d3 | stack - 0x14f0 | stack - 0x26b0
  let mut v160: u64; // q1 | q3 | stack - 0x14e8 | stack - 0x26a8
  let mut v161: *mut *mut *mut *mut *mut *mut *mut u8; // d0 | stack - 0x1ea0 | stack - 0x26a0
  let mut v162: u64; // q0 | stack - 0x1e98 | stack - 0x2698
  let mut v163: u64; // d1 | stack - 0x1e90 | stack - 0x2690
  let mut v164: u64; // q1 | stack - 0x1e88 | stack - 0x2688
  let mut v165: u64; // d0 | stack - 0x1e80 | stack - 0x2680
  let mut v166: u64; // q0 | stack - 0x1e78 | stack - 0x2678
  let mut v167: u64; // d1 | stack - 0x1e70 | stack - 0x2670
  let mut v168: u64; // q1 | stack - 0x1e68 | stack - 0x2668
  let mut v169: u64; // d0 | stack - 0x1e60 | stack - 0x2660
  let mut v170: u64; // q0 | stack - 0x1e58 | stack - 0x2658
  let mut v171: u64; // d1 | stack - 0x1e50 | stack - 0x2650
  let mut v172: u64; // q1 | stack - 0x1e48 | stack - 0x2648
  let mut v173: u64; // d0 | stack - 0x1e40 | stack - 0x2640
  let mut v174: u64; // q0 | stack - 0x1e38 | stack - 0x2638
  let mut v175: u64; // d1 | stack - 0x1e30 | stack - 0x2630
  let mut v176: u64; // q1 | stack - 0x1e28 | stack - 0x2628
  let mut v177: [u8; 7]; // stack - 0x261f
  let mut v178: u64; // q0 | stack - 0x1e18 | stack - 0x2618
  let mut v179: u64; // d1 | stack - 0x1550 | stack - 0x1e10 | stack - 0x2610 | x8
  let mut v180: u64; // q1 | stack - 0x1e08 | stack - 0x2608
  let mut v181: u64; // d0 | d2 | stack - 0x1e00 | stack - 0x2600
  let mut v182: u64; // q0 | q2 | stack - 0x1df8 | stack - 0x25f8
  let mut v183: u64; // d1 | d3 | stack - 0x1df0 | stack - 0x25f0
  let mut v184: u64; // q1 | q3 | stack - 0x1de8 | stack - 0x25e8
  let mut v185: u64; // d0 | stack - 0x1de0 | stack - 0x25e0
  let mut v186: u64; // q0 | stack - 0x1dd8 | stack - 0x25d8
  let mut v187: u64; // d1 | stack - 0x1dd0 | stack - 0x25d0
  let mut v188: u64; // q1 | stack - 0x1dc8 | stack - 0x25c8
  let mut v189: u64; // d0 | d2 | stack - 0x1dc0 | stack - 0x25c0
  let mut v190: u64; // q0 | q2 | stack - 0x1db8 | stack - 0x25b8
  let mut v191: u64; // d1 | d3 | stack - 0x1db0 | stack - 0x25b0
  let mut v192: u64; // q1 | q3 | stack - 0x1da8 | stack - 0x25a8
  let mut v193: u64; // d0 | stack - 0x1da0 | stack - 0x25a0
  let mut v194: u64; // q0 | stack - 0x1d98 | stack - 0x2598
  let mut v195: u64; // d1 | stack - 0x1d90 | stack - 0x2590
  let mut v196: u64; // q1 | stack - 0x1d88 | stack - 0x2588
  let mut v197: u64; // d0 | stack - 0x1d80 | stack - 0x2580
  let mut v198: u64; // q0 | stack - 0x1d78 | stack - 0x2578
  let mut v199: u64; // d1 | stack - 0x1d70 | stack - 0x2570
  let mut v200: u64; // q1 | stack - 0x1d68 | stack - 0x2568
  let mut v201: u64; // d0 | stack - 0x1d60 | stack - 0x2560
  let mut v202: u64; // q0 | stack - 0x1d58 | stack - 0x2558
  let mut v203: u64; // d1 | stack - 0x1d50 | stack - 0x2550
  let mut v204: u64; // q1 | stack - 0x1d48 | stack - 0x2548
  let mut v205: u64; // d0 | stack - 0x1d40 | stack - 0x2540
  let mut v206: u64; // q0 | stack - 0x1d38 | stack - 0x2538
  let mut v207: u64; // d1 | stack - 0x1d30 | stack - 0x2530
  let mut v208: u64; // q1 | stack - 0x1d28 | stack - 0x2528
  let mut v209: u64; // q0 | stack - 0x1d18 | stack - 0x2518 | stack - 0x28d8 | stack - 0x2f28 | x2 | x9
  let mut v210: u64; // d1 | stack - 0x1d10 | stack - 0x2510
  let mut v211: u64; // q1 | stack - 0x1d08 | stack - 0x2508
  let mut v212: u64; // d0 | d2 | stack - 0x1d00 | stack - 0x2500
  let mut v213: u64; // q0 | q2 | stack - 0x1cf8 | stack - 0x24f8
  let mut v214: u64; // d1 | d3 | stack - 0x1cf0 | stack - 0x24f0
  let mut v215: u64; // q1 | q3 | stack - 0x1ce8 | stack - 0x24e8
  let mut v216: u64; // d0 | stack - 0x1ce0 | stack - 0x24e0
  let mut v217: u64; // q0 | stack - 0x1cd8 | stack - 0x24d8
  let mut v218: u64; // d1 | stack - 0x1cd0 | stack - 0x24d0
  let mut v219: u64; // q1 | stack - 0x1cc8 | stack - 0x24c8
  let mut v220: [u8; 16]; // d0 | q0 | q2 | stack - 0x1cc0 | stack - 0x24c0
  let mut v221: [u8; 16]; // d1 | q1 | q3 | stack - 0x1cb0 | stack - 0x24b0
  let mut v222: u64; // d0 | stack - 0x1ca0 | stack - 0x24a0
  let mut v223: u64; // q0 | stack - 0x1c98 | stack - 0x2498
  let mut v224: u64; // d1 | stack - 0x1c90 | stack - 0x2490
  let mut v225: u64; // q1 | stack - 0x1c88 | stack - 0x2488
  let mut v226: u64; // d0 | stack - 0x1c80 | stack - 0x2480
  let mut v227: u64; // q0 | stack - 0x1c78 | stack - 0x2478
  let mut v228: u64; // d1 | stack - 0x1c70 | stack - 0x2470
  let mut v229: u64; // q1 | stack - 0x1c68 | stack - 0x2468
  let mut v230: u64; // d0 | stack - 0x1c60 | stack - 0x2460
  let mut v231: u64; // q0 | stack - 0x1c58 | stack - 0x2458
  let mut v232: u64; // d1 | stack - 0x1c50 | stack - 0x2450
  let mut v233: u64; // q1 | stack - 0x1c48 | stack - 0x2448
  let mut v234: u64; // d0 | stack - 0x1c40 | stack - 0x2440
  let mut v235: u64; // q0 | stack - 0x1c38 | stack - 0x2438
  let mut v236: u64; // d1 | stack - 0x1c30 | stack - 0x2430
  let mut v237: u64; // q1 | stack - 0x1c28 | stack - 0x2428
  let mut v238: u64; // d0 | stack - 0x1c1f | stack - 0x2420
  let mut v239: u64; // q0 | stack - 0x1c17 | stack - 0x2418
  let mut v240: u64; // d1 | stack - 0x1c0f | stack - 0x2410
  let mut v241: u64; // q1 | stack - 0x1c07 | stack - 0x2408
  let mut v242: u64; // d0 | d3 | stack - 0x1bff | stack - 0x2400
  let mut v243: u64; // q0 | q3 | stack - 0x1bf7 | stack - 0x23f8
  let mut v244: u64; // d4 | stack - 0x1bef | stack - 0x23f0
  let mut v245: u64; // q4 | stack - 0x1be7 | stack - 0x23e8
  let mut v246: u64; // d0 | stack - 0x1bdf | stack - 0x23e0
  let mut v247: u64; // q0 | stack - 0x1bd7 | stack - 0x23d8
  let mut v248: u64; // d1 | stack - 0x1bcf | stack - 0x23d0
  let mut v249: u64; // q1 | stack - 0x1bc7 | stack - 0x23c8
  let mut v250: u64; // d0 | stack - 0x23c0
  let mut v251: [u8; 7]; // stack - 0x23b8
  let mut v252: u8; // stack - 0x1bb0 | stack - 0x23b1
  let mut v253: u64; // d1 | stack - 0x23b0
  let mut v254: [u8; 7]; // stack - 0x23a8
  let mut v255: u8; // stack - 0x23a1
  let mut v256: [u8; 7]; // stack - 0x23a0
  let mut v257: u8; // stack - 0x2399
  let mut v258: [u8; 7]; // stack - 0x2398
  let mut v259: u8; // stack - 0x2391
  let mut v260: [u8; 7]; // stack - 0x2390
  let mut v261: u8; // stack - 0x2389
  let mut v262: [u8; 7]; // stack - 0x2388
  let mut v263: u8; // stack - 0x2381
  let mut v264: [u8; 7]; // stack - 0x2380
  let mut v265: u8; // stack - 0x2379
  let mut v266: [u8; 7]; // stack - 0x2378
  let mut v267: u8; // stack - 0x2371
  let mut v268: [u8; 7]; // stack - 0x2370
  let mut v269: u8; // stack - 0x2369
  let mut v270: [u8; 7]; // stack - 0x2368
  let mut v271: u8; // stack - 0x2361
  let mut v272: [u8; 7]; // stack - 0x2360
  let mut v273: u8; // stack - 0x2359
  let mut v274: [u8; 7]; // stack - 0x2358
  let mut v275: u8; // stack - 0x2351
  let mut v276: [u8; 7]; // stack - 0x2350
  let mut v277: u8; // stack - 0x2349
  let mut v278: [u8; 7]; // stack - 0x2348
  let mut v279: u8; // stack - 0x2341
  let mut v280: [u8; 7]; // stack - 0x2340
  let mut v281: u8; // stack - 0x2339
  let mut v282: [u8; 7]; // stack - 0x2338
  let mut v283: u8; // stack - 0x2331
  let mut v284: [u8; 7]; // stack - 0x2330
  let mut v285: u64; // q0 | stack - 0x1b28 | stack - 0x2329
  let mut v286: [u8; 5]; // stack - 0x2318 | stack - 0x2d68
  let mut v287: [u8; 3]; // stack - 0x2313 | stack - 0x2d63
  let mut v288: [u8; 5]; // stack - 0x2310 | stack - 0x2d60
  let mut v289: [u8; 3]; // stack - 0x230b
  let mut v290: i64; // q1 | stack - 0x2308
  let mut v291: [u8; 16]; // q0 | q1 | stack - 0x2300
  let mut v292: [u8; 16]; // q0 | q1 | stack - 0x22f0
  let mut v293: i64; // d0 | stack - 0x22e0
  let mut v294: i64; // q0 | stack - 0x22d8
  let mut v295: i64; // d1 | stack - 0x22d0
  let mut v296: i64; // q1 | stack - 0x22c8
  let mut v297: i64; // d0 | stack - 0x22c0 | x9
  let mut v298: [u8; 6]; // stack - 0x22b8
  let mut v299: u16; // stack - 0x22b2
  let mut v300: [u8; 6]; // stack - 0x22b0
  let mut v301: u64; // q0 | stack - 0x22aa
  let mut v302: u8; // stack - 0x21f8
  let mut v303: u64; // stack - 0x2070
  let mut v304: u8; // stack - 0x1f1f | stack - 0x296f | w22
  let mut v305: [u8; 6]; // stack - 0x1f1e | stack - 0x296e
  let mut v306: i64; // q0 | stack - 0x1558 | stack - 0x1f18 | stack - 0x2718 | stack - 0x2de8
  let mut v307: i64; // d1 | stack - 0x1550 | stack - 0x1f10 | stack - 0x2710 | stack - 0x2de0 | x8
  let mut v308: i64; // d0 | stack - 0x1520 | stack - 0x1ee0 | stack - 0x26e0 | stack - 0x2db0
  let mut v309: i64; // q0 | stack - 0x1518 | stack - 0x1ed8 | stack - 0x26d8 | stack - 0x2da8
  let mut v310: i64; // d1 | stack - 0x1510 | stack - 0x1ed0 | stack - 0x26d0 | stack - 0x2da0
  let mut v311: i64; // q1 | stack - 0x1508 | stack - 0x1ec8 | stack - 0x26c8 | stack - 0x2d98
  let mut v312: i64; // d0 | d2 | stack - 0x1500 | stack - 0x1ec0 | stack - 0x26c0 | stack - 0x2d90
  let mut v313: [u8; 7]; // stack - 0x14f7 | stack - 0x1eb8
  let mut v314: u8; // stack - 0x14f0 | stack - 0x1eb1
  let mut v315: [u8; 7]; // stack - 0x14ef | stack - 0x1eb0
  let mut v316: u8; // stack - 0x1ea9
  let mut v317: [u8; 7]; // stack - 0x1ea8
  let mut v318: u8; // stack - 0x1ea1
  let mut v319: *mut *mut *mut *mut *mut *mut *mut u8; // d0 | stack - 0x1ea0 | stack - 0x26a0
  let mut v320: u64; // q0 | stack - 0x1e98 | stack - 0x2698
  let mut v321: u64; // d1 | stack - 0x1e90 | stack - 0x2690
  let mut v322: u64; // q1 | stack - 0x1e88 | stack - 0x2688
  let mut v323: u64; // d0 | stack - 0x1e80 | stack - 0x2680
  let mut v324: u64; // q0 | stack - 0x1e78 | stack - 0x2678
  let mut v325: u64; // d1 | stack - 0x1e70 | stack - 0x2670
  let mut v326: u64; // q1 | stack - 0x1e68 | stack - 0x2668
  let mut v327: u64; // d0 | stack - 0x1e60 | stack - 0x2660
  let mut v328: u64; // q0 | stack - 0x1e58 | stack - 0x2658
  let mut v329: u64; // d1 | stack - 0x1e50 | stack - 0x2650
  let mut v330: u64; // q1 | stack - 0x1e48 | stack - 0x2648
  let mut v331: u64; // d0 | stack - 0x1e40 | stack - 0x2640
  let mut v332: u64; // q0 | stack - 0x1e38 | stack - 0x2638
  let mut v333: u64; // d1 | stack - 0x1e30 | stack - 0x2630
  let mut v334: u64; // q1 | stack - 0x1e28 | stack - 0x2628
  let mut v335: u64; // q0 | stack - 0x1e18 | stack - 0x2618
  let mut v336: u64; // d1 | stack - 0x1e10 | stack - 0x2610
  let mut v337: u64; // q1 | stack - 0x1e08 | stack - 0x2608
  let mut v338: u64; // d0 | d2 | stack - 0x1e00 | stack - 0x2600
  let mut v339: u64; // q0 | q2 | stack - 0x1df8 | stack - 0x25f8
  let mut v340: u64; // d1 | d3 | stack - 0x1df0 | stack - 0x25f0
  let mut v341: u64; // q1 | q3 | stack - 0x1de8 | stack - 0x25e8
  let mut v342: u64; // d0 | stack - 0x1de0 | stack - 0x25e0
  let mut v343: u64; // q0 | stack - 0x1dd8 | stack - 0x25d8
  let mut v344: u64; // d1 | stack - 0x1dd0 | stack - 0x25d0
  let mut v345: u64; // q1 | stack - 0x1dc8 | stack - 0x25c8
  let mut v346: u64; // d0 | d2 | stack - 0x1dc0 | stack - 0x25c0
  let mut v347: u64; // q0 | q2 | stack - 0x1db8 | stack - 0x25b8
  let mut v348: u64; // d1 | d3 | stack - 0x1db0 | stack - 0x25b0
  let mut v349: u64; // q1 | q3 | stack - 0x1da8 | stack - 0x25a8
  let mut v350: u64; // q0 | stack - 0x1d98 | stack - 0x2598
  let mut v351: u64; // d1 | stack - 0x1d90 | stack - 0x2590
  let mut v352: u64; // q1 | stack - 0x1d88 | stack - 0x2588
  let mut v353: u64; // d0 | stack - 0x1d80 | stack - 0x2580
  let mut v354: u64; // q0 | stack - 0x1d78 | stack - 0x2578
  let mut v355: u64; // d1 | stack - 0x1d70 | stack - 0x2570
  let mut v356: u64; // q1 | stack - 0x1d68 | stack - 0x2568
  let mut v357: u64; // d0 | stack - 0x1d60 | stack - 0x2560
  let mut v358: u64; // q0 | stack - 0x1d58 | stack - 0x2558
  let mut v359: u64; // d1 | stack - 0x1d50 | stack - 0x2550
  let mut v360: u64; // q1 | stack - 0x1d48 | stack - 0x2548
  let mut v361: u64; // d0 | stack - 0x1d40 | stack - 0x2540
  let mut v362: u64; // q0 | stack - 0x1d38 | stack - 0x2538
  let mut v363: u64; // d1 | stack - 0x1d30 | stack - 0x2530
  let mut v364: u64; // q1 | stack - 0x1d28 | stack - 0x2528
  let mut v365: u64; // d0 | stack - 0x1d20 | stack - 0x2520
  let mut v366: u64; // q0 | stack - 0x1d18 | stack - 0x2518
  let mut v367: u64; // d1 | stack - 0x1d10 | stack - 0x2510
  let mut v368: u64; // q1 | stack - 0x1d08 | stack - 0x2508
  let mut v369: u64; // d0 | d2 | stack - 0x1d00 | stack - 0x2500
  let mut v370: u64; // q0 | q2 | stack - 0x1cf8 | stack - 0x24f8
  let mut v371: u64; // d1 | d3 | stack - 0x1cf0 | stack - 0x24f0
  let mut v372: u64; // q1 | q3 | stack - 0x1ce8 | stack - 0x24e8
  let mut v373: u64; // d0 | stack - 0x1ce0 | stack - 0x24e0
  let mut v374: u64; // q0 | stack - 0x1cd8 | stack - 0x24d8
  let mut v375: u64; // d1 | stack - 0x1cd0 | stack - 0x24d0
  let mut v376: u64; // q1 | stack - 0x1cc8 | stack - 0x24c8
  let mut v377: [u8; 16]; // q2 | stack - 0x1cc0 | stack - 0x24c0
  let mut v378: [u8; 16]; // q3 | stack - 0x1cb0 | stack - 0x24b0
  let mut v379: u64; // d0 | stack - 0x1ca0 | stack - 0x24a0
  let mut v380: u64; // q0 | stack - 0x1c98 | stack - 0x2498
  let mut v381: u64; // d1 | stack - 0x1c90 | stack - 0x2490
  let mut v382: u64; // q1 | stack - 0x1c88 | stack - 0x2488
  let mut v383: u64; // d0 | stack - 0x1c80 | stack - 0x2480
  let mut v384: u64; // q0 | stack - 0x1c78 | stack - 0x2478
  let mut v385: u64; // d1 | stack - 0x1c70 | stack - 0x2470
  let mut v386: u64; // q1 | stack - 0x1c68 | stack - 0x2468
  let mut v387: u64; // d0 | stack - 0x1c60 | stack - 0x2460
  let mut v388: u64; // q0 | stack - 0x1c58 | stack - 0x2458
  let mut v389: u64; // d1 | stack - 0x1c50 | stack - 0x2450
  let mut v390: u64; // q1 | stack - 0x1c48 | stack - 0x2448
  let mut v391: u64; // d0 | stack - 0x1c40 | stack - 0x2440
  let mut v392: u64; // q0 | stack - 0x1c38 | stack - 0x2438
  let mut v393: u64; // d1 | stack - 0x1c30 | stack - 0x2430
  let mut v394: u64; // q1 | stack - 0x1c28 | stack - 0x2428
  let mut v395: u8; // stack - 0x1c20 | w9
  let mut v396: u64; // d0 | stack - 0x1c1f
  let mut v397: u64; // q0 | stack - 0x1c17
  let mut v398: u64; // d1 | stack - 0x1c0f
  let mut v399: u64; // q1 | stack - 0x1c07
  let mut v400: u64; // d3 | stack - 0x1bff
  let mut v401: u64; // q3 | stack - 0x1bf7
  let mut v402: u64; // d4 | stack - 0x1bef
  let mut v403: u64; // q4 | stack - 0x1be7
  let mut v404: u64; // d0 | stack - 0x1bdf
  let mut v405: u64; // q0 | stack - 0x1bd7
  let mut v406: u64; // d1 | stack - 0x1bcf
  let mut v407: u64; // q1 | stack - 0x1bc7
  let mut v408: [u8; 15]; // stack - 0x1bbf
  let mut v409: u8; // stack - 0x1bb0
  let mut v410: [u8; 15]; // stack - 0x1baf
  let mut v411: u64; // d0 | stack - 0x1ba0 | stack - 0x23a1
  let mut v412: u64; // q0 | stack - 0x1b98 | stack - 0x2399
  let mut v413: u64; // d0 | stack - 0x1b90 | stack - 0x2391
  let mut v414: u64; // q0 | stack - 0x1b88 | stack - 0x2389
  let mut v415: u64; // d3 | stack - 0x1b80 | stack - 0x2381
  let mut v416: u64; // q3 | stack - 0x1b78 | stack - 0x2379
  let mut v417: u64; // d1 | stack - 0x1b70 | stack - 0x2371
  let mut v418: u64; // q1 | stack - 0x1b68 | stack - 0x2369
  let mut v419: u64; // d0 | stack - 0x1b60 | stack - 0x2361
  let mut v420: u64; // q0 | stack - 0x1b58 | stack - 0x2359
  let mut v421: u64; // d0 | stack - 0x1b50 | stack - 0x2351
  let mut v422: u64; // q0 | stack - 0x1b48 | stack - 0x2349
  let mut v423: u64; // d2 | stack - 0x1b40 | stack - 0x2341
  let mut v424: u64; // q2 | stack - 0x1b38 | stack - 0x2339
  let mut v425: u64; // d0 | stack - 0x1b30 | stack - 0x2331
  let mut v426: u64; // q0 | stack - 0x1b28
  let mut v427: u8; // stack - 0x1568 | w8
  let mut v428: [u8; 7]; // stack - 0x155f | stack - 0x261f
  let mut v429: u8; // stack - 0x1558
  let mut v430: [u8; 7]; // stack - 0x1557
  let mut v431: [u8; 7]; // stack - 0x154f
  let mut v432: u8; // stack - 0x1548
  let mut v433: [u8; 7]; // stack - 0x1547
  let mut v434: u8; // stack - 0x1540
  let mut v435: [u8; 7]; // stack - 0x153f
  let mut v436: u64; // q0 | q2 | stack - 0x1538 | stack - 0x1ef8 | stack - 0x26f8
  let mut v437: u8; // stack - 0x1530
  let mut v438: [u8; 7]; // stack - 0x152f
  let mut v439: u64; // q0 | q1 | q3 | stack - 0x1528 | stack - 0x1ee8 | stack - 0x2518 | stack - 0x26e8
  let mut v440: u8; // stack - 0x1520
  let mut v441: [u8; 7]; // stack - 0x151f
  let mut v442: [u8; 7]; // stack - 0x1517
  let mut v443: [u8; 7]; // stack - 0x150f
  let mut v444: [u8; 7]; // stack - 0x1507
  let mut v445: [u8; 7]; // stack - 0x14ff
  let mut v446: u8; // stack - 0x14f8
  let mut v447: [u8; 7]; // stack - 0x14f7 | stack - 0x1eb8
  let mut v448: u8; // stack - 0x14f0 | stack - 0x1eb1 | stack - 0x2d81
  let mut v449: [u8; 7]; // stack - 0x14ef | stack - 0x1eb0 | stack - 0x2d80
  let mut v450: u64; // q0 | q1 | q3 | stack - 0x14e8 | stack - 0x1ea9 | stack - 0x26a8 | stack - 0x2d79
  let mut v451: *mut *mut *mut *mut *mut *mut *mut u8; // d0 | stack - 0x14e0 | stack - 0x1ea0 | stack - 0x26a0 | x8
  let mut v452: u64; // q0 | stack - 0x14d8 | stack - 0x1e98 | stack - 0x2698 | w9
  let mut v453: u64; // d1 | stack - 0x14d0 | stack - 0x1e90 | stack - 0x2690
  let mut v454: u64; // q1 | stack - 0x14c8 | stack - 0x1e88 | stack - 0x2688
  let mut v455: u64; // d0 | stack - 0x14c0 | stack - 0x1e80 | stack - 0x2680
  let mut v456: u64; // q0 | stack - 0x14b8 | stack - 0x1e78 | stack - 0x2678
  let mut v457: u64; // d1 | stack - 0x14b0 | stack - 0x1e70 | stack - 0x2670
  let mut v458: u64; // q1 | stack - 0x14a8 | stack - 0x1e68 | stack - 0x2668
  let mut v459: u64; // d0 | stack - 0x14a0 | stack - 0x1e60 | stack - 0x2660
  let mut v460: u64; // q0 | stack - 0x1498 | stack - 0x1e58 | stack - 0x2658
  let mut v461: u64; // d1 | stack - 0x1490 | stack - 0x1e50 | stack - 0x2650
  let mut v462: u64; // q1 | stack - 0x1488 | stack - 0x1e48 | stack - 0x2648
  let mut v463: u64; // d0 | stack - 0x1480 | stack - 0x1e40 | stack - 0x2640
  let mut v464: u64; // q0 | stack - 0x1478 | stack - 0x1e38 | stack - 0x2638
  let mut v465: u64; // d1 | stack - 0x1470 | stack - 0x1e30 | stack - 0x2630
  let mut v466: u64; // q1 | stack - 0x1468 | stack - 0x1e28 | stack - 0x2628
  let mut v467: u64; // q0 | stack - 0x1458 | stack - 0x1e18 | stack - 0x2618
  let mut v468: u64; // d1 | stack - 0x1450 | stack - 0x1e10 | stack - 0x2610
  let mut v469: u64; // q1 | stack - 0x1448 | stack - 0x1e08 | stack - 0x2608
  let mut v470: u64; // d0 | d2 | stack - 0x1440 | stack - 0x1e00 | stack - 0x2600
  let mut v471: u64; // q0 | q2 | stack - 0x1438 | stack - 0x1df8 | stack - 0x25f8
  let mut v472: u64; // d1 | d3 | stack - 0x1430 | stack - 0x1df0 | stack - 0x25f0
  let mut v473: u64; // q1 | q3 | stack - 0x1428 | stack - 0x1de8 | stack - 0x25e8
  let mut v474: u64; // d0 | stack - 0x1420 | stack - 0x1de0 | stack - 0x25e0
  let mut v475: u64; // q0 | stack - 0x1418 | stack - 0x1dd8 | stack - 0x25d8
  let mut v476: u64; // d1 | stack - 0x1410 | stack - 0x1dd0 | stack - 0x25d0
  let mut v477: u64; // q1 | stack - 0x1408 | stack - 0x1dc8 | stack - 0x25c8
  let mut v478: u64; // d0 | d2 | stack - 0x1400 | stack - 0x1dc0 | stack - 0x25c0
  let mut v479: u64; // q0 | q2 | stack - 0x13f8 | stack - 0x1db8 | stack - 0x25b8
  let mut v480: u64; // d1 | d3 | stack - 0x13f0 | stack - 0x1db0 | stack - 0x25b0
  let mut v481: u64; // q1 | q3 | stack - 0x13e8 | stack - 0x1da8 | stack - 0x25a8
  let mut v482: u64; // d0 | stack - 0x13e0 | stack - 0x1da0 | stack - 0x25a0
  let mut v483: u64; // q0 | stack - 0x13d8 | stack - 0x1d98 | stack - 0x2598
  let mut v484: u64; // d1 | stack - 0x13d0 | stack - 0x1d90 | stack - 0x2590
  let mut v485: u64; // q1 | stack - 0x13c8 | stack - 0x1d88 | stack - 0x2588
  let mut v486: u64; // d0 | stack - 0x13c0 | stack - 0x1d80 | stack - 0x2580
  let mut v487: u64; // q0 | stack - 0x13b8 | stack - 0x1d78 | stack - 0x2578
  let mut v488: u64; // d1 | stack - 0x13b0 | stack - 0x1d70 | stack - 0x2570
  let mut v489: u64; // q1 | stack - 0x13a8 | stack - 0x1d68 | stack - 0x2568
  let mut v490: u64; // d0 | stack - 0x13a0 | stack - 0x1d60 | stack - 0x2560
  let mut v491: u64; // q0 | stack - 0x1398 | stack - 0x1d58 | stack - 0x2558
  let mut v492: u64; // d1 | stack - 0x1390 | stack - 0x1d50 | stack - 0x2550
  let mut v493: u64; // q1 | stack - 0x1388 | stack - 0x1d48 | stack - 0x2548
  let mut v494: u64; // d0 | stack - 0x1380 | stack - 0x1d40 | stack - 0x2540
  let mut v495: u64; // q0 | stack - 0x1378 | stack - 0x1d38 | stack - 0x2538
  let mut v496: u64; // d1 | stack - 0x1370 | stack - 0x1d30 | stack - 0x2530
  let mut v497: u64; // q1 | stack - 0x1368 | stack - 0x1d28 | stack - 0x2528
  let mut v498: u64; // d0 | stack - 0x1360 | stack - 0x1d20 | stack - 0x2520
  let mut v499: u64; // q0 | stack - 0x1358 | stack - 0x1d18 | stack - 0x2518
  let mut v500: u64; // d1 | stack - 0x1350 | stack - 0x1d10 | stack - 0x2510
  let mut v501: u64; // q1 | stack - 0x1348 | stack - 0x1d08 | stack - 0x2508
  let mut v502: u64; // d0 | d2 | stack - 0x1340 | stack - 0x1d00 | stack - 0x2500
  let mut v503: u64; // q0 | q2 | stack - 0x1338 | stack - 0x1cf8 | stack - 0x24f8
  let mut v504: u64; // d1 | d3 | stack - 0x1330 | stack - 0x1cf0 | stack - 0x24f0
  let mut v505: u64; // q1 | q3 | stack - 0x1328 | stack - 0x1ce8 | stack - 0x24e8
  let mut v506: u64; // d0 | stack - 0x1320 | stack - 0x1ce0 | stack - 0x24e0
  let mut v507: u64; // q0 | stack - 0x1318 | stack - 0x1cd8 | stack - 0x24d8
  let mut v508: u64; // d1 | stack - 0x1310 | stack - 0x1cd0 | stack - 0x24d0
  let mut v509: u64; // q1 | stack - 0x1308 | stack - 0x1cc8 | stack - 0x24c8
  let mut v510: u64; // d0 | stack - 0x1300 | stack - 0x24c0
  let mut v511: u64; // q0 | stack - 0x12f8 | stack - 0x24b8
  let mut v512: u64; // d1 | stack - 0x12f0 | stack - 0x24b0
  let mut v513: u64; // q1 | stack - 0x12e8 | stack - 0x24a8
  let mut v514: u64; // d0 | stack - 0x12e0 | stack - 0x1ca0 | stack - 0x24a0
  let mut v515: u64; // q0 | stack - 0x12d8 | stack - 0x1c98 | stack - 0x2498
  let mut v516: u64; // d1 | stack - 0x12d0 | stack - 0x1c90 | stack - 0x2490
  let mut v517: u64; // q1 | stack - 0x12c8 | stack - 0x1c88 | stack - 0x2488
  let mut v518: u64; // d0 | stack - 0x12c0 | stack - 0x1c80 | stack - 0x2480
  let mut v519: u64; // q0 | stack - 0x12b8 | stack - 0x1c78 | stack - 0x2478
  let mut v520: u64; // d1 | stack - 0x12b0 | stack - 0x1c70 | stack - 0x2470
  let mut v521: u64; // q1 | stack - 0x12a8 | stack - 0x1c68 | stack - 0x2468
  let mut v522: u64; // d0 | stack - 0x12a0 | stack - 0x1c60 | stack - 0x2460
  let mut v523: u64; // q0 | stack - 0x1298 | stack - 0x1c58 | stack - 0x2458
  let mut v524: u64; // d1 | stack - 0x1290 | stack - 0x1c50 | stack - 0x2450
  let mut v525: u64; // q1 | stack - 0x1288 | stack - 0x1c48 | stack - 0x2448
  let mut v526: u64; // d0 | stack - 0x1280 | stack - 0x1c40 | stack - 0x2440
  let mut v527: u64; // q0 | stack - 0x1278 | stack - 0x1c38 | stack - 0x2438
  let mut v528: u64; // d1 | stack - 0x1270 | stack - 0x1c30 | stack - 0x2430
  let mut v529: u64; // q1 | stack - 0x1268 | stack - 0x1c28 | stack - 0x2428
  let mut v530: u64; // d0 | stack - 0x125f | stack - 0x1c1f | stack - 0x2420
  let mut v531: u64; // q0 | stack - 0x1257 | stack - 0x1c17 | stack - 0x2418
  let mut v532: u64; // d1 | stack - 0x124f | stack - 0x1c0f | stack - 0x2410
  let mut v533: u64; // q1 | stack - 0x1247 | stack - 0x1c07 | stack - 0x2408
  let mut v534: u64; // d0 | d3 | stack - 0x123f | stack - 0x1bff | stack - 0x2400
  let mut v535: u64; // q0 | q3 | stack - 0x1237 | stack - 0x1bf7 | stack - 0x23f8
  let mut v536: u64; // d0 | stack - 0x121f | stack - 0x1bdf | stack - 0x23e0
  let mut v537: u64; // q0 | stack - 0x1217 | stack - 0x1bd7 | stack - 0x23d8
  let mut v538: u64; // d1 | stack - 0x120f | stack - 0x1bcf | stack - 0x23d0
  let mut v539: u64; // q1 | stack - 0x1207 | stack - 0x1bc7 | stack - 0x23c8
  let mut v540: u64; // d0 | stack - 0x11ff | stack - 0x23c0
  let mut v541: u64; // q0 | stack - 0x11f7
  let mut v542: u64; // d1 | stack - 0x11ef | stack - 0x23b0
  let mut v543: u64; // q1 | stack - 0x11e7
  let mut v544: u64; // d0 | stack - 0x11df
  let mut v545: u64; // q0 | stack - 0x11d7
  let mut v546: u64; // d1 | stack - 0x11cf
  let mut v547: u64; // q1 | stack - 0x11c7
  let mut v548: u64; // d0 | stack - 0x11bf
  let mut v549: u64; // q0 | stack - 0x11b7
  let mut v550: u64; // d1 | stack - 0x11af
  let mut v551: u64; // q1 | stack - 0x11a7
  let mut v552: u64; // d0 | stack - 0x119f
  let mut v553: u64; // q0 | stack - 0x1197
  let mut v554: u64; // d1 | stack - 0x118f
  let mut v555: u64; // q1 | stack - 0x1187
  let mut v556: u64; // d0 | stack - 0x117f
  let mut v557: [u8; 7]; // stack - 0x1177 | stack - 0x2338
  let mut v558: u8; // stack - 0x1170 | stack - 0x2331
  let mut v559: [u8; 15]; // stack - 0x116f
  let mut v560: u64; // stack - 0x1070
  
  v560 = 0;
  v303 = 0;
  v57 = 0;
  v51 = *a3;
  v32 = a1;
  v58 = a2;
  v40 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView32cursor_occupies_phantom_composer(a0,v51);
  if *((a0 + 0x290a) as *mut u8) & 1 != 0 { // branch-flip
// label_10263f92c:
    if a1 == core::ptr::null_mut__ {
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v11,0x107e45e56,0x34,0x109638118);
    v59 = 0;
    v51 = *a3;
    v46 = v11;
// label_102640b80:
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19with_thread_context(&mut v12,a0,v46,v51);
    __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v12,v51);
  }
  else {
    if v40 & 1 == 0 {
      v10._0_16_ = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView13cursor_offset(a0,v51);
      v53 = SUB168(v10._0_16_,8);
      if SUB168(v10._0_16_,0) == 1 {
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(&mut v13,a0 + 0x290);
        __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot18trailing_draft_run(&mut v12,&mut v13);
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v14,a0 + 0x290);
        if v53 != __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a0 + 0x290) as *mut *mut *mut *mut *mut *mut *mut u8 { // branch-flip
// label_10263facc:
          v36 = __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode14composer_draft(&mut v12,a0 + 0x290,v51);
          if ((v36 == 0 || (v53 < *((v36 + 0x100) as *mut *mut *mut *mut *mut *mut *mut *mut u8))) || (*((v36 + 0x108) as *mut *mut *mut *mut *mut *mut *mut *mut u8) < v53)) {
            v10._0_16_ = __RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun30empty_final_boundary_for_actor(&mut v12,&mut v14);
            if ((SUB168(v10._0_16_,0) != 1 || (SUB168(v10._0_16_,8) != v53)) && (__RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView34cursor_is_in_editable_user_message(a0,v53,v51) == 0)) {
              v36 = CONCAT62(v305,CONCAT11(v304,v12));
              if v36 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v306,v36 << 7,8);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread16transcript_index13DraftFragmentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v26);
              if v26 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._0_8_,v26 * 0x138,8);
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(&mut v13);
              /* kuna: unstructured goto to label_10263f92c */ panic!("kuna: unstructured goto to label_10263f92c");
            }
          }
        }
        else if __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode14composer_draft(&mut v12,a0 + 0x290,v51) == 0 {
          v286 = v75;
          v15 = v14;
          v288 = v77;
          v287 = v76;
          if __RNvMs6_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_16TrailingDraftRun29has_active_composer_for_actor(&mut v12,&mut v15) & 1 == 0 {
            /* kuna: unstructured goto to label_10263facc */ panic!("kuna: unstructured goto to label_10263facc");
          }
        }
        v15 = v53;
        v51 = __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updatebNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB1F_10ThreadView32cursor_is_in_frozen_inline_block0EB1F_(a0 + 0x2a0,&mut v15);
        v36 = CONCAT62(v305,CONCAT11(v304,v12));
        if v36 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v306,v36 << 7,8);
        }
        if v5._8_8_ != 0 {
          v53 = (v5._0_8_ + 0x110) as *mut *mut *mut *mut *mut *mut *mut u8;
          v36 = v5._8_8_;
          loop {
            v35 = **v53;
            **v53 = (v35 as i64 + -1) as *mut *mut *mut *mut *mut u8;
            LORelease();
            if v35 == 0x1 as *mut *mut *mut *mut *mut u8 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v53);
            }
            v53 = &mut v53[0x27];
            v36 -= 1;
            if !(v36 != 0) {
              break;
            }
          }
        }
        if v26 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._0_8_,v26 * 0x138,8);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(&mut v13);
        if v51 & 1 == 0 {
          v51 = *a3;
          v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,*((a0 + 0x20c0) as *mut u32),*((a0 + 0x20c4) as *mut u32));
          v47 = SUB168(v10._0_16_,8);
          v36 = SUB168(v10._0_16_,0);
          /* kuna: unstructured goto to label_10263fd28 */ panic!("kuna: unstructured goto to label_10263fd28");
        }
      }
      /* kuna: unstructured goto to label_10263f92c */ panic!("kuna: unstructured goto to label_10263f92c");
    }
    v10._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v51 + 0x28,*((a0 + 0x20c0) as *mut u32),*((a0 + 0x20c4) as *mut u32));
    v47 = SUB168(v10._0_16_,8);
    v36 = SUB168(v10._0_16_,0);
// label_10263fd28:
    if (v36 == 0 || ((**((v47 + 0x18) as *mut *mut *const ()))(&mut v13), CONCAT71(v430,v429) != -0x2a575e34401a88c8 || CONCAT71(v428,v13) != -0x12c3807cb550b74f)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32898,0x2c,0x10962ffc0);
// label_10263fd50:
      v55 = 0xff;
// label_10263fe70:
      if *((a0 + 0x18c0) as *mut i64) == -1 {
        v10._0_16_ = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView13cursor_offset(a0,*a3);
        if SUB168(v10._0_16_,0) != 1 {
          /* kuna: unstructured goto to label_102640bd0 */ panic!("kuna: unstructured goto to label_102640bd0");
        }
        if SUB168(v10._0_16_,8) < (__RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19editable_area_start(a0) as u64) {
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView15arm_resend_mode(a0,SUB168(v10._0_16_,8),a3);
        }
      }
      if v51 & 1 != 0 { // branch-flip
        v52 = *((a0 + 0x22f0) as *mut *mut u64);
        if v52 != core::ptr::null_mut__ { // branch-flip
          v51 = *v52;
          *v52 = v51 + 1;
          if 0xffffffffffffffff <= v51 {
            (*(SoftwareBreakpoint(1,0x102641024) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          v118 = *((a0 + 0x22f8) as *mut i64);
          v50 = *a3;
          v25 = v52;
          v10._0_16_ = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView34interactive_shell_insertion_offset(a0,v50);
          if SUB168(v10._0_16_,0) != 1 { // branch-flip
            v51 = 2;
// label_102640268:
            v56 = 0xff;
            v50 = *v52 - 1;
            *v52 = v50;
            v3 = 0xff;
          }
          else {
            __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread32reserve_interactive_shell_layout(&mut v13,a0 + 0x290,SUB168(v10._0_16_,8));
            v56 = *(v53 as *mut u8);
            if v56 == 0xff {
// label_102640260:
              v51 = 3;
              v52 = v25;
              /* kuna: unstructured goto to label_102640268 */ panic!("kuna: unstructured goto to label_102640268");
            }
            v3 = *((v53 as i64 + 1) as *mut u8);
            v51 = (v3 as u8) as u64;
            memcpy(&mut v15,(&mut v13 as u64 | 2) as *mut (),0x3fe);
            v12 = v56;
            v304 = v3;
            memcpy((&mut v12 as u64 | 2) as *mut (),&mut v15,0x3fe);
            v10._0_16_ = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread14resolve_anchor(a0 + 0x290,&mut v19);
            if (SUB168(v10._0_16_,0) & 1 == 0 || (v9._0_16_ = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread14resolve_anchor(a0 + 0x290,&mut v20), SUB168(v9._0_16_,0) != 1)) {
              /* kuna: unstructured goto to label_102640260 */ panic!("kuna: unstructured goto to label_102640260");
            }
            v428 = SUB167(v10._0_16_,9);
            v13 = SUB161(v10._0_16_,8);
            v430 = SUB167(v9._0_16_,9);
            v429 = SUB161(v9._0_16_,8);
            v431 = 0x107e45d;
            v31 = 0x7b;
            v433 = 0;
            v432 = 6;
            __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0ECs8IpwkmZUuEM_11thread_view(&mut v17,a0 + 0x2a0,&mut v13);
            v36 = CONCAT53(v125,CONCAT12(v124,CONCAT11(v123,v17)));
            if v36 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v127,v126),v36 << 4,8);
            }
            __RNvMs5_CshvfOvuTnwyl_21delta_remote_protocolNtB5_17TerminalSessionId3new(&mut v21);
            v428 = ((&mut v21 as u64) >> 8) as [u8; 7];
            v13 = &mut v21 as u8;
            v430 = 0x1058eb7;
            v429 = 0x44;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v22,0x1093507d9,&mut v13);
            v10._0_16_ = __RNvMsq_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE15copy_from_sliceCs8IpwkmZUuEM_11thread_view(v121,v122);
            v120 = SUB168(v10._0_16_,8);
            v30 = SUB168(v10._0_16_,0);
            if v22 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v121,v22,1);
            }
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread6buffer(&mut v13,a0 + 0x290);
            v209 = v119;
            v18._0_8_ = v21 as [u8; 8];
            __RNvMs_NtCs8Xwf1g8Uyxg_8tools_ui14terminal_stateNtB4_18TerminalBlockState18remote_interactive(&mut v17,&mut v13,v18);
            v44 = CONCAT71(v442,v23) as *mut i64;
            if (v44 != core::ptr::null_mut__ && (v36 = *v44, *v44 = v36 + -1, v36 + -1 == 0)) {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client8OpenFileE9drop_slowBH_(&mut v23);
            }
            v36 = *(CONCAT71(v443,v27) as *mut i64);
            *(CONCAT71(v443,v27) as *mut i64) = v36 + -1;
            LORelease();
            if v36 != 1 { // branch-flip
              v36 = *(CONCAT71(v444,v28) as *mut i64) + -1;
              *(CONCAT71(v444,v28) as *mut i64) = v36;
              if v36 != 0 {
                /* kuna: unstructured goto to label_102640094 */ panic!("kuna: unstructured goto to label_102640094");
              }
// label_102640384:
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v28);
              v36 = *(CONCAT71(v445,v24) as *mut i64);
              *(CONCAT71(v445,v24) as *mut i64) = v36 + -1;
              LORelease();
            }
            else {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v27);
              v36 = *(CONCAT71(v444,v28) as *mut i64) + -1;
              *(CONCAT71(v444,v28) as *mut i64) = v36;
              if v36 == 0 {
                /* kuna: unstructured goto to label_102640384 */ panic!("kuna: unstructured goto to label_102640384");
              }
// label_102640094:
              v36 = *(CONCAT71(v445,v24) as *mut i64);
              *(CONCAT71(v445,v24) as *mut i64) = v36 + -1;
              LORelease();
            }
            if v36 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v24);
            }
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v13,a0 + 0x290);
            v4 = *(v53 as *mut u8);
            if v4 == 0x1 {
              v144._0_16_ = *((v53 as i64 + 1) as *mut [u8; 16]);
            }
            if v143 != 0xff {
              v57 = __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruENCNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB2w_10ThreadView29open_remote_interactive_shell00EB2w_(a0 + 0x2a0,v29);
            }
            v42 = v120;
            v44 = v30;
            v36 = *v30;
            *v30 = v36 + 1;
            if v36 < 0 {
              (*(SoftwareBreakpoint(1,0x102641024) as *mut *const ()))();
              return;
            }
            v169 = v327;
            v170 = v328;
            v171 = v329;
            v172 = v330;
            v173 = v331;
            v174 = v332;
            v175 = v333;
            v176 = v334;
            v161 = v319;
            v162 = v320;
            v163 = v321;
            v164 = v322;
            v165 = v323;
            v166 = v324;
            v167 = v325;
            v168 = v326;
            v145 = CONCAT62(v305,CONCAT11(v304,v12));
            v151 = v6._0_8_;
            v152 = v6._8_8_;
            v149 = v5._0_8_;
            v150 = v5._8_8_;
            v147 = v307;
            v148 = v26;
            v146 = v306;
            v158 = CONCAT17(v314,v313);
            v159 = CONCAT17(v316,v315);
            v160 = CONCAT17(v318,v317);
            v157 = v312;
            v155 = v310;
            v156 = v311;
            v153 = v308;
            v154 = v309;
            v201 = v357;
            v202 = v358;
            v203 = v359;
            v204 = v360;
            v205 = v361;
            v206 = v362;
            v207 = v363;
            v208 = v364;
            v193 = v20;
            v194 = v350;
            v195 = v351;
            v196 = v352;
            v197 = v353;
            v198 = v354;
            v199 = v355;
            v200 = v356;
            v183 = v340;
            v184 = v341;
            v181 = v338;
            v182 = v339;
            v179 = v336;
            v180 = v337;
            v177 = ((v19 as u64) >> 8) as [u8; 7];
            v16 = v19 as u8;
            v178 = v335;
            v191 = v348;
            v192 = v349;
            v189 = v346;
            v190 = v347;
            v187 = v344;
            v188 = v345;
            v185 = v342;
            v186 = v343;
            v230 = v387;
            v231 = v388;
            v232 = v389;
            v233 = v390;
            v234 = v391;
            v235 = v392;
            v236 = v393;
            v237 = v394;
            v222 = v379;
            v223 = v380;
            v224 = v381;
            v225 = v382;
            v226 = v383;
            v227 = v384;
            v228 = v385;
            v229 = v386;
            v214 = v371;
            v215 = v372;
            v212 = v369;
            v213 = v370;
            v210 = v367;
            v211 = v368;
            v209 = v366;
            v18._0_8_ = v365 as [u8; 8];
            v221._0_16_ = v378._0_16_;
            v220._0_16_ = v377._0_16_;
            v218 = v375;
            v219 = v376;
            v216 = v373;
            v217 = v374;
            if v395 != 0xff {
              v272 = ((v419 as u64) >> 8) as [u8; 7];
              v271 = v419 as u8;
              v274 = ((v420 as u64) >> 8) as [u8; 7];
              v273 = v420 as u8;
              v276 = ((v421 as u64) >> 8) as [u8; 7];
              v275 = v421 as u8;
              v278 = ((v422 as u64) >> 8) as [u8; 7];
              v277 = v422 as u8;
              v280 = ((v423 as u64) >> 8) as [u8; 7];
              v279 = v423 as u8;
              v282 = ((v424 as u64) >> 8) as [u8; 7];
              v281 = v424 as u8;
              v284 = ((v425 as u64) >> 8) as [u8; 7];
              v283 = v425 as u8;
              v285 = v426;
              v256 = ((v411 as u64) >> 8) as [u8; 7];
              v255 = v411 as u8;
              v258 = ((v412 as u64) >> 8) as [u8; 7];
              v257 = v412 as u8;
              v260 = ((v413 as u64) >> 8) as [u8; 7];
              v259 = v413 as u8;
              v262 = ((v414 as u64) >> 8) as [u8; 7];
              v261 = v414 as u8;
              v264 = ((v415 as u64) >> 8) as [u8; 7];
              v263 = v415 as u8;
              v266 = ((v416 as u64) >> 8) as [u8; 7];
              v265 = v416 as u8;
              v268 = ((v417 as u64) >> 8) as [u8; 7];
              v267 = v417 as u8;
              v270 = ((v418 as u64) >> 8) as [u8; 7];
              v269 = v418 as u8;
              v244 = v402;
              v245 = v403;
              v242 = v400;
              v243 = v401;
              v240 = v398;
              v241 = v399;
              v238 = v396;
              v239 = v397;
              v254 = SUB157(v410._0_15_,8);
              v253 = SUB158(v410._0_15_,0);
              v252 = v409;
              v251 = SUB157(v408._0_15_,8);
              v250 = SUB158(v408._0_15_,0);
              v248 = v406;
              v249 = v407;
              v246 = v404;
              v247 = v405;
            }
            v459 = v327;
            v460 = v328;
            v461 = v329;
            v462 = v330;
            v463 = v331;
            v464 = v332;
            v465 = v333;
            v466 = v334;
            v451 = v319;
            v452 = v320;
            v453 = v321;
            v454 = v322;
            v455 = v323;
            v456 = v324;
            v457 = v325;
            v458 = v326;
            v441 = ((v308 as u64) >> 8) as [u8; 7];
            v440 = v308 as u8;
            v442 = ((v309 as u64) >> 8) as [u8; 7];
            v23 = v309 as u8;
            v443 = ((v310 as u64) >> 8) as [u8; 7];
            v27 = v310 as u8;
            v444 = ((v311 as u64) >> 8) as [u8; 7];
            v28 = v311 as u8;
            v445 = ((v312 as u64) >> 8) as [u8; 7];
            v24 = v312 as u8;
            v447 = ((v158 as u64) >> 8) as [u8; 7];
            v446 = v313 as u8;
            v449 = ((v159 as u64) >> 8) as [u8; 7];
            v448 = v315 as u8;
            v428 = ((v145 as u64) >> 8) as [u8; 7];
            v13 = v12;
            v430 = ((v306 as u64) >> 8) as [u8; 7];
            v429 = v306 as u8;
            v431 = ((v307 as u64) >> 8) as [u8; 7];
            v31 = v307 as u8;
            v433 = ((v26 as u64) >> 8) as [u8; 7];
            v432 = v26 as u8;
            v435 = SUB167(v5._0_16_,1);
            v434 = SUB161(v5._0_16_,0);
            v436 = v5._8_8_;
            v438 = SUB167(v6._0_16_,1);
            v437 = SUB161(v6._0_16_,0);
            v439 = v6._8_8_;
            v490 = v357;
            v491 = v358;
            v492 = v359;
            v493 = v360;
            v494 = v361;
            v495 = v362;
            v496 = v363;
            v497 = v364;
            v482 = v20;
            v483 = v350;
            v484 = v351;
            v485 = v352;
            v486 = v353;
            v487 = v354;
            v488 = v355;
            v489 = v356;
            v474 = v342;
            v475 = v343;
            v476 = v344;
            v477 = v345;
            v478 = v346;
            v479 = v347;
            v480 = v348;
            v481 = v349;
            v467 = v335;
            v468 = v336;
            v469 = v337;
            v470 = v338;
            v471 = v339;
            v472 = v340;
            v473 = v341;
            v522 = v387;
            v523 = v388;
            v524 = v389;
            v525 = v390;
            v526 = v391;
            v527 = v392;
            v528 = v393;
            v529 = v394;
            v514 = v379;
            v515 = v380;
            v516 = v381;
            v517 = v382;
            v518 = v383;
            v519 = v384;
            v520 = v385;
            v521 = v386;
            v506 = v373;
            v507 = v374;
            v508 = v375;
            v509 = v376;
            v220._0_8_ = SUB168(v377._0_16_,0);
            v220._8_8_ = SUB168(v377._0_16_,8);
            v221._0_8_ = SUB168(v378._0_16_,0);
            v221._8_8_ = SUB168(v378._0_16_,8);
            v510 = v220._0_8_;
            v511 = v220._8_8_;
            v512 = v221._0_8_;
            v513 = v221._8_8_;
            v498 = v365;
            v499 = v366;
            v500 = v367;
            v501 = v368;
            v502 = v369;
            v503 = v370;
            v504 = v371;
            v505 = v372;
            *(&mut v53[0x60] as *mut u8) = v395;
            v552 = CONCAT17(v273,v272);
            v553 = CONCAT17(v275,v274);
            v554 = CONCAT17(v277,v276);
            v555 = CONCAT17(v279,v278);
            v556 = CONCAT17(v281,v280);
            v557 = v282;
            v544 = CONCAT17(v257,v256);
            v545 = CONCAT17(v259,v258);
            v546 = CONCAT17(v261,v260);
            v547 = CONCAT17(v263,v262);
            v548 = CONCAT17(v265,v264);
            v549 = CONCAT17(v267,v266);
            v550 = CONCAT17(v269,v268);
            v551 = CONCAT17(v271,v270);
            v536 = v246;
            v537 = v247;
            v538 = v248;
            v539 = v249;
            v541 = CONCAT17(v252,v251);
            v543 = CONCAT17(v255,v254);
            v540 = v250;
            v542 = v253;
            v530 = v238;
            v531 = v239;
            v532 = v240;
            v533 = v241;
            v8._8_8_ = v245;
            v8._0_8_ = v244;
            v534 = v242;
            v535 = v243;
            v9._1_7_ = v284;
            v9[0] = v283;
            v9._8_8_ = v285;
            v559._0_15_ = SUB1615(v9._0_16_,1);
            v558 = v283;
            v450 = v160;
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v16,a0 + 0x290);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x188,8) as *mut u64;
            if v41 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x188); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            *v41 = 1;
            v41[1] = 1;
            memcpy(&mut v41[2],&mut v17,0x178);
            v18._0_8_ = 3;
            __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread36insert_interactive_shell_with_status(a0 + 0x290,v44,v42,&mut v13,&mut v16,v41,0x109637ff0,v18);
            if *((a0 + 0x2548) as *mut i64) != -1 {
              v441 = ((*((a0 + 0x25b0) as *mut u64) as u64) >> 8) as [u8; 7];
              v440 = *((a0 + 0x25b0) as *mut u64) as u8;
              v442 = ((*((a0 + 0x25b8) as *mut u64) as u64) >> 8) as [u8; 7];
              v23 = *((a0 + 0x25b8) as *mut u64) as u8;
              v443 = ((*((a0 + 0x25c0) as *mut u64) as u64) >> 8) as [u8; 7];
              v27 = *((a0 + 0x25c0) as *mut u64) as u8;
              v444 = ((*((a0 + 0x25c8) as *mut u64) as u64) >> 8) as [u8; 7];
              v28 = *((a0 + 0x25c8) as *mut u64) as u8;
              v450 = *((a0 + 0x25e8) as *mut u64);
              v445 = ((*((a0 + 0x25d0) as *mut u64) as u64) >> 8) as [u8; 7];
              v24 = *((a0 + 0x25d0) as *mut u64) as u8;
              v447 = ((*((a0 + 0x25d8) as *mut u64) as u64) >> 8) as [u8; 7];
              v446 = *((a0 + 0x25d8) as *mut u64) as u8;
              v449 = ((*((a0 + 0x25e0) as *mut u64) as u64) >> 8) as [u8; 7];
              v448 = *((a0 + 0x25e0) as *mut u64) as u8;
              v428 = ((*((a0 + 0x2570) as *mut u64) as u64) >> 8) as [u8; 7];
              v13 = *((a0 + 0x2570) as *mut u64) as u8;
              v430 = ((*((a0 + 0x2578) as *mut u64) as u64) >> 8) as [u8; 7];
              v429 = *((a0 + 0x2578) as *mut u64) as u8;
              v431 = ((*((a0 + 0x2580) as *mut u64) as u64) >> 8) as [u8; 7];
              v31 = *((a0 + 0x2580) as *mut u64) as u8;
              v433 = ((*((a0 + 0x2588) as *mut u64) as u64) >> 8) as [u8; 7];
              v432 = *((a0 + 0x2588) as *mut u64) as u8;
              v10._0_16_ = *((a0 + 0x2590) as *mut [u8; 16]);
              v9._0_16_ = *((a0 + 0x25a0) as *mut [u8; 16]);
              v436 = SUB168(v10._0_16_,8);
              v435 = SUB167(v10._0_16_,1);
              v434 = SUB161(v10._0_16_,0);
              v439 = SUB168(v9._0_16_,8);
              v438 = SUB167(v9._0_16_,1);
              v437 = SUB161(v9._0_16_,0);
              __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView26clear_remote_shell_startup(a0,&mut v13,v50);
              v48 = *((a0 + 0x2548) as *mut u64);
              if (v48 != 0xffffffffffffffff && (4 <= v48)) {
                if v48 != 4 { // branch-flip
                  (**((*((a0 + 0x2550) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 + 0x2568) as *mut u64),*((a0 + 0x2558) as *mut u64),*((a0 + 0x2560) as *mut u64));
                }
                else if *((a0 + 0x2550) as *mut i64) != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 + 0x2558) as *mut u64),*((a0 + 0x2550) as *mut i64),1);
                }
              }
            }
            *((a0 + 0x2548) as *mut u64) = 0;
            *((a0 + 0x2570) as *mut u8) = v56;
            *((a0 + 0x2571) as *mut u8) = v3;
            *((a0 + 0x25e0) as *mut u64) = CONCAT62(v300,v299);
            *((a0 + 0x25e8) as *mut u64) = v301;
            *((a0 + 0x25b2) as *mut i64) = v293;
            *((a0 + 0x25ba) as *mut i64) = v294;
            *((a0 + 0x25c2) as *mut i64) = v295;
            *((a0 + 0x25ca) as *mut i64) = v296;
            *((a0 + 0x25d2) as *mut i64) = v297;
            *((a0 + 0x25da) as *mut u64) = CONCAT26(v299,v298);
            *((a0 + 0x2572) as *mut *mut *mut *mut *mut *mut *mut *mut u8) = v15;
            *((a0 + 0x257a) as *mut u64) = CONCAT35(v287,v286);
            *((a0 + 0x2582) as *mut u64) = CONCAT35(v289,v288);
            *((a0 + 0x258a) as *mut i64) = v290;
            *((a0 + 0x2592) as *mut [u8; 16]) = v291._0_16_;
            *((a0 + 0x25a2) as *mut [u8; 16]) = v292._0_16_;
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView38sync_remote_shell_startup_presentation(a0,v50);
            v36 = v118;
            v52 = v25;
            v177 = 0;
            v16 = b'\0';
            v178 = 1;
            v179 = 0;
            v210 = 0x60000020;
            v209 = 0x109638740;
            v18._0_8_ = &mut v16 as [u8; 8];
            v39 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(&mut v30[2],v120,v18);
            if v39 != 0 {
              /* kuna: unstructured goto to label_102641030 */ panic!("kuna: unstructured goto to label_102641030");
            }
            v47 = *((v36 + 0x10) as *mut i64);
            v430 = ((v178 as u64) >> 8) as [u8; 7];
            v429 = v178 as u8;
            v428 = v177;
            v13 = v16;
            v431 = ((v179 as u64) >> 8) as [u8; 7];
            v31 = v179 as u8;
            __RNvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB5_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE7versionCs8IpwkmZUuEM_11thread_view(&mut v24,a0 + 0x2a0);
            __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v18,a0 + 0x290);
            v438 = SUB167(v18._0_16_,1);
            v437 = SUB161(v18._0_16_,0);
            v439 = v209;
            v442 = ((v211 as u64) >> 8) as [u8; 7];
            v23 = v211 as u8;
            v441 = ((v210 as u64) >> 8) as [u8; 7];
            v440 = v210 as u8;
            v443 = ((v21 as u64) >> 8) as [u8; 7];
            v27 = v21 as u8;
            v444 = ((v119 as u64) >> 8) as [u8; 7];
            v28 = v119 as u8;
            v433 = 0xffffffffffffff;
            v432 = 0xff;
            *(&mut v53[0x11] as *mut bool) = v4 == 0x1;
            *((v53 as i64 + 0x89) as *mut [u8; 16]) = v144._0_16_;
            v10._0_16_ = (**((v36 + 0x20) as *mut *mut *const ()))(v52 as i64 + (v47 - 1 & 0xfffffffffffffff0) + 0x10,&mut v13,v50);
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView30watch_remote_interactive_shell(a0,&mut v12,v143 != 0xff,v57,SUB168(v10._0_16_,0),SUB168(v10._0_16_,8),a3);
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView32finalize_interactive_shell_block(a0,&mut v12,a3);
            *(v53 as *mut u8) = 0x1;
            __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity26InlineTerminalCreatedEventNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB1Q_10ThreadView30record_inline_terminal_created0EB1Q_(a0,&mut v13);
            memcpy(&mut v14,&mut v15,0x3fe);
            v36 = *v30;
            *v30 = v36 + -1;
            LORelease();
            if v36 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v30);
            }
            v50 = *v25 - 1;
            *v25 = v50;
            v3 = v56;
          }
          v33 = v56;
          if v50 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v25);
            v33 = v3;
          }
        }
        else {
          v51 = 1;
          v33 = 0xff;
        }
      }
      else {
        v52 = *((a0 + 0x22e0) as *mut *mut u64);
        if v52 == core::ptr::null_mut__ {
          v51 = 0;
          v33 = 0xff;
          /* kuna: unstructured goto to label_102640ac0 */ panic!("kuna: unstructured goto to label_102640ac0");
        }
        v51 = *v52;
        *v52 = v51 + 1;
        if 0xffffffffffffffff <= v51 {
          (*(SoftwareBreakpoint(1,0x102641024) as *mut *const ()))();
          return;
        }
        v209 = *((a0 + 0x22e8) as *mut u64);
        v18._0_8_ = v52 as [u8; 8];
        v51 = *a3;
        v10._0_16_ = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView34interactive_shell_insertion_offset(a0,v51);
        if SUB168(v10._0_16_,0) != 1 { // branch-flip
// label_102640218:
          v51 = 2;
// label_10264021c:
          v56 = 0xff;
          v36 = *(v18._0_8_ as *mut i64) + -1;
          *(v18._0_8_ as *mut i64) = v36;
          v33 = 0xff;
        }
        else {
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(&mut v13,a0 + 0x290,SUB168(v10._0_16_,8),0);
          if *(v53 as *mut u8) == 0xff {
            /* kuna: unstructured goto to label_102640218 */ panic!("kuna: unstructured goto to label_102640218");
          }
          v123 = *((v53 as i64 + 1) as *mut u8);
          v134 = *((v53 as i64 + 0x42) as *mut u64);
          v135 = *((v53 as i64 + 0x4a) as *mut u64);
          v136 = *((v53 as i64 + 0x52) as *mut u64);
          v137 = *((v53 as i64 + 0x5a) as *mut u64);
          v138 = *((v53 as i64 + 0x62) as *mut u64);
          v139 = *((v53 as i64 + 0x6a) as *mut u64) as [u8; 6];
          v141 = ((v449 as [u8; 7]) >> 8) as [u8; 6];
          v140 = CONCAT71(v449,v448) as u16;
          v142 = v450;
          v42 = *((v53 as i64 + 2) as *mut u64);
          v126 = ((v42 as u64) >> 0x30) as u16;
          v125 = ((v42 as u64) >> 8) as [u8; 5];
          v124 = v42 as u8;
          v128 = ((*((v53 as i64 + 10) as *mut u64) as u64) >> 0x30) as u16;
          v127 = *((v53 as i64 + 10) as *mut u64) as [u8; 6];
          v129 = *((v53 as i64 + 0x12) as *mut u64);
          v130 = *((v53 as i64 + 0x1a) as *mut u64);
          v131 = *((v53 as i64 + 0x22) as *mut u64);
          v132 = *((v53 as i64 + 0x2a) as *mut u64);
          v133._0_16_ = *((v53 as i64 + 0x32) as *mut [u8; 16]);
          v17 = *(v53 as *mut u8);
          (**((v209 + 0x18) as *mut *mut *const ()))(&mut v13,v18._0_8_ as i64 + (*((v209 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v17,v51);
          v56 = *(v53 as *mut u8);
          if v56 == 0xff {
            v51 = 0;
            /* kuna: unstructured goto to label_10264021c */ panic!("kuna: unstructured goto to label_10264021c");
          }
          v3 = *((v53 as i64 + 1) as *mut u8);
          v51 = (v3 as u8) as u64;
          memcpy(&mut v15,(&mut v13 as u64 | 2) as *mut (),0x3fe);
          v12 = v56;
          v304 = v3;
          memcpy((&mut v12 as u64 | 2) as *mut (),&mut v15,0x3fe);
          __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView32finalize_interactive_shell_block(a0,&mut v12,a3);
          *(v53 as *mut u8) = b'\0';
          __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity26InlineTerminalCreatedEventNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB1Q_10ThreadView30record_inline_terminal_created0EB1Q_(a0,&mut v13);
          memcpy(&mut v14,&mut v15,0x3fe);
          v36 = *(v18._0_8_ as *mut i64) + -1;
          *(v18._0_8_ as *mut i64) = v36;
          v33 = v56;
        }
        if v36 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(v18);
          v33 = v56;
        }
      }
// label_102640ac0:
      v44 = v32;
      if v33 != 0xff {
        v105 = ((v82 as u64) >> 0x30) as u16;
        v104 = v82 as [u8; 6];
        v107 = ((v83 as u64) >> 0x30) as u16;
        v106 = v83 as [u8; 6];
        v109 = ((v84 as u64) >> 0x30) as u16;
        v108 = v84 as [u8; 6];
        v111 = ((v85 as u64) >> 0x30) as u16;
        v110 = v85 as [u8; 6];
        v113 = ((v86 as u64) >> 0x30) as u16;
        v112 = v86 as [u8; 6];
        v114 = v87;
        v116 = v89;
        v115 = v88;
        v117 = v90;
        v93 = ((v14 as u64) >> 0x30) as u16;
        v92 = SUB86(v14,0);
        v95 = ((v76 as [u8; 3]) >> 8) as u16;
        v94 = CONCAT35(v76,v75) as [u8; 6];
        v97 = ((v78 as [u8; 3]) >> 8) as u16;
        v96 = CONCAT35(v78,v77) as [u8; 6];
        v99 = ((v79 as u64) >> 0x30) as u16;
        v98 = v79 as [u8; 6];
        v101 = SUB162(v80._0_16_,0xe);
        v100._0_14_ = SUB1614(v80._0_16_,0);
        v91 = v51 as u8;
        v103 = SUB162(v81._0_16_,0xe);
        v102._0_14_ = SUB1614(v81._0_16_,0);
        if v32 != core::ptr::null_mut__ { // branch-flip
          v209 = v58;
          v18._0_8_ = v32 as [u8; 8];
          __RNvCs8IpwkmZUuEM_11thread_view18shell_code_prefill(&mut v13,&mut v32[2]);
          v36 = CONCAT71(v428,v13);
          if v36 == -1 {
            __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(&mut v15,0x107e45a13,0x4d,0x109637bb8);
            v302 = 0;
            v51 = *a3;
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19with_thread_context(&mut v12,a0,&mut v15,v51);
            __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v12,v51);
            memcpy(&mut v31,&mut v12,0x130);
            v428 = 0;
            v13 = 0x1c;
            __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a3,&mut v13);
// label_102640f10:
            v36 = *v44;
            *v44 = v36 + -1;
            LORelease();
            if v36 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v18);
            }
            /* kuna: unstructured goto to label_102640f2c */ panic!("kuna: unstructured goto to label_102640f2c");
          }
          v47 = CONCAT71(v430,v429);
          v49 = CONCAT71(v431,v31);
          __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread32interactive_shell_status_changes(&mut v12,a0 + 0x290,&mut v33);
          if v427 == 0x2 {
            if v36 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v36,1);
            }
            /* kuna: unstructured goto to label_102640f10 */ panic!("kuna: unstructured goto to label_102640f10");
          }
          memcpy(&mut v13,&mut v12,0x9c0);
          v308 = CONCAT62(v104,v103);
          v309 = CONCAT62(v106,v105);
          v310 = CONCAT62(v108,v107);
          v311 = CONCAT62(v110,v109);
          v312 = CONCAT62(v112,v111);
          v314 = ((v114 as [u8; 6]) >> 0x28) as u8;
          v313 = CONCAT62(v114,v113) as [u8; 7];
          v316 = ((v116 as [u8; 6]) >> 0x28) as u8;
          v315 = CONCAT62(v116,v115) as [u8; 7];
          v318 = ((v117 as u64) >> 0x38) as u8;
          v317 = v117 as [u8; 7];
          v306 = CONCAT62(v94,v93);
          v307 = CONCAT62(v96,v95);
          v26 = CONCAT62(v98,v97);
          v305 = v92;
          v304 = v91;
          v12 = v33;
          v5._2_14_ = v100._0_14_;
          v5._0_2_ = v99;
          v6._2_14_ = v102._0_14_;
          v6._0_2_ = v101;
          v40 = a3[1];
          v51 = a3[2];
          if (v51 != 0xffffffffffffffff && (v54 = *((v51 + 8) as *mut i64), *((v51 + 8) as *mut i64) = v54 + 1, v54 < 0)) {
            (*(SoftwareBreakpoint(1,0x102641024) as *mut *const ()))();
            return;
          }
          v50 = *a3;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v15,v50,0x109637ba0);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2050,8) as *mut i64;
          if v43 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102641054 */ panic!("kuna: unstructured goto to label_102641054");
          }
          *v43 = v36;
          v43[1] = v47;
          v43[2] = v49;
          memcpy(&mut v43[3],&mut v13,0x9c0);
          v43[0x143] = v308;
          v43[0x144] = v309;
          v43[0x145] = v310;
          v43[0x146] = v311;
          v43[0x147] = v312;
          v43[0x148] = CONCAT17(v314,v313);
          v43[0x149] = CONCAT17(v316,v315);
          v43[0x14a] = CONCAT17(v318,v317);
          v43[0x13b] = CONCAT62(v305,CONCAT11(v304,v12));
          v43[0x13c] = v306;
          v43[0x13d] = v307;
          v43[0x13e] = v26;
          v43[0x13f] = v5._0_8_;
          v43[0x140] = v5._8_8_;
          v43[0x141] = v6._0_8_;
          v43[0x142] = v6._8_8_;
          v43[0x14b] = v40;
          v43[0x14c] = v51;
          v51 = a3[4];
          v43[0x14d] = a3[3];
          v43[0x14e] = v51;
          v43[0x157] = v293;
          v43[0x158] = v294;
          v43[0x159] = v295;
          v43[0x15a] = v296;
          v43[0x15b] = v297;
          v43[0x14f] = v15 as i64;
          v43[0x150] = CONCAT35(v287,v286);
          v43[0x151] = CONCAT35(v289,v288);
          v43[0x152] = v290;
          *(&mut v43[0x153] as *mut [u8; 16]) = v291._0_16_;
          *(&mut v43[0x155] as *mut [u8; 16]) = v292._0_16_;
          *(&mut v43[0x409] as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v41 != core::ptr::null_mut__ {
            *v41 = v43 as u64;
            v41[1] = 0x109630398;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8IpwkmZUuEM_11thread_view(&mut v17,v50 + 0x298,v41,0x10962fff8,0x109637ba0);
            v36 = *((a0 + 0x2678) as *mut i64);
            if v36 == *((a0 + 0x2668) as *mut i64) {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(a0 + 0x2668);
            }
            v7[1] = v123;
            v7[0] = v17;
            v7[2] = v124;
            v7._3_5_ = v125;
            v7._8_2_ = v126;
            v7._10_6_ = v127;
            *((*((a0 + 0x2670) as *mut i64) + v36 * 0x10) as *mut [u8; 16]) = v7._0_16_;
            *((a0 + 0x2678) as *mut i64) = v36 + 1;
            /* kuna: unstructured goto to label_102640f10 */ panic!("kuna: unstructured goto to label_102640f10");
          }
        }
        else {
// label_102640f2c:
          if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(a0 + 0x290) == 0 {
            return;
          }
          v44 = __RNvNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle24try_onboarding_lifecycle(*a3) as *mut i64;
          if v44 == core::ptr::null_mut__ {
            return;
          }
          v125 = ((v44 as u64) >> 0x18) as [u8; 5];
          v124 = ((v44 as u64) >> 0x10) as u8;
          v123 = ((v44 as u64) >> 8) as u8;
          v17 = v44 as u8;
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v13,a0 + 0x290);
          v15 = core::ptr::null_mut__;
          v287 = 0;
          v286 = 1;
          v289 = 0;
          v288 = 0;
          v307 = 0x60000020;
          v305 = ((&mut v15 as u64) >> 0x10) as [u8; 6];
          v304 = ((&mut v15 as u64) >> 8) as u8;
          v12 = &mut v15 as u8;
          v306 = 0x109638740;
          if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v13,&mut v12) == 0 {
            v46 = v15;
            v42 = CONCAT35(v287,v286);
            __RNvMs_NtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycleNtB4_19OnboardingLifecycle22welcome_thread_flow_id(&mut v12,&mut v17,v42,CONCAT35(v289,v288));
            if v46 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v46,1);
              v44 = CONCAT53(v125,CONCAT12(v124,CONCAT11(v123,v17))) as *mut i64;
            }
            v36 = *v44;
            *v44 = v36 + -1;
            if v36 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCscGBhQFTJiu4_15delta_telemetry20onboarding_lifecycle5StateEE9drop_slowB1i_(&mut v17);
            }
            if CONCAT62(v305,CONCAT11(v304,v12)) == -1 {
              return;
            }
            v430 = ((v306 as u64) >> 8) as [u8; 7];
            v429 = v306 as u8;
            v428 = (CONCAT62(v305,CONCAT11(v304,v12)) >> 8) as [u8; 7];
            v13 = v12;
            v431 = ((v307 as u64) >> 8) as [u8; 7];
            v31 = v307 as u8;
            __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events10onboarding29OnboardingActionSelectedEventNCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB1O_10ThreadView35open_interactive_shell_with_prefills0_0EB1O_(&mut v13);
            return;
          }
// label_102641030:
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlythread_view::RevertToCursor_,0x37,v34,0x1096369d8,0x109638770);
// label_102641054:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2050);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x188);
      }
      if v40 & 1 != 0 {
        if v55 != 0xff {
          *((v53 as i64 + 0x41) as *mut i64) = v66;
          *((v53 as i64 + 0x49) as *mut i64) = v67;
          *((v53 as i64 + 0x51) as *mut i64) = v68;
          *((v53 as i64 + 0x59) as *mut i64) = v69;
          *((v53 as i64 + 0x61) as *mut i64) = v70;
          *((v53 as i64 + 0x69) as *mut u64) = CONCAT17(v72,v71);
          v449 = v73;
          v448 = v72;
          v450 = v74;
          *((v53 as i64 + 1) as *mut u64) = v60;
          *((v53 as i64 + 9) as *mut i64) = v61;
          *((v53 as i64 + 0x11) as *mut i64) = v62;
          *((v53 as i64 + 0x19) as *mut i64) = v63;
          *((v53 as i64 + 0x21) as *mut [u8; 16]) = v64._0_16_;
          *(v53 as *mut u8) = v55;
          *((v53 as i64 + 0x31) as *mut [u8; 16]) = v65._0_16_;
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v12,a0 + 0x290);
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29rollback_empty_composer_draft(a0 + 0x290,&mut v13,&mut v12);
        }
        __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView28move_cursor_to_end_of_thread(a0,a3);
      }
      v45 = *((v51 * 8 + 0x107e468d8) as *mut u64);
      v42 = *((v51 * 8 + 0x109638aa0) as *mut u64);
// label_102640b68:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(&mut v15,v42,v45,0x109638148);
      v302 = 0;
      v51 = *a3;
      v46 = &mut v15 as *mut *mut *mut *mut *mut *mut *mut u8;
      /* kuna: unstructured goto to label_102640b80 */ panic!("kuna: unstructured goto to label_102640b80");
    }
    v47 = *((v36 + 0x1430) as *mut i64);
    v54 = *((v36 + 0x1438) as *mut i64);
    v49 = *((v54 + 0x10) as *mut i64);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v13,v36);
    v37 = (**((v54 + 0xb8) as *mut *mut *const ()))(v47 + (v49 - 1 & 0xfffffffffffffff0) + 0x10,&mut v13,v51);
    if *((v36 + 0x1448) as *mut i64) != 0 { // branch-flip
      v47 = *((v36 + 0x1448) as *mut i64) + (*((*((v36 + 0x1450) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10;
    }
    else {
      v47 = 0;
    }
    v38 = __RNvNtCs8IpwkmZUuEM_11thread_view7harness29selected_harness_capabilities(v36,v47);
    v1 = 0;
    if v38 & 0xff != 2 {
      v1 = v38 >> 8 & 1;
    }
    v51 = (v37 & v1) as u64;
    if v37 & v1 != 1 {
      if *((a0 + 0x22e0) as *mut i64) != 0 {
        /* kuna: unstructured goto to label_10263fc2c */ panic!("kuna: unstructured goto to label_10263fc2c");
      }
      v42 = 0x107e45e8a;
      v45 = 0x2a;
      /* kuna: unstructured goto to label_102640b68 */ panic!("kuna: unstructured goto to label_102640b68");
    }
    v36 = *((a0 + 0x22f0) as *mut i64);
    if v36 != 0 {
      v47 = *((*((a0 + 0x22f8) as *mut i64) + 0x10) as *mut i64);
      v2 = *((*((a0 + 0x22f8) as *mut i64) + 0x18) as *mut *mut *const ());
      if (*v2)(v36 + (v47 - 1 & 0xfffffffffffffff0) + 0x10) & 1 == 0 {
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v13 as u64 | 8,a0 + 0x290);
        v428 = 0;
        v13 = b'!';
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a3,&mut v13);
      }
// label_10263fc2c:
      v53 = &mut v13 as *mut *mut *mut *mut *mut *mut *mut u8;
      if v40 & 1 == 0 {
        /* kuna: unstructured goto to label_10263fd50 */ panic!("kuna: unstructured goto to label_10263fd50");
      }
      __RNvMs_NtCs8IpwkmZUuEM_11thread_view8composerNtB6_10ThreadView28materialize_phantom_composer(&mut v13,a0,a3);
      if v452 as u8 == 0x2 {
        /* kuna: unstructured goto to label_102640bd0 */ panic!("kuna: unstructured goto to label_102640bd0");
      }
      v308 = CONCAT17(v23,v441);
      v309 = CONCAT17(v27,v442);
      v310 = CONCAT17(v28,v443);
      v311 = CONCAT17(v24,v444);
      v312 = CONCAT17(v446,v445);
      v313 = v447;
      v315 = v449;
      v314 = v448;
      v317 = ((v450 as u64) >> 8) as [u8; 7];
      v316 = v450 as u8;
      v306 = CONCAT17(v31,v430);
      v307 = CONCAT17(v432,v431);
      v26 = CONCAT17(v434,v433);
      v305 = (CONCAT17(v429,v428) >> 0x10) as [u8; 6];
      v304 = ((v428 as [u8; 7]) >> 8) as u8;
      v12 = v428 as u8;
      v5._7_8_ = v436;
      v5._0_7_ = v435;
      v5[0xf] = v437;
      v6._7_8_ = v439;
      v6._0_7_ = v438;
      v6[0xf] = v440;
      if v452 & 1 != 0 { // branch-flip
        v71 = v447;
        v74 = v450;
        v73 = v449;
        v72 = v448;
        v60 = CONCAT62(v305,v428 as i16);
        v61 = v306;
        v62 = v307;
        v63 = v26;
        v64._0_16_ = v5._0_16_;
        v65._0_16_ = v6._0_16_;
        v66 = v308;
        v67 = v309;
        v68 = v310;
        v69 = v311;
        v70 = v312;
        v55 = v13;
      }
      else {
        v55 = 0xff;
      }
      v14 = v451;
      v16 = b'\0';
      v124 = 0;
      v123 = 0x1;
      v17 = b'\0';
      v36 = a0 + 0x2030;
      v15 = &mut v14 as *mut *mut *mut *mut *mut *mut *mut u8;
      v287 = ((&mut v16 as u64) >> 0x28) as [u8; 3];
      v286 = SUB85(&mut v16,0);
      v289 = ((&mut v17 as u64) >> 0x28) as [u8; 3];
      v288 = SUB85(&mut v17,0);
      v10[0xf] = 0;
      v10._0_15_ = v18._1_15_;
      v18._0_16_ = v10._0_16_ << 8;
      v428 = ((&mut v15 as u64) >> 8) as [u8; 7];
      v13 = &mut v15 as u8;
      v430 = ((v36 as u64) >> 8) as [u8; 7];
      v429 = v36 as u8;
      v431 = ((v18 as u64) >> 8) as [u8; 7];
      v31 = SUB81(v18,0);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a3,v36,0x107e32801,0xf,&mut v13,0x109631ef8);
      if v18[0] & 1 != 0 {
        /* kuna: unstructured goto to label_10263fe70 */ panic!("kuna: unstructured goto to label_10263fe70");
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096306a8);
      /* kuna: unstructured goto to label_102641030 */ panic!("kuna: unstructured goto to label_102641030");
    }
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v13 as u64 | 8,a0 + 0x290);
    v428 = 0;
    v13 = b'!';
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a3,&mut v13);
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(&mut v15,0x107e45eb4,0x3f,0x109638148);
    v302 = 0;
    v51 = *a3;
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView19with_thread_context(&mut v12,a0,&mut v15,v51);
    __RNvNtCs5yj3heXl1W2_12delta_common12error_banner12report_error(&mut v12,v51);
  }
  memcpy(&mut v31,&mut v12,0x130);
  v428 = 0;
  v13 = 0x1c;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCs8IpwkmZUuEM_11thread_view10ThreadViewE4emitNtBV_15ThreadViewEventEBV_(a3,&mut v13);
// label_102640bd0:
  if v32 == core::ptr::null_mut__ {
    return;
  }
  v36 = *v32;
  *v32 = v36 + -1;
  LORelease();
  if v36 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v32);
  return;
}