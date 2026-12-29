// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::normalize_custom_provider_base_url
// Address: 0x104a5f19c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(unsigned long *a0) // return-dupe x2
{
  char (*v1)[16]; // x8
  unsigned char v2; // b1 | b4 | ram 0x10774e810 | stack - 0x180 | w10 | w11
  unsigned char v3; // h1 | h4 | ram 0x10774e811 | stack - 0x17f | w10 | w12 | w13 | w9
  undefined7 v4; // tmp
  char v5 [16]; // d0 | q0 | q1 | stack - 0x128 | stack - 0x130 | stack - 0xd0 | stack - 0xd7 | stack - 0xd8 | x1
  unsigned char v6; // ram 0x10774e812 | s1 | s4 | stack - 0x17e
  unsigned char v7; // ram 0x10774e813 | s1 | s4 | stack - 0x17d
  unsigned char v8; // d1 | d4 | ram 0x10774e814 | stack - 0x17c
  unsigned char v9; // d1 | d4 | ram 0x10774e815 | stack - 0x17b
  unsigned char v10; // d1 | d4 | ram 0x10774e816 | stack - 0x17a
  unsigned char v11; // d1 | d4 | ram 0x10774e817 | stack - 0x179
  unsigned char v12; // q1 | q4 | ram 0x10774e818 | stack - 0x178
  unsigned char v13; // q1 | q4 | ram 0x10774e819 | stack - 0x177
  unsigned char v14; // q1 | q4 | ram 0x10774e81a | stack - 0x176
  unsigned char v15; // q1 | q4 | ram 0x10774e81b | stack - 0x175
  unsigned char v16; // q1 | q4 | ram 0x10774e81c | stack - 0x174
  unsigned char v17; // q1 | q4 | ram 0x10774e81d | stack - 0x173
  unsigned char v18; // q1 | q4 | ram 0x10774e81e | stack - 0x172
  unsigned char v19; // q1 | q4 | ram 0x10774e81f | stack - 0x171
  unsigned char v20; // stack - 0xe8 | w8
  int *******v21; // stack - 0x170 | stack - 0xe8 | x0 | x11 | x22
  int *******v22; // d0 | stack - 0x160 | stack - 0x90 | x1 | x22
  char v23 [16]; // d0 | q0 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x88 | stack - 0x90 | stack - 0xe0 | x1 | x20 | x21 | x8
  void *v24; // stack - 0x140 | x1 | x20 | x8
  char v25; // stack - 0x61
  int v26; // w0
  char *v27; // x0
  unsigned long v28; // x0 | x1 | x23
  int *******v29; // stack - 0x90 | x1 | x26
  unsigned long v30; // x0 | x20 | x3
  unsigned int v31; // w10 | w12 | w8 | w9
  void *v32; // q0 | stack - 0x140 | stack - 0x158 | stack - 0x88 | x0 | x20 | x23 | x24 | x8
  int *******v33; // x8
  int *******v34; // stack - 0x80 | x10 | x24 | x8
  unsigned int v35; // w9
  void *v36; // q0 | stack - 0x140 | stack - 0x158 | stack - 0x88 | stack - 0xe0 | x0 | x11 | x20 | x23 | x24 | x25 | x8 | x9
  void *v37; // x10 | x12
  unsigned int v38; // w11 | w13
  int *******v39; // stack - 0x170 | stack - 0x80 | stack - 0xe8 | x0 | x1 | x10 | x11 | x22
  int *******v40; // stack - 0x138 | stack - 0x150 | stack - 0x160 | stack - 0x168 | stack - 0x80 | stack - 0xe0 | x1 | x21 | x8
  int *******v41; // stack - 0x160 | stack - 0x170 | stack - 0x90 | stack - 0xe8 | x0 | x1 | x11 | x22
  void *v42; // x0 | x23
  void *v43; // stack - 0xe0 | x23 | x24
  char v44 [16]; // b0 | d0 | h0 | q0 | s0
  unsigned char v45; // b0 | tmps1
  char v46 [16]; // b0 | d0 | h0 | q0 | s0
  char v47 [16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2 | x1:x0
  unsigned char v48; // b0 | tmps1
  unsigned char v49; // b0 | tmps1
  unsigned char v50; // b0 | tmps1
  unsigned char v51; // b0 | tmps1
  unsigned char v52; // b0 | tmps1
  char v53 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v54 [16]; // h0 | q0
  char v55 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v56 [16]; // h0 | q0
  short v57; // h0 | w2
  char v58 [16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x1b0 | tmpd1 | tmpq1 | tmps1
  char v59 [16]; // h0 | q0
  char v60 [16]; // d0 | h0 | q0 | q5 | s0 | stack - 0x180 | tmpd1 | tmpq1 | tmps1
  char v61 [16]; // h0 | q0 | q6 | stack - 0x190
  char v62 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v63 [16]; // h0 | q0
  char v64 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v65 [16]; // h0 | q0
  char v66 [16]; // d0 | q0 | s0 | tmps1
  char v67 [16]; // q0 | s0
  char v68 [16]; // d0 | q0 | s0 | tmps1
  char v69 [16]; // q0 | s0
  char v70 [16]; // d0 | q0 | s0 | tmps1
  char v71 [16]; // q0 | s0
  char v72 [16]; // d0 | q0 | s0 | tmps1
  char v73 [16]; // q0 | s0
  char v74 [16]; // d0 | q0 | s0 | tmps1
  char v75 [16]; // q0 | s0
  char v76 [16]; // d0 | q0 | s0 | tmps1
  char v77 [16]; // q0 | s0
  char v78 [16]; // d0 | q0
  char v79 [16]; // d0 | q0 | s0 | tmps1
  char v80 [16]; // d0 | q0
  char v81 [16]; // d0 | q0 | s0 | tmps1
  char v82 [16]; // d0 | q0
  char v83 [16]; // d0 | q0 | s0 | tmps1
  char v84 [16]; // d0 | q0
  char v85 [16]; // d0 | q0 | s0 | tmps1
  char v86 [16]; // d0 | q0
  char v87 [16]; // d0 | q0 | s0 | tmps1
  char v88 [16]; // d0 | q0
  char v89 [16]; // d0 | q0 | s0 | tmps1
  char v90 [16]; // d0 | q0
  char v91 [16]; // d0 | q0 | tmpd1
  char v92 [16]; // d0 | q0
  char v93 [16]; // d0 | q0 | tmpd1
  char v94 [16]; // d0 | q0
  char v95 [16]; // d0 | q0 | tmpd1
  char v96 [16]; // d0 | q0
  char v97 [16]; // d0 | q0 | tmpd1
  char v98 [16]; // d0 | q0
  char v99 [16]; // d0 | q0 | tmpd1
  char v100 [16]; // d0 | q0
  char v101 [16]; // d0 | q0 | tmpd1
  char v102 [16]; // q0 | tmpd2
  char v103 [16]; // q0 | tmpd2
  char v104 [16]; // q0 | tmpd2
  char v105 [16]; // q0 | tmpd2
  char v106 [16]; // q0 | tmpd2
  char v107 [16]; // q0 | tmpd2
  char v108 [16]; // d0 | q0 | tmpd1
  char v109 [16]; // d0 | q0 | tmpd1
  char v110 [16]; // d0 | q0 | tmpd1
  char v111 [16]; // d0 | q0 | tmpd1
  char v112 [16]; // d0 | q0 | tmpd1
  char v113 [16]; // d0 | q0 | tmpd1
  char v114 [16]; // q0 | tmpd2
  char v115 [16]; // q0 | tmpd2
  char v116 [16]; // q0 | tmpd2
  char v117 [16]; // q0 | tmpd2
  char v118 [16]; // q0 | tmpd2
  char v119 [16]; // q0 | tmpd2
  char v120 [16]; // d0 | q0 | tmpd1
  char v121 [16]; // d0 | q0 | tmpd1
  char v122 [16]; // d0 | q0 | tmpd1
  char v123 [16]; // d0 | q0 | tmpd1
  char v124 [16]; // d0 | q0 | tmpd1
  char v125 [16]; // d0 | q0 | tmpd1
  char v126 [16]; // q0 | tmpd2
  char v127 [16]; // q0 | tmpd2
  char v128 [16]; // q0 | tmpd2
  char v129 [16]; // q0 | tmpd2
  char v130 [16]; // q0 | tmpd2
  char v131 [16]; // q0 | tmpd2
  char v132 [16]; // d0 | q0 | tmpd1
  char v133 [16]; // d0 | q0 | tmpd1
  char v134 [16]; // d0 | q0 | tmpd1
  char v135 [16]; // d0 | q0 | tmpd1
  char v136 [16]; // d0 | q0 | tmpd1
  char v137 [16]; // d0 | q0 | tmpd1
  char v138 [16]; // q0 | tmpd2
  char v139 [16]; // q0 | tmpd2
  char v140 [16]; // q0 | tmpd2
  char v141 [16]; // q0 | tmpd2
  char v142 [16]; // q0 | tmpd2
  char v143 [16]; // q0 | tmpd2
  char v144 [16]; // b1 | q1
  char v145 [16]; // b1 | q1
  char v146 [16]; // b1 | q1
  unsigned char v147; // d1
  unsigned char v148; // q1
  unsigned char v149; // q1
  unsigned char v150; // q1
  unsigned char v151; // q1
  unsigned char v152; // q1
  unsigned char v153; // q1
  unsigned char v154; // q1
  unsigned char v155; // q1
  char v156; // b16 | stack - 0x1c0 | w8
  char v157; // h16 | stack - 0x1bf
  char v158; // s16 | stack - 0x1be
  char v159; // s16 | stack - 0x1bd
  char v160; // d16 | stack - 0x1bc
  char v161; // d16 | stack - 0x1bb
  char v162; // d16 | stack - 0x1ba
  char v163; // d16 | stack - 0x1b9
  char v164; // q16 | stack - 0x1b8
  char v165; // q16 | stack - 0x1b7
  char v166; // q16 | stack - 0x1b6
  char v167; // q16 | stack - 0x1b5
  char v168; // q16 | stack - 0x1b4
  char v169; // q16 | stack - 0x1b3
  char v170; // q16 | stack - 0x1b2
  char v171; // q16 | stack - 0x1b1
  char v172; // b17 | stack - 0x1d0
  char v173; // h17 | stack - 0x1cf
  char v174; // s17 | stack - 0x1ce
  char v175; // s17 | stack - 0x1cd
  char v176; // d17 | stack - 0x1cc
  char v177; // d17 | stack - 0x1cb
  char v178; // d17 | stack - 0x1ca
  char v179; // d17 | stack - 0x1c9
  char v180; // q17 | stack - 0x1c8
  char v181; // q17 | stack - 0x1c7
  char v182; // q17 | stack - 0x1c6
  char v183; // q17 | stack - 0x1c5
  char v184; // q17 | stack - 0x1c4
  char v185; // q17 | stack - 0x1c3
  char v186; // q17 | stack - 0x1c2
  char v187; // q17 | stack - 0x1c1
  char v188; // b18 | stack - 0x1e0
  char v189; // h18 | stack - 0x1df
  char v190; // s18 | stack - 0x1de
  char v191; // s18 | stack - 0x1dd
  char v192; // d18 | stack - 0x1dc
  char v193; // d18 | stack - 0x1db
  char v194; // d18 | stack - 0x1da
  char v195; // d18 | stack - 0x1d9
  char v196; // q18 | stack - 0x1d8
  char v197; // q18 | stack - 0x1d7
  char v198; // q18 | stack - 0x1d6
  char v199; // q18 | stack - 0x1d5
  char v200; // q18 | stack - 0x1d4
  char v201; // q18 | stack - 0x1d3
  char v202; // q18 | stack - 0x1d2
  char v203; // q18 | stack - 0x1d1
  int *******v204; // stack - 0x160 | stack - 0x168 | stack - 0xe0 | x1 | x21
  int *******v205; // stack - 0x150 | stack - 0x80 | x21 | x8
  int *******v206; // stack - 0x138 | x0 | x21
  unsigned int v207; // stack - 0x114 | w3
  unsigned long v208; // stack - 0x98 | stack - 0xf0 | x8 | x9
  unsigned char v209; // stack - 0xe7 | w8
  unsigned char v210; // stack - 0xe6 | w9
  undefined5 v211; // stack - 0xe5
  char v212; // stack - 0xe0
  undefined7 v213; // stack - 0xdf
  char v214; // stack - 0xd8
  undefined7 v215; // stack - 0xd7
  unsigned long v216; // q0 | stack - 0x128 | stack - 0xd0
  unsigned long v217; // q1 | stack - 0x118 | stack - 0xc0
  unsigned long v218; // stack - 0x98 | x8 | x9
  void *v219; // q0 | stack - 0x158 | stack - 0x88 | x0 | x23
  int *******v220; // stack - 0x150 | stack - 0x80 | x10 | x8
  unsigned long v221; // stack - 0x70
  
  *(unsigned __int128 *)v47 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings();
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
  v40 = SUB168(*(unsigned __int128 *)v47,8);
  v41 = SUB168(*(unsigned __int128 *)v47,0);
  v21 = v41; // branch-flip
  v204 = v40;
  if (4 <= v40) {
    if (0x12 <= v40) { // branch-flip
      v211 = SUB165(*(unsigned __int128 *)v47,3);
      v210 = SUB161(*(unsigned __int128 *)v47,2);
      v209 = SUB161(*(unsigned __int128 *)v47,1);
      v20 = SUB161(*(unsigned __int128 *)v47,0);
      v213 = SUB167(*(unsigned __int128 *)v47,9);
      v212 = SUB161(*(unsigned __int128 *)v47,8);
      v215 = 0x1086b3d;
      v214 = 0x14;
      v216 = 2;
      if (0x43 <= v40) { // branch-flip
        v32 = NULL;
        do {
          v1 = (char (*)[16])((long)v41 + (long)&v32[0x20]);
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
          v147 = -(v1[-2][9] == '/');
          v148 = -(v1[-2][10] == '/');
          v149 = -(v1[-2][0xb] == '/');
          v150 = -(v1[-2][0xc] == '/');
          v151 = -(v1[-2][0xd] == '/');
          v152 = -(v1[-2][0xe] == '/');
          v153 = -(v1[-2][0xf] == '/');
          v154 = -(v1[-1][0] == '/');
          v155 = -(v1[-1][1] == '/');
          v47[0] = -(v1[-2][0] == ':') & -(v1[-2][2] == '/');
          v47[1] = -(v1[-2][1] == ':') & -(v1[-2][3] == '/');
          v47[2] = -(v1[-2][2] == ':') & -(v1[-2][4] == '/');
          v47[3] = -(v1[-2][3] == ':') & -(v1[-2][5] == '/');
          v47[4] = -(v1[-2][4] == ':') & -(v1[-2][6] == '/');
          v47[5] = -(v1[-2][5] == ':') & -(v1[-2][7] == '/');
          v47[6] = -(v1[-2][6] == ':') & -(v1[-2][8] == '/');
          v47[7] = -(v1[-2][7] == ':') & v147;
          v47[8] = -(v1[-2][8] == ':') & v148;
          v47[9] = -(v1[-2][9] == ':') & v149;
          v47[10] = -(v1[-2][10] == ':') & v150;
          v47[0xb] = -(v1[-2][0xb] == ':') & v151;
          v47[0xc] = -(v1[-2][0xc] == ':') & v152;
          v47[0xd] = -(v1[-2][0xd] == ':') & v153;
          v47[0xe] = -(v1[-2][0xe] == ':') & v154;
          v47[0xf] = -(v1[-2][0xf] == ':') & v155;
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
          *(unsigned __int128 *)v58 = *v1;
          *(unsigned __int128 *)v60 = v1[1];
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
          *(unsigned __int128 *)v61 = *(char (*)[16])&v1[1][2];
          v146._1_15_ = SUB1615(ZEXT916(CONCAT18(v155,CONCAT17(v154,CONCAT16(v153,CONCAT15(v152,CONCAT14(v151,CONCAT13(v150,CONCAT12(v149,CONCAT11(v148,v147))))))))) << 0x38,1);
          v146[0] = NEON_umaxv(*(unsigned __int128 *)v47,1);
          if (SUB164(*(unsigned __int128 *)v146,0) & 1) { // branch-flip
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
            *(unsigned __int128 *)v47 = NEON_ext(*(unsigned __int128 *)v62,*(unsigned __int128 *)v62,8,1);
            *(int *)v74 = (unsigned int)v62[1] << 0x10;
            v74._5_11_ = SUB1611(*(unsigned __int128 *)v62,5);
            v74[4] = v62[2];
            v87._7_9_ = SUB169(*(unsigned __int128 *)v62,7);
            v87._0_6_ = SUB166(*(unsigned __int128 *)v74,0);
            v87[6] = v62[3];
            v99._9_7_ = SUB167(*(unsigned __int128 *)v62,9);
            *(unsigned long *)v99 = SUB168(*(unsigned __int128 *)v87,0);
            v99[8] = v62[4];
            v112._11_5_ = SUB165(*(unsigned __int128 *)v62,0xb);
            v112._0_10_ = SUB1610(*(unsigned __int128 *)v99,0);
            v112[10] = v62[5];
            v124._13_3_ = SUB163(*(unsigned __int128 *)v62,0xd);
            v124._0_12_ = SUB1612(*(unsigned __int128 *)v112,0);
            v124[0xc] = v62[6];
            v136._0_14_ = SUB1614(*(unsigned __int128 *)v124,0);
            v136[0xe] = v62[7];
            v136[0xf] = v62[0xf];
            v63._2_14_ = SUB1614(*(unsigned __int128 *)v136,2);
            *(short *)v63 = CONCAT11(SUB161(*(unsigned __int128 *)v47,0),v51);
            v75._4_12_ = SUB1612(*(unsigned __int128 *)v136,4);
            *(unsigned int *)v75 = CONCAT13(SUB161(*(unsigned __int128 *)v47,1),SUB163(*(unsigned __int128 *)v63,0));
            v86._6_10_ = SUB1610(*(unsigned __int128 *)v136,6);
            v86._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v47,2),SUB165(*(unsigned __int128 *)v75,0));
            *(unsigned long *)&v98[8] = SUB168(*(unsigned __int128 *)v136,8);
            *(unsigned long *)v98 = CONCAT17(SUB161(*(unsigned __int128 *)v47,3),SUB167(*(unsigned __int128 *)v86,0));
            v106._10_6_ = SUB166(*(unsigned __int128 *)v136,10);
            v106._0_9_ = SUB169(*(unsigned __int128 *)v98,0);
            v106[9] = SUB161(*(unsigned __int128 *)v47,4);
            *(unsigned int *)&v118[0xc] = SUB164(*(unsigned __int128 *)v136,0xc);
            v118._0_11_ = SUB1611(*(unsigned __int128 *)v106,0);
            v118[0xb] = SUB161(*(unsigned __int128 *)v47,5);
            *(unsigned short *)&v130[0xe] = SUB162(*(unsigned __int128 *)v136,0xe);
            v130._0_13_ = SUB1613(*(unsigned __int128 *)v118,0);
            v130[0xd] = SUB161(*(unsigned __int128 *)v47,6);
            v142._0_15_ = SUB1615(*(unsigned __int128 *)v130,0);
            v142[0xf] = SUB161(*(unsigned __int128 *)v47,7);
            v30 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&v20,v32,(unsigned short)(*(short *)v63 + (short)((unsigned int)*(unsigned int *)v75 >> 0x10) + (short)((undefined6)v86._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v98 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v47,4),v62[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,5),v62[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,6),v62[6]) + SUB162(*(unsigned __int128 *)v142,0xe)),0);
          }
          else {
            v30 = 0;
          }
          v48 = -(v172 == ':') & -(v188 == '/') & v2;
          v55[1] = -(v173 == ':') & -(v189 == '/') & v3;
          v55[2] = -(v174 == ':') & -(v190 == '/') & v6;
          v55[3] = -(v175 == ':') & -(v191 == '/') & v7;
          v55[4] = -(v176 == ':') & -(v192 == '/') & v8;
          v55[5] = -(v177 == ':') & -(v193 == '/') & v9;
          v55[6] = -(v178 == ':') & -(v194 == '/') & v10;
          v55[7] = -(v179 == ':') & -(v195 == '/') & v11;
          v55[8] = -(v180 == ':') & -(v196 == '/') & v12;
          v55[9] = -(v181 == ':') & -(v197 == '/') & v13;
          v55[10] = -(v182 == ':') & -(v198 == '/') & v14;
          v55[0xb] = -(v183 == ':') & -(v199 == '/') & v15;
          v55[0xc] = -(v184 == ':') & -(v200 == '/') & v16;
          v55[0xd] = -(v185 == ':') & -(v201 == '/') & v17;
          v55[0xe] = -(v186 == ':') & -(v202 == '/') & v18;
          v55[0xf] = -(v187 == ':') & -(v203 == '/') & v19;
          *(unsigned __int128 *)v47 = NEON_ext(*(unsigned __int128 *)v55,*(unsigned __int128 *)v55,8,1);
          *(int *)v68 = (unsigned int)v55[1] << 0x10;
          v68._5_11_ = SUB1611(*(unsigned __int128 *)v55,5);
          v68[4] = v55[2];
          v81._7_9_ = SUB169(*(unsigned __int128 *)v55,7);
          v81._0_6_ = SUB166(*(unsigned __int128 *)v68,0);
          v81[6] = v55[3];
          v93._9_7_ = SUB167(*(unsigned __int128 *)v55,9);
          *(unsigned long *)v93 = SUB168(*(unsigned __int128 *)v81,0);
          v93[8] = v55[4];
          v109._11_5_ = SUB165(*(unsigned __int128 *)v55,0xb);
          v109._0_10_ = SUB1610(*(unsigned __int128 *)v93,0);
          v109[10] = v55[5];
          v121._13_3_ = SUB163(*(unsigned __int128 *)v55,0xd);
          v121._0_12_ = SUB1612(*(unsigned __int128 *)v109,0);
          v121[0xc] = v55[6];
          v133._0_14_ = SUB1614(*(unsigned __int128 *)v121,0);
          v133[0xe] = v55[7];
          v133[0xf] = v55[0xf];
          v56._2_14_ = SUB1614(*(unsigned __int128 *)v133,2);
          *(short *)v56 = CONCAT11(SUB161(*(unsigned __int128 *)v47,0),v48);
          v69._4_12_ = SUB1612(*(unsigned __int128 *)v133,4);
          *(unsigned int *)v69 = CONCAT13(SUB161(*(unsigned __int128 *)v47,1),SUB163(*(unsigned __int128 *)v56,0));
          v80._6_10_ = SUB1610(*(unsigned __int128 *)v133,6);
          v80._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v47,2),SUB165(*(unsigned __int128 *)v69,0));
          *(unsigned long *)&v92[8] = SUB168(*(unsigned __int128 *)v133,8);
          *(unsigned long *)v92 = CONCAT17(SUB161(*(unsigned __int128 *)v47,3),SUB167(*(unsigned __int128 *)v80,0));
          v103._10_6_ = SUB166(*(unsigned __int128 *)v133,10);
          v103._0_9_ = SUB169(*(unsigned __int128 *)v92,0);
          v103[9] = SUB161(*(unsigned __int128 *)v47,4);
          *(unsigned int *)&v115[0xc] = SUB164(*(unsigned __int128 *)v133,0xc);
          v115._0_11_ = SUB1611(*(unsigned __int128 *)v103,0);
          v115[0xb] = SUB161(*(unsigned __int128 *)v47,5);
          *(unsigned short *)&v127[0xe] = SUB162(*(unsigned __int128 *)v133,0xe);
          v127._0_13_ = SUB1613(*(unsigned __int128 *)v115,0);
          v127[0xd] = SUB161(*(unsigned __int128 *)v47,6);
          v139._0_15_ = SUB1615(*(unsigned __int128 *)v127,0);
          v139[0xf] = SUB161(*(unsigned __int128 *)v47,7);
          v57 = *(short *)v56 + (short)((unsigned int)*(unsigned int *)v69 >> 0x10) + (short)((undefined6)v80._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v92 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v47,4),v55[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,5),v55[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,6),v55[6]) + SUB162(*(unsigned __int128 *)v139,0xe);
          if (v57)
            v30 = (unsigned int)v30 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&v20,&v32[0x10],(unsigned short)v57,v30);
          v49 = -(SUB161(*(unsigned __int128 *)v58,0) == ':') & -(v156 == '/') & v2;
          v58[1] = -(SUB161(*(unsigned __int128 *)v58,1) == ':') & -(v157 == '/') & v3;
          v58[2] = -(SUB161(*(unsigned __int128 *)v58,2) == ':') & -(v158 == '/') & v6;
          v58[3] = -(SUB161(*(unsigned __int128 *)v58,3) == ':') & -(v159 == '/') & v7;
          v58[4] = -(SUB161(*(unsigned __int128 *)v58,4) == ':') & -(v160 == '/') & v8;
          v58[5] = -(SUB161(*(unsigned __int128 *)v58,5) == ':') & -(v161 == '/') & v9;
          v58[6] = -(SUB161(*(unsigned __int128 *)v58,6) == ':') & -(v162 == '/') & v10;
          v58[7] = -(SUB161(*(unsigned __int128 *)v58,7) == ':') & -(v163 == '/') & v11;
          v58[8] = -(SUB161(*(unsigned __int128 *)v58,8) == ':') & -(v164 == '/') & v12;
          v58[9] = -(SUB161(*(unsigned __int128 *)v58,9) == ':') & -(v165 == '/') & v13;
          v58[10] = -(SUB161(*(unsigned __int128 *)v58,10) == ':') & -(v166 == '/') & v14;
          v58[0xb] = -(SUB161(*(unsigned __int128 *)v58,0xb) == ':') & -(v167 == '/') & v15;
          v58[0xc] = -(SUB161(*(unsigned __int128 *)v58,0xc) == ':') & -(v168 == '/') & v16;
          v58[0xd] = -(SUB161(*(unsigned __int128 *)v58,0xd) == ':') & -(v169 == '/') & v17;
          v58[0xe] = -(SUB161(*(unsigned __int128 *)v58,0xe) == ':') & -(v170 == '/') & v18;
          v58[0xf] = -(SUB161(*(unsigned __int128 *)v58,0xf) == ':') & -(v171 == '/') & v19;
          *(unsigned __int128 *)v47 = NEON_ext(*(unsigned __int128 *)v58,*(unsigned __int128 *)v58,8,1);
          *(int *)v70 = (unsigned int)v58[1] << 0x10;
          v70._5_11_ = SUB1611(*(unsigned __int128 *)v58,5);
          v70[4] = v58[2];
          v83._7_9_ = SUB169(*(unsigned __int128 *)v58,7);
          v83._0_6_ = SUB166(*(unsigned __int128 *)v70,0);
          v83[6] = v58[3];
          v95._9_7_ = SUB167(*(unsigned __int128 *)v58,9);
          *(unsigned long *)v95 = SUB168(*(unsigned __int128 *)v83,0);
          v95[8] = v58[4];
          v110._11_5_ = SUB165(*(unsigned __int128 *)v58,0xb);
          v110._0_10_ = SUB1610(*(unsigned __int128 *)v95,0);
          v110[10] = v58[5];
          v122._13_3_ = SUB163(*(unsigned __int128 *)v58,0xd);
          v122._0_12_ = SUB1612(*(unsigned __int128 *)v110,0);
          v122[0xc] = v58[6];
          v134._0_14_ = SUB1614(*(unsigned __int128 *)v122,0);
          v134[0xe] = v58[7];
          v134[0xf] = v58[0xf];
          v59._2_14_ = SUB1614(*(unsigned __int128 *)v134,2);
          *(short *)v59 = CONCAT11(SUB161(*(unsigned __int128 *)v47,0),v49);
          v71._4_12_ = SUB1612(*(unsigned __int128 *)v134,4);
          *(unsigned int *)v71 = CONCAT13(SUB161(*(unsigned __int128 *)v47,1),SUB163(*(unsigned __int128 *)v59,0));
          v82._6_10_ = SUB1610(*(unsigned __int128 *)v134,6);
          v82._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v47,2),SUB165(*(unsigned __int128 *)v71,0));
          *(unsigned long *)&v94[8] = SUB168(*(unsigned __int128 *)v134,8);
          *(unsigned long *)v94 = CONCAT17(SUB161(*(unsigned __int128 *)v47,3),SUB167(*(unsigned __int128 *)v82,0));
          v104._10_6_ = SUB166(*(unsigned __int128 *)v134,10);
          v104._0_9_ = SUB169(*(unsigned __int128 *)v94,0);
          v104[9] = SUB161(*(unsigned __int128 *)v47,4);
          *(unsigned int *)&v116[0xc] = SUB164(*(unsigned __int128 *)v134,0xc);
          v116._0_11_ = SUB1611(*(unsigned __int128 *)v104,0);
          v116[0xb] = SUB161(*(unsigned __int128 *)v47,5);
          *(unsigned short *)&v128[0xe] = SUB162(*(unsigned __int128 *)v134,0xe);
          v128._0_13_ = SUB1613(*(unsigned __int128 *)v116,0);
          v128[0xd] = SUB161(*(unsigned __int128 *)v47,6);
          v140._0_15_ = SUB1615(*(unsigned __int128 *)v128,0);
          v140[0xf] = SUB161(*(unsigned __int128 *)v47,7);
          v57 = *(short *)v59 + (short)((unsigned int)*(unsigned int *)v71 >> 0x10) + (short)((undefined6)v82._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v94 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v47,4),v58[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,5),v58[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,6),v58[6]) + SUB162(*(unsigned __int128 *)v140,0xe);
          if (v57)
            v30 = (unsigned int)v30 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&v20,&v32[0x20],(unsigned short)v57,v30);
          v50 = -(SUB161(*(unsigned __int128 *)v60,0) == ':') & -(SUB161(*(unsigned __int128 *)v61,0) == '/') & v2;
          v60[1] = -(SUB161(*(unsigned __int128 *)v60,1) == ':') & -(SUB161(*(unsigned __int128 *)v61,1) == '/') & v3;
          v60[2] = -(SUB161(*(unsigned __int128 *)v60,2) == ':') & -(SUB161(*(unsigned __int128 *)v61,2) == '/') & v6;
          v60[3] = -(SUB161(*(unsigned __int128 *)v60,3) == ':') & -(SUB161(*(unsigned __int128 *)v61,3) == '/') & v7;
          v60[4] = -(SUB161(*(unsigned __int128 *)v60,4) == ':') & -(SUB161(*(unsigned __int128 *)v61,4) == '/') & v8;
          v60[5] = -(SUB161(*(unsigned __int128 *)v60,5) == ':') & -(SUB161(*(unsigned __int128 *)v61,5) == '/') & v9;
          v60[6] = -(SUB161(*(unsigned __int128 *)v60,6) == ':') & -(SUB161(*(unsigned __int128 *)v61,6) == '/') & v10;
          v60[7] = -(SUB161(*(unsigned __int128 *)v60,7) == ':') & -(SUB161(*(unsigned __int128 *)v61,7) == '/') & v11;
          v60[8] = -(SUB161(*(unsigned __int128 *)v60,8) == ':') & -(SUB161(*(unsigned __int128 *)v61,8) == '/') & v12;
          v60[9] = -(SUB161(*(unsigned __int128 *)v60,9) == ':') & -(SUB161(*(unsigned __int128 *)v61,9) == '/') & v13;
          v60[10] = -(SUB161(*(unsigned __int128 *)v60,10) == ':') & -(SUB161(*(unsigned __int128 *)v61,10) == '/') & v14;
          v60[0xb] = -(SUB161(*(unsigned __int128 *)v60,0xb) == ':') & -(SUB161(*(unsigned __int128 *)v61,0xb) == '/') & v15;
          v60[0xc] = -(SUB161(*(unsigned __int128 *)v60,0xc) == ':') & -(SUB161(*(unsigned __int128 *)v61,0xc) == '/') & v16;
          v60[0xd] = -(SUB161(*(unsigned __int128 *)v60,0xd) == ':') & -(SUB161(*(unsigned __int128 *)v61,0xd) == '/') & v17;
          v60[0xe] = -(SUB161(*(unsigned __int128 *)v60,0xe) == ':') & -(SUB161(*(unsigned __int128 *)v61,0xe) == '/') & v18;
          v60[0xf] = -(SUB161(*(unsigned __int128 *)v60,0xf) == ':') & -(SUB161(*(unsigned __int128 *)v61,0xf) == '/') & v19;
          *(unsigned __int128 *)v47 = NEON_ext(*(unsigned __int128 *)v60,*(unsigned __int128 *)v60,8,1);
          *(int *)v72 = (unsigned int)v60[1] << 0x10;
          v72._5_11_ = SUB1611(*(unsigned __int128 *)v60,5);
          v72[4] = v60[2];
          v85._7_9_ = SUB169(*(unsigned __int128 *)v60,7);
          v85._0_6_ = SUB166(*(unsigned __int128 *)v72,0);
          v85[6] = v60[3];
          v97._9_7_ = SUB167(*(unsigned __int128 *)v60,9);
          *(unsigned long *)v97 = SUB168(*(unsigned __int128 *)v85,0);
          v97[8] = v60[4];
          v111._11_5_ = SUB165(*(unsigned __int128 *)v60,0xb);
          v111._0_10_ = SUB1610(*(unsigned __int128 *)v97,0);
          v111[10] = v60[5];
          v123._13_3_ = SUB163(*(unsigned __int128 *)v60,0xd);
          v123._0_12_ = SUB1612(*(unsigned __int128 *)v111,0);
          v123[0xc] = v60[6];
          v135._0_14_ = SUB1614(*(unsigned __int128 *)v123,0);
          v135[0xe] = v60[7];
          v135[0xf] = v60[0xf];
          v61._2_14_ = SUB1614(*(unsigned __int128 *)v135,2);
          *(short *)v61 = CONCAT11(SUB161(*(unsigned __int128 *)v47,0),v50);
          v73._4_12_ = SUB1612(*(unsigned __int128 *)v135,4);
          *(unsigned int *)v73 = CONCAT13(SUB161(*(unsigned __int128 *)v47,1),SUB163(*(unsigned __int128 *)v61,0));
          v84._6_10_ = SUB1610(*(unsigned __int128 *)v135,6);
          v84._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v47,2),SUB165(*(unsigned __int128 *)v73,0));
          *(unsigned long *)&v96[8] = SUB168(*(unsigned __int128 *)v135,8);
          *(unsigned long *)v96 = CONCAT17(SUB161(*(unsigned __int128 *)v47,3),SUB167(*(unsigned __int128 *)v84,0));
          v105._10_6_ = SUB166(*(unsigned __int128 *)v135,10);
          v105._0_9_ = SUB169(*(unsigned __int128 *)v96,0);
          v105[9] = SUB161(*(unsigned __int128 *)v47,4);
          *(unsigned int *)&v117[0xc] = SUB164(*(unsigned __int128 *)v135,0xc);
          v117._0_11_ = SUB1611(*(unsigned __int128 *)v105,0);
          v117[0xb] = SUB161(*(unsigned __int128 *)v47,5);
          *(unsigned short *)&v129[0xe] = SUB162(*(unsigned __int128 *)v135,0xe);
          v129._0_13_ = SUB1613(*(unsigned __int128 *)v117,0);
          v129[0xd] = SUB161(*(unsigned __int128 *)v47,6);
          v141._0_15_ = SUB1615(*(unsigned __int128 *)v129,0);
          v141[0xf] = SUB161(*(unsigned __int128 *)v47,7);
          v57 = *(short *)v61 + (short)((unsigned int)*(unsigned int *)v73 >> 0x10) + (short)((undefined6)v84._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v96 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v47,4),v60[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,5),v60[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,6),v60[6]) + SUB162(*(unsigned __int128 *)v141,0xe);
          if (v57)
            v30 = (unsigned int)v30 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&v20,&v32[0x30],(unsigned short)v57,v30);
          v43 = &v32[0x40];
          if (&v32[0x82] >= v40) break;
          v32 = &v32[0x40];
          v43 = v32;
        } while (!(v30 & 1));
      }
      else {
        v30 = 0;
        v43 = NULL;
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
      if ((!(v30 & 1)) && (&v43[0x12] < v40)) {
        do {
          v32 = (void *)((long)v41 + (long)v43);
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
          v144[0] = NEON_umaxv(*(unsigned __int128 *)v44,1);
          if (SUB164(*(unsigned __int128 *)v144,0) & 1) { // branch-flip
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
            *(unsigned __int128 *)v47 = NEON_ext(*(unsigned __int128 *)v53,*(unsigned __int128 *)v53,8,1);
            *(int *)v66 = (unsigned int)v53[1] << 0x10;
            v66._5_11_ = SUB1611(*(unsigned __int128 *)v53,5);
            v66[4] = v53[2];
            v79._7_9_ = SUB169(*(unsigned __int128 *)v53,7);
            v79._0_6_ = SUB166(*(unsigned __int128 *)v66,0);
            v79[6] = v53[3];
            v91._9_7_ = SUB167(*(unsigned __int128 *)v53,9);
            *(unsigned long *)v91 = SUB168(*(unsigned __int128 *)v79,0);
            v91[8] = v53[4];
            v108._11_5_ = SUB165(*(unsigned __int128 *)v53,0xb);
            v108._0_10_ = SUB1610(*(unsigned __int128 *)v91,0);
            v108[10] = v53[5];
            v120._13_3_ = SUB163(*(unsigned __int128 *)v53,0xd);
            v120._0_12_ = SUB1612(*(unsigned __int128 *)v108,0);
            v120[0xc] = v53[6];
            v132._0_14_ = SUB1614(*(unsigned __int128 *)v120,0);
            v132[0xe] = v53[7];
            v132[0xf] = v53[0xf];
            v54._2_14_ = SUB1614(*(unsigned __int128 *)v132,2);
            *(short *)v54 = CONCAT11(SUB161(*(unsigned __int128 *)v47,0),v45);
            v67._4_12_ = SUB1612(*(unsigned __int128 *)v132,4);
            *(unsigned int *)v67 = CONCAT13(SUB161(*(unsigned __int128 *)v47,1),SUB163(*(unsigned __int128 *)v54,0));
            v78._6_10_ = SUB1610(*(unsigned __int128 *)v132,6);
            v78._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v47,2),SUB165(*(unsigned __int128 *)v67,0));
            *(unsigned long *)&v90[8] = SUB168(*(unsigned __int128 *)v132,8);
            *(unsigned long *)v90 = CONCAT17(SUB161(*(unsigned __int128 *)v47,3),SUB167(*(unsigned __int128 *)v78,0));
            v102._10_6_ = SUB166(*(unsigned __int128 *)v132,10);
            v102._0_9_ = SUB169(*(unsigned __int128 *)v90,0);
            v102[9] = SUB161(*(unsigned __int128 *)v47,4);
            *(unsigned int *)&v114[0xc] = SUB164(*(unsigned __int128 *)v132,0xc);
            v114._0_11_ = SUB1611(*(unsigned __int128 *)v102,0);
            v114[0xb] = SUB161(*(unsigned __int128 *)v47,5);
            *(unsigned short *)&v126[0xe] = SUB162(*(unsigned __int128 *)v132,0xe);
            v126._0_13_ = SUB1613(*(unsigned __int128 *)v114,0);
            v126[0xd] = SUB161(*(unsigned __int128 *)v47,6);
            v138._0_15_ = SUB1615(*(unsigned __int128 *)v126,0);
            v138[0xf] = SUB161(*(unsigned __int128 *)v47,7);
            v30 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&v20,v43,(unsigned short)(*(short *)v54 + (short)((unsigned int)*(unsigned int *)v67 >> 0x10) + (short)((undefined6)v78._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v90 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v47,4),v53[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,5),v53[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,6),v53[6]) + SUB162(*(unsigned __int128 *)v138,0xe)),0);
          }
          else {
            v30 = 0;
          }
        } while ((&v43[0x22] < v40) && (v43 = &v43[0x10], !(v30 & 1)));
      }
      v32 = (void *)((long)v41 + (long)((long)v40 + -0x12));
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
      v145[0] = NEON_umaxv(*(unsigned __int128 *)v46,1);
      if (SUB164(*(unsigned __int128 *)v145,0) & 1) { // branch-flip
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
        *(unsigned __int128 *)v47 = NEON_ext(*(unsigned __int128 *)v64,*(unsigned __int128 *)v64,8,1);
        *(int *)v76 = (unsigned int)v64[1] << 0x10;
        v76._5_11_ = SUB1611(*(unsigned __int128 *)v64,5);
        v76[4] = v64[2];
        v89._7_9_ = SUB169(*(unsigned __int128 *)v64,7);
        v89._0_6_ = SUB166(*(unsigned __int128 *)v76,0);
        v89[6] = v64[3];
        v101._9_7_ = SUB167(*(unsigned __int128 *)v64,9);
        *(unsigned long *)v101 = SUB168(*(unsigned __int128 *)v89,0);
        v101[8] = v64[4];
        v113._11_5_ = SUB165(*(unsigned __int128 *)v64,0xb);
        v113._0_10_ = SUB1610(*(unsigned __int128 *)v101,0);
        v113[10] = v64[5];
        v125._13_3_ = SUB163(*(unsigned __int128 *)v64,0xd);
        v125._0_12_ = SUB1612(*(unsigned __int128 *)v113,0);
        v125[0xc] = v64[6];
        v137._0_14_ = SUB1614(*(unsigned __int128 *)v125,0);
        v137[0xe] = v64[7];
        v137[0xf] = v64[0xf];
        v65._2_14_ = SUB1614(*(unsigned __int128 *)v137,2);
        *(short *)v65 = CONCAT11(SUB161(*(unsigned __int128 *)v47,0),v52);
        v77._4_12_ = SUB1612(*(unsigned __int128 *)v137,4);
        *(unsigned int *)v77 = CONCAT13(SUB161(*(unsigned __int128 *)v47,1),SUB163(*(unsigned __int128 *)v65,0));
        v88._6_10_ = SUB1610(*(unsigned __int128 *)v137,6);
        v88._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v47,2),SUB165(*(unsigned __int128 *)v77,0));
        *(unsigned long *)&v100[8] = SUB168(*(unsigned __int128 *)v137,8);
        *(unsigned long *)v100 = CONCAT17(SUB161(*(unsigned __int128 *)v47,3),SUB167(*(unsigned __int128 *)v88,0));
        v107._10_6_ = SUB166(*(unsigned __int128 *)v137,10);
        v107._0_9_ = SUB169(*(unsigned __int128 *)v100,0);
        v107[9] = SUB161(*(unsigned __int128 *)v47,4);
        *(unsigned int *)&v119[0xc] = SUB164(*(unsigned __int128 *)v137,0xc);
        v119._0_11_ = SUB1611(*(unsigned __int128 *)v107,0);
        v119[0xb] = SUB161(*(unsigned __int128 *)v47,5);
        *(unsigned short *)&v131[0xe] = SUB162(*(unsigned __int128 *)v137,0xe);
        v131._0_13_ = SUB1613(*(unsigned __int128 *)v119,0);
        v131[0xd] = SUB161(*(unsigned __int128 *)v47,6);
        v143._0_15_ = SUB1615(*(unsigned __int128 *)v131,0);
        v143[0xf] = SUB161(*(unsigned __int128 *)v47,7);
        if (((unsigned int)v30 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&v20,(void *)((long)v40 + -0x12),(unsigned short)(*(short *)v65 + (short)((unsigned int)*(unsigned int *)v77 >> 0x10) + (short)((undefined6)v88._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v100 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v47,4),v64[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,5),v64[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v47,6),v64[6]) + SUB162(*(unsigned __int128 *)v143,0xe)),v30)) & 1) {
label_104a5f33c:
          if (0 <= (long)v40) goto label_104a5f350;
          v28 = 0;
          do {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v40);
label_104a5f350:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v28 = 1;
            v32 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1);
          } while (!v32);
          memcpy(v32,v41,(unsigned long)v40);
          *(int ********)v23 = v40;
          goto label_104a5f7a0;
        }
      }
      else if (v30 & 1) goto label_104a5f33c;
    }
    else {
      v32 = (void *)((long)v40 + 1);
      v39 = v41;
      do {
        if (*(short *)v39 == 0x2f3a && ((char *)v39)[2] == '/') goto label_104a5f33c;
        v39 = (int *******)((long)v39 + 1);
        v32 = &v32[-1];
      } while ((void *)0x4 <= v32);
    }
  }
  else if ((v40 == (int *******)0x3) && (*(short *)v41 == 0x2f3a && ((char *)v41)[2] == '/')) goto label_104a5f350;
  *(int ********)v23 = (int *******)&v21;
  v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
  *(void **)&v23[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109376255,v23);
  v40 = v220;
  v36 = v219;
  v41 = v22;
  v221 = 0;
  v22 = NULL;
  v220 = NULL;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&v20,&v22,v219,v40);
  v32 = (void *)CONCAT53(v211,CONCAT12(v210,CONCAT11(v209,v20)));
  if (v32 != (void *)0xffffffffffffffff) {
    v40 = (int *******)CONCAT71(v213,v212);
    v208 = v218;
    memcpy(&v5[1],&v215,7);
    v5[0] = v214;
    *(unsigned long *)&v5[8] = v216;
    v24 = v32;
    v206 = v40;
    if (v41)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
    __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&v20,&v24);
    v36 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings; // branch-flip
    if (2 <= v20) {
      if (v20 != 2) goto label_104a5f76c;
      v4 = CONCAT52(v211,CONCAT11(v210,v209));
      v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
      if (CONCAT17(v212,v4) || CONCAT17(v214,v213) != 0x100000000000000) {
        v31 = (unsigned int)v4;
        if (((v31 & 0xfe) != 0xfc) && ((((v31 & 0xff00ff00) >> 8 | (v31 & 0xff00ff) << 8) & 0xffc0) != 0xfe80)) goto label_104a5f76c;
      }
    }
    else if (v20) { // branch-flip
      if (0xa9 <= v209) { // branch-flip
        v31 = v210;
        if (v209 != 0xa9) { // branch-flip
          if (v209 == 0xac) goto label_104a5f988;
          if (v209 != 0xc0) goto label_104a5f76c;
          if (v31 != 0xa8) goto label_104a5f76c;
        }
        else {
          v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
          if (v31 != 0xfe) goto label_104a5f76c;
        }
      }
      else {
        v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
        if ((v209 != 10) && (v209 != 0x7f)) goto label_104a5f76c;
      }
    }
    else {
      v36 = v43;
      if (CONCAT71(v215,v214) != 9) goto label_104a5f76c;
      if (*(long *)CONCAT71(v213,v212) != 0x736f686c61636f6c || *(char *)&((long *)CONCAT71(v213,v212))[1] != 't') goto label_104a5f76c;
    }
label_104a5f6e4:
    v22 = NULL;
    v219 = (void *)0x1;
    v220 = NULL;
    v215 = 0x600000;
    v214 = 0x20;
    v211 = (undefined5)((unsigned long)&v22 >> 0x18);
    v210 = (unsigned long)&v22 >> 0x10;
    v209 = (unsigned long)&v22 >> 8;
    v20 = (unsigned char)&v22;
    v213 = 0x1098754;
    v212 = 0xd8;
    v26 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v40,*(unsigned long *)v5,&v20);
    if (v26) goto label_104a5faec;
    v205 = v220;
    *(int ********)v23 = v22;
    *(void **)&v23[8] = v219;
    while( true ) {
      if (v32)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v32,1);
      v32 = *(unsigned long *)&v23[8];
      v40 = v205;
label_104a5f7a0:
      v221 = 0;
      v22 = NULL;
      v220 = NULL;
      __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&v20,&v22,v32,v40);
      v36 = (void *)CONCAT53(v211,CONCAT12(v210,CONCAT11(v209,v20)));
      if (v36 == (void *)0xffffffffffffffff) goto label_104a5f938;
      *(unsigned long *)v5 = CONCAT71(v215,v214);
      *(unsigned long *)&v5[8] = v216;
      v206 = (int *******)CONCAT71(v213,v212);
      v208 = v218;
      v207 = (unsigned long)v217 >> 0x20;
      v30 = v207;
      v24 = v36;
      if (!v207) {
        if (!v206) goto label_104a5f978;
        goto label_104a5f95c;
      }
      if (*(unsigned long *)v5 <= v30) { // branch-flip
        if ((*(unsigned long *)v5 == v30) && (v206)) {
label_104a5f818:
          if (v207 != 4) { // branch-flip
            if (v207 == 5) {
              v26 = memcmp(v206,"httpscustom provider base URL must use HTTP or HTTPScustom provider base URL must not include a querycustom provider base URL must not include a fragmentcustom provider base URL must not include user informationcustom provider base URL must include a hostEnvironment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty",5);
              if (!v26) goto label_104a5f854;
            }
label_104a5f95c:
            v27 = "custom provider base URL must use HTTP or HTTPScustom provider base URL must not include a querycustom provider base URL must not include a fragmentcustom provider base URL must not include user informationcustom provider base URL must include a hostEnvironment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty";
            v28 = 0x2f;
          }
          else {
            if (*(int *)v206 != 0x70747468) goto label_104a5f95c;
label_104a5f854:
            __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&v20,&v24);
            if (v20 != 0xff) { // branch-flip
              if ((SUB168(__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8username(&v24),8)) || (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8password(&v24))) {
                v27 = "custom provider base URL must not include user informationcustom provider base URL must include a hostEnvironment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty";
                v28 = 0x3a;
              }
              else if (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url5query(&v24)) { // branch-flip
                v27 = "custom provider base URL must not include a querycustom provider base URL must not include a fragmentcustom provider base URL must not include user informationcustom provider base URL must include a hostEnvironment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty";
                v28 = 0x31;
              }
              else {
                if (!__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8fragment(&v24)) {
                  *(unsigned __int128 *)v47 = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&v24);
                  v42 = SUB168(*(unsigned __int128 *)v47,0);
                  v41 = (int *******)0x1;
                  v39 = SUB168(*(unsigned __int128 *)v47,8);
                  goto label_104a5f8c4;
                }
                v27 = "custom provider base URL must not include a fragmentcustom provider base URL must not include user informationcustom provider base URL must include a hostEnvironment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty";
                v28 = 0x34;
              }
            }
            else {
              v27 = "custom provider base URL must include a hostEnvironment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty";
              v28 = 0x2c;
            }
          }
          v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(v27,v28);
          *a0 = 0xffffffffffffffff;
          a0[1] = v28;
          goto label_104a5fb80;
        }
      }
      else if ('\xbf' < ((char *)v206)[v30]) goto label_104a5f818;
label_104a5f978:
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v206,*(unsigned long *)v5,0,v30,0x109875408);
      v31 = v35;
label_104a5f988:
      v36 = v43;
      if ((v31 & 0xf0) == 0x10) goto label_104a5f6e4;
label_104a5f76c:
      v211 = (undefined5)((unsigned long)&v21 >> 0x18);
      v210 = (unsigned long)&v21 >> 0x10;
      v209 = (unsigned long)&v21 >> 8;
      v20 = (unsigned char)&v21;
      v213 = (undefined7)((unsigned long)v36 >> 8);
      v212 = SUB81(v36,0);
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v23,0x10937afd8,&v20);
      v43 = v36;
    }
  }
  v28 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings((unsigned char)v212,"custom provider base URL is invalid",0x23);
  *a0 = 0xffffffffffffffff;
  a0[1] = v28;
  if (!v41)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1); // return-dupe
  return;
  while( true ) {
    v36 = &((void *)((long)v42 + (long)v40))[-1];
    v156 = (char)*v36;
    v31 = (unsigned int)v156;
    if (v156 <= -1) {
      v36 = &((void *)((long)v42 + (long)v40))[-2];
      v2 = (unsigned char)*v36;
      if (-0x40 <= (char)v2) // branch-flip
        v31 = (int)(char)v2 & 0x1f;
      else {
        v36 = &((void *)((long)v42 + (long)v40))[-3];
        v3 = (unsigned char)*v36;
        if ('\xc0' <= (char)v3) // branch-flip
          v31 = (int)(char)v3 & 0xf;
        else {
          v36 = &((void *)((long)v42 + (long)v40))[-4];
          v31 = v3 & 0x3f | ((unsigned char)*v36 & 7) << 6;
        }
        v31 = v2 & 0x3f | v31 << 6;
      }
      v31 = (int)v156 & 0x3fU | v31 << 6;
    }
    v39 = (int *******)&v36[-(long)v42];
    if (v31 != 0x2f) break;
label_104a5f8c4:
    v40 = v39;
    if (!v40) goto label_104a5fa08;
  }
  if (0 <= (long)v40) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = (int *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1);
    v28 = 1;
    if (!v41) goto label_104a5f930;
    memcpy(v41,v42,(unsigned long)v40);
label_104a5fa08:
    __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8set_path(&v24,v41,v40);
    v22 = NULL;
    v219 = (void *)0x1;
    v220 = NULL;
    v215 = 0x600000;
    v214 = 0x20;
    v211 = (undefined5)((unsigned long)&v22 >> 0x18);
    v210 = (unsigned long)&v22 >> 0x10;
    v209 = (unsigned long)&v22 >> 8;
    v20 = (unsigned char)&v22;
    v213 = 0x1098754;
    v212 = 0xd8;
    v26 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v206,*(unsigned long *)v5,&v20);
    if (v26) goto label_104a5faec;
    v42 = (void *)0x1;
    v39 = v220;
    do {
      v34 = v39;
      v36 = v219;
      v29 = v22;
      if (!v34) goto label_104a5fb58;
      v37 = &(&v219[(long)v34])[-1];
      v31 = (unsigned int)(char)*v37;
      if ((int)v31 <= -1) {
        v37 = &(&v219[(long)v34])[-2];
        v2 = (unsigned char)*v37;
        if (-0x40 <= (char)v2) // branch-flip
          v38 = (int)(char)v2 & 0x1f;
        else {
          v37 = &(&v219[(long)v34])[-3];
          v3 = (unsigned char)*v37;
          if ('\xc0' <= (char)v3) // branch-flip
            v38 = (int)(char)v3 & 0xf;
          else {
            v37 = &(&v219[(long)v34])[-4];
            v38 = v3 & 0x3f | ((unsigned char)*v37 & 7) << 6;
          }
          v38 = v2 & 0x3f | v38 << 6;
        }
        v31 = v31 & 0x3f | v38 << 6;
      }
      v39 = (int *******)&v37[-(long)v219];
    } while (v31 == 0x2f);
    if (0 <= (long)v34) goto label_104a5fb10;
    v28 = 0;
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v34);
label_104a5faec:
      *(unsigned __int128 *)v47 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&v25,0x109875458,0x109875508);
      v29 = SUB168(*(unsigned __int128 *)v47,8);
      v36 = SUB168(*(unsigned __int128 *)v47,0);
      v34 = v33;
label_104a5fb10:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,1);
      v28 = 1;
    } while (!v42);
    memcpy(v42,v36,(unsigned long)v34);
label_104a5fb58:
    *a0 = (unsigned long)v34;
    a0[1] = (unsigned long)v42;
    a0[2] = (unsigned long)v34;
    if (v29)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v29,1);
    if (v40)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v40,1);
label_104a5fb80:
    v36 = v32;
    if (v24)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v206,v24,1);
  }
  else {
    v28 = 0;
label_104a5f930:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v40);
label_104a5f938:
    v28 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings((unsigned char)v212,"custom provider base URL is invalid",0x23);
    *a0 = 0xffffffffffffffff;
    a0[1] = v28;
    v36 = v32;
  }
  if (!*(unsigned long *)v23)
    return;
  v41 = *(unsigned long *)v23;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
  return;
}
