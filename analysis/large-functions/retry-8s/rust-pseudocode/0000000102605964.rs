// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102605964; symbol: __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView28render_mobile_bottom_bar_row

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView28render_mobile_bottom_bar_row(mut a0: *mut [u8; 16], mut a1: i64, mut a2: *mut u32) // return-dupe x5
{
  let mut v1: u32; // w8 | w9
  let mut v2: u32; // stack - 0x26a0 | w8 | w9
  let mut v3: u64; // x1
  let mut v4: u8; // stack - 0x5c97 | stack - 0x6934 | stack - 0x74c | w20 | w21 | w22 | w8
  let mut v5: u8; // stack - 0x94 | w20
  let mut v6: [u8; 16]; // q0 | stack - 0x130 | stack - 0x2d00 | stack - 0x2d08 | stack - 0x5cc4 | stack - 0x5cc8 | stack - 0x5ccc | stack - 0x5cd0
  let mut v7: [u8; 16]; // q1 | q2 | stack - 0x120 | stack - 0x2600 | stack - 0x2cf8 | stack - 0x5cb8 | stack - 0x5cbc | stack - 0x5cc0
  let mut v8: [u8; 16]; // q0 | stack - 0x1a60 | stack - 0x270c | stack - 0x2710 | stack - 0x800 | w26 | w8
  let mut v9: [u8; 16]; // q1 | stack - 0x1a47 | stack - 0x1a48 | stack - 0x1a50 | stack - 0x26f8 | stack - 0x26fc | stack - 0x2700 | stack - 0x5c98 | stack - 0x74d | stack - 0x74e | stack - 0x7e8 | stack - 0x7f0 | w21 | w24 | w28
  let mut v10: [u8; 16]; // q1 | q2 | stack - 0x1b24 | stack - 0x1b28 | stack - 0x1b2c | stack - 0x1b30 | stack - 0x26a8 | stack - 0x26b0 | stack - 0x5cc0 | stack - 0x810
  let mut v11: [u8; 16]; // q3 | stack - 0x1af0 | stack - 0x2668 | stack - 0x2670 | stack - 0x7d0
  let mut v12: [u8; 16]; // q0 | stack - 0x2604 | stack - 0x2608 | stack - 0x260c | stack - 0x2610 | stack - 0x62c0
  let mut v13: [u8; 16]; // q0 | stack - 0x1b34 | stack - 0x1b38 | stack - 0x1b3c | stack - 0x1b40
  let mut v14: [u8; 16]; // q0 | stack - 0x1b34 | stack - 0x1b38 | stack - 0x1b3c | stack - 0x1b40 | stack - 0x820
  let mut v15: [u8; 16]; // q0 | stack - 0x1464 | stack - 0x1468 | stack - 0x146c | stack - 0x1470
  let mut v16: [u8; 16]; // q0 | stack - 0x1464 | stack - 0x1468 | stack - 0x146c | stack - 0x1470
  let mut v17: [u8; 16]; // q0 | stack - 0x1464 | stack - 0x1468 | stack - 0x146c | stack - 0x1470
  let mut v18: [u8; 16]; // q1 | stack - 0x1458 | stack - 0x145c | stack - 0x1460
  let mut v19: [u8; 16]; // q1 | stack - 0x1458 | stack - 0x145c | stack - 0x1460
  let mut v20: [u8; 16]; // q1 | stack - 0x1458 | stack - 0x145c | stack - 0x1460
  let mut v21: [u8; 16]; // q0 | stack - 0xe54 | stack - 0xe58 | stack - 0xe5c | stack - 0xe60
  let mut v22: [u8; 16]; // q0 | stack - 0x5cbc | stack - 0x5cc0 | stack - 0xe44 | stack - 0xe48 | stack - 0xe4c | stack - 0xe50
  let mut v23: [u8; 16]; // q0 | stack - 0x764 | stack - 0x768 | stack - 0x76c | stack - 0x770
  let mut v24: [u8; 16]; // q0 | stack - 0x764 | stack - 0x768 | stack - 0x76c | stack - 0x770
  let mut v25: [u8; 16]; // d0 | q0 | stack - 0x1a80 | stack - 0x1b40 | stack - 0x764 | stack - 0x768 | stack - 0x76c | stack - 0x770 | stack - 0x820
  let mut v26: u64; // x21
  let mut v27: [u8; 16]; // q0 | stack - 0x25fc | stack - 0x2600 | stack - 0x754 | stack - 0x758 | stack - 0x75c | stack - 0x760
  let mut v28: [u8; 16]; // stack - 0x818
  let mut v29: [u8; 16]; // q0 | q1 | stack - 0x128 | stack - 0x1460 | stack - 0x1a70 | stack - 0x1a80 | stack - 0x5ca0 | x1:x0
  let mut v30: [u8; 16]; // stack - 0x128
  let mut v31: [u8; 16]; // stack - 0x128
  let mut v32: u8; // stack - 0x5c97 | stack - 0x6930 | stack - 0x74b | w25 | w26 | w9
  let mut v33: *mut u32; // stack - 0x848 | x20
  let mut v34: *mut u64; // stack - 0x138 | x19
  let mut v35: u32; // stack - 0x770 | w8
  let mut v36: u32; // stack - 0x1470 | stack - 0x76c | stack - 0x770 | stack - 0xe60 | w8
  let mut v37: [u8; 1328]; // stack - 0x3348
  let mut v38: *mut u8; // d0 | stack - 0x26c0 | stack - 0x840
  let mut v39: u32; // stack - 0x2710
  let mut v40: *mut u8; // d0 | stack - 0x1a80 | stack - 0x20e0 | stack - 0x26c0 | stack - 0x62e0 | x1
  let mut v41: [u8; 1016]; // stack - 0x3da8
  let mut v42: [u8; 8]; // stack - 0x8b0
  let mut v43: u32; // stack - 0x1470 | stack - 0x1b40 | stack - 0x5cd0 | w8
  let mut v44: u32; // stack - 0x1470 | stack - 0x770 | w28 | w8
  let mut v45: u32; // stack - 0x1b27 | stack - 0x2610 | stack - 0x770 | w8
  let mut v46: [u8; 1328]; // stack - 0x3878
  let mut v47: [u8; 96]; // stack - 0x2d98
  let mut v48: [u8; 16]; // q1 | stack - 0x2cf8
  let mut v49: [u8; 1328]; // stack - 0x42d8
  let mut v50: [u8; 1016]; // stack - 0x2c60
  let mut v51: [u8; 304]; // stack - 0x2860
  let mut v52: [u8; 304]; // stack - 0x370
  let mut v53: u32; // stack - 0x2610 | stack - 0x5cd0 | stack - 0xe60 | w8
  let mut v54: [u8; 1016]; // stack - 0x4d38
  let mut v55: [u8; 24]; // stack - 0xe40
  let mut v56: [u8; 200]; // stack - 0x1070
  let mut v57: [u8; 304]; // stack - 0xa60
  let mut v58: [u64; 2]; // stack - 0x8c0
  let mut v59: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x2730
  let mut v60: [u8; 16]; // q0 | q1 | q2 | stack - 0x1b20 | stack - 0x25f0 | stack - 0x5cb0 | stack - 0x800 | w9
  let mut v61: [u8; 1328]; // stack - 0x5268
  let mut v62: [u8; 1016]; // stack - 0x4808
  let mut v63: [u8; 16]; // q0 | stack - 0x2730 | x19 | x8
  let mut v64: i64; // d0 | stack - 0x1c0 | stack - 0x2720 | w8 | x8
  let mut v65: [u64; 194]; // stack - 0x6900
  let mut v66: [u64; 3]; // stack - 0x6218
  let mut v67: [u8; 1016]; // stack - 0x5798
  let mut v68: i64; // stack - 0x5d8 | x8
  let mut v69: u32; // stack - 0x768 | stack - 0xe5c
  let mut v70: [u8; 400]; // stack - 0x6200
  let mut v71: [u8; 1328]; // stack - 0x2080
  let mut v72: *mut u8; // d0 | stack - 0x1a90 | stack - 0x1b50 | x8
  let mut v73: [*mut i64; 2]; // q0 | stack - 0x1b8 | x8
  let mut v74: bool; // stack - 0x91 | stack - 0x93 | tmpzr | w23 | zr
  let mut v75: i64; // tmp_ldxn | x19 | x20 | x8
  let mut v76: i64; // stack - 0x1a78 | stack - 0x2720 | stack - 0x2d38 | stack - 0xe58 | tmp_ldxn | x0 | x1 | x19 | x20 | x24 | x26 | x8
  let mut v77: i64; // tmp_ldxn | x1 | x8 | x9
  let mut v78: u32; // stack - 0x1470 | w0 | w24 | w28
  let mut v79: u32; // stack - 0x760 | w0 | w24 | w25 | w8
  let mut v80: u32; // w0
  let mut v81: *mut [u8; 16]; // x0 | x25
  let mut v82: *mut [u8; 16]; // stack - 0x160 | x0 | x26 | x27
  let mut v83: *mut [u8; 16]; // stack - 0x140 | x0 | x23 | x26
  let mut v84: *mut u64; // stack - 0x158 | stack - 0x828 | x0 | x19 | x20 | x21 | x24 | x8
  let mut v85: *mut [u8; 16]; // stack - 0x62d0 | stack - 0x830 | stack - 0x850 | x0 | x24 | x8
  let mut v86: *mut u8; // x0 | x22
  let mut v87: *mut i64; // x0
  let mut v88: *mut [u8; 16]; // stack - 0x20d8 | stack - 0x830 | x0 | x22 | x23
  let mut v89: u64; // d0 | stack - 0x1470 | stack - 0x2728 | stack - 0x6920 | stack - 0x98 | x0 | x1 | x10 | x19 | x9
  let mut v90: u32; // stack - 0x1a60 | stack - 0x20c0 | stack - 0x26a0 | stack - 0x5cb0 | w25 | w26 | w8 | w9
  let mut v91: u64; // x8
  let mut v92: i64; // x9
  let mut v93: u8; // stack - 0x1b28 | stack - 0x758 | w19
  let mut v94: *mut u64; // x20
  let mut v95: i64; // x20
  let mut v96: *mut u32; // stack - 0x2d10 | stack - 0x6908 | stack - 0x848 | x1 | x21 | x27 | x8 | x9
  let mut v97: *mut u32; // stack - 0x1468 | stack - 0x2d30 | x22 | x8 | x9
  let mut v98: *mut [u8; 16]; // stack - 0x20d8 | stack - 0x830 | x0 | x23
  let mut v99: u8; // stack - 0x1a47 | stack - 0x74d | w21 | w24
  let mut v100: u8; // stack - 0x74f | stack - 0xe28 | w25
  let mut v101: *mut [u8; 16]; // stack - 0x2d18 | stack - 0x830 | stack - 0x850 | x0 | x25
  let mut v102: *mut [u8; 16]; // stack - 0x1468 | stack - 0x160 | stack - 0x62f0 | stack - 0x6918 | stack - 0x850 | x0 | x22 | x26 | x27 | x28 | x8
  let mut v103: u8; // stack - 0x1a48 | stack - 0x5c98 | stack - 0x74e | w28
  let mut v104: *mut [u8; 16]; // stack - 0x6918 | x26 | x27 | x28 | x8
  let mut v105: f32; // s1 | s9
  let mut v106: u32; // s0 | stack - 0x6930 | stack - 0x90
  let mut v107: i64; // stack - 0x691c | stack - 0x6920 | w20 | w9 | x25 | x8
  let mut v108: *mut [u8; 16]; // stack - 0x62f0 | x0 | x22
  let mut v109: u64; // stack - 0x62e8
  let mut v110: *mut u8; // d0 | stack - 0x20e0 | stack - 0x62e0
  let mut v111: *mut [u8; 16]; // q0 | stack - 0x20d8 | stack - 0x62d8
  let mut v112: *mut [u8; 16]; // stack - 0x62d0 | x0 | x24
  let mut v113: u64; // stack - 0x62c8
  let mut v114: u64; // d1 | stack - 0x62b0
  let mut v115: u64; // q1 | stack - 0x25f8 | stack - 0x62a8
  let mut v116: u64; // d2 | stack - 0x25f0 | stack - 0x62a0
  let mut v117: u64; // q2 | stack - 0x25e8 | stack - 0x6298
  let mut v118: u64; // d0 | stack - 0x25e0 | stack - 0x6290
  let mut v119: u64; // q0 | stack - 0x25d8 | stack - 0x6288
  let mut v120: u64; // d0 | stack - 0x25d0 | stack - 0x6280
  let mut v121: u64; // q0 | stack - 0x25c8 | stack - 0x6278
  let mut v122: u64; // d3 | stack - 0x25c0 | stack - 0x6270
  let mut v123: u64; // q3 | stack - 0x25b8 | stack - 0x6268
  let mut v124: u64; // d1 | stack - 0x25b0 | stack - 0x6260
  let mut v125: u64; // q1 | stack - 0x25a8 | stack - 0x6258
  let mut v126: u64; // d0 | stack - 0x25a0 | stack - 0x6250
  let mut v127: u64; // q0 | stack - 0x2598 | stack - 0x6248
  let mut v128: u64; // d0 | stack - 0x2590 | stack - 0x6240
  let mut v129: u64; // q0 | stack - 0x2588 | stack - 0x6238
  let mut v130: u64; // d2 | stack - 0x2580 | stack - 0x6230
  let mut v131: u64; // q2 | stack - 0x2578 | stack - 0x6228
  let mut v132: u64; // stack - 0x2570 | stack - 0x6220 | x8
  let mut v133: u64; // stack - 0x6070
  let mut v134: u32; // stack - 0x260c | stack - 0x5ccc | stack - 0xe5c
  let mut v135: u32; // stack - 0x2608 | stack - 0x5cc8 | stack - 0xe58
  let mut v136: u32; // stack - 0x2604 | stack - 0x5cc4 | stack - 0xe54
  let mut v137: u32; // stack - 0x2600 | stack - 0x5cc0 | stack - 0xe50
  let mut v138: u32; // stack - 0x25fc | stack - 0x5cbc | stack - 0xe4c
  let mut v139: u64; // q1 | stack - 0x1b28 | stack - 0x25f8 | stack - 0x5cb8
  let mut v140: [u8; 16]; // d0 | q0 | q1 | stack - 0x1a48 | stack - 0x1b10 | stack - 0x25e0 | stack - 0x5c97 | stack - 0x5c98 | stack - 0x5ca0 | stack - 0x6930 | stack - 0x6934 | stack - 0x74b | stack - 0x74c | stack - 0x74e | stack - 0x7e8 | stack - 0x7f0 | w20 | w21 | w25 | w26 | w28 | w8 | w9
  let mut v141: u64; // d0 | d2 | stack - 0x1b00 | stack - 0x25d0 | stack - 0x5c90 | stack - 0x7e0
  let mut v142: u64; // q0 | q2 | stack - 0x1af8 | stack - 0x25c8 | stack - 0x5c84 | stack - 0x5c88 | stack - 0x7d8
  let mut v143: [u8; 16]; // q3 | stack - 0x25c0 | stack - 0x5c80 | stack - 0x7d0
  let mut v144: u64; // d1 | d2 | stack - 0x1ae0 | stack - 0x25b0 | stack - 0x5c70 | stack - 0x7c0
  let mut v145: u64; // q1 | q2 | stack - 0x1ad8 | stack - 0x25a8 | stack - 0x5c68 | stack - 0x7b8
  let mut v146: u64; // d0 | stack - 0x1ad0 | stack - 0x25a0 | stack - 0x5c60 | stack - 0x7b0
  let mut v147: u64; // q0 | stack - 0x1ac8 | stack - 0x2598 | stack - 0x5c58 | stack - 0x7a8
  let mut v148: u64; // d0 | d1 | stack - 0x1ac0 | stack - 0x2590 | stack - 0x5c50 | stack - 0x7a0
  let mut v149: u64; // q0 | q1 | stack - 0x1ab8 | stack - 0x2588 | stack - 0x5c48 | stack - 0x798
  let mut v150: u64; // d1 | d2 | stack - 0x1ab0 | stack - 0x2580 | stack - 0x5c40 | stack - 0x790
  let mut v151: u64; // q1 | q2 | stack - 0x1aa8 | stack - 0x2578 | stack - 0x5c38
  let mut v152: u64; // stack - 0x1aa0 | stack - 0x2570 | stack - 0x5c30 | x8
  let mut v153: i64; // stack - 0x53a0 | x8
  let mut v154: i64; // stack - 0x4940 | x8
  let mut v155: i64; // stack - 0x4410 | x8
  let mut v156: i64; // stack - 0x39b0 | x8
  let mut v157: u64; // stack - 0x2e18
  let mut v158: u64; // stack - 0x2e08
  let mut v159: u64; // stack - 0x2e00
  let mut v160: u64; // stack - 0x2df8
  let mut v161: u32; // stack - 0x2df0
  let mut v162: u64; // stack - 0x2de8
  let mut v163: *mut u8; // stack - 0x2db0
  let mut v164: u64; // stack - 0x2da8
  let mut v165: i64; // stack - 0x2d38 | x26
  let mut v166: *mut u32; // stack - 0x2d30 | x22
  let mut v167: u64; // d0 | stack - 0x2d28
  let mut v168: u64; // q0 | stack - 0x2d20
  let mut v169: *mut [u8; 16]; // stack - 0x2d18 | x25
  let mut v170: *mut u32; // stack - 0x2d10 | x21
  let mut v171: u64; // stack - 0x2d08
  let mut v172: u64; // stack - 0x2d00
  let mut v173: [u8; 16]; // q2 | stack - 0x2ce8
  let mut v174: u64; // d0 | stack - 0x2cd8
  let mut v175: u64; // q0 | stack - 0x2cd0
  let mut v176: u64; // d0 | stack - 0x2cc8
  let mut v177: u32; // stack - 0x2cc0
  let mut v178: u32; // stack - 0x2cbc
  let mut v179: [u8; 12]; // stack - 0x2cb8
  let mut v180: u32; // stack - 0x2cac
  let mut v181: u64; // d1 | stack - 0x2ca8
  let mut v182: u64; // q1 | stack - 0x2ca0
  let mut v183: u32; // stack - 0x2c98
  let mut v184: u32; // stack - 0x2c94
  let mut v185: u64; // q0 | stack - 0x2c90
  let mut v186: u64; // d0 | stack - 0x2c88
  let mut v187: u64; // q0 | stack - 0x2c80
  let mut v188: u64; // d2 | stack - 0x2c78
  let mut v189: u64; // q2 | stack - 0x2c70
  let mut v190: u32; // s0 | stack - 0x2c68
  let mut v191: u32; // stack - 0x2c64
  let mut v192: i64; // stack - 0x2868 | stack - 0x378 | x20
  let mut v193: i64; // stack - 0x2720 | x20 | x8
  let mut v194: u32; // stack - 0x270c
  let mut v195: *mut [u8; 16]; // q0 | stack - 0x1a88 | stack - 0x2708 | stack - 0x838
  let mut v196: u32; // stack - 0x2700
  let mut v197: u32; // stack - 0x26fc
  let mut v198: u64; // stack - 0x26f8
  let mut v199: u64; // stack - 0x26f0
  let mut v200: [u8; 16]; // q0 | stack - 0x26e8
  let mut v201: [u8; 16]; // q0 | stack - 0x26d0
  let mut v202: *mut [u8; 16]; // q0 | stack - 0x26b8 | stack - 0x838
  let mut v203: u64; // d1 | stack - 0x26b0
  let mut v204: u64; // q1 | stack - 0x26a8
  let mut v205: [u8; 16]; // q1 | q2 | stack - 0x1b20 | stack - 0x26a0 | w8 | w9
  let mut v206: [u8; 16]; // d0 | q0 | stack - 0x1b10 | stack - 0x2690
  let mut v207: u64; // d0 | stack - 0x1b00 | stack - 0x2680
  let mut v208: u64; // q0 | stack - 0x1af8 | stack - 0x2678
  let mut v209: u64; // d1 | stack - 0x1af0 | stack - 0x2670
  let mut v210: u64; // q1 | stack - 0x1ae8 | stack - 0x2668
  let mut v211: u64; // d1 | stack - 0x1ae0 | stack - 0x2660
  let mut v212: u64; // q1 | stack - 0x1ad8 | stack - 0x2658
  let mut v213: u64; // d0 | stack - 0x1ad0 | stack - 0x2650
  let mut v214: u64; // q0 | stack - 0x1ac8 | stack - 0x2648
  let mut v215: u64; // d0 | stack - 0x1ac0 | stack - 0x2640
  let mut v216: u64; // q0 | stack - 0x1ab8 | stack - 0x2638
  let mut v217: u64; // d1 | d2 | stack - 0x1ab0 | stack - 0x2630
  let mut v218: u64; // q1 | q2 | stack - 0x1aa8 | stack - 0x2628 | stack - 0x788
  let mut v219: u64; // stack - 0x1aa0 | stack - 0x2620 | stack - 0x780 | x8
  let mut v220: u32; // stack - 0x260c | stack - 0x76c
  let mut v221: u32; // stack - 0x2608 | stack - 0x768
  let mut v222: u32; // stack - 0x2604 | stack - 0x764
  let mut v223: u32; // stack - 0x2600 | stack - 0x760
  let mut v224: u32; // stack - 0x25fc | stack - 0x75c
  let mut v225: u64; // q1 | stack - 0x1a68 | stack - 0x25f8 | stack - 0x62a8
  let mut v226: [u8; 16]; // d2 | q0 | q2 | stack - 0x110 | stack - 0x1a60 | stack - 0x25f0 | stack - 0x6298 | stack - 0x62a0
  let mut v227: [u8; 16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x1a50 | stack - 0x25e0 | stack - 0x6288 | stack - 0x6290 | stack - 0xf8
  let mut v228: u64; // d0 | d2 | stack - 0x1a40 | stack - 0x25d0 | stack - 0x6280 | stack - 0xf0
  let mut v229: u64; // q0 | q2 | stack - 0x1a38 | stack - 0x25c8 | stack - 0x6278 | stack - 0xe8
  let mut v230: [u8; 16]; // d3 | q3 | stack - 0x1a30 | stack - 0x25c0 | stack - 0x6268 | stack - 0x6270 | stack - 0xe0
  let mut v231: u64; // d1 | d2 | stack - 0x1a20 | stack - 0x25b0 | stack - 0x6260 | stack - 0xd0
  let mut v232: u64; // q1 | q2 | stack - 0x1a18 | stack - 0x25a8 | stack - 0x6258 | stack - 0xc8
  let mut v233: u64; // d0 | stack - 0x1a10 | stack - 0x25a0 | stack - 0x6250 | stack - 0xc0
  let mut v234: u64; // q0 | stack - 0x1a08 | stack - 0x2598 | stack - 0x6248 | stack - 0xb8
  let mut v235: u64; // d0 | d1 | stack - 0x1a00 | stack - 0x2590 | stack - 0x6240 | stack - 0xb0
  let mut v236: u64; // q0 | q1 | stack - 0x19f8 | stack - 0x2588 | stack - 0x6238 | stack - 0xa8
  let mut v237: u64; // d1 | d2 | stack - 0x19f0 | stack - 0x2580 | stack - 0x6230 | stack - 0xa0
  let mut v238: u64; // q1 | q2 | stack - 0x19e8 | stack - 0x2578 | stack - 0x6228 | stack - 0x98
  let mut v239: u64; // stack - 0x19e0 | stack - 0x2570 | stack - 0x6220 | stack - 0x90 | x8
  let mut v240: u64; // stack - 0x2420
  let mut v241: i64; // stack - 0x2218 | x8
  let mut v242: *mut [u8; 16]; // q0 | stack - 0x1a78 | stack - 0x20d8 | stack - 0x26b8 | stack - 0x62d8 | x23
  let mut v243: u64; // d1 | stack - 0x1a70 | stack - 0x20d0
  let mut v244: u64; // q1 | stack - 0x1a68 | stack - 0x20c8
  let mut v245: u32; // stack - 0x20c0 | w25 | w8
  let mut v246: u32; // stack - 0x2098
  let mut v247: *mut [u8; 16]; // q0 | stack - 0x1a88 | stack - 0x1b48 | x9
  let mut v248: u32; // stack - 0x146c | stack - 0x1b3c | stack - 0x5ccc
  let mut v249: u32; // stack - 0x1468 | stack - 0x1b38 | stack - 0x5cc8
  let mut v250: u32; // stack - 0x1464 | stack - 0x1b34 | stack - 0x5cc4
  let mut v251: u32; // stack - 0x1460 | stack - 0x1b30 | stack - 0x5cc0
  let mut v252: u32; // stack - 0x145c | stack - 0x1b2c | stack - 0x5cbc
  let mut v253: u32; // stack - 0x1b28 | w8
  let mut v254: u32; // stack - 0x1b24 | w8
  let mut v255: [u8; 16]; // q0 | q1 | q2 | stack - 0x1b20 | stack - 0x5cb0 | stack - 0x800
  let mut v256: [u8; 16]; // d0 | q0 | q1 | stack - 0x1b10 | stack - 0x5ca0 | stack - 0x7e8 | stack - 0x7f0
  let mut v257: u64; // d0 | d2 | stack - 0x1b00 | stack - 0x5c90 | stack - 0x7e0
  let mut v258: u64; // q0 | q2 | stack - 0x1af8 | stack - 0x5c88 | stack - 0x7d8
  let mut v259: [u8; 16]; // d1 | q1 | q3 | stack - 0x1af0 | stack - 0x5c80 | stack - 0x7d0
  let mut v260: u64; // d1 | d2 | stack - 0x1ae0 | stack - 0x5c70 | stack - 0x7c0
  let mut v261: u64; // q1 | q2 | stack - 0x1ad8 | stack - 0x5c68 | stack - 0x7b8
  let mut v262: u64; // d0 | stack - 0x1ad0 | stack - 0x5c60 | stack - 0x7b0
  let mut v263: u64; // q0 | stack - 0x1ac8 | stack - 0x5c58 | stack - 0x7a8
  let mut v264: u64; // d0 | d1 | stack - 0x1ac0 | stack - 0x5c50 | stack - 0x7a0
  let mut v265: u64; // q0 | q1 | stack - 0x1ab8 | stack - 0x5c48 | stack - 0x798
  let mut v266: u64; // d1 | d2 | stack - 0x1ab0 | stack - 0x5c40 | stack - 0x790
  let mut v267: u64; // q1 | q2 | stack - 0x1aa8 | stack - 0x5c38 | stack - 0x788
  let mut v268: u64; // stack - 0x1aa0 | stack - 0x5c30 | stack - 0x780 | x8
  let mut v269: *mut u8; // d0 | stack - 0x150 | stack - 0x1a90 | stack - 0x840
  let mut v270: *mut [u8; 16]; // q0 | stack - 0x148 | stack - 0x1a88 | stack - 0x2708 | stack - 0x838
  let mut v271: [u8; 16]; // d1 | q1 | q2 | stack - 0x1a68 | stack - 0x1a70 | stack - 0x20c8 | stack - 0x20d0 | stack - 0x75c | stack - 0x760 | stack - 0x810
  let mut v272: u64; // d0 | d2 | stack - 0x1a40 | stack - 0x7e0
  let mut v273: u64; // q0 | q2 | stack - 0x1a38 | stack - 0x7d8
  let mut v274: [u8; 16]; // q3 | stack - 0x1a30 | stack - 0x7d0
  let mut v275: u64; // d1 | d2 | stack - 0x1a20 | stack - 0x7c0
  let mut v276: u64; // q1 | q2 | stack - 0x1a18 | stack - 0x7b8
  let mut v277: u64; // d0 | stack - 0x1a10 | stack - 0x7b0
  let mut v278: u64; // q0 | stack - 0x1a08 | stack - 0x7a8
  let mut v279: u64; // d0 | d1 | stack - 0x1a00 | stack - 0x7a0
  let mut v280: u64; // q0 | q1 | stack - 0x19f8 | stack - 0x798
  let mut v281: u64; // d1 | d2 | stack - 0x19f0 | stack - 0x790
  let mut v282: u64; // q1 | q2 | stack - 0x19e8
  let mut v283: u64; // stack - 0x19e0 | x8
  let mut v284: u32; // stack - 0x146c | stack - 0x6920 | stack - 0x76c | stack - 0xe60 | w20 | w9
  let mut v285: u32; // stack - 0x1468 | stack - 0x768 | stack - 0xe5c
  let mut v286: u32; // stack - 0x1464 | stack - 0x764 | stack - 0xe58
  let mut v287: u32; // stack - 0x1460 | stack - 0x760
  let mut v288: u32; // stack - 0x145c | stack - 0x75c
  let mut v289: u64; // q0 | stack - 0x1458
  let mut v290: i64; // stack - 0x1078 | stack - 0xa68 | x27
  let mut v291: u32; // stack - 0xfa8
  let mut v292: [u8; 16]; // q0 | ram 0x107e30a80 | stack - 0xfa4
  let mut v293: u32; // stack - 0xf94
  let mut v294: u32; // stack - 0xf30
  let mut v295: u32; // stack - 0xef0
  let mut v296: u8; // stack - 0xed7
  let mut v297: u32; // stack - 0x146c | stack - 0x768 | stack - 0x76c | stack - 0xe5c | stack - 0xe60
  let mut v298: u32; // stack - 0x1468 | stack - 0x764 | stack - 0x768 | stack - 0xe58 | stack - 0xe5c
  let mut v299: u32; // stack - 0x1464 | stack - 0x760 | stack - 0x764 | stack - 0xe54 | stack - 0xe58
  let mut v300: u32; // stack - 0x1460 | stack - 0x5cc0 | stack - 0x75c | stack - 0x760 | stack - 0xe50
  let mut v301: u32; // stack - 0x145c | stack - 0x5cbc | stack - 0x758 | stack - 0x75c | stack - 0xe4c
  let mut v302: u32; // stack - 0x754 | stack - 0xe48
  let mut v303: u32; // stack - 0xe44
  let mut v304: u8; // stack - 0x74f | stack - 0xe28 | w25
  let mut v305: u8; // stack - 0xe27
  let mut v306: u64; // stack - 0xe20
  let mut v307: u64; // stack - 0xe18
  let mut v308: i64; // stack - 0xa68 | x27
  let mut v309: u64; // stack - 0x930
  let mut v310: u64; // stack - 0x920
  let mut v311: u64; // stack - 0x918
  let mut v312: u64; // stack - 0x910
  let mut v313: u64; // stack - 0x908
  let mut v314: u64; // stack - 0x900
  let mut v315: u32; // stack - 0x8e0 | w25 | w8
  let mut v316: *mut u8; // stack - 0x8c8
  let mut v317: u8; // stack - 0x8a8
  let mut v318: *mut [u8; 16]; // stack - 0x850 | x0 | x23 | x24 | x25 | x26
  let mut v319: *mut u32; // stack - 0x848 | x20 | x21
  let mut v320: *mut u8; // d0 | stack - 0x1a90 | stack - 0x1b50 | stack - 0x2710 | stack - 0x840
  let mut v321: *mut [u8; 16]; // q0 | stack - 0x1a88 | stack - 0x1b48 | stack - 0x838
  let mut v322: *mut [u8; 16]; // stack - 0x830 | x0 | x22 | x23 | x24 | x25 | x26
  let mut v323: *mut u64; // stack - 0x828 | x19
  let mut v324: [u8; 16]; // q0 | q2 | stack - 0x1b20 | stack - 0x26a0 | stack - 0x800
  let mut v325: u64; // d0 | stack - 0x1b10 | stack - 0x2690 | stack - 0x7f0
  let mut v326: u64; // q0 | stack - 0x1b08 | stack - 0x2688 | stack - 0x7e8
  let mut v327: u64; // d0 | d2 | stack - 0x1b00 | stack - 0x2680 | stack - 0x7e0
  let mut v328: u64; // q0 | q2 | stack - 0x1af8 | stack - 0x2678 | stack - 0x7d8
  let mut v329: u64; // d1 | d2 | stack - 0x1ae0 | stack - 0x2660 | stack - 0x7c0
  let mut v330: u64; // q1 | q2 | stack - 0x1ad8 | stack - 0x2658 | stack - 0x7b8
  let mut v331: u64; // d0 | stack - 0x1ad0 | stack - 0x2650 | stack - 0x7b0
  let mut v332: u64; // q0 | stack - 0x1ac8 | stack - 0x2648 | stack - 0x7a8
  let mut v333: u64; // d0 | d1 | stack - 0x1ac0 | stack - 0x2640 | stack - 0x7a0
  let mut v334: u64; // q0 | q1 | stack - 0x1ab8 | stack - 0x2638 | stack - 0x798
  let mut v335: u64; // d2 | stack - 0x1ab0 | stack - 0x2630 | stack - 0x790
  let mut v336: u32; // stack - 0x788
  let mut v337: u32; // stack - 0x784
  let mut v338: u32; // stack - 0x780
  let mut v339: u32; // stack - 0x77c
  let mut v340: u32; // stack - 0x76c | stack - 0xe60
  let mut v341: u32; // stack - 0x764 | stack - 0xe58
  let mut v342: u32; // stack - 0x2600 | stack - 0x760
  let mut v343: u32; // stack - 0x25fc | stack - 0x75c
  let mut v344: u32; // stack - 0x758 | stack - 0xe4c | w19
  let mut v345: u32; // stack - 0x260d | stack - 0x754 | stack - 0xe48 | w8
  let mut v346: u8; // stack - 0x750 | w23
  let mut v347: u8; // stack - 0x74f | w25
  let mut v348: u8; // stack - 0x74e | w28
  let mut v349: u8; // stack - 0x74d | w24
  let mut v350: u8; // stack - 0x6934 | stack - 0x74c | w21 | w8
  let mut v351: u8; // stack - 0x6930 | stack - 0x74b | w26 | w9
  let mut v352: u16; // stack - 0x74a
  let mut v353: u32; // stack - 0x728
  let mut v354: i64; // stack - 0x5d0 | x8
  let mut v355: i64; // stack - 0x5c8 | x20 | x8
  let mut v356: i64; // stack - 0x378 | x20 | x8
  let mut v357: u64; // stack - 0x240
  let mut v358: u64; // stack - 0x230
  let mut v359: u64; // stack - 0x228
  let mut v360: [u8; 16]; // q0 | ram 0x107e30a70 | stack - 0x220
  let mut v361: u64; // stack - 0x210
  let mut v362: u32; // stack - 0x1f0 | w25 | w8
  let mut v363: u8; // stack - 0x1e8
  let mut v364: u8; // stack - 0x1e0
  let mut v365: u8; // stack - 0x1da
  let mut v366: *mut u8; // stack - 0x1d8
  let mut v367: u8; // stack - 0x1a8
  let mut v368: u8; // stack - 0x190
  let mut v369: u8; // stack - 0x178
  let mut v370: *mut [u8; 16]; // stack - 0x160 | x0 | x23 | x25 | x27
  let mut v371: *mut u64; // stack - 0x158 | x20
  let mut v372: *mut u8; // d0 | stack - 0x150 | stack - 0x1b50
  let mut v373: *mut [u8; 16]; // q0 | stack - 0x148 | stack - 0x1b48
  let mut v374: *mut [u8; 16]; // stack - 0x140 | x0 | x26 | x27
  let mut v375: *mut u64; // stack - 0x138 | x19
  let mut v376: [u8; 16]; // q0 | q2 | stack - 0x110 | stack - 0x2ce8 | stack - 0x5cb0
  let mut v377: u64; // d0 | stack - 0x100 | stack - 0x2cd8 | stack - 0x5ca0
  let mut v378: u64; // q0 | stack - 0x2cd0 | stack - 0x5c98 | stack - 0xf8
  let mut v379: u64; // d0 | d2 | stack - 0x2cc8 | stack - 0x5c90 | stack - 0xf0
  let mut v380: u64; // q0 | q2 | stack - 0x5c88 | stack - 0xe8
  let mut v381: [u8; 16]; // q3 | stack - 0x2cac | stack - 0x2cb8 | stack - 0x5c80 | stack - 0xe0
  let mut v382: u64; // d1 | d2 | stack - 0x2ca8 | stack - 0x5c70 | stack - 0xd0
  let mut v383: u64; // q1 | q2 | stack - 0x2ca0 | stack - 0x5c68 | stack - 0xc8
  let mut v384: u64; // d0 | stack - 0x5c60 | stack - 0xc0
  let mut v385: u64; // q0 | stack - 0x2c90 | stack - 0x5c58 | stack - 0xb8
  let mut v386: u64; // d0 | d1 | stack - 0x2c88 | stack - 0x5c50 | stack - 0xb0
  let mut v387: u64; // q0 | q1 | stack - 0x2c80 | stack - 0x5c48 | stack - 0xa8
  let mut v388: u64; // d2 | stack - 0x2c78 | stack - 0x5c40 | stack - 0xa0
  let mut v389: [u8; 7]; // q2 | stack - 0x2c70 | stack - 0x5c38 | stack - 0x94 | stack - 0x98 | w20
  let mut v390: bool; // stack - 0x91 | stack - 0x93 | tmpzr | w23 | w9 | zr
  let mut v391: u64; // stack - 0x5c30 | stack - 0x90 | x8
  
  v133 = 0;
  v97 = &mut v35;
  v102 = &mut v36 as *mut [u8; 16];
  v85 = (a1 + 0x2000) as *mut [u8; 16];
  v96 = a2;
  if *((a1 + 0x2470) as *mut u8) & 1 != 0 {
    v104 = a0;
    if *((a1 + 0x2390) as *mut u8) != 0xff { // branch-flip
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,a1 + 0x23a8);
      v297 = v69;
      v36 = v340;
      v298 = v341;
      v302 = v345;
      v301 = v344;
      v300 = v343;
      v299 = v342;
      if v35 == 0 {
        /* kuna: unstructured goto to label_10260653c */ panic!("kuna: unstructured goto to label_10260653c");
      }
      v44 = v35;
      v285 = v69;
      v284 = v340;
      v286 = v341;
      v289 = CONCAT44(v345,v344);
      v288 = v343;
      v287 = v342;
    }
    else {
// label_10260653c:
      if (*((a1 + 0x23f8) as *mut i32) != 0 || (__RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v44,a1 + 0x2030), v44 == 0)) {
        v93 = 2;
        if *((a1 + 0x2430) as *mut i32) != 0 { // branch-flip
          v107 = a1 + 0x2000;
          v76 = a1 + 0x2430;
          v44 = CONCAT31(v44._1_3_,1);
          v346 = 2;
          v297 = ((&mut v44 as u64) >> 0x20) as u32;
          v36 = &mut v44 as u32;
          v299 = ((v76 as u64) >> 0x20) as u32;
          v298 = v76 as u32;
          v301 = ((&mut v35 as u64) >> 0x20) as u32;
          v300 = &mut v35 as u32;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*(a2 as *mut u64),v76,0x107e327a7,0x13,&mut v36,0x1096306e8);
          v29._0_16_ = v271._0_16_;
          v98 = (v346 as u64) as *mut [u8; 16];
          if v346 == 2 {
            /* kuna: unstructured goto to label_10260851c */ panic!("kuna: unstructured goto to label_10260851c");
          }
          v25._4_4_ = v340;
          v25._0_4_ = v35;
          v25._12_4_ = v341;
          v25._8_4_ = v69;
          v271._4_4_ = v343;
          v271._0_4_ = v342;
          v271._8_8_ = SUB168(v29._0_16_,8);
          v220._0_3_ = ((v345 as u32) >> 8) as [u8; 3];
          v45._0_3_ = (v344 >> 8) as [u8; 3];
          v45._3_1_ = v345 as u8;
          v93 = v344 as u8;
          v103 = v348;
          v100 = v347;
          v4 = v350;
          v32 = v351;
          v99 = v349;
        }
        else {
          v4 = 0;
          v32 = 0;
          v99 = 0;
          v103 = 0;
          v100 = 0;
          v98 = core::ptr::null_mut__;
        }
        /* kuna: unstructured goto to label_102606794 */ panic!("kuna: unstructured goto to label_102606794");
      }
    }
    v299 = v286;
    v298 = v285;
    v297 = v284;
    v36 = v44;
    v303 = ((v289 as u64) >> 0x20) as u32;
    v302 = v289 as u32;
    v301 = v288;
    v300 = v287;
    v53 = CONCAT31(v53._1_3_,1);
    v346 = 2;
    v25._8_8_ = &mut v36 as u64;
    v25._0_8_ = &mut v53 as u64;
    v271._0_8_ = &mut v35 as u64;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*(a2 as *mut u64),&mut v36,0x107e32801,0xf,v25,0x109631bd8);
    v29._0_16_ = v271._0_16_;
    v98 = (v346 as u64) as *mut [u8; 16];
    if v346 == 2 {
      /* kuna: unstructured goto to label_10260851c */ panic!("kuna: unstructured goto to label_10260851c");
    }
    v25._4_4_ = v340;
    v25._0_4_ = v35;
    v25._8_4_ = v69;
    v25._12_4_ = v341;
    v271._4_4_ = v343;
    v271._0_4_ = v342;
    v271._8_8_ = SUB168(v29._0_16_,8);
    v220._0_3_ = ((v345 as u32) >> 8) as [u8; 3];
    v45._0_3_ = (v344 >> 8) as [u8; 3];
    v45._3_1_ = v345 as u8;
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v36);
    v76 = CONCAT44(v299,v298);
    if v76 != -1 {
      v75 = *((v76 + 8) as *mut i64);
      *((v76 + 8) as *mut i64) = v75 + -1;
      LORelease();
      if v75 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,0x50,8);
      }
    }
    v93 = v344 as u8;
    v103 = v348;
    v100 = v347;
    v4 = v350;
    v32 = v351;
    v99 = v349;
// label_102606794:
    v250 = SUB164(v25._0_16_,0xc);
    v249 = SUB164(v25._0_16_,8);
    v248 = SUB164(v25._0_16_,4);
    v43 = SUB164(v25._0_16_,0);
    v252 = SUB164(v271._0_16_,4);
    v251 = SUB164(v271._0_16_,0);
    v253._1_3_ = v45 as [u8; 3];
    v253 = CONCAT31(v253._1_3_,v93);
    v254 = CONCAT31(v220 as [u8; 3],v45._3_1_);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v54,0x109636b20);
    *((v154 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    *((v154 + 0x1b8) as *mut u64) = 0x3e80000000000001;
    *((v154 + 0x1c0) as *mut u64) = 0x3e80000000000001;
    __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView25render_mobile_edit_toggle(&mut v35,*((a1 + 0x2470) as *mut u8),a2);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,&mut v36);
    __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v35,0x116);
    v353 = 0x3f900000;
    v349 = 0;
    v348 = 0;
    v347 = 0;
    v346 = 0xe;
    __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v55,&mut v35,0x109636b38);
    v297 = 1;
    v36 = 0x7e30d10;
    v299 = 0;
    v298 = 0x10;
    v301 = 1;
    v300 = 0x73974ac;
    v303 = 0;
    v302 = 4;
    v304 = SUB81(v98,0);
    v305 = 0;
    v306 = 1;
    v307 = 0x109636b50;
    __RNCNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB9_10ThreadView25render_mobile_editing_bars0_0B9_(&mut v35,&mut v43,0x107e30d10,0x10,_UndoRedoCopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4,v98 as u32 & 1,0,v55,0x109636b50);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,&mut v36);
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3svg3svg(&mut v35,0x109636b88);
    v29._0_16_ = __RNvMCs4xe5sO8fiMG_5iconsNtB2_8IconName4path(0x107e447ca);
    __RINvMNtNtCsknDSj2gI8Pz_4gpui8elements3svgNtB3_3Svg4pathINtNtCshxvaOLs88l5_5alloc4sync3ArceEECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35,SUB168(v29._0_16_,0),SUB168(v29._0_16_,8));
    *((v308 + 0x1e8) as *mut u64) = 0x3f90000000000001;
    *((v308 + 0x1f0) as *mut u64) = 0x3f90000000000001;
    memcpy(&mut v44,&mut v36,0x3f8);
    memcpy(v56,v57,0x138);
    v89 = *(a2 as *mut u64);
    __RNvMNtNtCsEUXNfmgVVH_2ui6styles5colorNtB2_5Color5color(&mut v35,0x107e447cc);
    *((v308 + 0x88) as *mut u32) = 1;
    *((v308 + 0x8c) as *mut u64) = CONCAT44(v340,v35);
    *((v308 + 0x94) as *mut u64) = CONCAT44(v341,v69);
    v290 = v308;
    v291 = 1;
    v292._0_16_ = dat_107e30a80;
    v293 = 0;
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3svg3SvgECs8IpwkmZUuEM_11thread_view(v55,&mut v44);
    v297 = 1;
    v36 = 0x7e30d20;
    v299 = 0;
    v298 = 0x10;
    v301 = 1;
    v300 = 0x73974b0;
    v303 = 0;
    v302 = 4;
    v305 = 0;
    v306 = 1;
    v307 = 0x109636ba0;
    v304 = v100;
    __RNCNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB9_10ThreadView25render_mobile_editing_bars0_0B9_(&mut v35,&mut v43,0x107e30d20,0x10,_RedoCopyFindViewLeftDownZoomHelpctrlJOINleftopen__,4,v100 & 1,0,v55,0x109636ba0);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,&mut v36);
    __RNvMs_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB4_7Divider8vertical(&mut v45);
    v240 = 0x3f80000000000001;
    __RNvXse_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB5_7DividerNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v35,&mut v45,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,&mut v35);
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v36);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v58,_BImobile_edit_italicItalicInline_Codemobile_thread_runner_triggerChange_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_,1);
    v317 = 0;
    v310 = 0x3f90000000000004;
    v362 = 0xe;
    v315 = v362;
    if v99 & 1 != 0 {
      v315 = 1;
    }
    v309 = 0x442f000000000001;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v8,&mut v36,0x109636bd8);
    v25._8_8_ = 0x10;
    v25._0_8_ = 0x107e30d30;
    v271._8_8_ = 4;
    v271._0_8_ = 0x107e46930;
    v9[8] = v103;
    v9[9] = v99;
    v272 = 1;
    v273 = 0x109636bf0;
    __RNCNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB9_10ThreadView25render_mobile_editing_bars0_0B9_(&mut v35,&mut v43,0x107e30d30,0x10,0x107e46930,4,v103 & 1,v99 & 1,v8,0x109636bf0);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(v25,&mut v35);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,v25);
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v35);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v59,_Imobile_edit_italicItalicInline_Codemobile_thread_runner_triggerChange_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_,1);
    v73[0] = (v73[0] as u64 & 0xffffffffffffff00) as *mut i64;
    v358 = 0x3f90000000000004;
    if v4 & 1 != 0 {
      v362 = 1;
    }
    v365 = 1;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v60,&mut v35,0x109636c28);
    v29._0_16_ = v140._0_16_;
    v134 = 1;
    v53 = 0x7e447e2;
    v136 = 0;
    v135 = 0x12;
    v138 = 1;
    v137 = 0x7e447f4;
    v139 = 6;
    v140[8] = v103;
    v140._10_6_ = SUB166(v29._0_16_,10);
    v140[9] = v4;
    v141 = 1;
    v142 = 0x109636c40;
    __RNCNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB9_10ThreadView25render_mobile_editing_bars0_0B9_(v25,&mut v43,_mobile_edit_italicItalicInline_Codemobile_thread_runner_triggerChange_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_,0x12,_ItalicInline_Codemobile_thread_runner_triggerChange_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_,6,v103 & 1,v4 & 1,v60,0x109636c40);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v53,v25);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,&mut v53);
    __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v25,0x41);
    v273 = CONCAT44(v273._4_4_,0x3f900000);
    v90 = 0xe;
    if v32 & 1 != 0 {
      v90 = 1;
    }
    v8._0_4_ = v90;
    __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v60,v25,0x109636c78);
    v29._0_16_ = v140._0_16_;
    v134 = 1;
    v53 = 0x7e30d40;
    v136 = 0;
    v135 = 0x10;
    v138 = 1;
    v137 = 0x7e447fa;
    v139 = 0xb;
    v140._10_6_ = SUB166(v29._0_16_,10);
    v140[9] = v32;
    v141 = 1;
    v142 = 0x109636c90;
    __RNCNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB9_10ThreadView25render_mobile_editing_bars0_0B9_(v25,&mut v43,0x107e30d40,0x10,_Inline_Codemobile_thread_runner_triggerChange_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_,0xb,v103 & 1,v32 & 1,v60,0x109636c90);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v53,v25);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v54,&mut v53);
    __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView39render_mobile_comment_navigation_button(v25,a1,v89);
    __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtBL_10AnyElementINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(v61,v54,v25);
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v62,0x109636cc8);
    *((v155 + 0xf0) as *mut u64) = 0x3f80000000000001;
    *((v155 + 0xf8) as *mut u64) = 0x3f80000000000001;
    *((v155 + 0x238) as *mut u64) = 2;
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(v25,v62);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v61,v25);
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18render_send_button(v25,a1,1,a2);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v61,v25);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(a0,v61);
    if v253 as u8 == 0x2 {
      return;
    }
    __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v43);
    v76 = *(CONCAT44(v250,v249) as *mut i64);
    *(CONCAT44(v250,v249) as *mut i64) = v76 + -1;
    LORelease();
    if v76 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v43 as u64 | 8);
    return;
  }
  v104 = v37 as *mut [u8; 16];
  if *((a1 + 0x2390) as *mut u8) != 0xff { // branch-flip
    v107 = *(a2 as *mut i64);
    v29._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v107 + 0x28,*((a1 + 0x23c8) as *mut u32),*((a1 + 0x23cc) as *mut u32));
    if (SUB168(v29._0_16_,0) != core::ptr::null_mut__ && ((**((SUB168(v29._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v35), CONCAT44(v341,v69) == 0x152aefea8adda4b8 && CONCAT44(v340,v35) == 0x449daa2b8a91337b)) {
      v101 = (a1 + 0x2000) as *mut [u8; 16];
      v4 = *SUB168(v29._0_16_,0);
      v97 = (v4 as u64) as *mut u32;
      v98 = 0xf as *mut [u8; 16];
      if v4 == 0 {
        v98 = 0x10 as *mut [u8; 16];
      }
      v85 = _Comment_Mode_Onmobile_file_viewer_backBack_to_Threadmobile_file_comment_modemobile_view_replyView_Replymobile_view_commentGo_to_Comment_in_Threadmobile_comment_originGo_to_Original_Commentmobile_comment_targetGo_to_Comment_Targetmobile_model_and_context_triggerunknown_user_ as *mut [u8; 16];
      if v4 == 0 {
        v85 = 0x107db6a80 as *mut [u8; 16];
      }
      __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(&mut v38,v4 ^ 0x17);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a1 + 0x23a8);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v40,a1 + 0x23c8);
      if (*((a1 + 0x2390) as *mut [u8; 16]))[0] == 0x19 {
        /* kuna: unstructured goto to label_102608528 */ panic!("kuna: unstructured goto to label_102608528");
      }
      v63._0_16_ = *((a1 + 0x2390) as *mut [u8; 16]);
      v193 = *((a1 + 0x23a0) as *mut i64);
      loop {
        __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v41,0x109636e48);
        *((v156 + 0x1e8) as *mut u64) = 0x3f80000000000002;
        *((v156 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
        *((v156 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
        __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView25render_mobile_edit_toggle(&mut v35,v101[0x47][0],v96);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v41,&mut v36);
        __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v36,s_10963c700);
        v102[0x58][8] = 0x2;
        v102[0x59][0] = 0x18;
        v316 = _mobile_file_viewer_backBack_to_Threadmobile_file_comment_modemobile_view_replyView_Replymobile_view_commentGo_to_Comment_in_Threadmobile_comment_originGo_to_Original_Commentmobile_comment_targetGo_to_Comment_Targetmobile_model_and_context_triggerunknown_user_;
        v58[0] = 0x17;
        v102[0x6b][4] = 0x5;
        v102[0x6c][8] = 0xff;
        *((&mut v102[0x68] as i64 + 8) as *mut u8) = b'\0';
        *((&mut v102[0x68] as i64 + 9) as *mut u8) = b'\0';
        *((&mut v102[0x68] as i64 + 10) as *mut u8) = b'\0';
        *((&mut v102[0x68] as i64 + 0xb) as *mut u8) = b'\0';
        *((&mut v102[0x69] as i64 + 0xc) as *mut u8) = b'\0';
        *((&mut v102[0x69] as i64 + 0xd) as *mut u8) = b'\0';
        *((&mut v102[0x69] as i64 + 0xe) as *mut u8) = b'\0';
        *((&mut v102[0x69] as i64 + 0xf) as *mut u8) = b'\0';
        v309 = 0;
        *((&mut v102[0x6b] as i64 + 0) as *mut u8) = 0x1;
        *((&mut v102[0x6b] as i64 + 1) as *mut u8) = 0x1;
        *((&mut v102[0x6b] as i64 + 2) as *mut u8) = 0x1;
        *((&mut v102[0x6b] as i64 + 3) as *mut u8) = 0x1;
        v102[0x5b][0] = 0xff;
        v102[0x5c][8] = 0xff;
        v102[0x5e][0] = 0xff;
        v102[0x5f][8] = 0xff;
        v318 = core::ptr::null_mut__;
        v320 = core::ptr::null_mut__;
        v322 = core::ptr::null_mut__;
        v28._8_8_ = 0;
        v28._0_8_ = v14._8_8_;
        v14._0_16_ = v28._0_16_ << 0x40;
        v310 = 0;
        v311 = 8;
        v312 = 0;
        v327 = 0;
        v325 = 0;
        v326 = 0;
        v324._0_16_ = ZEXT816(0);
        v10._0_16_ = ZEXT816(0);
        v102[0x58][0] = 0x2;
        v338 = ((dat_107db6af0 as u64) >> 0x20) as u32;
        v337 = dat_107db6af0 as u32;
        v314 = 0x4214000000000000;
        v313 = 0x4214000000000000;
        v101 = 0x107e4488c as *mut [u8; 16];
        v96 = 0xe as *mut u32;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v42,_Back_to_Threadmobile_file_comment_modemobile_view_replyView_Replymobile_view_commentGo_to_Comment_in_Threadmobile_comment_originGo_to_Original_Commentmobile_comment_targetGo_to_Comment_Targetmobile_model_and_context_triggerunknown_user_,0xe);
        memcpy(&mut v35,&mut v36,0x6e8);
        __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v43,0x38);
        v258 = CONCAT44(v258._4_4_,0x3f900000);
        v255._0_4_ = 0xe;
        __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v44,&mut v43,0x10963d438);
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v7,&mut v44);
        memcpy(&mut v44,&mut v35,0x610);
        v34 = v375;
        v83 = v374;
        v84 = v371;
        v82 = v370;
        v269 = v372;
        v270 = v373;
        v235 = v386;
        v236 = v387;
        v237 = v388;
        v238 = v389._0_8_;
        v239 = v391;
        v227._8_8_ = v378;
        v227._0_8_ = v377;
        v228 = v379;
        v229 = v380;
        v230._0_16_ = v381._0_16_;
        v233 = v384;
        v234 = v385;
        v231 = v382;
        v232 = v383;
        v220 = SUB164(v6._0_16_,4);
        v45 = SUB164(v6._0_16_,0);
        v222 = SUB164(v6._0_16_,0xc);
        v221 = SUB164(v6._0_16_,8);
        v225 = SUB168(v7._0_16_,8);
        v224 = SUB164(v7._0_16_,4);
        v223 = SUB164(v7._0_16_,0);
        v226._0_16_ = v376._0_16_;
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v35,_Back_to_Threadmobile_file_comment_modemobile_view_replyView_Replymobile_view_commentGo_to_Comment_in_Threadmobile_comment_originGo_to_Original_Commentmobile_comment_targetGo_to_Comment_Targetmobile_model_and_context_triggerunknown_user_,0xe);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v81 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        v88 = v98; // branch-flip
        if v81 != core::ptr::null_mut__ {
          v23._4_4_ = v340;
          v23._0_4_ = v35;
          v23._8_4_ = v69;
          v23._12_4_ = v341;
          *v81 = v23._0_16_;
          *(v81[1] as *mut u64) = CONCAT44(v343,v342);
          if v82 != core::ptr::null_mut__ {
            if *v84 as *mut *const () != core::ptr::null_mut__ {
              (*(*v84 as *mut *const ()))(v82);
            }
            if v84[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v84[1],v84[2]);
            }
          }
          memcpy(v25,&mut v44,0x610);
          v72 = v269;
          v247 = v270;
          v148 = v235;
          v149 = v236;
          v150 = v237;
          v151 = v238;
          v152 = v239;
          v141 = v228;
          v142 = v229;
          v143._0_16_ = v230._0_16_;
          v146 = v233;
          v147 = v234;
          v144 = v231;
          v145 = v232;
          v134 = v220;
          v53 = v45;
          v136 = v222;
          v135 = v221;
          v138 = v224;
          v137 = v223;
          v139 = v225;
          v140._0_16_ = v227._0_16_;
          v60._0_16_ = v226._0_16_;
          v89 = *(&mut a2[2] as *mut u64);
          v102 = *(&mut a2[4] as *mut *mut [u8; 16]);
          if (v102 != 0xffffffffffffffff as *mut [u8; 16] && (v76 = *(&mut (*v102)[8] as *mut i64), *(&mut (*v102)[8] as *mut i64) = v76 + 1, v76 < 0)) {
            (*(SoftwareBreakpoint(1,0x1026077bc) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          v29._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
          v289 = SUB168(v29._0_16_,8);
          v288 = SUB164(v29._0_16_,4);
          v287 = SUB164(v29._0_16_,0);
          v284 = ((v89 as u64) >> 0x20) as u32;
          v44 = v89 as u32;
          v286 = ((v102 as u64) >> 0x20) as u32;
          v285 = v102 as u32;
          __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v35,&mut v44);
          if v35 == 0 {
            /* kuna: unstructured goto to label_102608584 */ panic!("kuna: unstructured goto to label_102608584");
          }
          v221 = v69;
          v220 = v340;
          v222 = v341;
          v27._4_4_ = v343;
          v27._0_4_ = v342;
          v27._8_4_ = v344;
          v27._12_4_ = v345;
          v225 = SUB168(v27._0_16_,8);
          v224 = v343;
          v223 = v342;
          v45 = v35;
          if v102 != 0xffffffffffffffff as *mut [u8; 16] {
            v76 = *(&mut (*v102)[8] as *mut i64);
            *(&mut (*v102)[8] as *mut i64) = v76 + -1;
            LORelease();
            if v76 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v102,0x50,8);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v44,&mut v45);
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v45);
          v76 = CONCAT44(v222,v221);
          if v76 != -1 {
            v75 = *((v76 + 8) as *mut i64);
            *((v76 + 8) as *mut i64) = v75 + -1;
            LORelease();
            if v75 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,0x50,8);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v82 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
          v96 = a2;
          v101 = v81;
          if v82 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102608504 */ panic!("kuna: unstructured goto to label_102608504");
          }
          v15._4_4_ = v284;
          v15._0_4_ = v44;
          v15._8_4_ = v285;
          v15._12_4_ = v286;
          v18._4_4_ = v288;
          v18._0_4_ = v287;
          v18._8_8_ = v289;
          *v82 = v15._0_16_;
          v82[1] = v18._0_16_;
          if v83 != core::ptr::null_mut__ {
            if *v34 as *mut *const () != core::ptr::null_mut__ {
              (*(*v34 as *mut *const ()))(v83);
            }
            if v34[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v34[1],v34[2]);
            }
          }
          memcpy(&mut v35,v25,0x610);
          v372 = v72;
          v373 = v247;
          v384 = v146;
          v385 = v147;
          v386 = v148;
          v387 = v149;
          v388 = v150;
          v389._0_8_ = v151;
          v377 = v140._0_8_;
          v378 = v140._8_8_;
          v379 = v141;
          v380 = v142;
          v381._0_16_ = v143._0_16_;
          v382 = v144;
          v383 = v145;
          v6._4_4_ = v134;
          v6._0_4_ = v53;
          v6._8_4_ = v135;
          v6._12_4_ = v136;
          v7._4_4_ = v138;
          v7._0_4_ = v137;
          v7._8_8_ = v139;
          v370 = v81;
          v371 = 0x109634b00 as *mut u64;
          v374 = v82;
          v375 = 0x109636e60 as *mut u64;
          v391 = v152;
          v376._0_16_ = v60._0_16_;
          __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v44,&mut v35,0x10963d438);
          __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v41,&mut v44);
          memcpy(&mut v44,v41,0x530);
          __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v46,0x109636e90);
          __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v37,s_10963c700);
          v104[0x58][8] = 0x2;
          v104[0x59][0] = 0x18;
          v163 = _mobile_file_comment_modemobile_view_replyView_Replymobile_view_commentGo_to_Comment_in_Threadmobile_comment_originGo_to_Original_Commentmobile_comment_targetGo_to_Comment_Targetmobile_model_and_context_triggerunknown_user_;
          v164 = 0x18;
          v104[0x6b][4] = 0x5;
          v104[0x6d][0xc] = b'\0';
          v177 = 0;
          v180 = 0;
          v161 = 0xffffffff;
          v157 = 0;
          v183 = 0x1010101;
          v104[0x5b][0] = 0xff;
          v104[0x5c][8] = 0xff;
          v104[0x5e][0] = 0xff;
          v104[0x5f][8] = 0xff;
          v104[0x6d][0xe] = 0x2;
          v165 = 0;
          v167 = 0;
          v169 = core::ptr::null_mut__;
          v171 = 0;
          v158 = 0;
          v159 = 8;
          v160 = 0;
          *((&mut v104[0x65] as i64 + 0) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 1) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 2) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 3) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 4) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 5) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 6) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 7) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 8) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 9) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 10) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 0xb) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 0xc) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 0xd) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 0xe) as *mut u8) = b'\0';
          *((&mut v104[0x65] as i64 + 0xf) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 0) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 1) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 2) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 3) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 4) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 5) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 6) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 7) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 8) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 9) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 10) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 0xb) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 0xc) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 0xd) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 0xe) as *mut u8) = b'\0';
          *((&mut v104[0x66] as i64 + 0xf) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 0) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 1) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 2) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 3) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 4) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 5) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 6) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 7) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 8) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 9) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 10) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 0xb) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 0xc) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 0xd) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 0xe) as *mut u8) = b'\0';
          *((&mut v104[0x67] as i64 + 0xf) as *mut u8) = b'\0';
          v176 = 0;
          v104[0x58][0] = 0x2;
          v162 = 0x4214000000000000;
          v104[0x6d][0xd] = v97 as u8;
          v104[0x6d][0xf] = v97 as u8;
          *((&mut v104[0x6c] as i64 + 8) as *mut u8) = 0x1;
          *((&mut v104[0x6c] as i64 + 9) as *mut u8) = b'\0';
          v190 = dat_107e309a0 as i32;
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v47,v85,v98);
          v208 = CONCAT44(v208._4_4_,0x3f900000);
          v90 = 0xe;
          if v97 as i32 != 0 {
            v90 = 1;
          }
          v205._0_4_ = v90;
          __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v35,&mut v38,0x10963d438);
          __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v48,&mut v35);
          v96 = v170;
          v101 = v169;
          v97 = v166;
          v76 = v165;
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v35,v85,v98);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v83 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
          if v83 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1026084f8 */ panic!("kuna: unstructured goto to label_1026084f8");
          }
          v24._4_4_ = v340;
          v24._0_4_ = v35;
          v24._8_4_ = v69;
          v24._12_4_ = v341;
          *v83 = v24._0_16_;
          *(v83[1] as *mut u64) = CONCAT44(v343,v342);
          v102 = &mut v35 as *mut [u8; 16];
          if v76 != 0 {
            if *(v97 as *mut *mut *const ()) != core::ptr::null_mut__ {
              (**(v97 as *mut *mut *const ()))(v76);
            }
            if *(&mut v97[2] as *mut i64) != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,*(&mut v97[2] as *mut i64),*(&mut v97[4] as *mut u64));
            }
          }
          v25._8_8_ = v242 as u64;
          v25._0_8_ = v40 as u64;
          v271._8_8_ = v244;
          v271._0_8_ = v243;
          v8._4_4_ = v194;
          v8._0_4_ = v39;
          v8._8_8_ = v195 as u64;
          v9._4_4_ = v197;
          v9._0_4_ = v196;
          v9._8_8_ = v198;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v84 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
          v98 = v83;
          if v84 != core::ptr::null_mut__ {
            *v84 = v25._0_8_;
            v84[1] = v25._8_8_;
            v84[2] = v271._0_8_;
            v84[3] = v271._8_8_;
            *(&mut v84[4] as *mut [u8; 16]) = v8._0_16_;
            *(&mut v84[6] as *mut [u8; 16]) = v9._0_16_;
            if v101 != core::ptr::null_mut__ {
              if *(v96 as *mut *mut *const ()) != core::ptr::null_mut__ {
                (**(v96 as *mut *mut *const ()))(v101);
              }
              if *(&mut v96[2] as *mut i64) != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,*(&mut v96[2] as *mut i64),*(&mut v96[4] as *mut u64));
              }
            }
            memcpy(&mut v35,v37,0x610);
            v372 = v167 as *mut u8;
            v373 = v168 as *mut [u8; 16];
            v384 = CONCAT44(v184,v183);
            v385 = v185;
            v386 = v186;
            v387 = v187;
            v388 = v188;
            v389._0_8_ = v189;
            v377 = v174;
            v378 = v175;
            v380 = CONCAT44(v178,v177);
            v381._12_4_ = v180;
            v381._0_12_ = v179._0_12_;
            v379 = v176;
            v382 = v181;
            v383 = v182;
            v6._8_8_ = v172;
            v6._0_8_ = v171;
            v7._0_16_ = v48._0_16_;
            v370 = v83;
            v371 = 0x109634b00 as *mut u64;
            v374 = v84 as *mut [u8; 16];
            v375 = 0x109636ea8 as *mut u64;
            v391 = CONCAT44(v191,v190);
            v376._0_16_ = v173._0_16_;
            __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v25,&mut v35,0x10963d438);
            __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v46,v25);
            __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v35,v46);
            __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v44,&mut v35);
            memcpy(&mut v35,&mut v44,0x530);
            __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView39render_mobile_comment_navigation_button(&mut v44,a1,v107);
            __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtBL_10AnyElementINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(v49,&mut v35,&mut v44);
            __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v35,0x109636ed8);
            *((v356 + 0xf0) as *mut u64) = 0x3f80000000000001;
            *((v356 + 0xf8) as *mut u64) = 0x3f80000000000001;
            *((v356 + 0x238) as *mut u64) = 2;
            memcpy(v50,&mut v35,0x3f8);
            memcpy(v51,v52,0x130);
            *((v356 + 0x1f8) as *mut u64) = 0;
            *((v356 + 0x270) as *mut u16) = 0x202;
            v192 = v356;
            __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v35);
            v59._0_16_ = v63._0_16_;
            v64 = v193;
            v73[0] = (v73[0] as u64 & 0xffffffffffffff00) as *mut i64;
            __RNvXs0_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtB7_10label_like11LabelCommon11buffer_font(&mut v44,&mut v35,v107);
            v294 = 2;
            v295 = 0xe;
            v296 = 1;
            __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v35,&mut v44,0x10963d438);
            __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v50,&mut v35);
            __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v35,v50);
            __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v49,&mut v35);
            __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18render_send_button(&mut v35,a1,1,a2);
            __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v49,&mut v35);
            __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(a0,v49);
            return;
          }
        }
        else {
// label_1026084f8:
          v98 = v88;
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
          v102 = v82;
// label_102608504:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
// label_10260851c:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096306a8);
// label_102608528:
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v63,&mut v101[0x39]);
      }
    }
// label_102608560:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ed,0x14,0x10962ffc0);
// label_102608584:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextinternal_nodes_are_nonemptynon_root_leaves_are_nonempty_,0x34,0x10964c678); // crossjump-dupe
  }
  else {
    if *((a1 + 0x2280) as *mut i64) != 0 { // branch-flip
      v94 = *((a1 + 0x2290) as *mut *mut u64);
      if v94 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102606ecc */ panic!("kuna: unstructured goto to label_102606ecc");
      }
      v107 = *((a1 + 0x2298) as *mut i64);
      v91 = *v94;
      *v94 = v91 + 1;
      if 0xffffffffffffffff <= v91 {
        (*(SoftwareBreakpoint(1,0x1026077bc) as *mut *const ()))();
        return;
      }
      v82 = core::ptr::null_mut__;
      v101 = (a1 + 0x2290) as *mut [u8; 16];
    }
    else {
      v94 = core::ptr::null_mut__;
// label_102606ecc:
      v101 = core::ptr::null_mut__;
      v82 = 0x1 as *mut [u8; 16];
    }
    v76 = *((a1 + 0x2338) as *mut i64);
    __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread39attached_subagent_listings_newest_first(v63,a1 + 0x290);
    v74 = v76 == 1;
    v97 = 0x107e30d70 as *mut u32;
    if !v74 {
      v97 = 0x107e30d60 as *mut u32;
    }
    if (v94 != core::ptr::null_mut__ || (v193 != 0)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v35,s_10963c700);
      v363 = 2;
      v364 = 0x18;
      v366 = 0x107e33b04 as *mut u8;
      v59._0_8_ = 0x1c;
      v384 = CONCAT35(v384._5_3_,0x500000000);
      v380 &= 0xffffffff00000000;
      v381._12_4_ = 0;
      v357 = 0;
      v384 = CONCAT44(v384._4_4_,0x1010101);
      v64 = CONCAT71(v64._1_7_,0xff);
      v367 = 0xff;
      v368 = 0xff;
      v369 = 0xff;
      v370 = core::ptr::null_mut__;
      v372 = core::ptr::null_mut__;
      v374 = core::ptr::null_mut__;
      v29._8_8_ = 0;
      v29._0_8_ = v6._8_8_;
      v6._0_16_ = v29._0_16_ << 0x40;
      v358 = 0;
      v359 = 8;
      v7._0_16_ = ZEXT816(0);
      v376._0_16_ = ZEXT816(0);
      v377 = 0;
      v378 = 0;
      v379 = 0;
      v362 = CONCAT31(v362._1_3_,2);
      v389._0_6_ = CONCAT15(v74,v389._0_8_ as [u8; 5]) & 0xff00ffffffff;
      v389[6] = 2;
      v390 = v74;
      v387 = CONCAT62(v387._2_6_,1);
      v391 = CONCAT44(v391._4_4_,dat_107e309a0 as i32);
      v361 = 0x4214000000000000;
      v360._0_16_ = ZEXT816(0x4214000000000000) << 0x40;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v64,v97,0x10);
      memcpy(&mut v36,&mut v35,0x6e8);
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v53,0xaa);
      v90 = 0xe;
      if v76 == 1 {
        v90 = 1;
      }
      v142 = CONCAT44(v142._4_4_,0x3f900000);
      v60._0_4_ = v90;
      __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v44,&mut v53,0x10963d438);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v10,&mut v44);
      memcpy(&mut v44,&mut v36,0x610);
      v84 = v323;
      v88 = v322;
      v96 = v319;
      v85 = v318;
      v38 = v320;
      v202 = v321;
      v282 = CONCAT44(v337,v336);
      v279 = v333;
      v280 = v334;
      v281 = v335;
      v283 = CONCAT44(v339,v338);
      v9._8_8_ = v326;
      v9._0_8_ = v325;
      v272 = v327;
      v273 = v328;
      v274._0_16_ = v11._0_16_;
      v277 = v331;
      v278 = v332;
      v275 = v329;
      v276 = v330;
      v25._0_16_ = v14._0_16_;
      v271._0_16_ = v10._0_16_;
      v8._0_16_ = v324._0_16_;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v43,v97,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v102 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v102 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1026084f8 */ panic!("kuna: unstructured goto to label_1026084f8");
      }
      v13._4_4_ = v248;
      v13._0_4_ = v43;
      v13._8_4_ = v249;
      v13._12_4_ = v250;
      *v102 = v13._0_16_;
      *(v102[1] as *mut u64) = CONCAT44(v252,v251);
      if v85 != core::ptr::null_mut__ {
        if *(v96 as *mut *mut *const ()) != core::ptr::null_mut__ {
          (**(v96 as *mut *mut *const ()))(v85);
        }
        if *(&mut v96[2] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,*(&mut v96[2] as *mut i64),*(&mut v96[4] as *mut u64));
        }
      }
      memcpy(&mut v36,&mut v44,0x610);
      v40 = v38;
      v242 = v202;
      v235 = v279;
      v236 = v280;
      v237 = v281;
      v238 = v282;
      v239 = v283;
      v228 = v272;
      v229 = v273;
      v230._0_16_ = v274._0_16_;
      v233 = v277;
      v234 = v278;
      v231 = v275;
      v232 = v276;
      v220 = SUB164(v25._0_16_,4);
      v45 = SUB164(v25._0_16_,0);
      v222 = SUB164(v25._0_16_,0xc);
      v221 = SUB164(v25._0_16_,8);
      v224 = SUB164(v271._0_16_,4);
      v223 = SUB164(v271._0_16_,0);
      v225 = v271._8_8_;
      v227._0_16_ = v9._0_16_;
      v226._0_16_ = v8._0_16_;
      v76 = *(&mut a2[4] as *mut i64);
      v29._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
      if (v76 != -1 && (v75 = *((v76 + 8) as *mut i64), *((v76 + 8) as *mut i64) = v75 + 1, v75 < 0)) {
        (*(SoftwareBreakpoint(1,0x1026077bc) as *mut *const ()))();
        return;
      }
      v271._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      v25._0_16_ = v29._0_16_;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v44,v25);
      if v44 == 0 {
        /* kuna: unstructured goto to label_102608584 */ panic!("kuna: unstructured goto to label_102608584");
      }
      v249 = v285;
      v248 = v284;
      v250 = v286;
      v254 = ((v289 as u64) >> 0x20) as u32;
      v253 = v289 as u32;
      v252 = v288;
      v251 = v287;
      v43 = v44;
      if v76 != -1 {
        v75 = *((v76 + 8) as *mut i64);
        *((v76 + 8) as *mut i64) = v75 + -1;
        LORelease();
        if v75 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v44,&mut v43);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v43);
      v76 = CONCAT44(v250,v249);
      if v76 != -1 {
        v75 = *((v76 + 8) as *mut i64);
        *((v76 + 8) as *mut i64) = v75 + -1;
        LORelease();
        if v75 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,0x50,8);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v85 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
      if v85 != core::ptr::null_mut__ {
        v16._4_4_ = v284;
        v16._0_4_ = v44;
        v16._8_4_ = v285;
        v16._12_4_ = v286;
        v19._4_4_ = v288;
        v19._0_4_ = v287;
        v19._8_8_ = v289;
        *v85 = v16._0_16_;
        v85[1] = v19._0_16_;
        *(v85[2] as *mut *mut u64) = v94;
        *(&mut v85[2][8] as *mut i64) = v107;
        if v88 != core::ptr::null_mut__ {
          if *v84 as *mut *const () != core::ptr::null_mut__ {
            (*(*v84 as *mut *const ()))(v88);
          }
          if v84[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v84[1],v84[2]);
          }
        }
        memcpy(v65,&mut v36,0x610);
        v12._4_4_ = v220;
        v12._0_4_ = v45;
        v12._8_4_ = v221;
        v12._12_4_ = v222;
        v114 = CONCAT44(v224,v223);
        v108 = v102;
        v109 = 0x109634b00;
        v112 = v85;
        v113 = 0x109634eb8;
        v110 = v40;
        v111 = v242;
        v126 = v233;
        v127 = v234;
        v128 = v235;
        v129 = v236;
        v130 = v237;
        v131 = v238;
        v118 = v227._0_8_;
        v119 = v227._8_8_;
        v120 = v228;
        v121 = v229;
        v122 = v230._0_8_;
        v123 = v230._8_8_;
        v124 = v231;
        v125 = v232;
        v115 = v225;
        v132 = v239;
        v116 = v226._0_8_;
        v117 = v226._8_8_;
        /* kuna: unstructured goto to label_1026073ac */ panic!("kuna: unstructured goto to label_1026073ac");
      }
// label_102608548:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
// label_102608554:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,1);
      /* kuna: unstructured goto to label_102608560 */ panic!("kuna: unstructured goto to label_102608560");
    }
    v65[0] = 2;
    v102 = v108;
    v85 = v112;
// label_1026073ac:
    if v82 as i32 != 0 { // branch-flip
      v66[0] = 0;
      v98 = *(a2 as *mut *mut [u8; 16]);
      v108 = v102;
      v112 = v85;
    }
    else {
      v98 = *(a2 as *mut *mut [u8; 16]);
      (**((*(&mut v101[1][8] as *mut i64) + 0x28) as *mut *mut *const ()))(v66,*(v101[1] as *mut i64) + (*((*(&mut v101[1][8] as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v98);
    }
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v67,0x109636cf8);
    *((v153 + 0x1e8) as *mut u64) = 0x3f80000000000002;
    *((v153 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
    *((v153 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
    if __RNvCsgLJ1ox8scT6_11platform_os12is_touch_web(v98) & 1 == 0 {
      memcpy(&mut v35,v67,0x530);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v86 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1) as *mut u8;
      if v86 != core::ptr::null_mut__ {
        *v86 = 2;
        if v355 == v68 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_5boxed3BoxDG2_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL3_NtNtCsknDSj2gI8Pz_4gpui11interactive12MouseUpEventNtNtB1X_6window13DispatchPhaseRL2_NtB2J_6HitboxQL1_NtB2J_6WindowQL0_NtNtB1X_3app3AppEEp6OutputuEL_EE8grow_oneCsEUXNfmgVVH_2ui(&mut v68);
        }
        v84 = (v354 + v355 * 0x10) as *mut u64;
        *v84 = v86 as u64;
        v84[1] = 0x10963c8c8;
        v355 += 1;
        memcpy(v67,&mut v35,0x530);
        /* kuna: unstructured goto to label_1026074c8 */ panic!("kuna: unstructured goto to label_1026074c8");
      }
      /* kuna: unstructured goto to label_102608554 */ panic!("kuna: unstructured goto to label_102608554");
    }
// label_1026074c8:
    __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView25render_mobile_edit_toggle(&mut v35,*((a1 + 0x2470) as *mut u8),a2);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v67,&mut v36);
    memcpy(&mut v36,v67,0x530);
    __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtNtNtNtCsEUXNfmgVVH_2ui10components6button11button_like10ButtonLikeINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(&mut v35,&mut v36,v65);
    __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtBL_10AnyElementINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(&mut v36,&mut v35,v66);
    __RNvMs4_NtCs8IpwkmZUuEM_11thread_view6mobileNtB7_10ThreadView39render_mobile_comment_navigation_button(&mut v35,a1,v98);
    __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtBL_10AnyElementINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(&mut v44,&mut v36,&mut v35);
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v35,0x109636d10);
    *((v356 + 0xf0) as *mut u64) = 0x3f80000000000001;
    *((v356 + 0xf8) as *mut u64) = 0x3f80000000000001;
    *((v356 + 0x238) as *mut u64) = 2;
    memcpy(&mut v36,&mut v35,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v35,&mut v36);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v44,&mut v35);
    memcpy(&mut v53,&mut v44,0x530);
    v76 = *((a1 + 0x2338) as *mut i64);
    v29._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v98[2][8],*((a1 + 0x2080) as *mut u32),*((a1 + 0x2084) as *mut u32));
    if (SUB168(v29._0_16_,0) != 0 && ((**((SUB168(v29._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v35), CONCAT44(v341,v69) == 0x23ff43cc193f4ad1 && CONCAT44(v340,v35) == 0x2e6e276898999d97)) {
      v78 = __RNvMNtCs8IpwkmZUuEM_11thread_view14model_selectorNtB2_13ModelSelector19selected_model_icon(SUB168(v29._0_16_,0),v98);
      __RNvMs3_NtCsd3o7nXBhynO_6thread7harnessNtB7_6Thread17harness_selection(&mut v35,a1 + 0x290);
      v75 = CONCAT44(v340,v35);
      if v75 != 0 { // branch-flip
        if v75 != 1 { // branch-flip
          (**((CONCAT44(v341,v69) + 0x20) as *mut *mut *const ()))(CONCAT26(v352,CONCAT15(v351,CONCAT14(v350,CONCAT13(v349,CONCAT12(v348,CONCAT11(v347,v346)))))),CONCAT44(v343,v342),CONCAT44(v345,v344));
        }
        else {
          v77 = *(CONCAT44(v341,v69) as *mut i64);
          *(CONCAT44(v341,v69) as *mut i64) = v77 + -1;
          LORelease();
          if v77 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v69);
          }
        }
        v39 = 2;
        v104 = (a2[2] as u64) as *mut [u8; 16];
        v107 = CONCAT44(v107._4_4_,a2[3]);
        v97 = *(&mut a2[4] as *mut *mut u32);
        if v97 == 0xffffffffffffffff as *mut u32 {
          /* kuna: unstructured goto to label_1026077f4 */ panic!("kuna: unstructured goto to label_1026077f4");
        }
// label_102607790:
        v96 = &mut v97[2];
        v77 = *(v96 as *mut i64);
        *(v96 as *mut i64) = v77 + 1;
        if v77 < 0 {
          (*(SoftwareBreakpoint(1,0x1026077bc) as *mut *const ()))();
          return;
        }
        v201._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
        v77 = *(v96 as *mut i64);
        *(v96 as *mut i64) = v77 + 1;
        if v77 <= -1 {
          (*(SoftwareBreakpoint(1,0x1026077bc) as *mut *const ()))();
          return;
        }
      }
      else {
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView13context_usage(&mut v35,a1,v98);
        v91 = CONCAT44(v340,v35);
        v26 = CONCAT44(v341,v69);
        v105 = v26 as f32;
        __RNvMNtNtNtCsEUXNfmgVVH_2ui10components8progress17circular_progressNtB2_16CircularProgress3new(&mut v39,v91 as f32,v105,v98);
        v197 = 0x40000000;
        v87 = __RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v98) as *mut i64;
        v79 = v342;
        v199 = SUB168(*((*v87 + 0x34c) as *mut [u8; 16]),8);
        v198 = SUB168(*((*v87 + 0x34c) as *mut [u8; 16]),0);
        if v76 != 0 { // branch-flip
          v77 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v98) as *mut i64);
          if (v91 as f32 / v105 < 0.85 || v26 == 0 || (v79 & 1 != 0)) {
            v102 = (v77 + 0x4bc) as *mut [u8; 16];
          }
          else {
            v102 = (v77 + 0x308) as *mut [u8; 16];
          }
        }
        else {
          v102 = (*(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(v98) as *mut i64) + 0x4ec) as *mut [u8; 16];
        }
        v200._0_16_ = *v102;
        v104 = (a2[2] as u64) as *mut [u8; 16];
        v107 = CONCAT44(v107._4_4_,a2[3]);
        v97 = *(&mut a2[4] as *mut *mut u32);
        if v97 != 0xffffffffffffffff as *mut u32 {
          /* kuna: unstructured goto to label_102607790 */ panic!("kuna: unstructured goto to label_102607790");
        }
// label_1026077f4:
        v201._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v35,s_10963c700);
      v363 = 2;
      v364 = 0x18;
      v366 = _mobile_model_and_context_triggerunknown_user_;
      v59._0_8_ = 0x20;
      v384 = CONCAT35(v384._5_3_,0x500000000);
      v89 = 0x107e33bd6;
      if v75 != 0 {
        v89 = 0x107e33b99;
      }
      v380 &= 0xffffffff00000000;
      v3 = 0x1a;
      if v75 != 0 {
        v3 = 0xf;
      }
      v381._12_4_ = 0;
      v390 = v76 == 0;
      v357 = 0;
      v384 = CONCAT44(v384._4_4_,0x1010101);
      v64 = CONCAT71(v64._1_7_,0xff);
      v367 = 0xff;
      v368 = 0xff;
      v369 = 0xff;
      v370 = core::ptr::null_mut__;
      v372 = core::ptr::null_mut__;
      v374 = core::ptr::null_mut__;
      v30._8_8_ = 0;
      v30._0_8_ = v6._8_8_;
      v6._0_16_ = v30._0_16_ << 0x40;
      v358 = 0;
      v359 = 8;
      v7._0_16_ = ZEXT816(0);
      v376._0_16_ = ZEXT816(0);
      v377 = 0;
      v378 = 0;
      v379 = 0;
      v362 = CONCAT31(v362._1_3_,2);
      v389._0_6_ = CONCAT15(v390,v389._0_8_ as [u8; 5]) & 0xff00ffffffff;
      v389[6] = 2;
      v387 = CONCAT62(v387._2_6_,1);
      v106 = dat_107e309a0 as u32;
      v391 = CONCAT44(v391._4_4_,v106);
      v361 = 0x4214000000000000;
      v360._0_16_ = dat_107e30a70;
      v90 = 0xe;
      if v390 {
        v90 = 1;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v64,v89,v3);
      memcpy(&mut v36,&mut v35,0x6e8);
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v45,0x109636f20);
      *((v241 + 0x1b8) as *mut u64) = 0x3f00000000000001;
      *((v241 + 0x1c0) as *mut u64) = 0x3f00000000000001;
      __RINvYNtNtNtCsknDSj2gI8Pz_4gpui8elements3div3DivNtNtB9_7element13ParentElement8childrenNtNtNtNtCsEUXNfmgVVH_2ui10components8progress17circular_progress16CircularProgressINtNtCs8Mbv00yxnRz_4core6option6OptionB1m_EECs8IpwkmZUuEM_11thread_view(&mut v44,&mut v45,&mut v39);
      v79 = 0xe20000;
      if v78 & 0xff != 2 {
        v79 = v78;
      }
      __RNvXs2_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_11AnyIconNameE4from(&mut v40,v79);
      v246 = 0x3f900000;
      v245 = v90;
      __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v25,&mut v40,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v44,v25);
      memcpy(v25,&mut v44,0x530);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v44,v25);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v10,&mut v44);
      memcpy(&mut v44,&mut v36,0x610);
      v84 = v323;
      v101 = v322;
      v96 = v319;
      v102 = v318;
      v269 = v320;
      v270 = v321;
      v267 = CONCAT44(v337,v336);
      v264 = v333;
      v265 = v334;
      v266 = v335;
      v268 = CONCAT44(v339,v338);
      v256._8_8_ = v326;
      v256._0_8_ = v325;
      v257 = v327;
      v258 = v328;
      v259._0_16_ = v11._0_16_;
      v262 = v331;
      v263 = v332;
      v260 = v329;
      v261 = v330;
      v248 = SUB164(v14._0_16_,4);
      v43 = SUB164(v14._0_16_,0);
      v250 = SUB164(v14._0_16_,0xc);
      v249 = SUB164(v14._0_16_,8);
      v254 = SUB164(v10._0_16_,0xc);
      v253 = SUB164(v10._0_16_,8);
      v252 = SUB164(v10._0_16_,4);
      v251 = SUB164(v10._0_16_,0);
      v255._0_16_ = v324._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v85 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v85 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
        /* kuna: unstructured goto to label_102608548 */ panic!("kuna: unstructured goto to label_102608548");
      }
      v78 = v104 as u32;
      *(*v85 as *mut u32) = v78;
      *(&mut (*v85)[4] as *mut u32) = v107 as u32;
      *(&mut (*v85)[8] as *mut *mut u32) = v97;
      v85[1] = *(&mut a2[6] as *mut [u8; 16]);
      v85[2][0] = v75 == 0;
      if v102 != core::ptr::null_mut__ {
        if *(v96 as *mut *mut *const ()) != core::ptr::null_mut__ {
          (**(v96 as *mut *mut *const ()))(v102);
        }
        if *(&mut v96[2] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v102,*(&mut v96[2] as *mut i64),*(&mut v96[4] as *mut u64));
        }
      }
      memcpy(v25,&mut v44,0x610);
      v72 = v269;
      v247 = v270;
      v215 = v264;
      v216 = v265;
      v217 = v266;
      v218 = v267;
      v219 = v268;
      v207 = v257;
      v208 = v258;
      v209 = v259._0_8_;
      v210 = v259._8_8_;
      v213 = v262;
      v214 = v263;
      v211 = v260;
      v212 = v261;
      v38 = CONCAT44(v248,v43) as *mut u8;
      v202 = CONCAT44(v250,v249) as *mut [u8; 16];
      v203 = CONCAT44(v252,v251);
      v204 = CONCAT44(v254,v253);
      v206._0_16_ = v256._0_16_;
      v205._0_16_ = v255._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v82 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
      v102 = a0;
      if v82 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102608504 */ panic!("kuna: unstructured goto to label_102608504");
      }
      *(*v82 as *mut u32) = v78;
      *(&mut (*v82)[4] as *mut u32) = v107 as u32;
      *(&mut (*v82)[8] as *mut *mut u32) = v97;
      v82[1] = v201._0_16_;
      if v101 != core::ptr::null_mut__ {
        if *v84 as *mut *const () != core::ptr::null_mut__ {
          (*(*v84 as *mut *const ()))(v101);
        }
        if v84[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v84[1],v84[2]);
        }
      }
      memcpy(&mut v36,v25,0x610);
      v320 = v72;
      v321 = v247;
      v331 = v213;
      v332 = v214;
      v333 = v215;
      v334 = v216;
      v335 = v217;
      v337 = ((v218 as u64) >> 0x20) as u32;
      v336 = v218 as u32;
      v325 = v206._0_8_;
      v326 = v206._8_8_;
      v11._8_8_ = v210;
      v11._0_8_ = v209;
      v327 = v207;
      v328 = v208;
      v329 = v211;
      v330 = v212;
      v14._8_8_ = v202 as u64;
      v14._0_8_ = v38 as u64;
      v10._8_8_ = v204;
      v10._0_8_ = v203;
      v318 = v85;
      v319 = 0x109636f38 as *mut u32;
      v322 = v82;
      v323 = 0x109636f68 as *mut u64;
      v339 = ((v219 as u64) >> 0x20) as u32;
      v338 = v219 as u32;
      v324._0_16_ = v205._0_16_;
      __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v44,&mut v36,0x109636f98);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v53,&mut v44);
      memcpy(v70,&mut v53,0x530);
      if *(__RNvNtCs5yj3heXl1W2_12delta_common13feature_flags6global(v98) as *mut u8) != 0x1 {
// label_10260844c:
        __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView18render_send_button(&mut v35,a1,1,a2);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v70,&mut v35);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(a0,v70);
        v89 = v63._8_8_;
        if v193 != 0 {
          v84 = (v63._8_8_ + 8) as *mut u64;
          v76 = v193;
          loop {
            if v84[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v84,v84[-1],1);
            }
            v84 = &mut v84[8];
            v76 -= 1;
            if !(v76 != 0) {
              break;
            }
          }
        }
        if v63._0_8_ == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v63._0_8_ << 6,8);
        return;
      }
      __RNvMs3_NtCsd3o7nXBhynO_6thread7harnessNtB7_6Thread17harness_selection(&mut v35,a1 + 0x290);
      if CONCAT44(v340,v35) != 0 {
        if CONCAT44(v340,v35) != 1 { // branch-flip
          (**((CONCAT44(v341,v69) + 0x20) as *mut *mut *const ()))(CONCAT26(v352,CONCAT15(v351,CONCAT14(v350,CONCAT13(v349,CONCAT12(v348,CONCAT11(v347,v346)))))),CONCAT44(v343,v342),CONCAT44(v345,v344));
        }
        else {
          v76 = *(CONCAT44(v341,v69) as *mut i64);
          *(CONCAT44(v341,v69) as *mut i64) = v76 + -1;
          LORelease();
          if v76 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v69);
          }
        }
        /* kuna: unstructured goto to label_10260844c */ panic!("kuna: unstructured goto to label_10260844c");
      }
      memcpy(&mut v45,v70,0x530);
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v71,0x109634ee8);
      v75 = *((a1 + 0x2338) as *mut i64);
      v29._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v98[2][8],*((a1 + 0x20c0) as *mut u32),*((a1 + 0x20c4) as *mut u32));
      v76 = SUB168(v29._0_16_,0);
      if v76 == 0 {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32898,0x2c,0x10962ffc0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      (**((SUB168(v29._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v35);
      if CONCAT44(v341,v69) != -0x2a575e34401a88c8 || CONCAT44(v340,v35) != -0x12c3807cb550b74f {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32898,0x2c,0x10962ffc0);
      }
      v77 = *((v76 + 0x1430) as *mut i64);
      v95 = *((v76 + 0x1438) as *mut i64);
      v92 = *((v95 + 0x10) as *mut i64);
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v35,v76);
      v79 = (**((v95 + 0xb8) as *mut *mut *const ()))(v77 + (v92 - 1 & 0xfffffffffffffff0) + 0x10,&mut v35,v98);
      if *((v76 + 0x1448) as *mut i64) != 0 { // branch-flip
        v77 = *((v76 + 0x1448) as *mut i64) + (*((*((v76 + 0x1450) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10;
      }
      else {
        v77 = 0;
      }
      v80 = __RNvNtCs8IpwkmZUuEM_11thread_view7harness29selected_harness_capabilities(v76,v77);
      v1 = 0;
      if v80 & 0xff != 2 {
        v1 = v80 >> 8 & 1;
      }
      v5 = *((v76 + 0x1478) as *mut u8);
      if v79 & v1 != 1 { // branch-flip
        __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&mut v38,0xde);
        v72 = _Local_Machinebottom_bar_cloud_runnerCloudthread_view::mobile::MobileBottomBarControlsEditing_ModeReading_Modemobile_edit_toggle_;
        v247 = 0xd as *mut [u8; 16];
      }
      else {
        __RNvXs_CshKE9c8cdGjb_11delta_iconsNtNtNtCsEUXNfmgVVH_2ui10components4icon4IconINtNtCs8Mbv00yxnRz_4core7convert4FromNtB4_13DeltaIconNameE4from(&mut v38,0x15);
        v72 = _Cloudthread_view::mobile::MobileBottomBarControlsEditing_ModeReading_Modemobile_edit_toggle_;
        v247 = 0x5 as *mut [u8; 16];
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v35,s_10963c700);
      v89 = v389._0_8_;
      v363 = 2;
      v364 = 0x18;
      v366 = _mobile_thread_runner_triggerChange_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_;
      v59._0_8_ = 0x1c;
      v384 = CONCAT35(v384._5_3_,0x500000000);
      v380 &= 0xffffffff00000000;
      v381._12_4_ = 0;
      v357 = 0;
      v384 = CONCAT44(v384._4_4_,0x1010101);
      v64 = CONCAT71(v64._1_7_,0xff);
      v367 = 0xff;
      v368 = 0xff;
      v369 = 0xff;
      v370 = core::ptr::null_mut__;
      v372 = core::ptr::null_mut__;
      v374 = core::ptr::null_mut__;
      v31._8_8_ = 0;
      v31._0_8_ = v6._8_8_;
      v6._0_16_ = v31._0_16_ << 0x40;
      v358 = 0;
      v359 = 8;
      v379 = 0;
      v377 = 0;
      v378 = 0;
      v376._0_16_ = ZEXT816(0);
      v7._0_16_ = ZEXT816(0);
      v362 = CONCAT31(v362._1_3_,2);
      v389._0_6_ = ((v75 == 2) as [u8; 6]) << 0x28;
      v389[6] = 2;
      v390 = v75 == 2;
      v387 = CONCAT62(v387._2_6_,1);
      v391 = CONCAT44(v391._4_4_,v106);
      v361 = 0x4214000000000000;
      v360._0_16_ = ZEXT816(0x4214000000000000) << 0x40;
      v389._0_4_ = SUB84(v89,0);
      v389[4] = v5;
      v297 = ((&mut v72 as u64) >> 0x20) as u32;
      v36 = &mut v72 as u32;
      v299 = 1;
      v298 = 0x28d6068;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v40,0x1093978d7,&mut v36);
      v88 = v242;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v36,v242,v243);
      if v40 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v40,1);
      }
      if (v64 as u8 != 0xff && (0x19 <= (v64 as u8))) {
        v76 = *v73[0];
        *v73[0] = v76 + -1;
        LORelease();
        if v76 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v73);
        }
      }
      v64 = CONCAT44(v297,v36);
      v73[0] = CONCAT44(v299,v298) as *mut i64;
      v96 = &mut v36;
      memcpy(&mut v36,&mut v35,0x6e8);
      v208 = CONCAT44(v208._4_4_,0x3f900000);
      v90 = 0xe;
      if v75 == 2 {
        v90 = 1;
      }
      v2 = 7;
      if v5 == b'\0' {
        v2 = v90;
      }
      v205._0_4_ = v2;
      __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v44,&mut v38,0x10963d438);
      __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8IpwkmZUuEM_11thread_view(v10,&mut v44);
      memcpy(&mut v44,&mut v36,0x610);
      v84 = v323;
      v85 = v322;
      v33 = v319;
      v101 = v318;
      v194 = ((v320 as u64) >> 0x20) as u32;
      v39 = SUB84(v320,0);
      v195 = v321;
      v151 = CONCAT44(v337,v336);
      v148 = v333;
      v149 = v334;
      v150 = v335;
      v152 = CONCAT44(v339,v338);
      v140._8_8_ = v326;
      v140._0_8_ = v325;
      v141 = v327;
      v142 = v328;
      v143._0_16_ = v11._0_16_;
      v146 = v331;
      v147 = v332;
      v144 = v329;
      v145 = v330;
      v134 = SUB164(v14._0_16_,4);
      v53 = SUB164(v14._0_16_,0);
      v136 = SUB164(v14._0_16_,0xc);
      v135 = SUB164(v14._0_16_,8);
      v139 = SUB168(v10._0_16_,8);
      v138 = SUB164(v10._0_16_,4);
      v137 = SUB164(v10._0_16_,0);
      v60._0_16_ = v324._0_16_;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v36,_Change_Where_Turns_Runbottom_bar_auto_compactionAutomatic_Compaction_,0x16);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v98 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      v82 = &mut v36 as *mut [u8; 16];
      if v98 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1026084f8 */ panic!("kuna: unstructured goto to label_1026084f8");
      }
      v21._4_4_ = v297;
      v21._0_4_ = v36;
      v21._8_4_ = v298;
      v21._12_4_ = v299;
      *v98 = v21._0_16_;
      *(v98[1] as *mut u64) = CONCAT44(v301,v300);
      if v101 != core::ptr::null_mut__ {
        if *(v33 as *mut *mut *const ()) != core::ptr::null_mut__ {
          (**(v33 as *mut *mut *const ()))(v101);
        }
        if *(&mut v33[2] as *mut i64) != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,*(&mut v33[2] as *mut i64),*(&mut v33[4] as *mut u64));
        }
      }
      memcpy(v25,&mut v44,0x610);
      v269 = CONCAT44(v194,v39) as *mut u8;
      v270 = v195;
      v264 = v148;
      v265 = v149;
      v266 = v150;
      v267 = v151;
      v268 = v152;
      v257 = v141;
      v258 = v142;
      v259._0_16_ = v143._0_16_;
      v262 = v146;
      v263 = v147;
      v260 = v144;
      v261 = v145;
      v248 = v134;
      v43 = v53;
      v250 = v136;
      v249 = v135;
      v252 = v138;
      v251 = v137;
      v254 = ((v139 as u64) >> 0x20) as u32;
      v253 = v139 as u32;
      v256._0_16_ = v140._0_16_;
      v255._0_16_ = v60._0_16_;
      if (v97 != 0xffffffffffffffff as *mut u32 && (v76 = *(&mut v97[2] as *mut i64), *(&mut v97[2] as *mut i64) = v76 + 1, v76 < 0)) {
        (*(SoftwareBreakpoint(1,0x1026077bc) as *mut *const ()))();
        return;
      }
      v29._0_16_ = *(&mut a2[6] as *mut [u8; 16]);
      v289 = SUB168(v29._0_16_,8);
      v288 = SUB164(v29._0_16_,4);
      v287 = SUB164(v29._0_16_,0);
      v284 = v107 as u32;
      v286 = ((v97 as u64) >> 0x20) as u32;
      v285 = v97 as u32;
      v44 = v78;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v36,&mut v44);
      if v36 != 0 {
        v135 = v298;
        v134 = v297;
        v136 = v299;
        v22._4_4_ = v301;
        v22._0_4_ = v300;
        v22._8_4_ = v302;
        v22._12_4_ = v303;
        v139 = SUB168(v22._0_16_,8);
        v138 = v301;
        v137 = v300;
        v53 = v36;
        if v97 != 0xffffffffffffffff as *mut u32 {
          v76 = *(&mut v97[2] as *mut i64);
          *(&mut v97[2] as *mut i64) = v76 + -1;
          LORelease();
          if v76 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,0x50,8);
          }
        }
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v44,&mut v53);
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v53);
        v76 = CONCAT44(v136,v135);
        if v76 != -1 {
          v75 = *((v76 + 8) as *mut i64);
          *((v76 + 8) as *mut i64) = v75 + -1;
          LORelease();
          if v75 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,0x50,8);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v88 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
        v96 = a2;
        v102 = v82;
        if v88 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102608504 */ panic!("kuna: unstructured goto to label_102608504");
        }
        v17._4_4_ = v284;
        v17._0_4_ = v44;
        v17._8_4_ = v285;
        v17._12_4_ = v286;
        v20._4_4_ = v288;
        v20._0_4_ = v287;
        v20._8_8_ = v289;
        *v88 = v17._0_16_;
        v88[1] = v20._0_16_;
        if v85 != core::ptr::null_mut__ {
          if *v84 as *mut *const () != core::ptr::null_mut__ {
            (*(*v84 as *mut *const ()))(v85);
          }
          if v84[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v85,v84[1],v84[2]);
          }
        }
        memcpy(&mut v36,v25,0x610);
        v320 = v269;
        v321 = v270;
        v331 = v262;
        v332 = v263;
        v333 = v264;
        v334 = v265;
        v335 = v266;
        v337 = ((v267 as u64) >> 0x20) as u32;
        v336 = v267 as u32;
        v325 = v256._0_8_;
        v326 = v256._8_8_;
        v327 = v257;
        v328 = v258;
        v11._0_16_ = v259._0_16_;
        v329 = v260;
        v330 = v261;
        v14._4_4_ = v248;
        v14._0_4_ = v43;
        v14._8_4_ = v249;
        v14._12_4_ = v250;
        v10._4_4_ = v252;
        v10._0_4_ = v251;
        v10._8_4_ = v253;
        v10._12_4_ = v254;
        v318 = v98;
        v319 = 0x109634b00 as *mut u32;
        v322 = v88;
        v323 = 0x109636d28 as *mut u64;
        v339 = ((v268 as u64) >> 0x20) as u32;
        v338 = v268 as u32;
        v324._0_16_ = v255._0_16_;
        __RNvXs1f_NtNtNtCsEUXNfmgVVH_2ui10components6button11button_likeNtB6_10ButtonLikeNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v44,&mut v36,0x109636d58);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v71,&mut v44);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v35,v71);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v45,&mut v35);
        memcpy(v70,&mut v45,0x530);
        /* kuna: unstructured goto to label_10260844c */ panic!("kuna: unstructured goto to label_10260844c");
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextinternal_nodes_are_nonemptynon_root_leaves_are_nonempty_,0x34,0x10964c678);
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e3286e,0x2a,0x10962ffc0);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e32898,0x2c,0x10962ffc0);
}