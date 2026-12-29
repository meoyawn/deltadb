// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::SkillLoadError>::from_parse_failure
// Address: 0x10542f080; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_CswNYa5su7Pa_12agent_skillsNtB5_14SkillLoadError18from_parse_failure(struct_18 *a0,char (*a1)[16],long *a2,unsigned long a3) // return-dupe x6
{
  char *v1; // x8
  char (*v2)[16]; // x8
  unsigned char v3; // b1 | b4 | ram 0x10774e810 | stack - 0x1c0
  unsigned char v4; // h1 | h4 | ram 0x10774e811 | stack - 0x1bf
  unsigned char v5; // ram 0x10774e812 | s1 | s4 | stack - 0x1be
  unsigned char v6; // ram 0x10774e813 | s1 | s4 | stack - 0x1bd
  unsigned char v7; // d1 | d4 | ram 0x10774e814 | stack - 0x1bc
  unsigned char v8; // d1 | d4 | ram 0x10774e815 | stack - 0x1bb
  unsigned char v9; // d1 | d4 | ram 0x10774e816 | stack - 0x1ba
  unsigned char v10; // d1 | d4 | ram 0x10774e817 | stack - 0x1b9
  unsigned char v11; // q1 | q4 | ram 0x10774e818 | stack - 0x1b8
  unsigned char v12; // q1 | q4 | ram 0x10774e819 | stack - 0x1b7
  unsigned char v13; // q1 | q4 | ram 0x10774e81a | stack - 0x1b6
  unsigned char v14; // q1 | q4 | ram 0x10774e81b | stack - 0x1b5
  unsigned char v15; // q1 | q4 | ram 0x10774e81c | stack - 0x1b4
  unsigned char v16; // q1 | q4 | ram 0x10774e81d | stack - 0x1b3
  unsigned char v17; // q1 | q4 | ram 0x10774e81e | stack - 0x1b2
  unsigned char v18; // q1 | q4 | ram 0x10774e81f | stack - 0x1b1
  long *v19; // d0 | stack - 0x1a8 | x1 | x23 | x8
  long v20; // stack - 0x118 | x8
  long *v21; // d0 | stack - 0x1a8 | stack - 0xf0 | x1 | x8
  char v22 [16]; // q1 | stack - 0x178 | stack - 0xc0
  long v23; // d1 | q1 | stack - 0x108 | stack - 0x198 | x21 | x26 | x27
  unsigned long v24; // x0 | x25
  long v25; // q0 | q1 | stack - 0x100 | stack - 0x190 | stack - 0x208 | x0 | x22 | x26 | x27
  unsigned long v26; // q0 | stack - 0x110 | stack - 0x1a0 | x28
  char v27 [16]; // b0 | d0 | h0 | q0 | s0
  unsigned char v28; // b0 | tmps1
  char v29 [16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  unsigned char v30; // b0 | tmps1
  unsigned char v31; // b0 | tmps1
  unsigned char v32; // b0 | tmps1
  unsigned char v33; // b0 | tmps1
  char v34 [16]; // b0 | d0 | h0 | q0 | s0
  unsigned char v35; // b0 | tmps1
  char v36 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v37 [16]; // h0 | q0
  char v38 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v39 [16]; // h0 | q0
  short v40; // h0 | w2
  char v41 [16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x1f0 | tmpd1 | tmpq1 | tmps1
  char v42 [16]; // h0 | q0
  char v43 [16]; // d0 | h0 | q0 | q5 | s0 | stack - 0x1c0 | tmpd1 | tmpq1 | tmps1
  char v44 [16]; // h0 | q0 | q6 | stack - 0x1d0
  char v45 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v46 [16]; // h0 | q0
  char v47 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v48 [16]; // h0 | q0
  char v49 [16]; // d0 | q0 | s0 | tmps1
  char v50 [16]; // q0 | s0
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
  char v61 [16]; // d0 | q0
  char v62 [16]; // d0 | q0 | s0 | tmps1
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
  char v74 [16]; // d0 | q0 | tmpd1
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
  char v85 [16]; // q0 | tmpd2
  char v86 [16]; // q0 | tmpd2
  char v87 [16]; // q0 | tmpd2
  char v88 [16]; // q0 | tmpd2
  char v89 [16]; // q0 | tmpd2
  char v90 [16]; // q0 | tmpd2
  char v91 [16]; // d0 | q0 | tmpd1
  char v92 [16]; // d0 | q0 | tmpd1
  char v93 [16]; // d0 | q0 | tmpd1
  char v94 [16]; // d0 | q0 | tmpd1
  char v95 [16]; // d0 | q0 | tmpd1
  char v96 [16]; // d0 | q0 | tmpd1
  char v97 [16]; // q0 | tmpd2
  char v98 [16]; // q0 | tmpd2
  char v99 [16]; // q0 | tmpd2
  char v100 [16]; // q0 | tmpd2
  char v101 [16]; // q0 | tmpd2
  char v102 [16]; // q0 | tmpd2
  char v103 [16]; // d0 | q0 | tmpd1
  char v104 [16]; // d0 | q0 | tmpd1
  char v105 [16]; // d0 | q0 | tmpd1
  char v106 [16]; // d0 | q0 | tmpd1
  char v107 [16]; // d0 | q0 | tmpd1
  char v108 [16]; // d0 | q0 | tmpd1
  char v109 [16]; // q0 | tmpd2
  char v110 [16]; // q0 | tmpd2
  char v111 [16]; // q0 | tmpd2
  char v112 [16]; // q0 | tmpd2
  char v113 [16]; // q0 | tmpd2
  char v114 [16]; // q0 | tmpd2
  char v115 [16]; // d0 | q0 | tmpd1
  char v116 [16]; // d0 | q0 | tmpd1
  char v117 [16]; // d0 | q0 | tmpd1
  char v118 [16]; // d0 | q0 | tmpd1
  char v119 [16]; // d0 | q0 | tmpd1
  char v120 [16]; // d0 | q0 | tmpd1
  char v121 [16]; // q0 | tmpd2
  char v122 [16]; // q0 | tmpd2
  char v123 [16]; // q0 | tmpd2
  char v124 [16]; // q0 | tmpd2
  char v125 [16]; // q0 | tmpd2
  char v126 [16]; // q0 | tmpd2
  char v127 [16]; // b1 | q1
  char v128 [16]; // b1 | q1
  char v129 [16]; // b1 | q1
  unsigned long v130; // d1
  unsigned char v131; // d1
  unsigned char v132; // q1
  unsigned char v133; // q1
  unsigned char v134; // q1
  unsigned char v135; // q1
  unsigned char v136; // q1
  unsigned char v137; // q1
  unsigned char v138; // q1
  unsigned char v139; // q1
  char v140; // b16 | stack - 0x200
  char v141; // h16 | stack - 0x1ff
  char v142; // s16 | stack - 0x1fe
  char v143; // s16 | stack - 0x1fd
  char v144; // d16 | stack - 0x1fc
  char v145; // d16 | stack - 0x1fb
  char v146; // d16 | stack - 0x1fa
  char v147; // d16 | stack - 0x1f9
  char v148; // q16 | stack - 0x1f8
  char v149; // q16 | stack - 0x1f7
  char v150; // q16 | stack - 0x1f6
  char v151; // q16 | stack - 0x1f5
  char v152; // q16 | stack - 0x1f4
  char v153; // q16 | stack - 0x1f3
  char v154; // q16 | stack - 0x1f2
  char v155; // q16 | stack - 0x1f1
  char v156; // b17 | stack - 0x220
  char v157; // h17 | stack - 0x21f
  char v158; // s17 | stack - 0x21e
  char v159; // s17 | stack - 0x21d
  char v160; // d17 | stack - 0x21c
  char v161; // d17 | stack - 0x21b
  char v162; // d17 | stack - 0x21a
  char v163; // d17 | stack - 0x219
  char v164; // q17 | stack - 0x218
  char v165; // q17 | stack - 0x217
  char v166; // q17 | stack - 0x216
  char v167; // q17 | stack - 0x215
  char v168; // q17 | stack - 0x214
  char v169; // q17 | stack - 0x213
  char v170; // q17 | stack - 0x212
  char v171; // q17 | stack - 0x211
  char v172; // b18 | stack - 0x230
  char v173; // h18 | stack - 0x22f
  char v174; // s18 | stack - 0x22e
  char v175; // s18 | stack - 0x22d
  char v176; // d18 | stack - 0x22c
  char v177; // d18 | stack - 0x22b
  char v178; // d18 | stack - 0x22a
  char v179; // d18 | stack - 0x229
  char v180; // q18 | stack - 0x228
  char v181; // q18 | stack - 0x227
  char v182; // q18 | stack - 0x226
  char v183; // q18 | stack - 0x225
  char v184; // q18 | stack - 0x224
  char v185; // q18 | stack - 0x223
  char v186; // q18 | stack - 0x222
  char v187; // q18 | stack - 0x221
  unsigned long v188; // q0 | stack - 0x1a0 | x2 | x24 | x28
  long v189; // d1 | stack - 0x198 | x21
  long v190; // q1 | stack - 0x190 | x0
  char v191 [16]; // q0 | stack - 0x188
  char v192 [16]; // q1 | stack - 0x178
  unsigned long v193; // d0 | stack - 0x168
  unsigned long v194; // q0 | stack - 0x160
  unsigned long v195; // d1 | stack - 0x158
  unsigned long v196; // q1 | stack - 0x150
  unsigned long v197; // d0 | stack - 0x148
  unsigned long v198; // q0 | stack - 0x140
  unsigned long v199; // d1 | stack - 0x138
  unsigned long v200; // q1 | stack - 0x130
  unsigned long v201; // stack - 0x110 | x28
  long v202; // d1 | stack - 0x108 | stack - 0x198 | x21
  long v203; // q1 | stack - 0x100 | stack - 0x190 | stack - 0x208 | x0 | x22
  long v204; // stack - 0xf8 | x9
  unsigned long v205; // q0 | stack - 0x1a0 | stack - 0xe8 | x28
  long v206; // d1 | stack - 0x198 | stack - 0xe0 | x21
  long v207; // q1 | stack - 0x190 | stack - 0xd8 | x0 | x1
  char v208 [16]; // q0 | stack - 0x188 | stack - 0xd0
  unsigned long v209; // d0 | stack - 0x168 | stack - 0xb0
  unsigned long v210; // q0 | stack - 0x160 | stack - 0xa8
  unsigned long v211; // d1 | stack - 0x158 | stack - 0xa0
  unsigned long v212; // q1 | stack - 0x150 | stack - 0x98
  unsigned long v213; // d0 | stack - 0x148 | stack - 0x90
  unsigned long v214; // q0 | stack - 0x140 | stack - 0x88
  unsigned long v215; // d1 | stack - 0x138 | stack - 0x80
  unsigned long v216; // q1 | stack - 0x130 | stack - 0x78
  
  __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(&v19);
  if (v19 != (long *)0xffffffffffffffff) { // branch-flip
    v209 = v193;
    v210 = v194;
    v211 = v195;
    v212 = v196;
    v213 = v197;
    v214 = v198;
    v215 = v199;
    v216 = v200;
    v21 = v19;
    v205 = v188;
    v206 = v189;
    v207 = v190;
    memcpy(&v208,&v191,0x10);
    memcpy(&v22,&v192,0x10);
    __RNvCswNYa5su7Pa_12agent_skills12skill_action(&v20,&v21);
    if (v21)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v205,v21,1);
    if (v207)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v208,v207,1);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(v22);
    if (v20 == 2) {
      *(unsigned __int128 *)v29 = a1[1];
      *(char (*)[16])a0->field_0x8 = *a1;
      *(char (*)[16])a0->field_0x18 = *(unsigned __int128 *)v29;
      a0->field_0x0 = 3;
      if (v201 != 2)
        return;
      goto label_10542f564;
    }
    v25 = v203;
    v23 = v202;
    v26 = v201;
    if (v20 != -1) {
      a0->field_0x0 = v20;
      *(unsigned long *)a0->field_0x8 = v201;
      a0->field_0x10 = v202;
      *(long *)a0->field_0x18 = v203;
      a0->field_0x20 = v204;
      v25 = ((long *)*a1)[1];
      v130 = *(unsigned long *)a1[1];
      v23 = *(long *)&a1[1][8];
      *(unsigned long *)a0->field_0x28 = *(unsigned long *)*a1;
      a0->field_0x30 = v25;
      *(unsigned long *)a0->field_0x38 = v130;
      a0->field_0x40 = v23;
      return;
    }
  }
  else {
    v25 = v190;
    v23 = v189;
    v26 = v188;
  }
  v18 = dat_10774e81f;
  v17 = dat_10774e81e;
  v16 = dat_10774e81d;
  v15 = dat_10774e81c;
  v14 = dat_10774e81b;
  v13 = dat_10774e81a;
  v12 = dat_10774e819;
  v11 = dat_10774e818;
  v10 = dat_10774e817;
  v9 = dat_10774e816;
  v8 = dat_10774e815;
  v7 = dat_10774e814;
  v6 = dat_10774e813;
  v5 = dat_10774e812;
  v4 = dat_10774e811;
  v3 = dat_10774e810;
  v203 = v25;
  v202 = v23;
  if (a3 < 0xd) {
    if ((a3 != 0xc) || (*a2 != 0x63612d61746c6564 || *(int *)&a2[1] != 0x6e6f6974)) goto label_10542f220;
    goto label_10542f544;
  }
  if (a3 <= 0x1a) {
    a3 += 1;
    do {
      if (*a2 == 0x63612d61746c6564 && *(int *)&a2[1] == 0x6e6f6974) goto label_10542f544;
      a2 = (long *)((long)a2 + 1);
      a3 -= 1;
    } while (0xd <= a3);
    *(unsigned __int128 *)v29 = a1[1];
    *(char (*)[16])a0->field_0x28 = *a1;
    *(char (*)[16])a0->field_0x38 = *(unsigned __int128 *)v29;
    a0->field_0x0 = 0;
    if (v26 != 2)
      return;
    goto label_10542f564;
  }
  v189 = 0x1090fb986;
  v190 = 0xb;
  v19 = a2;
  v188 = a3;
  if (0x4c <= a3) { // branch-flip
    v25 = 0;
    do {
      v2 = (char (*)[16])((long)a2 + v25 + 0x20);
      v156 = v2[-1][0];
      v157 = v2[-1][1];
      v158 = v2[-1][2];
      v159 = v2[-1][3];
      v160 = v2[-1][4];
      v161 = v2[-1][5];
      v162 = v2[-1][6];
      v163 = v2[-1][7];
      v164 = v2[-1][8];
      v165 = v2[-1][9];
      v166 = v2[-1][10];
      v167 = v2[-1][0xb];
      v168 = v2[-1][0xc];
      v169 = v2[-1][0xd];
      v170 = v2[-1][0xe];
      v171 = v2[-1][0xf];
      v131 = -(v2[-1][2] == 'n');
      v132 = -(v2[-1][3] == 'n');
      v133 = -(v2[-1][4] == 'n');
      v134 = -(v2[-1][5] == 'n');
      v135 = -(v2[-1][6] == 'n');
      v136 = -(v2[-1][7] == 'n');
      v137 = -(v2[-1][8] == 'n');
      v138 = -(v2[-1][9] == 'n');
      v139 = -(v2[-1][10] == 'n');
      v29[0] = -(v2[-2][0] == 'd') & -(v2[-2][0xb] == 'n');
      v29[1] = -(v2[-2][1] == 'd') & -(v2[-2][0xc] == 'n');
      v29[2] = -(v2[-2][2] == 'd') & -(v2[-2][0xd] == 'n');
      v29[3] = -(v2[-2][3] == 'd') & -(v2[-2][0xe] == 'n');
      v29[4] = -(v2[-2][4] == 'd') & -(v2[-2][0xf] == 'n');
      v29[5] = -(v2[-2][5] == 'd') & -(v2[-1][0] == 'n');
      v29[6] = -(v2[-2][6] == 'd') & -(v2[-1][1] == 'n');
      v29[7] = -(v2[-2][7] == 'd') & v131;
      v29[8] = -(v2[-2][8] == 'd') & v132;
      v29[9] = -(v2[-2][9] == 'd') & v133;
      v29[10] = -(v2[-2][10] == 'd') & v134;
      v29[0xb] = -(v2[-2][0xb] == 'd') & v135;
      v29[0xc] = -(v2[-2][0xc] == 'd') & v136;
      v29[0xd] = -(v2[-2][0xd] == 'd') & v137;
      v29[0xe] = -(v2[-2][0xe] == 'd') & v138;
      v29[0xf] = -(v2[-2][0xf] == 'd') & v139;
      v172 = v2[-1][0xb];
      v173 = v2[-1][0xc];
      v174 = v2[-1][0xd];
      v175 = v2[-1][0xe];
      v176 = v2[-1][0xf];
      v177 = (*v2)[0];
      v178 = (*v2)[1];
      v179 = (*v2)[2];
      v180 = (*v2)[3];
      v181 = (*v2)[4];
      v182 = (*v2)[5];
      v183 = (*v2)[6];
      v184 = (*v2)[7];
      v185 = (*v2)[8];
      v186 = (*v2)[9];
      v187 = (*v2)[10];
      *(unsigned __int128 *)v41 = *v2;
      *(unsigned __int128 *)v43 = v2[1];
      v140 = (*v2)[0xb];
      v141 = (*v2)[0xc];
      v142 = (*v2)[0xd];
      v143 = (*v2)[0xe];
      v144 = (*v2)[0xf];
      v145 = v2[1][0];
      v146 = v2[1][1];
      v147 = v2[1][2];
      v148 = v2[1][3];
      v149 = v2[1][4];
      v150 = v2[1][5];
      v151 = v2[1][6];
      v152 = v2[1][7];
      v153 = v2[1][8];
      v154 = v2[1][9];
      v155 = v2[1][10];
      *(unsigned __int128 *)v44 = *(char (*)[16])&v2[1][0xb];
      v128._1_15_ = SUB1615(ZEXT916(CONCAT18(v139,CONCAT17(v138,CONCAT16(v137,CONCAT15(v136,CONCAT14(v135,CONCAT13(v134,CONCAT12(v133,CONCAT11(v132,v131))))))))) << 0x38,1);
      v128[0] = NEON_umaxv(*(unsigned __int128 *)v29,1);
      if (SUB164(*(unsigned __int128 *)v128,0) & 1) { // branch-flip
        v33 = v29[0] & v3;
        v45[1] = v29[1] & v4;
        v45[2] = v29[2] & v5;
        v45[3] = v29[3] & v6;
        v45[4] = v29[4] & v7;
        v45[5] = v29[5] & v8;
        v45[6] = v29[6] & v9;
        v45[7] = v29[7] & v10;
        v45[8] = v29[8] & v11;
        v45[9] = v29[9] & v12;
        v45[10] = v29[10] & v13;
        v45[0xb] = v29[0xb] & v14;
        v45[0xc] = v29[0xc] & v15;
        v45[0xd] = v29[0xd] & v16;
        v45[0xe] = v29[0xe] & v17;
        v45[0xf] = v29[0xf] & v18;
        *(unsigned __int128 *)v29 = NEON_ext(*(unsigned __int128 *)v45,*(unsigned __int128 *)v45,8,1);
        *(int *)v57 = (unsigned int)v45[1] << 0x10;
        v57._5_11_ = SUB1611(*(unsigned __int128 *)v45,5);
        v57[4] = v45[2];
        v70._7_9_ = SUB169(*(unsigned __int128 *)v45,7);
        v70._0_6_ = SUB166(*(unsigned __int128 *)v57,0);
        v70[6] = v45[3];
        v82._9_7_ = SUB167(*(unsigned __int128 *)v45,9);
        *(unsigned long *)v82 = SUB168(*(unsigned __int128 *)v70,0);
        v82[8] = v45[4];
        v95._11_5_ = SUB165(*(unsigned __int128 *)v45,0xb);
        v95._0_10_ = SUB1610(*(unsigned __int128 *)v82,0);
        v95[10] = v45[5];
        v107._13_3_ = SUB163(*(unsigned __int128 *)v45,0xd);
        v107._0_12_ = SUB1612(*(unsigned __int128 *)v95,0);
        v107[0xc] = v45[6];
        v119._0_14_ = SUB1614(*(unsigned __int128 *)v107,0);
        v119[0xe] = v45[7];
        v119[0xf] = v45[0xf];
        v46._2_14_ = SUB1614(*(unsigned __int128 *)v119,2);
        *(short *)v46 = CONCAT11(SUB161(*(unsigned __int128 *)v29,0),v33);
        v58._4_12_ = SUB1612(*(unsigned __int128 *)v119,4);
        *(unsigned int *)v58 = CONCAT13(SUB161(*(unsigned __int128 *)v29,1),SUB163(*(unsigned __int128 *)v46,0));
        v69._6_10_ = SUB1610(*(unsigned __int128 *)v119,6);
        v69._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v29,2),SUB165(*(unsigned __int128 *)v58,0));
        *(unsigned long *)&v81[8] = SUB168(*(unsigned __int128 *)v119,8);
        *(unsigned long *)v81 = CONCAT17(SUB161(*(unsigned __int128 *)v29,3),SUB167(*(unsigned __int128 *)v69,0));
        v89._10_6_ = SUB166(*(unsigned __int128 *)v119,10);
        v89._0_9_ = SUB169(*(unsigned __int128 *)v81,0);
        v89[9] = SUB161(*(unsigned __int128 *)v29,4);
        *(unsigned int *)&v101[0xc] = SUB164(*(unsigned __int128 *)v119,0xc);
        v101._0_11_ = SUB1611(*(unsigned __int128 *)v89,0);
        v101[0xb] = SUB161(*(unsigned __int128 *)v29,5);
        *(unsigned short *)&v113[0xe] = SUB162(*(unsigned __int128 *)v119,0xe);
        v113._0_13_ = SUB1613(*(unsigned __int128 *)v101,0);
        v113[0xd] = SUB161(*(unsigned __int128 *)v29,6);
        v125._0_15_ = SUB1615(*(unsigned __int128 *)v113,0);
        v125[0xf] = SUB161(*(unsigned __int128 *)v29,7);
        v24 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&v19,v25,(unsigned short)(*(short *)v46 + (short)((unsigned int)*(unsigned int *)v58 >> 0x10) + (short)((undefined6)v69._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v81 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v29,4),v45[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,5),v45[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,6),v45[6]) + SUB162(*(unsigned __int128 *)v125,0xe)),0);
      }
      else {
        v24 = 0;
      }
      v30 = -(v156 == 'd') & -(v172 == 'n') & v3;
      v38[1] = -(v157 == 'd') & -(v173 == 'n') & v4;
      v38[2] = -(v158 == 'd') & -(v174 == 'n') & v5;
      v38[3] = -(v159 == 'd') & -(v175 == 'n') & v6;
      v38[4] = -(v160 == 'd') & -(v176 == 'n') & v7;
      v38[5] = -(v161 == 'd') & -(v177 == 'n') & v8;
      v38[6] = -(v162 == 'd') & -(v178 == 'n') & v9;
      v38[7] = -(v163 == 'd') & -(v179 == 'n') & v10;
      v38[8] = -(v164 == 'd') & -(v180 == 'n') & v11;
      v38[9] = -(v165 == 'd') & -(v181 == 'n') & v12;
      v38[10] = -(v166 == 'd') & -(v182 == 'n') & v13;
      v38[0xb] = -(v167 == 'd') & -(v183 == 'n') & v14;
      v38[0xc] = -(v168 == 'd') & -(v184 == 'n') & v15;
      v38[0xd] = -(v169 == 'd') & -(v185 == 'n') & v16;
      v38[0xe] = -(v170 == 'd') & -(v186 == 'n') & v17;
      v38[0xf] = -(v171 == 'd') & -(v187 == 'n') & v18;
      *(unsigned __int128 *)v29 = NEON_ext(*(unsigned __int128 *)v38,*(unsigned __int128 *)v38,8,1);
      *(int *)v51 = (unsigned int)v38[1] << 0x10;
      v51._5_11_ = SUB1611(*(unsigned __int128 *)v38,5);
      v51[4] = v38[2];
      v64._7_9_ = SUB169(*(unsigned __int128 *)v38,7);
      v64._0_6_ = SUB166(*(unsigned __int128 *)v51,0);
      v64[6] = v38[3];
      v76._9_7_ = SUB167(*(unsigned __int128 *)v38,9);
      *(unsigned long *)v76 = SUB168(*(unsigned __int128 *)v64,0);
      v76[8] = v38[4];
      v92._11_5_ = SUB165(*(unsigned __int128 *)v38,0xb);
      v92._0_10_ = SUB1610(*(unsigned __int128 *)v76,0);
      v92[10] = v38[5];
      v104._13_3_ = SUB163(*(unsigned __int128 *)v38,0xd);
      v104._0_12_ = SUB1612(*(unsigned __int128 *)v92,0);
      v104[0xc] = v38[6];
      v116._0_14_ = SUB1614(*(unsigned __int128 *)v104,0);
      v116[0xe] = v38[7];
      v116[0xf] = v38[0xf];
      v39._2_14_ = SUB1614(*(unsigned __int128 *)v116,2);
      *(short *)v39 = CONCAT11(SUB161(*(unsigned __int128 *)v29,0),v30);
      v52._4_12_ = SUB1612(*(unsigned __int128 *)v116,4);
      *(unsigned int *)v52 = CONCAT13(SUB161(*(unsigned __int128 *)v29,1),SUB163(*(unsigned __int128 *)v39,0));
      v63._6_10_ = SUB1610(*(unsigned __int128 *)v116,6);
      v63._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v29,2),SUB165(*(unsigned __int128 *)v52,0));
      *(unsigned long *)&v75[8] = SUB168(*(unsigned __int128 *)v116,8);
      *(unsigned long *)v75 = CONCAT17(SUB161(*(unsigned __int128 *)v29,3),SUB167(*(unsigned __int128 *)v63,0));
      v86._10_6_ = SUB166(*(unsigned __int128 *)v116,10);
      v86._0_9_ = SUB169(*(unsigned __int128 *)v75,0);
      v86[9] = SUB161(*(unsigned __int128 *)v29,4);
      *(unsigned int *)&v98[0xc] = SUB164(*(unsigned __int128 *)v116,0xc);
      v98._0_11_ = SUB1611(*(unsigned __int128 *)v86,0);
      v98[0xb] = SUB161(*(unsigned __int128 *)v29,5);
      *(unsigned short *)&v110[0xe] = SUB162(*(unsigned __int128 *)v116,0xe);
      v110._0_13_ = SUB1613(*(unsigned __int128 *)v98,0);
      v110[0xd] = SUB161(*(unsigned __int128 *)v29,6);
      v122._0_15_ = SUB1615(*(unsigned __int128 *)v110,0);
      v122[0xf] = SUB161(*(unsigned __int128 *)v29,7);
      v40 = *(short *)v39 + (short)((unsigned int)*(unsigned int *)v52 >> 0x10) + (short)((undefined6)v63._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v75 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v29,4),v38[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,5),v38[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,6),v38[6]) + SUB162(*(unsigned __int128 *)v122,0xe);
      if (v40)
        v24 = (unsigned int)v24 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&v19,v25 + 0x10,(unsigned short)v40,v24);
      v31 = -(SUB161(*(unsigned __int128 *)v41,0) == 'd') & -(v140 == 'n') & v3;
      v41[1] = -(SUB161(*(unsigned __int128 *)v41,1) == 'd') & -(v141 == 'n') & v4;
      v41[2] = -(SUB161(*(unsigned __int128 *)v41,2) == 'd') & -(v142 == 'n') & v5;
      v41[3] = -(SUB161(*(unsigned __int128 *)v41,3) == 'd') & -(v143 == 'n') & v6;
      v41[4] = -(SUB161(*(unsigned __int128 *)v41,4) == 'd') & -(v144 == 'n') & v7;
      v41[5] = -(SUB161(*(unsigned __int128 *)v41,5) == 'd') & -(v145 == 'n') & v8;
      v41[6] = -(SUB161(*(unsigned __int128 *)v41,6) == 'd') & -(v146 == 'n') & v9;
      v41[7] = -(SUB161(*(unsigned __int128 *)v41,7) == 'd') & -(v147 == 'n') & v10;
      v41[8] = -(SUB161(*(unsigned __int128 *)v41,8) == 'd') & -(v148 == 'n') & v11;
      v41[9] = -(SUB161(*(unsigned __int128 *)v41,9) == 'd') & -(v149 == 'n') & v12;
      v41[10] = -(SUB161(*(unsigned __int128 *)v41,10) == 'd') & -(v150 == 'n') & v13;
      v41[0xb] = -(SUB161(*(unsigned __int128 *)v41,0xb) == 'd') & -(v151 == 'n') & v14;
      v41[0xc] = -(SUB161(*(unsigned __int128 *)v41,0xc) == 'd') & -(v152 == 'n') & v15;
      v41[0xd] = -(SUB161(*(unsigned __int128 *)v41,0xd) == 'd') & -(v153 == 'n') & v16;
      v41[0xe] = -(SUB161(*(unsigned __int128 *)v41,0xe) == 'd') & -(v154 == 'n') & v17;
      v41[0xf] = -(SUB161(*(unsigned __int128 *)v41,0xf) == 'd') & -(v155 == 'n') & v18;
      *(unsigned __int128 *)v29 = NEON_ext(*(unsigned __int128 *)v41,*(unsigned __int128 *)v41,8,1);
      *(int *)v53 = (unsigned int)v41[1] << 0x10;
      v53._5_11_ = SUB1611(*(unsigned __int128 *)v41,5);
      v53[4] = v41[2];
      v66._7_9_ = SUB169(*(unsigned __int128 *)v41,7);
      v66._0_6_ = SUB166(*(unsigned __int128 *)v53,0);
      v66[6] = v41[3];
      v78._9_7_ = SUB167(*(unsigned __int128 *)v41,9);
      *(unsigned long *)v78 = SUB168(*(unsigned __int128 *)v66,0);
      v78[8] = v41[4];
      v93._11_5_ = SUB165(*(unsigned __int128 *)v41,0xb);
      v93._0_10_ = SUB1610(*(unsigned __int128 *)v78,0);
      v93[10] = v41[5];
      v105._13_3_ = SUB163(*(unsigned __int128 *)v41,0xd);
      v105._0_12_ = SUB1612(*(unsigned __int128 *)v93,0);
      v105[0xc] = v41[6];
      v117._0_14_ = SUB1614(*(unsigned __int128 *)v105,0);
      v117[0xe] = v41[7];
      v117[0xf] = v41[0xf];
      v42._2_14_ = SUB1614(*(unsigned __int128 *)v117,2);
      *(short *)v42 = CONCAT11(SUB161(*(unsigned __int128 *)v29,0),v31);
      v54._4_12_ = SUB1612(*(unsigned __int128 *)v117,4);
      *(unsigned int *)v54 = CONCAT13(SUB161(*(unsigned __int128 *)v29,1),SUB163(*(unsigned __int128 *)v42,0));
      v65._6_10_ = SUB1610(*(unsigned __int128 *)v117,6);
      v65._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v29,2),SUB165(*(unsigned __int128 *)v54,0));
      *(unsigned long *)&v77[8] = SUB168(*(unsigned __int128 *)v117,8);
      *(unsigned long *)v77 = CONCAT17(SUB161(*(unsigned __int128 *)v29,3),SUB167(*(unsigned __int128 *)v65,0));
      v87._10_6_ = SUB166(*(unsigned __int128 *)v117,10);
      v87._0_9_ = SUB169(*(unsigned __int128 *)v77,0);
      v87[9] = SUB161(*(unsigned __int128 *)v29,4);
      *(unsigned int *)&v99[0xc] = SUB164(*(unsigned __int128 *)v117,0xc);
      v99._0_11_ = SUB1611(*(unsigned __int128 *)v87,0);
      v99[0xb] = SUB161(*(unsigned __int128 *)v29,5);
      *(unsigned short *)&v111[0xe] = SUB162(*(unsigned __int128 *)v117,0xe);
      v111._0_13_ = SUB1613(*(unsigned __int128 *)v99,0);
      v111[0xd] = SUB161(*(unsigned __int128 *)v29,6);
      v123._0_15_ = SUB1615(*(unsigned __int128 *)v111,0);
      v123[0xf] = SUB161(*(unsigned __int128 *)v29,7);
      v40 = *(short *)v42 + (short)((unsigned int)*(unsigned int *)v54 >> 0x10) + (short)((undefined6)v65._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v77 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v29,4),v41[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,5),v41[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,6),v41[6]) + SUB162(*(unsigned __int128 *)v123,0xe);
      if (v40)
        v24 = (unsigned int)v24 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&v19,v25 + 0x20,(unsigned short)v40,v24);
      v32 = -(SUB161(*(unsigned __int128 *)v43,0) == 'd') & -(SUB161(*(unsigned __int128 *)v44,0) == 'n') & v3;
      v43[1] = -(SUB161(*(unsigned __int128 *)v43,1) == 'd') & -(SUB161(*(unsigned __int128 *)v44,1) == 'n') & v4;
      v43[2] = -(SUB161(*(unsigned __int128 *)v43,2) == 'd') & -(SUB161(*(unsigned __int128 *)v44,2) == 'n') & v5;
      v43[3] = -(SUB161(*(unsigned __int128 *)v43,3) == 'd') & -(SUB161(*(unsigned __int128 *)v44,3) == 'n') & v6;
      v43[4] = -(SUB161(*(unsigned __int128 *)v43,4) == 'd') & -(SUB161(*(unsigned __int128 *)v44,4) == 'n') & v7;
      v43[5] = -(SUB161(*(unsigned __int128 *)v43,5) == 'd') & -(SUB161(*(unsigned __int128 *)v44,5) == 'n') & v8;
      v43[6] = -(SUB161(*(unsigned __int128 *)v43,6) == 'd') & -(SUB161(*(unsigned __int128 *)v44,6) == 'n') & v9;
      v43[7] = -(SUB161(*(unsigned __int128 *)v43,7) == 'd') & -(SUB161(*(unsigned __int128 *)v44,7) == 'n') & v10;
      v43[8] = -(SUB161(*(unsigned __int128 *)v43,8) == 'd') & -(SUB161(*(unsigned __int128 *)v44,8) == 'n') & v11;
      v43[9] = -(SUB161(*(unsigned __int128 *)v43,9) == 'd') & -(SUB161(*(unsigned __int128 *)v44,9) == 'n') & v12;
      v43[10] = -(SUB161(*(unsigned __int128 *)v43,10) == 'd') & -(SUB161(*(unsigned __int128 *)v44,10) == 'n') & v13;
      v43[0xb] = -(SUB161(*(unsigned __int128 *)v43,0xb) == 'd') & -(SUB161(*(unsigned __int128 *)v44,0xb) == 'n') & v14;
      v43[0xc] = -(SUB161(*(unsigned __int128 *)v43,0xc) == 'd') & -(SUB161(*(unsigned __int128 *)v44,0xc) == 'n') & v15;
      v43[0xd] = -(SUB161(*(unsigned __int128 *)v43,0xd) == 'd') & -(SUB161(*(unsigned __int128 *)v44,0xd) == 'n') & v16;
      v43[0xe] = -(SUB161(*(unsigned __int128 *)v43,0xe) == 'd') & -(SUB161(*(unsigned __int128 *)v44,0xe) == 'n') & v17;
      v43[0xf] = -(SUB161(*(unsigned __int128 *)v43,0xf) == 'd') & -(SUB161(*(unsigned __int128 *)v44,0xf) == 'n') & v18;
      *(unsigned __int128 *)v29 = NEON_ext(*(unsigned __int128 *)v43,*(unsigned __int128 *)v43,8,1);
      *(int *)v55 = (unsigned int)v43[1] << 0x10;
      v55._5_11_ = SUB1611(*(unsigned __int128 *)v43,5);
      v55[4] = v43[2];
      v68._7_9_ = SUB169(*(unsigned __int128 *)v43,7);
      v68._0_6_ = SUB166(*(unsigned __int128 *)v55,0);
      v68[6] = v43[3];
      v80._9_7_ = SUB167(*(unsigned __int128 *)v43,9);
      *(unsigned long *)v80 = SUB168(*(unsigned __int128 *)v68,0);
      v80[8] = v43[4];
      v94._11_5_ = SUB165(*(unsigned __int128 *)v43,0xb);
      v94._0_10_ = SUB1610(*(unsigned __int128 *)v80,0);
      v94[10] = v43[5];
      v106._13_3_ = SUB163(*(unsigned __int128 *)v43,0xd);
      v106._0_12_ = SUB1612(*(unsigned __int128 *)v94,0);
      v106[0xc] = v43[6];
      v118._0_14_ = SUB1614(*(unsigned __int128 *)v106,0);
      v118[0xe] = v43[7];
      v118[0xf] = v43[0xf];
      v44._2_14_ = SUB1614(*(unsigned __int128 *)v118,2);
      *(short *)v44 = CONCAT11(SUB161(*(unsigned __int128 *)v29,0),v32);
      v56._4_12_ = SUB1612(*(unsigned __int128 *)v118,4);
      *(unsigned int *)v56 = CONCAT13(SUB161(*(unsigned __int128 *)v29,1),SUB163(*(unsigned __int128 *)v44,0));
      v67._6_10_ = SUB1610(*(unsigned __int128 *)v118,6);
      v67._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v29,2),SUB165(*(unsigned __int128 *)v56,0));
      *(unsigned long *)&v79[8] = SUB168(*(unsigned __int128 *)v118,8);
      *(unsigned long *)v79 = CONCAT17(SUB161(*(unsigned __int128 *)v29,3),SUB167(*(unsigned __int128 *)v67,0));
      v88._10_6_ = SUB166(*(unsigned __int128 *)v118,10);
      v88._0_9_ = SUB169(*(unsigned __int128 *)v79,0);
      v88[9] = SUB161(*(unsigned __int128 *)v29,4);
      *(unsigned int *)&v100[0xc] = SUB164(*(unsigned __int128 *)v118,0xc);
      v100._0_11_ = SUB1611(*(unsigned __int128 *)v88,0);
      v100[0xb] = SUB161(*(unsigned __int128 *)v29,5);
      *(unsigned short *)&v112[0xe] = SUB162(*(unsigned __int128 *)v118,0xe);
      v112._0_13_ = SUB1613(*(unsigned __int128 *)v100,0);
      v112[0xd] = SUB161(*(unsigned __int128 *)v29,6);
      v124._0_15_ = SUB1615(*(unsigned __int128 *)v112,0);
      v124[0xf] = SUB161(*(unsigned __int128 *)v29,7);
      v40 = *(short *)v44 + (short)((unsigned int)*(unsigned int *)v56 >> 0x10) + (short)((undefined6)v67._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v79 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v29,4),v43[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,5),v43[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,6),v43[6]) + SUB162(*(unsigned __int128 *)v124,0xe);
      if (v40)
        v24 = (unsigned int)v24 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&v19,v25 + 0x30,(unsigned short)v40,v24);
      v23 = v25 + 0x40;
    } while ((v25 + 0x8bU < a3) && (v25 = v25 + 0x40, v23 = v25, !(v24 & 1)));
  }
  else {
    v24 = 0;
    v23 = 0;
  }
  v18 = dat_10774e81f;
  v17 = dat_10774e81e;
  v16 = dat_10774e81d;
  v15 = dat_10774e81c;
  v14 = dat_10774e81b;
  v13 = dat_10774e81a;
  v12 = dat_10774e819;
  v11 = dat_10774e818;
  v10 = dat_10774e817;
  v9 = dat_10774e816;
  v8 = dat_10774e815;
  v7 = dat_10774e814;
  v6 = dat_10774e813;
  v5 = dat_10774e812;
  v4 = dat_10774e811;
  v3 = dat_10774e810;
  if ((!(v24 & 1)) && (v23 + 0x1bU < a3)) {
    do {
      v1 = &((char *)a2)[v23];
      v27[0] = -(*v1 == 'd') & -(v1[0xb] == 'n');
      v27[1] = -(v1[1] == 'd') & -(v1[0xc] == 'n');
      v27[2] = -(v1[2] == 'd') & -(v1[0xd] == 'n');
      v27[3] = -(v1[3] == 'd') & -(v1[0xe] == 'n');
      v27[4] = -(v1[4] == 'd') & -(v1[0xf] == 'n');
      v27[5] = -(v1[5] == 'd') & -(v1[0x10] == 'n');
      v27[6] = -(v1[6] == 'd') & -(v1[0x11] == 'n');
      v27[7] = -(v1[7] == 'd') & -(v1[0x12] == 'n');
      v27[8] = -(v1[8] == 'd') & -(v1[0x13] == 'n');
      v27[9] = -(v1[9] == 'd') & -(v1[0x14] == 'n');
      v27[10] = -(v1[10] == 'd') & -(v1[0x15] == 'n');
      v27[0xb] = -(v1[0xb] == 'd') & -(v1[0x16] == 'n');
      v27[0xc] = -(v1[0xc] == 'd') & -(v1[0x17] == 'n');
      v27[0xd] = -(v1[0xd] == 'd') & -(v1[0x18] == 'n');
      v27[0xe] = -(v1[0xe] == 'd') & -(v1[0x19] == 'n');
      v27[0xf] = -(v1[0xf] == 'd') & -(v1[0x1a] == 'n');
      v127._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x1a] == 'n'),CONCAT17(-(v1[0x19] == 'n'),CONCAT16(-(v1[0x18] == 'n'),CONCAT15(-(v1[0x17] == 'n'),CONCAT14(-(v1[0x16] == 'n'),CONCAT13(-(v1[0x15] == 'n'),CONCAT12(-(v1[0x14] == 'n'),CONCAT11(-(v1[0x13] == 'n'),-(v1[0x12] == 'n')))))))))) << 0x38,1);
      v127[0] = NEON_umaxv(*(unsigned __int128 *)v27,1);
      if (SUB164(*(unsigned __int128 *)v127,0) & 1) { // branch-flip
        v28 = v27[0] & v3;
        v36[1] = v27[1] & v4;
        v36[2] = v27[2] & v5;
        v36[3] = v27[3] & v6;
        v36[4] = v27[4] & v7;
        v36[5] = v27[5] & v8;
        v36[6] = v27[6] & v9;
        v36[7] = v27[7] & v10;
        v36[8] = v27[8] & v11;
        v36[9] = v27[9] & v12;
        v36[10] = v27[10] & v13;
        v36[0xb] = v27[0xb] & v14;
        v36[0xc] = v27[0xc] & v15;
        v36[0xd] = v27[0xd] & v16;
        v36[0xe] = v27[0xe] & v17;
        v36[0xf] = v27[0xf] & v18;
        *(unsigned __int128 *)v29 = NEON_ext(*(unsigned __int128 *)v36,*(unsigned __int128 *)v36,8,1);
        *(int *)v49 = (unsigned int)v36[1] << 0x10;
        v49._5_11_ = SUB1611(*(unsigned __int128 *)v36,5);
        v49[4] = v36[2];
        v62._7_9_ = SUB169(*(unsigned __int128 *)v36,7);
        v62._0_6_ = SUB166(*(unsigned __int128 *)v49,0);
        v62[6] = v36[3];
        v74._9_7_ = SUB167(*(unsigned __int128 *)v36,9);
        *(unsigned long *)v74 = SUB168(*(unsigned __int128 *)v62,0);
        v74[8] = v36[4];
        v91._11_5_ = SUB165(*(unsigned __int128 *)v36,0xb);
        v91._0_10_ = SUB1610(*(unsigned __int128 *)v74,0);
        v91[10] = v36[5];
        v103._13_3_ = SUB163(*(unsigned __int128 *)v36,0xd);
        v103._0_12_ = SUB1612(*(unsigned __int128 *)v91,0);
        v103[0xc] = v36[6];
        v115._0_14_ = SUB1614(*(unsigned __int128 *)v103,0);
        v115[0xe] = v36[7];
        v115[0xf] = v36[0xf];
        v37._2_14_ = SUB1614(*(unsigned __int128 *)v115,2);
        *(short *)v37 = CONCAT11(SUB161(*(unsigned __int128 *)v29,0),v28);
        v50._4_12_ = SUB1612(*(unsigned __int128 *)v115,4);
        *(unsigned int *)v50 = CONCAT13(SUB161(*(unsigned __int128 *)v29,1),SUB163(*(unsigned __int128 *)v37,0));
        v61._6_10_ = SUB1610(*(unsigned __int128 *)v115,6);
        v61._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v29,2),SUB165(*(unsigned __int128 *)v50,0));
        *(unsigned long *)&v73[8] = SUB168(*(unsigned __int128 *)v115,8);
        *(unsigned long *)v73 = CONCAT17(SUB161(*(unsigned __int128 *)v29,3),SUB167(*(unsigned __int128 *)v61,0));
        v85._10_6_ = SUB166(*(unsigned __int128 *)v115,10);
        v85._0_9_ = SUB169(*(unsigned __int128 *)v73,0);
        v85[9] = SUB161(*(unsigned __int128 *)v29,4);
        *(unsigned int *)&v97[0xc] = SUB164(*(unsigned __int128 *)v115,0xc);
        v97._0_11_ = SUB1611(*(unsigned __int128 *)v85,0);
        v97[0xb] = SUB161(*(unsigned __int128 *)v29,5);
        *(unsigned short *)&v109[0xe] = SUB162(*(unsigned __int128 *)v115,0xe);
        v109._0_13_ = SUB1613(*(unsigned __int128 *)v97,0);
        v109[0xd] = SUB161(*(unsigned __int128 *)v29,6);
        v121._0_15_ = SUB1615(*(unsigned __int128 *)v109,0);
        v121[0xf] = SUB161(*(unsigned __int128 *)v29,7);
        v24 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&v19,v23,(unsigned short)(*(short *)v37 + (short)((unsigned int)*(unsigned int *)v50 >> 0x10) + (short)((undefined6)v61._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v73 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v29,4),v36[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,5),v36[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,6),v36[6]) + SUB162(*(unsigned __int128 *)v121,0xe)),0);
      }
      else {
        v24 = 0;
      }
    } while ((v23 + 0x2bU < a3) && (v23 = v23 + 0x10, !(v24 & 1)));
  }
  v1 = &((char *)a2)[a3 - 0x1b];
  v34[0] = -(*v1 == 'd') & -(v1[0xb] == 'n');
  v34[1] = -(v1[1] == 'd') & -(v1[0xc] == 'n');
  v34[2] = -(v1[2] == 'd') & -(v1[0xd] == 'n');
  v34[3] = -(v1[3] == 'd') & -(v1[0xe] == 'n');
  v34[4] = -(v1[4] == 'd') & -(v1[0xf] == 'n');
  v34[5] = -(v1[5] == 'd') & -(v1[0x10] == 'n');
  v34[6] = -(v1[6] == 'd') & -(v1[0x11] == 'n');
  v34[7] = -(v1[7] == 'd') & -(v1[0x12] == 'n');
  v34[8] = -(v1[8] == 'd') & -(v1[0x13] == 'n');
  v34[9] = -(v1[9] == 'd') & -(v1[0x14] == 'n');
  v34[10] = -(v1[10] == 'd') & -(v1[0x15] == 'n');
  v34[0xb] = -(v1[0xb] == 'd') & -(v1[0x16] == 'n');
  v34[0xc] = -(v1[0xc] == 'd') & -(v1[0x17] == 'n');
  v34[0xd] = -(v1[0xd] == 'd') & -(v1[0x18] == 'n');
  v34[0xe] = -(v1[0xe] == 'd') & -(v1[0x19] == 'n');
  v34[0xf] = -(v1[0xf] == 'd') & -(v1[0x1a] == 'n');
  v129._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x1a] == 'n'),CONCAT17(-(v1[0x19] == 'n'),CONCAT16(-(v1[0x18] == 'n'),CONCAT15(-(v1[0x17] == 'n'),CONCAT14(-(v1[0x16] == 'n'),CONCAT13(-(v1[0x15] == 'n'),CONCAT12(-(v1[0x14] == 'n'),CONCAT11(-(v1[0x13] == 'n'),-(v1[0x12] == 'n')))))))))) << 0x38,1);
  v129[0] = NEON_umaxv(*(unsigned __int128 *)v34,1);
  if (SUB164(*(unsigned __int128 *)v129,0) & 1) { // branch-flip
    v35 = v34[0] & dat_10774e810;
    v47[1] = v34[1] & dat_10774e811;
    v47[2] = v34[2] & dat_10774e812;
    v47[3] = v34[3] & dat_10774e813;
    v47[4] = v34[4] & dat_10774e814;
    v47[5] = v34[5] & dat_10774e815;
    v47[6] = v34[6] & dat_10774e816;
    v47[7] = v34[7] & dat_10774e817;
    v47[8] = v34[8] & dat_10774e818;
    v47[9] = v34[9] & dat_10774e819;
    v47[10] = v34[10] & dat_10774e81a;
    v47[0xb] = v34[0xb] & dat_10774e81b;
    v47[0xc] = v34[0xc] & dat_10774e81c;
    v47[0xd] = v34[0xd] & dat_10774e81d;
    v47[0xe] = v34[0xe] & dat_10774e81e;
    v47[0xf] = v34[0xf] & dat_10774e81f;
    *(unsigned __int128 *)v29 = NEON_ext(*(unsigned __int128 *)v47,*(unsigned __int128 *)v47,8,1);
    *(int *)v59 = (unsigned int)v47[1] << 0x10;
    v59._5_11_ = SUB1611(*(unsigned __int128 *)v47,5);
    v59[4] = v47[2];
    v72._7_9_ = SUB169(*(unsigned __int128 *)v47,7);
    v72._0_6_ = SUB166(*(unsigned __int128 *)v59,0);
    v72[6] = v47[3];
    v84._9_7_ = SUB167(*(unsigned __int128 *)v47,9);
    *(unsigned long *)v84 = SUB168(*(unsigned __int128 *)v72,0);
    v84[8] = v47[4];
    v96._11_5_ = SUB165(*(unsigned __int128 *)v47,0xb);
    v96._0_10_ = SUB1610(*(unsigned __int128 *)v84,0);
    v96[10] = v47[5];
    v108._13_3_ = SUB163(*(unsigned __int128 *)v47,0xd);
    v108._0_12_ = SUB1612(*(unsigned __int128 *)v96,0);
    v108[0xc] = v47[6];
    v120._0_14_ = SUB1614(*(unsigned __int128 *)v108,0);
    v120[0xe] = v47[7];
    v120[0xf] = v47[0xf];
    v48._2_14_ = SUB1614(*(unsigned __int128 *)v120,2);
    *(short *)v48 = CONCAT11(SUB161(*(unsigned __int128 *)v29,0),v35);
    v60._4_12_ = SUB1612(*(unsigned __int128 *)v120,4);
    *(unsigned int *)v60 = CONCAT13(SUB161(*(unsigned __int128 *)v29,1),SUB163(*(unsigned __int128 *)v48,0));
    v71._6_10_ = SUB1610(*(unsigned __int128 *)v120,6);
    v71._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v29,2),SUB165(*(unsigned __int128 *)v60,0));
    *(unsigned long *)&v83[8] = SUB168(*(unsigned __int128 *)v120,8);
    *(unsigned long *)v83 = CONCAT17(SUB161(*(unsigned __int128 *)v29,3),SUB167(*(unsigned __int128 *)v71,0));
    v90._10_6_ = SUB166(*(unsigned __int128 *)v120,10);
    v90._0_9_ = SUB169(*(unsigned __int128 *)v83,0);
    v90[9] = SUB161(*(unsigned __int128 *)v29,4);
    *(unsigned int *)&v102[0xc] = SUB164(*(unsigned __int128 *)v120,0xc);
    v102._0_11_ = SUB1611(*(unsigned __int128 *)v90,0);
    v102[0xb] = SUB161(*(unsigned __int128 *)v29,5);
    *(unsigned short *)&v114[0xe] = SUB162(*(unsigned __int128 *)v120,0xe);
    v114._0_13_ = SUB1613(*(unsigned __int128 *)v102,0);
    v114[0xd] = SUB161(*(unsigned __int128 *)v29,6);
    v126._0_15_ = SUB1615(*(unsigned __int128 *)v114,0);
    v126[0xf] = SUB161(*(unsigned __int128 *)v29,7);
    if (!(((unsigned int)v24 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CswNYa5su7Pa_12agent_skills(&v19,a3 - 0x1b,(unsigned short)(*(short *)v48 + (short)((unsigned int)*(unsigned int *)v60 >> 0x10) + (short)((undefined6)v71._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v83 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v29,4),v47[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,5),v47[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v29,6),v47[6]) + SUB162(*(unsigned __int128 *)v126,0xe)),v24)) & 1)) goto label_10542f220;
  }
  else if (!(v24 & 1)) {
label_10542f220:
    *(unsigned __int128 *)v29 = a1[1];
    *(char (*)[16])a0->field_0x28 = *a1;
    *(char (*)[16])a0->field_0x38 = *(unsigned __int128 *)v29;
    a0->field_0x0 = 0;
    if (v26 != 2)
      return;
    goto label_10542f564;
  }
label_10542f544:
  *(unsigned __int128 *)v29 = a1[1];
  *(char (*)[16])a0->field_0x8 = *a1;
  *(char (*)[16])a0->field_0x18 = *(unsigned __int128 *)v29;
  a0->field_0x0 = 3;
  if (v26 != 2)
    return;
label_10542f564:
  if (!v202)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v203,v202,1);
  return;
}
