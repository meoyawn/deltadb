// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::ModelError>::new
// Address: 0x1035661e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(unsigned long *a0,char (*a1)[16]) // return-dupe
{
  unsigned char *v1; // x8
  unsigned char v2; // b1 | b4 | ram 0x10774e810 | stack - 0x1f0 | w9
  unsigned int v3; // w13
  char v4 [16]; // d0 | d1 | q0 | stack - 0x130 | stack - 0x1c0 | stack - 0xa0
  char v5 [16]; // d0 | d1 | q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x88 | stack - 0x90
  char v6 [16]; // d1 | q1 | stack - 0x15f | stack - 0x160 | stack - 0xd0
  char v7 [16]; // d1 | q1 | ram 0x1096ec298 | stack - 0x100 | stack - 0x1f0 | stack - 0x78 | stack - 0xd8 | stack - 0xe0 | stack - 0xf7 | stack - 0xf8 | x14 | x22 | x25 | x28 | x8
  char v8 [16]; // q6 | stack - 0x200 | stack - 0xd8
  char v9 [16]; // stack - 0xd8
  char v10 [16]; // q1 | q5 | stack - 0x1f0 | stack - 0xd8 | tmpq2
  unsigned char v11; // h1 | h4 | ram 0x10774e811 | stack - 0x1ef
  unsigned char v12; // ram 0x10774e812 | s1 | s4 | stack - 0x1ee
  unsigned char v13; // ram 0x10774e813 | s1 | s4 | stack - 0x1ed
  unsigned char v14; // d1 | d4 | ram 0x10774e814 | stack - 0x1ec
  unsigned char v15; // d1 | d4 | ram 0x10774e815 | stack - 0x1eb
  unsigned char v16; // d1 | d4 | ram 0x10774e816 | stack - 0x1ea
  unsigned char v17; // d1 | d4 | ram 0x10774e817 | stack - 0x1e9
  unsigned char v18; // q1 | q4 | ram 0x10774e818 | stack - 0x1e8
  unsigned char v19; // q1 | q4 | ram 0x10774e819 | stack - 0x1e7
  unsigned char v20; // q1 | q4 | ram 0x10774e81a | stack - 0x1e6
  unsigned char v21; // q1 | q4 | ram 0x10774e81b | stack - 0x1e5
  unsigned char v22; // q1 | q4 | ram 0x10774e81c | stack - 0x1e4
  unsigned char v23; // q1 | q4 | ram 0x10774e81d | stack - 0x1e3
  unsigned char v24; // q1 | q4 | ram 0x10774e81e | stack - 0x1e2
  unsigned char v25; // q1 | q4 | ram 0x10774e81f | stack - 0x1e1
  char v26 [8]; // stack - 0xf0 | x20
  unsigned char *v27; // stack - 0xe8 | stack - 0xf0 | x12 | x21
  char v28 [16]; // q0 | ram 0x107eb1718 | stack - 0x178 | stack - 0x180 | stack - 0xf0 | w8 | x0 | x1 | x22 | x8
  char v29 [8]; // d0 | q0 | ram 0x1096ec288 | stack - 0x180 | stack - 0xf0 | w8 | x0 | x20 | x8
  char v30 [9]; // stack - 0x69
  unsigned char v31 [23]; // stack - 0x78 | stack - 0x80 | w8 | x28
  char v32 [16]; // d0 | q0 | stack - 0x150 | stack - 0xc0
  unsigned char *v33; // d0 | d1 | stack - 0x170 | stack - 0xe0 | x0 | x1 | x8
  long *v34; // q1 | stack - 0x158 | x1 | x8
  long *v35; // q0 | q1 | stack - 0x128 | stack - 0x98 | x8
  unsigned char *v36; // q0 | stack - 0x108 | stack - 0x200 | stack - 0xe8 | stack - 0xf0 | x0 | x10 | x12 | x21 | x22 | x26
  unsigned long v37; // d0 | d1 | stack - 0x130 | stack - 0xa0 | w8
  int v38; // w0
  long *v39; // x0 | x23
  long v40; // tmp_ldxn | x0 | x25 | x8 | x9
  char (*v41)[16]; // x0 | x23
  unsigned int v42; // w8
  unsigned long v43; // x10 | x8 | x9
  unsigned long v44; // x8
  unsigned char *v45; // d1 | stack - 0x170 | stack - 0xe8 | stack - 0xf0 | x0 | x1 | x12 | x21 | x24 | x25 | x8 | x9
  unsigned char *v46; // d1 | q1 | stack - 0x110 | stack - 0x168 | stack - 0x170 | x0 | x11 | x22 | x24 | x25 | x27 | x8 | x9
  unsigned char *v47; // stack - 0xe8 | x0 | x22
  unsigned char *v48; // x24 | x25
  unsigned char *v49; // stack - 0x108 | stack - 0x200 | stack - 0xe8 | x26
  unsigned char *v50; // stack - 0x110 | x27
  undefined8 v51; // stack - 0x100 | stack - 0x78 | x28
  char v52 [16]; // b0 | d0 | h0 | q0 | s0
  unsigned char v53; // b0 | tmps1
  char v54 [16]; // b0 | d0 | h0 | q0 | s0
  char v55 [16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  unsigned char v56; // b0 | tmps1
  unsigned char v57; // b0 | tmps1
  unsigned char v58; // b0 | tmps1
  unsigned char v59; // b0 | tmps1
  unsigned char v60; // b0 | tmps1
  char v61 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v62 [16]; // h0 | q0
  char v63 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v64 [16]; // h0 | q0
  short v65; // h0 | w2
  char v66 [16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x220 | tmpd1 | tmpq1 | tmps1
  char v67 [16]; // h0 | q0
  char v68 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v69 [16]; // h0 | q0
  char v70 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v71 [16]; // h0 | q0
  char v72 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v73 [16]; // h0 | q0
  char v74 [16]; // d0 | q0 | s0 | tmps1
  char v75 [16]; // q0 | s0
  char v76 [16]; // d0 | q0 | s0 | tmps1
  char v77 [16]; // q0 | s0
  char v78 [16]; // d0 | q0 | s0 | tmps1
  char v79 [16]; // q0 | s0
  char v80 [16]; // d0 | q0 | s0 | tmps1
  char v81 [16]; // q0 | s0
  char v82 [16]; // d0 | q0 | s0 | tmps1
  char v83 [16]; // q0 | s0
  char v84 [16]; // d0 | q0 | s0 | tmps1
  char v85 [16]; // q0 | s0
  char v86 [16]; // d0 | q0
  char v87 [16]; // d0 | q0 | s0 | tmps1
  char v88 [16]; // d0 | q0
  char v89 [16]; // d0 | q0 | s0 | tmps1
  char v90 [16]; // d0 | q0
  char v91 [16]; // d0 | q0 | s0 | tmps1
  char v92 [16]; // d0 | q0
  char v93 [16]; // d0 | q0 | s0 | tmps1
  char v94 [16]; // d0 | q0
  char v95 [16]; // d0 | q0 | s0 | tmps1
  char v96 [16]; // d0 | q0
  char v97 [16]; // d0 | q0 | s0 | tmps1
  char v98 [16]; // d0 | q0
  char v99 [16]; // d0 | q0 | tmpd1
  char v100 [16]; // d0 | q0
  char v101 [16]; // d0 | q0 | tmpd1
  char v102 [16]; // d0 | q0
  char v103 [16]; // d0 | q0 | tmpd1
  char v104 [16]; // d0 | q0
  char v105 [16]; // d0 | q0 | tmpd1
  char v106 [16]; // d0 | q0
  char v107 [16]; // d0 | q0 | tmpd1
  char v108 [16]; // d0 | q0
  char v109 [16]; // d0 | q0 | tmpd1
  char v110 [16]; // q0 | tmpd2
  char v111 [16]; // q0 | tmpd2
  char v112 [16]; // q0 | tmpd2
  char v113 [16]; // q0 | tmpd2
  char v114 [16]; // q0 | tmpd2
  char v115 [16]; // q0 | tmpd2
  char v116 [16]; // d0 | q0 | tmpd1
  char v117 [16]; // d0 | q0 | tmpd1
  char v118 [16]; // d0 | q0 | tmpd1
  char v119 [16]; // d0 | q0 | tmpd1
  char v120 [16]; // d0 | q0 | tmpd1
  char v121 [16]; // d0 | q0 | tmpd1
  char v122 [16]; // q0 | tmpd2
  char v123 [16]; // q0 | tmpd2
  char v124 [16]; // q0 | tmpd2
  char v125 [16]; // q0 | tmpd2
  char v126 [16]; // q0 | tmpd2
  char v127 [16]; // q0 | tmpd2
  char v128 [16]; // d0 | q0 | tmpd1
  char v129 [16]; // d0 | q0 | tmpd1
  char v130 [16]; // d0 | q0 | tmpd1
  char v131 [16]; // d0 | q0 | tmpd1
  char v132 [16]; // d0 | q0 | tmpd1
  char v133 [16]; // d0 | q0 | tmpd1
  char v134 [16]; // q0 | tmpd2
  char v135 [16]; // q0 | tmpd2
  char v136 [16]; // q0 | tmpd2
  char v137 [16]; // q0 | tmpd2
  char v138 [16]; // q0 | tmpd2
  char v139 [16]; // q0 | tmpd2
  char v140 [16]; // d0 | q0 | tmpd1
  char v141 [16]; // d0 | q0 | tmpd1
  char v142 [16]; // d0 | q0 | tmpd1
  char v143 [16]; // d0 | q0 | tmpd1
  char v144 [16]; // d0 | q0 | tmpd1
  char v145 [16]; // d0 | q0 | tmpd1
  char v146 [16]; // q0 | tmpd2
  char v147 [16]; // q0 | tmpd2
  char v148 [16]; // q0 | tmpd2
  char v149 [16]; // q0 | tmpd2
  char v150 [16]; // q0 | tmpd2
  char v151 [16]; // q0 | tmpd2
  undefined8 v152; // d0 | q0 | stack - 0xe0 | x25
  unsigned long v153; // d1 | q0
  char v154 [16]; // b1 | q1
  char v155 [16]; // b1 | q1
  char v156 [16]; // b1 | q1
  unsigned long v157; // q1
  unsigned char v158; // b16 | stack - 0x230
  unsigned char v159; // h16 | stack - 0x22f
  unsigned char v160; // s16 | stack - 0x22e
  unsigned char v161; // s16 | stack - 0x22d
  unsigned char v162; // d16 | stack - 0x22c
  unsigned char v163; // d16 | stack - 0x22b
  unsigned char v164; // d16 | stack - 0x22a
  unsigned char v165; // d16 | stack - 0x229
  unsigned char v166; // q16 | stack - 0x228
  unsigned char v167; // q16 | stack - 0x227
  unsigned char v168; // q16 | stack - 0x226
  unsigned char v169; // q16 | stack - 0x225
  unsigned char v170; // q16 | stack - 0x224
  unsigned char v171; // q16 | stack - 0x223
  unsigned char v172; // q16 | stack - 0x222
  unsigned char v173; // q16 | stack - 0x221
  unsigned char v174; // b17 | stack - 0x240
  unsigned char v175; // h17 | stack - 0x23f
  unsigned char v176; // s17 | stack - 0x23e
  unsigned char v177; // s17 | stack - 0x23d
  unsigned char v178; // d17 | stack - 0x23c
  unsigned char v179; // d17 | stack - 0x23b
  unsigned char v180; // d17 | stack - 0x23a
  unsigned char v181; // d17 | stack - 0x239
  unsigned char v182; // q17 | stack - 0x238
  unsigned char v183; // q17 | stack - 0x237
  unsigned char v184; // q17 | stack - 0x236
  unsigned char v185; // q17 | stack - 0x235
  unsigned char v186; // q17 | stack - 0x234
  unsigned char v187; // q17 | stack - 0x233
  unsigned char v188; // q17 | stack - 0x232
  unsigned char v189; // q17 | stack - 0x231
  unsigned char v190; // b18 | stack - 0x250
  unsigned char v191; // h18 | stack - 0x24f
  unsigned char v192; // s18 | stack - 0x24e
  unsigned char v193; // s18 | stack - 0x24d
  unsigned char v194; // d18 | stack - 0x24c
  unsigned char v195; // d18 | stack - 0x24b
  unsigned char v196; // d18 | stack - 0x24a
  unsigned char v197; // d18 | stack - 0x249
  unsigned char v198; // q18 | stack - 0x248
  unsigned char v199; // q18 | stack - 0x247
  unsigned char v200; // q18 | stack - 0x246
  unsigned char v201; // q18 | stack - 0x245
  unsigned char v202; // q18 | stack - 0x244
  unsigned char v203; // q18 | stack - 0x243
  unsigned char v204; // q18 | stack - 0x242
  unsigned char v205; // q18 | stack - 0x241
  char v206 [16]; // q6 | stack - 0x1f8 | stack - 0x200
  char v207 [16]; // b1 | b4 | d1 | d4 | h1 | h4 | q1 | q4 | q5 | ram 0x10774e810 | ram 0x10774e811 | ram 0x10774e812 | ram 0x10774e813 | ram 0x10774e814 | ram 0x10774e815 | ram 0x10774e816 | ram 0x10774e817 | ram 0x10774e818 | ram 0x10774e819 | ram 0x10774e81a | ram 0x10774e81b | ram 0x10774e81c | ram 0x10774e81d | ram 0x10774e81e | ram 0x10774e81f | s1 | s4 | stack - 0x1e1 | stack - 0x1e2 | stack - 0x1e3 | stack - 0x1e4 | stack - 0x1e5 | stack - 0x1e6 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x1e9 | stack - 0x1ea | stack - 0x1eb | stack - 0x1ec | stack - 0x1ed | stack - 0x1ee | stack - 0x1ef | stack - 0x1f0 | stack - 0xe0 | x14 | x8
  unsigned long v208; // d0 | stack - 0x150 | stack - 0x1e0
  unsigned long v209; // q0 | stack - 0x148 | stack - 0x1d8
  unsigned long v210; // d0 | d1 | stack - 0x140 | stack - 0x1d0 | stack - 0xb0
  unsigned long v211; // q0 | q1 | stack - 0x138 | stack - 0x1c8 | stack - 0xa8
  unsigned long v212; // d0 | d1 | stack - 0x130 | stack - 0x1c0 | stack - 0xa0
  long *v213; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0x98
  unsigned long v214; // d0 | d1 | stack - 0x120 | stack - 0x1b0 | stack - 0x90
  unsigned long v215; // q0 | q1 | stack - 0x118 | stack - 0x1a8 | stack - 0x88
  unsigned char *v216; // d0 | d1 | stack - 0x170 | stack - 0x1a0 | stack - 0xe0
  unsigned char *v217; // q0 | q1 | stack - 0x168 | stack - 0x198 | stack - 0xd8 | stack - 0xe8
  unsigned long v218; // d1 | stack - 0x190 | stack - 0xe0
  long *v219; // q1 | stack - 0x158 | stack - 0x188
  unsigned char *v220; // q0 | q1 | stack - 0x168 | stack - 0xd8 | x0
  unsigned char v221; // stack - 0x160 | w8
  undefined7 v222; // stack - 0x15f
  unsigned long v223; // d0 | d1 | stack - 0x140 | stack - 0xb0
  unsigned long v224; // q0 | q1 | stack - 0x138 | stack - 0xa8
  unsigned long v225; // d0 | d1 | stack - 0x120 | stack - 0x90
  unsigned long v226; // q0 | q1 | stack - 0x118 | stack - 0x88
  unsigned char *v227; // stack - 0x110 | x27
  unsigned char *v228; // stack - 0x108 | stack - 0x200 | stack - 0xe8 | x26
  char v229; // stack - 0xf8
  undefined7 v230; // stack - 0xf7
  char v231 [16]; // d0 | q0 | stack - 0x150 | stack - 0xc0
  unsigned long v232; // d0 | stack - 0x140 | stack - 0xb0
  unsigned long v233; // q0 | stack - 0x138 | stack - 0xa8
  unsigned long v234; // d1 | stack - 0x130 | stack - 0xa0
  long *v235; // q1 | stack - 0x128 | stack - 0x98
  unsigned long v236; // d0 | stack - 0x120 | stack - 0x90
  unsigned long v237; // q0 | stack - 0x118 | stack - 0x88
  
  if (*(long *)*a1 != 0x19) goto label_1035662a4;
  v39 = *(long **)&(*a1)[8];
  memcpy(&v28,&dat_107eb1718,0x10);
  v40 = (**(void **)(*v39 + 0x20))(v39,v28);
  if (v40) { // branch-flip
    *(unsigned __int128 *)v29 = ZEXT816(1) << 0x40;
    *(unsigned long *)&v8[8] = 0;
    *(unsigned long *)v8 = *(unsigned long *)&v7[8];
    *(unsigned __int128 *)v7 = *(unsigned __int128 *)v8 << 0x40;
    v33 = (unsigned char *)0x60000020;
    *(unsigned long *)&v28[8] = 0x1096ec3a0;
    *(unsigned long *)v28 = (unsigned long)v29;
    v38 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v40 + 0x18,v28);
  }
  else {
    *(unsigned __int128 *)v29 = ZEXT816(1) << 0x40;
    *(unsigned long *)&v10[8] = 0;
    *(unsigned long *)v10 = *(unsigned long *)&v7[8];
    *(unsigned __int128 *)v7 = *(unsigned __int128 *)v10 << 0x40;
    v33 = (unsigned char *)0x60000020;
    *(unsigned long *)&v28[8] = 0x1096ec3a0;
    *(unsigned long *)v28 = (unsigned long)v29;
    v38 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&(*a1)[8],v28);
  }
  while (v38) {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorOutputOther",0x37,v30,0x1096ec2f0,0x1096ec3d0);
label_1035662a4:
    *(unsigned __int128 *)v29 = ZEXT816(1) << 0x40;
    *(unsigned long *)&v9[8] = 0;
    *(unsigned long *)v9 = *(unsigned long *)&v7[8];
    *(unsigned __int128 *)v7 = *(unsigned __int128 *)v9 << 0x40;
    v33 = (unsigned char *)0x60000020;
    *(unsigned long *)&v28[8] = 0x1096ec3a0;
    *(unsigned long *)v28 = (unsigned long)v29;
    v38 = __RNvXsy_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,v28);
  }
  v26 = *(unsigned long *)v29;
  v27 = v36;
  v47 = (unsigned char *)*(unsigned long *)v7;
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v36,*(unsigned long *)v7,0x107eb0e0f,0xf);
  v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
  if (*(unsigned long *)v29 == 1) {
    v40 = (long)v47 - *(unsigned long *)v7;
    v48 = &v27[*(unsigned long *)v7];
    __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v48,v40,0x107eb0e1e,2);
    v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
    if ((*(unsigned int *)v29 & 1) && (v36)) {
      v46 = v48;
      if (v36 != (unsigned char *)0x1) { // branch-flip
        if (*v48 == 0x2b)
          v46 = &v48[1];
        v43 = (long)v36 - (unsigned long)(*v48 == 0x2b);
      }
      else {
        v2 = *v48;
        v42 = 0xff;
        if ((v2 == 0x2b) || (v2 == 0x2d)) goto label_103566600;
        v43 = v2 != 0x2b;
        if (v2 == 0x2b)
          v46 = &v48[1];
      }
      if (0x11 <= v43) {
        v50 = NULL;
        do {
          if (!v43) goto label_1035663c4;
          if (SUB168(ZEXT816(v50) * ZEXT816(10),8)) goto label_1035665fc;
          v45 = &v46[1];
          v44 = (long)v50 * 10;
          v3 = (unsigned int)*v46 - 0x30;
          v50 = (unsigned char *)(v44 + v3);
          v42 = 0xff;
          if (v3 > 9) goto label_103566600;
          v43 -= 1;
          v46 = v45;
        } while (!CARRY8(v44,(unsigned long)v3));
        goto label_103566600;
      }
      v50 = NULL;
      while (v43) {
        v45 = &v46[1];
        if (9 < (unsigned int)*v46 - 0x30) goto label_1035665fc;
        v50 = (unsigned char *)((long)v50 * 10 + (unsigned long)((unsigned int)*v46 - 0x30));
        v43 -= 1;
        v46 = v45;
      }
label_1035663c4:
      *(unsigned long *)v207 = *(unsigned long *)v7;
      __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,&v48[*(unsigned long *)v7],v40 - *(unsigned long *)v7,0x107eb0e20,0x13);
      v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
      if (*(unsigned long *)v29 == 1) {
        v49 = v36;
        __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v27,v47,0x107eb0e33,0x26);
        v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
        if (*(unsigned long *)v29 == 1) {
          v46 = &v27[*(unsigned long *)v7];
          __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v46,(long)v47 - *(unsigned long *)v7,0x107eb0e59,0x1f);
          v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
          if ((*(unsigned int *)v29 & 1) && (v36)) {
            if (v36 != (unsigned char *)0x1) // branch-flip
              v2 = *v46;
            else {
              v2 = *v46;
              v42 = 0xff;
              if (v2 == 0x2b) goto label_103566600;
              *(unsigned long *)v206 = (unsigned long)v49;
              if (v2 == 0x2d) goto label_103566600;
            }
            *(unsigned long *)v206 = (unsigned long)v49;
            if (v2 == 0x2b)
              v46 = &v46[1];
            v43 = (long)v36 - (unsigned long)(v2 == 0x2b);
            if (0x11 <= v43) {
              v49 = NULL;
              do {
                if (!v43) goto label_10356657c;
                if (SUB168(ZEXT816(v49) * ZEXT816(10),8)) goto label_1035665fc;
                v45 = &v46[1];
                v44 = (long)v49 * 10;
                v3 = (unsigned int)*v46 - 0x30;
                v49 = (unsigned char *)(v44 + v3);
                v42 = 0xff;
                if (v3 > 9) goto label_103566600;
                v43 -= 1;
                v46 = v45;
              } while (!CARRY8(v44,(unsigned long)v3));
              goto label_103566600;
            }
            v49 = NULL;
            while (v43) {
              v45 = &v46[1];
              if (9 < (unsigned int)*v46 - 0x30) goto label_1035665fc;
              v49 = (unsigned char *)((long)v49 * 10 + (unsigned long)((unsigned int)*v46 - 0x30));
              v43 -= 1;
              v46 = v45;
            }
label_10356657c:
            __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v27,v47,0x107eb0e59,0x1f);
            v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
            if (*(unsigned long *)v29 == 1) {
              v152 = *(unsigned long *)v7;
              __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,&v27[*(unsigned long *)v7],(long)v47 - *(unsigned long *)v7,0x107eb0e78,9);
              v41 = (char (*)[16])__RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28);
              if (*(unsigned int *)v29 & 1) {
                v41 = (char (*)[16])v31;
                __RNvMsv_NtCs8Mbv00yxnRz_4core3numj16from_ascii_radix(v41,&v27[v152],v36);
                if (!(v31[0] & 1)) goto label_103566f30;
              }
            }
          }
        }
      }
    }
  }
label_1035665fc:
  v42 = 0xff;
label_103566600:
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
  v223 = *(unsigned long *)a1[4];
  v224 = *(unsigned long *)&a1[4][8];
  v37 = *(unsigned long *)a1[5];
  v35 = *(long **)&a1[5][8];
  v225 = *(unsigned long *)a1[6];
  v226 = *(unsigned long *)&a1[6][8];
  *(unsigned __int128 *)v28 = *a1;
  v33 = *(unsigned char **)a1[1];
  v220 = *(unsigned char **)&a1[1][8];
  v34 = *(long **)&a1[2][8];
  *(unsigned __int128 *)v32 = a1[3];
  v222 = (undefined7)((unsigned long)*(unsigned long *)a1[2] >> 8);
  v221 = (unsigned char)*(unsigned long *)a1[2];
  v229 = (char)v42;
  v227 = v50;
  v228 = v49;
  if (v42 != 0xff) { // branch-flip
    v36 = v49;
    *(unsigned long *)v29 = (char[8])v50;
    v7[8] = v229;
    *(unsigned long *)v7 = v51;
    memcpy(&v7[9],&v230,7);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v41) goto label_103566f24;
    v152 = *(unsigned long *)&a1[4][8];
    v153 = *(unsigned long *)a1[5];
    v157 = *(unsigned long *)&a1[5][8];
    *(unsigned long *)v41[4] = *(unsigned long *)a1[4];
    *(unsigned long *)&v41[4][8] = v152;
    *(unsigned long *)v41[5] = v153;
    *(unsigned long *)&v41[5][8] = v157;
    v152 = *(unsigned long *)&a1[6][8];
    *(unsigned long *)v41[6] = *(unsigned long *)a1[6];
    *(unsigned long *)&v41[6][8] = v152;
    v152 = *(unsigned long *)&(*a1)[8];
    v153 = *(unsigned long *)a1[1];
    v157 = *(unsigned long *)&a1[1][8];
    *(unsigned long *)*v41 = *(unsigned long *)*a1;
    *(unsigned long *)&(*v41)[8] = v152;
    *(unsigned long *)v41[1] = v153;
    *(unsigned long *)&v41[1][8] = v157;
    v157 = *(unsigned long *)&a1[2][8];
    v152 = *(unsigned long *)a1[3];
    v153 = *(unsigned long *)&a1[3][8];
    *(unsigned long *)v41[2] = *(unsigned long *)a1[2];
    *(unsigned long *)&v41[2][8] = v157;
    *(unsigned long *)v41[3] = v152;
    *(unsigned long *)&v41[3][8] = v153;
    v216 = (unsigned char *)*(unsigned long *)v29;
    v217 = v36;
    v218 = *(unsigned long *)v7;
    v219 = (long *)*(unsigned long *)&v7[8];
    v47 = (unsigned char *)0x1a;
  }
  else {
    if (v47 < (unsigned char *)0x19) {
      if ((v47 == (unsigned char *)0x18) && ((*(long *)v27 == 0x20747865746e6f43 && *(long *)&v27[8] == 0x6520776f646e6977) && *(long *)&v27[0x10] == 0x3a64656465656378)) goto label_1035668b0;
label_103566748:
      if (*(unsigned long *)v28 != 0x15) { // branch-flip
        v40 = *(unsigned long *)v28 - 0xf;
        if (*(unsigned long *)v28 <= 0xe)
          v40 = 2;
      }
      else {
        v41 = (char (*)[16])__RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment(&v32[8]);
        if ((unsigned long)v41 & 1) {
          v47 = (unsigned char *)0x1e;
          goto label_1035668b4;
        }
        v40 = *(unsigned long *)v28 - 0xf;
        if (*(unsigned long *)v28 <= 0xe)
          v40 = 2;
      }
      if (v40 != 2) { // branch-flip
        if (v40 == 6) {
          __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v29,&v32[8]);
          v47 = (unsigned char *)__RINvYNtCs6SvTSpOxgPN_6anyhow5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvBw_3any5checkRDNtNtBE_5error5ErrorEL_NCNvCsdNV5Aq88hmr_5agent20sign_in_was_rejected0E0INtNtNtBE_3ops12control_flow11ControlFlowuEEB2n_(v29);
          v46 = v47;
          if ((*(unsigned long *)v29) && (*(unsigned long *)v7))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v29,*(unsigned long *)v7 << 4,8);
label_1035667ac:
          if ((unsigned long)v46 & 1) {
            *(unsigned long *)&v7[8] = (unsigned long)v220;
            *(unsigned long *)v7 = (unsigned long)v33;
            memcpy(&v6[1],&v222,7);
            v6[0] = v221;
            *(unsigned long *)&v6[8] = (unsigned long)v34;
            memcpy(&v29,&v28,0x10);
            memcpy(&v231,&v32,0x10);
            v232 = v223;
            v233 = v224;
            v234 = v37;
            v235 = v35;
            v236 = v225;
            v237 = v226;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
            if (!v41) goto label_103566f24;
            *(unsigned long *)v41[4] = v232;
            *(unsigned long *)&v41[4][8] = v233;
            *(unsigned long *)v41[5] = v234;
            *(long **)&v41[5][8] = v235;
            *(unsigned long *)v41[6] = v236;
            *(unsigned long *)&v41[6][8] = v237;
            *(char (*)[8])*v41 = *(unsigned long *)v29;
            *(unsigned char **)&(*v41)[8] = v36;
            *(unsigned long *)v41[1] = *(unsigned long *)v7;
            *(unsigned long *)&v41[1][8] = *(unsigned long *)&v7[8];
            v47 = (unsigned char *)0x1f;
            *(unsigned long *)v41[2] = *(unsigned long *)v6;
            *(unsigned long *)&v41[2][8] = *(unsigned long *)&v6[8];
            *(unsigned long *)v41[3] = *(unsigned long *)v231;
            *(unsigned long *)&v41[3][8] = *(unsigned long *)&v231[8];
            goto label_103566e5c;
          }
        }
      }
      else if (*(unsigned long *)v28 == 3) {
        *(unsigned long *)v7 = dat_1096ec298;
        memcpy(&v29,&dat_1096ec288,0x10);
        v46 = (unsigned char *)__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v37,v29);
        goto label_1035667ac;
      }
      v218 = CONCAT71(v222,v221);
      v216 = v33;
      v217 = v220;
      v219 = v34;
      v208 = *(unsigned long *)v32;
      v209 = *(unsigned long *)&v32[8];
      v210 = v223;
      v211 = v224;
      v212 = v37;
      v213 = v35;
      v214 = v225;
      v215 = v226;
      v41 = (char (*)[16])*(unsigned long *)&v28[8];
      v47 = (unsigned char *)*(unsigned long *)v28;
      goto label_103566e5c;
    }
    if (v47 <= (unsigned char *)0x26) {
      v46 = &v47[1];
      v47 = (unsigned char *)0x1b;
      v45 = v27;
      do {
        if ((*(long *)v45 == 0x20747865746e6f43 && *(long *)&v45[8] == 0x6520776f646e6977) && *(long *)&v45[0x10] == 0x3a64656465656378) goto label_1035668b4;
        v45 = &v45[1];
        v46 = &v46[-1];
      } while ((unsigned char *)0x19 <= v46);
      goto label_103566748;
    }
    v36 = v47;
    *(unsigned long *)v29 = (char[8])v27;
    *(unsigned long *)&v7[8] = 0x17;
    *(unsigned long *)v7 = 0x107eb10b0;
    if (0x58 <= v47) { // branch-flip
      v48 = NULL;
      v46 = &v27[0x27];
      do {
        v45 = &v48[(long)v46];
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
        *(unsigned __int128 *)v66 = *(char (*)[16])&v45[-7];
        *(unsigned __int128 *)v10 = *(char (*)[16])&v45[9];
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
        *(unsigned __int128 *)v8 = *(char (*)[16])&v45[0x20];
        v156._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v45[-1] == 0x3a),CONCAT17(-(v45[-2] == 0x3a),CONCAT16(-(v45[-3] == 0x3a),CONCAT15(-(v45[-4] == 0x3a),CONCAT14(-(v45[-5] == 0x3a),CONCAT13(-(v45[-6] == 0x3a),CONCAT12(-(v45[-7] == 0x3a),CONCAT11(-(v45[-8] == 0x3a),-(v45[-9] == 0x3a)))))))))) << 0x38,1);
        v156[0] = NEON_umaxv(*(unsigned __int128 *)v55,1);
        if (SUB164(*(unsigned __int128 *)v156,0) & 1) { // branch-flip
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
          *(unsigned __int128 *)v55 = NEON_ext(*(unsigned __int128 *)v70,*(unsigned __int128 *)v70,8,1);
          *(int *)v82 = (unsigned int)v70[1] << 0x10;
          v82._5_11_ = SUB1611(*(unsigned __int128 *)v70,5);
          v82[4] = v70[2];
          v95._7_9_ = SUB169(*(unsigned __int128 *)v70,7);
          v95._0_6_ = SUB166(*(unsigned __int128 *)v82,0);
          v95[6] = v70[3];
          v107._9_7_ = SUB167(*(unsigned __int128 *)v70,9);
          *(unsigned long *)v107 = SUB168(*(unsigned __int128 *)v95,0);
          v107[8] = v70[4];
          v120._11_5_ = SUB165(*(unsigned __int128 *)v70,0xb);
          v120._0_10_ = SUB1610(*(unsigned __int128 *)v107,0);
          v120[10] = v70[5];
          v132._13_3_ = SUB163(*(unsigned __int128 *)v70,0xd);
          v132._0_12_ = SUB1612(*(unsigned __int128 *)v120,0);
          v132[0xc] = v70[6];
          v144._0_14_ = SUB1614(*(unsigned __int128 *)v132,0);
          v144[0xe] = v70[7];
          v144[0xf] = v70[0xf];
          v71._2_14_ = SUB1614(*(unsigned __int128 *)v144,2);
          *(short *)v71 = CONCAT11(SUB161(*(unsigned __int128 *)v55,0),v59);
          v83._4_12_ = SUB1612(*(unsigned __int128 *)v144,4);
          *(unsigned int *)v83 = CONCAT13(SUB161(*(unsigned __int128 *)v55,1),SUB163(*(unsigned __int128 *)v71,0));
          v94._6_10_ = SUB1610(*(unsigned __int128 *)v144,6);
          v94._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v55,2),SUB165(*(unsigned __int128 *)v83,0));
          *(unsigned long *)&v106[8] = SUB168(*(unsigned __int128 *)v144,8);
          *(unsigned long *)v106 = CONCAT17(SUB161(*(unsigned __int128 *)v55,3),SUB167(*(unsigned __int128 *)v94,0));
          v114._10_6_ = SUB166(*(unsigned __int128 *)v144,10);
          v114._0_9_ = SUB169(*(unsigned __int128 *)v106,0);
          v114[9] = SUB161(*(unsigned __int128 *)v55,4);
          *(unsigned int *)&v126[0xc] = SUB164(*(unsigned __int128 *)v144,0xc);
          v126._0_11_ = SUB1611(*(unsigned __int128 *)v114,0);
          v126[0xb] = SUB161(*(unsigned __int128 *)v55,5);
          *(unsigned short *)&v138[0xe] = SUB162(*(unsigned __int128 *)v144,0xe);
          v138._0_13_ = SUB1613(*(unsigned __int128 *)v126,0);
          v138[0xd] = SUB161(*(unsigned __int128 *)v55,6);
          v150._0_15_ = SUB1615(*(unsigned __int128 *)v138,0);
          v150[0xf] = SUB161(*(unsigned __int128 *)v55,7);
          v41 = (char (*)[16])__RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,v48,(unsigned short)(*(short *)v71 + (short)((unsigned int)*(unsigned int *)v83 >> 0x10) + (short)((undefined6)v94._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v106 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v55,4),v70[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v55,5),v70[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v55,6),v70[6]) + SUB162(*(unsigned __int128 *)v150,0xe)),0);
          a1 = v41;
          memcpy(&v206,&v8,0x10);
          memcpy(&v207,&v10,0x10);
        }
        else {
          a1 = NULL;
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
        *(unsigned __int128 *)v55 = NEON_ext(*(unsigned __int128 *)v63,*(unsigned __int128 *)v63,8,1);
        *(int *)v76 = (unsigned int)v63[1] << 0x10;
        v76._5_11_ = SUB1611(*(unsigned __int128 *)v63,5);
        v76[4] = v63[2];
        v89._7_9_ = SUB169(*(unsigned __int128 *)v63,7);
        v89._0_6_ = SUB166(*(unsigned __int128 *)v76,0);
        v89[6] = v63[3];
        v101._9_7_ = SUB167(*(unsigned __int128 *)v63,9);
        *(unsigned long *)v101 = SUB168(*(unsigned __int128 *)v89,0);
        v101[8] = v63[4];
        v117._11_5_ = SUB165(*(unsigned __int128 *)v63,0xb);
        v117._0_10_ = SUB1610(*(unsigned __int128 *)v101,0);
        v117[10] = v63[5];
        v129._13_3_ = SUB163(*(unsigned __int128 *)v63,0xd);
        v129._0_12_ = SUB1612(*(unsigned __int128 *)v117,0);
        v129[0xc] = v63[6];
        v141._0_14_ = SUB1614(*(unsigned __int128 *)v129,0);
        v141[0xe] = v63[7];
        v141[0xf] = v63[0xf];
        v64._2_14_ = SUB1614(*(unsigned __int128 *)v141,2);
        *(short *)v64 = CONCAT11(SUB161(*(unsigned __int128 *)v55,0),v56);
        v77._4_12_ = SUB1612(*(unsigned __int128 *)v141,4);
        *(unsigned int *)v77 = CONCAT13(SUB161(*(unsigned __int128 *)v55,1),SUB163(*(unsigned __int128 *)v64,0));
        v88._6_10_ = SUB1610(*(unsigned __int128 *)v141,6);
        v88._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v55,2),SUB165(*(unsigned __int128 *)v77,0));
        *(unsigned long *)&v100[8] = SUB168(*(unsigned __int128 *)v141,8);
        *(unsigned long *)v100 = CONCAT17(SUB161(*(unsigned __int128 *)v55,3),SUB167(*(unsigned __int128 *)v88,0));
        v111._10_6_ = SUB166(*(unsigned __int128 *)v141,10);
        v111._0_9_ = SUB169(*(unsigned __int128 *)v100,0);
        v111[9] = SUB161(*(unsigned __int128 *)v55,4);
        *(unsigned int *)&v123[0xc] = SUB164(*(unsigned __int128 *)v141,0xc);
        v123._0_11_ = SUB1611(*(unsigned __int128 *)v111,0);
        v123[0xb] = SUB161(*(unsigned __int128 *)v55,5);
        *(unsigned short *)&v135[0xe] = SUB162(*(unsigned __int128 *)v141,0xe);
        v135._0_13_ = SUB1613(*(unsigned __int128 *)v123,0);
        v135[0xd] = SUB161(*(unsigned __int128 *)v55,6);
        v147._0_15_ = SUB1615(*(unsigned __int128 *)v135,0);
        v147[0xf] = SUB161(*(unsigned __int128 *)v55,7);
        v65 = *(short *)v64 + (short)((unsigned int)*(unsigned int *)v77 >> 0x10) + (short)((undefined6)v88._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v100 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v55,4),v63[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v55,5),v63[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v55,6),v63[6]) + SUB162(*(unsigned __int128 *)v147,0xe);
        if (v65) {
          v41 = (char (*)[16])__RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&v48[0x10],(unsigned short)v65,a1);
          a1 = (char (*)[16])(unsigned long)((unsigned int)a1 | (unsigned int)v41);
          memcpy(&v206,&v8,0x10);
          memcpy(&v207,&v10,0x10);
        }
        v57 = -(SUB161(*(unsigned __int128 *)v66,0) == 'C') & -(v158 == 0x3a) & v2;
        v66[1] = -(SUB161(*(unsigned __int128 *)v66,1) == 'C') & -(v159 == 0x3a) & v11;
        v66[2] = -(SUB161(*(unsigned __int128 *)v66,2) == 'C') & -(v160 == 0x3a) & v12;
        v66[3] = -(SUB161(*(unsigned __int128 *)v66,3) == 'C') & -(v161 == 0x3a) & v13;
        v66[4] = -(SUB161(*(unsigned __int128 *)v66,4) == 'C') & -(v162 == 0x3a) & v14;
        v66[5] = -(SUB161(*(unsigned __int128 *)v66,5) == 'C') & -(v163 == 0x3a) & v15;
        v66[6] = -(SUB161(*(unsigned __int128 *)v66,6) == 'C') & -(v164 == 0x3a) & v16;
        v66[7] = -(SUB161(*(unsigned __int128 *)v66,7) == 'C') & -(v165 == 0x3a) & v17;
        v66[8] = -(SUB161(*(unsigned __int128 *)v66,8) == 'C') & -(v166 == 0x3a) & v18;
        v66[9] = -(SUB161(*(unsigned __int128 *)v66,9) == 'C') & -(v167 == 0x3a) & v19;
        v66[10] = -(SUB161(*(unsigned __int128 *)v66,10) == 'C') & -(v168 == 0x3a) & v20;
        v66[0xb] = -(SUB161(*(unsigned __int128 *)v66,0xb) == 'C') & -(v169 == 0x3a) & v21;
        v66[0xc] = -(SUB161(*(unsigned __int128 *)v66,0xc) == 'C') & -(v170 == 0x3a) & v22;
        v66[0xd] = -(SUB161(*(unsigned __int128 *)v66,0xd) == 'C') & -(v171 == 0x3a) & v23;
        v66[0xe] = -(SUB161(*(unsigned __int128 *)v66,0xe) == 'C') & -(v172 == 0x3a) & v24;
        v66[0xf] = -(SUB161(*(unsigned __int128 *)v66,0xf) == 'C') & -(v173 == 0x3a) & v25;
        *(unsigned __int128 *)v55 = NEON_ext(*(unsigned __int128 *)v66,*(unsigned __int128 *)v66,8,1);
        *(int *)v78 = (unsigned int)v66[1] << 0x10;
        v78._5_11_ = SUB1611(*(unsigned __int128 *)v66,5);
        v78[4] = v66[2];
        v91._7_9_ = SUB169(*(unsigned __int128 *)v66,7);
        v91._0_6_ = SUB166(*(unsigned __int128 *)v78,0);
        v91[6] = v66[3];
        v103._9_7_ = SUB167(*(unsigned __int128 *)v66,9);
        *(unsigned long *)v103 = SUB168(*(unsigned __int128 *)v91,0);
        v103[8] = v66[4];
        v118._11_5_ = SUB165(*(unsigned __int128 *)v66,0xb);
        v118._0_10_ = SUB1610(*(unsigned __int128 *)v103,0);
        v118[10] = v66[5];
        v130._13_3_ = SUB163(*(unsigned __int128 *)v66,0xd);
        v130._0_12_ = SUB1612(*(unsigned __int128 *)v118,0);
        v130[0xc] = v66[6];
        v142._0_14_ = SUB1614(*(unsigned __int128 *)v130,0);
        v142[0xe] = v66[7];
        v142[0xf] = v66[0xf];
        v67._2_14_ = SUB1614(*(unsigned __int128 *)v142,2);
        *(short *)v67 = CONCAT11(SUB161(*(unsigned __int128 *)v55,0),v57);
        v79._4_12_ = SUB1612(*(unsigned __int128 *)v142,4);
        *(unsigned int *)v79 = CONCAT13(SUB161(*(unsigned __int128 *)v55,1),SUB163(*(unsigned __int128 *)v67,0));
        v90._6_10_ = SUB1610(*(unsigned __int128 *)v142,6);
        v90._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v55,2),SUB165(*(unsigned __int128 *)v79,0));
        *(unsigned long *)&v102[8] = SUB168(*(unsigned __int128 *)v142,8);
        *(unsigned long *)v102 = CONCAT17(SUB161(*(unsigned __int128 *)v55,3),SUB167(*(unsigned __int128 *)v90,0));
        v112._10_6_ = SUB166(*(unsigned __int128 *)v142,10);
        v112._0_9_ = SUB169(*(unsigned __int128 *)v102,0);
        v112[9] = SUB161(*(unsigned __int128 *)v55,4);
        *(unsigned int *)&v124[0xc] = SUB164(*(unsigned __int128 *)v142,0xc);
        v124._0_11_ = SUB1611(*(unsigned __int128 *)v112,0);
        v124[0xb] = SUB161(*(unsigned __int128 *)v55,5);
        *(unsigned short *)&v136[0xe] = SUB162(*(unsigned __int128 *)v142,0xe);
        v136._0_13_ = SUB1613(*(unsigned __int128 *)v124,0);
        v136[0xd] = SUB161(*(unsigned __int128 *)v55,6);
        v148._0_15_ = SUB1615(*(unsigned __int128 *)v136,0);
        v148[0xf] = SUB161(*(unsigned __int128 *)v55,7);
        v65 = *(short *)v67 + (short)((unsigned int)*(unsigned int *)v79 >> 0x10) + (short)((undefined6)v90._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v102 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v55,4),v66[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v55,5),v66[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v55,6),v66[6]) + SUB162(*(unsigned __int128 *)v148,0xe);
        if (v65) {
          v41 = (char (*)[16])__RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&v48[0x20],(unsigned short)v65,a1);
          a1 = (char (*)[16])(unsigned long)((unsigned int)a1 | (unsigned int)v41);
          memcpy(&v206,&v8,0x10);
          memcpy(&v207,&v10,0x10);
        }
        v58 = -(SUB161(*(unsigned __int128 *)v10,0) == 'C') & -(SUB161(*(unsigned __int128 *)v8,0) == ':') & v2;
        v68[1] = -(SUB161(*(unsigned __int128 *)v10,1) == 'C') & -(SUB161(*(unsigned __int128 *)v8,1) == ':') & v11;
        v68[2] = -(SUB161(*(unsigned __int128 *)v10,2) == 'C') & -(SUB161(*(unsigned __int128 *)v8,2) == ':') & v12;
        v68[3] = -(SUB161(*(unsigned __int128 *)v10,3) == 'C') & -(SUB161(*(unsigned __int128 *)v8,3) == ':') & v13;
        v68[4] = -(SUB161(*(unsigned __int128 *)v10,4) == 'C') & -(SUB161(*(unsigned __int128 *)v8,4) == ':') & v14;
        v68[5] = -(SUB161(*(unsigned __int128 *)v10,5) == 'C') & -(SUB161(*(unsigned __int128 *)v8,5) == ':') & v15;
        v68[6] = -(SUB161(*(unsigned __int128 *)v10,6) == 'C') & -(SUB161(*(unsigned __int128 *)v8,6) == ':') & v16;
        v68[7] = -(SUB161(*(unsigned __int128 *)v10,7) == 'C') & -(SUB161(*(unsigned __int128 *)v8,7) == ':') & v17;
        v68[8] = -(SUB161(*(unsigned __int128 *)v10,8) == 'C') & -(SUB161(*(unsigned __int128 *)v8,8) == ':') & v18;
        v68[9] = -(SUB161(*(unsigned __int128 *)v10,9) == 'C') & -(SUB161(*(unsigned __int128 *)v8,9) == ':') & v19;
        v68[10] = -(SUB161(*(unsigned __int128 *)v10,10) == 'C') & -(SUB161(*(unsigned __int128 *)v8,10) == ':') & v20;
        v68[0xb] = -(SUB161(*(unsigned __int128 *)v10,0xb) == 'C') & -(SUB161(*(unsigned __int128 *)v8,0xb) == ':') & v21;
        v68[0xc] = -(SUB161(*(unsigned __int128 *)v10,0xc) == 'C') & -(SUB161(*(unsigned __int128 *)v8,0xc) == ':') & v22;
        v68[0xd] = -(SUB161(*(unsigned __int128 *)v10,0xd) == 'C') & -(SUB161(*(unsigned __int128 *)v8,0xd) == ':') & v23;
        v68[0xe] = -(SUB161(*(unsigned __int128 *)v10,0xe) == 'C') & -(SUB161(*(unsigned __int128 *)v8,0xe) == ':') & v24;
        v68[0xf] = -(SUB161(*(unsigned __int128 *)v10,0xf) == 'C') & -(SUB161(*(unsigned __int128 *)v8,0xf) == ':') & v25;
        *(unsigned __int128 *)v10 = NEON_ext(*(unsigned __int128 *)v68,*(unsigned __int128 *)v68,8,1);
        *(int *)v80 = (unsigned int)v68[1] << 0x10;
        v80._5_11_ = SUB1611(*(unsigned __int128 *)v68,5);
        v80[4] = v68[2];
        v93._7_9_ = SUB169(*(unsigned __int128 *)v68,7);
        v93._0_6_ = SUB166(*(unsigned __int128 *)v80,0);
        v93[6] = v68[3];
        v105._9_7_ = SUB167(*(unsigned __int128 *)v68,9);
        *(unsigned long *)v105 = SUB168(*(unsigned __int128 *)v93,0);
        v105[8] = v68[4];
        v119._11_5_ = SUB165(*(unsigned __int128 *)v68,0xb);
        v119._0_10_ = SUB1610(*(unsigned __int128 *)v105,0);
        v119[10] = v68[5];
        v131._13_3_ = SUB163(*(unsigned __int128 *)v68,0xd);
        v131._0_12_ = SUB1612(*(unsigned __int128 *)v119,0);
        v131[0xc] = v68[6];
        v143._0_14_ = SUB1614(*(unsigned __int128 *)v131,0);
        v143[0xe] = v68[7];
        v143[0xf] = v68[0xf];
        v69._2_14_ = SUB1614(*(unsigned __int128 *)v143,2);
        *(short *)v69 = CONCAT11(SUB161(*(unsigned __int128 *)v10,0),v58);
        v81._4_12_ = SUB1612(*(unsigned __int128 *)v143,4);
        *(unsigned int *)v81 = CONCAT13(SUB161(*(unsigned __int128 *)v10,1),SUB163(*(unsigned __int128 *)v69,0));
        v92._6_10_ = SUB1610(*(unsigned __int128 *)v143,6);
        v92._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v10,2),SUB165(*(unsigned __int128 *)v81,0));
        *(unsigned long *)&v104[8] = SUB168(*(unsigned __int128 *)v143,8);
        *(unsigned long *)v104 = CONCAT17(SUB161(*(unsigned __int128 *)v10,3),SUB167(*(unsigned __int128 *)v92,0));
        v113._10_6_ = SUB166(*(unsigned __int128 *)v143,10);
        v113._0_9_ = SUB169(*(unsigned __int128 *)v104,0);
        v113[9] = SUB161(*(unsigned __int128 *)v10,4);
        *(unsigned int *)&v125[0xc] = SUB164(*(unsigned __int128 *)v143,0xc);
        v125._0_11_ = SUB1611(*(unsigned __int128 *)v113,0);
        v125[0xb] = SUB161(*(unsigned __int128 *)v10,5);
        *(unsigned short *)&v137[0xe] = SUB162(*(unsigned __int128 *)v143,0xe);
        v137._0_13_ = SUB1613(*(unsigned __int128 *)v125,0);
        v137[0xd] = SUB161(*(unsigned __int128 *)v10,6);
        v149._0_15_ = SUB1615(*(unsigned __int128 *)v137,0);
        v149[0xf] = SUB161(*(unsigned __int128 *)v10,7);
        v65 = *(short *)v69 + (short)((unsigned int)*(unsigned int *)v81 >> 0x10) + (short)((undefined6)v92._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v104 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v10,4),v68[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v10,5),v68[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v10,6),v68[6]) + SUB162(*(unsigned __int128 *)v149,0xe);
        if (v65) {
          v41 = (char (*)[16])__RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&v48[0x30],(unsigned short)v65,a1);
          a1 = (char (*)[16])(unsigned long)((unsigned int)a1 | (unsigned int)v41);
        }
        v45 = &v48[0x40];
        if (v47 <= &v48[0x97]) break;
        v48 = &v48[0x40];
        v45 = v48;
      } while (!((unsigned long)a1 & 1));
    }
    else {
      a1 = NULL;
      v45 = NULL;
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
    if ((!((unsigned long)a1 & 1)) && (&v45[0x27] < v47)) {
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
      do {
        v1 = &v27[(long)v45];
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
        v154[0] = NEON_umaxv(*(unsigned __int128 *)v52,1);
        if (SUB164(*(unsigned __int128 *)v154,0) & 1) { // branch-flip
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
          *(unsigned __int128 *)v10 = NEON_ext(*(unsigned __int128 *)v61,*(unsigned __int128 *)v61,8,1);
          *(int *)v74 = (unsigned int)v61[1] << 0x10;
          v74._5_11_ = SUB1611(*(unsigned __int128 *)v61,5);
          v74[4] = v61[2];
          v87._7_9_ = SUB169(*(unsigned __int128 *)v61,7);
          v87._0_6_ = SUB166(*(unsigned __int128 *)v74,0);
          v87[6] = v61[3];
          v99._9_7_ = SUB167(*(unsigned __int128 *)v61,9);
          *(unsigned long *)v99 = SUB168(*(unsigned __int128 *)v87,0);
          v99[8] = v61[4];
          v116._11_5_ = SUB165(*(unsigned __int128 *)v61,0xb);
          v116._0_10_ = SUB1610(*(unsigned __int128 *)v99,0);
          v116[10] = v61[5];
          v128._13_3_ = SUB163(*(unsigned __int128 *)v61,0xd);
          v128._0_12_ = SUB1612(*(unsigned __int128 *)v116,0);
          v128[0xc] = v61[6];
          v140._0_14_ = SUB1614(*(unsigned __int128 *)v128,0);
          v140[0xe] = v61[7];
          v140[0xf] = v61[0xf];
          v62._2_14_ = SUB1614(*(unsigned __int128 *)v140,2);
          *(short *)v62 = CONCAT11(SUB161(*(unsigned __int128 *)v10,0),v53);
          v75._4_12_ = SUB1612(*(unsigned __int128 *)v140,4);
          *(unsigned int *)v75 = CONCAT13(SUB161(*(unsigned __int128 *)v10,1),SUB163(*(unsigned __int128 *)v62,0));
          v86._6_10_ = SUB1610(*(unsigned __int128 *)v140,6);
          v86._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v10,2),SUB165(*(unsigned __int128 *)v75,0));
          *(unsigned long *)&v98[8] = SUB168(*(unsigned __int128 *)v140,8);
          *(unsigned long *)v98 = CONCAT17(SUB161(*(unsigned __int128 *)v10,3),SUB167(*(unsigned __int128 *)v86,0));
          v110._10_6_ = SUB166(*(unsigned __int128 *)v140,10);
          v110._0_9_ = SUB169(*(unsigned __int128 *)v98,0);
          v110[9] = SUB161(*(unsigned __int128 *)v10,4);
          *(unsigned int *)&v122[0xc] = SUB164(*(unsigned __int128 *)v140,0xc);
          v122._0_11_ = SUB1611(*(unsigned __int128 *)v110,0);
          v122[0xb] = SUB161(*(unsigned __int128 *)v10,5);
          *(unsigned short *)&v134[0xe] = SUB162(*(unsigned __int128 *)v140,0xe);
          v134._0_13_ = SUB1613(*(unsigned __int128 *)v122,0);
          v134[0xd] = SUB161(*(unsigned __int128 *)v10,6);
          v146._0_15_ = SUB1615(*(unsigned __int128 *)v134,0);
          v146[0xf] = SUB161(*(unsigned __int128 *)v10,7);
          a1 = (char (*)[16])__RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,v45,(unsigned short)(*(short *)v62 + (short)((unsigned int)*(unsigned int *)v75 >> 0x10) + (short)((undefined6)v86._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v98 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v10,4),v61[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v10,5),v61[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v10,6),v61[6]) + SUB162(*(unsigned __int128 *)v146,0xe)),0);
          v41 = a1;
        }
        else {
          a1 = NULL;
        }
        if (v47 <= &v45[0x37]) break;
        v45 = &v45[0x10];
      } while (!((unsigned long)a1 & 1));
    }
    v45 = &v27[(long)&v47[-0x27]];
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
    v155[0] = NEON_umaxv(*(unsigned __int128 *)v54,1);
    v49 = &dat_10774e000; // branch-flip
    v50 = v46;
    if (SUB164(*(unsigned __int128 *)v155,0) & 1) {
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
      *(unsigned __int128 *)v10 = NEON_ext(*(unsigned __int128 *)v72,*(unsigned __int128 *)v72,8,1);
      *(int *)v84 = (unsigned int)v72[1] << 0x10;
      v84._5_11_ = SUB1611(*(unsigned __int128 *)v72,5);
      v84[4] = v72[2];
      v97._7_9_ = SUB169(*(unsigned __int128 *)v72,7);
      v97._0_6_ = SUB166(*(unsigned __int128 *)v84,0);
      v97[6] = v72[3];
      v109._9_7_ = SUB167(*(unsigned __int128 *)v72,9);
      *(unsigned long *)v109 = SUB168(*(unsigned __int128 *)v97,0);
      v109[8] = v72[4];
      v121._11_5_ = SUB165(*(unsigned __int128 *)v72,0xb);
      v121._0_10_ = SUB1610(*(unsigned __int128 *)v109,0);
      v121[10] = v72[5];
      v133._13_3_ = SUB163(*(unsigned __int128 *)v72,0xd);
      v133._0_12_ = SUB1612(*(unsigned __int128 *)v121,0);
      v133[0xc] = v72[6];
      v145._0_14_ = SUB1614(*(unsigned __int128 *)v133,0);
      v145[0xe] = v72[7];
      v145[0xf] = v72[0xf];
      v73._2_14_ = SUB1614(*(unsigned __int128 *)v145,2);
      *(short *)v73 = CONCAT11(SUB161(*(unsigned __int128 *)v10,0),v60);
      v85._4_12_ = SUB1612(*(unsigned __int128 *)v145,4);
      *(unsigned int *)v85 = CONCAT13(SUB161(*(unsigned __int128 *)v10,1),SUB163(*(unsigned __int128 *)v73,0));
      v96._6_10_ = SUB1610(*(unsigned __int128 *)v145,6);
      v96._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v10,2),SUB165(*(unsigned __int128 *)v85,0));
      *(unsigned long *)&v108[8] = SUB168(*(unsigned __int128 *)v145,8);
      *(unsigned long *)v108 = CONCAT17(SUB161(*(unsigned __int128 *)v10,3),SUB167(*(unsigned __int128 *)v96,0));
      v115._10_6_ = SUB166(*(unsigned __int128 *)v145,10);
      v115._0_9_ = SUB169(*(unsigned __int128 *)v108,0);
      v115[9] = SUB161(*(unsigned __int128 *)v10,4);
      *(unsigned int *)&v127[0xc] = SUB164(*(unsigned __int128 *)v145,0xc);
      v127._0_11_ = SUB1611(*(unsigned __int128 *)v115,0);
      v127[0xb] = SUB161(*(unsigned __int128 *)v10,5);
      *(unsigned short *)&v139[0xe] = SUB162(*(unsigned __int128 *)v145,0xe);
      v139._0_13_ = SUB1613(*(unsigned __int128 *)v127,0);
      v139[0xd] = SUB161(*(unsigned __int128 *)v10,6);
      v151._0_15_ = SUB1615(*(unsigned __int128 *)v139,0);
      v151[0xf] = SUB161(*(unsigned __int128 *)v10,7);
      v41 = (char (*)[16])__RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&v47[-0x27],(unsigned short)(*(short *)v73 + (short)((unsigned int)*(unsigned int *)v85 >> 0x10) + (short)((undefined6)v96._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v108 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v10,4),v72[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v10,5),v72[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v10,6),v72[6]) + SUB162(*(unsigned __int128 *)v151,0xe)),a1);
      if (!(((unsigned int)a1 | (unsigned int)v41) & 1)) goto label_103566748;
    }
    else if (!((unsigned long)a1 & 1)) goto label_103566748;
label_1035668b0:
    v47 = (unsigned char *)0x1b;
label_1035668b4:
    v40 = *(unsigned long *)v28 - 0xf;
    if (*(unsigned long *)v28 <= 0xe)
      v40 = 2;
    switch(v40) {
      case 0:
        if (!(unsigned char *)*(unsigned long *)&v28[8]) goto label_103566e5c;
        v46 = v33;
        v45 = (unsigned char *)*(unsigned long *)&v28[8];
        break;
      case 1:
      case 5:
      case 8:
        if (0x19 <= v28[8]) {
          v40 = *(long *)v33;
          *(long *)v33 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            v41 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v33);
          }
        }
        goto label_103566e5c;
      case 2:
        if (0x19 <= (unsigned char)v37) {
          v40 = *v35;
          *v35 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            v41 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v35);
          }
        }
        if ((v34 != (long *)0xffffffffffffffff) && (v34))
          v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v32,v34,1);
        if (!v33) goto label_103566e5c;
        v46 = v220;
        v45 = v33;
        break;
      case 3:
        if (0x19 <= v28[8]) {
          v40 = *(long *)v33;
          *(long *)v33 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            v41 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v33);
          }
        }
        if (2 <= (v221 & 3UL) - 2 && v221 & 3) {
          v36 = (unsigned char *)(CONCAT71(v222,v221) + -1);
          v29[0] = 3;
          v41 = (char (*)[16])__RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v36);
        }
        goto label_103566e5c;
      case 4:
        if (0x19 <= v28[8]) {
          v40 = *(long *)v33;
          *(long *)v33 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v33);
          }
        }
        v39 = (long *)CONCAT71(v222,v221);
        v40 = *v39;
        if (v40 != 1) goto label_103566b3c;
label_103566cc8:
        v43 = v39[1] & 3;
        if (2 <= v43 - 2 && v43) {
          v36 = (unsigned char *)(v39[1] - 1);
          v29[0] = 3;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v36);
        }
        goto label_103566d04;
      case 6:
        if (0x19 <= v221) {
          v40 = *v34;
          *v34 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v34);
          }
        }
        if (*(unsigned long *)&v28[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,*(unsigned long *)&v28[8],1);
        v41 = (char (*)[16])__RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v32[8]);
        goto label_103566e5c;
      case 7:
        if (0x19 <= v28[8]) {
          v40 = *(long *)v33;
          *(long *)v33 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v33);
          }
        }
        v39 = (long *)CONCAT71(v222,v221);
        v40 = *v39;
        if (v40 == 1) goto label_103566cc8;
label_103566b3c:
        if ((!v40) && (v39[2]))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[1],v39[2],1);
label_103566d04:
        v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x28,8);
        goto label_103566e5c;
      case 9:
        if (0x19 <= v28[8]) {
          v40 = *(long *)v33;
          *(long *)v33 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            v41 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v33);
          }
        }
        if (0x19 <= v221) {
          v40 = *v34;
          *v34 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            v41 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v34);
          }
        }
        goto label_103566e5c;
      default:
        v41 = (char (*)[16])__RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((unsigned long)v28 | 8);
        goto label_103566e5c;
      
    }
    v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v45,1);
  }
label_103566e5c:
  *a0 = (unsigned long)v47;
  a0[1] = (unsigned long)v41;
  a0[2] = (unsigned long)v216;
  a0[3] = (unsigned long)v217;
  a0[4] = v218;
  a0[5] = (unsigned long)v219;
  a0[6] = v208;
  a0[7] = v209;
  a0[8] = v210;
  a0[9] = v211;
  *(unsigned long *)&v4[8] = (unsigned long)v213;
  *(unsigned long *)v4 = v212;
  *(unsigned long *)&v5[8] = v215;
  *(unsigned long *)v5 = v214;
  *(char (*)[16])&a0[10] = *(unsigned __int128 *)v4;
  *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v5;
  if (v26) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v26,1);
    return;
  }
  return;
label_103566f24:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
label_103566f30:
  v51 = *(unsigned long *)&v31[8];
  v41 = (char (*)[16])__RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse(&v48[*(unsigned long *)v207],*(unsigned long *)v206);
  v42 = (unsigned int)v41 & 0xff;
  goto label_103566600;
}
