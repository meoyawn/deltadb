// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103573504
// Symbol: __RNvNtCsdNV5Aq88hmr_5agent8response6stream
// Demangled: agent::response::stream

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent8response6stream(mut a0: *mut i64, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut i64) -> [u8; 16]
{
  let mut v1: *mut i64; // x28
  let mut v2: u16; // w26
  let mut v3: [u8; 5]; // tmpd1
  let mut v4: [u8; 6]; // d29 | d5 | tmpd1
  let mut v5: [u8; 6]; // d8 | tmpd1
  let mut v6: [u8; 3]; // s11
  let mut v7: [u8; 6]; // d12 | tmpd1
  let mut v8: [u8; 6]; // d11 | tmpd1
  let mut v9: [u8; 6]; // d15 | tmpd1
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x5a0 | stack - 0x5a8 | stack - 0xa80
  let mut v11: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x368
  let mut v12: [u8; 16]; // q0 | q2 | stack - 0x190 | stack - 0xab0
  let mut v13: [u8; 16]; // q0 | q1 | stack - 0x190 | stack - 0xa60
  let mut v14: *mut *const (); // pc
  let mut v15: [u8; 312]; // stack - 0x978
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0x340 | stack - 0x758 | stack - 0x760 | stack - 0x840 | stack - 0x9a0 | stack - 0xa80 | x10 | x22 | x8
  let mut v17: u64; // d0 | stack - 0x190 | stack - 0x9a0
  let mut v18: i64; // stack - 0x590 | x0 | x25
  let mut v19: *mut i64; // stack - 0x588 | x9
  let mut v20: u64; // stack - 0x5a8
  let mut v21: [u8; 17]; // stack - 0xb1
  let mut v22: [u8; 312]; // stack - 0x578
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x840 | x8
  let mut v24: *mut i64; // stack - 0xa50 | stack - 0xa88 | x0 | x10 | x8 | x9
  let mut v25: i64; // x0 | x1 | x15 | x19
  let mut v26: *mut (); // x0 | x21
  let mut v27: *mut u64; // x0
  let mut v28: *mut [u8; 16]; // x0 | x19
  let mut v29: *mut [u8; 16]; // x0 | x19
  let mut v30: [u8; 16]; // x1:x0 | x20
  let mut v31: i64; // q2 | stack - 0xab8 | x0 | x16 | x2 | x5 | x9
  let mut v32: *mut u64; // x1 | x3
  let mut v33: *mut u8; // x1 | x3 | x4 | x6
  let mut v34: *mut u8; // tmp_ldxn | x1 | x3 | x4 | x6
  let mut v35: u64; // x0 | x2 | x4 | x8
  let mut v36: u64; // x2 | x4
  let mut v37: i64; // d0 | d1 | d2 | stack - 0xac0 | tmp_ldxn | x17 | x6 | x8
  let mut v38: u64; // x10 | x2 | x4 | x5 | x7 | x9
  let mut v39: *mut i64; // x23 | x8
  let mut v40: i64; // stack - 0x590 | x17 | x25 | x8 | x9
  let mut v41: i64; // x1 | x19 | x22 | x27
  let mut v42: *mut i64; // x20
  let mut v43: u64; // q0 | stack - 0x758 | stack - 0xa80 | x1 | x10 | x20 | x22
  let mut v44: i64; // stack - 0x160 | stack - 0x658 | stack - 0x730 | stack - 0xa68 | x21 | x8 | x9
  let mut v45: i64; // stack - 0x168 | stack - 0x660 | stack - 0x738 | stack - 0xaa0 | tmp_ldxn | x14 | x20 | x23 | x8
  let mut v46: i64; // d0 | d1 | d2 | d3 | q1 | tmp_ldxn | x4 | x6 | x8
  let mut v47: i64; // d2 | q2 | q3 | x0 | x2 | x3 | x5
  let mut v48: i64; // d3 | d4 | q1 | q2
  let mut v49: i64; // d2 | d3 | q3 | q4
  let mut v50: i64; // d4 | d5 | q2 | q3
  let mut v51: i64; // d3 | d4 | q4 | q5
  let mut v52: i64; // d5 | d6 | q3 | q4
  let mut v53: i64; // d4 | q5 | q6
  let mut v54: i64; // d6 | d7 | q4
  let mut v55: i64; // q6 | q7
  let mut v56: i64; // d16 | d7
  let mut v57: i64; // q16 | q7
  let mut v58: i64; // d16 | d17
  let mut v59: i64; // q16 | q17
  let mut v60: i64; // d17 | d18
  let mut v61: i64; // q17 | q18
  let mut v62: i64; // d18 | d19
  let mut v63: i64; // q18 | q19
  let mut v64: i64; // d19 | d20
  let mut v65: i64; // q19 | q20
  let mut v66: i64; // d20 | d21
  let mut v67: i64; // q20 | q21
  let mut v68: i64; // d21 | d22
  let mut v69: i64; // q21 | q22
  let mut v70: i64; // d22 | d23
  let mut v71: i64; // q22 | q23
  let mut v72: i64; // d23 | d24
  let mut v73: i64; // q23 | q24
  let mut v74: i64; // d24 | d25 | stack - 0xa60
  let mut v75: i64; // d25 | stack - 0xa60
  let mut v76: i64; // q24 | q25 | stack - 0xa58
  let mut v77: i64; // q25 | stack - 0xa58
  let mut v78: u64; // d0 | stack - 0xa80
  let mut v79: u64; // q0 | stack - 0xa78
  let mut v80: *mut (); // stack - 0xa48 | stack - 0xa98 | x1 | x8 | x9
  let mut v81: u64; // d0 | stack - 0xa40
  let mut v82: u64; // q0 | stack - 0xa38
  let mut v83: u64; // d1 | stack - 0xa30
  let mut v84: u64; // q1 | stack - 0xa28
  let mut v85: *mut *mut i64; // d0 | stack - 0xa20
  let mut v86: *mut u64; // q0 | stack - 0xa18
  let mut v87: u64; // d1 | stack - 0xa10
  let mut v88: u64; // q1 | stack - 0xa08
  let mut v89: u64; // d0 | stack - 0xa00
  let mut v90: u64; // q0 | stack - 0x9f8
  let mut v91: u64; // d1 | stack - 0x9f0
  let mut v92: u64; // q1 | stack - 0x9e8
  let mut v93: u64; // d0 | stack - 0x9e0
  let mut v94: u64; // q0 | stack - 0x9d8
  let mut v95: u64; // d1 | stack - 0x9d0
  let mut v96: u64; // q1 | stack - 0x9c8
  let mut v97: u64; // d0 | stack - 0x9c0
  let mut v98: u64; // q0 | stack - 0x9b8
  let mut v99: u64; // d1 | stack - 0x9b0
  let mut v100: u64; // q1 | stack - 0x9a8
  let mut v101: u64; // d0 | stack - 0x760 | stack - 0x9a0
  let mut v102: *mut u8; // q0 | stack - 0x758 | stack - 0x998
  let mut v103: u64; // d1 | stack - 0x180 | stack - 0x750 | stack - 0x990
  let mut v104: u64; // q1 | stack - 0x178 | stack - 0x748 | stack - 0x988
  let mut v105: *mut u8; // stack - 0x980 | x10 | x8
  let mut v106: [u8; 16]; // d1 | q1 | stack - 0x830
  let mut v107: *mut u8; // d0 | stack - 0x820
  let mut v108: i64; // q0 | stack - 0x818
  let mut v109: i64; // d1 | stack - 0x810
  let mut v110: u64; // q1 | stack - 0x808
  let mut v111: u64; // d0 | stack - 0x800
  let mut v112: u64; // q0 | stack - 0x7f8
  let mut v113: u64; // d1 | stack - 0x7f0
  let mut v114: *mut *mut i64; // q1 | stack - 0x7e8
  let mut v115: *mut u64; // d0 | stack - 0x7e0
  let mut v116: u64; // q0 | stack - 0x7d8
  let mut v117: u64; // d1 | stack - 0x7d0
  let mut v118: u64; // q1 | stack - 0x7c8
  let mut v119: u64; // d0 | stack - 0x7c0
  let mut v120: u64; // q0 | stack - 0x7b8
  let mut v121: u64; // d1 | stack - 0x7b0
  let mut v122: u64; // q1 | stack - 0x7a8
  let mut v123: u64; // d0 | stack - 0x7a0
  let mut v124: u64; // q0 | stack - 0x798
  let mut v125: u64; // d1 | stack - 0x790
  let mut v126: u64; // q1 | stack - 0x788
  let mut v127: u64; // d0 | stack - 0x780
  let mut v128: u64; // q0 | stack - 0x778
  let mut v129: u64; // stack - 0x770 | x8
  let mut v130: [u8; 16]; // d1 | q1 | stack - 0x328 | stack - 0x330 | stack - 0x748 | stack - 0x750 | stack - 0x828 | stack - 0x830 | stack - 0x988 | stack - 0x990
  let mut v131: *mut u8; // d0 | stack - 0x320 | stack - 0x740 | stack - 0x820 | stack - 0x980 | x10
  let mut v132: i64; // q0 | stack - 0x168 | stack - 0x318 | stack - 0x738 | stack - 0x818 | x14 | x20 | x8
  let mut v133: i64; // d1 | stack - 0x160 | stack - 0x310 | stack - 0x730 | stack - 0x810 | stack - 0xa68 | stack - 0xa80 | x20 | x21
  let mut v134: [u8; 16]; // d0 | q0 | q1 | stack - 0x300 | stack - 0x308 | stack - 0x720 | stack - 0x728 | stack - 0x800 | stack - 0x808 | stack - 0xa38 | stack - 0xa40
  let mut v135: [u8; 16]; // d1 | q0 | q1 | stack - 0x2f0 | stack - 0x2f8 | stack - 0x710 | stack - 0x718 | stack - 0x7f0 | stack - 0x7f8 | stack - 0xa28 | stack - 0xa30
  let mut v136: *mut *mut i64; // d0 | q1 | stack - 0x2e8 | stack - 0x708 | stack - 0x7e8 | stack - 0xa20
  let mut v137: *mut u64; // d0 | q0 | stack - 0x2e0 | stack - 0x700 | stack - 0x7e0 | stack - 0xa18
  let mut v138: u64; // d1 | q0 | stack - 0x2d8 | stack - 0x6f8 | stack - 0x7d8 | stack - 0xa10
  let mut v139: u64; // d1 | q1 | stack - 0x2d0 | stack - 0x6f0 | stack - 0x7d0 | stack - 0xa08
  let mut v140: u64; // d0 | q1 | stack - 0x2c8 | stack - 0x6e8 | stack - 0x7c8 | stack - 0xa00
  let mut v141: u64; // d0 | q0 | stack - 0x2c0 | stack - 0x6e0 | stack - 0x7c0 | stack - 0x9f8
  let mut v142: u64; // d1 | q0 | stack - 0x2b8 | stack - 0x6d8 | stack - 0x7b8 | stack - 0x9f0
  let mut v143: u64; // d1 | q1 | stack - 0x2b0 | stack - 0x6d0 | stack - 0x7b0 | stack - 0x9e8
  let mut v144: u64; // d0 | q1 | stack - 0x2a8 | stack - 0x6c8 | stack - 0x7a8 | stack - 0x9e0
  let mut v145: u64; // d0 | q0 | stack - 0x2a0 | stack - 0x6c0 | stack - 0x7a0 | stack - 0x9d8
  let mut v146: u64; // d1 | q0 | stack - 0x298 | stack - 0x6b8 | stack - 0x798 | stack - 0x9d0
  let mut v147: u64; // d1 | q1 | stack - 0x290 | stack - 0x6b0 | stack - 0x790 | stack - 0x9c8
  let mut v148: u64; // d0 | q1 | stack - 0x288 | stack - 0x6a8 | stack - 0x788 | stack - 0x9c0
  let mut v149: u64; // d0 | q0 | stack - 0x280 | stack - 0x6a0 | stack - 0x780 | stack - 0x9b8
  let mut v150: u64; // d1 | q0 | stack - 0x278 | stack - 0x698 | stack - 0x778 | stack - 0x9b0
  let mut v151: u64; // q1 | stack - 0x270 | stack - 0x690 | stack - 0x770 | stack - 0x9a8 | x8
  let mut v152: u64; // d0 | stack - 0x688
  let mut v153: *mut u8; // q0 | stack - 0x680
  let mut v154: u64; // d1 | stack - 0x678
  let mut v155: u64; // q1 | stack - 0x670
  let mut v156: *mut u8; // stack - 0x668 | x9
  let mut v157: i64; // stack - 0x660 | x20
  let mut v158: i64; // stack - 0x658 | x21
  let mut v159: u64; // d0 | stack - 0x260 | stack - 0x650 | stack - 0xa40
  let mut v160: u64; // q0 | stack - 0x258 | stack - 0x648 | stack - 0xa38
  let mut v161: u64; // d1 | stack - 0x250 | stack - 0x640 | stack - 0xa30
  let mut v162: u64; // q1 | stack - 0x248 | stack - 0x638 | stack - 0xa28
  let mut v163: *mut *mut i64; // d0 | stack - 0x630
  let mut v164: *mut u64; // q0 | stack - 0x628
  let mut v165: u64; // d1 | stack - 0x620
  let mut v166: u64; // q1 | stack - 0x618
  let mut v167: u64; // d0 | stack - 0x610
  let mut v168: u64; // q0 | stack - 0x608
  let mut v169: u64; // d1 | stack - 0x600
  let mut v170: u64; // q1 | stack - 0x5f8
  let mut v171: u64; // d0 | stack - 0x5f0
  let mut v172: u64; // q0 | stack - 0x5e8
  let mut v173: u64; // d1 | stack - 0x5e0
  let mut v174: u64; // q1 | stack - 0x5d8
  let mut v175: u64; // d0 | stack - 0x5d0
  let mut v176: u64; // q0 | stack - 0x5c8
  let mut v177: u64; // d1 | stack - 0x5c0
  let mut v178: u64; // q1 | stack - 0x5b8
  let mut v179: u64; // stack - 0x5a0
  let mut v180: u64; // stack - 0x598 | x8
  let mut v181: *mut *const (); // stack - 0x580
  let mut v182: u64; // d0 | stack - 0x440 | stack - 0x760
  let mut v183: u64; // q0 | stack - 0x438 | stack - 0x758
  let mut v184: u64; // d1 | stack - 0x430 | stack - 0x750
  let mut v185: u64; // q1 | stack - 0x428 | stack - 0x748
  let mut v186: *mut u8; // d0 | stack - 0x420 | stack - 0x740
  let mut v187: i64; // q0 | stack - 0x418 | stack - 0x738
  let mut v188: i64; // d1 | stack - 0x410 | stack - 0x730
  let mut v189: u64; // q1 | stack - 0x408 | stack - 0x728
  let mut v190: u64; // d0 | stack - 0x400 | stack - 0x720
  let mut v191: u64; // q0 | stack - 0x3f8 | stack - 0x718
  let mut v192: u64; // d1 | stack - 0x3f0 | stack - 0x710
  let mut v193: *mut *mut i64; // q1 | stack - 0x3e8 | stack - 0x708
  let mut v194: *mut u64; // d0 | stack - 0x3e0 | stack - 0x700
  let mut v195: u64; // q0 | stack - 0x3d8 | stack - 0x6f8
  let mut v196: u64; // d1 | stack - 0x3d0 | stack - 0x6f0
  let mut v197: u64; // q1 | stack - 0x3c8 | stack - 0x6e8
  let mut v198: u64; // d0 | stack - 0x3c0 | stack - 0x6e0
  let mut v199: u64; // q0 | stack - 0x3b8 | stack - 0x6d8
  let mut v200: u64; // d1 | stack - 0x3b0 | stack - 0x6d0
  let mut v201: u64; // q1 | stack - 0x3a8 | stack - 0x6c8
  let mut v202: u64; // d0 | stack - 0x3a0 | stack - 0x6c0
  let mut v203: u64; // q0 | stack - 0x398 | stack - 0x6b8
  let mut v204: u64; // d1 | stack - 0x390 | stack - 0x6b0
  let mut v205: u64; // q1 | stack - 0x388 | stack - 0x6a8
  let mut v206: u64; // d0 | stack - 0x380 | stack - 0x6a0
  let mut v207: u64; // q0 | stack - 0x378 | stack - 0x698
  let mut v208: u64; // stack - 0x370 | stack - 0x690 | x8
  let mut v209: u64; // d1 | stack - 0x1b0 | stack - 0x358
  let mut v210: u64; // q1 | stack - 0x1a8 | stack - 0x350
  let mut v211: *mut u8; // stack - 0x1a0 | stack - 0x348 | x8
  let mut v212: i64; // d0 | stack - 0x340 | stack - 0x760 | stack - 0x840 | x8
  let mut v213: *mut u64; // stack - 0x338
  let mut v214: u64; // d1 | stack - 0x330 | stack - 0x750 | stack - 0x830
  let mut v215: u64; // q1 | stack - 0x328 | stack - 0x748 | stack - 0x828
  let mut v216: *mut u8; // d0 | stack - 0x320 | stack - 0x740 | stack - 0x820
  let mut v217: i64; // q0 | stack - 0x318 | stack - 0x738 | stack - 0x818 | x8
  let mut v218: i64; // d1 | stack - 0x310 | stack - 0x730 | stack - 0x810 | stack - 0xa80 | x20
  let mut v219: u64; // q1 | stack - 0x308 | stack - 0x728 | stack - 0x808
  let mut v220: u64; // d0 | stack - 0x300 | stack - 0x720 | stack - 0x800
  let mut v221: u64; // q0 | stack - 0x2f8 | stack - 0x718 | stack - 0x7f8
  let mut v222: u64; // d1 | stack - 0x2f0 | stack - 0x710 | stack - 0x7f0
  let mut v223: *mut *mut i64; // q1 | stack - 0x2e8 | stack - 0x708 | stack - 0x7e8
  let mut v224: *mut u64; // d0 | stack - 0x2e0 | stack - 0x700 | stack - 0x7e0
  let mut v225: u64; // q0 | stack - 0x2d8 | stack - 0x6f8 | stack - 0x7d8
  let mut v226: u64; // d1 | stack - 0x2d0 | stack - 0x6f0 | stack - 0x7d0
  let mut v227: u64; // q1 | stack - 0x2c8 | stack - 0x6e8 | stack - 0x7c8
  let mut v228: u64; // d0 | stack - 0x2c0 | stack - 0x6e0 | stack - 0x7c0
  let mut v229: u64; // q0 | stack - 0x2b8 | stack - 0x6d8 | stack - 0x7b8
  let mut v230: u64; // d1 | stack - 0x2b0 | stack - 0x6d0 | stack - 0x7b0
  let mut v231: u64; // q1 | stack - 0x2a8 | stack - 0x6c8 | stack - 0x7a8
  let mut v232: u64; // d0 | stack - 0x2a0 | stack - 0x6c0 | stack - 0x7a0
  let mut v233: u64; // q0 | stack - 0x298 | stack - 0x6b8 | stack - 0x798
  let mut v234: u64; // d1 | stack - 0x290 | stack - 0x6b0 | stack - 0x790
  let mut v235: u64; // q1 | stack - 0x288 | stack - 0x6a8 | stack - 0x788
  let mut v236: u64; // d0 | stack - 0x280 | stack - 0x6a0 | stack - 0x780
  let mut v237: u64; // q0 | stack - 0x278 | stack - 0x698 | stack - 0x778
  let mut v238: u64; // stack - 0x270 | stack - 0x690 | stack - 0x770 | x8
  let mut v239: u64; // d0 | stack - 0x260 | stack - 0x650 | stack - 0xa40
  let mut v240: u64; // q0 | stack - 0x258 | stack - 0x648 | stack - 0xa38
  let mut v241: u64; // d1 | stack - 0x250 | stack - 0x640 | stack - 0xa30
  let mut v242: u64; // q1 | stack - 0x248 | stack - 0x638 | stack - 0xa28
  let mut v243: *mut *mut i64; // d0 | stack - 0x240 | stack - 0x630 | stack - 0xa20
  let mut v244: *mut u64; // q0 | stack - 0x238 | stack - 0x628 | stack - 0xa18
  let mut v245: u64; // d1 | stack - 0x230 | stack - 0x620 | stack - 0xa10
  let mut v246: u64; // q1 | stack - 0x228 | stack - 0x618 | stack - 0xa08
  let mut v247: u64; // d0 | stack - 0x220 | stack - 0x610 | stack - 0xa00
  let mut v248: u64; // q0 | stack - 0x218 | stack - 0x608 | stack - 0x9f8
  let mut v249: u64; // d1 | stack - 0x210 | stack - 0x600 | stack - 0x9f0
  let mut v250: u64; // q1 | stack - 0x208 | stack - 0x5f8 | stack - 0x9e8
  let mut v251: u64; // d0 | stack - 0x200 | stack - 0x5f0 | stack - 0x9e0
  let mut v252: u64; // q0 | stack - 0x1f8 | stack - 0x5e8 | stack - 0x9d8
  let mut v253: u64; // d1 | stack - 0x1f0 | stack - 0x5e0 | stack - 0x9d0
  let mut v254: u64; // q1 | stack - 0x1e8 | stack - 0x5d8 | stack - 0x9c8
  let mut v255: u64; // d0 | stack - 0x1e0 | stack - 0x5d0 | stack - 0x9c0
  let mut v256: u64; // q0 | stack - 0x1d8 | stack - 0x5c8 | stack - 0x9b8
  let mut v257: u64; // d1 | stack - 0x1d0 | stack - 0x5c0 | stack - 0x9b0
  let mut v258: u64; // q1 | stack - 0x1c8 | stack - 0x5b8 | stack - 0x9a8
  let mut v259: u64; // d0 | stack - 0x1c0 | stack - 0x688 | stack - 0x9a0
  let mut v260: *mut u8; // q0 | stack - 0x1b8 | stack - 0x680 | stack - 0x998
  let mut v261: u64; // d1 | stack - 0x180 | stack - 0x1b0 | stack - 0x678 | stack - 0x990
  let mut v262: u64; // q1 | stack - 0x178 | stack - 0x1a8 | stack - 0x670 | stack - 0x988
  let mut v263: *mut u8; // stack - 0x1a0 | stack - 0x668 | stack - 0x980 | x8 | x9
  let mut v264: *mut u8; // q0 | stack - 0x188 | stack - 0x998
  let mut v265: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x106fe7060 | ram 0x106fe7068 | stack - 0x178 | stack - 0x180 | stack - 0x988 | stack - 0x990 | x8
  let mut v266: *mut u8; // d0 | stack - 0x170 | stack - 0x980 | x8
  let mut v267: i64; // d0 | q0 | ram 0x106fe70d0 | stack - 0x168 | stack - 0x738 | x14 | x20
  let mut v268: i64; // d0 | q0 | ram 0x106fe70d8 | stack - 0x160 | stack - 0x730 | stack - 0xa68 | x21
  let mut v269: [u8; 16]; // d0 | q0 | stack - 0x158 | stack - 0xa38 | stack - 0xa40
  let mut v270: [u8; 16]; // d0 | d1 | q1 | ram 0x107811cb8 | stack - 0x148 | stack - 0xa28 | stack - 0xa30
  let mut v271: *mut *mut i64; // d0 | q0 | stack - 0x138 | stack - 0xa20 | x9
  let mut v272: *mut u64; // d0 | q0 | stack - 0x130 | stack - 0xa18 | x8
  let mut v273: u64; // d1 | q0 | stack - 0x128 | stack - 0xa10
  let mut v274: u64; // d0 | q1 | stack - 0x120 | stack - 0xa08
  let mut v275: u64; // d0 | q0 | stack - 0x118 | stack - 0xa00
  let mut v276: u64; // d0 | q0 | stack - 0x110 | stack - 0x9f8
  let mut v277: u64; // d1 | q0 | stack - 0x108 | stack - 0x9f0
  let mut v278: u64; // d0 | q1 | stack - 0x100 | stack - 0x9e8
  let mut v279: u64; // d0 | q0 | stack - 0x9e0 | stack - 0xf8
  let mut v280: u64; // d0 | q0 | stack - 0x9d8 | stack - 0xf0
  let mut v281: u64; // d1 | q0 | stack - 0x9d0 | stack - 0xe8
  let mut v282: u64; // d0 | q1 | stack - 0x9c8 | stack - 0xe0
  let mut v283: u64; // d0 | q0 | stack - 0x9c0 | stack - 0xd8
  let mut v284: u64; // d0 | q0 | stack - 0x9b8 | stack - 0xd0
  let mut v285: u64; // d1 | q0 | stack - 0x9b0 | stack - 0xc8
  let mut v286: u64; // q1 | stack - 0x9a8 | stack - 0xc0 | x10
  
  v101 = *a2;
  v102 = a2[1] as *mut u8;
  v103 = a2[2];
  v104 = a2[3];
  v105 = a2[4] as *mut u8;
  v45 = a2[5];
  v44 = a2[6];
  v93 = a2[0x13];
  v94 = a2[0x14];
  v95 = a2[0x15];
  v96 = a2[0x16];
  v97 = a2[0x17];
  v98 = a2[0x18];
  v99 = a2[0x19];
  v100 = a2[0x1a];
  v85 = a2[0xb] as *mut *mut i64;
  v86 = a2[0xc] as *mut u64;
  v87 = a2[0xd];
  v88 = a2[0xe];
  v89 = a2[0xf];
  v90 = a2[0x10];
  v91 = a2[0x11];
  v92 = a2[0x12];
  v81 = a2[7];
  v82 = a2[8];
  v83 = a2[9];
  v84 = a2[10];
  v24 = a0;
  v80 = a1;
  memcpy(v15,&mut a2[0x1b],0x138);
  v41 = a2[0x42];
  v123 = a2[0x58];
  v124 = a2[0x59];
  v125 = a2[0x5a];
  v126 = a2[0x5b];
  v127 = a2[0x5c];
  v128 = a2[0x5d];
  v129 = a2[0x5e];
  v115 = a2[0x50] as *mut u64;
  v116 = a2[0x51];
  v117 = a2[0x52];
  v118 = a2[0x53];
  v119 = a2[0x54];
  v120 = a2[0x55];
  v121 = a2[0x56];
  v122 = a2[0x57];
  v107 = a2[0x48] as *mut u8;
  v108 = a2[0x49];
  v109 = a2[0x4a];
  v110 = a2[0x4b];
  v111 = a2[0x4c];
  v112 = a2[0x4d];
  v113 = a2[0x4e];
  v114 = a2[0x4f] as *mut *mut i64;
  v23._0_16_ = *(&mut a2[0x44] as *mut [u8; 16]);
  v106._0_16_ = *(&mut a2[0x46] as *mut [u8; 16]);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringyENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut a2[100]);
  if v41 != 0 { // branch-flip
    if v23._0_8_ != 2 { // branch-flip
      v232 = v123;
      v233 = v124;
      v234 = v125;
      v235 = v126;
      v236 = v127;
      v237 = v128;
      v238 = v129;
      v224 = v115;
      v225 = v116;
      v226 = v117;
      v227 = v118;
      v228 = v119;
      v229 = v120;
      v230 = v121;
      v231 = v122;
      v216 = v107;
      v217 = v108;
      v218 = v109;
      v219 = v110;
      v220 = v111;
      v221 = v112;
      v222 = v113;
      v223 = v114;
      v212 = v23._0_8_;
      v213 = v23._8_8_ as *mut u64;
      v214 = v106._0_8_;
      v215 = v106._8_8_;
      v259 = v101;
      v260 = v102;
      v261 = v103;
      v262 = v104;
      v263 = v105;
      v251 = v93;
      v252 = v94;
      v253 = v95;
      v254 = v96;
      v255 = v97;
      v256 = v98;
      v257 = v99;
      v258 = v100;
      v243 = v85;
      v244 = v86;
      v245 = v87;
      v246 = v88;
      v247 = v89;
      v248 = v90;
      v249 = v91;
      v250 = v92;
      v159 = v81;
      v160 = v82;
      v161 = v83;
      v162 = v84;
    }
    else {
      v17 = v101;
      v264 = v102;
      v265._8_8_ = v104;
      v265._0_8_ = v103;
      v279 = v93;
      v280 = v94;
      v281 = v95;
      v282 = v96;
      v283 = v97;
      v284 = v98;
      v285 = v99;
      v286 = v100;
      v271 = v85;
      v272 = v86;
      v273 = v87;
      v274 = v88;
      v275 = v89;
      v276 = v90;
      v277 = v91;
      v278 = v92;
      v269._8_8_ = v82;
      v269._0_8_ = v81;
      v270._8_8_ = v84;
      v270._0_8_ = v83;
      v266 = v105;
      v267 = v45;
      v268 = v44;
      __RNvNtCsdNV5Aq88hmr_5agent8response28split_request_for_compaction(v16,&mut v17);
      v43 = v16._8_8_;
      if v16._0_8_ == 2 {
        if *((v16._8_8_ + 0x30) as *mut i64) != 0 { // branch-flip
          v44 = 0;
          v45 = 0;
          loop {
            v41 = *((v16._8_8_ + 0x28) as *mut i64) + v44 * 0x28;
            v40 = *((v41 + 0x10) as *mut i64);
            if v40 != 0 {
              v25 = 0;
              loop {
                v32 = (*((v41 + 8) as *mut i64) + v25 * 0xa0) as *mut u64;
                v35 = *v32 ^ 0x8000000000000000;
                if 0 <= (*v32 as i64) {
                  v35 = 4;
                }
                v37 = 0;
                if 1 << (v35 & 0x3f) & 0x57 == 0 {
                  if v35 != 3 { // branch-flip
                    v35 = v32[3];
                    if v35 != 0 { // branch-flip
                      v33 = v32[2] as *mut u8;
                      if 8 <= v35 { // branch-flip
                        if 0x20 <= v35 { // branch-flip
                          v74 = 0;
                          v76 = 0;
                          v37 = 0;
                          v31 = 0;
                          v36 = v35 & 0xffffffffffffffe0;
                          v46 = 0;
                          v47 = 0;
                          v48 = 0;
                          v49 = 0;
                          v38 = v35 & 0xffffffffffffffe0;
                          v58 = 0;
                          v59 = 0;
                          v50 = 0;
                          v51 = 0;
                          v54 = 0;
                          v55 = 0;
                          v52 = 0;
                          v53 = 0;
                          v62 = 0;
                          v63 = 0;
                          v56 = 0;
                          v57 = 0;
                          v64 = 0;
                          v65 = 0;
                          v70 = 0;
                          v71 = 0;
                          v60 = 0;
                          v61 = 0;
                          v68 = 0;
                          v69 = 0;
                          v66 = 0;
                          v67 = 0;
                          v72 = 0;
                          v73 = 0;
                          v34 = v33;
                          loop {
                            v4 = CONCAT14(!-(v34[0x18] == 0xff),CONCAT12(!-(v34[0x18] == 0xff),(!-(*v34 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                            v5 = CONCAT14(!-(v34[0xd8] == 0xff),CONCAT12(!-(v34[0xd8] == 0xff),(!-(v34[0xc0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                            v6 = CONCAT12(!-(v34[0x198] == 0xff),CONCAT11(!-(v34[0x198] == 0xff),!-(v34[0x180] == 0xff))) & 0xff00ff;
                            v7 = CONCAT14((v6 >> 0x10) as u8,v6 as u32) as [u8; 6] & 0xffff0000ffff;
                            v8 = CONCAT14(!-(v34[0x1f8] == 0xff),CONCAT12(!-(v34[0x1f8] == 0xff),(!-(v34[0x1e0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                            v9 = CONCAT14(!-(v34[600] == 0xff),CONCAT12(!-(v34[600] == 0xff),(!-(v34[0x240] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                            v3 = CONCAT14(!-(v34[0x2b8] == 0xff),CONCAT12(!-(v34[0x2b8] == 0xff),(!-(v34[0x2a0] == 0xff) as u8) as u16) as u32) & 0xff0000ffff;
                            v62 += (!-(v34[0x150] == 0xff) & 1) as u64;
                            v63 += (!-(v34[0x168] == 0xff) & 1) as u64;
                            v52 += (!-(v34[0x120] == 0xff) & 1) as u64;
                            v53 += (!-(v34[0x138] == 0xff) & 1) as u64;
                            v54 += (!-(v34[0xf0] == 0xff) & 1) as u64;
                            v55 += (!-(v34[0x108] == 0xff) & 1) as u64;
                            v58 += (!-(v34[0x90] == 0xff) & 1) as u64;
                            v59 += (!-(v34[0xa8] == 0xff) & 1) as u64;
                            v50 += (v5 as u8 & 1) as u64;
                            v51 += ((v5 >> 0x20) as u8 & 1) as u64;
                            v48 += (!-(v34[0x60] == 0xff) & 1) as u64;
                            v49 += (!-(v34[0x78] == 0xff) & 1) as u64;
                            v46 += (!-(v34[0x30] == 0xff) & 1) as u64;
                            v47 += (!-(v34[0x48] == 0xff) & 1) as u64;
                            v37 += (v4 as u8 & 1) as u64;
                            v31 += ((v4 >> 0x20) as u8 & 1) as u64;
                            v72 += (!-(v34[0x2d0] == 0xff) & 1) as u64;
                            v73 += (!-(v34[0x2e8] == 0xff) & 1) as u64;
                            v66 += (v3 as u8 & 1) as u64;
                            v67 += ((v3 >> 0x20) as u8 & 1) as u64;
                            v68 += (!-(v34[0x270] == 0xff) & 1) as u64;
                            v69 += (!-(v34[0x288] == 0xff) & 1) as u64;
                            v70 += (!-(v34[0x210] == 0xff) & 1) as u64;
                            v71 += (!-(v34[0x228] == 0xff) & 1) as u64;
                            v60 += (v9 as u8 & 1) as u64;
                            v61 += ((v9 >> 0x20) as u8 & 1) as u64;
                            v64 += (v8 as u8 & 1) as u64;
                            v65 += ((v8 >> 0x20) as u8 & 1) as u64;
                            v74 += (!-(v34[0x1b0] == 0xff) & 1) as u64;
                            v76 += (!-(v34[0x1c8] == 0xff) & 1) as u64;
                            v56 += (v7 as u8 & 1) as u64;
                            v57 += ((v7 >> 0x20) as u8 & 1) as u64;
                            v34 = &mut v34[0x300];
                            v38 -= 0x20;
                            if !(v38 != 0) {
                              break;
                            }
                          }
                          v37 = v56 + v37 + v60 + v50 + v64 + v48 + v66 + v52 + v74 + v46 + v68 + v54 + v70 + v58 + v72 + v62 + v57 + v31 + v61 + v51 + v65 + v49 + v67 + v53 + v76 + v47 + v69 + v55 + v71 + v59 + v73 + v63;
                          if v35 == v36 {
                            /* kuna: unstructured goto to label_1035736e0 */ panic!("kuna: unstructured goto to label_1035736e0");
                          }
                          v38 = v36;
                          if v35 & 0x18 == 0 {
                            /* kuna: unstructured goto to label_103573af8 */ panic!("kuna: unstructured goto to label_103573af8");
                          }
                        }
                        else {
                          v37 = 0;
                          v38 = 0;
                        }
                        v36 = v35 & 0xfffffffffffffff8;
                        v46 = 0;
                        v47 = 0;
                        v48 = 0;
                        v31 = v38 - v36;
                        v34 = &mut v33[v38 * 0x18 + 0x60];
                        v49 = 0;
                        v50 = 0;
                        v51 = 0;
                        v52 = 0;
                        loop {
                          v4 = CONCAT14(!-(v34[-0x48] == 0xff),CONCAT12(!-(v34[-0x48] == 0xff),(!-(v34[-0x60] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                          v51 += (!-(v34[0x30] == 0xff) & 1) as u64;
                          v52 += (!-(v34[0x48] == 0xff) & 1) as u64;
                          v47 += (!-(*v34 == 0xff) & 1) as u64;
                          v48 += (!-(v34[0x18] == 0xff) & 1) as u64;
                          v49 += (!-(v34[-0x30] == 0xff) & 1) as u64;
                          v50 += (!-(v34[-0x18] == 0xff) & 1) as u64;
                          v37 += (v4 as u8 & 1) as u64;
                          v46 += ((v4 >> 0x20) as u8 & 1) as u64;
                          v34 = &mut v34[0xc0];
                          v31 += 8;
                          if !(v31 != 0) {
                            break;
                          }
                        }
                        v37 = v37 + v47 + v49 + v51 + v46 + v48 + v50 + v52;
                        if v35 == v36 {
                          /* kuna: unstructured goto to label_1035736e0 */ panic!("kuna: unstructured goto to label_1035736e0");
                        }
                      }
                      else {
                        v36 = 0;
                        v37 = 0;
                      }
// label_103573af8:
                      v31 = v35 - v36;
                      v33 = &mut v33[v36 * 0x18];
                      loop {
                        v34 = &mut v33[0x18];
                        if *v33 != 0xff {
                          v37 += 1;
                        }
                        v31 -= 1;
                        v33 = v34;
                        if !(v31 != 0) {
                          break;
                        }
                      }
                    }
                    else {
                      v37 = 0;
                    }
                  }
                  else {
                    v37 = 1;
                  }
                }
// label_1035736e0:
                v45 = v37 + v45;
                v25 += 1;
                if !(v25 != v40) {
                  break;
                }
              }
            }
            v44 += 1;
            if !(v44 != *((v16._8_8_ + 0x30) as *mut i64)) {
              break;
            }
          }
        }
        else {
          v45 = 0;
        }
        __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel13provider_name(&mut v20,v15);
        v280 = *((v43 + 0xa0) as *mut u64);
        v281 = *((v43 + 0xa8) as *mut u64);
        v282 = *((v43 + 0xb0) as *mut u64);
        v283 = *((v43 + 0xb8) as *mut u64);
        v284 = *((v43 + 0xc0) as *mut u64);
        v285 = *((v43 + 200) as *mut u64);
        v286 = *((v43 + 0xd0) as *mut u64);
        v272 = *((v43 + 0x60) as *mut *mut u64);
        v273 = *((v43 + 0x68) as *mut u64);
        v274 = *((v43 + 0x70) as *mut u64);
        v275 = *((v43 + 0x78) as *mut u64);
        v276 = *((v43 + 0x80) as *mut u64);
        v277 = *((v43 + 0x88) as *mut u64);
        v278 = *((v43 + 0x90) as *mut u64);
        v279 = *((v43 + 0x98) as *mut u64);
        v266 = *((v43 + 0x20) as *mut *mut u8);
        v267 = *((v43 + 0x28) as *mut i64);
        v268 = *((v43 + 0x30) as *mut i64);
        v269._0_16_ = *((v43 + 0x38) as *mut [u8; 16]);
        v270._0_16_ = *((v43 + 0x48) as *mut [u8; 16]);
        v271 = *((v43 + 0x58) as *mut *mut *mut i64);
        v17 = *(v43 as *mut u64);
        v264 = *((v43 + 8) as *mut *mut u8);
        v265._0_16_ = *((v43 + 0x10) as *mut [u8; 16]);
        v30._0_16_ = (**((a1 as i64 + 0x18) as *mut *mut *const ()))(a0 as i64 + (*((a1 as i64 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v15,&mut v17,a3);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
        if v29 != core::ptr::null_mut__ {
          v10._8_8_ = v179;
          v10._0_8_ = v20;
          *v29 = v10._0_16_;
          *(v29[1] as *mut u64) = v180;
          *(&mut v29[1][8] as *mut i64) = SUB168(v30._0_16_,0);
          *(v29[2] as *mut i64) = SUB168(v30._0_16_,8);
          *(&mut v29[2][8] as *mut i64) = v45;
          v29[4][0] = 0;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,0xd8,8);
          v43 = 0x1096ec620;
          /* kuna: unstructured goto to label_103574b60 */ panic!("kuna: unstructured goto to label_103574b60");
        }
        /* kuna: unstructured goto to label_103574bcc */ panic!("kuna: unstructured goto to label_103574bcc");
      }
      v238 = v151;
      v232 = v145;
      v233 = v146;
      v234 = v147;
      v235 = v148;
      v236 = v149;
      v237 = v150;
      v224 = v137;
      v225 = v138;
      v226 = v139;
      v227 = v140;
      v228 = v141;
      v229 = v142;
      v230 = v143;
      v231 = v144;
      v216 = v131;
      v217 = v132;
      v218 = v133;
      v219 = v134._0_8_;
      v220 = v134._8_8_;
      v221 = v135._0_8_;
      v222 = v135._8_8_;
      v223 = v136;
      v212 = v16._0_8_;
      v213 = v16._8_8_ as *mut u64;
      v214 = v130._0_8_;
      v215 = v130._8_8_;
      v259 = v152;
      v260 = v153;
      v261 = v154;
      v262 = v155;
      v263 = v156;
      v251 = v171;
      v252 = v172;
      v253 = v173;
      v254 = v174;
      v255 = v175;
      v256 = v176;
      v257 = v177;
      v258 = v178;
      v243 = v163;
      v244 = v164;
      v245 = v165;
      v246 = v166;
      v247 = v167;
      v248 = v168;
      v249 = v169;
      v250 = v170;
      v45 = v157;
      v44 = v158;
    }
    v145 = v232;
    v146 = v233;
    v147 = v234;
    v148 = v235;
    v149 = v236;
    v150 = v237;
    v151 = v238;
    v137 = v224;
    v138 = v225;
    v139 = v226;
    v140 = v227;
    v141 = v228;
    v142 = v229;
    v143 = v230;
    v144 = v231;
    v131 = v216;
    v132 = v217;
    v133 = v218;
    v134._8_8_ = v220;
    v134._0_8_ = v219;
    v135._8_8_ = v222;
    v135._0_8_ = v221;
    v136 = v223;
    v16._8_8_ = v213 as u64;
    v16._0_8_ = v212;
    v130._8_8_ = v215;
    v130._0_8_ = v214;
    if v218 != 0 { // branch-flip
      v40 = 0;
      v41 = 0;
      loop {
        v25 = v217 + v40 * 0x28;
        v37 = *((v25 + 0x10) as *mut i64);
        if v37 != 0 {
          v31 = 0;
          loop {
            v32 = (*((v25 + 8) as *mut i64) + v31 * 0xa0) as *mut u64;
            v35 = *v32 ^ 0x8000000000000000;
            if 0 <= (*v32 as i64) {
              v35 = 4;
            }
            v46 = 0;
            if 1 << (v35 & 0x3f) & 0x57 == 0 {
              if v35 != 3 { // branch-flip
                v35 = v32[3];
                if v35 != 0 { // branch-flip
                  v33 = v32[2] as *mut u8;
                  if 8 <= v35 { // branch-flip
                    if 0x20 <= v35 { // branch-flip
                      v75 = 0;
                      v77 = 0;
                      v46 = 0;
                      v47 = 0;
                      v36 = v35 & 0xffffffffffffffe0;
                      v48 = 0;
                      v49 = 0;
                      v50 = 0;
                      v51 = 0;
                      v38 = v35 & 0xffffffffffffffe0;
                      v60 = 0;
                      v61 = 0;
                      v52 = 0;
                      v53 = 0;
                      v56 = 0;
                      v57 = 0;
                      v54 = 0;
                      v55 = 0;
                      v64 = 0;
                      v65 = 0;
                      v58 = 0;
                      v59 = 0;
                      v66 = 0;
                      v67 = 0;
                      v72 = 0;
                      v73 = 0;
                      v62 = 0;
                      v63 = 0;
                      v70 = 0;
                      v71 = 0;
                      v68 = 0;
                      v69 = 0;
                      v74 = 0;
                      v76 = 0;
                      v34 = v33;
                      loop {
                        v4 = CONCAT14(!-(v34[0x18] == 0xff),CONCAT12(!-(v34[0x18] == 0xff),(!-(*v34 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v5 = CONCAT14(!-(v34[0xd8] == 0xff),CONCAT12(!-(v34[0xd8] == 0xff),(!-(v34[0xc0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v6 = CONCAT12(!-(v34[0x198] == 0xff),CONCAT11(!-(v34[0x198] == 0xff),!-(v34[0x180] == 0xff))) & 0xff00ff;
                        v7 = CONCAT14((v6 >> 0x10) as u8,v6 as u32) as [u8; 6] & 0xffff0000ffff;
                        v8 = CONCAT14(!-(v34[0x1f8] == 0xff),CONCAT12(!-(v34[0x1f8] == 0xff),(!-(v34[0x1e0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v9 = CONCAT14(!-(v34[600] == 0xff),CONCAT12(!-(v34[600] == 0xff),(!-(v34[0x240] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v3 = CONCAT14(!-(v34[0x2b8] == 0xff),CONCAT12(!-(v34[0x2b8] == 0xff),(!-(v34[0x2a0] == 0xff) as u8) as u16) as u32) & 0xff0000ffff;
                        v64 += (!-(v34[0x150] == 0xff) & 1) as u64;
                        v65 += (!-(v34[0x168] == 0xff) & 1) as u64;
                        v54 += (!-(v34[0x120] == 0xff) & 1) as u64;
                        v55 += (!-(v34[0x138] == 0xff) & 1) as u64;
                        v56 += (!-(v34[0xf0] == 0xff) & 1) as u64;
                        v57 += (!-(v34[0x108] == 0xff) & 1) as u64;
                        v60 += (!-(v34[0x90] == 0xff) & 1) as u64;
                        v61 += (!-(v34[0xa8] == 0xff) & 1) as u64;
                        v52 += (v5 as u8 & 1) as u64;
                        v53 += ((v5 >> 0x20) as u8 & 1) as u64;
                        v50 += (!-(v34[0x60] == 0xff) & 1) as u64;
                        v51 += (!-(v34[0x78] == 0xff) & 1) as u64;
                        v48 += (!-(v34[0x30] == 0xff) & 1) as u64;
                        v49 += (!-(v34[0x48] == 0xff) & 1) as u64;
                        v46 += (v4 as u8 & 1) as u64;
                        v47 += ((v4 >> 0x20) as u8 & 1) as u64;
                        v74 += (!-(v34[0x2d0] == 0xff) & 1) as u64;
                        v76 += (!-(v34[0x2e8] == 0xff) & 1) as u64;
                        v68 += (v3 as u8 & 1) as u64;
                        v69 += ((v3 >> 0x20) as u8 & 1) as u64;
                        v70 += (!-(v34[0x270] == 0xff) & 1) as u64;
                        v71 += (!-(v34[0x288] == 0xff) & 1) as u64;
                        v72 += (!-(v34[0x210] == 0xff) & 1) as u64;
                        v73 += (!-(v34[0x228] == 0xff) & 1) as u64;
                        v62 += (v9 as u8 & 1) as u64;
                        v63 += ((v9 >> 0x20) as u8 & 1) as u64;
                        v66 += (v8 as u8 & 1) as u64;
                        v67 += ((v8 >> 0x20) as u8 & 1) as u64;
                        v75 += (!-(v34[0x1b0] == 0xff) & 1) as u64;
                        v77 += (!-(v34[0x1c8] == 0xff) & 1) as u64;
                        v58 += (v7 as u8 & 1) as u64;
                        v59 += ((v7 >> 0x20) as u8 & 1) as u64;
                        v34 = &mut v34[0x300];
                        v38 -= 0x20;
                        if !(v38 != 0) {
                          break;
                        }
                      }
                      v46 = v58 + v46 + v62 + v52 + v66 + v50 + v68 + v54 + v75 + v48 + v70 + v56 + v72 + v60 + v74 + v64 + v59 + v47 + v63 + v53 + v67 + v51 + v69 + v55 + v77 + v49 + v71 + v57 + v73 + v61 + v76 + v65;
                      if v35 == v36 {
                        /* kuna: unstructured goto to label_1035741e8 */ panic!("kuna: unstructured goto to label_1035741e8");
                      }
                      v38 = v36;
                      if v35 & 0x18 == 0 {
                        /* kuna: unstructured goto to label_103574600 */ panic!("kuna: unstructured goto to label_103574600");
                      }
                    }
                    else {
                      v46 = 0;
                      v38 = 0;
                    }
                    v36 = v35 & 0xfffffffffffffff8;
                    v48 = 0;
                    v49 = 0;
                    v50 = 0;
                    v47 = v38 - v36;
                    v34 = &mut v33[v38 * 0x18 + 0x60];
                    v51 = 0;
                    v52 = 0;
                    v53 = 0;
                    v54 = 0;
                    loop {
                      v4 = CONCAT14(!-(v34[-0x48] == 0xff),CONCAT12(!-(v34[-0x48] == 0xff),(!-(v34[-0x60] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                      v53 += (!-(v34[0x30] == 0xff) & 1) as u64;
                      v54 += (!-(v34[0x48] == 0xff) & 1) as u64;
                      v49 += (!-(*v34 == 0xff) & 1) as u64;
                      v50 += (!-(v34[0x18] == 0xff) & 1) as u64;
                      v51 += (!-(v34[-0x30] == 0xff) & 1) as u64;
                      v52 += (!-(v34[-0x18] == 0xff) & 1) as u64;
                      v46 += (v4 as u8 & 1) as u64;
                      v48 += ((v4 >> 0x20) as u8 & 1) as u64;
                      v34 = &mut v34[0xc0];
                      v47 += 8;
                      if !(v47 != 0) {
                        break;
                      }
                    }
                    v46 = v46 + v49 + v51 + v53 + v48 + v50 + v52 + v54;
                    if v35 == v36 {
                      /* kuna: unstructured goto to label_1035741e8 */ panic!("kuna: unstructured goto to label_1035741e8");
                    }
                  }
                  else {
                    v36 = 0;
                    v46 = 0;
                  }
// label_103574600:
                  v47 = v35 - v36;
                  v33 = &mut v33[v36 * 0x18];
                  loop {
                    v34 = &mut v33[0x18];
                    if *v33 != 0xff {
                      v46 += 1;
                    }
                    v47 -= 1;
                    v33 = v34;
                    if !(v47 != 0) {
                      break;
                    }
                  }
                }
                else {
                  v46 = 0;
                }
              }
              else {
                v46 = 1;
              }
            }
// label_1035741e8:
            v41 = v46 + v41;
            v31 += 1;
            if !(v31 != v37) {
              break;
            }
          }
        }
        v40 += 1;
        if !(v40 != v218) {
          break;
        }
      }
    }
    else {
      v41 = 0;
    }
    v239 = v159;
    v240 = v160;
    v241 = v161;
    v242 = v162;
    v18 = __RNvCsdNV5Aq88hmr_5agent36replace_images_in_compaction_request(v16);
    if (v18 != 0 && (3 <= dat_109a3e0f8)) {
      v19 = &mut v18;
      v181 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v20 = 0;
      v271 = &mut v19;
      v17 = 0;
      v264 = _agent::response_;
      v265._8_8_ = dat_106fe7068;
      v265._0_8_ = dat_106fe7060;
      v269._8_8_ = 0xf;
      v269._0_8_ = 0x107eb13ec;
      v266 = _crates_agent_src_response_rs_;
      v267 = dat_106fe70d0;
      v268 = dat_106fe70d8;
      v270._8_8_ = 0x1093ae6c6;
      v270._0_8_ = dat_107811cb8;
      v272 = &mut v20;
      v273 = 0x1096ed418;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v21,&mut v17);
    }
    v30._0_16_ = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedINtNtCs8Mbv00yxnRz_4core6result6ResultNtCsdNV5Aq88hmr_5agent10AgentEventNtB1s_10ModelErrorEEB1s_();
    memcpy(v22,v15,0x138);
    v40 = v18;
    v202 = v145;
    v203 = v146;
    v204 = v147;
    v205 = v148;
    v206 = v149;
    v207 = v150;
    v194 = v137;
    v195 = v138;
    v196 = v139;
    v197 = v140;
    v198 = v141;
    v199 = v142;
    v200 = v143;
    v201 = v144;
    v186 = v131;
    v187 = v132;
    v188 = v133;
    v189 = v134._0_8_;
    v190 = v134._8_8_;
    v191 = v135._0_8_;
    v192 = v135._8_8_;
    v193 = v136;
    v182 = v16._0_8_;
    v183 = v16._8_8_;
    v184 = v130._0_8_;
    v185 = v130._8_8_;
    v208 = v151;
    v11._8_8_ = v260 as u64;
    v11._0_8_ = v259;
    v209 = v261;
    v210 = v262;
    v211 = v263;
    v25 = *a3;
    if (v25 != -1 && (v35 = *((v25 + 8) as *mut u64), *((v25 + 8) as *mut u64) = v35 + 1, 0xffffffffffffffff <= v35)) {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const (); // jump-as-call, return-dupe
      return (*v14)();
    }
    v42 = a3[1] as *mut i64;
    v37 = *v42;
    *v42 = v37 + 1;
    if v37 < 0 {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
      return (*v14)();
    }
    v13._0_16_ = *(&mut a3[2] as *mut [u8; 16]);
    v37 = *(a3[3] as *mut i64);
    *(a3[3] as *mut i64) = v37 + 1;
    if v37 < 0 {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
      return (*v14)();
    }
    v39 = a3[5] as *mut i64;
    v2 = *(&mut a3[9] as *mut u16);
    v10._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
    v37 = *v39;
    *v39 = v37 + 1;
    if v37 < 0 {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
      return (*v14)();
    }
    v12._0_16_ = *(&mut a3[6] as *mut [u8; 16]);
    v37 = *(a3[7] as *mut i64);
    *(a3[7] as *mut i64) = v37 + 1;
    if v37 < 0 {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
      return (*v14)();
    }
    v31 = a3[8];
    v39 = a3[10] as *mut i64;
    v37 = *v39;
    *v39 = v37 + 1;
    if v37 < 0 {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
      return (*v14)();
    }
    v37 = a3[0xb];
    v1 = a3[0xc] as *mut i64;
    if (v1 != core::ptr::null_mut__ && (v46 = *v1, *v1 = v46 + 1, v46 < 0)) {
      v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
      return (*v14)();
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x988,8) as *mut ();
    if v26 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103574bd8 */ panic!("kuna: unstructured goto to label_103574bd8");
    }
    memcpy(v26,v22,0x238);
    *((v26 as i64 + 0x238) as *mut i64) = v45;
    *((v26 as i64 + 0x240) as *mut i64) = v44;
    *((v26 as i64 + 0x2a8) as *mut u64) = v251;
    *((v26 as i64 + 0x2b0) as *mut u64) = v252;
    *((v26 as i64 + 0x2b8) as *mut u64) = v253;
    *((v26 as i64 + 0x2c0) as *mut u64) = v254;
    *((v26 as i64 + 0x2c8) as *mut u64) = v255;
    *((v26 as i64 + 0x2d0) as *mut u64) = v256;
    *((v26 as i64 + 0x2d8) as *mut u64) = v257;
    *((v26 as i64 + 0x2e0) as *mut u64) = v258;
    *((v26 as i64 + 0x268) as *mut *mut *mut i64) = v243;
    *((v26 as i64 + 0x270) as *mut *mut u64) = v244;
    *((v26 as i64 + 0x278) as *mut u64) = v245;
    *((v26 as i64 + 0x280) as *mut u64) = v246;
    *((v26 as i64 + 0x288) as *mut u64) = v247;
    *((v26 as i64 + 0x290) as *mut u64) = v248;
    *((v26 as i64 + 0x298) as *mut u64) = v249;
    *((v26 as i64 + 0x2a0) as *mut u64) = v250;
    *((v26 as i64 + 0x248) as *mut u64) = v239;
    *((v26 as i64 + 0x250) as *mut u64) = v240;
    *((v26 as i64 + 600) as *mut u64) = v241;
    *((v26 as i64 + 0x260) as *mut u64) = v242;
    *((v26 as i64 + 0x2e8) as *mut *mut i64) = a0;
    *((v26 as i64 + 0x2f0) as *mut *mut ()) = a1;
    *((v26 as i64 + 0x2f8) as *mut i64) = SUB168(v30._0_16_,0);
    *((v26 as i64 + 0x300) as *mut i64) = v41;
    *((v26 as i64 + 0x308) as *mut i64) = v40;
    *((v26 as i64 + 0x310) as *mut i64) = v25;
    *((v26 as i64 + 0x318) as *mut *mut i64) = v42;
    v78 = SUB168(v10._0_16_,0);
    v79 = SUB168(v10._0_16_,8);
    *((v26 as i64 + 800) as *mut [u8; 16]) = v13._0_16_;
    *((v26 as i64 + 0x330) as *mut u64) = v78;
    *((v26 as i64 + 0x338) as *mut u64) = v79;
    *((v26 as i64 + 0x340) as *mut [u8; 16]) = v12._0_16_;
    *((v26 as i64 + 0x350) as *mut i64) = v31;
    *((v26 as i64 + 0x358) as *mut u16) = v2;
    *((v26 as i64 + 0x360) as *mut *mut i64) = v39;
    *((v26 as i64 + 0x368) as *mut i64) = v37;
    *((v26 as i64 + 0x370) as *mut *mut i64) = v1;
    *((v26 as i64 + 0x980) as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v27 != core::ptr::null_mut__ {
      *v27 = v26 as u64;
      v27[1] = 0x1096ec4c0;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsdNV5Aq88hmr_5agent(&mut v17,&mut a3[5],v27,0x1096ec4e0,0x1096ec5c0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v28 != core::ptr::null_mut__ {
        v12._8_8_ = v264 as u64;
        v12._0_8_ = v17;
        *v28 = v12._0_16_;
        *(v28[1] as *mut i64) = SUB168(v30._0_16_,8);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
        if v29 != core::ptr::null_mut__ {
          *(*v29 as *mut *mut [u8; 16]) = v28;
          *(&mut (*v29)[8] as *mut u64) = 0x1096ec5d8;
          v29[1][0] = 0;
          v43 = 0x1096ec600;
          v30._8_8_ = v43; // return-dupe
          v30._0_8_ = v29 as u64;
          return v30._0_16_;
        }
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      /* kuna: unstructured goto to label_103574bcc */ panic!("kuna: unstructured goto to label_103574bcc");
    }
  }
  else {
    if v44 != 0 { // branch-flip
      v40 = 0;
      v41 = 0;
      loop {
        v37 = v45 + v40 * 0x28;
        v25 = *((v37 + 0x10) as *mut i64);
        if v25 != 0 {
          v31 = 0;
          loop {
            v32 = (*((v37 + 8) as *mut i64) + v31 * 0xa0) as *mut u64;
            v35 = *v32 ^ 0x8000000000000000;
            if 0 <= (*v32 as i64) {
              v35 = 4;
            }
            v46 = 0;
            if 1 << (v35 & 0x3f) & 0x57 == 0 {
              if v35 != 3 { // branch-flip
                v35 = v32[3];
                if v35 != 0 { // branch-flip
                  v33 = v32[2] as *mut u8;
                  if 8 <= v35 { // branch-flip
                    if 0x20 <= v35 { // branch-flip
                      v75 = 0;
                      v77 = 0;
                      v46 = 0;
                      v47 = 0;
                      v36 = v35 & 0xffffffffffffffe0;
                      v48 = 0;
                      v49 = 0;
                      v50 = 0;
                      v51 = 0;
                      v38 = v35 & 0xffffffffffffffe0;
                      v60 = 0;
                      v61 = 0;
                      v52 = 0;
                      v53 = 0;
                      v56 = 0;
                      v57 = 0;
                      v54 = 0;
                      v55 = 0;
                      v64 = 0;
                      v65 = 0;
                      v58 = 0;
                      v59 = 0;
                      v66 = 0;
                      v67 = 0;
                      v72 = 0;
                      v73 = 0;
                      v62 = 0;
                      v63 = 0;
                      v70 = 0;
                      v71 = 0;
                      v68 = 0;
                      v69 = 0;
                      v74 = 0;
                      v76 = 0;
                      v34 = v33;
                      loop {
                        v4 = CONCAT14(!-(v34[0x18] == 0xff),CONCAT12(!-(v34[0x18] == 0xff),(!-(*v34 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v5 = CONCAT14(!-(v34[0xd8] == 0xff),CONCAT12(!-(v34[0xd8] == 0xff),(!-(v34[0xc0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v6 = CONCAT12(!-(v34[0x198] == 0xff),CONCAT11(!-(v34[0x198] == 0xff),!-(v34[0x180] == 0xff))) & 0xff00ff;
                        v7 = CONCAT14((v6 >> 0x10) as u8,v6 as u32) as [u8; 6] & 0xffff0000ffff;
                        v8 = CONCAT14(!-(v34[0x1f8] == 0xff),CONCAT12(!-(v34[0x1f8] == 0xff),(!-(v34[0x1e0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v9 = CONCAT14(!-(v34[600] == 0xff),CONCAT12(!-(v34[600] == 0xff),(!-(v34[0x240] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                        v3 = CONCAT14(!-(v34[0x2b8] == 0xff),CONCAT12(!-(v34[0x2b8] == 0xff),(!-(v34[0x2a0] == 0xff) as u8) as u16) as u32) & 0xff0000ffff;
                        v64 += (!-(v34[0x150] == 0xff) & 1) as u64;
                        v65 += (!-(v34[0x168] == 0xff) & 1) as u64;
                        v54 += (!-(v34[0x120] == 0xff) & 1) as u64;
                        v55 += (!-(v34[0x138] == 0xff) & 1) as u64;
                        v56 += (!-(v34[0xf0] == 0xff) & 1) as u64;
                        v57 += (!-(v34[0x108] == 0xff) & 1) as u64;
                        v60 += (!-(v34[0x90] == 0xff) & 1) as u64;
                        v61 += (!-(v34[0xa8] == 0xff) & 1) as u64;
                        v52 += (v5 as u8 & 1) as u64;
                        v53 += ((v5 >> 0x20) as u8 & 1) as u64;
                        v50 += (!-(v34[0x60] == 0xff) & 1) as u64;
                        v51 += (!-(v34[0x78] == 0xff) & 1) as u64;
                        v48 += (!-(v34[0x30] == 0xff) & 1) as u64;
                        v49 += (!-(v34[0x48] == 0xff) & 1) as u64;
                        v46 += (v4 as u8 & 1) as u64;
                        v47 += ((v4 >> 0x20) as u8 & 1) as u64;
                        v74 += (!-(v34[0x2d0] == 0xff) & 1) as u64;
                        v76 += (!-(v34[0x2e8] == 0xff) & 1) as u64;
                        v68 += (v3 as u8 & 1) as u64;
                        v69 += ((v3 >> 0x20) as u8 & 1) as u64;
                        v70 += (!-(v34[0x270] == 0xff) & 1) as u64;
                        v71 += (!-(v34[0x288] == 0xff) & 1) as u64;
                        v72 += (!-(v34[0x210] == 0xff) & 1) as u64;
                        v73 += (!-(v34[0x228] == 0xff) & 1) as u64;
                        v62 += (v9 as u8 & 1) as u64;
                        v63 += ((v9 >> 0x20) as u8 & 1) as u64;
                        v66 += (v8 as u8 & 1) as u64;
                        v67 += ((v8 >> 0x20) as u8 & 1) as u64;
                        v75 += (!-(v34[0x1b0] == 0xff) & 1) as u64;
                        v77 += (!-(v34[0x1c8] == 0xff) & 1) as u64;
                        v58 += (v7 as u8 & 1) as u64;
                        v59 += ((v7 >> 0x20) as u8 & 1) as u64;
                        v34 = &mut v34[0x300];
                        v38 -= 0x20;
                        if !(v38 != 0) {
                          break;
                        }
                      }
                      v46 = v58 + v46 + v62 + v52 + v66 + v50 + v68 + v54 + v75 + v48 + v70 + v56 + v72 + v60 + v74 + v64 + v59 + v47 + v63 + v53 + v67 + v51 + v69 + v55 + v77 + v49 + v71 + v57 + v73 + v61 + v76 + v65;
                      if v35 == v36 {
                        /* kuna: unstructured goto to label_103573b70 */ panic!("kuna: unstructured goto to label_103573b70");
                      }
                      v38 = v36;
                      if v35 & 0x18 == 0 {
                        /* kuna: unstructured goto to label_103573f90 */ panic!("kuna: unstructured goto to label_103573f90");
                      }
                    }
                    else {
                      v46 = 0;
                      v38 = 0;
                    }
                    v36 = v35 & 0xfffffffffffffff8;
                    v48 = 0;
                    v49 = 0;
                    v50 = 0;
                    v47 = v38 - v36;
                    v34 = &mut v33[v38 * 0x18 + 0x60];
                    v51 = 0;
                    v52 = 0;
                    v53 = 0;
                    v54 = 0;
                    loop {
                      v4 = CONCAT14(!-(v34[-0x48] == 0xff),CONCAT12(!-(v34[-0x48] == 0xff),(!-(v34[-0x60] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                      v53 += (!-(v34[0x30] == 0xff) & 1) as u64;
                      v54 += (!-(v34[0x48] == 0xff) & 1) as u64;
                      v49 += (!-(*v34 == 0xff) & 1) as u64;
                      v50 += (!-(v34[0x18] == 0xff) & 1) as u64;
                      v51 += (!-(v34[-0x30] == 0xff) & 1) as u64;
                      v52 += (!-(v34[-0x18] == 0xff) & 1) as u64;
                      v46 += (v4 as u8 & 1) as u64;
                      v48 += ((v4 >> 0x20) as u8 & 1) as u64;
                      v34 = &mut v34[0xc0];
                      v47 += 8;
                      if !(v47 != 0) {
                        break;
                      }
                    }
                    v46 = v46 + v49 + v51 + v53 + v48 + v50 + v52 + v54;
                    if v35 == v36 {
                      /* kuna: unstructured goto to label_103573b70 */ panic!("kuna: unstructured goto to label_103573b70");
                    }
                  }
                  else {
                    v36 = 0;
                    v46 = 0;
                  }
// label_103573f90:
                  v47 = v35 - v36;
                  v33 = &mut v33[v36 * 0x18];
                  loop {
                    v34 = &mut v33[0x18];
                    if *v33 != 0xff {
                      v46 += 1;
                    }
                    v47 -= 1;
                    v33 = v34;
                    if !(v47 != 0) {
                      break;
                    }
                  }
                }
                else {
                  v46 = 0;
                }
              }
              else {
                v46 = 1;
              }
            }
// label_103573b70:
            v41 = v46 + v41;
            v31 += 1;
            if !(v31 != v25) {
              break;
            }
          }
        }
        v40 += 1;
        if !(v40 != v44) {
          break;
        }
      }
    }
    else {
      v41 = 0;
    }
    __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel13provider_name(&mut v17,v15);
    v16._8_8_ = v102 as u64;
    v16._0_8_ = v101;
    v130._8_8_ = v104;
    v130._0_8_ = v103;
    v144 = v93;
    v145 = v94;
    v146 = v95;
    v147 = v96;
    v148 = v97;
    v149 = v98;
    v150 = v99;
    v151 = v100;
    v136 = v85;
    v137 = v86;
    v138 = v87;
    v139 = v88;
    v140 = v89;
    v141 = v90;
    v142 = v91;
    v143 = v92;
    v134._8_8_ = v82;
    v134._0_8_ = v81;
    v135._8_8_ = v84;
    v135._0_8_ = v83;
    v131 = v105;
    v132 = v45;
    v133 = v44;
    v30._0_16_ = (**((a1 as i64 + 0x18) as *mut *mut *const ()))(a0 as i64 + (*((a1 as i64 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,v15,v16,a3);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v29 != core::ptr::null_mut__ {
      v13._8_8_ = v264 as u64;
      v13._0_8_ = v17;
      *v29 = v13._0_16_;
      *(v29[1] as *mut u64) = v265._0_8_;
      *(&mut v29[1][8] as *mut i64) = SUB168(v30._0_16_,0);
      *(v29[2] as *mut i64) = SUB168(v30._0_16_,8);
      *(&mut v29[2][8] as *mut i64) = v41;
      v29[4][0] = 0;
      if v23._0_8_ != 2 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request20LanguageModelRequestECsdNV5Aq88hmr_5agent(v23);
      }
      v43 = 0x1096ec640;
// label_103574b60:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsdNV5Aq88hmr_5agent(v15);
      v45 = *a0;
      *a0 = v45 + -1;
      LORelease();
      if v45 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCseVDtDuS7p7U_14language_model19LanguageModelClientEL_E9drop_slowCsdNV5Aq88hmr_5agent(&mut v24);
      }
      v30._8_8_ = v43;
      v30._0_8_ = v29 as u64;
      return v30._0_16_;
    }
// label_103574bcc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_103574bd8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x988);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  v14 = SoftwareBreakpoint(1,0x103574bf4) as *mut *const ();
  return (*v14)();
}