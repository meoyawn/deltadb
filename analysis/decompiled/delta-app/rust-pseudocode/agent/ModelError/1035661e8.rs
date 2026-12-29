// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::ModelError>::new
// Address: 0x1035661e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe
{
  let mut v1: *mut u8; // x8
  let mut v2: u8; // b1 | b4 | ram 0x10774e810 | stack - 0x1f0 | w9
  let mut v3: u32; // w13
  let mut v4: [u8; 16]; // d0 | d1 | q0 | stack - 0x130 | stack - 0x1c0 | stack - 0xa0
  let mut v5: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x88 | stack - 0x90
  let mut v6: [u8; 16]; // d1 | q1 | stack - 0x15f | stack - 0x160 | stack - 0xd0
  let mut v7: [u8; 16]; // d1 | q1 | ram 0x1096ec298 | stack - 0x100 | stack - 0x1f0 | stack - 0x78 | stack - 0xd8 | stack - 0xe0 | stack - 0xf7 | stack - 0xf8 | x14 | x22 | x25 | x28 | x8
  let mut v8: [u8; 16]; // q6 | stack - 0x200 | stack - 0xd8
  let mut v9: [u8; 16]; // stack - 0xd8
  let mut v10: [u8; 16]; // q1 | q5 | stack - 0x1f0 | stack - 0xd8 | tmpq2
  let mut v11: u8; // h1 | h4 | ram 0x10774e811 | stack - 0x1ef
  let mut v12: u8; // ram 0x10774e812 | s1 | s4 | stack - 0x1ee
  let mut v13: u8; // ram 0x10774e813 | s1 | s4 | stack - 0x1ed
  let mut v14: u8; // d1 | d4 | ram 0x10774e814 | stack - 0x1ec
  let mut v15: u8; // d1 | d4 | ram 0x10774e815 | stack - 0x1eb
  let mut v16: u8; // d1 | d4 | ram 0x10774e816 | stack - 0x1ea
  let mut v17: u8; // d1 | d4 | ram 0x10774e817 | stack - 0x1e9
  let mut v18: u8; // q1 | q4 | ram 0x10774e818 | stack - 0x1e8
  let mut v19: u8; // q1 | q4 | ram 0x10774e819 | stack - 0x1e7
  let mut v20: u8; // q1 | q4 | ram 0x10774e81a | stack - 0x1e6
  let mut v21: u8; // q1 | q4 | ram 0x10774e81b | stack - 0x1e5
  let mut v22: u8; // q1 | q4 | ram 0x10774e81c | stack - 0x1e4
  let mut v23: u8; // q1 | q4 | ram 0x10774e81d | stack - 0x1e3
  let mut v24: u8; // q1 | q4 | ram 0x10774e81e | stack - 0x1e2
  let mut v25: u8; // q1 | q4 | ram 0x10774e81f | stack - 0x1e1
  let mut v26: [u8; 8]; // stack - 0xf0 | x20
  let mut v27: *mut u8; // stack - 0xe8 | stack - 0xf0 | x12 | x21
  let mut v28: [u8; 16]; // q0 | ram 0x107eb1718 | stack - 0x178 | stack - 0x180 | stack - 0xf0 | w8 | x0 | x1 | x22 | x8
  let mut v29: [u8; 8]; // d0 | q0 | ram 0x1096ec288 | stack - 0x180 | stack - 0xf0 | w8 | x0 | x20 | x8
  let mut v30: [u8; 9]; // stack - 0x69
  let mut v31: [u8; 23]; // stack - 0x78 | stack - 0x80 | w8 | x28
  let mut v32: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0xc0
  let mut v33: *mut u8; // d0 | d1 | stack - 0x170 | stack - 0xe0 | x0 | x1 | x8
  let mut v34: *mut i64; // q1 | stack - 0x158 | x1 | x8
  let mut v35: *mut i64; // q0 | q1 | stack - 0x128 | stack - 0x98 | x8
  let mut v36: *mut u8; // q0 | stack - 0x108 | stack - 0x200 | stack - 0xe8 | stack - 0xf0 | x0 | x10 | x12 | x21 | x22 | x26
  let mut v37: u64; // d0 | d1 | stack - 0x130 | stack - 0xa0 | w8
  let mut v38: i32; // w0
  let mut v39: *mut i64; // x0 | x23
  let mut v40: i64; // tmp_ldxn | x0 | x25 | x8 | x9
  let mut v41: *mut [u8; 16]; // x0 | x23
  let mut v42: u32; // w8
  let mut v43: u64; // x10 | x8 | x9
  let mut v44: u64; // x8
  let mut v45: *mut u8; // d1 | stack - 0x170 | stack - 0xe8 | stack - 0xf0 | x0 | x1 | x12 | x21 | x24 | x25 | x8 | x9
  let mut v46: *mut u8; // d1 | q1 | stack - 0x110 | stack - 0x168 | stack - 0x170 | x0 | x11 | x22 | x24 | x25 | x27 | x8 | x9
  let mut v47: *mut u8; // stack - 0xe8 | x0 | x22
  let mut v48: *mut u8; // x24 | x25
  let mut v49: *mut u8; // stack - 0x108 | stack - 0x200 | stack - 0xe8 | x26
  let mut v50: *mut u8; // stack - 0x110 | x27
  let mut v51: u64; // stack - 0x100 | stack - 0x78 | x28
  let mut v52: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v53: u8; // b0 | tmps1
  let mut v54: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v55: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v56: u8; // b0 | tmps1
  let mut v57: u8; // b0 | tmps1
  let mut v58: u8; // b0 | tmps1
  let mut v59: u8; // b0 | tmps1
  let mut v60: u8; // b0 | tmps1
  let mut v61: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v62: [u8; 16]; // h0 | q0
  let mut v63: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v64: [u8; 16]; // h0 | q0
  let mut v65: i16; // h0 | w2
  let mut v66: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x220 | tmpd1 | tmpq1 | tmps1
  let mut v67: [u8; 16]; // h0 | q0
  let mut v68: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v69: [u8; 16]; // h0 | q0
  let mut v70: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v71: [u8; 16]; // h0 | q0
  let mut v72: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v73: [u8; 16]; // h0 | q0
  let mut v74: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v75: [u8; 16]; // q0 | s0
  let mut v76: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v77: [u8; 16]; // q0 | s0
  let mut v78: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v79: [u8; 16]; // q0 | s0
  let mut v80: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v81: [u8; 16]; // q0 | s0
  let mut v82: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v83: [u8; 16]; // q0 | s0
  let mut v84: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v85: [u8; 16]; // q0 | s0
  let mut v86: [u8; 16]; // d0 | q0
  let mut v87: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v88: [u8; 16]; // d0 | q0
  let mut v89: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v90: [u8; 16]; // d0 | q0
  let mut v91: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v92: [u8; 16]; // d0 | q0
  let mut v93: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v94: [u8; 16]; // d0 | q0
  let mut v95: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v96: [u8; 16]; // d0 | q0
  let mut v97: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v98: [u8; 16]; // d0 | q0
  let mut v99: [u8; 16]; // d0 | q0 | tmpd1
  let mut v100: [u8; 16]; // d0 | q0
  let mut v101: [u8; 16]; // d0 | q0 | tmpd1
  let mut v102: [u8; 16]; // d0 | q0
  let mut v103: [u8; 16]; // d0 | q0 | tmpd1
  let mut v104: [u8; 16]; // d0 | q0
  let mut v105: [u8; 16]; // d0 | q0 | tmpd1
  let mut v106: [u8; 16]; // d0 | q0
  let mut v107: [u8; 16]; // d0 | q0 | tmpd1
  let mut v108: [u8; 16]; // d0 | q0
  let mut v109: [u8; 16]; // d0 | q0 | tmpd1
  let mut v110: [u8; 16]; // q0 | tmpd2
  let mut v111: [u8; 16]; // q0 | tmpd2
  let mut v112: [u8; 16]; // q0 | tmpd2
  let mut v113: [u8; 16]; // q0 | tmpd2
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // q0 | tmpd2
  let mut v116: [u8; 16]; // d0 | q0 | tmpd1
  let mut v117: [u8; 16]; // d0 | q0 | tmpd1
  let mut v118: [u8; 16]; // d0 | q0 | tmpd1
  let mut v119: [u8; 16]; // d0 | q0 | tmpd1
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // d0 | q0 | tmpd1
  let mut v122: [u8; 16]; // q0 | tmpd2
  let mut v123: [u8; 16]; // q0 | tmpd2
  let mut v124: [u8; 16]; // q0 | tmpd2
  let mut v125: [u8; 16]; // q0 | tmpd2
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // q0 | tmpd2
  let mut v128: [u8; 16]; // d0 | q0 | tmpd1
  let mut v129: [u8; 16]; // d0 | q0 | tmpd1
  let mut v130: [u8; 16]; // d0 | q0 | tmpd1
  let mut v131: [u8; 16]; // d0 | q0 | tmpd1
  let mut v132: [u8; 16]; // d0 | q0 | tmpd1
  let mut v133: [u8; 16]; // d0 | q0 | tmpd1
  let mut v134: [u8; 16]; // q0 | tmpd2
  let mut v135: [u8; 16]; // q0 | tmpd2
  let mut v136: [u8; 16]; // q0 | tmpd2
  let mut v137: [u8; 16]; // q0 | tmpd2
  let mut v138: [u8; 16]; // q0 | tmpd2
  let mut v139: [u8; 16]; // q0 | tmpd2
  let mut v140: [u8; 16]; // d0 | q0 | tmpd1
  let mut v141: [u8; 16]; // d0 | q0 | tmpd1
  let mut v142: [u8; 16]; // d0 | q0 | tmpd1
  let mut v143: [u8; 16]; // d0 | q0 | tmpd1
  let mut v144: [u8; 16]; // d0 | q0 | tmpd1
  let mut v145: [u8; 16]; // d0 | q0 | tmpd1
  let mut v146: [u8; 16]; // q0 | tmpd2
  let mut v147: [u8; 16]; // q0 | tmpd2
  let mut v148: [u8; 16]; // q0 | tmpd2
  let mut v149: [u8; 16]; // q0 | tmpd2
  let mut v150: [u8; 16]; // q0 | tmpd2
  let mut v151: [u8; 16]; // q0 | tmpd2
  let mut v152: u64; // d0 | q0 | stack - 0xe0 | x25
  let mut v153: u64; // d1 | q0
  let mut v154: [u8; 16]; // b1 | q1
  let mut v155: [u8; 16]; // b1 | q1
  let mut v156: [u8; 16]; // b1 | q1
  let mut v157: u64; // q1
  let mut v158: u8; // b16 | stack - 0x230
  let mut v159: u8; // h16 | stack - 0x22f
  let mut v160: u8; // s16 | stack - 0x22e
  let mut v161: u8; // s16 | stack - 0x22d
  let mut v162: u8; // d16 | stack - 0x22c
  let mut v163: u8; // d16 | stack - 0x22b
  let mut v164: u8; // d16 | stack - 0x22a
  let mut v165: u8; // d16 | stack - 0x229
  let mut v166: u8; // q16 | stack - 0x228
  let mut v167: u8; // q16 | stack - 0x227
  let mut v168: u8; // q16 | stack - 0x226
  let mut v169: u8; // q16 | stack - 0x225
  let mut v170: u8; // q16 | stack - 0x224
  let mut v171: u8; // q16 | stack - 0x223
  let mut v172: u8; // q16 | stack - 0x222
  let mut v173: u8; // q16 | stack - 0x221
  let mut v174: u8; // b17 | stack - 0x240
  let mut v175: u8; // h17 | stack - 0x23f
  let mut v176: u8; // s17 | stack - 0x23e
  let mut v177: u8; // s17 | stack - 0x23d
  let mut v178: u8; // d17 | stack - 0x23c
  let mut v179: u8; // d17 | stack - 0x23b
  let mut v180: u8; // d17 | stack - 0x23a
  let mut v181: u8; // d17 | stack - 0x239
  let mut v182: u8; // q17 | stack - 0x238
  let mut v183: u8; // q17 | stack - 0x237
  let mut v184: u8; // q17 | stack - 0x236
  let mut v185: u8; // q17 | stack - 0x235
  let mut v186: u8; // q17 | stack - 0x234
  let mut v187: u8; // q17 | stack - 0x233
  let mut v188: u8; // q17 | stack - 0x232
  let mut v189: u8; // q17 | stack - 0x231
  let mut v190: u8; // b18 | stack - 0x250
  let mut v191: u8; // h18 | stack - 0x24f
  let mut v192: u8; // s18 | stack - 0x24e
  let mut v193: u8; // s18 | stack - 0x24d
  let mut v194: u8; // d18 | stack - 0x24c
  let mut v195: u8; // d18 | stack - 0x24b
  let mut v196: u8; // d18 | stack - 0x24a
  let mut v197: u8; // d18 | stack - 0x249
  let mut v198: u8; // q18 | stack - 0x248
  let mut v199: u8; // q18 | stack - 0x247
  let mut v200: u8; // q18 | stack - 0x246
  let mut v201: u8; // q18 | stack - 0x245
  let mut v202: u8; // q18 | stack - 0x244
  let mut v203: u8; // q18 | stack - 0x243
  let mut v204: u8; // q18 | stack - 0x242
  let mut v205: u8; // q18 | stack - 0x241
  let mut v206: [u8; 16]; // q6 | stack - 0x1f8 | stack - 0x200
  let mut v207: [u8; 16]; // b1 | b4 | d1 | d4 | h1 | h4 | q1 | q4 | q5 | ram 0x10774e810 | ram 0x10774e811 | ram 0x10774e812 | ram 0x10774e813 | ram 0x10774e814 | ram 0x10774e815 | ram 0x10774e816 | ram 0x10774e817 | ram 0x10774e818 | ram 0x10774e819 | ram 0x10774e81a | ram 0x10774e81b | ram 0x10774e81c | ram 0x10774e81d | ram 0x10774e81e | ram 0x10774e81f | s1 | s4 | stack - 0x1e1 | stack - 0x1e2 | stack - 0x1e3 | stack - 0x1e4 | stack - 0x1e5 | stack - 0x1e6 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x1e9 | stack - 0x1ea | stack - 0x1eb | stack - 0x1ec | stack - 0x1ed | stack - 0x1ee | stack - 0x1ef | stack - 0x1f0 | stack - 0xe0 | x14 | x8
  let mut v208: u64; // d0 | stack - 0x150 | stack - 0x1e0
  let mut v209: u64; // q0 | stack - 0x148 | stack - 0x1d8
  let mut v210: u64; // d0 | d1 | stack - 0x140 | stack - 0x1d0 | stack - 0xb0
  let mut v211: u64; // q0 | q1 | stack - 0x138 | stack - 0x1c8 | stack - 0xa8
  let mut v212: u64; // d0 | d1 | stack - 0x130 | stack - 0x1c0 | stack - 0xa0
  let mut v213: *mut i64; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0x98
  let mut v214: u64; // d0 | d1 | stack - 0x120 | stack - 0x1b0 | stack - 0x90
  let mut v215: u64; // q0 | q1 | stack - 0x118 | stack - 0x1a8 | stack - 0x88
  let mut v216: *mut u8; // d0 | d1 | stack - 0x170 | stack - 0x1a0 | stack - 0xe0
  let mut v217: *mut u8; // q0 | q1 | stack - 0x168 | stack - 0x198 | stack - 0xd8 | stack - 0xe8
  let mut v218: u64; // d1 | stack - 0x190 | stack - 0xe0
  let mut v219: *mut i64; // q1 | stack - 0x158 | stack - 0x188
  let mut v220: *mut u8; // q0 | q1 | stack - 0x168 | stack - 0xd8 | x0
  let mut v221: u8; // stack - 0x160 | w8
  let mut v222: [u8; 7]; // stack - 0x15f
  let mut v223: u64; // d0 | d1 | stack - 0x140 | stack - 0xb0
  let mut v224: u64; // q0 | q1 | stack - 0x138 | stack - 0xa8
  let mut v225: u64; // d0 | d1 | stack - 0x120 | stack - 0x90
  let mut v226: u64; // q0 | q1 | stack - 0x118 | stack - 0x88
  let mut v227: *mut u8; // stack - 0x110 | x27
  let mut v228: *mut u8; // stack - 0x108 | stack - 0x200 | stack - 0xe8 | x26
  let mut v229: u8; // stack - 0xf8
  let mut v230: [u8; 7]; // stack - 0xf7
  let mut v231: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0xc0
  let mut v232: u64; // d0 | stack - 0x140 | stack - 0xb0
  let mut v233: u64; // q0 | stack - 0x138 | stack - 0xa8
  let mut v234: u64; // d1 | stack - 0x130 | stack - 0xa0
  let mut v235: *mut i64; // q1 | stack - 0x128 | stack - 0x98
  let mut v236: u64; // d0 | stack - 0x120 | stack - 0x90
  let mut v237: u64; // q0 | stack - 0x118 | stack - 0x88
  
  if *(*a1 as *mut i64) != 0x19 {
    /* kuna: unstructured goto to label_1035662a4 */ panic!("kuna: unstructured goto to label_1035662a4");
  }
  v39 = *(&mut (*a1)[8] as *mut *mut i64);
  v28._0_16_ = dat_107eb1718;
  v40 = (**((*v39 + 0x20) as *mut *mut *const ()))(v39,v28);
  if v40 != 0 { // branch-flip
    v29._0_16_ = ZEXT816(1) << 0x40;
    v8._8_8_ = 0;
    v8._0_8_ = v7._8_8_;
    v7._0_16_ = v8._0_16_ << 0x40;
    v33 = 0x60000020 as *mut u8;
    v28._8_8_ = 0x1096ec3a0;
    v28._0_8_ = v29 as u64;
    v38 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v40 + 0x18,v28);
  }
  else {
    v29._0_16_ = ZEXT816(1) << 0x40;
    v10._8_8_ = 0;
    v10._0_8_ = v7._8_8_;
    v7._0_16_ = v10._0_16_ << 0x40;
    v33 = 0x60000020 as *mut u8;
    v28._8_8_ = 0x1096ec3a0;
    v28._0_8_ = v29 as u64;
    v38 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut (*a1)[8],v28);
  }
  while v38 != 0 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorOutputOther_,0x37,v30,0x1096ec2f0,0x1096ec3d0);
// label_1035662a4:
    v29._0_16_ = ZEXT816(1) << 0x40;
    v9._8_8_ = 0;
    v9._0_8_ = v7._8_8_;
    v7._0_16_ = v9._0_16_ << 0x40;
    v33 = 0x60000020 as *mut u8;
    v28._8_8_ = 0x1096ec3a0;
    v28._0_8_ = v29 as u64;
    v38 = __RNvXsy_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,v28);
  }
  v26 = v29._0_8_;
  v27 = v36;
  v47 = v7._0_8_ as *mut u8;
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v36,v7._0_8_,0x107eb0e0f,0xf);
  v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
  if v29._0_8_ == 1 {
    v40 = v47 as i64 - v7._0_8_;
    v48 = &mut v27[v7._0_8_];
    __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v48,v40,0x107eb0e1e,2);
    v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
    if (v29._0_4_ & 1 != 0 && (v36 != core::ptr::null_mut__)) {
      v46 = v48;
      if v36 != 0x1 as *mut u8 { // branch-flip
        if *v48 == 0x2b {
          v46 = &mut v48[1];
        }
        v43 = v36 as i64 - (*v48 == 0x2b) as u64;
      }
      else {
        v2 = *v48;
        v42 = 0xff;
        if (v2 == 0x2b || (v2 == 0x2d)) {
          /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
        }
        v43 = (v2 != 0x2b) as u64;
        if v2 == 0x2b {
          v46 = &mut v48[1];
        }
      }
      if 0x11 <= v43 {
        v50 = core::ptr::null_mut__;
        loop {
          if v43 == 0 {
            /* kuna: unstructured goto to label_1035663c4 */ panic!("kuna: unstructured goto to label_1035663c4");
          }
          if SUB168(ZEXT816(v50) * ZEXT816(10),8) != 0 {
            /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
          }
          v45 = &mut v46[1];
          v44 = v50 as i64 * 10;
          v3 = *v46 as u32 - 0x30;
          v50 = (v44 + v3) as *mut u8;
          v42 = 0xff;
          if v3 > 9 {
            /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
          }
          v43 -= 1;
          v46 = v45;
          if !(!CARRY8(v44,v3 as u64)) {
            break;
          }
        }
        /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
      }
      v50 = core::ptr::null_mut__;
      while v43 != 0 {
        v45 = &mut v46[1];
        if 9 < *v46 as u32 - 0x30 {
          /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
        }
        v50 = (v50 as i64 * 10 + (*v46 as u32 - 0x30) as u64) as *mut u8;
        v43 -= 1;
        v46 = v45;
      }
// label_1035663c4:
      v207._0_8_ = v7._0_8_;
      __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,&mut v48[v7._0_8_],v40 - v7._0_8_,0x107eb0e20,0x13);
      v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
      if v29._0_8_ == 1 {
        v49 = v36;
        __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v27,v47,0x107eb0e33,0x26);
        v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
        if v29._0_8_ == 1 {
          v46 = &mut v27[v7._0_8_];
          __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v46,v47 as i64 - v7._0_8_,0x107eb0e59,0x1f);
          v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
          if (v29._0_4_ & 1 != 0 && (v36 != core::ptr::null_mut__)) {
            if v36 != 0x1 as *mut u8 { // branch-flip
              v2 = *v46;
            }
            else {
              v2 = *v46;
              v42 = 0xff;
              if v2 == 0x2b {
                /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
              }
              v206._0_8_ = v49 as u64;
              if v2 == 0x2d {
                /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
              }
            }
            v206._0_8_ = v49 as u64;
            if v2 == 0x2b {
              v46 = &mut v46[1];
            }
            v43 = v36 as i64 - (v2 == 0x2b) as u64;
            if 0x11 <= v43 {
              v49 = core::ptr::null_mut__;
              loop {
                if v43 == 0 {
                  /* kuna: unstructured goto to label_10356657c */ panic!("kuna: unstructured goto to label_10356657c");
                }
                if SUB168(ZEXT816(v49) * ZEXT816(10),8) != 0 {
                  /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
                }
                v45 = &mut v46[1];
                v44 = v49 as i64 * 10;
                v3 = *v46 as u32 - 0x30;
                v49 = (v44 + v3) as *mut u8;
                v42 = 0xff;
                if v3 > 9 {
                  /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
                }
                v43 -= 1;
                v46 = v45;
                if !(!CARRY8(v44,v3 as u64)) {
                  break;
                }
              }
              /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
            }
            v49 = core::ptr::null_mut__;
            while v43 != 0 {
              v45 = &mut v46[1];
              if 9 < *v46 as u32 - 0x30 {
                /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
              }
              v49 = (v49 as i64 * 10 + (*v46 as u32 - 0x30) as u64) as *mut u8;
              v43 -= 1;
              v46 = v45;
            }
// label_10356657c:
            __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v27,v47,0x107eb0e59,0x1f);
            v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
            if v29._0_8_ == 1 {
              v152 = v7._0_8_;
              __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,&mut v27[v7._0_8_],v47 as i64 - v7._0_8_,0x107eb0e78,9);
              v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
              if v29._0_4_ & 1 != 0 {
                v41 = v31 as *mut [u8; 16];
                __RNvMsv_NtCs8Mbv00yxnRz_4core3numj16from_ascii_radix(v41,&mut v27[v152],v36);
                if v31[0] & 1 == 0 {
                  /* kuna: unstructured goto to label_103566f30 */ panic!("kuna: unstructured goto to label_103566f30");
                }
              }
            }
          }
        }
      }
    }
  }
// label_1035665fc:
  v42 = 0xff;
// label_103566600:
  v25 = dat_10774e81f;
  v24 = dat_10774e81e;
  v23 = dat_10774e81d;
  v22 = dat_10774e81c;
  v21 = dat_10774e81b;
  v20 = dat_10774e81a;
  v19 = dat_10774e819;
  v18 = dat_10774e818;
  v17 = dat_10774e817;
  v16 = dat_10774e816;
  v15 = dat_10774e815;
  v14 = dat_10774e814;
  v13 = dat_10774e813;
  v12 = dat_10774e812;
  v11 = dat_10774e811;
  v2 = dat_10774e810;
  v223 = *(a1[4] as *mut u64);
  v224 = *(&mut a1[4][8] as *mut u64);
  v37 = *(a1[5] as *mut u64);
  v35 = *(&mut a1[5][8] as *mut *mut i64);
  v225 = *(a1[6] as *mut u64);
  v226 = *(&mut a1[6][8] as *mut u64);
  v28._0_16_ = *a1;
  v33 = *(a1[1] as *mut *mut u8);
  v220 = *(&mut a1[1][8] as *mut *mut u8);
  v34 = *(&mut a1[2][8] as *mut *mut i64);
  v32._0_16_ = a1[3];
  v222 = ((*(a1[2] as *mut u64) as u64) >> 8) as [u8; 7];
  v221 = *(a1[2] as *mut u64) as u8;
  v229 = v42 as u8;
  v227 = v50;
  v228 = v49;
  if v42 != 0xff { // branch-flip
    v36 = v49;
    v29._0_8_ = v50 as [u8; 8];
    v7[8] = v229;
    v7._0_8_ = v51;
    v7._9_7_ = v230;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
    if v41 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103566f24 */ panic!("kuna: unstructured goto to label_103566f24");
    }
    v152 = *(&mut a1[4][8] as *mut u64);
    v153 = *(a1[5] as *mut u64);
    v157 = *(&mut a1[5][8] as *mut u64);
    *(v41[4] as *mut u64) = *(a1[4] as *mut u64);
    *(&mut v41[4][8] as *mut u64) = v152;
    *(v41[5] as *mut u64) = v153;
    *(&mut v41[5][8] as *mut u64) = v157;
    v152 = *(&mut a1[6][8] as *mut u64);
    *(v41[6] as *mut u64) = *(a1[6] as *mut u64);
    *(&mut v41[6][8] as *mut u64) = v152;
    v152 = *(&mut (*a1)[8] as *mut u64);
    v153 = *(a1[1] as *mut u64);
    v157 = *(&mut a1[1][8] as *mut u64);
    *(*v41 as *mut u64) = *(*a1 as *mut u64);
    *(&mut (*v41)[8] as *mut u64) = v152;
    *(v41[1] as *mut u64) = v153;
    *(&mut v41[1][8] as *mut u64) = v157;
    v157 = *(&mut a1[2][8] as *mut u64);
    v152 = *(a1[3] as *mut u64);
    v153 = *(&mut a1[3][8] as *mut u64);
    *(v41[2] as *mut u64) = *(a1[2] as *mut u64);
    *(&mut v41[2][8] as *mut u64) = v157;
    *(v41[3] as *mut u64) = v152;
    *(&mut v41[3][8] as *mut u64) = v153;
    v216 = v29._0_8_ as *mut u8;
    v217 = v36;
    v218 = v7._0_8_;
    v219 = v7._8_8_ as *mut i64;
    v47 = 0x1a as *mut u8;
  }
  else {
    if v47 < (0x19 as *mut u8) {
      if (v47 == 0x18 as *mut u8 && ((*(v27 as *mut i64) == 0x20747865746e6f43 && *(&mut v27[8] as *mut i64) == 0x6520776f646e6977) && *(&mut v27[0x10] as *mut i64) == 0x3a64656465656378)) {
        /* kuna: unstructured goto to label_1035668b0 */ panic!("kuna: unstructured goto to label_1035668b0");
      }
// label_103566748:
      if v28._0_8_ != 0x15 { // branch-flip
        v40 = v28._0_8_ - 0xf;
        if v28._0_8_ <= 0xe {
          v40 = 2;
        }
      }
      else {
        v41 = __RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment(&mut v32[8]) as *mut [u8; 16];
        if v41 as u64 & 1 != 0 {
          v47 = 0x1e as *mut u8;
          /* kuna: unstructured goto to label_1035668b4 */ panic!("kuna: unstructured goto to label_1035668b4");
        }
        v40 = v28._0_8_ - 0xf;
        if v28._0_8_ <= 0xe {
          v40 = 2;
        }
      }
      if v40 != 2 { // branch-flip
        if v40 == 6 {
          __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v29,&mut v32[8]);
          v47 = __RINvYNtCs6SvTSpOxgPN_6anyhow5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvBw_3any5checkRDNtNtBE_5error5ErrorEL_NCNvCsdNV5Aq88hmr_5agent20sign_in_was_rejected0E0INtNtNtBE_3ops12control_flow11ControlFlowuEEB2n_(v29) as *mut u8;
          v46 = v47;
          if (v29._0_8_ != 0 && (v7._0_8_ != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29._0_8_,v7._0_8_ << 4,8);
          }
// label_1035667ac:
          if v46 as u64 & 1 != 0 {
            v7._8_8_ = v220 as u64;
            v7._0_8_ = v33 as u64;
            v6._1_7_ = v222;
            v6[0] = v221;
            v6._8_8_ = v34 as u64;
            v29._0_16_ = v28._0_16_;
            v231._0_16_ = v32._0_16_;
            v232 = v223;
            v233 = v224;
            v234 = v37;
            v235 = v35;
            v236 = v225;
            v237 = v226;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
            if v41 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103566f24 */ panic!("kuna: unstructured goto to label_103566f24");
            }
            *(v41[4] as *mut u64) = v232;
            *(&mut v41[4][8] as *mut u64) = v233;
            *(v41[5] as *mut u64) = v234;
            *(&mut v41[5][8] as *mut *mut i64) = v235;
            *(v41[6] as *mut u64) = v236;
            *(&mut v41[6][8] as *mut u64) = v237;
            *(*v41 as *mut [u8; 8]) = v29._0_8_;
            *(&mut (*v41)[8] as *mut *mut u8) = v36;
            *(v41[1] as *mut u64) = v7._0_8_;
            *(&mut v41[1][8] as *mut u64) = v7._8_8_;
            v47 = 0x1f as *mut u8;
            *(v41[2] as *mut u64) = v6._0_8_;
            *(&mut v41[2][8] as *mut u64) = v6._8_8_;
            *(v41[3] as *mut u64) = v231._0_8_;
            *(&mut v41[3][8] as *mut u64) = v231._8_8_;
            /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
          }
        }
      }
      else if v28._0_8_ == 3 {
        v7._0_8_ = dat_1096ec298;
        v29._0_16_ = dat_1096ec288;
        v46 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v37,v29) as *mut u8;
        /* kuna: unstructured goto to label_1035667ac */ panic!("kuna: unstructured goto to label_1035667ac");
      }
      v218 = CONCAT71(v222,v221);
      v216 = v33;
      v217 = v220;
      v219 = v34;
      v208 = v32._0_8_;
      v209 = v32._8_8_;
      v210 = v223;
      v211 = v224;
      v212 = v37;
      v213 = v35;
      v214 = v225;
      v215 = v226;
      v41 = v28._8_8_ as *mut [u8; 16];
      v47 = v28._0_8_ as *mut u8;
      /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
    }
    if v47 <= (0x26 as *mut u8) {
      v46 = &mut v47[1];
      v47 = 0x1b as *mut u8;
      v45 = v27;
      loop {
        if (*(v45 as *mut i64) == 0x20747865746e6f43 && *(&mut v45[8] as *mut i64) == 0x6520776f646e6977) && *(&mut v45[0x10] as *mut i64) == 0x3a64656465656378 {
          /* kuna: unstructured goto to label_1035668b4 */ panic!("kuna: unstructured goto to label_1035668b4");
        }
        v45 = &mut v45[1];
        v46 = &mut v46[-1];
        if !((0x19 as *mut u8) <= v46) {
          break;
        }
      }
      /* kuna: unstructured goto to label_103566748 */ panic!("kuna: unstructured goto to label_103566748");
    }
    v36 = v47;
    v29._0_8_ = v27 as [u8; 8];
    v7._8_8_ = 0x17;
    v7._0_8_ = 0x107eb10b0;
    if 0x58 <= v47 { // branch-flip
      v48 = core::ptr::null_mut__;
      v46 = &mut v27[0x27];
      loop {
        v45 = &mut v48[v46 as i64];
        v190 = *v45;
        v191 = v45[1];
        v192 = v45[2];
        v193 = v45[3];
        v194 = v45[4];
        v195 = v45[5];
        v196 = v45[6];
        v197 = v45[7];
        v198 = v45[8];
        v199 = v45[9];
        v200 = v45[10];
        v201 = v45[0xb];
        v202 = v45[0xc];
        v203 = v45[0xd];
        v204 = v45[0xe];
        v205 = v45[0xf];
        v55[0] = -(v45[-0x27] == 0x43) & -(v45[-0x10] == 0x3a);
        v55[1] = -(v45[-0x26] == 0x43) & -(v45[-0xf] == 0x3a);
        v55[2] = -(v45[-0x25] == 0x43) & -(v45[-0xe] == 0x3a);
        v55[3] = -(v45[-0x24] == 0x43) & -(v45[-0xd] == 0x3a);
        v55[4] = -(v45[-0x23] == 0x43) & -(v45[-0xc] == 0x3a);
        v55[5] = -(v45[-0x22] == 0x43) & -(v45[-0xb] == 0x3a);
        v55[6] = -(v45[-0x21] == 0x43) & -(v45[-10] == 0x3a);
        v55[7] = -(v45[-0x20] == 0x43) & -(v45[-9] == 0x3a);
        v55[8] = -(v45[-0x1f] == 0x43) & -(v45[-8] == 0x3a);
        v55[9] = -(v45[-0x1e] == 0x43) & -(v45[-7] == 0x3a);
        v55[10] = -(v45[-0x1d] == 0x43) & -(v45[-6] == 0x3a);
        v55[0xb] = -(v45[-0x1c] == 0x43) & -(v45[-5] == 0x3a);
        v55[0xc] = -(v45[-0x1b] == 0x43) & -(v45[-4] == 0x3a);
        v55[0xd] = -(v45[-0x1a] == 0x43) & -(v45[-3] == 0x3a);
        v55[0xe] = -(v45[-0x19] == 0x43) & -(v45[-2] == 0x3a);
        v55[0xf] = -(v45[-0x18] == 0x43) & -(v45[-1] == 0x3a);
        v174 = v45[-0x17];
        v175 = v45[-0x16];
        v176 = v45[-0x15];
        v177 = v45[-0x14];
        v178 = v45[-0x13];
        v179 = v45[-0x12];
        v180 = v45[-0x11];
        v181 = v45[-0x10];
        v182 = v45[-0xf];
        v183 = v45[-0xe];
        v184 = v45[-0xd];
        v185 = v45[-0xc];
        v186 = v45[-0xb];
        v187 = v45[-10];
        v188 = v45[-9];
        v189 = v45[-8];
        v66._0_16_ = *(&mut v45[-7] as *mut [u8; 16]);
        v10._0_16_ = *(&mut v45[9] as *mut [u8; 16]);
        v158 = v45[0x10];
        v159 = v45[0x11];
        v160 = v45[0x12];
        v161 = v45[0x13];
        v162 = v45[0x14];
        v163 = v45[0x15];
        v164 = v45[0x16];
        v165 = v45[0x17];
        v166 = v45[0x18];
        v167 = v45[0x19];
        v168 = v45[0x1a];
        v169 = v45[0x1b];
        v170 = v45[0x1c];
        v171 = v45[0x1d];
        v172 = v45[0x1e];
        v173 = v45[0x1f];
        v8._0_16_ = *(&mut v45[0x20] as *mut [u8; 16]);
        v156._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v45[-1] == 0x3a),CONCAT17(-(v45[-2] == 0x3a),CONCAT16(-(v45[-3] == 0x3a),CONCAT15(-(v45[-4] == 0x3a),CONCAT14(-(v45[-5] == 0x3a),CONCAT13(-(v45[-6] == 0x3a),CONCAT12(-(v45[-7] == 0x3a),CONCAT11(-(v45[-8] == 0x3a),-(v45[-9] == 0x3a)))))))))) << 0x38,1);
        v156[0] = NEON_umaxv(v55._0_16_,1);
        if SUB164(v156._0_16_,0) & 1 != 0 { // branch-flip
          v59 = v55[0] & v2;
          v70[1] = v55[1] & v11;
          v70[2] = v55[2] & v12;
          v70[3] = v55[3] & v13;
          v70[4] = v55[4] & v14;
          v70[5] = v55[5] & v15;
          v70[6] = v55[6] & v16;
          v70[7] = v55[7] & v17;
          v70[8] = v55[8] & v18;
          v70[9] = v55[9] & v19;
          v70[10] = v55[10] & v20;
          v70[0xb] = v55[0xb] & v21;
          v70[0xc] = v55[0xc] & v22;
          v70[0xd] = v55[0xd] & v23;
          v70[0xe] = v55[0xe] & v24;
          v70[0xf] = v55[0xf] & v25;
          v55._0_16_ = NEON_ext(v70._0_16_,v70._0_16_,8,1);
          v82._0_4_ = (v70[1] as u32) << 0x10;
          v82._5_11_ = SUB1611(v70._0_16_,5);
          v82[4] = v70[2];
          v95._7_9_ = SUB169(v70._0_16_,7);
          v95._0_6_ = SUB166(v82._0_16_,0);
          v95[6] = v70[3];
          v107._9_7_ = SUB167(v70._0_16_,9);
          v107._0_8_ = SUB168(v95._0_16_,0);
          v107[8] = v70[4];
          v120._11_5_ = SUB165(v70._0_16_,0xb);
          v120._0_10_ = SUB1610(v107._0_16_,0);
          v120[10] = v70[5];
          v132._13_3_ = SUB163(v70._0_16_,0xd);
          v132._0_12_ = SUB1612(v120._0_16_,0);
          v132[0xc] = v70[6];
          v144._0_14_ = SUB1614(v132._0_16_,0);
          v144[0xe] = v70[7];
          v144[0xf] = v70[0xf];
          v71._2_14_ = SUB1614(v144._0_16_,2);
          v71._0_2_ = CONCAT11(SUB161(v55._0_16_,0),v59);
          v83._4_12_ = SUB1612(v144._0_16_,4);
          v83._0_4_ = CONCAT13(SUB161(v55._0_16_,1),SUB163(v71._0_16_,0));
          v94._6_10_ = SUB1610(v144._0_16_,6);
          v94._0_6_ = CONCAT15(SUB161(v55._0_16_,2),SUB165(v83._0_16_,0));
          v106._8_8_ = SUB168(v144._0_16_,8);
          v106._0_8_ = CONCAT17(SUB161(v55._0_16_,3),SUB167(v94._0_16_,0));
          v114._10_6_ = SUB166(v144._0_16_,10);
          v114._0_9_ = SUB169(v106._0_16_,0);
          v114[9] = SUB161(v55._0_16_,4);
          v126._12_4_ = SUB164(v144._0_16_,0xc);
          v126._0_11_ = SUB1611(v114._0_16_,0);
          v126[0xb] = SUB161(v55._0_16_,5);
          v138._14_2_ = SUB162(v144._0_16_,0xe);
          v138._0_13_ = SUB1613(v126._0_16_,0);
          v138[0xd] = SUB161(v55._0_16_,6);
          v150._0_15_ = SUB1615(v138._0_16_,0);
          v150[0xf] = SUB161(v55._0_16_,7);
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,v48,v71._0_2_ + ((v83._0_4_ as u32) >> 0x10) as i16 + ((v94._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v106._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v55._0_16_,4),v70[4]) + CONCAT11(SUB161(v55._0_16_,5),v70[5]) + CONCAT11(SUB161(v55._0_16_,6),v70[6]) + SUB162(v150._0_16_,0xe),0) as *mut [u8; 16];
          a1 = v41;
          v206._0_16_ = v8._0_16_;
          v207._0_16_ = v10._0_16_;
        }
        else {
          a1 = core::ptr::null_mut__;
        }
        v56 = -(v174 == 0x43) & -(v190 == 0x3a) & v2;
        v63[1] = -(v175 == 0x43) & -(v191 == 0x3a) & v11;
        v63[2] = -(v176 == 0x43) & -(v192 == 0x3a) & v12;
        v63[3] = -(v177 == 0x43) & -(v193 == 0x3a) & v13;
        v63[4] = -(v178 == 0x43) & -(v194 == 0x3a) & v14;
        v63[5] = -(v179 == 0x43) & -(v195 == 0x3a) & v15;
        v63[6] = -(v180 == 0x43) & -(v196 == 0x3a) & v16;
        v63[7] = -(v181 == 0x43) & -(v197 == 0x3a) & v17;
        v63[8] = -(v182 == 0x43) & -(v198 == 0x3a) & v18;
        v63[9] = -(v183 == 0x43) & -(v199 == 0x3a) & v19;
        v63[10] = -(v184 == 0x43) & -(v200 == 0x3a) & v20;
        v63[0xb] = -(v185 == 0x43) & -(v201 == 0x3a) & v21;
        v63[0xc] = -(v186 == 0x43) & -(v202 == 0x3a) & v22;
        v63[0xd] = -(v187 == 0x43) & -(v203 == 0x3a) & v23;
        v63[0xe] = -(v188 == 0x43) & -(v204 == 0x3a) & v24;
        v63[0xf] = -(v189 == 0x43) & -(v205 == 0x3a) & v25;
        v55._0_16_ = NEON_ext(v63._0_16_,v63._0_16_,8,1);
        v76._0_4_ = (v63[1] as u32) << 0x10;
        v76._5_11_ = SUB1611(v63._0_16_,5);
        v76[4] = v63[2];
        v89._7_9_ = SUB169(v63._0_16_,7);
        v89._0_6_ = SUB166(v76._0_16_,0);
        v89[6] = v63[3];
        v101._9_7_ = SUB167(v63._0_16_,9);
        v101._0_8_ = SUB168(v89._0_16_,0);
        v101[8] = v63[4];
        v117._11_5_ = SUB165(v63._0_16_,0xb);
        v117._0_10_ = SUB1610(v101._0_16_,0);
        v117[10] = v63[5];
        v129._13_3_ = SUB163(v63._0_16_,0xd);
        v129._0_12_ = SUB1612(v117._0_16_,0);
        v129[0xc] = v63[6];
        v141._0_14_ = SUB1614(v129._0_16_,0);
        v141[0xe] = v63[7];
        v141[0xf] = v63[0xf];
        v64._2_14_ = SUB1614(v141._0_16_,2);
        v64._0_2_ = CONCAT11(SUB161(v55._0_16_,0),v56);
        v77._4_12_ = SUB1612(v141._0_16_,4);
        v77._0_4_ = CONCAT13(SUB161(v55._0_16_,1),SUB163(v64._0_16_,0));
        v88._6_10_ = SUB1610(v141._0_16_,6);
        v88._0_6_ = CONCAT15(SUB161(v55._0_16_,2),SUB165(v77._0_16_,0));
        v100._8_8_ = SUB168(v141._0_16_,8);
        v100._0_8_ = CONCAT17(SUB161(v55._0_16_,3),SUB167(v88._0_16_,0));
        v111._10_6_ = SUB166(v141._0_16_,10);
        v111._0_9_ = SUB169(v100._0_16_,0);
        v111[9] = SUB161(v55._0_16_,4);
        v123._12_4_ = SUB164(v141._0_16_,0xc);
        v123._0_11_ = SUB1611(v111._0_16_,0);
        v123[0xb] = SUB161(v55._0_16_,5);
        v135._14_2_ = SUB162(v141._0_16_,0xe);
        v135._0_13_ = SUB1613(v123._0_16_,0);
        v135[0xd] = SUB161(v55._0_16_,6);
        v147._0_15_ = SUB1615(v135._0_16_,0);
        v147[0xf] = SUB161(v55._0_16_,7);
        v65 = v64._0_2_ + ((v77._0_4_ as u32) >> 0x10) as i16 + ((v88._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v100._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v55._0_16_,4),v63[4]) + CONCAT11(SUB161(v55._0_16_,5),v63[5]) + CONCAT11(SUB161(v55._0_16_,6),v63[6]) + SUB162(v147._0_16_,0xe);
        if v65 != 0 {
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v48[0x10],v65,a1) as *mut [u8; 16];
          a1 = ((a1 as u32 | v41 as u32) as u64) as *mut [u8; 16];
          v206._0_16_ = v8._0_16_;
          v207._0_16_ = v10._0_16_;
        }
        v57 = -(SUB161(v66._0_16_,0) == b'C') & -(v158 == 0x3a) & v2;
        v66[1] = -(SUB161(v66._0_16_,1) == b'C') & -(v159 == 0x3a) & v11;
        v66[2] = -(SUB161(v66._0_16_,2) == b'C') & -(v160 == 0x3a) & v12;
        v66[3] = -(SUB161(v66._0_16_,3) == b'C') & -(v161 == 0x3a) & v13;
        v66[4] = -(SUB161(v66._0_16_,4) == b'C') & -(v162 == 0x3a) & v14;
        v66[5] = -(SUB161(v66._0_16_,5) == b'C') & -(v163 == 0x3a) & v15;
        v66[6] = -(SUB161(v66._0_16_,6) == b'C') & -(v164 == 0x3a) & v16;
        v66[7] = -(SUB161(v66._0_16_,7) == b'C') & -(v165 == 0x3a) & v17;
        v66[8] = -(SUB161(v66._0_16_,8) == b'C') & -(v166 == 0x3a) & v18;
        v66[9] = -(SUB161(v66._0_16_,9) == b'C') & -(v167 == 0x3a) & v19;
        v66[10] = -(SUB161(v66._0_16_,10) == b'C') & -(v168 == 0x3a) & v20;
        v66[0xb] = -(SUB161(v66._0_16_,0xb) == b'C') & -(v169 == 0x3a) & v21;
        v66[0xc] = -(SUB161(v66._0_16_,0xc) == b'C') & -(v170 == 0x3a) & v22;
        v66[0xd] = -(SUB161(v66._0_16_,0xd) == b'C') & -(v171 == 0x3a) & v23;
        v66[0xe] = -(SUB161(v66._0_16_,0xe) == b'C') & -(v172 == 0x3a) & v24;
        v66[0xf] = -(SUB161(v66._0_16_,0xf) == b'C') & -(v173 == 0x3a) & v25;
        v55._0_16_ = NEON_ext(v66._0_16_,v66._0_16_,8,1);
        v78._0_4_ = (v66[1] as u32) << 0x10;
        v78._5_11_ = SUB1611(v66._0_16_,5);
        v78[4] = v66[2];
        v91._7_9_ = SUB169(v66._0_16_,7);
        v91._0_6_ = SUB166(v78._0_16_,0);
        v91[6] = v66[3];
        v103._9_7_ = SUB167(v66._0_16_,9);
        v103._0_8_ = SUB168(v91._0_16_,0);
        v103[8] = v66[4];
        v118._11_5_ = SUB165(v66._0_16_,0xb);
        v118._0_10_ = SUB1610(v103._0_16_,0);
        v118[10] = v66[5];
        v130._13_3_ = SUB163(v66._0_16_,0xd);
        v130._0_12_ = SUB1612(v118._0_16_,0);
        v130[0xc] = v66[6];
        v142._0_14_ = SUB1614(v130._0_16_,0);
        v142[0xe] = v66[7];
        v142[0xf] = v66[0xf];
        v67._2_14_ = SUB1614(v142._0_16_,2);
        v67._0_2_ = CONCAT11(SUB161(v55._0_16_,0),v57);
        v79._4_12_ = SUB1612(v142._0_16_,4);
        v79._0_4_ = CONCAT13(SUB161(v55._0_16_,1),SUB163(v67._0_16_,0));
        v90._6_10_ = SUB1610(v142._0_16_,6);
        v90._0_6_ = CONCAT15(SUB161(v55._0_16_,2),SUB165(v79._0_16_,0));
        v102._8_8_ = SUB168(v142._0_16_,8);
        v102._0_8_ = CONCAT17(SUB161(v55._0_16_,3),SUB167(v90._0_16_,0));
        v112._10_6_ = SUB166(v142._0_16_,10);
        v112._0_9_ = SUB169(v102._0_16_,0);
        v112[9] = SUB161(v55._0_16_,4);
        v124._12_4_ = SUB164(v142._0_16_,0xc);
        v124._0_11_ = SUB1611(v112._0_16_,0);
        v124[0xb] = SUB161(v55._0_16_,5);
        v136._14_2_ = SUB162(v142._0_16_,0xe);
        v136._0_13_ = SUB1613(v124._0_16_,0);
        v136[0xd] = SUB161(v55._0_16_,6);
        v148._0_15_ = SUB1615(v136._0_16_,0);
        v148[0xf] = SUB161(v55._0_16_,7);
        v65 = v67._0_2_ + ((v79._0_4_ as u32) >> 0x10) as i16 + ((v90._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v102._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v55._0_16_,4),v66[4]) + CONCAT11(SUB161(v55._0_16_,5),v66[5]) + CONCAT11(SUB161(v55._0_16_,6),v66[6]) + SUB162(v148._0_16_,0xe);
        if v65 != 0 {
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v48[0x20],v65,a1) as *mut [u8; 16];
          a1 = ((a1 as u32 | v41 as u32) as u64) as *mut [u8; 16];
          v206._0_16_ = v8._0_16_;
          v207._0_16_ = v10._0_16_;
        }
        v58 = -(SUB161(v10._0_16_,0) == b'C') & -(SUB161(v8._0_16_,0) == b':') & v2;
        v68[1] = -(SUB161(v10._0_16_,1) == b'C') & -(SUB161(v8._0_16_,1) == b':') & v11;
        v68[2] = -(SUB161(v10._0_16_,2) == b'C') & -(SUB161(v8._0_16_,2) == b':') & v12;
        v68[3] = -(SUB161(v10._0_16_,3) == b'C') & -(SUB161(v8._0_16_,3) == b':') & v13;
        v68[4] = -(SUB161(v10._0_16_,4) == b'C') & -(SUB161(v8._0_16_,4) == b':') & v14;
        v68[5] = -(SUB161(v10._0_16_,5) == b'C') & -(SUB161(v8._0_16_,5) == b':') & v15;
        v68[6] = -(SUB161(v10._0_16_,6) == b'C') & -(SUB161(v8._0_16_,6) == b':') & v16;
        v68[7] = -(SUB161(v10._0_16_,7) == b'C') & -(SUB161(v8._0_16_,7) == b':') & v17;
        v68[8] = -(SUB161(v10._0_16_,8) == b'C') & -(SUB161(v8._0_16_,8) == b':') & v18;
        v68[9] = -(SUB161(v10._0_16_,9) == b'C') & -(SUB161(v8._0_16_,9) == b':') & v19;
        v68[10] = -(SUB161(v10._0_16_,10) == b'C') & -(SUB161(v8._0_16_,10) == b':') & v20;
        v68[0xb] = -(SUB161(v10._0_16_,0xb) == b'C') & -(SUB161(v8._0_16_,0xb) == b':') & v21;
        v68[0xc] = -(SUB161(v10._0_16_,0xc) == b'C') & -(SUB161(v8._0_16_,0xc) == b':') & v22;
        v68[0xd] = -(SUB161(v10._0_16_,0xd) == b'C') & -(SUB161(v8._0_16_,0xd) == b':') & v23;
        v68[0xe] = -(SUB161(v10._0_16_,0xe) == b'C') & -(SUB161(v8._0_16_,0xe) == b':') & v24;
        v68[0xf] = -(SUB161(v10._0_16_,0xf) == b'C') & -(SUB161(v8._0_16_,0xf) == b':') & v25;
        v10._0_16_ = NEON_ext(v68._0_16_,v68._0_16_,8,1);
        v80._0_4_ = (v68[1] as u32) << 0x10;
        v80._5_11_ = SUB1611(v68._0_16_,5);
        v80[4] = v68[2];
        v93._7_9_ = SUB169(v68._0_16_,7);
        v93._0_6_ = SUB166(v80._0_16_,0);
        v93[6] = v68[3];
        v105._9_7_ = SUB167(v68._0_16_,9);
        v105._0_8_ = SUB168(v93._0_16_,0);
        v105[8] = v68[4];
        v119._11_5_ = SUB165(v68._0_16_,0xb);
        v119._0_10_ = SUB1610(v105._0_16_,0);
        v119[10] = v68[5];
        v131._13_3_ = SUB163(v68._0_16_,0xd);
        v131._0_12_ = SUB1612(v119._0_16_,0);
        v131[0xc] = v68[6];
        v143._0_14_ = SUB1614(v131._0_16_,0);
        v143[0xe] = v68[7];
        v143[0xf] = v68[0xf];
        v69._2_14_ = SUB1614(v143._0_16_,2);
        v69._0_2_ = CONCAT11(SUB161(v10._0_16_,0),v58);
        v81._4_12_ = SUB1612(v143._0_16_,4);
        v81._0_4_ = CONCAT13(SUB161(v10._0_16_,1),SUB163(v69._0_16_,0));
        v92._6_10_ = SUB1610(v143._0_16_,6);
        v92._0_6_ = CONCAT15(SUB161(v10._0_16_,2),SUB165(v81._0_16_,0));
        v104._8_8_ = SUB168(v143._0_16_,8);
        v104._0_8_ = CONCAT17(SUB161(v10._0_16_,3),SUB167(v92._0_16_,0));
        v113._10_6_ = SUB166(v143._0_16_,10);
        v113._0_9_ = SUB169(v104._0_16_,0);
        v113[9] = SUB161(v10._0_16_,4);
        v125._12_4_ = SUB164(v143._0_16_,0xc);
        v125._0_11_ = SUB1611(v113._0_16_,0);
        v125[0xb] = SUB161(v10._0_16_,5);
        v137._14_2_ = SUB162(v143._0_16_,0xe);
        v137._0_13_ = SUB1613(v125._0_16_,0);
        v137[0xd] = SUB161(v10._0_16_,6);
        v149._0_15_ = SUB1615(v137._0_16_,0);
        v149[0xf] = SUB161(v10._0_16_,7);
        v65 = v69._0_2_ + ((v81._0_4_ as u32) >> 0x10) as i16 + ((v92._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v104._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v10._0_16_,4),v68[4]) + CONCAT11(SUB161(v10._0_16_,5),v68[5]) + CONCAT11(SUB161(v10._0_16_,6),v68[6]) + SUB162(v149._0_16_,0xe);
        if v65 != 0 {
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v48[0x30],v65,a1) as *mut [u8; 16];
          a1 = ((a1 as u32 | v41 as u32) as u64) as *mut [u8; 16];
        }
        v45 = &mut v48[0x40];
        if v47 <= &mut v48[0x97] {
          break;
        }
        v48 = &mut v48[0x40];
        v45 = v48;
        if !(a1 as u64 & 1 == 0) {
          break;
        }
      }
    }
    else {
      a1 = core::ptr::null_mut__;
      v45 = core::ptr::null_mut__;
      v46 = v50;
    }
    v25 = dat_10774e81f;
    v24 = dat_10774e81e;
    v23 = dat_10774e81d;
    v22 = dat_10774e81c;
    v21 = dat_10774e81b;
    v20 = dat_10774e81a;
    v19 = dat_10774e819;
    v18 = dat_10774e818;
    v17 = dat_10774e817;
    v16 = dat_10774e816;
    v15 = dat_10774e815;
    v14 = dat_10774e814;
    v13 = dat_10774e813;
    v12 = dat_10774e812;
    v11 = dat_10774e811;
    v2 = dat_10774e810;
    if (a1 as u64 & 1 == 0 && (&mut v45[0x27] < v47)) {
      v207[1] = dat_10774e811;
      v207[0] = dat_10774e810;
      v207[2] = dat_10774e812;
      v207[3] = dat_10774e813;
      v207[4] = dat_10774e814;
      v207[5] = dat_10774e815;
      v207[6] = dat_10774e816;
      v207[7] = dat_10774e817;
      v207[9] = dat_10774e819;
      v207[8] = dat_10774e818;
      v207[10] = dat_10774e81a;
      v207[0xb] = dat_10774e81b;
      v207[0xc] = dat_10774e81c;
      v207[0xd] = dat_10774e81d;
      v207[0xe] = dat_10774e81e;
      v207[0xf] = dat_10774e81f;
      loop {
        v1 = &mut v27[v45 as i64];
        v52[0] = -(*v1 == 0x43) & -(v1[0x17] == 0x3a);
        v52[1] = -(v1[1] == 0x43) & -(v1[0x18] == 0x3a);
        v52[2] = -(v1[2] == 0x43) & -(v1[0x19] == 0x3a);
        v52[3] = -(v1[3] == 0x43) & -(v1[0x1a] == 0x3a);
        v52[4] = -(v1[4] == 0x43) & -(v1[0x1b] == 0x3a);
        v52[5] = -(v1[5] == 0x43) & -(v1[0x1c] == 0x3a);
        v52[6] = -(v1[6] == 0x43) & -(v1[0x1d] == 0x3a);
        v52[7] = -(v1[7] == 0x43) & -(v1[0x1e] == 0x3a);
        v52[8] = -(v1[8] == 0x43) & -(v1[0x1f] == 0x3a);
        v52[9] = -(v1[9] == 0x43) & -(v1[0x20] == 0x3a);
        v52[10] = -(v1[10] == 0x43) & -(v1[0x21] == 0x3a);
        v52[0xb] = -(v1[0xb] == 0x43) & -(v1[0x22] == 0x3a);
        v52[0xc] = -(v1[0xc] == 0x43) & -(v1[0x23] == 0x3a);
        v52[0xd] = -(v1[0xd] == 0x43) & -(v1[0x24] == 0x3a);
        v52[0xe] = -(v1[0xe] == 0x43) & -(v1[0x25] == 0x3a);
        v52[0xf] = -(v1[0xf] == 0x43) & -(v1[0x26] == 0x3a);
        v154._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x26] == 0x3a),CONCAT17(-(v1[0x25] == 0x3a),CONCAT16(-(v1[0x24] == 0x3a),CONCAT15(-(v1[0x23] == 0x3a),CONCAT14(-(v1[0x22] == 0x3a),CONCAT13(-(v1[0x21] == 0x3a),CONCAT12(-(v1[0x20] == 0x3a),CONCAT11(-(v1[0x1f] == 0x3a),-(v1[0x1e] == 0x3a)))))))))) << 0x38,1);
        v154[0] = NEON_umaxv(v52._0_16_,1);
        if SUB164(v154._0_16_,0) & 1 != 0 { // branch-flip
          v53 = v52[0] & v2;
          v61[1] = v52[1] & v11;
          v61[2] = v52[2] & v12;
          v61[3] = v52[3] & v13;
          v61[4] = v52[4] & v14;
          v61[5] = v52[5] & v15;
          v61[6] = v52[6] & v16;
          v61[7] = v52[7] & v17;
          v61[8] = v52[8] & v18;
          v61[9] = v52[9] & v19;
          v61[10] = v52[10] & v20;
          v61[0xb] = v52[0xb] & v21;
          v61[0xc] = v52[0xc] & v22;
          v61[0xd] = v52[0xd] & v23;
          v61[0xe] = v52[0xe] & v24;
          v61[0xf] = v52[0xf] & v25;
          v10._0_16_ = NEON_ext(v61._0_16_,v61._0_16_,8,1);
          v74._0_4_ = (v61[1] as u32) << 0x10;
          v74._5_11_ = SUB1611(v61._0_16_,5);
          v74[4] = v61[2];
          v87._7_9_ = SUB169(v61._0_16_,7);
          v87._0_6_ = SUB166(v74._0_16_,0);
          v87[6] = v61[3];
          v99._9_7_ = SUB167(v61._0_16_,9);
          v99._0_8_ = SUB168(v87._0_16_,0);
          v99[8] = v61[4];
          v116._11_5_ = SUB165(v61._0_16_,0xb);
          v116._0_10_ = SUB1610(v99._0_16_,0);
          v116[10] = v61[5];
          v128._13_3_ = SUB163(v61._0_16_,0xd);
          v128._0_12_ = SUB1612(v116._0_16_,0);
          v128[0xc] = v61[6];
          v140._0_14_ = SUB1614(v128._0_16_,0);
          v140[0xe] = v61[7];
          v140[0xf] = v61[0xf];
          v62._2_14_ = SUB1614(v140._0_16_,2);
          v62._0_2_ = CONCAT11(SUB161(v10._0_16_,0),v53);
          v75._4_12_ = SUB1612(v140._0_16_,4);
          v75._0_4_ = CONCAT13(SUB161(v10._0_16_,1),SUB163(v62._0_16_,0));
          v86._6_10_ = SUB1610(v140._0_16_,6);
          v86._0_6_ = CONCAT15(SUB161(v10._0_16_,2),SUB165(v75._0_16_,0));
          v98._8_8_ = SUB168(v140._0_16_,8);
          v98._0_8_ = CONCAT17(SUB161(v10._0_16_,3),SUB167(v86._0_16_,0));
          v110._10_6_ = SUB166(v140._0_16_,10);
          v110._0_9_ = SUB169(v98._0_16_,0);
          v110[9] = SUB161(v10._0_16_,4);
          v122._12_4_ = SUB164(v140._0_16_,0xc);
          v122._0_11_ = SUB1611(v110._0_16_,0);
          v122[0xb] = SUB161(v10._0_16_,5);
          v134._14_2_ = SUB162(v140._0_16_,0xe);
          v134._0_13_ = SUB1613(v122._0_16_,0);
          v134[0xd] = SUB161(v10._0_16_,6);
          v146._0_15_ = SUB1615(v134._0_16_,0);
          v146[0xf] = SUB161(v10._0_16_,7);
          a1 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,v45,v62._0_2_ + ((v75._0_4_ as u32) >> 0x10) as i16 + ((v86._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v98._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v10._0_16_,4),v61[4]) + CONCAT11(SUB161(v10._0_16_,5),v61[5]) + CONCAT11(SUB161(v10._0_16_,6),v61[6]) + SUB162(v146._0_16_,0xe),0) as *mut [u8; 16];
          v41 = a1;
        }
        else {
          a1 = core::ptr::null_mut__;
        }
        if v47 <= &mut v45[0x37] {
          break;
        }
        v45 = &mut v45[0x10];
        if !(a1 as u64 & 1 == 0) {
          break;
        }
      }
    }
    v45 = &mut v27[&mut v47[-0x27] as i64];
    v54[0] = -(*v45 == 0x43) & -(v45[0x17] == 0x3a);
    v54[1] = -(v45[1] == 0x43) & -(v45[0x18] == 0x3a);
    v54[2] = -(v45[2] == 0x43) & -(v45[0x19] == 0x3a);
    v54[3] = -(v45[3] == 0x43) & -(v45[0x1a] == 0x3a);
    v54[4] = -(v45[4] == 0x43) & -(v45[0x1b] == 0x3a);
    v54[5] = -(v45[5] == 0x43) & -(v45[0x1c] == 0x3a);
    v54[6] = -(v45[6] == 0x43) & -(v45[0x1d] == 0x3a);
    v54[7] = -(v45[7] == 0x43) & -(v45[0x1e] == 0x3a);
    v54[8] = -(v45[8] == 0x43) & -(v45[0x1f] == 0x3a);
    v54[9] = -(v45[9] == 0x43) & -(v45[0x20] == 0x3a);
    v54[10] = -(v45[10] == 0x43) & -(v45[0x21] == 0x3a);
    v54[0xb] = -(v45[0xb] == 0x43) & -(v45[0x22] == 0x3a);
    v54[0xc] = -(v45[0xc] == 0x43) & -(v45[0x23] == 0x3a);
    v54[0xd] = -(v45[0xd] == 0x43) & -(v45[0x24] == 0x3a);
    v54[0xe] = -(v45[0xe] == 0x43) & -(v45[0x25] == 0x3a);
    v54[0xf] = -(v45[0xf] == 0x43) & -(v45[0x26] == 0x3a);
    v155._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v45[0x26] == 0x3a),CONCAT17(-(v45[0x25] == 0x3a),CONCAT16(-(v45[0x24] == 0x3a),CONCAT15(-(v45[0x23] == 0x3a),CONCAT14(-(v45[0x22] == 0x3a),CONCAT13(-(v45[0x21] == 0x3a),CONCAT12(-(v45[0x20] == 0x3a),CONCAT11(-(v45[0x1f] == 0x3a),-(v45[0x1e] == 0x3a)))))))))) << 0x38,1);
    v155[0] = NEON_umaxv(v54._0_16_,1);
    v49 = 0x10774e000 as *mut u8; // branch-flip
    v50 = v46;
    if SUB164(v155._0_16_,0) & 1 != 0 {
      v60 = v54[0] & dat_10774e810;
      v72[1] = v54[1] & dat_10774e811;
      v72[2] = v54[2] & dat_10774e812;
      v72[3] = v54[3] & dat_10774e813;
      v72[4] = v54[4] & dat_10774e814;
      v72[5] = v54[5] & dat_10774e815;
      v72[6] = v54[6] & dat_10774e816;
      v72[7] = v54[7] & dat_10774e817;
      v72[8] = v54[8] & dat_10774e818;
      v72[9] = v54[9] & dat_10774e819;
      v72[10] = v54[10] & dat_10774e81a;
      v72[0xb] = v54[0xb] & dat_10774e81b;
      v72[0xc] = v54[0xc] & dat_10774e81c;
      v72[0xd] = v54[0xd] & dat_10774e81d;
      v72[0xe] = v54[0xe] & dat_10774e81e;
      v72[0xf] = v54[0xf] & dat_10774e81f;
      v10._0_16_ = NEON_ext(v72._0_16_,v72._0_16_,8,1);
      v84._0_4_ = (v72[1] as u32) << 0x10;
      v84._5_11_ = SUB1611(v72._0_16_,5);
      v84[4] = v72[2];
      v97._7_9_ = SUB169(v72._0_16_,7);
      v97._0_6_ = SUB166(v84._0_16_,0);
      v97[6] = v72[3];
      v109._9_7_ = SUB167(v72._0_16_,9);
      v109._0_8_ = SUB168(v97._0_16_,0);
      v109[8] = v72[4];
      v121._11_5_ = SUB165(v72._0_16_,0xb);
      v121._0_10_ = SUB1610(v109._0_16_,0);
      v121[10] = v72[5];
      v133._13_3_ = SUB163(v72._0_16_,0xd);
      v133._0_12_ = SUB1612(v121._0_16_,0);
      v133[0xc] = v72[6];
      v145._0_14_ = SUB1614(v133._0_16_,0);
      v145[0xe] = v72[7];
      v145[0xf] = v72[0xf];
      v73._2_14_ = SUB1614(v145._0_16_,2);
      v73._0_2_ = CONCAT11(SUB161(v10._0_16_,0),v60);
      v85._4_12_ = SUB1612(v145._0_16_,4);
      v85._0_4_ = CONCAT13(SUB161(v10._0_16_,1),SUB163(v73._0_16_,0));
      v96._6_10_ = SUB1610(v145._0_16_,6);
      v96._0_6_ = CONCAT15(SUB161(v10._0_16_,2),SUB165(v85._0_16_,0));
      v108._8_8_ = SUB168(v145._0_16_,8);
      v108._0_8_ = CONCAT17(SUB161(v10._0_16_,3),SUB167(v96._0_16_,0));
      v115._10_6_ = SUB166(v145._0_16_,10);
      v115._0_9_ = SUB169(v108._0_16_,0);
      v115[9] = SUB161(v10._0_16_,4);
      v127._12_4_ = SUB164(v145._0_16_,0xc);
      v127._0_11_ = SUB1611(v115._0_16_,0);
      v127[0xb] = SUB161(v10._0_16_,5);
      v139._14_2_ = SUB162(v145._0_16_,0xe);
      v139._0_13_ = SUB1613(v127._0_16_,0);
      v139[0xd] = SUB161(v10._0_16_,6);
      v151._0_15_ = SUB1615(v139._0_16_,0);
      v151[0xf] = SUB161(v10._0_16_,7);
      v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v47[-0x27],v73._0_2_ + ((v85._0_4_ as u32) >> 0x10) as i16 + ((v96._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v108._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v10._0_16_,4),v72[4]) + CONCAT11(SUB161(v10._0_16_,5),v72[5]) + CONCAT11(SUB161(v10._0_16_,6),v72[6]) + SUB162(v151._0_16_,0xe),a1) as *mut [u8; 16];
      if (a1 as u32 | v41 as u32) & 1 == 0 {
        /* kuna: unstructured goto to label_103566748 */ panic!("kuna: unstructured goto to label_103566748");
      }
    }
    else if a1 as u64 & 1 == 0 {
      /* kuna: unstructured goto to label_103566748 */ panic!("kuna: unstructured goto to label_103566748");
    }
// label_1035668b0:
    v47 = 0x1b as *mut u8;
// label_1035668b4:
    v40 = v28._0_8_ - 0xf;
    if v28._0_8_ <= 0xe {
      v40 = 2;
    }
    match v40 {
      0 => {
        if v28._8_8_ as *mut u8 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
        }
        v46 = v33;
        v45 = v28._8_8_ as *mut u8;
      }
      1 | 5 | 8 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33) as *mut [u8; 16];
          }
        }
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      2 => {
        if 0x19 <= (v37 as u8) {
          v40 = *v35;
          *v35 = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v35) as *mut [u8; 16];
          }
        }
        if (v34 != 0xffffffffffffffff as *mut i64 && (v34 != core::ptr::null_mut__)) {
          v41 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32._0_8_,v34,1) as *mut [u8; 16];
        }
        if v33 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
        }
        v46 = v220;
        v45 = v33;
      }
      3 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33) as *mut [u8; 16];
          }
        }
        if 2 <= (v221 as u64 & 3) - 2 && v221 & 3 != 0 {
          v36 = (CONCAT71(v222,v221) + -1) as *mut u8;
          v29[0] = 3;
          v41 = __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v36) as *mut [u8; 16];
        }
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      4 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33);
          }
        }
        v39 = CONCAT71(v222,v221) as *mut i64;
        v40 = *v39;
        if v40 != 1 {
          /* kuna: unstructured goto to label_103566b3c */ panic!("kuna: unstructured goto to label_103566b3c");
        }
// label_103566cc8:
        v43 = v39[1] & 3;
        if 2 <= v43 - 2 && v43 != 0 {
          v36 = (v39[1] - 1) as *mut u8;
          v29[0] = 3;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v36);
        }
        /* kuna: unstructured goto to label_103566d04 */ panic!("kuna: unstructured goto to label_103566d04");
      }
      6 => {
        if 0x19 <= v221 {
          v40 = *v34;
          *v34 = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v34);
          }
        }
        if v28._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v28._8_8_,1);
        }
        v41 = __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v32[8]) as *mut [u8; 16];
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      7 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33);
          }
        }
        v39 = CONCAT71(v222,v221) as *mut i64;
        v40 = *v39;
        if v40 == 1 {
          /* kuna: unstructured goto to label_103566cc8 */ panic!("kuna: unstructured goto to label_103566cc8");
        }
// label_103566b3c:
        if (v40 == 0 && (v39[2] != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[1],v39[2],1);
        }
// label_103566d04:
        v41 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x28,8) as *mut [u8; 16];
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      9 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33) as *mut [u8; 16];
          }
        }
        if 0x19 <= v221 {
          v40 = *v34;
          *v34 = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v34) as *mut [u8; 16];
          }
        }
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      _ => {
        v41 = __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28 as u64 | 8) as *mut [u8; 16];
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      
    }
    v41 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v45,1) as *mut [u8; 16];
  }
// label_103566e5c:
  *a0 = v47 as u64;
  a0[1] = v41 as u64;
  a0[2] = v216 as u64;
  a0[3] = v217 as u64;
  a0[4] = v218;
  a0[5] = v219 as u64;
  a0[6] = v208;
  a0[7] = v209;
  a0[8] = v210;
  a0[9] = v211;
  v4._8_8_ = v213 as u64;
  v4._0_8_ = v212;
  v5._8_8_ = v215;
  v5._0_8_ = v214;
  *(&mut a0[10] as *mut [u8; 16]) = v4._0_16_;
  *(&mut a0[0xc] as *mut [u8; 16]) = v5._0_16_;
  if v26 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v26,1);
    return;
  }
  return;
// label_103566f24:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_103566f30:
  v51 = v31._8_8_;
  v41 = __RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse(&mut v48[v207._0_8_],v206._0_8_) as *mut [u8; 16];
  v42 = v41 as u32 & 0xff;
  /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
}
