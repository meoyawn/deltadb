// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::parse_repo_source
// Address: 0x101929334; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless17parse_repo_source(mut a0: *mut u64, mut a1: *mut i64) // return-dupe x3
{
  let mut v1: *mut u8; // x8
  let mut v2: *mut [u8; 16]; // x8
  let mut v3: *mut i16; // stack - 0x90 | x11 | x21
  let mut v4: u64; // stack - 0x78 | stack - 0x88 | x25
  let mut v5: u8; // b1 | b4 | ram 0x10774e810 | stack - 0xd0
  let mut v6: u8; // h1 | h4 | ram 0x10774e811 | stack - 0xcf
  let mut v7: u8; // ram 0x10774e812 | s1 | s4 | stack - 0xce
  let mut v8: u8; // ram 0x10774e813 | s1 | s4 | stack - 0xcd
  let mut v9: u8; // d1 | d4 | ram 0x10774e814 | stack - 0xcc
  let mut v10: u8; // d1 | d4 | ram 0x10774e815 | stack - 0xcb
  let mut v11: u8; // d1 | d4 | ram 0x10774e816 | stack - 0xca
  let mut v12: u8; // d1 | d4 | ram 0x10774e817 | stack - 0xc9
  let mut v13: u8; // q1 | q4 | ram 0x10774e818 | stack - 0xc8
  let mut v14: u8; // q1 | q4 | ram 0x10774e819 | stack - 0xc7
  let mut v15: u8; // q1 | q4 | ram 0x10774e81a | stack - 0xc6
  let mut v16: u8; // q1 | q4 | ram 0x10774e81b | stack - 0xc5
  let mut v17: u8; // q1 | q4 | ram 0x10774e81c | stack - 0xc4
  let mut v18: u8; // q1 | q4 | ram 0x10774e81d | stack - 0xc3
  let mut v19: u8; // q1 | q4 | ram 0x10774e81e | stack - 0xc2
  let mut v20: u8; // q1 | q4 | ram 0x10774e81f | stack - 0xc1
  let mut v21: *mut i16; // stack - 0x90 | x11 | x21 | x8 | x9
  let mut v22: *mut i16; // stack - 0x90 | stack - 0xc0 | x8
  let mut v23: [u32; 2]; // stack - 0xa8 | w8
  let mut v24: u64; // x0
  let mut v25: u64; // x0 | x22 | x8
  let mut v26: *mut i16; // stack - 0x90 | x11 | x21
  let mut v27: i64; // q0 | x23 | x24
  let mut v28: i64; // x23 | x24
  let mut v29: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v30: u8; // b0 | tmps1
  let mut v31: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v32: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v33: u8; // b0 | tmps1
  let mut v34: u8; // b0 | tmps1
  let mut v35: u8; // b0 | tmps1
  let mut v36: u8; // b0 | tmps1
  let mut v37: u8; // b0 | tmps1
  let mut v38: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v39: [u8; 16]; // h0 | q0
  let mut v40: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v41: [u8; 16]; // h0 | q0
  let mut v42: i16; // h0 | w2
  let mut v43: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x100 | tmpd1 | tmpq1 | tmps1
  let mut v44: [u8; 16]; // h0 | q0
  let mut v45: [u8; 16]; // d0 | h0 | q0 | q5 | s0 | stack - 0xd0 | tmpd1 | tmpq1 | tmps1
  let mut v46: [u8; 16]; // h0 | q0 | q6 | stack - 0xe0
  let mut v47: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v48: [u8; 16]; // h0 | q0
  let mut v49: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v50: [u8; 16]; // h0 | q0
  let mut v51: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v52: [u8; 16]; // q0 | s0
  let mut v53: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v54: [u8; 16]; // q0 | s0
  let mut v55: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v56: [u8; 16]; // q0 | s0
  let mut v57: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v58: [u8; 16]; // q0 | s0
  let mut v59: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v60: [u8; 16]; // q0 | s0
  let mut v61: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v62: [u8; 16]; // q0 | s0
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v65: [u8; 16]; // d0 | q0
  let mut v66: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v75: [u8; 16]; // d0 | q0
  let mut v76: [u8; 16]; // d0 | q0 | tmpd1
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0 | tmpd1
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: [u8; 16]; // d0 | q0 | tmpd1
  let mut v81: [u8; 16]; // d0 | q0
  let mut v82: [u8; 16]; // d0 | q0 | tmpd1
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: [u8; 16]; // d0 | q0 | tmpd1
  let mut v85: [u8; 16]; // d0 | q0
  let mut v86: [u8; 16]; // d0 | q0 | tmpd1
  let mut v87: [u8; 16]; // q0 | tmpd2
  let mut v88: [u8; 16]; // q0 | tmpd2
  let mut v89: [u8; 16]; // q0 | tmpd2
  let mut v90: [u8; 16]; // q0 | tmpd2
  let mut v91: [u8; 16]; // q0 | tmpd2
  let mut v92: [u8; 16]; // q0 | tmpd2
  let mut v93: [u8; 16]; // d0 | q0 | tmpd1
  let mut v94: [u8; 16]; // d0 | q0 | tmpd1
  let mut v95: [u8; 16]; // d0 | q0 | tmpd1
  let mut v96: [u8; 16]; // d0 | q0 | tmpd1
  let mut v97: [u8; 16]; // d0 | q0 | tmpd1
  let mut v98: [u8; 16]; // d0 | q0 | tmpd1
  let mut v99: [u8; 16]; // q0 | tmpd2
  let mut v100: [u8; 16]; // q0 | tmpd2
  let mut v101: [u8; 16]; // q0 | tmpd2
  let mut v102: [u8; 16]; // q0 | tmpd2
  let mut v103: [u8; 16]; // q0 | tmpd2
  let mut v104: [u8; 16]; // q0 | tmpd2
  let mut v105: [u8; 16]; // d0 | q0 | tmpd1
  let mut v106: [u8; 16]; // d0 | q0 | tmpd1
  let mut v107: [u8; 16]; // d0 | q0 | tmpd1
  let mut v108: [u8; 16]; // d0 | q0 | tmpd1
  let mut v109: [u8; 16]; // d0 | q0 | tmpd1
  let mut v110: [u8; 16]; // d0 | q0 | tmpd1
  let mut v111: [u8; 16]; // q0 | tmpd2
  let mut v112: [u8; 16]; // q0 | tmpd2
  let mut v113: [u8; 16]; // q0 | tmpd2
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // q0 | tmpd2
  let mut v116: [u8; 16]; // q0 | tmpd2
  let mut v117: [u8; 16]; // d0 | q0 | tmpd1
  let mut v118: [u8; 16]; // d0 | q0 | tmpd1
  let mut v119: [u8; 16]; // d0 | q0 | tmpd1
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // d0 | q0 | tmpd1
  let mut v122: [u8; 16]; // d0 | q0 | tmpd1
  let mut v123: [u8; 16]; // q0 | tmpd2
  let mut v124: [u8; 16]; // q0 | tmpd2
  let mut v125: [u8; 16]; // q0 | tmpd2
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // q0 | tmpd2
  let mut v128: [u8; 16]; // q0 | tmpd2
  let mut v129: [u8; 16]; // b1 | q1
  let mut v130: [u8; 16]; // b1 | q1
  let mut v131: [u8; 16]; // b1 | q1
  let mut v132: u8; // d1
  let mut v133: u8; // q1
  let mut v134: u8; // q1
  let mut v135: u8; // q1
  let mut v136: u8; // q1
  let mut v137: u8; // q1
  let mut v138: u8; // q1
  let mut v139: u8; // q1
  let mut v140: u8; // q1
  let mut v141: u8; // b16 | stack - 0x110
  let mut v142: u8; // h16 | stack - 0x10f
  let mut v143: u8; // s16 | stack - 0x10e
  let mut v144: u8; // s16 | stack - 0x10d
  let mut v145: u8; // d16 | stack - 0x10c
  let mut v146: u8; // d16 | stack - 0x10b
  let mut v147: u8; // d16 | stack - 0x10a
  let mut v148: u8; // d16 | stack - 0x109
  let mut v149: u8; // q16 | stack - 0x108
  let mut v150: u8; // q16 | stack - 0x107
  let mut v151: u8; // q16 | stack - 0x106
  let mut v152: u8; // q16 | stack - 0x105
  let mut v153: u8; // q16 | stack - 0x104
  let mut v154: u8; // q16 | stack - 0x103
  let mut v155: u8; // q16 | stack - 0x102
  let mut v156: u8; // q16 | stack - 0x101
  let mut v157: u8; // b17 | stack - 0x120
  let mut v158: u8; // h17 | stack - 0x11f
  let mut v159: u8; // s17 | stack - 0x11e
  let mut v160: u8; // s17 | stack - 0x11d
  let mut v161: u8; // d17 | stack - 0x11c
  let mut v162: u8; // d17 | stack - 0x11b
  let mut v163: u8; // d17 | stack - 0x11a
  let mut v164: u8; // d17 | stack - 0x119
  let mut v165: u8; // q17 | stack - 0x118
  let mut v166: u8; // q17 | stack - 0x117
  let mut v167: u8; // q17 | stack - 0x116
  let mut v168: u8; // q17 | stack - 0x115
  let mut v169: u8; // q17 | stack - 0x114
  let mut v170: u8; // q17 | stack - 0x113
  let mut v171: u8; // q17 | stack - 0x112
  let mut v172: u8; // q17 | stack - 0x111
  let mut v173: u8; // b18 | stack - 0x130
  let mut v174: u8; // h18 | stack - 0x12f
  let mut v175: u8; // s18 | stack - 0x12e
  let mut v176: u8; // s18 | stack - 0x12d
  let mut v177: u8; // d18 | stack - 0x12c
  let mut v178: u8; // d18 | stack - 0x12b
  let mut v179: u8; // d18 | stack - 0x12a
  let mut v180: u8; // d18 | stack - 0x129
  let mut v181: u8; // q18 | stack - 0x128
  let mut v182: u8; // q18 | stack - 0x127
  let mut v183: u8; // q18 | stack - 0x126
  let mut v184: u8; // q18 | stack - 0x125
  let mut v185: u8; // q18 | stack - 0x124
  let mut v186: u8; // q18 | stack - 0x123
  let mut v187: u8; // q18 | stack - 0x122
  let mut v188: u8; // q18 | stack - 0x121
  let mut v189: u64; // stack - 0x88 | stack - 0xb8 | x0
  let mut v190: u64; // stack - 0xb0
  let mut v191: u64; // stack - 0xa0 | x2
  let mut v192: u64; // stack - 0x78 | stack - 0x88 | x0 | x25 | x8
  let mut v193: *mut u8; // stack - 0x80 | x10 | x9
  let mut v194: u64; // stack - 0x78 | stack - 0x88 | x25
  let mut v195: u64; // stack - 0x70
  let mut v196: u8; // stack - 0x68
  
  v20 = dat_10774e81f;
  v19 = dat_10774e81e;
  v18 = dat_10774e81d;
  v17 = dat_10774e81c;
  v16 = dat_10774e81b;
  v15 = dat_10774e81a;
  v14 = dat_10774e819;
  v13 = dat_10774e818;
  v12 = dat_10774e817;
  v11 = dat_10774e816;
  v10 = dat_10774e815;
  v9 = dat_10774e814;
  v8 = dat_10774e813;
  v7 = dat_10774e812;
  v6 = dat_10774e811;
  v5 = dat_10774e810;
  if *a1 != -1 { // branch-flip
    v3 = a1[1] as *mut i16;
    v4 = a1[2];
    v21 = v3; // branch-flip
    v192 = v4;
    if 4 <= v4 {
      if 0x12 <= v4 { // branch-flip
        v193 = ___the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_;
        v194 = 2;
        if 0x43 <= v4 { // branch-flip
          v27 = 0;
          loop {
            v2 = (v3 as i64 + v27 + 0x20) as *mut [u8; 16];
            v157 = v2[-1][0];
            v158 = v2[-1][1];
            v159 = v2[-1][2];
            v160 = v2[-1][3];
            v161 = v2[-1][4];
            v162 = v2[-1][5];
            v163 = v2[-1][6];
            v164 = v2[-1][7];
            v165 = v2[-1][8];
            v166 = v2[-1][9];
            v167 = v2[-1][10];
            v168 = v2[-1][0xb];
            v169 = v2[-1][0xc];
            v170 = v2[-1][0xd];
            v171 = v2[-1][0xe];
            v172 = v2[-1][0xf];
            v132 = -(v2[-2][9] == b'/');
            v133 = -(v2[-2][10] == b'/');
            v134 = -(v2[-2][0xb] == b'/');
            v135 = -(v2[-2][0xc] == b'/');
            v136 = -(v2[-2][0xd] == b'/');
            v137 = -(v2[-2][0xe] == b'/');
            v138 = -(v2[-2][0xf] == b'/');
            v139 = -(v2[-1][0] == b'/');
            v140 = -(v2[-1][1] == b'/');
            v32[0] = -(v2[-2][0] == b':') & -(v2[-2][2] == b'/');
            v32[1] = -(v2[-2][1] == b':') & -(v2[-2][3] == b'/');
            v32[2] = -(v2[-2][2] == b':') & -(v2[-2][4] == b'/');
            v32[3] = -(v2[-2][3] == b':') & -(v2[-2][5] == b'/');
            v32[4] = -(v2[-2][4] == b':') & -(v2[-2][6] == b'/');
            v32[5] = -(v2[-2][5] == b':') & -(v2[-2][7] == b'/');
            v32[6] = -(v2[-2][6] == b':') & -(v2[-2][8] == b'/');
            v32[7] = -(v2[-2][7] == b':') & v132;
            v32[8] = -(v2[-2][8] == b':') & v133;
            v32[9] = -(v2[-2][9] == b':') & v134;
            v32[10] = -(v2[-2][10] == b':') & v135;
            v32[0xb] = -(v2[-2][0xb] == b':') & v136;
            v32[0xc] = -(v2[-2][0xc] == b':') & v137;
            v32[0xd] = -(v2[-2][0xd] == b':') & v138;
            v32[0xe] = -(v2[-2][0xe] == b':') & v139;
            v32[0xf] = -(v2[-2][0xf] == b':') & v140;
            v173 = v2[-1][2];
            v174 = v2[-1][3];
            v175 = v2[-1][4];
            v176 = v2[-1][5];
            v177 = v2[-1][6];
            v178 = v2[-1][7];
            v179 = v2[-1][8];
            v180 = v2[-1][9];
            v181 = v2[-1][10];
            v182 = v2[-1][0xb];
            v183 = v2[-1][0xc];
            v184 = v2[-1][0xd];
            v185 = v2[-1][0xe];
            v186 = v2[-1][0xf];
            v187 = (*v2)[0];
            v188 = (*v2)[1];
            v43._0_16_ = *v2;
            v45._0_16_ = v2[1];
            v141 = (*v2)[2];
            v142 = (*v2)[3];
            v143 = (*v2)[4];
            v144 = (*v2)[5];
            v145 = (*v2)[6];
            v146 = (*v2)[7];
            v147 = (*v2)[8];
            v148 = (*v2)[9];
            v149 = (*v2)[10];
            v150 = (*v2)[0xb];
            v151 = (*v2)[0xc];
            v152 = (*v2)[0xd];
            v153 = (*v2)[0xe];
            v154 = (*v2)[0xf];
            v155 = v2[1][0];
            v156 = v2[1][1];
            v46._0_16_ = *(&mut v2[1][2] as *mut [u8; 16]);
            v131._1_15_ = SUB1615(ZEXT916(CONCAT18(v140,CONCAT17(v139,CONCAT16(v138,CONCAT15(v137,CONCAT14(v136,CONCAT13(v135,CONCAT12(v134,CONCAT11(v133,v132))))))))) << 0x38,1);
            v131[0] = NEON_umaxv(v32._0_16_,1);
            if SUB164(v131._0_16_,0) & 1 != 0 { // branch-flip
              v36 = v32[0] & v5;
              v47[1] = v32[1] & v6;
              v47[2] = v32[2] & v7;
              v47[3] = v32[3] & v8;
              v47[4] = v32[4] & v9;
              v47[5] = v32[5] & v10;
              v47[6] = v32[6] & v11;
              v47[7] = v32[7] & v12;
              v47[8] = v32[8] & v13;
              v47[9] = v32[9] & v14;
              v47[10] = v32[10] & v15;
              v47[0xb] = v32[0xb] & v16;
              v47[0xc] = v32[0xc] & v17;
              v47[0xd] = v32[0xd] & v18;
              v47[0xe] = v32[0xe] & v19;
              v47[0xf] = v32[0xf] & v20;
              v32._0_16_ = NEON_ext(v47._0_16_,v47._0_16_,8,1);
              v59._0_4_ = (v47[1] as u32) << 0x10;
              v59._5_11_ = SUB1611(v47._0_16_,5);
              v59[4] = v47[2];
              v72._7_9_ = SUB169(v47._0_16_,7);
              v72._0_6_ = SUB166(v59._0_16_,0);
              v72[6] = v47[3];
              v84._9_7_ = SUB167(v47._0_16_,9);
              v84._0_8_ = SUB168(v72._0_16_,0);
              v84[8] = v47[4];
              v97._11_5_ = SUB165(v47._0_16_,0xb);
              v97._0_10_ = SUB1610(v84._0_16_,0);
              v97[10] = v47[5];
              v109._13_3_ = SUB163(v47._0_16_,0xd);
              v109._0_12_ = SUB1612(v97._0_16_,0);
              v109[0xc] = v47[6];
              v121._0_14_ = SUB1614(v109._0_16_,0);
              v121[0xe] = v47[7];
              v121[0xf] = v47[0xf];
              v48._2_14_ = SUB1614(v121._0_16_,2);
              v48._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v36);
              v60._4_12_ = SUB1612(v121._0_16_,4);
              v60._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v48._0_16_,0));
              v71._6_10_ = SUB1610(v121._0_16_,6);
              v71._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v60._0_16_,0));
              v83._8_8_ = SUB168(v121._0_16_,8);
              v83._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v71._0_16_,0));
              v91._10_6_ = SUB166(v121._0_16_,10);
              v91._0_9_ = SUB169(v83._0_16_,0);
              v91[9] = SUB161(v32._0_16_,4);
              v103._12_4_ = SUB164(v121._0_16_,0xc);
              v103._0_11_ = SUB1611(v91._0_16_,0);
              v103[0xb] = SUB161(v32._0_16_,5);
              v115._14_2_ = SUB162(v121._0_16_,0xe);
              v115._0_13_ = SUB1613(v103._0_16_,0);
              v115[0xd] = SUB161(v32._0_16_,6);
              v127._0_15_ = SUB1615(v115._0_16_,0);
              v127[0xf] = SUB161(v32._0_16_,7);
              v25 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27,v48._0_2_ + ((v60._0_4_ as u32) >> 0x10) as i16 + ((v71._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v83._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v47[4]) + CONCAT11(SUB161(v32._0_16_,5),v47[5]) + CONCAT11(SUB161(v32._0_16_,6),v47[6]) + SUB162(v127._0_16_,0xe),0);
            }
            else {
              v25 = 0;
            }
            v33 = -(v157 == b':') & -(v173 == b'/') & v5;
            v40[1] = -(v158 == b':') & -(v174 == b'/') & v6;
            v40[2] = -(v159 == b':') & -(v175 == b'/') & v7;
            v40[3] = -(v160 == b':') & -(v176 == b'/') & v8;
            v40[4] = -(v161 == b':') & -(v177 == b'/') & v9;
            v40[5] = -(v162 == b':') & -(v178 == b'/') & v10;
            v40[6] = -(v163 == b':') & -(v179 == b'/') & v11;
            v40[7] = -(v164 == b':') & -(v180 == b'/') & v12;
            v40[8] = -(v165 == b':') & -(v181 == b'/') & v13;
            v40[9] = -(v166 == b':') & -(v182 == b'/') & v14;
            v40[10] = -(v167 == b':') & -(v183 == b'/') & v15;
            v40[0xb] = -(v168 == b':') & -(v184 == b'/') & v16;
            v40[0xc] = -(v169 == b':') & -(v185 == b'/') & v17;
            v40[0xd] = -(v170 == b':') & -(v186 == b'/') & v18;
            v40[0xe] = -(v171 == b':') & -(v187 == b'/') & v19;
            v40[0xf] = -(v172 == b':') & -(v188 == b'/') & v20;
            v32._0_16_ = NEON_ext(v40._0_16_,v40._0_16_,8,1);
            v53._0_4_ = (v40[1] as u32) << 0x10;
            v53._5_11_ = SUB1611(v40._0_16_,5);
            v53[4] = v40[2];
            v66._7_9_ = SUB169(v40._0_16_,7);
            v66._0_6_ = SUB166(v53._0_16_,0);
            v66[6] = v40[3];
            v78._9_7_ = SUB167(v40._0_16_,9);
            v78._0_8_ = SUB168(v66._0_16_,0);
            v78[8] = v40[4];
            v94._11_5_ = SUB165(v40._0_16_,0xb);
            v94._0_10_ = SUB1610(v78._0_16_,0);
            v94[10] = v40[5];
            v106._13_3_ = SUB163(v40._0_16_,0xd);
            v106._0_12_ = SUB1612(v94._0_16_,0);
            v106[0xc] = v40[6];
            v118._0_14_ = SUB1614(v106._0_16_,0);
            v118[0xe] = v40[7];
            v118[0xf] = v40[0xf];
            v41._2_14_ = SUB1614(v118._0_16_,2);
            v41._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v33);
            v54._4_12_ = SUB1612(v118._0_16_,4);
            v54._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v41._0_16_,0));
            v65._6_10_ = SUB1610(v118._0_16_,6);
            v65._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v54._0_16_,0));
            v77._8_8_ = SUB168(v118._0_16_,8);
            v77._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v65._0_16_,0));
            v88._10_6_ = SUB166(v118._0_16_,10);
            v88._0_9_ = SUB169(v77._0_16_,0);
            v88[9] = SUB161(v32._0_16_,4);
            v100._12_4_ = SUB164(v118._0_16_,0xc);
            v100._0_11_ = SUB1611(v88._0_16_,0);
            v100[0xb] = SUB161(v32._0_16_,5);
            v112._14_2_ = SUB162(v118._0_16_,0xe);
            v112._0_13_ = SUB1613(v100._0_16_,0);
            v112[0xd] = SUB161(v32._0_16_,6);
            v124._0_15_ = SUB1615(v112._0_16_,0);
            v124[0xf] = SUB161(v32._0_16_,7);
            v42 = v41._0_2_ + ((v54._0_4_ as u32) >> 0x10) as i16 + ((v65._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v77._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v40[4]) + CONCAT11(SUB161(v32._0_16_,5),v40[5]) + CONCAT11(SUB161(v32._0_16_,6),v40[6]) + SUB162(v124._0_16_,0xe);
            if v42 != 0 {
              v25 = (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27 + 0x10,v42,v25)) as u64;
            }
            v34 = -(SUB161(v43._0_16_,0) == b':') & -(v141 == b'/') & v5;
            v43[1] = -(SUB161(v43._0_16_,1) == b':') & -(v142 == b'/') & v6;
            v43[2] = -(SUB161(v43._0_16_,2) == b':') & -(v143 == b'/') & v7;
            v43[3] = -(SUB161(v43._0_16_,3) == b':') & -(v144 == b'/') & v8;
            v43[4] = -(SUB161(v43._0_16_,4) == b':') & -(v145 == b'/') & v9;
            v43[5] = -(SUB161(v43._0_16_,5) == b':') & -(v146 == b'/') & v10;
            v43[6] = -(SUB161(v43._0_16_,6) == b':') & -(v147 == b'/') & v11;
            v43[7] = -(SUB161(v43._0_16_,7) == b':') & -(v148 == b'/') & v12;
            v43[8] = -(SUB161(v43._0_16_,8) == b':') & -(v149 == b'/') & v13;
            v43[9] = -(SUB161(v43._0_16_,9) == b':') & -(v150 == b'/') & v14;
            v43[10] = -(SUB161(v43._0_16_,10) == b':') & -(v151 == b'/') & v15;
            v43[0xb] = -(SUB161(v43._0_16_,0xb) == b':') & -(v152 == b'/') & v16;
            v43[0xc] = -(SUB161(v43._0_16_,0xc) == b':') & -(v153 == b'/') & v17;
            v43[0xd] = -(SUB161(v43._0_16_,0xd) == b':') & -(v154 == b'/') & v18;
            v43[0xe] = -(SUB161(v43._0_16_,0xe) == b':') & -(v155 == b'/') & v19;
            v43[0xf] = -(SUB161(v43._0_16_,0xf) == b':') & -(v156 == b'/') & v20;
            v32._0_16_ = NEON_ext(v43._0_16_,v43._0_16_,8,1);
            v55._0_4_ = (v43[1] as u32) << 0x10;
            v55._5_11_ = SUB1611(v43._0_16_,5);
            v55[4] = v43[2];
            v68._7_9_ = SUB169(v43._0_16_,7);
            v68._0_6_ = SUB166(v55._0_16_,0);
            v68[6] = v43[3];
            v80._9_7_ = SUB167(v43._0_16_,9);
            v80._0_8_ = SUB168(v68._0_16_,0);
            v80[8] = v43[4];
            v95._11_5_ = SUB165(v43._0_16_,0xb);
            v95._0_10_ = SUB1610(v80._0_16_,0);
            v95[10] = v43[5];
            v107._13_3_ = SUB163(v43._0_16_,0xd);
            v107._0_12_ = SUB1612(v95._0_16_,0);
            v107[0xc] = v43[6];
            v119._0_14_ = SUB1614(v107._0_16_,0);
            v119[0xe] = v43[7];
            v119[0xf] = v43[0xf];
            v44._2_14_ = SUB1614(v119._0_16_,2);
            v44._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v34);
            v56._4_12_ = SUB1612(v119._0_16_,4);
            v56._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v44._0_16_,0));
            v67._6_10_ = SUB1610(v119._0_16_,6);
            v67._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v56._0_16_,0));
            v79._8_8_ = SUB168(v119._0_16_,8);
            v79._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v67._0_16_,0));
            v89._10_6_ = SUB166(v119._0_16_,10);
            v89._0_9_ = SUB169(v79._0_16_,0);
            v89[9] = SUB161(v32._0_16_,4);
            v101._12_4_ = SUB164(v119._0_16_,0xc);
            v101._0_11_ = SUB1611(v89._0_16_,0);
            v101[0xb] = SUB161(v32._0_16_,5);
            v113._14_2_ = SUB162(v119._0_16_,0xe);
            v113._0_13_ = SUB1613(v101._0_16_,0);
            v113[0xd] = SUB161(v32._0_16_,6);
            v125._0_15_ = SUB1615(v113._0_16_,0);
            v125[0xf] = SUB161(v32._0_16_,7);
            v42 = v44._0_2_ + ((v56._0_4_ as u32) >> 0x10) as i16 + ((v67._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v79._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v43[4]) + CONCAT11(SUB161(v32._0_16_,5),v43[5]) + CONCAT11(SUB161(v32._0_16_,6),v43[6]) + SUB162(v125._0_16_,0xe);
            if v42 != 0 {
              v25 = (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27 + 0x20,v42,v25)) as u64;
            }
            v35 = -(SUB161(v45._0_16_,0) == b':') & -(SUB161(v46._0_16_,0) == b'/') & v5;
            v45[1] = -(SUB161(v45._0_16_,1) == b':') & -(SUB161(v46._0_16_,1) == b'/') & v6;
            v45[2] = -(SUB161(v45._0_16_,2) == b':') & -(SUB161(v46._0_16_,2) == b'/') & v7;
            v45[3] = -(SUB161(v45._0_16_,3) == b':') & -(SUB161(v46._0_16_,3) == b'/') & v8;
            v45[4] = -(SUB161(v45._0_16_,4) == b':') & -(SUB161(v46._0_16_,4) == b'/') & v9;
            v45[5] = -(SUB161(v45._0_16_,5) == b':') & -(SUB161(v46._0_16_,5) == b'/') & v10;
            v45[6] = -(SUB161(v45._0_16_,6) == b':') & -(SUB161(v46._0_16_,6) == b'/') & v11;
            v45[7] = -(SUB161(v45._0_16_,7) == b':') & -(SUB161(v46._0_16_,7) == b'/') & v12;
            v45[8] = -(SUB161(v45._0_16_,8) == b':') & -(SUB161(v46._0_16_,8) == b'/') & v13;
            v45[9] = -(SUB161(v45._0_16_,9) == b':') & -(SUB161(v46._0_16_,9) == b'/') & v14;
            v45[10] = -(SUB161(v45._0_16_,10) == b':') & -(SUB161(v46._0_16_,10) == b'/') & v15;
            v45[0xb] = -(SUB161(v45._0_16_,0xb) == b':') & -(SUB161(v46._0_16_,0xb) == b'/') & v16;
            v45[0xc] = -(SUB161(v45._0_16_,0xc) == b':') & -(SUB161(v46._0_16_,0xc) == b'/') & v17;
            v45[0xd] = -(SUB161(v45._0_16_,0xd) == b':') & -(SUB161(v46._0_16_,0xd) == b'/') & v18;
            v45[0xe] = -(SUB161(v45._0_16_,0xe) == b':') & -(SUB161(v46._0_16_,0xe) == b'/') & v19;
            v45[0xf] = -(SUB161(v45._0_16_,0xf) == b':') & -(SUB161(v46._0_16_,0xf) == b'/') & v20;
            v32._0_16_ = NEON_ext(v45._0_16_,v45._0_16_,8,1);
            v57._0_4_ = (v45[1] as u32) << 0x10;
            v57._5_11_ = SUB1611(v45._0_16_,5);
            v57[4] = v45[2];
            v70._7_9_ = SUB169(v45._0_16_,7);
            v70._0_6_ = SUB166(v57._0_16_,0);
            v70[6] = v45[3];
            v82._9_7_ = SUB167(v45._0_16_,9);
            v82._0_8_ = SUB168(v70._0_16_,0);
            v82[8] = v45[4];
            v96._11_5_ = SUB165(v45._0_16_,0xb);
            v96._0_10_ = SUB1610(v82._0_16_,0);
            v96[10] = v45[5];
            v108._13_3_ = SUB163(v45._0_16_,0xd);
            v108._0_12_ = SUB1612(v96._0_16_,0);
            v108[0xc] = v45[6];
            v120._0_14_ = SUB1614(v108._0_16_,0);
            v120[0xe] = v45[7];
            v120[0xf] = v45[0xf];
            v46._2_14_ = SUB1614(v120._0_16_,2);
            v46._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v35);
            v58._4_12_ = SUB1612(v120._0_16_,4);
            v58._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v46._0_16_,0));
            v69._6_10_ = SUB1610(v120._0_16_,6);
            v69._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v58._0_16_,0));
            v81._8_8_ = SUB168(v120._0_16_,8);
            v81._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v69._0_16_,0));
            v90._10_6_ = SUB166(v120._0_16_,10);
            v90._0_9_ = SUB169(v81._0_16_,0);
            v90[9] = SUB161(v32._0_16_,4);
            v102._12_4_ = SUB164(v120._0_16_,0xc);
            v102._0_11_ = SUB1611(v90._0_16_,0);
            v102[0xb] = SUB161(v32._0_16_,5);
            v114._14_2_ = SUB162(v120._0_16_,0xe);
            v114._0_13_ = SUB1613(v102._0_16_,0);
            v114[0xd] = SUB161(v32._0_16_,6);
            v126._0_15_ = SUB1615(v114._0_16_,0);
            v126[0xf] = SUB161(v32._0_16_,7);
            v42 = v46._0_2_ + ((v58._0_4_ as u32) >> 0x10) as i16 + ((v69._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v81._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v45[4]) + CONCAT11(SUB161(v32._0_16_,5),v45[5]) + CONCAT11(SUB161(v32._0_16_,6),v45[6]) + SUB162(v126._0_16_,0xe);
            if v42 != 0 {
              v25 = (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27 + 0x30,v42,v25)) as u64;
            }
            v28 = v27 + 0x40;
            if !((v27 + 0x82 < v4 && (v27 = v27 + 0x40, v28 = v27, v25 & 1 == 0))) {
              break;
            }
          }
        }
        else {
          v25 = 0;
          v28 = 0;
        }
        v20 = dat_10774e81f;
        v19 = dat_10774e81e;
        v18 = dat_10774e81d;
        v17 = dat_10774e81c;
        v16 = dat_10774e81b;
        v15 = dat_10774e81a;
        v14 = dat_10774e819;
        v13 = dat_10774e818;
        v12 = dat_10774e817;
        v11 = dat_10774e816;
        v10 = dat_10774e815;
        v9 = dat_10774e814;
        v8 = dat_10774e813;
        v7 = dat_10774e812;
        v6 = dat_10774e811;
        v5 = dat_10774e810;
        if (v25 & 1 == 0 && (v28 + 0x12 < v4)) {
          loop {
            v1 = (v3 as i64 + v28) as *mut u8;
            v29[0] = -(*v1 == b':') & -(v1[2] == b'/');
            v29[1] = -(v1[1] == b':') & -(v1[3] == b'/');
            v29[2] = -(v1[2] == b':') & -(v1[4] == b'/');
            v29[3] = -(v1[3] == b':') & -(v1[5] == b'/');
            v29[4] = -(v1[4] == b':') & -(v1[6] == b'/');
            v29[5] = -(v1[5] == b':') & -(v1[7] == b'/');
            v29[6] = -(v1[6] == b':') & -(v1[8] == b'/');
            v29[7] = -(v1[7] == b':') & -(v1[9] == b'/');
            v29[8] = -(v1[8] == b':') & -(v1[10] == b'/');
            v29[9] = -(v1[9] == b':') & -(v1[0xb] == b'/');
            v29[10] = -(v1[10] == b':') & -(v1[0xc] == b'/');
            v29[0xb] = -(v1[0xb] == b':') & -(v1[0xd] == b'/');
            v29[0xc] = -(v1[0xc] == b':') & -(v1[0xe] == b'/');
            v29[0xd] = -(v1[0xd] == b':') & -(v1[0xf] == b'/');
            v29[0xe] = -(v1[0xe] == b':') & -(v1[0x10] == b'/');
            v29[0xf] = -(v1[0xf] == b':') & -(v1[0x11] == b'/');
            v129._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x11] == b'/'),CONCAT17(-(v1[0x10] == b'/'),CONCAT16(-(v1[0xf] == b'/'),CONCAT15(-(v1[0xe] == b'/'),CONCAT14(-(v1[0xd] == b'/'),CONCAT13(-(v1[0xc] == b'/'),CONCAT12(-(v1[0xb] == b'/'),CONCAT11(-(v1[10] == b'/'),-(v1[9] == b'/')))))))))) << 0x38,1);
            v129[0] = NEON_umaxv(v29._0_16_,1);
            if SUB164(v129._0_16_,0) & 1 != 0 { // branch-flip
              v30 = v29[0] & v5;
              v38[1] = v29[1] & v6;
              v38[2] = v29[2] & v7;
              v38[3] = v29[3] & v8;
              v38[4] = v29[4] & v9;
              v38[5] = v29[5] & v10;
              v38[6] = v29[6] & v11;
              v38[7] = v29[7] & v12;
              v38[8] = v29[8] & v13;
              v38[9] = v29[9] & v14;
              v38[10] = v29[10] & v15;
              v38[0xb] = v29[0xb] & v16;
              v38[0xc] = v29[0xc] & v17;
              v38[0xd] = v29[0xd] & v18;
              v38[0xe] = v29[0xe] & v19;
              v38[0xf] = v29[0xf] & v20;
              v32._0_16_ = NEON_ext(v38._0_16_,v38._0_16_,8,1);
              v51._0_4_ = (v38[1] as u32) << 0x10;
              v51._5_11_ = SUB1611(v38._0_16_,5);
              v51[4] = v38[2];
              v64._7_9_ = SUB169(v38._0_16_,7);
              v64._0_6_ = SUB166(v51._0_16_,0);
              v64[6] = v38[3];
              v76._9_7_ = SUB167(v38._0_16_,9);
              v76._0_8_ = SUB168(v64._0_16_,0);
              v76[8] = v38[4];
              v93._11_5_ = SUB165(v38._0_16_,0xb);
              v93._0_10_ = SUB1610(v76._0_16_,0);
              v93[10] = v38[5];
              v105._13_3_ = SUB163(v38._0_16_,0xd);
              v105._0_12_ = SUB1612(v93._0_16_,0);
              v105[0xc] = v38[6];
              v117._0_14_ = SUB1614(v105._0_16_,0);
              v117[0xe] = v38[7];
              v117[0xf] = v38[0xf];
              v39._2_14_ = SUB1614(v117._0_16_,2);
              v39._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v30);
              v52._4_12_ = SUB1612(v117._0_16_,4);
              v52._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v39._0_16_,0));
              v63._6_10_ = SUB1610(v117._0_16_,6);
              v63._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v52._0_16_,0));
              v75._8_8_ = SUB168(v117._0_16_,8);
              v75._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v63._0_16_,0));
              v87._10_6_ = SUB166(v117._0_16_,10);
              v87._0_9_ = SUB169(v75._0_16_,0);
              v87[9] = SUB161(v32._0_16_,4);
              v99._12_4_ = SUB164(v117._0_16_,0xc);
              v99._0_11_ = SUB1611(v87._0_16_,0);
              v99[0xb] = SUB161(v32._0_16_,5);
              v111._14_2_ = SUB162(v117._0_16_,0xe);
              v111._0_13_ = SUB1613(v99._0_16_,0);
              v111[0xd] = SUB161(v32._0_16_,6);
              v123._0_15_ = SUB1615(v111._0_16_,0);
              v123[0xf] = SUB161(v32._0_16_,7);
              v25 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v28,v39._0_2_ + ((v52._0_4_ as u32) >> 0x10) as i16 + ((v63._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v75._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v38[4]) + CONCAT11(SUB161(v32._0_16_,5),v38[5]) + CONCAT11(SUB161(v32._0_16_,6),v38[6]) + SUB162(v123._0_16_,0xe),0);
            }
            else {
              v25 = 0;
            }
            if !((v28 + 0x22 < v4 && (v28 = v28 + 0x10, v25 & 1 == 0))) {
              break;
            }
          }
        }
        v1 = (v3 as i64 + (v4 - 0x12)) as *mut u8;
        v31[0] = -(*v1 == b':') & -(v1[2] == b'/');
        v31[1] = -(v1[1] == b':') & -(v1[3] == b'/');
        v31[2] = -(v1[2] == b':') & -(v1[4] == b'/');
        v31[3] = -(v1[3] == b':') & -(v1[5] == b'/');
        v31[4] = -(v1[4] == b':') & -(v1[6] == b'/');
        v31[5] = -(v1[5] == b':') & -(v1[7] == b'/');
        v31[6] = -(v1[6] == b':') & -(v1[8] == b'/');
        v31[7] = -(v1[7] == b':') & -(v1[9] == b'/');
        v31[8] = -(v1[8] == b':') & -(v1[10] == b'/');
        v31[9] = -(v1[9] == b':') & -(v1[0xb] == b'/');
        v31[10] = -(v1[10] == b':') & -(v1[0xc] == b'/');
        v31[0xb] = -(v1[0xb] == b':') & -(v1[0xd] == b'/');
        v31[0xc] = -(v1[0xc] == b':') & -(v1[0xe] == b'/');
        v31[0xd] = -(v1[0xd] == b':') & -(v1[0xf] == b'/');
        v31[0xe] = -(v1[0xe] == b':') & -(v1[0x10] == b'/');
        v31[0xf] = -(v1[0xf] == b':') & -(v1[0x11] == b'/');
        v130._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x11] == b'/'),CONCAT17(-(v1[0x10] == b'/'),CONCAT16(-(v1[0xf] == b'/'),CONCAT15(-(v1[0xe] == b'/'),CONCAT14(-(v1[0xd] == b'/'),CONCAT13(-(v1[0xc] == b'/'),CONCAT12(-(v1[0xb] == b'/'),CONCAT11(-(v1[10] == b'/'),-(v1[9] == b'/')))))))))) << 0x38,1);
        v130[0] = NEON_umaxv(v31._0_16_,1);
        if SUB164(v130._0_16_,0) & 1 != 0 { // branch-flip
          v37 = v31[0] & dat_10774e810;
          v49[1] = v31[1] & dat_10774e811;
          v49[2] = v31[2] & dat_10774e812;
          v49[3] = v31[3] & dat_10774e813;
          v49[4] = v31[4] & dat_10774e814;
          v49[5] = v31[5] & dat_10774e815;
          v49[6] = v31[6] & dat_10774e816;
          v49[7] = v31[7] & dat_10774e817;
          v49[8] = v31[8] & dat_10774e818;
          v49[9] = v31[9] & dat_10774e819;
          v49[10] = v31[10] & dat_10774e81a;
          v49[0xb] = v31[0xb] & dat_10774e81b;
          v49[0xc] = v31[0xc] & dat_10774e81c;
          v49[0xd] = v31[0xd] & dat_10774e81d;
          v49[0xe] = v31[0xe] & dat_10774e81e;
          v49[0xf] = v31[0xf] & dat_10774e81f;
          v32._0_16_ = NEON_ext(v49._0_16_,v49._0_16_,8,1);
          v61._0_4_ = (v49[1] as u32) << 0x10;
          v61._5_11_ = SUB1611(v49._0_16_,5);
          v61[4] = v49[2];
          v74._7_9_ = SUB169(v49._0_16_,7);
          v74._0_6_ = SUB166(v61._0_16_,0);
          v74[6] = v49[3];
          v86._9_7_ = SUB167(v49._0_16_,9);
          v86._0_8_ = SUB168(v74._0_16_,0);
          v86[8] = v49[4];
          v98._11_5_ = SUB165(v49._0_16_,0xb);
          v98._0_10_ = SUB1610(v86._0_16_,0);
          v98[10] = v49[5];
          v110._13_3_ = SUB163(v49._0_16_,0xd);
          v110._0_12_ = SUB1612(v98._0_16_,0);
          v110[0xc] = v49[6];
          v122._0_14_ = SUB1614(v110._0_16_,0);
          v122[0xe] = v49[7];
          v122[0xf] = v49[0xf];
          v50._2_14_ = SUB1614(v122._0_16_,2);
          v50._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v37);
          v62._4_12_ = SUB1612(v122._0_16_,4);
          v62._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v50._0_16_,0));
          v73._6_10_ = SUB1610(v122._0_16_,6);
          v73._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v62._0_16_,0));
          v85._8_8_ = SUB168(v122._0_16_,8);
          v85._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v73._0_16_,0));
          v92._10_6_ = SUB166(v122._0_16_,10);
          v92._0_9_ = SUB169(v85._0_16_,0);
          v92[9] = SUB161(v32._0_16_,4);
          v104._12_4_ = SUB164(v122._0_16_,0xc);
          v104._0_11_ = SUB1611(v92._0_16_,0);
          v104[0xb] = SUB161(v32._0_16_,5);
          v116._14_2_ = SUB162(v122._0_16_,0xe);
          v116._0_13_ = SUB1613(v104._0_16_,0);
          v116[0xd] = SUB161(v32._0_16_,6);
          v128._0_15_ = SUB1615(v116._0_16_,0);
          v128[0xf] = SUB161(v32._0_16_,7);
          if (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v4 - 0x12,v50._0_2_ + ((v62._0_4_ as u32) >> 0x10) as i16 + ((v73._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v85._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v49[4]) + CONCAT11(SUB161(v32._0_16_,5),v49[5]) + CONCAT11(SUB161(v32._0_16_,6),v49[6]) + SUB162(v128._0_16_,0xe),v25)) & 1 != 0 {
            /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
          }
        }
        else if v25 & 1 != 0 {
          /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
        }
      }
      else {
        v25 = v4 + 1;
        v26 = v3;
        loop {
          if *v26 == 0x2f3a && *(&mut v26[1] as *mut u8) == b'/' {
            /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
          }
          v26 = (v26 as i64 + 1) as *mut i16;
          v25 -= 1;
          if !(4 <= v25) {
            break;
          }
        }
      }
    }
    else if (v4 == 3 && (*v3 == 0x2f3a && *(&mut v3[1] as *mut u8) == b'/')) {
      /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
    }
    v193 = core::ptr::null_mut__;
    v196 = 1;
    v195 = 0x3a0000003a;
    v21 = v3;
    v192 = v4;
    v194 = v4;
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v23,&mut v21);
    if v23[0] & 1 != 0 {
      if 0x10 <= v191 { // branch-flip
        if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x40,v3,v191) == 1 {
// label_101929584:
          *a0 = 1;
          v27 = a1[1];
          a0[1] = *a1;
          a0[2] = v27;
          a0[3] = a1[2];
          return;
        }
      }
      else {
        while v191 != 0 {
          v26 = (v3 as i64 + 1) as *mut i16;
          if *(v3 as *mut u8) == b'@' {
            /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
          }
          v191 -= 1;
          v3 = v26;
        }
      }
    }
    __RNvCsltTK35yF6pL_14delta_headless13absolute_path(&mut v21,a1);
  }
  else {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&mut v21);
    if v21 == 0xffffffffffffffff as *mut i16 {
      v24 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECsltTK35yF6pL_14delta_headless(v192,0x107dbb185,0x25);
      *a0 = 2;
      a0[1] = v24;
      return;
    }
    v22 = v21;
    v189 = v192;
    v190 = v193 as u64;
    __RNvCsltTK35yF6pL_14delta_headless13absolute_path(&mut v21,&mut v22);
  }
  if v21 == 0xffffffffffffffff as *mut i16 {
    *a0 = 2;
    a0[1] = v192;
    return;
  }
  *a0 = 0;
  a0[1] = v21 as u64;
  a0[2] = v192;
  a0[3] = v193 as u64;
  return;
}
