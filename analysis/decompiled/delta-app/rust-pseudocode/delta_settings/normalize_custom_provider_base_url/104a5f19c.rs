// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::normalize_custom_provider_base_url
// Address: 0x104a5f19c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(mut a0: *mut u64) // return-dupe x2
{
  let mut v1: *mut [u8; 16]; // x8
  let mut v2: u8; // b1 | b4 | ram 0x10774e810 | stack - 0x180 | w10 | w11
  let mut v3: u8; // h1 | h4 | ram 0x10774e811 | stack - 0x17f | w10 | w12 | w13 | w9
  let mut v4: [u8; 7]; // tmp
  let mut v5: [u8; 16]; // d0 | q0 | q1 | stack - 0x128 | stack - 0x130 | stack - 0xd0 | stack - 0xd7 | stack - 0xd8 | x1
  let mut v6: u8; // ram 0x10774e812 | s1 | s4 | stack - 0x17e
  let mut v7: u8; // ram 0x10774e813 | s1 | s4 | stack - 0x17d
  let mut v8: u8; // d1 | d4 | ram 0x10774e814 | stack - 0x17c
  let mut v9: u8; // d1 | d4 | ram 0x10774e815 | stack - 0x17b
  let mut v10: u8; // d1 | d4 | ram 0x10774e816 | stack - 0x17a
  let mut v11: u8; // d1 | d4 | ram 0x10774e817 | stack - 0x179
  let mut v12: u8; // q1 | q4 | ram 0x10774e818 | stack - 0x178
  let mut v13: u8; // q1 | q4 | ram 0x10774e819 | stack - 0x177
  let mut v14: u8; // q1 | q4 | ram 0x10774e81a | stack - 0x176
  let mut v15: u8; // q1 | q4 | ram 0x10774e81b | stack - 0x175
  let mut v16: u8; // q1 | q4 | ram 0x10774e81c | stack - 0x174
  let mut v17: u8; // q1 | q4 | ram 0x10774e81d | stack - 0x173
  let mut v18: u8; // q1 | q4 | ram 0x10774e81e | stack - 0x172
  let mut v19: u8; // q1 | q4 | ram 0x10774e81f | stack - 0x171
  let mut v20: u8; // stack - 0xe8 | w8
  let mut v21: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x170 | stack - 0xe8 | x0 | x11 | x22
  let mut v22: *mut *mut *mut *mut *mut *mut *mut i32; // d0 | stack - 0x160 | stack - 0x90 | x1 | x22
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x88 | stack - 0x90 | stack - 0xe0 | x1 | x20 | x21 | x8
  let mut v24: *mut *const (); // stack - 0x140 | x1 | x20 | x8
  let mut v25: u8; // stack - 0x61
  let mut v26: i32; // w0
  let mut v27: *mut u8; // x0
  let mut v28: u64; // x0 | x1 | x23
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x90 | x1 | x26
  let mut v30: u64; // x0 | x20 | x3
  let mut v31: u32; // w10 | w12 | w8 | w9
  let mut v32: *mut *const (); // q0 | stack - 0x140 | stack - 0x158 | stack - 0x88 | x0 | x20 | x23 | x24 | x8
  let mut v33: *mut *mut *mut *mut *mut *mut *mut i32; // x8
  let mut v34: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x80 | x10 | x24 | x8
  let mut v35: u32; // w9
  let mut v36: *mut *const (); // q0 | stack - 0x140 | stack - 0x158 | stack - 0x88 | stack - 0xe0 | x0 | x11 | x20 | x23 | x24 | x25 | x8 | x9
  let mut v37: *mut *const (); // x10 | x12
  let mut v38: u32; // w11 | w13
  let mut v39: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x170 | stack - 0x80 | stack - 0xe8 | x0 | x1 | x10 | x11 | x22
  let mut v40: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x138 | stack - 0x150 | stack - 0x160 | stack - 0x168 | stack - 0x80 | stack - 0xe0 | x1 | x21 | x8
  let mut v41: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x160 | stack - 0x170 | stack - 0x90 | stack - 0xe8 | x0 | x1 | x11 | x22
  let mut v42: *mut (); // x0 | x23
  let mut v43: *mut *const (); // stack - 0xe0 | x23 | x24
  let mut v44: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v45: u8; // b0 | tmps1
  let mut v46: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v47: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2 | x1:x0
  let mut v48: u8; // b0 | tmps1
  let mut v49: u8; // b0 | tmps1
  let mut v50: u8; // b0 | tmps1
  let mut v51: u8; // b0 | tmps1
  let mut v52: u8; // b0 | tmps1
  let mut v53: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v54: [u8; 16]; // h0 | q0
  let mut v55: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v56: [u8; 16]; // h0 | q0
  let mut v57: i16; // h0 | w2
  let mut v58: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x1b0 | tmpd1 | tmpq1 | tmps1
  let mut v59: [u8; 16]; // h0 | q0
  let mut v60: [u8; 16]; // d0 | h0 | q0 | q5 | s0 | stack - 0x180 | tmpd1 | tmpq1 | tmps1
  let mut v61: [u8; 16]; // h0 | q0 | q6 | stack - 0x190
  let mut v62: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v63: [u8; 16]; // h0 | q0
  let mut v64: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v65: [u8; 16]; // h0 | q0
  let mut v66: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v67: [u8; 16]; // q0 | s0
  let mut v68: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v69: [u8; 16]; // q0 | s0
  let mut v70: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v71: [u8; 16]; // q0 | s0
  let mut v72: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v73: [u8; 16]; // q0 | s0
  let mut v74: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v75: [u8; 16]; // q0 | s0
  let mut v76: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v77: [u8; 16]; // q0 | s0
  let mut v78: [u8; 16]; // d0 | q0
  let mut v79: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v80: [u8; 16]; // d0 | q0
  let mut v81: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v82: [u8; 16]; // d0 | q0
  let mut v83: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v84: [u8; 16]; // d0 | q0
  let mut v85: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v86: [u8; 16]; // d0 | q0
  let mut v87: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v88: [u8; 16]; // d0 | q0
  let mut v89: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v90: [u8; 16]; // d0 | q0
  let mut v91: [u8; 16]; // d0 | q0 | tmpd1
  let mut v92: [u8; 16]; // d0 | q0
  let mut v93: [u8; 16]; // d0 | q0 | tmpd1
  let mut v94: [u8; 16]; // d0 | q0
  let mut v95: [u8; 16]; // d0 | q0 | tmpd1
  let mut v96: [u8; 16]; // d0 | q0
  let mut v97: [u8; 16]; // d0 | q0 | tmpd1
  let mut v98: [u8; 16]; // d0 | q0
  let mut v99: [u8; 16]; // d0 | q0 | tmpd1
  let mut v100: [u8; 16]; // d0 | q0
  let mut v101: [u8; 16]; // d0 | q0 | tmpd1
  let mut v102: [u8; 16]; // q0 | tmpd2
  let mut v103: [u8; 16]; // q0 | tmpd2
  let mut v104: [u8; 16]; // q0 | tmpd2
  let mut v105: [u8; 16]; // q0 | tmpd2
  let mut v106: [u8; 16]; // q0 | tmpd2
  let mut v107: [u8; 16]; // q0 | tmpd2
  let mut v108: [u8; 16]; // d0 | q0 | tmpd1
  let mut v109: [u8; 16]; // d0 | q0 | tmpd1
  let mut v110: [u8; 16]; // d0 | q0 | tmpd1
  let mut v111: [u8; 16]; // d0 | q0 | tmpd1
  let mut v112: [u8; 16]; // d0 | q0 | tmpd1
  let mut v113: [u8; 16]; // d0 | q0 | tmpd1
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // q0 | tmpd2
  let mut v116: [u8; 16]; // q0 | tmpd2
  let mut v117: [u8; 16]; // q0 | tmpd2
  let mut v118: [u8; 16]; // q0 | tmpd2
  let mut v119: [u8; 16]; // q0 | tmpd2
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // d0 | q0 | tmpd1
  let mut v122: [u8; 16]; // d0 | q0 | tmpd1
  let mut v123: [u8; 16]; // d0 | q0 | tmpd1
  let mut v124: [u8; 16]; // d0 | q0 | tmpd1
  let mut v125: [u8; 16]; // d0 | q0 | tmpd1
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // q0 | tmpd2
  let mut v128: [u8; 16]; // q0 | tmpd2
  let mut v129: [u8; 16]; // q0 | tmpd2
  let mut v130: [u8; 16]; // q0 | tmpd2
  let mut v131: [u8; 16]; // q0 | tmpd2
  let mut v132: [u8; 16]; // d0 | q0 | tmpd1
  let mut v133: [u8; 16]; // d0 | q0 | tmpd1
  let mut v134: [u8; 16]; // d0 | q0 | tmpd1
  let mut v135: [u8; 16]; // d0 | q0 | tmpd1
  let mut v136: [u8; 16]; // d0 | q0 | tmpd1
  let mut v137: [u8; 16]; // d0 | q0 | tmpd1
  let mut v138: [u8; 16]; // q0 | tmpd2
  let mut v139: [u8; 16]; // q0 | tmpd2
  let mut v140: [u8; 16]; // q0 | tmpd2
  let mut v141: [u8; 16]; // q0 | tmpd2
  let mut v142: [u8; 16]; // q0 | tmpd2
  let mut v143: [u8; 16]; // q0 | tmpd2
  let mut v144: [u8; 16]; // b1 | q1
  let mut v145: [u8; 16]; // b1 | q1
  let mut v146: [u8; 16]; // b1 | q1
  let mut v147: u8; // d1
  let mut v148: u8; // q1
  let mut v149: u8; // q1
  let mut v150: u8; // q1
  let mut v151: u8; // q1
  let mut v152: u8; // q1
  let mut v153: u8; // q1
  let mut v154: u8; // q1
  let mut v155: u8; // q1
  let mut v156: u8; // b16 | stack - 0x1c0 | w8
  let mut v157: u8; // h16 | stack - 0x1bf
  let mut v158: u8; // s16 | stack - 0x1be
  let mut v159: u8; // s16 | stack - 0x1bd
  let mut v160: u8; // d16 | stack - 0x1bc
  let mut v161: u8; // d16 | stack - 0x1bb
  let mut v162: u8; // d16 | stack - 0x1ba
  let mut v163: u8; // d16 | stack - 0x1b9
  let mut v164: u8; // q16 | stack - 0x1b8
  let mut v165: u8; // q16 | stack - 0x1b7
  let mut v166: u8; // q16 | stack - 0x1b6
  let mut v167: u8; // q16 | stack - 0x1b5
  let mut v168: u8; // q16 | stack - 0x1b4
  let mut v169: u8; // q16 | stack - 0x1b3
  let mut v170: u8; // q16 | stack - 0x1b2
  let mut v171: u8; // q16 | stack - 0x1b1
  let mut v172: u8; // b17 | stack - 0x1d0
  let mut v173: u8; // h17 | stack - 0x1cf
  let mut v174: u8; // s17 | stack - 0x1ce
  let mut v175: u8; // s17 | stack - 0x1cd
  let mut v176: u8; // d17 | stack - 0x1cc
  let mut v177: u8; // d17 | stack - 0x1cb
  let mut v178: u8; // d17 | stack - 0x1ca
  let mut v179: u8; // d17 | stack - 0x1c9
  let mut v180: u8; // q17 | stack - 0x1c8
  let mut v181: u8; // q17 | stack - 0x1c7
  let mut v182: u8; // q17 | stack - 0x1c6
  let mut v183: u8; // q17 | stack - 0x1c5
  let mut v184: u8; // q17 | stack - 0x1c4
  let mut v185: u8; // q17 | stack - 0x1c3
  let mut v186: u8; // q17 | stack - 0x1c2
  let mut v187: u8; // q17 | stack - 0x1c1
  let mut v188: u8; // b18 | stack - 0x1e0
  let mut v189: u8; // h18 | stack - 0x1df
  let mut v190: u8; // s18 | stack - 0x1de
  let mut v191: u8; // s18 | stack - 0x1dd
  let mut v192: u8; // d18 | stack - 0x1dc
  let mut v193: u8; // d18 | stack - 0x1db
  let mut v194: u8; // d18 | stack - 0x1da
  let mut v195: u8; // d18 | stack - 0x1d9
  let mut v196: u8; // q18 | stack - 0x1d8
  let mut v197: u8; // q18 | stack - 0x1d7
  let mut v198: u8; // q18 | stack - 0x1d6
  let mut v199: u8; // q18 | stack - 0x1d5
  let mut v200: u8; // q18 | stack - 0x1d4
  let mut v201: u8; // q18 | stack - 0x1d3
  let mut v202: u8; // q18 | stack - 0x1d2
  let mut v203: u8; // q18 | stack - 0x1d1
  let mut v204: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x160 | stack - 0x168 | stack - 0xe0 | x1 | x21
  let mut v205: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x150 | stack - 0x80 | x21 | x8
  let mut v206: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x138 | x0 | x21
  let mut v207: u32; // stack - 0x114 | w3
  let mut v208: u64; // stack - 0x98 | stack - 0xf0 | x8 | x9
  let mut v209: u8; // stack - 0xe7 | w8
  let mut v210: u8; // stack - 0xe6 | w9
  let mut v211: [u8; 5]; // stack - 0xe5
  let mut v212: u8; // stack - 0xe0
  let mut v213: [u8; 7]; // stack - 0xdf
  let mut v214: u8; // stack - 0xd8
  let mut v215: [u8; 7]; // stack - 0xd7
  let mut v216: u64; // q0 | stack - 0x128 | stack - 0xd0
  let mut v217: u64; // q1 | stack - 0x118 | stack - 0xc0
  let mut v218: u64; // stack - 0x98 | x8 | x9
  let mut v219: *mut *const (); // q0 | stack - 0x158 | stack - 0x88 | x0 | x23
  let mut v220: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x150 | stack - 0x80 | x10 | x8
  let mut v221: u64; // stack - 0x70
  
  v47._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings();
  v19 = dat_10774e81f;
  v18 = dat_10774e81e;
  v17 = dat_10774e81d;
  v16 = dat_10774e81c;
  v15 = dat_10774e81b;
  v14 = dat_10774e81a;
  v13 = dat_10774e819;
  v12 = dat_10774e818;
  v11 = dat_10774e817;
  v10 = dat_10774e816;
  v9 = dat_10774e815;
  v8 = dat_10774e814;
  v7 = dat_10774e813;
  v6 = dat_10774e812;
  v3 = dat_10774e811;
  v2 = dat_10774e810;
  v40 = SUB168(v47._0_16_,8);
  v41 = SUB168(v47._0_16_,0);
  v21 = v41; // branch-flip
  v204 = v40;
  if 4 <= v40 {
    if 0x12 <= v40 { // branch-flip
      v211 = SUB165(v47._0_16_,3);
      v210 = SUB161(v47._0_16_,2);
      v209 = SUB161(v47._0_16_,1);
      v20 = SUB161(v47._0_16_,0);
      v213 = SUB167(v47._0_16_,9);
      v212 = SUB161(v47._0_16_,8);
      v215 = 0x1086b3d;
      v214 = 0x14;
      v216 = 2;
      if 0x43 <= v40 { // branch-flip
        v32 = core::ptr::null_mut__;
        loop {
          v1 = (v41 as i64 + &mut v32[0x20] as i64) as *mut [u8; 16];
          v172 = v1[-1][0];
          v173 = v1[-1][1];
          v174 = v1[-1][2];
          v175 = v1[-1][3];
          v176 = v1[-1][4];
          v177 = v1[-1][5];
          v178 = v1[-1][6];
          v179 = v1[-1][7];
          v180 = v1[-1][8];
          v181 = v1[-1][9];
          v182 = v1[-1][10];
          v183 = v1[-1][0xb];
          v184 = v1[-1][0xc];
          v185 = v1[-1][0xd];
          v186 = v1[-1][0xe];
          v187 = v1[-1][0xf];
          v147 = -(v1[-2][9] == b'/');
          v148 = -(v1[-2][10] == b'/');
          v149 = -(v1[-2][0xb] == b'/');
          v150 = -(v1[-2][0xc] == b'/');
          v151 = -(v1[-2][0xd] == b'/');
          v152 = -(v1[-2][0xe] == b'/');
          v153 = -(v1[-2][0xf] == b'/');
          v154 = -(v1[-1][0] == b'/');
          v155 = -(v1[-1][1] == b'/');
          v47[0] = -(v1[-2][0] == b':') & -(v1[-2][2] == b'/');
          v47[1] = -(v1[-2][1] == b':') & -(v1[-2][3] == b'/');
          v47[2] = -(v1[-2][2] == b':') & -(v1[-2][4] == b'/');
          v47[3] = -(v1[-2][3] == b':') & -(v1[-2][5] == b'/');
          v47[4] = -(v1[-2][4] == b':') & -(v1[-2][6] == b'/');
          v47[5] = -(v1[-2][5] == b':') & -(v1[-2][7] == b'/');
          v47[6] = -(v1[-2][6] == b':') & -(v1[-2][8] == b'/');
          v47[7] = -(v1[-2][7] == b':') & v147;
          v47[8] = -(v1[-2][8] == b':') & v148;
          v47[9] = -(v1[-2][9] == b':') & v149;
          v47[10] = -(v1[-2][10] == b':') & v150;
          v47[0xb] = -(v1[-2][0xb] == b':') & v151;
          v47[0xc] = -(v1[-2][0xc] == b':') & v152;
          v47[0xd] = -(v1[-2][0xd] == b':') & v153;
          v47[0xe] = -(v1[-2][0xe] == b':') & v154;
          v47[0xf] = -(v1[-2][0xf] == b':') & v155;
          v188 = v1[-1][2];
          v189 = v1[-1][3];
          v190 = v1[-1][4];
          v191 = v1[-1][5];
          v192 = v1[-1][6];
          v193 = v1[-1][7];
          v194 = v1[-1][8];
          v195 = v1[-1][9];
          v196 = v1[-1][10];
          v197 = v1[-1][0xb];
          v198 = v1[-1][0xc];
          v199 = v1[-1][0xd];
          v200 = v1[-1][0xe];
          v201 = v1[-1][0xf];
          v202 = (*v1)[0];
          v203 = (*v1)[1];
          v58._0_16_ = *v1;
          v60._0_16_ = v1[1];
          v156 = (*v1)[2];
          v157 = (*v1)[3];
          v158 = (*v1)[4];
          v159 = (*v1)[5];
          v160 = (*v1)[6];
          v161 = (*v1)[7];
          v162 = (*v1)[8];
          v163 = (*v1)[9];
          v164 = (*v1)[10];
          v165 = (*v1)[0xb];
          v166 = (*v1)[0xc];
          v167 = (*v1)[0xd];
          v168 = (*v1)[0xe];
          v169 = (*v1)[0xf];
          v170 = v1[1][0];
          v171 = v1[1][1];
          v61._0_16_ = *(&mut v1[1][2] as *mut [u8; 16]);
          v146._1_15_ = SUB1615(ZEXT916(CONCAT18(v155,CONCAT17(v154,CONCAT16(v153,CONCAT15(v152,CONCAT14(v151,CONCAT13(v150,CONCAT12(v149,CONCAT11(v148,v147))))))))) << 0x38,1);
          v146[0] = NEON_umaxv(v47._0_16_,1);
          if SUB164(v146._0_16_,0) & 1 != 0 { // branch-flip
            v51 = v47[0] & v2;
            v62[1] = v47[1] & v3;
            v62[2] = v47[2] & v6;
            v62[3] = v47[3] & v7;
            v62[4] = v47[4] & v8;
            v62[5] = v47[5] & v9;
            v62[6] = v47[6] & v10;
            v62[7] = v47[7] & v11;
            v62[8] = v47[8] & v12;
            v62[9] = v47[9] & v13;
            v62[10] = v47[10] & v14;
            v62[0xb] = v47[0xb] & v15;
            v62[0xc] = v47[0xc] & v16;
            v62[0xd] = v47[0xd] & v17;
            v62[0xe] = v47[0xe] & v18;
            v62[0xf] = v47[0xf] & v19;
            v47._0_16_ = NEON_ext(v62._0_16_,v62._0_16_,8,1);
            v74._0_4_ = (v62[1] as u32) << 0x10;
            v74._5_11_ = SUB1611(v62._0_16_,5);
            v74[4] = v62[2];
            v87._7_9_ = SUB169(v62._0_16_,7);
            v87._0_6_ = SUB166(v74._0_16_,0);
            v87[6] = v62[3];
            v99._9_7_ = SUB167(v62._0_16_,9);
            v99._0_8_ = SUB168(v87._0_16_,0);
            v99[8] = v62[4];
            v112._11_5_ = SUB165(v62._0_16_,0xb);
            v112._0_10_ = SUB1610(v99._0_16_,0);
            v112[10] = v62[5];
            v124._13_3_ = SUB163(v62._0_16_,0xd);
            v124._0_12_ = SUB1612(v112._0_16_,0);
            v124[0xc] = v62[6];
            v136._0_14_ = SUB1614(v124._0_16_,0);
            v136[0xe] = v62[7];
            v136[0xf] = v62[0xf];
            v63._2_14_ = SUB1614(v136._0_16_,2);
            v63._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v51);
            v75._4_12_ = SUB1612(v136._0_16_,4);
            v75._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v63._0_16_,0));
            v86._6_10_ = SUB1610(v136._0_16_,6);
            v86._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v75._0_16_,0));
            v98._8_8_ = SUB168(v136._0_16_,8);
            v98._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v86._0_16_,0));
            v106._10_6_ = SUB166(v136._0_16_,10);
            v106._0_9_ = SUB169(v98._0_16_,0);
            v106[9] = SUB161(v47._0_16_,4);
            v118._12_4_ = SUB164(v136._0_16_,0xc);
            v118._0_11_ = SUB1611(v106._0_16_,0);
            v118[0xb] = SUB161(v47._0_16_,5);
            v130._14_2_ = SUB162(v136._0_16_,0xe);
            v130._0_13_ = SUB1613(v118._0_16_,0);
            v130[0xd] = SUB161(v47._0_16_,6);
            v142._0_15_ = SUB1615(v130._0_16_,0);
            v142[0xf] = SUB161(v47._0_16_,7);
            v30 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,v32,v63._0_2_ + ((v75._0_4_ as u32) >> 0x10) as i16 + ((v86._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v98._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v62[4]) + CONCAT11(SUB161(v47._0_16_,5),v62[5]) + CONCAT11(SUB161(v47._0_16_,6),v62[6]) + SUB162(v142._0_16_,0xe),0);
          }
          else {
            v30 = 0;
          }
          v48 = -(v172 == b':') & -(v188 == b'/') & v2;
          v55[1] = -(v173 == b':') & -(v189 == b'/') & v3;
          v55[2] = -(v174 == b':') & -(v190 == b'/') & v6;
          v55[3] = -(v175 == b':') & -(v191 == b'/') & v7;
          v55[4] = -(v176 == b':') & -(v192 == b'/') & v8;
          v55[5] = -(v177 == b':') & -(v193 == b'/') & v9;
          v55[6] = -(v178 == b':') & -(v194 == b'/') & v10;
          v55[7] = -(v179 == b':') & -(v195 == b'/') & v11;
          v55[8] = -(v180 == b':') & -(v196 == b'/') & v12;
          v55[9] = -(v181 == b':') & -(v197 == b'/') & v13;
          v55[10] = -(v182 == b':') & -(v198 == b'/') & v14;
          v55[0xb] = -(v183 == b':') & -(v199 == b'/') & v15;
          v55[0xc] = -(v184 == b':') & -(v200 == b'/') & v16;
          v55[0xd] = -(v185 == b':') & -(v201 == b'/') & v17;
          v55[0xe] = -(v186 == b':') & -(v202 == b'/') & v18;
          v55[0xf] = -(v187 == b':') & -(v203 == b'/') & v19;
          v47._0_16_ = NEON_ext(v55._0_16_,v55._0_16_,8,1);
          v68._0_4_ = (v55[1] as u32) << 0x10;
          v68._5_11_ = SUB1611(v55._0_16_,5);
          v68[4] = v55[2];
          v81._7_9_ = SUB169(v55._0_16_,7);
          v81._0_6_ = SUB166(v68._0_16_,0);
          v81[6] = v55[3];
          v93._9_7_ = SUB167(v55._0_16_,9);
          v93._0_8_ = SUB168(v81._0_16_,0);
          v93[8] = v55[4];
          v109._11_5_ = SUB165(v55._0_16_,0xb);
          v109._0_10_ = SUB1610(v93._0_16_,0);
          v109[10] = v55[5];
          v121._13_3_ = SUB163(v55._0_16_,0xd);
          v121._0_12_ = SUB1612(v109._0_16_,0);
          v121[0xc] = v55[6];
          v133._0_14_ = SUB1614(v121._0_16_,0);
          v133[0xe] = v55[7];
          v133[0xf] = v55[0xf];
          v56._2_14_ = SUB1614(v133._0_16_,2);
          v56._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v48);
          v69._4_12_ = SUB1612(v133._0_16_,4);
          v69._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v56._0_16_,0));
          v80._6_10_ = SUB1610(v133._0_16_,6);
          v80._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v69._0_16_,0));
          v92._8_8_ = SUB168(v133._0_16_,8);
          v92._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v80._0_16_,0));
          v103._10_6_ = SUB166(v133._0_16_,10);
          v103._0_9_ = SUB169(v92._0_16_,0);
          v103[9] = SUB161(v47._0_16_,4);
          v115._12_4_ = SUB164(v133._0_16_,0xc);
          v115._0_11_ = SUB1611(v103._0_16_,0);
          v115[0xb] = SUB161(v47._0_16_,5);
          v127._14_2_ = SUB162(v133._0_16_,0xe);
          v127._0_13_ = SUB1613(v115._0_16_,0);
          v127[0xd] = SUB161(v47._0_16_,6);
          v139._0_15_ = SUB1615(v127._0_16_,0);
          v139[0xf] = SUB161(v47._0_16_,7);
          v57 = v56._0_2_ + ((v69._0_4_ as u32) >> 0x10) as i16 + ((v80._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v92._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v55[4]) + CONCAT11(SUB161(v47._0_16_,5),v55[5]) + CONCAT11(SUB161(v47._0_16_,6),v55[6]) + SUB162(v139._0_16_,0xe);
          if v57 != 0 {
            v30 = (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,&mut v32[0x10],v57,v30)) as u64;
          }
          v49 = -(SUB161(v58._0_16_,0) == b':') & -(v156 == b'/') & v2;
          v58[1] = -(SUB161(v58._0_16_,1) == b':') & -(v157 == b'/') & v3;
          v58[2] = -(SUB161(v58._0_16_,2) == b':') & -(v158 == b'/') & v6;
          v58[3] = -(SUB161(v58._0_16_,3) == b':') & -(v159 == b'/') & v7;
          v58[4] = -(SUB161(v58._0_16_,4) == b':') & -(v160 == b'/') & v8;
          v58[5] = -(SUB161(v58._0_16_,5) == b':') & -(v161 == b'/') & v9;
          v58[6] = -(SUB161(v58._0_16_,6) == b':') & -(v162 == b'/') & v10;
          v58[7] = -(SUB161(v58._0_16_,7) == b':') & -(v163 == b'/') & v11;
          v58[8] = -(SUB161(v58._0_16_,8) == b':') & -(v164 == b'/') & v12;
          v58[9] = -(SUB161(v58._0_16_,9) == b':') & -(v165 == b'/') & v13;
          v58[10] = -(SUB161(v58._0_16_,10) == b':') & -(v166 == b'/') & v14;
          v58[0xb] = -(SUB161(v58._0_16_,0xb) == b':') & -(v167 == b'/') & v15;
          v58[0xc] = -(SUB161(v58._0_16_,0xc) == b':') & -(v168 == b'/') & v16;
          v58[0xd] = -(SUB161(v58._0_16_,0xd) == b':') & -(v169 == b'/') & v17;
          v58[0xe] = -(SUB161(v58._0_16_,0xe) == b':') & -(v170 == b'/') & v18;
          v58[0xf] = -(SUB161(v58._0_16_,0xf) == b':') & -(v171 == b'/') & v19;
          v47._0_16_ = NEON_ext(v58._0_16_,v58._0_16_,8,1);
          v70._0_4_ = (v58[1] as u32) << 0x10;
          v70._5_11_ = SUB1611(v58._0_16_,5);
          v70[4] = v58[2];
          v83._7_9_ = SUB169(v58._0_16_,7);
          v83._0_6_ = SUB166(v70._0_16_,0);
          v83[6] = v58[3];
          v95._9_7_ = SUB167(v58._0_16_,9);
          v95._0_8_ = SUB168(v83._0_16_,0);
          v95[8] = v58[4];
          v110._11_5_ = SUB165(v58._0_16_,0xb);
          v110._0_10_ = SUB1610(v95._0_16_,0);
          v110[10] = v58[5];
          v122._13_3_ = SUB163(v58._0_16_,0xd);
          v122._0_12_ = SUB1612(v110._0_16_,0);
          v122[0xc] = v58[6];
          v134._0_14_ = SUB1614(v122._0_16_,0);
          v134[0xe] = v58[7];
          v134[0xf] = v58[0xf];
          v59._2_14_ = SUB1614(v134._0_16_,2);
          v59._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v49);
          v71._4_12_ = SUB1612(v134._0_16_,4);
          v71._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v59._0_16_,0));
          v82._6_10_ = SUB1610(v134._0_16_,6);
          v82._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v71._0_16_,0));
          v94._8_8_ = SUB168(v134._0_16_,8);
          v94._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v82._0_16_,0));
          v104._10_6_ = SUB166(v134._0_16_,10);
          v104._0_9_ = SUB169(v94._0_16_,0);
          v104[9] = SUB161(v47._0_16_,4);
          v116._12_4_ = SUB164(v134._0_16_,0xc);
          v116._0_11_ = SUB1611(v104._0_16_,0);
          v116[0xb] = SUB161(v47._0_16_,5);
          v128._14_2_ = SUB162(v134._0_16_,0xe);
          v128._0_13_ = SUB1613(v116._0_16_,0);
          v128[0xd] = SUB161(v47._0_16_,6);
          v140._0_15_ = SUB1615(v128._0_16_,0);
          v140[0xf] = SUB161(v47._0_16_,7);
          v57 = v59._0_2_ + ((v71._0_4_ as u32) >> 0x10) as i16 + ((v82._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v94._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v58[4]) + CONCAT11(SUB161(v47._0_16_,5),v58[5]) + CONCAT11(SUB161(v47._0_16_,6),v58[6]) + SUB162(v140._0_16_,0xe);
          if v57 != 0 {
            v30 = (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,&mut v32[0x20],v57,v30)) as u64;
          }
          v50 = -(SUB161(v60._0_16_,0) == b':') & -(SUB161(v61._0_16_,0) == b'/') & v2;
          v60[1] = -(SUB161(v60._0_16_,1) == b':') & -(SUB161(v61._0_16_,1) == b'/') & v3;
          v60[2] = -(SUB161(v60._0_16_,2) == b':') & -(SUB161(v61._0_16_,2) == b'/') & v6;
          v60[3] = -(SUB161(v60._0_16_,3) == b':') & -(SUB161(v61._0_16_,3) == b'/') & v7;
          v60[4] = -(SUB161(v60._0_16_,4) == b':') & -(SUB161(v61._0_16_,4) == b'/') & v8;
          v60[5] = -(SUB161(v60._0_16_,5) == b':') & -(SUB161(v61._0_16_,5) == b'/') & v9;
          v60[6] = -(SUB161(v60._0_16_,6) == b':') & -(SUB161(v61._0_16_,6) == b'/') & v10;
          v60[7] = -(SUB161(v60._0_16_,7) == b':') & -(SUB161(v61._0_16_,7) == b'/') & v11;
          v60[8] = -(SUB161(v60._0_16_,8) == b':') & -(SUB161(v61._0_16_,8) == b'/') & v12;
          v60[9] = -(SUB161(v60._0_16_,9) == b':') & -(SUB161(v61._0_16_,9) == b'/') & v13;
          v60[10] = -(SUB161(v60._0_16_,10) == b':') & -(SUB161(v61._0_16_,10) == b'/') & v14;
          v60[0xb] = -(SUB161(v60._0_16_,0xb) == b':') & -(SUB161(v61._0_16_,0xb) == b'/') & v15;
          v60[0xc] = -(SUB161(v60._0_16_,0xc) == b':') & -(SUB161(v61._0_16_,0xc) == b'/') & v16;
          v60[0xd] = -(SUB161(v60._0_16_,0xd) == b':') & -(SUB161(v61._0_16_,0xd) == b'/') & v17;
          v60[0xe] = -(SUB161(v60._0_16_,0xe) == b':') & -(SUB161(v61._0_16_,0xe) == b'/') & v18;
          v60[0xf] = -(SUB161(v60._0_16_,0xf) == b':') & -(SUB161(v61._0_16_,0xf) == b'/') & v19;
          v47._0_16_ = NEON_ext(v60._0_16_,v60._0_16_,8,1);
          v72._0_4_ = (v60[1] as u32) << 0x10;
          v72._5_11_ = SUB1611(v60._0_16_,5);
          v72[4] = v60[2];
          v85._7_9_ = SUB169(v60._0_16_,7);
          v85._0_6_ = SUB166(v72._0_16_,0);
          v85[6] = v60[3];
          v97._9_7_ = SUB167(v60._0_16_,9);
          v97._0_8_ = SUB168(v85._0_16_,0);
          v97[8] = v60[4];
          v111._11_5_ = SUB165(v60._0_16_,0xb);
          v111._0_10_ = SUB1610(v97._0_16_,0);
          v111[10] = v60[5];
          v123._13_3_ = SUB163(v60._0_16_,0xd);
          v123._0_12_ = SUB1612(v111._0_16_,0);
          v123[0xc] = v60[6];
          v135._0_14_ = SUB1614(v123._0_16_,0);
          v135[0xe] = v60[7];
          v135[0xf] = v60[0xf];
          v61._2_14_ = SUB1614(v135._0_16_,2);
          v61._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v50);
          v73._4_12_ = SUB1612(v135._0_16_,4);
          v73._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v61._0_16_,0));
          v84._6_10_ = SUB1610(v135._0_16_,6);
          v84._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v73._0_16_,0));
          v96._8_8_ = SUB168(v135._0_16_,8);
          v96._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v84._0_16_,0));
          v105._10_6_ = SUB166(v135._0_16_,10);
          v105._0_9_ = SUB169(v96._0_16_,0);
          v105[9] = SUB161(v47._0_16_,4);
          v117._12_4_ = SUB164(v135._0_16_,0xc);
          v117._0_11_ = SUB1611(v105._0_16_,0);
          v117[0xb] = SUB161(v47._0_16_,5);
          v129._14_2_ = SUB162(v135._0_16_,0xe);
          v129._0_13_ = SUB1613(v117._0_16_,0);
          v129[0xd] = SUB161(v47._0_16_,6);
          v141._0_15_ = SUB1615(v129._0_16_,0);
          v141[0xf] = SUB161(v47._0_16_,7);
          v57 = v61._0_2_ + ((v73._0_4_ as u32) >> 0x10) as i16 + ((v84._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v96._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v60[4]) + CONCAT11(SUB161(v47._0_16_,5),v60[5]) + CONCAT11(SUB161(v47._0_16_,6),v60[6]) + SUB162(v141._0_16_,0xe);
          if v57 != 0 {
            v30 = (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,&mut v32[0x30],v57,v30)) as u64;
          }
          v43 = &mut v32[0x40];
          if &mut v32[0x82] >= v40 {
            break;
          }
          v32 = &mut v32[0x40];
          v43 = v32;
          if !(v30 & 1 == 0) {
            break;
          }
        }
      }
      else {
        v30 = 0;
        v43 = core::ptr::null_mut__;
      }
      v19 = dat_10774e81f;
      v18 = dat_10774e81e;
      v17 = dat_10774e81d;
      v16 = dat_10774e81c;
      v15 = dat_10774e81b;
      v14 = dat_10774e81a;
      v13 = dat_10774e819;
      v12 = dat_10774e818;
      v11 = dat_10774e817;
      v10 = dat_10774e816;
      v9 = dat_10774e815;
      v8 = dat_10774e814;
      v7 = dat_10774e813;
      v6 = dat_10774e812;
      v3 = dat_10774e811;
      v2 = dat_10774e810;
      if (v30 & 1 == 0 && (&mut v43[0x12] < v40)) {
        loop {
          v32 = (v41 as i64 + v43 as i64) as *mut *const ();
          v44[0] = -(*v32 == 0x3a) & -(v32[2] == 0x2f);
          v44[1] = -(v32[1] == 0x3a) & -(v32[3] == 0x2f);
          v44[2] = -(v32[2] == 0x3a) & -(v32[4] == 0x2f);
          v44[3] = -(v32[3] == 0x3a) & -(v32[5] == 0x2f);
          v44[4] = -(v32[4] == 0x3a) & -(v32[6] == 0x2f);
          v44[5] = -(v32[5] == 0x3a) & -(v32[7] == 0x2f);
          v44[6] = -(v32[6] == 0x3a) & -(v32[8] == 0x2f);
          v44[7] = -(v32[7] == 0x3a) & -(v32[9] == 0x2f);
          v44[8] = -(v32[8] == 0x3a) & -(v32[10] == 0x2f);
          v44[9] = -(v32[9] == 0x3a) & -(v32[0xb] == 0x2f);
          v44[10] = -(v32[10] == 0x3a) & -(v32[0xc] == 0x2f);
          v44[0xb] = -(v32[0xb] == 0x3a) & -(v32[0xd] == 0x2f);
          v44[0xc] = -(v32[0xc] == 0x3a) & -(v32[0xe] == 0x2f);
          v44[0xd] = -(v32[0xd] == 0x3a) & -(v32[0xf] == 0x2f);
          v44[0xe] = -(v32[0xe] == 0x3a) & -(v32[0x10] == 0x2f);
          v44[0xf] = -(v32[0xf] == 0x3a) & -(v32[0x11] == 0x2f);
          v144._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v32[0x11] == 0x2f),CONCAT17(-(v32[0x10] == 0x2f),CONCAT16(-(v32[0xf] == 0x2f),CONCAT15(-(v32[0xe] == 0x2f),CONCAT14(-(v32[0xd] == 0x2f),CONCAT13(-(v32[0xc] == 0x2f),CONCAT12(-(v32[0xb] == 0x2f),CONCAT11(-(v32[10] == 0x2f),-(v32[9] == 0x2f)))))))))) << 0x38,1);
          v144[0] = NEON_umaxv(v44._0_16_,1);
          if SUB164(v144._0_16_,0) & 1 != 0 { // branch-flip
            v45 = v44[0] & v2;
            v53[1] = v44[1] & v3;
            v53[2] = v44[2] & v6;
            v53[3] = v44[3] & v7;
            v53[4] = v44[4] & v8;
            v53[5] = v44[5] & v9;
            v53[6] = v44[6] & v10;
            v53[7] = v44[7] & v11;
            v53[8] = v44[8] & v12;
            v53[9] = v44[9] & v13;
            v53[10] = v44[10] & v14;
            v53[0xb] = v44[0xb] & v15;
            v53[0xc] = v44[0xc] & v16;
            v53[0xd] = v44[0xd] & v17;
            v53[0xe] = v44[0xe] & v18;
            v53[0xf] = v44[0xf] & v19;
            v47._0_16_ = NEON_ext(v53._0_16_,v53._0_16_,8,1);
            v66._0_4_ = (v53[1] as u32) << 0x10;
            v66._5_11_ = SUB1611(v53._0_16_,5);
            v66[4] = v53[2];
            v79._7_9_ = SUB169(v53._0_16_,7);
            v79._0_6_ = SUB166(v66._0_16_,0);
            v79[6] = v53[3];
            v91._9_7_ = SUB167(v53._0_16_,9);
            v91._0_8_ = SUB168(v79._0_16_,0);
            v91[8] = v53[4];
            v108._11_5_ = SUB165(v53._0_16_,0xb);
            v108._0_10_ = SUB1610(v91._0_16_,0);
            v108[10] = v53[5];
            v120._13_3_ = SUB163(v53._0_16_,0xd);
            v120._0_12_ = SUB1612(v108._0_16_,0);
            v120[0xc] = v53[6];
            v132._0_14_ = SUB1614(v120._0_16_,0);
            v132[0xe] = v53[7];
            v132[0xf] = v53[0xf];
            v54._2_14_ = SUB1614(v132._0_16_,2);
            v54._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v45);
            v67._4_12_ = SUB1612(v132._0_16_,4);
            v67._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v54._0_16_,0));
            v78._6_10_ = SUB1610(v132._0_16_,6);
            v78._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v67._0_16_,0));
            v90._8_8_ = SUB168(v132._0_16_,8);
            v90._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v78._0_16_,0));
            v102._10_6_ = SUB166(v132._0_16_,10);
            v102._0_9_ = SUB169(v90._0_16_,0);
            v102[9] = SUB161(v47._0_16_,4);
            v114._12_4_ = SUB164(v132._0_16_,0xc);
            v114._0_11_ = SUB1611(v102._0_16_,0);
            v114[0xb] = SUB161(v47._0_16_,5);
            v126._14_2_ = SUB162(v132._0_16_,0xe);
            v126._0_13_ = SUB1613(v114._0_16_,0);
            v126[0xd] = SUB161(v47._0_16_,6);
            v138._0_15_ = SUB1615(v126._0_16_,0);
            v138[0xf] = SUB161(v47._0_16_,7);
            v30 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,v43,v54._0_2_ + ((v67._0_4_ as u32) >> 0x10) as i16 + ((v78._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v90._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v53[4]) + CONCAT11(SUB161(v47._0_16_,5),v53[5]) + CONCAT11(SUB161(v47._0_16_,6),v53[6]) + SUB162(v138._0_16_,0xe),0);
          }
          else {
            v30 = 0;
          }
          if !((&mut v43[0x22] < v40 && (v43 = &mut v43[0x10], v30 & 1 == 0))) {
            break;
          }
        }
      }
      v32 = (v41 as i64 + (v40 as i64 + -0x12) as i64) as *mut *const ();
      v46[0] = -(*v32 == 0x3a) & -(v32[2] == 0x2f);
      v46[1] = -(v32[1] == 0x3a) & -(v32[3] == 0x2f);
      v46[2] = -(v32[2] == 0x3a) & -(v32[4] == 0x2f);
      v46[3] = -(v32[3] == 0x3a) & -(v32[5] == 0x2f);
      v46[4] = -(v32[4] == 0x3a) & -(v32[6] == 0x2f);
      v46[5] = -(v32[5] == 0x3a) & -(v32[7] == 0x2f);
      v46[6] = -(v32[6] == 0x3a) & -(v32[8] == 0x2f);
      v46[7] = -(v32[7] == 0x3a) & -(v32[9] == 0x2f);
      v46[8] = -(v32[8] == 0x3a) & -(v32[10] == 0x2f);
      v46[9] = -(v32[9] == 0x3a) & -(v32[0xb] == 0x2f);
      v46[10] = -(v32[10] == 0x3a) & -(v32[0xc] == 0x2f);
      v46[0xb] = -(v32[0xb] == 0x3a) & -(v32[0xd] == 0x2f);
      v46[0xc] = -(v32[0xc] == 0x3a) & -(v32[0xe] == 0x2f);
      v46[0xd] = -(v32[0xd] == 0x3a) & -(v32[0xf] == 0x2f);
      v46[0xe] = -(v32[0xe] == 0x3a) & -(v32[0x10] == 0x2f);
      v46[0xf] = -(v32[0xf] == 0x3a) & -(v32[0x11] == 0x2f);
      v145._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v32[0x11] == 0x2f),CONCAT17(-(v32[0x10] == 0x2f),CONCAT16(-(v32[0xf] == 0x2f),CONCAT15(-(v32[0xe] == 0x2f),CONCAT14(-(v32[0xd] == 0x2f),CONCAT13(-(v32[0xc] == 0x2f),CONCAT12(-(v32[0xb] == 0x2f),CONCAT11(-(v32[10] == 0x2f),-(v32[9] == 0x2f)))))))))) << 0x38,1);
      v145[0] = NEON_umaxv(v46._0_16_,1);
      if SUB164(v145._0_16_,0) & 1 != 0 { // branch-flip
        v52 = v46[0] & dat_10774e810;
        v64[1] = v46[1] & dat_10774e811;
        v64[2] = v46[2] & dat_10774e812;
        v64[3] = v46[3] & dat_10774e813;
        v64[4] = v46[4] & dat_10774e814;
        v64[5] = v46[5] & dat_10774e815;
        v64[6] = v46[6] & dat_10774e816;
        v64[7] = v46[7] & dat_10774e817;
        v64[8] = v46[8] & dat_10774e818;
        v64[9] = v46[9] & dat_10774e819;
        v64[10] = v46[10] & dat_10774e81a;
        v64[0xb] = v46[0xb] & dat_10774e81b;
        v64[0xc] = v46[0xc] & dat_10774e81c;
        v64[0xd] = v46[0xd] & dat_10774e81d;
        v64[0xe] = v46[0xe] & dat_10774e81e;
        v64[0xf] = v46[0xf] & dat_10774e81f;
        v47._0_16_ = NEON_ext(v64._0_16_,v64._0_16_,8,1);
        v76._0_4_ = (v64[1] as u32) << 0x10;
        v76._5_11_ = SUB1611(v64._0_16_,5);
        v76[4] = v64[2];
        v89._7_9_ = SUB169(v64._0_16_,7);
        v89._0_6_ = SUB166(v76._0_16_,0);
        v89[6] = v64[3];
        v101._9_7_ = SUB167(v64._0_16_,9);
        v101._0_8_ = SUB168(v89._0_16_,0);
        v101[8] = v64[4];
        v113._11_5_ = SUB165(v64._0_16_,0xb);
        v113._0_10_ = SUB1610(v101._0_16_,0);
        v113[10] = v64[5];
        v125._13_3_ = SUB163(v64._0_16_,0xd);
        v125._0_12_ = SUB1612(v113._0_16_,0);
        v125[0xc] = v64[6];
        v137._0_14_ = SUB1614(v125._0_16_,0);
        v137[0xe] = v64[7];
        v137[0xf] = v64[0xf];
        v65._2_14_ = SUB1614(v137._0_16_,2);
        v65._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v52);
        v77._4_12_ = SUB1612(v137._0_16_,4);
        v77._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v65._0_16_,0));
        v88._6_10_ = SUB1610(v137._0_16_,6);
        v88._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v77._0_16_,0));
        v100._8_8_ = SUB168(v137._0_16_,8);
        v100._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v88._0_16_,0));
        v107._10_6_ = SUB166(v137._0_16_,10);
        v107._0_9_ = SUB169(v100._0_16_,0);
        v107[9] = SUB161(v47._0_16_,4);
        v119._12_4_ = SUB164(v137._0_16_,0xc);
        v119._0_11_ = SUB1611(v107._0_16_,0);
        v119[0xb] = SUB161(v47._0_16_,5);
        v131._14_2_ = SUB162(v137._0_16_,0xe);
        v131._0_13_ = SUB1613(v119._0_16_,0);
        v131[0xd] = SUB161(v47._0_16_,6);
        v143._0_15_ = SUB1615(v131._0_16_,0);
        v143[0xf] = SUB161(v47._0_16_,7);
        if (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,(v40 as i64 + -0x12) as *mut *const (),v65._0_2_ + ((v77._0_4_ as u32) >> 0x10) as i16 + ((v88._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v100._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v64[4]) + CONCAT11(SUB161(v47._0_16_,5),v64[5]) + CONCAT11(SUB161(v47._0_16_,6),v64[6]) + SUB162(v143._0_16_,0xe),v30)) & 1 != 0 {
// label_104a5f33c:
          if 0 <= (v40 as i64) {
            /* kuna: unstructured goto to label_104a5f350 */ panic!("kuna: unstructured goto to label_104a5f350");
          }
          v28 = 0;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v40);
// label_104a5f350:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v28 = 1;
            v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut *const ();
            if !(v32 == core::ptr::null_mut__) {
              break;
            }
          }
          memcpy(v32,v41,v40 as u64);
          v23._0_8_ = v40;
          /* kuna: unstructured goto to label_104a5f7a0 */ panic!("kuna: unstructured goto to label_104a5f7a0");
        }
      }
      else if v30 & 1 != 0 {
        /* kuna: unstructured goto to label_104a5f33c */ panic!("kuna: unstructured goto to label_104a5f33c");
      }
    }
    else {
      v32 = (v40 as i64 + 1) as *mut *const ();
      v39 = v41;
      loop {
        if *(v39 as *mut i16) == 0x2f3a && *((v39 as i64 + 2) as *mut u8) == b'/' {
          /* kuna: unstructured goto to label_104a5f33c */ panic!("kuna: unstructured goto to label_104a5f33c");
        }
        v39 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i32;
        v32 = &mut v32[-1];
        if !((0x4 as *mut *const ()) <= v32) {
          break;
        }
      }
    }
  }
  else if (v40 == 0x3 as *mut *mut *mut *mut *mut *mut *mut i32 && (*(v41 as *mut i16) == 0x2f3a && *((v41 as i64 + 2) as *mut u8) == b'/')) {
    /* kuna: unstructured goto to label_104a5f350 */ panic!("kuna: unstructured goto to label_104a5f350");
  }
  v23._0_8_ = &mut v21 as *mut *mut *mut *mut *mut *mut *mut i32;
  v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
  v23._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v22,0x109376255,v23);
  v40 = v220;
  v36 = v219;
  v41 = v22;
  v221 = 0;
  v22 = core::ptr::null_mut__;
  v220 = core::ptr::null_mut__;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v20,&mut v22,v219,v40);
  v32 = CONCAT53(v211,CONCAT12(v210,CONCAT11(v209,v20))) as *mut *const ();
  if v32 != 0xffffffffffffffff as *mut *const () {
    v40 = CONCAT71(v213,v212) as *mut *mut *mut *mut *mut *mut *mut i32;
    v208 = v218;
    v5._1_7_ = v215;
    v5[0] = v214;
    v5._8_8_ = v216;
    v24 = v32;
    v206 = v40;
    if v41 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
    }
    __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&mut v20,&mut v24);
    v36 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings; // branch-flip
    if 2 <= v20 {
      if v20 != 2 {
        /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
      }
      v4 = CONCAT52(v211,CONCAT11(v210,v209));
      v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
      if CONCAT17(v212,v4) != 0 || CONCAT17(v214,v213) != 0x100000000000000 {
        v31 = v4 as u32;
        if (v31 & 0xfe != 0xfc && (((v31 & 0xff00ff00) >> 8 | (v31 & 0xff00ff) << 8) & 0xffc0 != 0xfe80)) {
          /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
        }
      }
    }
    else if v20 != 0 { // branch-flip
      if 0xa9 <= v209 { // branch-flip
        v31 = v210 as u32;
        if v209 != 0xa9 { // branch-flip
          if v209 == 0xac {
            /* kuna: unstructured goto to label_104a5f988 */ panic!("kuna: unstructured goto to label_104a5f988");
          }
          if v209 != 0xc0 {
            /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
          }
          if v31 != 0xa8 {
            /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
          }
        }
        else {
          v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
          if v31 != 0xfe {
            /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
          }
        }
      }
      else {
        v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
        if (v209 != 10 && (v209 != 0x7f)) {
          /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
        }
      }
    }
    else {
      v36 = v43;
      if CONCAT71(v215,v214) != 9 {
        /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
      }
      if *(CONCAT71(v213,v212) as *mut i64) != 0x736f686c61636f6c || *(&mut (CONCAT71(v213,v212) as *mut i64)[1] as *mut u8) != b't' {
        /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
      }
    }
// label_104a5f6e4:
    v22 = core::ptr::null_mut__;
    v219 = 0x1 as *mut *const ();
    v220 = core::ptr::null_mut__;
    v215 = 0x600000;
    v214 = 0x20;
    v211 = ((&mut v22 as u64) >> 0x18) as [u8; 5];
    v210 = ((&mut v22 as u64) >> 0x10) as u8;
    v209 = ((&mut v22 as u64) >> 8) as u8;
    v20 = &mut v22 as u8;
    v213 = 0x1098754;
    v212 = 0xd8;
    v26 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v40,v5._0_8_,&mut v20);
    if v26 != 0 {
      /* kuna: unstructured goto to label_104a5faec */ panic!("kuna: unstructured goto to label_104a5faec");
    }
    v205 = v220;
    v23._0_8_ = v22;
    v23._8_8_ = v219;
    loop {
      if v32 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v32,1);
      }
      v32 = v23._8_8_;
      v40 = v205;
// label_104a5f7a0:
      v221 = 0;
      v22 = core::ptr::null_mut__;
      v220 = core::ptr::null_mut__;
      __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v20,&mut v22,v32,v40);
      v36 = CONCAT53(v211,CONCAT12(v210,CONCAT11(v209,v20))) as *mut *const ();
      if v36 == 0xffffffffffffffff as *mut *const () {
        /* kuna: unstructured goto to label_104a5f938 */ panic!("kuna: unstructured goto to label_104a5f938");
      }
      v5._0_8_ = CONCAT71(v215,v214);
      v5._8_8_ = v216;
      v206 = CONCAT71(v213,v212) as *mut *mut *mut *mut *mut *mut *mut i32;
      v208 = v218;
      v207 = ((v217 as u64) >> 0x20) as u32;
      v30 = v207 as u64;
      v24 = v36;
      if v207 == 0 {
        if v206 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a5f978 */ panic!("kuna: unstructured goto to label_104a5f978");
        }
        /* kuna: unstructured goto to label_104a5f95c */ panic!("kuna: unstructured goto to label_104a5f95c");
      }
      if v5._0_8_ <= v30 { // branch-flip
        if (v5._0_8_ == v30 && (v206 != core::ptr::null_mut__)) {
// label_104a5f818:
          if v207 != 4 { // branch-flip
            if v207 == 5 {
              v26 = memcmp(v206,_httpscustom_provider_base_URL_must_use_HTTP_or_HTTPScustom_provider_base_URL_must_not_include_a_querycustom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,5);
              if v26 == 0 {
                /* kuna: unstructured goto to label_104a5f854 */ panic!("kuna: unstructured goto to label_104a5f854");
              }
            }
// label_104a5f95c:
            v27 = _custom_provider_base_URL_must_use_HTTP_or_HTTPScustom_provider_base_URL_must_not_include_a_querycustom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
            v28 = 0x2f;
          }
          else {
            if *(v206 as *mut i32) != 0x70747468 {
              /* kuna: unstructured goto to label_104a5f95c */ panic!("kuna: unstructured goto to label_104a5f95c");
            }
// label_104a5f854:
            __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&mut v20,&mut v24);
            if v20 != 0xff { // branch-flip
              if (SUB168(__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8username(&mut v24),8) != 0 || (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8password(&mut v24) != 0)) {
                v27 = _custom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
                v28 = 0x3a;
              }
              else if __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url5query(&mut v24) != 0 { // branch-flip
                v27 = _custom_provider_base_URL_must_not_include_a_querycustom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
                v28 = 0x31;
              }
              else {
                if __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8fragment(&mut v24) == 0 {
                  v47._0_16_ = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&mut v24);
                  v42 = SUB168(v47._0_16_,0);
                  v41 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i32;
                  v39 = SUB168(v47._0_16_,8);
                  /* kuna: unstructured goto to label_104a5f8c4 */ panic!("kuna: unstructured goto to label_104a5f8c4");
                }
                v27 = _custom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
                v28 = 0x34;
              }
            }
            else {
              v27 = _custom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
              v28 = 0x2c;
            }
          }
          v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(v27,v28);
          *a0 = 0xffffffffffffffff;
          a0[1] = v28;
          /* kuna: unstructured goto to label_104a5fb80 */ panic!("kuna: unstructured goto to label_104a5fb80");
        }
      }
      else if 0xbf < *((v206 as i64 + v30) as *mut u8) {
        /* kuna: unstructured goto to label_104a5f818 */ panic!("kuna: unstructured goto to label_104a5f818");
      }
// label_104a5f978:
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v206,v5._0_8_,0,v30,0x109875408);
      v31 = v35;
// label_104a5f988:
      v36 = v43;
      if v31 & 0xf0 == 0x10 {
        /* kuna: unstructured goto to label_104a5f6e4 */ panic!("kuna: unstructured goto to label_104a5f6e4");
      }
// label_104a5f76c:
      v211 = ((&mut v21 as u64) >> 0x18) as [u8; 5];
      v210 = ((&mut v21 as u64) >> 0x10) as u8;
      v209 = ((&mut v21 as u64) >> 8) as u8;
      v20 = &mut v21 as u8;
      v213 = ((v36 as u64) >> 8) as [u8; 7];
      v212 = SUB81(v36,0);
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v23,0x10937afd8,&mut v20);
      v43 = v36;
    }
  }
  v28 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v212,_custom_provider_base_URL_is_invalid_,0x23);
  *a0 = 0xffffffffffffffff;
  a0[1] = v28;
  if v41 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1); // return-dupe
  return;
  loop {
    v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-1];
    v156 = *v36 as u8;
    v31 = v156 as u32;
    if v156 <= -1 {
      v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-2];
      v2 = *v36 as u8;
      if -0x40 <= v2 as u8 { // branch-flip
        v31 = (v2 as u8) as i32 & 0x1f;
      }
      else {
        v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-3];
        v3 = *v36 as u8;
        if 0xc0 <= (v3 as u8) { // branch-flip
          v31 = (v3 as u8) as i32 & 0xf;
        }
        else {
          v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-4];
          v31 = v3 & 0x3f | (*v36 as u8 & 7) << 6;
        }
        v31 = v2 & 0x3f | v31 << 6;
      }
      v31 = v156 as i32 & 0x3f | v31 << 6;
    }
    v39 = &mut v36[-(v42 as i64)] as *mut *mut *mut *mut *mut *mut *mut i32;
    if v31 != 0x2f {
      break;
    }
// label_104a5f8c4:
    v40 = v39;
    if v40 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5fa08 */ panic!("kuna: unstructured goto to label_104a5fa08");
    }
  }
  if 0 <= (v40 as i64) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut *mut *mut *mut *mut *mut *mut i32;
    v28 = 1;
    if v41 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5f930 */ panic!("kuna: unstructured goto to label_104a5f930");
    }
    memcpy(v41,v42,v40 as u64);
// label_104a5fa08:
    __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8set_path(&mut v24,v41,v40);
    v22 = core::ptr::null_mut__;
    v219 = 0x1 as *mut *const ();
    v220 = core::ptr::null_mut__;
    v215 = 0x600000;
    v214 = 0x20;
    v211 = ((&mut v22 as u64) >> 0x18) as [u8; 5];
    v210 = ((&mut v22 as u64) >> 0x10) as u8;
    v209 = ((&mut v22 as u64) >> 8) as u8;
    v20 = &mut v22 as u8;
    v213 = 0x1098754;
    v212 = 0xd8;
    v26 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v206,v5._0_8_,&mut v20);
    if v26 != 0 {
      /* kuna: unstructured goto to label_104a5faec */ panic!("kuna: unstructured goto to label_104a5faec");
    }
    v42 = 0x1 as *mut ();
    v39 = v220;
    loop {
      v34 = v39;
      v36 = v219;
      v29 = v22;
      if v34 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104a5fb58 */ panic!("kuna: unstructured goto to label_104a5fb58");
      }
      v37 = &mut (&mut v219[v34 as i64])[-1];
      v31 = (*v37 as u8) as u32;
      if (v31 as i32) <= -1 {
        v37 = &mut (&mut v219[v34 as i64])[-2];
        v2 = *v37 as u8;
        if -0x40 <= v2 as u8 { // branch-flip
          v38 = (v2 as u8) as i32 & 0x1f;
        }
        else {
          v37 = &mut (&mut v219[v34 as i64])[-3];
          v3 = *v37 as u8;
          if 0xc0 <= (v3 as u8) { // branch-flip
            v38 = (v3 as u8) as i32 & 0xf;
          }
          else {
            v37 = &mut (&mut v219[v34 as i64])[-4];
            v38 = v3 & 0x3f | (*v37 as u8 & 7) << 6;
          }
          v38 = v2 & 0x3f | v38 << 6;
        }
        v31 = v31 & 0x3f | v38 << 6;
      }
      v39 = &mut v37[-(v219 as i64)] as *mut *mut *mut *mut *mut *mut *mut i32;
      if !(v31 == 0x2f) {
        break;
      }
    }
    if 0 <= (v34 as i64) {
      /* kuna: unstructured goto to label_104a5fb10 */ panic!("kuna: unstructured goto to label_104a5fb10");
    }
    v28 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v34);
// label_104a5faec:
      v47._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v25,0x109875458,0x109875508);
      v29 = SUB168(v47._0_16_,8);
      v36 = SUB168(v47._0_16_,0);
      v34 = v33;
// label_104a5fb10:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,1) as *mut ();
      v28 = 1;
      if !(v42 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v42,v36,v34 as u64);
// label_104a5fb58:
    *a0 = v34 as u64;
    a0[1] = v42 as u64;
    a0[2] = v34 as u64;
    if v29 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v29,1);
    }
    if v40 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v40,1);
    }
// label_104a5fb80:
    v36 = v32;
    if v24 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v206,v24,1);
    }
  }
  else {
    v28 = 0;
// label_104a5f930:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v40);
// label_104a5f938:
    v28 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v212,_custom_provider_base_URL_is_invalid_,0x23);
    *a0 = 0xffffffffffffffff;
    a0[1] = v28;
    v36 = v32;
  }
  if v23._0_8_ == core::ptr::null_mut__ {
    return;
  }
  v41 = v23._0_8_;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
  return;
}
