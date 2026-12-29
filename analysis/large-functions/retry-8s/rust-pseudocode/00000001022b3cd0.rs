// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1022b3cd0; symbol: __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache10rank_tools

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache10rank_tools(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: i64, mut a5: u64) // return-dupe x2
{
  let mut v1: i64; // stack - 0x870 | x20 | x9
  let mut v2: u64; // x24
  let mut v3: u64; // stack - 0x100 | stack - 0x888 | x22
  let mut v4: u64; // stack - 0x860 | x10 | x9
  let mut v5: u64; // x23
  let mut v6: u64; // x28
  let mut v7: u64; // stack - 0x868 | x2 | x8
  let mut v8: u8; // w12
  let mut v9: u32; // w10
  let mut v10: [u8; 16]; // q0 | stack - 0x788 | stack - 0x790
  let mut v11: [u8; 16]; // q0 | q1 | ram 0x109618290 | stack - 0x788 | stack - 0x790 | stack - 0x850 | x1:x0
  let mut v12: [u8; 16]; // d0 | q0 | stack - 0x6c0 | stack - 0xf0 | x1:x0
  let mut v13: [u8; 16]; // d0 | q0 | stack - 0x6c0 | stack - 0xf0
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x6c0 | stack - 0xf0
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x6c0 | stack - 0xf0
  let mut v16: [u8; 16]; // q0 | stack - 0x6c0
  let mut v17: [u8; 16]; // tmp
  let mut v18: u64; // q0 | ram 0x109618288 | stack - 0x108 | stack - 0x838
  let mut v19: i64; // stack - 0x810 | x20
  let mut v20: i64; // stack - 0x798 | stack - 0x7b0 | stack - 0x7c8 | stack - 0x7e0 | stack - 0x7f8 | x20
  let mut v21: *mut i64; // stack - 0x698 | x20
  let mut v22: *mut i64; // d0 | stack - 0x110 | stack - 0x6d8 | stack - 0x6e0 | x10 | x24 | x25 | x8
  let mut v23: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x109618280 | ram 0x109618288 | stack - 0x108 | stack - 0x110 | stack - 0x6d0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x800 | stack - 0x818 | stack - 0x838 | stack - 0x840 | stack - 0x850 | stack - 0x88 | x19 | x24 | x25 | x8
  let mut v24: u64; // stack - 0x790
  let mut v25: [i64; 2]; // stack - 0x71
  let mut v26: i64; // d0 | stack - 0x778 | x1
  let mut v27: i64; // d0 | stack - 0x110 | stack - 0x808 | x8
  let mut v28: i64; // q1 | stack - 0x7f0 | stack - 0xf8 | x8
  let mut v29: i64; // stack - 0x7d8 | x8
  let mut v30: i64; // q0 | stack - 0x7c0 | x8
  let mut v31: i64; // d0 | stack - 0x7a8 | x8
  let mut v32: i64; // stack - 0x100 | stack - 0x820 | x8 | x9
  let mut v33: u64; // d1 | stack - 0x760
  let mut v34: u64; // d1 | stack - 0x748
  let mut v35: u64; // d1 | stack - 0x100 | stack - 0x90 | x8
  let mut v36: u8; // stack - 0x821
  let mut v37: i64; // stack - 0x5b8 | x8
  let mut v38: i64; // stack - 0x490 | x8
  let mut v39: i64; // stack - 0x368 | x8
  let mut v40: i64; // stack - 0x240 | x8
  let mut v41: *mut i64; // d0 | d1 | stack - 0x6e0 | stack - 0x730
  let mut v42: i32; // w0
  let mut v43: u64; // stack - 0x878 | x0 | x1
  let mut v44: u64; // x0
  let mut v45: i64; // stack - 0x690 | stack - 0x870 | x0 | x11 | x21 | x9
  let mut v46: *mut i64; // stack - 0x6a0 | stack - 0x6e0 | stack - 0x860 | x0 | x20 | x22 | x25
  let mut v47: i64; // x1
  let mut v48: i64; // x1
  let mut v49: i64; // x1
  let mut v50: i64; // x1
  let mut v51: i64; // x1
  let mut v52: i64; // x1
  let mut v53: i64; // x1
  let mut v54: i64; // d0 | stack - 0x108 | stack - 0x110 | stack - 0x200 | stack - 0x218 | stack - 0x328 | stack - 0x340 | stack - 0x450 | stack - 0x468 | stack - 0x578 | stack - 0x590 | stack - 0x6c0 | stack - 0x788 | stack - 0x798 | stack - 0x7b0 | stack - 0x7c8 | stack - 0x7e0 | stack - 0x7f8 | stack - 0x88 | stack - 0x880 | x1 | x19 | x2 | x20 | x21 | x26 | x27
  let mut v55: u8; // stack - 0x667 | w11 | w23 | w8
  let mut v56: *mut i64; // d0 | ram 0x109618280 | stack - 0x110 | stack - 0x670 | stack - 0x6b8 | stack - 0x840 | x10 | x21 | x22 | x24 | x27 | x8 | x9
  let mut v57: *mut u8; // x8
  let mut v58: *mut u64; // x0 | x21 | x8
  let mut v59: u64; // x8
  let mut v60: *mut i64; // stack - 0x6a0 | stack - 0x868 | x10 | x21 | x22 | x25 | x9
  let mut v61: i64; // x9
  let mut v62: i64; // stack - 0x8b8 | x1 | x8 | x9
  let mut v63: u64; // x10
  let mut v64: *mut u8; // x10
  let mut v65: u8; // stack - 0x668 | w13 | w14 | w28
  let mut v66: u32; // w10 | w19
  let mut v67: u64; // stack - 0x8a8 | tmp_ldxn | x10 | x11 | x19 | x20 | x23 | x25 | x8 | x9
  let mut v68: i64; // x19
  let mut v69: u64; // x20
  let mut v70: *mut u64; // x0 | x20
  let mut v71: *mut u8; // stack - 0x680 | x20 | x27 | x8
  let mut v72: u64; // x21
  let mut v73: u8; // stack - 0x667 | w13 | w14 | w23 | w8
  let mut v74: *mut i64; // stack - 0x670 | stack - 0x6a0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x858 | stack - 0x868 | x10 | x19 | x21 | x22 | x24 | x25 | x9
  let mut v75: *mut u8; // stack - 0x8b0 | x0 | x10 | x27 | x8
  let mut v76: *mut i64; // stack - 0x158 | stack - 0x188 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x280 | stack - 0x2b0 | stack - 0x2f0 | stack - 0x320 | stack - 0x3a8 | stack - 0x3d8 | stack - 0x418 | stack - 0x448 | stack - 0x4d0 | stack - 0x500 | stack - 0x540 | stack - 0x570 | stack - 0x5f8 | stack - 0x628 | stack - 0x698 | stack - 0x6a8 | stack - 0x6b8 | stack - 0x6d8 | stack - 0x858 | x19 | x20 | x21 | x22 | x24 | x27 | x8 | x9
  let mut v77: i64; // stack - 0x888 | x28
  let mut v78: i64; // d0 | stack - 0x6d0 | stack - 0x788 | stack - 0x858 | x1 | x19 | x20 | x22 | x8 | x9
  let mut v79: i64; // d0 | stack - 0x140 | stack - 0x170 | stack - 0x1b0 | stack - 0x1e0 | stack - 0x208 | stack - 0x220 | stack - 0x268 | stack - 0x298 | stack - 0x2d8 | stack - 0x308 | stack - 0x330 | stack - 0x348 | stack - 0x390 | stack - 0x3c0 | stack - 0x400 | stack - 0x430 | stack - 0x458 | stack - 0x470 | stack - 0x4b8 | stack - 0x4e8 | stack - 0x528 | stack - 0x558 | stack - 0x580 | stack - 0x598 | stack - 0x5e0 | stack - 0x610 | stack - 0x650 | stack - 0x6c0 | stack - 0x7a0 | stack - 0x7b8 | stack - 0x7d0 | stack - 0x7e8 | stack - 0x800 | stack - 0x820 | stack - 0x880 | x1 | x19 | x2 | x20 | x22 | x8
  let mut v80: i64; // stack - 0x8b8 | x1 | x9
  let mut v81: *mut u8; // stack - 0x8b0 | x0 | x10 | x8
  let mut v82: *mut i64; // stack - 0x6a0 | stack - 0x868 | x10 | x21 | x22 | x9
  let mut v83: i64; // d0 | stack - 0x100 | stack - 0x6d0 | stack - 0x850 | x23 | x8 | x9
  let mut v84: u64; // q0 | stack - 0x848 | stack - 0xf8
  let mut v85: *mut i64; // stack - 0x6c8 | stack - 0x840 | x10 | x8
  let mut v86: i64; // stack - 0x108 | stack - 0x110 | stack - 0x818 | x0 | x8
  let mut v87: i64; // stack - 0x810 | x10 | x20 | x8
  let mut v88: i64; // q0 | stack - 0x108 | stack - 0x800 | x19 | x8
  let mut v89: i64; // d1 | stack - 0x100 | stack - 0x7f8 | x20 | x8
  let mut v90: i64; // stack - 0x7e8 | x19 | x8
  let mut v91: i64; // stack - 0x7e0 | x20 | x8
  let mut v92: i64; // stack - 0x7d0 | x19 | x8
  let mut v93: i64; // d0 | stack - 0x7c8 | x20 | x8
  let mut v94: i64; // d1 | stack - 0x7b8 | x19 | x8
  let mut v95: i64; // q1 | stack - 0x7b0 | x20 | x8
  let mut v96: i64; // q0 | stack - 0x7a0 | x19 | x8
  let mut v97: i64; // stack - 0x798 | x20 | x8
  let mut v98: i64; // stack - 0x788 | x19
  let mut v99: u64; // stack - 0x780 | x1 | x8
  let mut v100: *mut (); // q0 | stack - 0x770
  let mut v101: u64; // stack - 0x768 | x8
  let mut v102: u64; // q1 | stack - 0x758
  let mut v103: u64; // stack - 0x750 | x8
  let mut v104: u64; // q1 | stack - 0x740
  let mut v105: u64; // stack - 0x738 | x8
  let mut v106: u64; // d0 | q1 | stack - 0x728
  let mut v107: *mut i64; // d0 | d1 | q0 | stack - 0x6d0 | stack - 0x720
  let mut v108: i64; // q0 | stack - 0x718
  let mut v109: i64; // d0 | stack - 0x6c0 | stack - 0x710
  let mut v110: *mut i64; // q0 | stack - 0x6b8 | stack - 0x708
  let mut v111: i64; // d2 | stack - 0x6b0 | stack - 0x700 | x8
  let mut v112: u64; // d0 | q2 | stack - 0x6f8
  let mut v113: u64; // q0 | stack - 0x6f0 | x8
  let mut v114: *mut i64; // q0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x858 | x11 | x19 | x24 | x25
  let mut v115: *mut i64; // d0 | d1 | stack - 0x6d0 | stack - 0x850 | x10 | x9
  let mut v116: *mut i64; // q0 | q1 | stack - 0x6c8 | stack - 0x840 | x10 | x8 | x9
  let mut v117: i64; // d0 | stack - 0x6c0 | stack - 0xf0 | x12 | x19
  let mut v118: *mut i64; // q0 | stack - 0x6b8 | x10 | x20 | x8
  let mut v119: i64; // stack - 0x6b0 | x8
  let mut v120: *mut i64; // stack - 0x6a8 | x19 | x9
  let mut v121: *mut i64; // stack - 0x6a0 | stack - 0x868 | x10 | x20 | x21 | x22 | x9
  let mut v122: *mut i64; // stack - 0x698 | x20 | x21 | x22 | x9
  let mut v123: i64; // stack - 0x690 | stack - 0x870 | x11 | x19 | x9
  let mut v124: *mut u8; // stack - 0x680 | x20 | x27 | x8
  let mut v125: *mut u8; // stack - 0x678 | x26
  let mut v126: *mut i64; // stack - 0x670 | x21 | x22 | x24 | x9
  let mut v127: u8; // stack - 0x668 | w28
  let mut v128: u8; // stack - 0x667 | w23 | w8
  let mut v129: [u8; 6]; // stack - 0x666
  let mut v130: i64; // stack - 0x660 | x19
  let mut v131: i64; // stack - 0x650 | x20
  let mut v132: *mut i64; // stack - 0x628 | x21 | x22 | x9
  let mut v133: i64; // stack - 0x620 | x19
  let mut v134: i64; // stack - 0x610 | x20
  let mut v135: *mut i64; // stack - 0x5f8 | x21 | x22 | x9
  let mut v136: i64; // stack - 0x5f0 | x19
  let mut v137: i64; // stack - 0x5e0 | x20
  let mut v138: u64; // stack - 0x5b0
  let mut v139: i64; // stack - 0x5a0 | x8
  let mut v140: i64; // stack - 0x598 | x19
  let mut v141: i64; // stack - 0x590 | x20
  let mut v142: i64; // stack - 0x588 | x8
  let mut v143: i64; // stack - 0x580 | x19
  let mut v144: i64; // stack - 0x578 | x20
  let mut v145: *mut i64; // stack - 0x570 | x21 | x22 | x9
  let mut v146: i64; // stack - 0x568 | x19
  let mut v147: i64; // stack - 0x558 | x20
  let mut v148: *mut i64; // stack - 0x540 | x21 | x22 | x9
  let mut v149: i64; // stack - 0x538 | x19
  let mut v150: i64; // stack - 0x528 | x20
  let mut v151: *mut i64; // stack - 0x500 | x21 | x22 | x9
  let mut v152: i64; // stack - 0x4f8 | x19
  let mut v153: i64; // stack - 0x4e8 | x20
  let mut v154: *mut i64; // stack - 0x4d0 | x21 | x22 | x9
  let mut v155: i64; // stack - 0x4c8 | x19
  let mut v156: i64; // stack - 0x4b8 | x20
  let mut v157: u64; // stack - 0x488
  let mut v158: i64; // stack - 0x478 | x8
  let mut v159: i64; // stack - 0x470 | x19
  let mut v160: i64; // stack - 0x468 | x20
  let mut v161: i64; // stack - 0x460 | x8
  let mut v162: i64; // stack - 0x458 | x19
  let mut v163: i64; // stack - 0x450 | x20
  let mut v164: *mut i64; // stack - 0x448 | x21 | x22 | x9
  let mut v165: i64; // stack - 0x440 | x19
  let mut v166: i64; // stack - 0x430 | x20
  let mut v167: *mut i64; // stack - 0x418 | x21 | x22 | x9
  let mut v168: i64; // stack - 0x410 | x19
  let mut v169: i64; // stack - 0x400 | x20
  let mut v170: *mut i64; // stack - 0x3d8 | x21 | x22 | x9
  let mut v171: i64; // stack - 0x3d0 | x19
  let mut v172: i64; // stack - 0x3c0 | x20
  let mut v173: *mut i64; // stack - 0x3a8 | x21 | x22 | x9
  let mut v174: i64; // stack - 0x3a0 | x19
  let mut v175: i64; // stack - 0x390 | x20
  let mut v176: u64; // stack - 0x360
  let mut v177: i64; // stack - 0x350 | x8
  let mut v178: i64; // stack - 0x348 | x19
  let mut v179: i64; // stack - 0x340 | x20
  let mut v180: i64; // stack - 0x338 | x8
  let mut v181: i64; // stack - 0x330 | x19
  let mut v182: i64; // stack - 0x328 | x20
  let mut v183: *mut i64; // stack - 0x320 | x21 | x22 | x9
  let mut v184: i64; // stack - 0x318 | x19
  let mut v185: i64; // stack - 0x308 | x20
  let mut v186: *mut i64; // stack - 0x2f0 | x21 | x22 | x9
  let mut v187: i64; // stack - 0x2e8 | x19
  let mut v188: i64; // stack - 0x2d8 | x20
  let mut v189: *mut i64; // stack - 0x2b0 | x21 | x22 | x9
  let mut v190: i64; // stack - 0x2a8 | x19
  let mut v191: i64; // stack - 0x298 | x20
  let mut v192: *mut i64; // stack - 0x280 | x21 | x22 | x9
  let mut v193: i64; // stack - 0x278 | x19
  let mut v194: i64; // stack - 0x268 | x20
  let mut v195: u64; // stack - 0x238
  let mut v196: i64; // stack - 0x228 | x8
  let mut v197: i64; // stack - 0x220 | x19
  let mut v198: i64; // stack - 0x218 | x20
  let mut v199: i64; // stack - 0x210 | x8
  let mut v200: i64; // stack - 0x208 | stack - 0x818 | x0 | x19
  let mut v201: i64; // stack - 0x200 | x20
  let mut v202: *mut i64; // stack - 0x1f8 | x21 | x22 | x9
  let mut v203: i64; // stack - 0x1f0 | x19
  let mut v204: i64; // stack - 0x1e0 | x20
  let mut v205: *mut i64; // stack - 0x1c8 | x21 | x22 | x9
  let mut v206: i64; // stack - 0x1c0 | x19
  let mut v207: i64; // stack - 0x1b0 | x20
  let mut v208: *mut i64; // stack - 0x188 | x21 | x22 | x9
  let mut v209: i64; // stack - 0x180 | x19
  let mut v210: i64; // stack - 0x170 | x20
  let mut v211: *mut i64; // stack - 0x158 | x21 | x22 | x9
  let mut v212: i64; // stack - 0x150 | x19
  let mut v213: i64; // stack - 0x140 | x20
  let mut v214: [u8; 16]; // d1 | q0 | q1 | ram 0x109618290 | stack - 0x100 | stack - 0x6c8 | stack - 0x6d0 | stack - 0x7f0 | stack - 0x7f8 | stack - 0x820 | stack - 0x848 | stack - 0x850 | stack - 0x888 | stack - 0x90 | stack - 0xf8 | x10 | x22 | x8 | x9
  let mut v215: [u8; 16]; // d0 | q0 | stack - 0x6b8 | stack - 0x6c0 | stack - 0x7e0 | stack - 0x7e8 | stack - 0xe8 | stack - 0xf0 | x0 | x1
  let mut v216: [u8; 16]; // d1 | q1 | stack - 0x7d0 | stack - 0x7d8 | stack - 0xd8 | stack - 0xe0
  let mut v217: i64; // d0 | stack - 0x7c8 | stack - 0xd0
  let mut v218: i64; // q0 | stack - 0x7c0 | stack - 0xc8
  let mut v219: i64; // d1 | stack - 0x7b8 | stack - 0xc0
  let mut v220: i64; // q1 | stack - 0x7b0 | stack - 0xb8
  let mut v221: i64; // d0 | stack - 0x7a8 | stack - 0xb0 | x8
  let mut v222: i64; // q0 | stack - 0x7a0 | stack - 0xa8 | x8
  let mut v223: i64; // stack - 0x798 | stack - 0xa0 | x8
  let mut v224: i64; // q1 | stack - 0x108 | stack - 0x110 | stack - 0x88 | x19
  let mut v225: u64; // stack - 0x80 | x20 | x8
  
  v11._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs9gzNNEMJy83_12delta_runner(a2,a3);
  v79 = SUB168(v11._0_16_,8);
  v43 = SUB168(v11._0_16_,0);
  if a4 != 0 { // branch-flip
    v11._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs9gzNNEMJy83_12delta_runner(a4,a5);
    v80 = SUB168(v11._0_16_,8);
    v81 = SUB168(v11._0_16_,0);
  }
  else {
    v81 = core::ptr::null_mut__;
  }
  __RNvNtCs5yj3heXl1W2_12delta_common4bm256tokens(&mut v22,v43,v79);
  v65 = v127;
  v45 = v123;
  v21 = v122;
  v85 = v116;
  v83 = v115;
  v82 = v121;
  v54 = v79;
  v56 = v126;
  v74 = v114;
  v46 = v22;
  v71 = v124;
  v73 = v128;
  v76 = v114;
  if v22 != core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1022b3d94 */ panic!("kuna: unstructured goto to label_1022b3d94");
  }
  while v73 != 2 {
    v74 = v82;
    v55 = v73;
    loop {
      v60 = v74;
      v74 = v56;
      if v55 & 1 != 0 {
// label_1022b4038:
        v128 = v73;
        v121 = v82;
        v124 = v71;
        v126 = v56;
        /* kuna: unstructured goto to label_1022b4050 */ panic!("kuna: unstructured goto to label_1022b4050");
      }
      loop {
        v56 = v74;
        if v71 == v125 {
          v73 = 1;
          if (v65 & 1 == 0 && (v21 == v60)) {
            /* kuna: unstructured goto to label_1022b4038 */ panic!("kuna: unstructured goto to label_1022b4038");
          }
          v55 = 1;
          v78 = v21 as i64 - v60 as i64;
          v74 = v60;
          /* kuna: unstructured goto to label_1022b3e58 */ panic!("kuna: unstructured goto to label_1022b3e58");
        }
        v75 = &mut v71[1];
        v66 = *v71 as u32;
        if (*v71 as u8) <= 0xff {
          if 0xe0 <= v66 { // branch-flip
            v9 = v71[2] & 0x3f | (v71[1] & 0x3f) << 6;
            if 0xf0 <= v66 { // branch-flip
              v75 = &mut v71[4];
              v66 = v71[3] & 0x3f | v9 << 6 | (v66 & 7) << 0x12;
            }
            else {
              v75 = &mut v71[3];
              v66 = v9 | (v66 & 0x1f) << 0xc;
            }
          }
          else {
            v75 = &mut v71[2];
            v66 = v71[1] & 0x3f | (v66 & 0x1f) << 6;
          }
        }
        v74 = ((v75 as i64 - v71 as i64) + v56 as i64) as *mut i64;
        v71 = v75;
        if !(((v66 & 0xffffffdf) - 0x41 <= 0x19 || v66 - 0x30 <= 9 || ((0xaa <= v66 && ((__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data10alphabetic11lookup_slow(v66,v54), v54 = v49, v44 & 1 != 0 || ((0xb2 <= v66 && (v42 = __RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data1n11lookup_slow(v66), v54 = v50, v42 != 0))))))))) {
          break;
        }
      }
      v55 = 0;
      v78 = v56 as i64 - v60 as i64;
      v56 = v74;
      v82 = v74;
// label_1022b3e58:
      v54 = 0;
      if !(v78 == 0) {
        break;
      }
    }
    v121 = v82;
    v124 = v71;
    v126 = v56;
    v128 = v73;
    __RNvNtCs5yj3heXl1W2_12delta_common4bm2516identifier_words(v23,v45 + v60 as i64,v78);
    v2 = v23._0_8_ as u64;
    v78 = v23._0_8_ as i64;
    if v23._0_8_ == 0xffffffffffffffff as *mut i64 {
      break;
    }
    v74 = v23._8_8_ as *mut i64;
    v3 = v214._0_8_;
    v54 = v51;
    if v46 != core::ptr::null_mut__ {
      if v85 as i64 - v76 as i64 != 0 {
        v67 = (v85 as i64 - v76 as i64) as u64 / 0x18;
        v76 = &mut v76[1];
        loop {
          v54 = v76[-1];
          if v54 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v76,v54,1);
            v54 = v52;
          }
          v76 = &mut v76[3];
          v67 -= 1;
          if !(v67 != 0) {
            break;
          }
        }
      }
      if v83 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v83 as i64 * 0x18,8);
        v54 = v53;
      }
    }
    v85 = &mut (v74 as u64)[v3 * 3] as *mut i64;
    v83 = v2 as *mut i64;
    v46 = v74;
    v22 = v74;
    v114 = v74;
    v115 = v78 as *mut i64;
    v116 = v85;
// label_1022b3d94:
    v76 = v74;
    if v74 != v85 {
      v76 = &mut v74[3];
      v54 = *v74;
      v114 = v76;
      if v54 != -1 {
        v45 = v74[1];
        /* kuna: unstructured goto to label_1022b5e1c */ panic!("kuna: unstructured goto to label_1022b5e1c");
      }
      v54 = -1;
    }
    if v85 as i64 - v76 as i64 != 0 {
      v67 = (v85 as i64 - v76 as i64) as u64 / 0x18;
      v74 = &mut v76[1];
      loop {
        v54 = v74[-1];
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v74,v54,1);
          v54 = v47;
        }
        v74 = &mut v74[3];
        v67 -= 1;
        if !(v67 != 0) {
          break;
        }
      }
    }
    if v83 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v83 as i64 * 0x18,8);
      v54 = v48;
    }
    v22 = core::ptr::null_mut__;
    v46 = core::ptr::null_mut__;
  }
// label_1022b4050:
  if v117 != 0 { // branch-flip
    v56 = v118;
    if v118 != v120 {
      v56 = &mut v118[3];
      v54 = *v118;
      if v54 != -1 {
        v45 = v118[1];
        v118 = v56;
// label_1022b5e1c:
        v36 = 0;
        if v54 != 0 {
          v36 = 0;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v54,1);
        }
        /* kuna: unstructured goto to label_1022b4138 */ panic!("kuna: unstructured goto to label_1022b4138");
      }
      v118 = v56;
    }
    if v120 as i64 - v56 as i64 != 0 {
      v67 = (v120 as i64 - v56 as i64) as u64 / 0x18;
      v56 = &mut v56[1];
      loop {
        if v56[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v56,v56[-1],1);
        }
        v56 = &mut v56[3];
        v67 -= 1;
        if !(v67 != 0) {
          break;
        }
      }
    }
    if v119 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v119 * 0x18,8);
    }
    v117 = 0;
    v36 = 1;
  }
  else {
    v36 = 1;
  }
// label_1022b4138:
  if v46 != core::ptr::null_mut__ {
    if v85 as i64 - v76 as i64 != 0 {
      v67 = (v85 as i64 - v76 as i64) as u64 / 0x18;
      v76 = &mut v76[1];
      loop {
        if v76[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v76,v76[-1],1);
        }
        v76 = &mut v76[3];
        v67 -= 1;
        if !(v67 != 0) {
          break;
        }
      }
    }
    if v83 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v83 as i64 * 0x18,8);
    }
  }
  v54 = v117;
  if v117 != 0 {
    if v120 as i64 - v118 as i64 != 0 {
      v67 = (v120 as i64 - v118 as i64) as u64 / 0x18;
      v76 = &mut v118[1];
      loop {
        if v76[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v76,v76[-1],1);
        }
        v76 = &mut v76[3];
        v67 -= 1;
        if !(v67 != 0) {
          break;
        }
      }
    }
    if v119 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v119 * 0x18,8);
    }
  }
  v32 = 0;
  v86 = 8;
  v87 = 0;
  v27 = 0;
  v88 = 8;
  v89 = 0;
  v28 = 0;
  v90 = 8;
  v91 = 0;
  v29 = 0;
  v92 = 8;
  v93 = 0;
  v30 = 0;
  v94 = 8;
  v95 = 0;
  v31 = 0;
  v96 = 8;
  v97 = 0;
  v67 = *((a1 as i64 + 0x10) as *mut u64);
  if (v67 <= 0xffffffffffffffef && ((v67 as u32) >> 3 & 1 == 0)) {
    if *((a1 as i64 + 0x10) as *mut u64) == v67 {
      *((a1 as i64 + 0x10) as *mut u64) = v67 + 0x10;
      /* kuna: unstructured goto to label_1022b4274 */ panic!("kuna: unstructured goto to label_1022b4274");
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(a1 as i64 + 0x10,0);
// label_1022b4274:
  v22 = *((a1 as i64 + 0x18) as *mut *mut i64);
  v116 = (v22 as i64 + *((a1 as i64 + 0x20) as *mut i64) + 1) as i64;
  v115 = &mut v22[1];
  v54 = *v22;
  v114 = (CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080) as u64;
  v117 = *((a1 as i64 + 0x30) as *mut i64);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs8IpwkmZUuEM_11thread_view9McpServerEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map6ValuesNtNtB6_6string6StringNtNtCs9gzNNEMJy83_12delta_runner3mcp15CachedMcpServerENCNvMs2_B4e_NtB4e_12McpToolCache10rank_tools0EE9from_iterB4g_(&mut v24,&mut v22);
  v54 = v98;
  v22 = v25;
  if 2 <= v99 {
    if 0x15 <= v99 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCs8IpwkmZUuEM_11thread_view9McpServerNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB2u_12McpToolCache10rank_toolss_0E0INtNtB1K_3vec3VecBZ_EEB2w_(v98,v99,&mut v22);
    }
    else {
      v45 = v99 * 0x30 + -0x30;
      v78 = v98;
      loop {
        v78 += 0x30;
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort11insert_tailNtCs8IpwkmZUuEM_11thread_view9McpServerNCINvMNtCshxvaOLs88l5_5alloc5sliceSB18_7sort_byNCNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB2E_12McpToolCache10rank_toolss_0E0EB2G_(v54,v78);
        v45 -= 0x30;
        if !(v45 != 0) {
          break;
        }
      }
    }
  }
  if *((a1 as i64 + 0x30) as *mut i64) != 0 {
    v54 = *((a1 as i64 + 0x18) as *mut i64);
    v76 = (v54 + 8) as *mut i64;
    v46 = (*dat_1099fcff8)() as *mut i64;
    v67 = v63;
    v45 = v61;
    loop {
      while v67 == 0 {
        v56 = &mut v76[1];
        v78 = *v76;
        v54 -= 0x300;
        v67 = CONCAT17(-(0 <= v78),CONCAT16(-(b'\0' <= (((v78 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v78 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v78 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v78 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v78 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v78 as u64) >> 8) as u8)),-(b'\0' <= (v78 as u8))))))))) & 0x8080808080808080;
        v76 = v56;
      }
      v59 = (v67 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v67 & 0x5555555555555555) << 1;
      v59 = (v59 & 0xcccccccccccccccc) >> 2 | (v59 & 0x3333333333333333) << 2;
      v59 = (v59 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v59 & 0xf0f0f0f0f0f0f0f) << 4;
      v59 = (v59 & 0xff00ff00ff00ff00) >> 8 | (v59 & 0xff00ff00ff00ff) << 8;
      v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
      v78 = v54 + -(((LZCOUNT(v59 >> 0x20 | v59 << 0x20) as u64) >> 3) as i32) as i64 * 0x60;
      if v81 != core::ptr::null_mut__ { // branch-flip
        if *((v78 + -0x38) as *mut i64) == v80 {
          v71 = *((v78 + -0x40) as *mut *mut u8);
          v62 = v80;
          v75 = v81;
          loop {
            if v62 == 0 {
              /* kuna: unstructured goto to label_1022b4418 */ panic!("kuna: unstructured goto to label_1022b4418");
            }
            v57 = &mut v71[1];
            v55 = *v71;
            v62 -= 1;
            v64 = &mut v75[1];
            v8 = *v75;
            v65 = 0x20;
            v73 = v65;
            if 0x1a <= v55 as u32 - 0x41 {
              v73 = 0;
            }
            if 0x1a <= v8 as u32 - 0x41 {
              v65 = 0;
            }
            v71 = v57;
            v75 = v64;
            if !(v73 | v55 == v65 | v8) {
              break;
            }
          }
        }
        if *((v78 + -0x20) as *mut i64) == v80 {
          v71 = *((v78 + -0x28) as *mut *mut u8);
          v62 = v80;
          v75 = v81;
          loop {
            if v62 == 0 {
              /* kuna: unstructured goto to label_1022b4418 */ panic!("kuna: unstructured goto to label_1022b4418");
            }
            v57 = &mut v71[1];
            v55 = *v71;
            v62 -= 1;
            v64 = &mut v75[1];
            v8 = *v75;
            v65 = 0x20;
            v73 = v65;
            if 0x1a <= v55 as u32 - 0x41 {
              v73 = 0;
            }
            if 0x1a <= v8 as u32 - 0x41 {
              v65 = 0;
            }
            v71 = v57;
            v75 = v64;
            if !(v73 | v55 == v65 | v8) {
              break;
            }
          }
        }
      }
      else {
// label_1022b4418:
        v62 = *((v78 + -8) as *mut i64);
        if v62 != 0 {
          v68 = 0;
          v77 = *((v78 + -0x10) as *mut i64);
          loop {
            v1 = v77 + v68;
            __RNvNtCs9gzNNEMJy83_12delta_runner3mcp15model_tool_name(&mut v26,v78 + -0x48,*((v1 + 8) as *mut u64),*((v1 + 0x10) as *mut u64));
            v11._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs9gzNNEMJy83_12delta_runner(v43,v79);
            if (SUB168(v11._0_16_,8) == v101 && (memcmp(SUB168(v11._0_16_,0),v100,SUB168(v11._0_16_,8)) == 0)) {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd8,8) as *mut u64;
              if v58 != core::ptr::null_mut__ { // branch-flip
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v78 + -0x48);
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v34,v78 + -0x30);
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v35,v77 + v68);
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v23,v77 + v68 + 0x18);
                v70 = (v77 + v68 + 0x30) as *mut u64;
                v59 = *v70;
                v67 = v59 ^ 0x8000000000000000;
                if 0 <= (v59 as i64) {
                  v67 = 5;
                }
                if 3 <= (v67 as i64) { // branch-flip
                  if v67 != 3 { // branch-flip
                    if v67 != 4 { // branch-flip
                      v117 = SUB168(dat_1096136b8,8);
                      v116 = SUB168(dat_1096136b8,0);
                      v119 = SUB168(dat_1096136c8,8);
                      v118 = SUB168(dat_1096136c8,0);
                      v22 = core::ptr::null_mut__;
                      v114 = 0x8 as *mut i64;
                      v115 = core::ptr::null_mut__;
                      __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCs9gzNNEMJy83_12delta_runner(&mut v22,v70);
                      v41 = v22;
                      v106 = v114 as u64;
                      v107 = v115;
                      v108 = v116 as i64;
                      v109 = v117;
                      v110 = v118;
                      v111 = v119;
                      v112 = *((v77 + v68 + 0x68) as *mut u64);
                      v113 = *((v77 + v68 + 0x70) as *mut u64);
                    }
                    else {
                      __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&mut v41 as u64 | 8,*((v77 + v68 + 0x40) as *mut u64),*((v77 + v68 + 0x48) as *mut u64));
                      v41 = 0x8000000000000004 as *mut i64;
                    }
                  }
                  else {
                    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v41 as u64 | 8,v77 + v68 + 0x38);
                    v41 = 0x8000000000000003 as *mut i64;
                  }
                }
                else if v67 != 0 { // branch-flip
                  if v67 != 1 { // branch-flip
                    v106 = *((v77 + v68 + 0x38) as *mut u64);
                    v107 = *((v77 + v68 + 0x40) as *mut *mut i64);
                    v41 = 0x8000000000000002 as *mut i64;
                  }
                  else {
                    v106 = CONCAT71(v106._1_7_,*((v77 + v68 + 0x38) as *mut u8));
                    v41 = 0x8000000000000001 as *mut i64;
                  }
                }
                else {
                  v41 = 0x8000000000000000 as *mut i64;
                }
                v58[5] = v33;
                v58[6] = v102;
                v58[8] = v34;
                v58[9] = v104;
                v58[0xb] = v35;
                v58[0xc] = v224;
                v58[0xe] = v23._0_8_ as u64;
                v58[0xf] = v23._8_8_;
                *v58 = dat_106fe71f0;
                v58[1] = dat_106fe71f8;
                v58[2] = v26;
                v58[3] = v100 as u64;
                v58[0x13] = v107 as u64;
                v58[0x14] = v108;
                v58[0x15] = v109;
                v58[0x16] = v110 as u64;
                v58[0x17] = v111;
                v58[0x18] = v112;
                v58[4] = v101;
                v58[7] = v103;
                v58[10] = v105;
                v58[0xd] = v225;
                v58[0x10] = v214._0_8_;
                v58[0x11] = v41 as u64;
                v58[0x12] = v106;
                v58[0x19] = v113;
                v58[0x1a] = 1;
                *a0 = 1;
                a0[1] = v58 as u64;
                a0[2] = 1;
                v11._8_8_ = v98;
                v11._0_8_ = v24;
                *(&mut a0[3] as *mut [u8; 16]) = v11._0_16_;
                v70 = (a1 as i64 + 0x10) as *mut u64;
                a0[5] = v99;
                *(&mut a0[6] as *mut u8) = 1;
                v67 = *v70;
                *v70 = v67 - 0x10;
                LORelease();
                v79 = v88;
                v54 = v89;
                if v67 & 0xfffffffffffffff2 == 0x12 {
                  /* kuna: unstructured goto to label_1022b5e64 */ panic!("kuna: unstructured goto to label_1022b5e64");
                }
              }
              else {
                v70 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd8) as *mut u64;
// label_1022b5e64:
                __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v70);
                v79 = v88;
                v54 = v89;
              }
              v88 = v79;
              v89 = v54;
              if v54 != 0 {
                loop {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
                  v79 += 0x30;
                  v54 -= 1;
                  if !(v54 != 0) {
                    break;
                  }
                }
              }
              if v27 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v88,v27 * 0x30,8);
              }
              if v91 != 0 {
                v79 = v90;
                v54 = v91;
                loop {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
                  v79 += 0x30;
                  v54 -= 1;
                  if !(v54 != 0) {
                    break;
                  }
                }
              }
              if v28 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,v28 * 0x30,8);
              }
              if v93 != 0 {
                v79 = v92;
                v54 = v93;
                loop {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
                  v79 += 0x30;
                  v54 -= 1;
                  if !(v54 != 0) {
                    break;
                  }
                }
              }
              if v29 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v29 * 0x30,8);
              }
              if v95 != 0 {
                v79 = v94;
                v54 = v95;
                loop {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
                  v79 += 0x30;
                  v54 -= 1;
                  if !(v54 != 0) {
                    break;
                  }
                }
              }
              if v30 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v94,v30 * 0x30,8);
              }
              if v97 != 0 {
                v79 = v96;
                v54 = v97;
                loop {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
                  v79 += 0x30;
                  v54 -= 1;
                  if !(v54 != 0) {
                    break;
                  }
                }
              }
              if v31 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96,v31 * 0x30,8);
              }
              if v32 == 0 {
                return;
              }
              v200 = v86;
              v79 = v32;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v200,v79 << 4,8); // return-dupe
              return;
            }
            v69 = *((v1 + 8) as *mut u64);
            v72 = *((v1 + 0x10) as *mut u64);
            v2 = *((v78 + -0x40) as *mut u64);
            v5 = *((v78 + -0x38) as *mut u64);
            v3 = *((v78 + -0x28) as *mut u64);
            v6 = *((v78 + -0x20) as *mut u64);
            v4 = *((v1 + 0x20) as *mut u64);
            v7 = *((v1 + 0x28) as *mut u64);
            if *(&mut v46[2] as *mut u8) != 0x1 { // branch-flip
              v11._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
              v215._8_8_ = SUB168(v11._0_16_,8);
              v215._0_8_ = SUB168(v11._0_16_,0);
              v46[1] = v215._8_8_;
              *(&mut v46[2] as *mut u8) = 1;
            }
            else {
              v215._0_8_ = *v46;
              v215._8_8_ = v46[1];
            }
            *v46 = v215._0_8_ + 1;
            v11._0_16_ = dat_109618290;
            v18 = dat_109618288;
            v56 = dat_109618280;
            v23._0_8_ = dat_109618280;
            v23._8_8_ = dat_109618288;
            v214._0_16_ = dat_109618290;
            __RNvMNtCs5yj3heXl1W2_12delta_common4bm25NtB2_14SearchDocument9add_field(v23,v69,v72);
            v20 = v89;
            v22 = v23._0_8_;
            v114 = v23._8_8_ as *mut i64;
            v116 = SUB168(v214._0_16_,8);
            v115 = SUB168(v214._0_16_,0);
            v118 = v215._8_8_ as *mut i64;
            v117 = v215._0_8_;
            if v89 == v27 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view9McpServerE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v27);
            }
            v58 = (v88 + v20 * 0x30) as *mut u64;
            *v58 = v22 as u64;
            v58[1] = v114 as u64;
            v58[2] = v115 as u64;
            v58[3] = v116 as u64;
            v12._8_8_ = v118 as u64;
            v12._0_8_ = v117;
            *(&mut v58[4] as *mut [u8; 16]) = v12._0_16_;
            v89 = v20 + 1;
            if *(&mut v46[2] as *mut u8) != 0x1 { // branch-flip
              v12._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
              v215._8_8_ = SUB168(v12._0_16_,8);
              v215._0_8_ = SUB168(v12._0_16_,0);
              v46[1] = v215._8_8_;
              *(&mut v46[2] as *mut u8) = 1;
            }
            else {
              v215._0_8_ = *v46;
              v215._8_8_ = v46[1];
            }
            *v46 = v215._0_8_ + 1;
            v83 = SUB168(v11._0_16_,0);
            v84 = SUB168(v11._0_16_,8);
            v23._0_8_ = v56;
            v23._8_8_ = v18;
            v214._0_8_ = v83 as u64;
            v214._8_8_ = v84;
            __RNvMNtCs5yj3heXl1W2_12delta_common4bm25NtB2_14SearchDocument9add_field(v23,v2,v5);
            v20 = v91;
            v22 = v23._0_8_;
            v114 = v23._8_8_ as *mut i64;
            v116 = v214._8_8_ as *mut i64;
            v115 = v214._0_8_ as *mut i64;
            v118 = v215._8_8_ as *mut i64;
            v117 = v215._0_8_;
            if v91 == v28 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view9McpServerE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v28);
            }
            v58 = (v90 + v20 * 0x30) as *mut u64;
            *v58 = v22 as u64;
            v58[1] = v114 as u64;
            v58[2] = v115 as u64;
            v58[3] = v116 as u64;
            v13._8_8_ = v118 as u64;
            v13._0_8_ = v117;
            *(&mut v58[4] as *mut [u8; 16]) = v13._0_16_;
            v91 = v20 + 1;
            if *(&mut v46[2] as *mut u8) != 0x1 { // branch-flip
              v12._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
              v215._8_8_ = SUB168(v12._0_16_,8);
              v215._0_8_ = SUB168(v12._0_16_,0);
              v46[1] = v215._8_8_;
              *(&mut v46[2] as *mut u8) = 1;
            }
            else {
              v215._0_8_ = *v46;
              v215._8_8_ = v46[1];
            }
            *v46 = v215._0_8_ + 1;
            v23._0_8_ = v56;
            v23._8_8_ = v18;
            v214._0_8_ = v83 as u64;
            v214._8_8_ = v84;
            __RNvMNtCs5yj3heXl1W2_12delta_common4bm25NtB2_14SearchDocument9add_field(v23,v3,v6);
            v20 = v93;
            v22 = v23._0_8_;
            v114 = v23._8_8_ as *mut i64;
            v116 = v214._8_8_ as *mut i64;
            v115 = v214._0_8_ as *mut i64;
            v118 = v215._8_8_ as *mut i64;
            v117 = v215._0_8_;
            if v93 == v29 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view9McpServerE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v29);
            }
            v58 = (v92 + v20 * 0x30) as *mut u64;
            *v58 = v22 as u64;
            v58[1] = v114 as u64;
            v58[2] = v115 as u64;
            v58[3] = v116 as u64;
            v14._8_8_ = v118 as u64;
            v14._0_8_ = v117;
            *(&mut v58[4] as *mut [u8; 16]) = v14._0_16_;
            v93 = v20 + 1;
            if *(&mut v46[2] as *mut u8) != 0x1 { // branch-flip
              v12._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
              v215._8_8_ = SUB168(v12._0_16_,8);
              v215._0_8_ = SUB168(v12._0_16_,0);
              v46[1] = v215._8_8_;
              *(&mut v46[2] as *mut u8) = 1;
            }
            else {
              v215._0_8_ = *v46;
              v215._8_8_ = v46[1];
            }
            *v46 = v215._0_8_ + 1;
            v23._0_8_ = v56;
            v23._8_8_ = v18;
            v214._0_8_ = v83 as u64;
            v214._8_8_ = v84;
            __RNvMNtCs5yj3heXl1W2_12delta_common4bm25NtB2_14SearchDocument9add_field(v23,v4,v7);
            v20 = v95;
            v22 = v23._0_8_;
            v114 = v23._8_8_ as *mut i64;
            v116 = v214._8_8_ as *mut i64;
            v115 = v214._0_8_ as *mut i64;
            v118 = v215._8_8_ as *mut i64;
            v117 = v215._0_8_;
            if v95 == v30 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view9McpServerE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v30);
            }
            v58 = (v94 + v20 * 0x30) as *mut u64;
            *v58 = v22 as u64;
            v58[1] = v114 as u64;
            v58[2] = v115 as u64;
            v58[3] = v116 as u64;
            v15._8_8_ = v118 as u64;
            v15._0_8_ = v117;
            *(&mut v58[4] as *mut [u8; 16]) = v15._0_16_;
            v95 = v20 + 1;
            if *(&mut v46[2] as *mut u8) != 0x1 { // branch-flip
              v12._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
              v215._8_8_ = SUB168(v12._0_16_,8);
              v215._0_8_ = SUB168(v12._0_16_,0);
              v46[1] = v215._8_8_;
              *(&mut v46[2] as *mut u8) = 1;
            }
            else {
              v215._0_8_ = *v46;
              v215._8_8_ = v46[1];
            }
            *v46 = v215._0_8_ + 1;
            v23._8_8_ = v18;
            v23._0_8_ = v56;
            v214._0_16_ = v11._0_16_;
            __RNvNtCs9gzNNEMJy83_12delta_runner3mcp21index_schema_metadata(v77 + v68 + 0x30,1,0,v23);
            v20 = v97;
            v22 = v23._0_8_;
            v114 = v23._8_8_ as *mut i64;
            v116 = SUB168(v214._0_16_,8);
            v115 = SUB168(v214._0_16_,0);
            v118 = SUB168(v215._0_16_,8);
            v117 = SUB168(v215._0_16_,0);
            if v97 == v31 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view9McpServerE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v31);
            }
            v19 = v87;
            v58 = (v96 + v20 * 0x30) as *mut u64;
            *v58 = v22 as u64;
            v58[1] = v114 as u64;
            v58[2] = v115 as u64;
            v58[3] = v116 as u64;
            v16._8_8_ = v118 as u64;
            v16._0_8_ = v117;
            *(&mut v58[4] as *mut [u8; 16]) = v16._0_16_;
            v97 = v20 + 1;
            if v87 == v32 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCsbUEgOCc5a7I_12futures_util6stream15futures_ordered12OrderWrapperINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtCs5IxHEF41lnq_15futures_channel7oneshot8CanceledEEE8grow_oneCs9gzNNEMJy83_12delta_runner(&mut v32);
            }
            v56 = (v86 + v19 * 0x10) as *mut i64;
            *v56 = v78 + -0x48;
            v56[1] = v1;
            v87 = v19 + 1;
            if v26 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,v26,1);
            }
            v68 += 0x78;
            if !(v62 * 0x78 != v68) {
              break;
            }
          }
        }
      }
      v67 = v67 - 1 & v67;
      v45 -= 1;
      if !(v45 != 0) {
        break;
      }
    }
  }
  v217 = v93;
  v218 = v30;
  v219 = v94;
  v220 = v95;
  v221 = v31;
  v222 = v96;
  v23._0_8_ = v27 as *mut i64;
  v23._8_8_ = v88;
  v214._0_8_ = v89;
  v214._8_8_ = v28;
  v215._0_8_ = v90;
  v215._8_8_ = v91;
  v216._0_8_ = v29;
  v216._8_8_ = v92;
  v223 = v97;
  __RINvMsm_NtCs8Mbv00yxnRz_4core5arrayAINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs5yj3heXl1W2_12delta_common4bm2514SearchDocumentEj5_7try_mapINtNtNtB8_3ops9try_trait17NeverShortCircuitNtB17_17GroupedBm25SearchENCINvMB2b_B28_10wrap_mut_1By_NCNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB3Q_12McpToolCache10rank_toolss1_0E0EB3S_(&mut v22,v23,v43,v79);
  v23._8_8_ = v86;
  v23._0_8_ = v86 as *mut i64;
  v214._8_8_ = v86 + v87 * 0x10;
  v214._0_8_ = v32;
  v17._8_8_ = 0;
  v17._0_8_ = &mut v22 as u64;
  v215._0_16_ = v17._0_16_ << 0x40;
  v216._0_8_ = &mut v36 as i64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTjfNtNtCs9gzNNEMJy83_12delta_runner3mcp14DiscoveredToolEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB2v_9enumerate9EnumerateINtNtB4_9into_iter8IntoIterTRNtCs8IpwkmZUuEM_11thread_view9McpServerRNtB16_17McpToolDefinitionEEENCNvMs2_B16_NtB16_12McpToolCache10rank_toolss2_0EE9from_iterB18_(&mut v35,v23);
  v70 = (a1 as i64 + 0x10) as *mut u64;
  v67 = *v70;
  *v70 = v67 - 0x10;
  LORelease();
  if v67 & 0xfffffffffffffff2 == 0x12 {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v70);
  }
  if 2 <= v225 {
    v23._0_8_ = v25;
    if 0x15 <= v225 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTjfNtNtCs9gzNNEMJy83_12delta_runner3mcp14DiscoveredToolENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCNvMs2_B14_NtB14_12McpToolCache10rank_toolss3_0E0INtNtB21_3vec3VecBZ_EEB16_(v224,v225,v23);
    }
    else {
      v79 = v225 * 0xe8 + -0xe8;
      v54 = v224;
      loop {
        v54 += 0xe8;
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort11insert_tailTjfNtNtCs9gzNNEMJy83_12delta_runner3mcp14DiscoveredToolENCINvMNtCshxvaOLs88l5_5alloc5sliceSB18_7sort_byNCNvMs2_B1d_NtB1d_12McpToolCache10rank_toolss3_0E0EB1f_(v224,v54);
        v79 -= 0xe8;
        if !(v79 != 0) {
          break;
        }
      }
    }
  }
  v23._8_8_ = v224;
  v23._0_8_ = v224 as *mut i64;
  v214._8_8_ = v224 + v225 * 0xe8;
  v214._0_8_ = v35;
  __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB4_9into_iter8IntoIterTjfNtNtCs9gzNNEMJy83_12delta_runner3mcp14DiscoveredToolEENCNvMs2_B2q_NtB2q_12McpToolCache10rank_toolss4_0EB2o_EB2s_(a0,v23);
  v10._8_8_ = v98;
  v10._0_8_ = v24;
  *(&mut a0[3] as *mut [u8; 16]) = v10._0_16_;
  a0[5] = v99;
  *(&mut a0[6] as *mut u8) = 0;
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common4bm2510QueryGroupENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v22);
  if v22 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v114,v22 as i64 * 0x30,8);
  }
  if v123 != 0 {
    if v124 != core::ptr::null_mut__ {
      v46 = &mut v122[1];
      v79 = *v122;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v122;
      v71 = v124;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v79 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v79 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v79 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v79,1);
        }
        v67 = v67 - 1 & v67;
        v71 = &mut v71[-1];
        if !(v71 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    v79 = v123 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v122[v123 * -4 + -4],v79,8);
    }
  }
  if v130 != 0 {
    if v131 != 0 {
      v76 = CONCAT62(v129,CONCAT11(v128,v127)) as *mut i64;
      v46 = &mut v76[1];
      v79 = *v76;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v79 = v131;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v130 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v129,CONCAT11(v128,v127)) + v130 * -0x20 + -0x20,v79,8);
    }
  }
  if v133 != 0 {
    if v134 != 0 {
      v46 = &mut v132[1];
      v79 = *v132;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v132;
      v79 = v134;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v133 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v132[v133 * -4 + -4],v79,8);
    }
  }
  if v136 != 0 {
    if v137 != 0 {
      v46 = &mut v135[1];
      v79 = *v135;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v135;
      v79 = v137;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v136 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v135[v136 * -4 + -4],v79,8);
    }
  }
  if v118 != core::ptr::null_mut__ {
    v79 = v117;
    v76 = v118;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v76 = (v76 as i64 + -1) as *mut i64;
      if !(v76 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v116 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v116 as i64 * 0x30,8);
  }
  if v121 != core::ptr::null_mut__ {
    v76 = v120;
    v46 = v121;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v76);
      v76 = &mut v76[6];
      v46 = (v46 as i64 + -1) as *mut i64;
      if !(v46 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  if v119 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v120,v119 * 0x30,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common4bm2510QueryGroupENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v37);
  if v37 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v138,v37 * 0x30,8);
  }
  if v146 != 0 {
    if v147 != 0 {
      v46 = &mut v145[1];
      v79 = *v145;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v145;
      v79 = v147;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v146 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v145[v146 * -4 + -4],v79,8);
    }
  }
  if v149 != 0 {
    if v150 != 0 {
      v46 = &mut v148[1];
      v79 = *v148;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v148;
      v79 = v150;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v149 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v148[v149 * -4 + -4],v79,8);
    }
  }
  if v152 != 0 {
    if v153 != 0 {
      v46 = &mut v151[1];
      v79 = *v151;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v151;
      v79 = v153;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v152 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v151[v152 * -4 + -4],v79,8);
    }
  }
  if v155 != 0 {
    if v156 != 0 {
      v46 = &mut v154[1];
      v79 = *v154;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v154;
      v79 = v156;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v155 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v154[v155 * -4 + -4],v79,8);
    }
  }
  if v141 != 0 {
    v79 = v140;
    v54 = v141;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v139 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v140,v139 * 0x30,8);
  }
  if v144 != 0 {
    v79 = v143;
    v54 = v144;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v142 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v143,v142 * 0x30,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common4bm2510QueryGroupENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v38);
  if v38 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v157,v38 * 0x30,8);
  }
  if v165 != 0 {
    if v166 != 0 {
      v46 = &mut v164[1];
      v79 = *v164;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v164;
      v79 = v166;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v165 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v164[v165 * -4 + -4],v79,8);
    }
  }
  if v168 != 0 {
    if v169 != 0 {
      v46 = &mut v167[1];
      v79 = *v167;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v167;
      v79 = v169;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v168 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v167[v168 * -4 + -4],v79,8);
    }
  }
  if v171 != 0 {
    if v172 != 0 {
      v46 = &mut v170[1];
      v79 = *v170;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v170;
      v79 = v172;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v171 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v170[v171 * -4 + -4],v79,8);
    }
  }
  if v174 != 0 {
    if v175 != 0 {
      v46 = &mut v173[1];
      v79 = *v173;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v173;
      v79 = v175;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v174 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v173[v174 * -4 + -4],v79,8);
    }
  }
  if v160 != 0 {
    v79 = v159;
    v54 = v160;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v158 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v159,v158 * 0x30,8);
  }
  if v163 != 0 {
    v79 = v162;
    v54 = v163;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v161 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v162,v161 * 0x30,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common4bm2510QueryGroupENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v39);
  if v39 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v176,v39 * 0x30,8);
  }
  if v184 != 0 {
    if v185 != 0 {
      v46 = &mut v183[1];
      v79 = *v183;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v183;
      v79 = v185;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v184 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v183[v184 * -4 + -4],v79,8);
    }
  }
  if v187 != 0 {
    if v188 != 0 {
      v46 = &mut v186[1];
      v79 = *v186;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v186;
      v79 = v188;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v187 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v186[v187 * -4 + -4],v79,8);
    }
  }
  if v190 != 0 {
    if v191 != 0 {
      v46 = &mut v189[1];
      v79 = *v189;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v189;
      v79 = v191;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v190 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v189[v190 * -4 + -4],v79,8);
    }
  }
  if v193 != 0 {
    if v194 != 0 {
      v46 = &mut v192[1];
      v79 = *v192;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v192;
      v79 = v194;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v193 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v192[v193 * -4 + -4],v79,8);
    }
  }
  if v179 != 0 {
    v79 = v178;
    v54 = v179;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v177 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v178,v177 * 0x30,8);
  }
  if v182 != 0 {
    v79 = v181;
    v54 = v182;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v180 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v181,v180 * 0x30,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common4bm2510QueryGroupENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v40);
  if v40 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v195,v40 * 0x30,8);
  }
  if v203 != 0 {
    if v204 != 0 {
      v46 = &mut v202[1];
      v79 = *v202;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v202;
      v79 = v204;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v203 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v202[v203 * -4 + -4],v79,8);
    }
  }
  if v206 != 0 {
    if v207 != 0 {
      v46 = &mut v205[1];
      v79 = *v205;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v205;
      v79 = v207;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v206 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v205[v206 * -4 + -4],v79,8);
    }
  }
  if v209 != 0 {
    if v210 != 0 {
      v46 = &mut v208[1];
      v79 = *v208;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v208;
      v79 = v210;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v209 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v208[v209 * -4 + -4],v79,8);
    }
  }
  if v212 != 0 {
    if v213 != 0 {
      v46 = &mut v211[1];
      v79 = *v211;
      v67 = CONCAT17(-(0 <= v79),CONCAT16(-(b'\0' <= (((v79 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v79 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v79 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v79 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v79 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v79 as u64) >> 8) as u8)),-(b'\0' <= (v79 as u8))))))))) & 0x8080808080808080;
      v76 = v211;
      v79 = v213;
      loop {
        while v67 == 0 {
          v56 = &mut v46[1];
          v54 = *v46;
          v76 = &mut v76[-0x20];
          v67 = CONCAT17(-(0 <= v54),CONCAT16(-(b'\0' <= (((v54 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v54 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v54 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v54 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v54 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v54 as u64) >> 8) as u8)),-(b'\0' <= (v54 as u8))))))))) & 0x8080808080808080;
          v46 = v56;
        }
        v59 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
        v59 = (v59 & 0xffff0000ffff0000) >> 0x10 | (v59 & 0xffff0000ffff) << 0x10;
        v59 = LZCOUNT(v59 >> 0x20 | v59 << 0x20) & 0x78;
        v54 = *((v76 as i64 + v59 * -4 + -0x20) as *mut i64);
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v76 as i64 + v59 * -4 + -0x18) as *mut u64),v54,1);
        }
        v67 = v67 - 1 & v67;
        v79 -= 1;
        if !(v79 != 0) {
          break;
        }
      }
    }
    v79 = v212 * 0x21 + 0x29;
    if v79 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v211[v212 * -4 + -4],v79,8);
    }
  }
  if v198 != 0 {
    v79 = v197;
    v54 = v198;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v196 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v197,v196 * 0x30,8);
  }
  if v201 != 0 {
    v79 = v200;
    v54 = v201;
    loop {
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringfEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(v79);
      v79 += 0x30;
      v54 -= 1;
      if !(v54 != 0) {
        break;
      }
    }
  }
  if v199 == 0 {
    return;
  }
  v79 = v199 * 3;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v200,v79 << 4,8);
  return;
}