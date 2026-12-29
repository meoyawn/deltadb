// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::parse_repo_source
// Address: 0x101929334; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless17parse_repo_source(unsigned long *a0,long *a1) // return-dupe x3
{
  char *v1; // x8
  char (*v2)[16]; // x8
  short *v3; // stack - 0x90 | x11 | x21
  unsigned long v4; // stack - 0x78 | stack - 0x88 | x25
  unsigned char v5; // b1 | b4 | ram 0x10774e810 | stack - 0xd0
  unsigned char v6; // h1 | h4 | ram 0x10774e811 | stack - 0xcf
  unsigned char v7; // ram 0x10774e812 | s1 | s4 | stack - 0xce
  unsigned char v8; // ram 0x10774e813 | s1 | s4 | stack - 0xcd
  unsigned char v9; // d1 | d4 | ram 0x10774e814 | stack - 0xcc
  unsigned char v10; // d1 | d4 | ram 0x10774e815 | stack - 0xcb
  unsigned char v11; // d1 | d4 | ram 0x10774e816 | stack - 0xca
  unsigned char v12; // d1 | d4 | ram 0x10774e817 | stack - 0xc9
  unsigned char v13; // q1 | q4 | ram 0x10774e818 | stack - 0xc8
  unsigned char v14; // q1 | q4 | ram 0x10774e819 | stack - 0xc7
  unsigned char v15; // q1 | q4 | ram 0x10774e81a | stack - 0xc6
  unsigned char v16; // q1 | q4 | ram 0x10774e81b | stack - 0xc5
  unsigned char v17; // q1 | q4 | ram 0x10774e81c | stack - 0xc4
  unsigned char v18; // q1 | q4 | ram 0x10774e81d | stack - 0xc3
  unsigned char v19; // q1 | q4 | ram 0x10774e81e | stack - 0xc2
  unsigned char v20; // q1 | q4 | ram 0x10774e81f | stack - 0xc1
  short *v21; // stack - 0x90 | x11 | x21 | x8 | x9
  short *v22; // stack - 0x90 | stack - 0xc0 | x8
  unsigned int v23 [2]; // stack - 0xa8 | w8
  unsigned long v24; // x0
  unsigned long v25; // x0 | x22 | x8
  short *v26; // stack - 0x90 | x11 | x21
  long v27; // q0 | x23 | x24
  long v28; // x23 | x24
  char v29 [16]; // b0 | d0 | h0 | q0 | s0
  unsigned char v30; // b0 | tmps1
  char v31 [16]; // b0 | d0 | h0 | q0 | s0
  char v32 [16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  unsigned char v33; // b0 | tmps1
  unsigned char v34; // b0 | tmps1
  unsigned char v35; // b0 | tmps1
  unsigned char v36; // b0 | tmps1
  unsigned char v37; // b0 | tmps1
  char v38 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v39 [16]; // h0 | q0
  char v40 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v41 [16]; // h0 | q0
  short v42; // h0 | w2
  char v43 [16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x100 | tmpd1 | tmpq1 | tmps1
  char v44 [16]; // h0 | q0
  char v45 [16]; // d0 | h0 | q0 | q5 | s0 | stack - 0xd0 | tmpd1 | tmpq1 | tmps1
  char v46 [16]; // h0 | q0 | q6 | stack - 0xe0
  char v47 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v48 [16]; // h0 | q0
  char v49 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v50 [16]; // h0 | q0
  char v51 [16]; // d0 | q0 | s0 | tmps1
  char v52 [16]; // q0 | s0
  char v53 [16]; // d0 | q0 | s0 | tmps1
  char v54 [16]; // q0 | s0
  char v55 [16]; // d0 | q0 | s0 | tmps1
  char v56 [16]; // q0 | s0
  char v57 [16]; // d0 | q0 | s0 | tmps1
  char v58 [16]; // q0 | s0
  char v59 [16]; // d0 | q0 | s0 | tmps1
  char v60 [16]; // q0 | s0
  char v61 [16]; // d0 | q0 | s0 | tmps1
  char v62 [16]; // q0 | s0
  char v63 [16]; // d0 | q0
  char v64 [16]; // d0 | q0 | s0 | tmps1
  char v65 [16]; // d0 | q0
  char v66 [16]; // d0 | q0 | s0 | tmps1
  char v67 [16]; // d0 | q0
  char v68 [16]; // d0 | q0 | s0 | tmps1
  char v69 [16]; // d0 | q0
  char v70 [16]; // d0 | q0 | s0 | tmps1
  char v71 [16]; // d0 | q0
  char v72 [16]; // d0 | q0 | s0 | tmps1
  char v73 [16]; // d0 | q0
  char v74 [16]; // d0 | q0 | s0 | tmps1
  char v75 [16]; // d0 | q0
  char v76 [16]; // d0 | q0 | tmpd1
  char v77 [16]; // d0 | q0
  char v78 [16]; // d0 | q0 | tmpd1
  char v79 [16]; // d0 | q0
  char v80 [16]; // d0 | q0 | tmpd1
  char v81 [16]; // d0 | q0
  char v82 [16]; // d0 | q0 | tmpd1
  char v83 [16]; // d0 | q0
  char v84 [16]; // d0 | q0 | tmpd1
  char v85 [16]; // d0 | q0
  char v86 [16]; // d0 | q0 | tmpd1
  char v87 [16]; // q0 | tmpd2
  char v88 [16]; // q0 | tmpd2
  char v89 [16]; // q0 | tmpd2
  char v90 [16]; // q0 | tmpd2
  char v91 [16]; // q0 | tmpd2
  char v92 [16]; // q0 | tmpd2
  char v93 [16]; // d0 | q0 | tmpd1
  char v94 [16]; // d0 | q0 | tmpd1
  char v95 [16]; // d0 | q0 | tmpd1
  char v96 [16]; // d0 | q0 | tmpd1
  char v97 [16]; // d0 | q0 | tmpd1
  char v98 [16]; // d0 | q0 | tmpd1
  char v99 [16]; // q0 | tmpd2
  char v100 [16]; // q0 | tmpd2
  char v101 [16]; // q0 | tmpd2
  char v102 [16]; // q0 | tmpd2
  char v103 [16]; // q0 | tmpd2
  char v104 [16]; // q0 | tmpd2
  char v105 [16]; // d0 | q0 | tmpd1
  char v106 [16]; // d0 | q0 | tmpd1
  char v107 [16]; // d0 | q0 | tmpd1
  char v108 [16]; // d0 | q0 | tmpd1
  char v109 [16]; // d0 | q0 | tmpd1
  char v110 [16]; // d0 | q0 | tmpd1
  char v111 [16]; // q0 | tmpd2
  char v112 [16]; // q0 | tmpd2
  char v113 [16]; // q0 | tmpd2
  char v114 [16]; // q0 | tmpd2
  char v115 [16]; // q0 | tmpd2
  char v116 [16]; // q0 | tmpd2
  char v117 [16]; // d0 | q0 | tmpd1
  char v118 [16]; // d0 | q0 | tmpd1
  char v119 [16]; // d0 | q0 | tmpd1
  char v120 [16]; // d0 | q0 | tmpd1
  char v121 [16]; // d0 | q0 | tmpd1
  char v122 [16]; // d0 | q0 | tmpd1
  char v123 [16]; // q0 | tmpd2
  char v124 [16]; // q0 | tmpd2
  char v125 [16]; // q0 | tmpd2
  char v126 [16]; // q0 | tmpd2
  char v127 [16]; // q0 | tmpd2
  char v128 [16]; // q0 | tmpd2
  char v129 [16]; // b1 | q1
  char v130 [16]; // b1 | q1
  char v131 [16]; // b1 | q1
  unsigned char v132; // d1
  unsigned char v133; // q1
  unsigned char v134; // q1
  unsigned char v135; // q1
  unsigned char v136; // q1
  unsigned char v137; // q1
  unsigned char v138; // q1
  unsigned char v139; // q1
  unsigned char v140; // q1
  char v141; // b16 | stack - 0x110
  char v142; // h16 | stack - 0x10f
  char v143; // s16 | stack - 0x10e
  char v144; // s16 | stack - 0x10d
  char v145; // d16 | stack - 0x10c
  char v146; // d16 | stack - 0x10b
  char v147; // d16 | stack - 0x10a
  char v148; // d16 | stack - 0x109
  char v149; // q16 | stack - 0x108
  char v150; // q16 | stack - 0x107
  char v151; // q16 | stack - 0x106
  char v152; // q16 | stack - 0x105
  char v153; // q16 | stack - 0x104
  char v154; // q16 | stack - 0x103
  char v155; // q16 | stack - 0x102
  char v156; // q16 | stack - 0x101
  char v157; // b17 | stack - 0x120
  char v158; // h17 | stack - 0x11f
  char v159; // s17 | stack - 0x11e
  char v160; // s17 | stack - 0x11d
  char v161; // d17 | stack - 0x11c
  char v162; // d17 | stack - 0x11b
  char v163; // d17 | stack - 0x11a
  char v164; // d17 | stack - 0x119
  char v165; // q17 | stack - 0x118
  char v166; // q17 | stack - 0x117
  char v167; // q17 | stack - 0x116
  char v168; // q17 | stack - 0x115
  char v169; // q17 | stack - 0x114
  char v170; // q17 | stack - 0x113
  char v171; // q17 | stack - 0x112
  char v172; // q17 | stack - 0x111
  char v173; // b18 | stack - 0x130
  char v174; // h18 | stack - 0x12f
  char v175; // s18 | stack - 0x12e
  char v176; // s18 | stack - 0x12d
  char v177; // d18 | stack - 0x12c
  char v178; // d18 | stack - 0x12b
  char v179; // d18 | stack - 0x12a
  char v180; // d18 | stack - 0x129
  char v181; // q18 | stack - 0x128
  char v182; // q18 | stack - 0x127
  char v183; // q18 | stack - 0x126
  char v184; // q18 | stack - 0x125
  char v185; // q18 | stack - 0x124
  char v186; // q18 | stack - 0x123
  char v187; // q18 | stack - 0x122
  char v188; // q18 | stack - 0x121
  unsigned long v189; // stack - 0x88 | stack - 0xb8 | x0
  unsigned long v190; // stack - 0xb0
  unsigned long v191; // stack - 0xa0 | x2
  unsigned long v192; // stack - 0x78 | stack - 0x88 | x0 | x25 | x8
  char *v193; // stack - 0x80 | x10 | x9
  unsigned long v194; // stack - 0x78 | stack - 0x88 | x25
  unsigned long v195; // stack - 0x70
  char v196; // stack - 0x68
  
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
  if (*a1 != -1) { // branch-flip
    v3 = (short *)a1[1];
    v4 = a1[2];
    v21 = v3; // branch-flip
    v192 = v4;
    if (4 <= v4) {
      if (0x12 <= v4) { // branch-flip
        v193 = "//the thread has no trailing user messages to sendassertion failed: k <= self.len()fragment indexes require parent trackingdestination and source slices have different lengths";
        v194 = 2;
        if (0x43 <= v4) { // branch-flip
          v27 = 0;
          do {
            v2 = (char (*)[16])((long)v3 + v27 + 0x20);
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
            v132 = -(v2[-2][9] == '/');
            v133 = -(v2[-2][10] == '/');
            v134 = -(v2[-2][0xb] == '/');
            v135 = -(v2[-2][0xc] == '/');
            v136 = -(v2[-2][0xd] == '/');
            v137 = -(v2[-2][0xe] == '/');
            v138 = -(v2[-2][0xf] == '/');
            v139 = -(v2[-1][0] == '/');
            v140 = -(v2[-1][1] == '/');
            v32[0] = -(v2[-2][0] == ':') & -(v2[-2][2] == '/');
            v32[1] = -(v2[-2][1] == ':') & -(v2[-2][3] == '/');
            v32[2] = -(v2[-2][2] == ':') & -(v2[-2][4] == '/');
            v32[3] = -(v2[-2][3] == ':') & -(v2[-2][5] == '/');
            v32[4] = -(v2[-2][4] == ':') & -(v2[-2][6] == '/');
            v32[5] = -(v2[-2][5] == ':') & -(v2[-2][7] == '/');
            v32[6] = -(v2[-2][6] == ':') & -(v2[-2][8] == '/');
            v32[7] = -(v2[-2][7] == ':') & v132;
            v32[8] = -(v2[-2][8] == ':') & v133;
            v32[9] = -(v2[-2][9] == ':') & v134;
            v32[10] = -(v2[-2][10] == ':') & v135;
            v32[0xb] = -(v2[-2][0xb] == ':') & v136;
            v32[0xc] = -(v2[-2][0xc] == ':') & v137;
            v32[0xd] = -(v2[-2][0xd] == ':') & v138;
            v32[0xe] = -(v2[-2][0xe] == ':') & v139;
            v32[0xf] = -(v2[-2][0xf] == ':') & v140;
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
            *(unsigned __int128 *)v43 = *v2;
            *(unsigned __int128 *)v45 = v2[1];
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
            *(unsigned __int128 *)v46 = *(char (*)[16])&v2[1][2];
            v131._1_15_ = SUB1615(ZEXT916(CONCAT18(v140,CONCAT17(v139,CONCAT16(v138,CONCAT15(v137,CONCAT14(v136,CONCAT13(v135,CONCAT12(v134,CONCAT11(v133,v132))))))))) << 0x38,1);
            v131[0] = NEON_umaxv(*(unsigned __int128 *)v32,1);
            if (SUB164(*(unsigned __int128 *)v131,0) & 1) { // branch-flip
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
              *(unsigned __int128 *)v32 = NEON_ext(*(unsigned __int128 *)v47,*(unsigned __int128 *)v47,8,1);
              *(int *)v59 = (unsigned int)v47[1] << 0x10;
              v59._5_11_ = SUB1611(*(unsigned __int128 *)v47,5);
              v59[4] = v47[2];
              v72._7_9_ = SUB169(*(unsigned __int128 *)v47,7);
              v72._0_6_ = SUB166(*(unsigned __int128 *)v59,0);
              v72[6] = v47[3];
              v84._9_7_ = SUB167(*(unsigned __int128 *)v47,9);
              *(unsigned long *)v84 = SUB168(*(unsigned __int128 *)v72,0);
              v84[8] = v47[4];
              v97._11_5_ = SUB165(*(unsigned __int128 *)v47,0xb);
              v97._0_10_ = SUB1610(*(unsigned __int128 *)v84,0);
              v97[10] = v47[5];
              v109._13_3_ = SUB163(*(unsigned __int128 *)v47,0xd);
              v109._0_12_ = SUB1612(*(unsigned __int128 *)v97,0);
              v109[0xc] = v47[6];
              v121._0_14_ = SUB1614(*(unsigned __int128 *)v109,0);
              v121[0xe] = v47[7];
              v121[0xf] = v47[0xf];
              v48._2_14_ = SUB1614(*(unsigned __int128 *)v121,2);
              *(short *)v48 = CONCAT11(SUB161(*(unsigned __int128 *)v32,0),v36);
              v60._4_12_ = SUB1612(*(unsigned __int128 *)v121,4);
              *(unsigned int *)v60 = CONCAT13(SUB161(*(unsigned __int128 *)v32,1),SUB163(*(unsigned __int128 *)v48,0));
              v71._6_10_ = SUB1610(*(unsigned __int128 *)v121,6);
              v71._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v32,2),SUB165(*(unsigned __int128 *)v60,0));
              *(unsigned long *)&v83[8] = SUB168(*(unsigned __int128 *)v121,8);
              *(unsigned long *)v83 = CONCAT17(SUB161(*(unsigned __int128 *)v32,3),SUB167(*(unsigned __int128 *)v71,0));
              v91._10_6_ = SUB166(*(unsigned __int128 *)v121,10);
              v91._0_9_ = SUB169(*(unsigned __int128 *)v83,0);
              v91[9] = SUB161(*(unsigned __int128 *)v32,4);
              *(unsigned int *)&v103[0xc] = SUB164(*(unsigned __int128 *)v121,0xc);
              v103._0_11_ = SUB1611(*(unsigned __int128 *)v91,0);
              v103[0xb] = SUB161(*(unsigned __int128 *)v32,5);
              *(unsigned short *)&v115[0xe] = SUB162(*(unsigned __int128 *)v121,0xe);
              v115._0_13_ = SUB1613(*(unsigned __int128 *)v103,0);
              v115[0xd] = SUB161(*(unsigned __int128 *)v32,6);
              v127._0_15_ = SUB1615(*(unsigned __int128 *)v115,0);
              v127[0xf] = SUB161(*(unsigned __int128 *)v32,7);
              v25 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&v21,v27,(unsigned short)(*(short *)v48 + (short)((unsigned int)*(unsigned int *)v60 >> 0x10) + (short)((undefined6)v71._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v83 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v32,4),v47[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,5),v47[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,6),v47[6]) + SUB162(*(unsigned __int128 *)v127,0xe)),0);
            }
            else {
              v25 = 0;
            }
            v33 = -(v157 == ':') & -(v173 == '/') & v5;
            v40[1] = -(v158 == ':') & -(v174 == '/') & v6;
            v40[2] = -(v159 == ':') & -(v175 == '/') & v7;
            v40[3] = -(v160 == ':') & -(v176 == '/') & v8;
            v40[4] = -(v161 == ':') & -(v177 == '/') & v9;
            v40[5] = -(v162 == ':') & -(v178 == '/') & v10;
            v40[6] = -(v163 == ':') & -(v179 == '/') & v11;
            v40[7] = -(v164 == ':') & -(v180 == '/') & v12;
            v40[8] = -(v165 == ':') & -(v181 == '/') & v13;
            v40[9] = -(v166 == ':') & -(v182 == '/') & v14;
            v40[10] = -(v167 == ':') & -(v183 == '/') & v15;
            v40[0xb] = -(v168 == ':') & -(v184 == '/') & v16;
            v40[0xc] = -(v169 == ':') & -(v185 == '/') & v17;
            v40[0xd] = -(v170 == ':') & -(v186 == '/') & v18;
            v40[0xe] = -(v171 == ':') & -(v187 == '/') & v19;
            v40[0xf] = -(v172 == ':') & -(v188 == '/') & v20;
            *(unsigned __int128 *)v32 = NEON_ext(*(unsigned __int128 *)v40,*(unsigned __int128 *)v40,8,1);
            *(int *)v53 = (unsigned int)v40[1] << 0x10;
            v53._5_11_ = SUB1611(*(unsigned __int128 *)v40,5);
            v53[4] = v40[2];
            v66._7_9_ = SUB169(*(unsigned __int128 *)v40,7);
            v66._0_6_ = SUB166(*(unsigned __int128 *)v53,0);
            v66[6] = v40[3];
            v78._9_7_ = SUB167(*(unsigned __int128 *)v40,9);
            *(unsigned long *)v78 = SUB168(*(unsigned __int128 *)v66,0);
            v78[8] = v40[4];
            v94._11_5_ = SUB165(*(unsigned __int128 *)v40,0xb);
            v94._0_10_ = SUB1610(*(unsigned __int128 *)v78,0);
            v94[10] = v40[5];
            v106._13_3_ = SUB163(*(unsigned __int128 *)v40,0xd);
            v106._0_12_ = SUB1612(*(unsigned __int128 *)v94,0);
            v106[0xc] = v40[6];
            v118._0_14_ = SUB1614(*(unsigned __int128 *)v106,0);
            v118[0xe] = v40[7];
            v118[0xf] = v40[0xf];
            v41._2_14_ = SUB1614(*(unsigned __int128 *)v118,2);
            *(short *)v41 = CONCAT11(SUB161(*(unsigned __int128 *)v32,0),v33);
            v54._4_12_ = SUB1612(*(unsigned __int128 *)v118,4);
            *(unsigned int *)v54 = CONCAT13(SUB161(*(unsigned __int128 *)v32,1),SUB163(*(unsigned __int128 *)v41,0));
            v65._6_10_ = SUB1610(*(unsigned __int128 *)v118,6);
            v65._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v32,2),SUB165(*(unsigned __int128 *)v54,0));
            *(unsigned long *)&v77[8] = SUB168(*(unsigned __int128 *)v118,8);
            *(unsigned long *)v77 = CONCAT17(SUB161(*(unsigned __int128 *)v32,3),SUB167(*(unsigned __int128 *)v65,0));
            v88._10_6_ = SUB166(*(unsigned __int128 *)v118,10);
            v88._0_9_ = SUB169(*(unsigned __int128 *)v77,0);
            v88[9] = SUB161(*(unsigned __int128 *)v32,4);
            *(unsigned int *)&v100[0xc] = SUB164(*(unsigned __int128 *)v118,0xc);
            v100._0_11_ = SUB1611(*(unsigned __int128 *)v88,0);
            v100[0xb] = SUB161(*(unsigned __int128 *)v32,5);
            *(unsigned short *)&v112[0xe] = SUB162(*(unsigned __int128 *)v118,0xe);
            v112._0_13_ = SUB1613(*(unsigned __int128 *)v100,0);
            v112[0xd] = SUB161(*(unsigned __int128 *)v32,6);
            v124._0_15_ = SUB1615(*(unsigned __int128 *)v112,0);
            v124[0xf] = SUB161(*(unsigned __int128 *)v32,7);
            v42 = *(short *)v41 + (short)((unsigned int)*(unsigned int *)v54 >> 0x10) + (short)((undefined6)v65._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v77 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v32,4),v40[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,5),v40[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,6),v40[6]) + SUB162(*(unsigned __int128 *)v124,0xe);
            if (v42)
              v25 = (unsigned int)v25 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&v21,v27 + 0x10,(unsigned short)v42,v25);
            v34 = -(SUB161(*(unsigned __int128 *)v43,0) == ':') & -(v141 == '/') & v5;
            v43[1] = -(SUB161(*(unsigned __int128 *)v43,1) == ':') & -(v142 == '/') & v6;
            v43[2] = -(SUB161(*(unsigned __int128 *)v43,2) == ':') & -(v143 == '/') & v7;
            v43[3] = -(SUB161(*(unsigned __int128 *)v43,3) == ':') & -(v144 == '/') & v8;
            v43[4] = -(SUB161(*(unsigned __int128 *)v43,4) == ':') & -(v145 == '/') & v9;
            v43[5] = -(SUB161(*(unsigned __int128 *)v43,5) == ':') & -(v146 == '/') & v10;
            v43[6] = -(SUB161(*(unsigned __int128 *)v43,6) == ':') & -(v147 == '/') & v11;
            v43[7] = -(SUB161(*(unsigned __int128 *)v43,7) == ':') & -(v148 == '/') & v12;
            v43[8] = -(SUB161(*(unsigned __int128 *)v43,8) == ':') & -(v149 == '/') & v13;
            v43[9] = -(SUB161(*(unsigned __int128 *)v43,9) == ':') & -(v150 == '/') & v14;
            v43[10] = -(SUB161(*(unsigned __int128 *)v43,10) == ':') & -(v151 == '/') & v15;
            v43[0xb] = -(SUB161(*(unsigned __int128 *)v43,0xb) == ':') & -(v152 == '/') & v16;
            v43[0xc] = -(SUB161(*(unsigned __int128 *)v43,0xc) == ':') & -(v153 == '/') & v17;
            v43[0xd] = -(SUB161(*(unsigned __int128 *)v43,0xd) == ':') & -(v154 == '/') & v18;
            v43[0xe] = -(SUB161(*(unsigned __int128 *)v43,0xe) == ':') & -(v155 == '/') & v19;
            v43[0xf] = -(SUB161(*(unsigned __int128 *)v43,0xf) == ':') & -(v156 == '/') & v20;
            *(unsigned __int128 *)v32 = NEON_ext(*(unsigned __int128 *)v43,*(unsigned __int128 *)v43,8,1);
            *(int *)v55 = (unsigned int)v43[1] << 0x10;
            v55._5_11_ = SUB1611(*(unsigned __int128 *)v43,5);
            v55[4] = v43[2];
            v68._7_9_ = SUB169(*(unsigned __int128 *)v43,7);
            v68._0_6_ = SUB166(*(unsigned __int128 *)v55,0);
            v68[6] = v43[3];
            v80._9_7_ = SUB167(*(unsigned __int128 *)v43,9);
            *(unsigned long *)v80 = SUB168(*(unsigned __int128 *)v68,0);
            v80[8] = v43[4];
            v95._11_5_ = SUB165(*(unsigned __int128 *)v43,0xb);
            v95._0_10_ = SUB1610(*(unsigned __int128 *)v80,0);
            v95[10] = v43[5];
            v107._13_3_ = SUB163(*(unsigned __int128 *)v43,0xd);
            v107._0_12_ = SUB1612(*(unsigned __int128 *)v95,0);
            v107[0xc] = v43[6];
            v119._0_14_ = SUB1614(*(unsigned __int128 *)v107,0);
            v119[0xe] = v43[7];
            v119[0xf] = v43[0xf];
            v44._2_14_ = SUB1614(*(unsigned __int128 *)v119,2);
            *(short *)v44 = CONCAT11(SUB161(*(unsigned __int128 *)v32,0),v34);
            v56._4_12_ = SUB1612(*(unsigned __int128 *)v119,4);
            *(unsigned int *)v56 = CONCAT13(SUB161(*(unsigned __int128 *)v32,1),SUB163(*(unsigned __int128 *)v44,0));
            v67._6_10_ = SUB1610(*(unsigned __int128 *)v119,6);
            v67._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v32,2),SUB165(*(unsigned __int128 *)v56,0));
            *(unsigned long *)&v79[8] = SUB168(*(unsigned __int128 *)v119,8);
            *(unsigned long *)v79 = CONCAT17(SUB161(*(unsigned __int128 *)v32,3),SUB167(*(unsigned __int128 *)v67,0));
            v89._10_6_ = SUB166(*(unsigned __int128 *)v119,10);
            v89._0_9_ = SUB169(*(unsigned __int128 *)v79,0);
            v89[9] = SUB161(*(unsigned __int128 *)v32,4);
            *(unsigned int *)&v101[0xc] = SUB164(*(unsigned __int128 *)v119,0xc);
            v101._0_11_ = SUB1611(*(unsigned __int128 *)v89,0);
            v101[0xb] = SUB161(*(unsigned __int128 *)v32,5);
            *(unsigned short *)&v113[0xe] = SUB162(*(unsigned __int128 *)v119,0xe);
            v113._0_13_ = SUB1613(*(unsigned __int128 *)v101,0);
            v113[0xd] = SUB161(*(unsigned __int128 *)v32,6);
            v125._0_15_ = SUB1615(*(unsigned __int128 *)v113,0);
            v125[0xf] = SUB161(*(unsigned __int128 *)v32,7);
            v42 = *(short *)v44 + (short)((unsigned int)*(unsigned int *)v56 >> 0x10) + (short)((undefined6)v67._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v79 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v32,4),v43[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,5),v43[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,6),v43[6]) + SUB162(*(unsigned __int128 *)v125,0xe);
            if (v42)
              v25 = (unsigned int)v25 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&v21,v27 + 0x20,(unsigned short)v42,v25);
            v35 = -(SUB161(*(unsigned __int128 *)v45,0) == ':') & -(SUB161(*(unsigned __int128 *)v46,0) == '/') & v5;
            v45[1] = -(SUB161(*(unsigned __int128 *)v45,1) == ':') & -(SUB161(*(unsigned __int128 *)v46,1) == '/') & v6;
            v45[2] = -(SUB161(*(unsigned __int128 *)v45,2) == ':') & -(SUB161(*(unsigned __int128 *)v46,2) == '/') & v7;
            v45[3] = -(SUB161(*(unsigned __int128 *)v45,3) == ':') & -(SUB161(*(unsigned __int128 *)v46,3) == '/') & v8;
            v45[4] = -(SUB161(*(unsigned __int128 *)v45,4) == ':') & -(SUB161(*(unsigned __int128 *)v46,4) == '/') & v9;
            v45[5] = -(SUB161(*(unsigned __int128 *)v45,5) == ':') & -(SUB161(*(unsigned __int128 *)v46,5) == '/') & v10;
            v45[6] = -(SUB161(*(unsigned __int128 *)v45,6) == ':') & -(SUB161(*(unsigned __int128 *)v46,6) == '/') & v11;
            v45[7] = -(SUB161(*(unsigned __int128 *)v45,7) == ':') & -(SUB161(*(unsigned __int128 *)v46,7) == '/') & v12;
            v45[8] = -(SUB161(*(unsigned __int128 *)v45,8) == ':') & -(SUB161(*(unsigned __int128 *)v46,8) == '/') & v13;
            v45[9] = -(SUB161(*(unsigned __int128 *)v45,9) == ':') & -(SUB161(*(unsigned __int128 *)v46,9) == '/') & v14;
            v45[10] = -(SUB161(*(unsigned __int128 *)v45,10) == ':') & -(SUB161(*(unsigned __int128 *)v46,10) == '/') & v15;
            v45[0xb] = -(SUB161(*(unsigned __int128 *)v45,0xb) == ':') & -(SUB161(*(unsigned __int128 *)v46,0xb) == '/') & v16;
            v45[0xc] = -(SUB161(*(unsigned __int128 *)v45,0xc) == ':') & -(SUB161(*(unsigned __int128 *)v46,0xc) == '/') & v17;
            v45[0xd] = -(SUB161(*(unsigned __int128 *)v45,0xd) == ':') & -(SUB161(*(unsigned __int128 *)v46,0xd) == '/') & v18;
            v45[0xe] = -(SUB161(*(unsigned __int128 *)v45,0xe) == ':') & -(SUB161(*(unsigned __int128 *)v46,0xe) == '/') & v19;
            v45[0xf] = -(SUB161(*(unsigned __int128 *)v45,0xf) == ':') & -(SUB161(*(unsigned __int128 *)v46,0xf) == '/') & v20;
            *(unsigned __int128 *)v32 = NEON_ext(*(unsigned __int128 *)v45,*(unsigned __int128 *)v45,8,1);
            *(int *)v57 = (unsigned int)v45[1] << 0x10;
            v57._5_11_ = SUB1611(*(unsigned __int128 *)v45,5);
            v57[4] = v45[2];
            v70._7_9_ = SUB169(*(unsigned __int128 *)v45,7);
            v70._0_6_ = SUB166(*(unsigned __int128 *)v57,0);
            v70[6] = v45[3];
            v82._9_7_ = SUB167(*(unsigned __int128 *)v45,9);
            *(unsigned long *)v82 = SUB168(*(unsigned __int128 *)v70,0);
            v82[8] = v45[4];
            v96._11_5_ = SUB165(*(unsigned __int128 *)v45,0xb);
            v96._0_10_ = SUB1610(*(unsigned __int128 *)v82,0);
            v96[10] = v45[5];
            v108._13_3_ = SUB163(*(unsigned __int128 *)v45,0xd);
            v108._0_12_ = SUB1612(*(unsigned __int128 *)v96,0);
            v108[0xc] = v45[6];
            v120._0_14_ = SUB1614(*(unsigned __int128 *)v108,0);
            v120[0xe] = v45[7];
            v120[0xf] = v45[0xf];
            v46._2_14_ = SUB1614(*(unsigned __int128 *)v120,2);
            *(short *)v46 = CONCAT11(SUB161(*(unsigned __int128 *)v32,0),v35);
            v58._4_12_ = SUB1612(*(unsigned __int128 *)v120,4);
            *(unsigned int *)v58 = CONCAT13(SUB161(*(unsigned __int128 *)v32,1),SUB163(*(unsigned __int128 *)v46,0));
            v69._6_10_ = SUB1610(*(unsigned __int128 *)v120,6);
            v69._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v32,2),SUB165(*(unsigned __int128 *)v58,0));
            *(unsigned long *)&v81[8] = SUB168(*(unsigned __int128 *)v120,8);
            *(unsigned long *)v81 = CONCAT17(SUB161(*(unsigned __int128 *)v32,3),SUB167(*(unsigned __int128 *)v69,0));
            v90._10_6_ = SUB166(*(unsigned __int128 *)v120,10);
            v90._0_9_ = SUB169(*(unsigned __int128 *)v81,0);
            v90[9] = SUB161(*(unsigned __int128 *)v32,4);
            *(unsigned int *)&v102[0xc] = SUB164(*(unsigned __int128 *)v120,0xc);
            v102._0_11_ = SUB1611(*(unsigned __int128 *)v90,0);
            v102[0xb] = SUB161(*(unsigned __int128 *)v32,5);
            *(unsigned short *)&v114[0xe] = SUB162(*(unsigned __int128 *)v120,0xe);
            v114._0_13_ = SUB1613(*(unsigned __int128 *)v102,0);
            v114[0xd] = SUB161(*(unsigned __int128 *)v32,6);
            v126._0_15_ = SUB1615(*(unsigned __int128 *)v114,0);
            v126[0xf] = SUB161(*(unsigned __int128 *)v32,7);
            v42 = *(short *)v46 + (short)((unsigned int)*(unsigned int *)v58 >> 0x10) + (short)((undefined6)v69._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v81 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v32,4),v45[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,5),v45[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,6),v45[6]) + SUB162(*(unsigned __int128 *)v126,0xe);
            if (v42)
              v25 = (unsigned int)v25 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&v21,v27 + 0x30,(unsigned short)v42,v25);
            v28 = v27 + 0x40;
          } while ((v27 + 0x82U < v4) && (v27 = v27 + 0x40, v28 = v27, !(v25 & 1)));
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
        if ((!(v25 & 1)) && (v28 + 0x12U < v4)) {
          do {
            v1 = &((char *)v3)[v28];
            v29[0] = -(*v1 == ':') & -(v1[2] == '/');
            v29[1] = -(v1[1] == ':') & -(v1[3] == '/');
            v29[2] = -(v1[2] == ':') & -(v1[4] == '/');
            v29[3] = -(v1[3] == ':') & -(v1[5] == '/');
            v29[4] = -(v1[4] == ':') & -(v1[6] == '/');
            v29[5] = -(v1[5] == ':') & -(v1[7] == '/');
            v29[6] = -(v1[6] == ':') & -(v1[8] == '/');
            v29[7] = -(v1[7] == ':') & -(v1[9] == '/');
            v29[8] = -(v1[8] == ':') & -(v1[10] == '/');
            v29[9] = -(v1[9] == ':') & -(v1[0xb] == '/');
            v29[10] = -(v1[10] == ':') & -(v1[0xc] == '/');
            v29[0xb] = -(v1[0xb] == ':') & -(v1[0xd] == '/');
            v29[0xc] = -(v1[0xc] == ':') & -(v1[0xe] == '/');
            v29[0xd] = -(v1[0xd] == ':') & -(v1[0xf] == '/');
            v29[0xe] = -(v1[0xe] == ':') & -(v1[0x10] == '/');
            v29[0xf] = -(v1[0xf] == ':') & -(v1[0x11] == '/');
            v129._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x11] == '/'),CONCAT17(-(v1[0x10] == '/'),CONCAT16(-(v1[0xf] == '/'),CONCAT15(-(v1[0xe] == '/'),CONCAT14(-(v1[0xd] == '/'),CONCAT13(-(v1[0xc] == '/'),CONCAT12(-(v1[0xb] == '/'),CONCAT11(-(v1[10] == '/'),-(v1[9] == '/')))))))))) << 0x38,1);
            v129[0] = NEON_umaxv(*(unsigned __int128 *)v29,1);
            if (SUB164(*(unsigned __int128 *)v129,0) & 1) { // branch-flip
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
              *(unsigned __int128 *)v32 = NEON_ext(*(unsigned __int128 *)v38,*(unsigned __int128 *)v38,8,1);
              *(int *)v51 = (unsigned int)v38[1] << 0x10;
              v51._5_11_ = SUB1611(*(unsigned __int128 *)v38,5);
              v51[4] = v38[2];
              v64._7_9_ = SUB169(*(unsigned __int128 *)v38,7);
              v64._0_6_ = SUB166(*(unsigned __int128 *)v51,0);
              v64[6] = v38[3];
              v76._9_7_ = SUB167(*(unsigned __int128 *)v38,9);
              *(unsigned long *)v76 = SUB168(*(unsigned __int128 *)v64,0);
              v76[8] = v38[4];
              v93._11_5_ = SUB165(*(unsigned __int128 *)v38,0xb);
              v93._0_10_ = SUB1610(*(unsigned __int128 *)v76,0);
              v93[10] = v38[5];
              v105._13_3_ = SUB163(*(unsigned __int128 *)v38,0xd);
              v105._0_12_ = SUB1612(*(unsigned __int128 *)v93,0);
              v105[0xc] = v38[6];
              v117._0_14_ = SUB1614(*(unsigned __int128 *)v105,0);
              v117[0xe] = v38[7];
              v117[0xf] = v38[0xf];
              v39._2_14_ = SUB1614(*(unsigned __int128 *)v117,2);
              *(short *)v39 = CONCAT11(SUB161(*(unsigned __int128 *)v32,0),v30);
              v52._4_12_ = SUB1612(*(unsigned __int128 *)v117,4);
              *(unsigned int *)v52 = CONCAT13(SUB161(*(unsigned __int128 *)v32,1),SUB163(*(unsigned __int128 *)v39,0));
              v63._6_10_ = SUB1610(*(unsigned __int128 *)v117,6);
              v63._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v32,2),SUB165(*(unsigned __int128 *)v52,0));
              *(unsigned long *)&v75[8] = SUB168(*(unsigned __int128 *)v117,8);
              *(unsigned long *)v75 = CONCAT17(SUB161(*(unsigned __int128 *)v32,3),SUB167(*(unsigned __int128 *)v63,0));
              v87._10_6_ = SUB166(*(unsigned __int128 *)v117,10);
              v87._0_9_ = SUB169(*(unsigned __int128 *)v75,0);
              v87[9] = SUB161(*(unsigned __int128 *)v32,4);
              *(unsigned int *)&v99[0xc] = SUB164(*(unsigned __int128 *)v117,0xc);
              v99._0_11_ = SUB1611(*(unsigned __int128 *)v87,0);
              v99[0xb] = SUB161(*(unsigned __int128 *)v32,5);
              *(unsigned short *)&v111[0xe] = SUB162(*(unsigned __int128 *)v117,0xe);
              v111._0_13_ = SUB1613(*(unsigned __int128 *)v99,0);
              v111[0xd] = SUB161(*(unsigned __int128 *)v32,6);
              v123._0_15_ = SUB1615(*(unsigned __int128 *)v111,0);
              v123[0xf] = SUB161(*(unsigned __int128 *)v32,7);
              v25 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&v21,v28,(unsigned short)(*(short *)v39 + (short)((unsigned int)*(unsigned int *)v52 >> 0x10) + (short)((undefined6)v63._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v75 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v32,4),v38[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,5),v38[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,6),v38[6]) + SUB162(*(unsigned __int128 *)v123,0xe)),0);
            }
            else {
              v25 = 0;
            }
          } while ((v28 + 0x22U < v4) && (v28 = v28 + 0x10, !(v25 & 1)));
        }
        v1 = &((char *)v3)[v4 - 0x12];
        v31[0] = -(*v1 == ':') & -(v1[2] == '/');
        v31[1] = -(v1[1] == ':') & -(v1[3] == '/');
        v31[2] = -(v1[2] == ':') & -(v1[4] == '/');
        v31[3] = -(v1[3] == ':') & -(v1[5] == '/');
        v31[4] = -(v1[4] == ':') & -(v1[6] == '/');
        v31[5] = -(v1[5] == ':') & -(v1[7] == '/');
        v31[6] = -(v1[6] == ':') & -(v1[8] == '/');
        v31[7] = -(v1[7] == ':') & -(v1[9] == '/');
        v31[8] = -(v1[8] == ':') & -(v1[10] == '/');
        v31[9] = -(v1[9] == ':') & -(v1[0xb] == '/');
        v31[10] = -(v1[10] == ':') & -(v1[0xc] == '/');
        v31[0xb] = -(v1[0xb] == ':') & -(v1[0xd] == '/');
        v31[0xc] = -(v1[0xc] == ':') & -(v1[0xe] == '/');
        v31[0xd] = -(v1[0xd] == ':') & -(v1[0xf] == '/');
        v31[0xe] = -(v1[0xe] == ':') & -(v1[0x10] == '/');
        v31[0xf] = -(v1[0xf] == ':') & -(v1[0x11] == '/');
        v130._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x11] == '/'),CONCAT17(-(v1[0x10] == '/'),CONCAT16(-(v1[0xf] == '/'),CONCAT15(-(v1[0xe] == '/'),CONCAT14(-(v1[0xd] == '/'),CONCAT13(-(v1[0xc] == '/'),CONCAT12(-(v1[0xb] == '/'),CONCAT11(-(v1[10] == '/'),-(v1[9] == '/')))))))))) << 0x38,1);
        v130[0] = NEON_umaxv(*(unsigned __int128 *)v31,1);
        if (SUB164(*(unsigned __int128 *)v130,0) & 1) { // branch-flip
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
          *(unsigned __int128 *)v32 = NEON_ext(*(unsigned __int128 *)v49,*(unsigned __int128 *)v49,8,1);
          *(int *)v61 = (unsigned int)v49[1] << 0x10;
          v61._5_11_ = SUB1611(*(unsigned __int128 *)v49,5);
          v61[4] = v49[2];
          v74._7_9_ = SUB169(*(unsigned __int128 *)v49,7);
          v74._0_6_ = SUB166(*(unsigned __int128 *)v61,0);
          v74[6] = v49[3];
          v86._9_7_ = SUB167(*(unsigned __int128 *)v49,9);
          *(unsigned long *)v86 = SUB168(*(unsigned __int128 *)v74,0);
          v86[8] = v49[4];
          v98._11_5_ = SUB165(*(unsigned __int128 *)v49,0xb);
          v98._0_10_ = SUB1610(*(unsigned __int128 *)v86,0);
          v98[10] = v49[5];
          v110._13_3_ = SUB163(*(unsigned __int128 *)v49,0xd);
          v110._0_12_ = SUB1612(*(unsigned __int128 *)v98,0);
          v110[0xc] = v49[6];
          v122._0_14_ = SUB1614(*(unsigned __int128 *)v110,0);
          v122[0xe] = v49[7];
          v122[0xf] = v49[0xf];
          v50._2_14_ = SUB1614(*(unsigned __int128 *)v122,2);
          *(short *)v50 = CONCAT11(SUB161(*(unsigned __int128 *)v32,0),v37);
          v62._4_12_ = SUB1612(*(unsigned __int128 *)v122,4);
          *(unsigned int *)v62 = CONCAT13(SUB161(*(unsigned __int128 *)v32,1),SUB163(*(unsigned __int128 *)v50,0));
          v73._6_10_ = SUB1610(*(unsigned __int128 *)v122,6);
          v73._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v32,2),SUB165(*(unsigned __int128 *)v62,0));
          *(unsigned long *)&v85[8] = SUB168(*(unsigned __int128 *)v122,8);
          *(unsigned long *)v85 = CONCAT17(SUB161(*(unsigned __int128 *)v32,3),SUB167(*(unsigned __int128 *)v73,0));
          v92._10_6_ = SUB166(*(unsigned __int128 *)v122,10);
          v92._0_9_ = SUB169(*(unsigned __int128 *)v85,0);
          v92[9] = SUB161(*(unsigned __int128 *)v32,4);
          *(unsigned int *)&v104[0xc] = SUB164(*(unsigned __int128 *)v122,0xc);
          v104._0_11_ = SUB1611(*(unsigned __int128 *)v92,0);
          v104[0xb] = SUB161(*(unsigned __int128 *)v32,5);
          *(unsigned short *)&v116[0xe] = SUB162(*(unsigned __int128 *)v122,0xe);
          v116._0_13_ = SUB1613(*(unsigned __int128 *)v104,0);
          v116[0xd] = SUB161(*(unsigned __int128 *)v32,6);
          v128._0_15_ = SUB1615(*(unsigned __int128 *)v116,0);
          v128[0xf] = SUB161(*(unsigned __int128 *)v32,7);
          if (((unsigned int)v25 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&v21,v4 - 0x12,(unsigned short)(*(short *)v50 + (short)((unsigned int)*(unsigned int *)v62 >> 0x10) + (short)((undefined6)v73._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v85 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v32,4),v49[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,5),v49[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v32,6),v49[6]) + SUB162(*(unsigned __int128 *)v128,0xe)),v25)) & 1) goto label_101929584;
        }
        else if (v25 & 1) goto label_101929584;
      }
      else {
        v25 = v4 + 1;
        v26 = v3;
        do {
          if (*v26 == 0x2f3a && *(char *)&v26[1] == '/') goto label_101929584;
          v26 = (short *)((long)v26 + 1);
          v25 -= 1;
        } while (4 <= v25);
      }
    }
    else if ((v4 == 3) && (*v3 == 0x2f3a && *(char *)&v3[1] == '/')) goto label_101929584;
    v193 = NULL;
    v196 = 1;
    v195 = 0x3a0000003a;
    v21 = v3;
    v192 = v4;
    v194 = v4;
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v23,&v21);
    if (v23[0] & 1) {
      if (0x10 <= v191) { // branch-flip
        if (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x40,v3,v191) == 1) {
label_101929584:
          *a0 = 1;
          v27 = a1[1];
          a0[1] = *a1;
          a0[2] = v27;
          a0[3] = a1[2];
          return;
        }
      }
      else {
        while (v191) {
          v26 = (short *)((long)v3 + 1);
          if (*(char *)v3 == '@') goto label_101929584;
          v191 -= 1;
          v3 = v26;
        }
      }
    }
    __RNvCsltTK35yF6pL_14delta_headless13absolute_path(&v21,a1);
  }
  else {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&v21);
    if (v21 == (short *)0xffffffffffffffff) {
      v24 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECsltTK35yF6pL_14delta_headless(v192,0x107dbb185,0x25);
      *a0 = 2;
      a0[1] = v24;
      return;
    }
    v22 = v21;
    v189 = v192;
    v190 = (unsigned long)v193;
    __RNvCsltTK35yF6pL_14delta_headless13absolute_path(&v21,&v22);
  }
  if (v21 == (short *)0xffffffffffffffff) {
    *a0 = 2;
    a0[1] = v192;
    return;
  }
  *a0 = 0;
  a0[1] = (unsigned long)v21;
  a0[2] = v192;
  a0[3] = (unsigned long)v193;
  return;
}
