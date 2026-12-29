// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::open_router_key_settings_url
// Address: 0x1025ff064; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCs8IpwkmZUuEM_11thread_view28open_router_key_settings_url(long a0,unsigned long a1) // early-return x3, return-dupe x11
{
  char *v1; // tmp
  char (*v2)[16]; // x8
  char v3 [16]; // d2 | q2 | q6 | s2 | stack - 0xe0
  char v4 [16]; // d2 | q1 | q2 | q5 | s2 | stack - 0xd0 | tmpq2 | x1:x0
  unsigned int v5; // d2
  unsigned int v6; // q2
  unsigned int v7; // q2
  unsigned char v8; // b1 | b4 | ram 0x10774e810 | stack - 0xd0
  unsigned char v9; // h1 | h4 | ram 0x10774e811 | stack - 0xcf
  unsigned char v10; // ram 0x10774e812 | s1 | s4 | stack - 0xce
  unsigned char v11; // ram 0x10774e813 | s1 | s4 | stack - 0xcd
  unsigned char v12; // d1 | d4 | ram 0x10774e814 | stack - 0xcc
  unsigned char v13; // d1 | d4 | ram 0x10774e815 | stack - 0xcb
  unsigned char v14; // d1 | d4 | ram 0x10774e816 | stack - 0xca
  unsigned char v15; // d1 | d4 | ram 0x10774e817 | stack - 0xc9
  unsigned char v16; // q1 | q4 | ram 0x10774e818 | stack - 0xc8
  unsigned char v17; // q1 | q4 | ram 0x10774e819 | stack - 0xc7
  unsigned char v18; // q1 | q4 | ram 0x10774e81a | stack - 0xc6
  unsigned char v19; // q1 | q4 | ram 0x10774e81b | stack - 0xc5
  unsigned char v20; // q1 | q4 | ram 0x10774e81c | stack - 0xc4
  unsigned char v21; // q1 | q4 | ram 0x10774e81d | stack - 0xc3
  unsigned char v22; // q1 | q4 | ram 0x10774e81e | stack - 0xc2
  unsigned char v23; // q1 | q4 | ram 0x10774e81f | stack - 0xc1
  undefined6 *v24; // stack - 0xb8 | w8 | x0 | x11
  char v25; // tmpzr | zr
  unsigned long v26; // x0
  long v27; // x0
  unsigned char *v28; // x1 | x10 | x3
  unsigned long v29; // stack - 0x68 | stack - 0x90 | stack - 0xb0 | x1 | x11 | x14 | x15 | x17 | x2 | x3 | x8 | x9
  long v30; // x20 | x21 | x3
  char *v31; // x13 | x15 | x3 | x5 | x8
  unsigned char *v32; // x1 | x3
  long v33; // x16 | x4
  char *v34; // x3 | x5
  unsigned long v35; // x8
  unsigned int v36; // w9
  undefined6 *v37; // x8 | x9
  undefined6 *v38; // x9
  unsigned int v39; // d2 | q2 | s2 | w10 | w12 | w15 | w8 | w9
  long v40; // x10 | x20 | x21 | x8
  unsigned int v41; // s2 | w11 | w12 | w15 | w16 | w17
  unsigned char *v42; // x13 | x14
  unsigned char *v43; // x14
  unsigned long v44; // stack - 0x90 | x15 | x2
  unsigned long v45; // stack - 0x58 | stack - 0x80 | stack - 0xb0 | x0 | x1 | x11 | x14 | x15 | x16 | x17 | x2 | x23 | x3 | x8
  unsigned long v46; // stack - 0x58 | stack - 0xb0 | x0 | x1 | x11 | x14 | x16 | x17 | x19 | x2 | x3
  char v47 [16]; // b0 | d0 | h0 | q0 | s0
  unsigned char v48; // b0 | tmps1
  char v49 [16]; // b0 | d0 | h0 | q0 | s0
  char v50 [16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  unsigned char v51; // b0 | tmps1
  unsigned char v52; // b0 | tmps1
  unsigned char v53; // b0 | tmps1
  unsigned char v54; // b0 | tmps1
  unsigned char v55; // b0 | tmps1
  char v56 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v57 [16]; // h0 | q0
  char v58 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v59 [16]; // h0 | q0
  short v60; // h0 | w2
  char v61 [16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x100 | tmpd1 | tmpq1 | tmps1
  char v62 [16]; // h0 | q0
  char v63 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v64 [16]; // h0 | q0
  char v65 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v66 [16]; // h0 | q0
  char v67 [16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  char v68 [16]; // h0 | q0
  char v69 [16]; // d0 | q0 | s0 | tmps1
  char v70 [16]; // q0 | s0
  char v71 [16]; // d0 | q0 | s0 | tmps1
  char v72 [16]; // q0 | s0
  char v73 [16]; // d0 | q0 | s0 | tmps1
  char v74 [16]; // q0 | s0
  char v75 [16]; // d0 | q0 | s0 | tmps1
  char v76 [16]; // q0 | s0
  char v77 [16]; // d0 | q0 | s0 | tmps1
  char v78 [16]; // q0 | s0
  char v79 [16]; // d0 | q0 | s0 | tmps1
  char v80 [16]; // q0 | s0
  char v81 [16]; // d0 | q0
  char v82 [16]; // d0 | q0 | s0 | tmps1
  char v83 [16]; // d0 | q0
  char v84 [16]; // d0 | q0 | s0 | tmps1
  char v85 [16]; // d0 | q0
  char v86 [16]; // d0 | q0 | s0 | tmps1
  char v87 [16]; // d0 | q0
  char v88 [16]; // d0 | q0 | s0 | tmps1
  char v89 [16]; // d0 | q0
  char v90 [16]; // d0 | q0 | s0 | tmps1
  char v91 [16]; // d0 | q0
  char v92 [16]; // d0 | q0 | s0 | tmps1
  char v93 [16]; // d0 | q0
  char v94 [16]; // d0 | q0 | tmpd1
  char v95 [16]; // d0 | q0
  char v96 [16]; // d0 | q0 | tmpd1
  char v97 [16]; // d0 | q0
  char v98 [16]; // d0 | q0 | tmpd1
  char v99 [16]; // d0 | q0
  char v100 [16]; // d0 | q0 | tmpd1
  char v101 [16]; // d0 | q0
  char v102 [16]; // d0 | q0 | tmpd1
  char v103 [16]; // d0 | q0
  char v104 [16]; // d0 | q0 | tmpd1
  char v105 [16]; // q0 | tmpd2
  char v106 [16]; // q0 | tmpd2
  char v107 [16]; // q0 | tmpd2
  char v108 [16]; // q0 | tmpd2
  char v109 [16]; // q0 | tmpd2
  char v110 [16]; // q0 | tmpd2
  char v111 [16]; // d0 | q0 | tmpd1
  char v112 [16]; // d0 | q0 | tmpd1
  char v113 [16]; // d0 | q0 | tmpd1
  char v114 [16]; // d0 | q0 | tmpd1
  char v115 [16]; // d0 | q0 | tmpd1
  char v116 [16]; // d0 | q0 | tmpd1
  char v117 [16]; // q0 | tmpd2
  char v118 [16]; // q0 | tmpd2
  char v119 [16]; // q0 | tmpd2
  char v120 [16]; // q0 | tmpd2
  char v121 [16]; // q0 | tmpd2
  char v122 [16]; // q0 | tmpd2
  char v123 [16]; // d0 | q0 | tmpd1
  char v124 [16]; // d0 | q0 | tmpd1
  char v125 [16]; // d0 | q0 | tmpd1
  char v126 [16]; // d0 | q0 | tmpd1
  char v127 [16]; // d0 | q0 | tmpd1
  char v128 [16]; // d0 | q0 | tmpd1
  char v129 [16]; // q0 | tmpd2
  char v130 [16]; // q0 | tmpd2
  char v131 [16]; // q0 | tmpd2
  char v132 [16]; // q0 | tmpd2
  char v133 [16]; // q0 | tmpd2
  char v134 [16]; // q0 | tmpd2
  char v135 [16]; // d0 | q0 | tmpd1
  char v136 [16]; // d0 | q0 | tmpd1
  char v137 [16]; // d0 | q0 | tmpd1
  char v138 [16]; // d0 | q0 | tmpd1
  char v139 [16]; // d0 | q0 | tmpd1
  char v140 [16]; // d0 | q0 | tmpd1
  char v141 [16]; // q0 | tmpd2
  char v142 [16]; // q0 | tmpd2
  char v143 [16]; // q0 | tmpd2
  char v144 [16]; // q0 | tmpd2
  char v145 [16]; // q0 | tmpd2
  char v146 [16]; // q0 | tmpd2
  char v147 [16]; // b1 | q1
  char v148 [16]; // b1 | q1
  char v149 [16]; // b1 | q1
  unsigned char v150; // b2 | d1 | d2 | q2 | w10 | w15
  unsigned char v151; // d2 | h2 | q1 | q2 | s2 | w11
  unsigned char v152; // d2 | q1 | q2 | s2 | w12
  unsigned char v153; // q1
  unsigned char v154; // q1
  unsigned char v155; // q1
  unsigned char v156; // q1
  unsigned char v157; // q1
  unsigned char v158; // q1
  char v159; // b16 | stack - 0x110 | w4 | w6
  char v160; // h16 | stack - 0x10f
  char v161; // s16 | stack - 0x10e
  char v162; // s16 | stack - 0x10d
  char v163; // d16 | stack - 0x10c
  char v164; // d16 | stack - 0x10b
  char v165; // d16 | stack - 0x10a
  char v166; // d16 | stack - 0x109
  char v167; // q16 | stack - 0x108
  char v168; // q16 | stack - 0x107
  char v169; // q16 | stack - 0x106
  char v170; // q16 | stack - 0x105
  char v171; // q16 | stack - 0x104
  char v172; // q16 | stack - 0x103
  char v173; // q16 | stack - 0x102
  char v174; // q16 | stack - 0x101
  char v175; // b17 | stack - 0x120
  char v176; // h17 | stack - 0x11f
  char v177; // s17 | stack - 0x11e
  char v178; // s17 | stack - 0x11d
  char v179; // d17 | stack - 0x11c
  char v180; // d17 | stack - 0x11b
  char v181; // d17 | stack - 0x11a
  char v182; // d17 | stack - 0x119
  char v183; // q17 | stack - 0x118
  char v184; // q17 | stack - 0x117
  char v185; // q17 | stack - 0x116
  char v186; // q17 | stack - 0x115
  char v187; // q17 | stack - 0x114
  char v188; // q17 | stack - 0x113
  char v189; // q17 | stack - 0x112
  char v190; // q17 | stack - 0x111
  char v191; // b18 | stack - 0x130
  char v192; // h18 | stack - 0x12f
  char v193; // s18 | stack - 0x12e
  char v194; // s18 | stack - 0x12d
  char v195; // d18 | stack - 0x12c
  char v196; // d18 | stack - 0x12b
  char v197; // d18 | stack - 0x12a
  char v198; // d18 | stack - 0x129
  char v199; // q18 | stack - 0x128
  char v200; // q18 | stack - 0x127
  char v201; // q18 | stack - 0x126
  char v202; // q18 | stack - 0x125
  char v203; // q18 | stack - 0x124
  char v204; // q18 | stack - 0x123
  char v205; // q18 | stack - 0x122
  char v206; // q18 | stack - 0x121
  unsigned long v207; // stack - 0xb0 | x1 | x11 | x14 | x2 | x23 | x3 | x8
  char *v208; // stack - 0xa8
  unsigned long v209; // stack - 0xa0 | x14 | x15
  unsigned long v210; // stack - 0x98 | x12
  unsigned long v211; // stack - 0x90 | x17 | x2
  unsigned long v212; // stack - 0x80 | x11
  long v213; // stack - 0x70 | x0 | x8
  unsigned long v214; // stack - 0x68 | x1 | x2 | x9
  long v215; // stack - 0x60 | x13
  unsigned long v216; // stack - 0x58 | x1
  
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&v24,a0,a1,"https://openrouter.ai//keys/",0x16);
  if ((unsigned int)v24 & 1) {
    v40 = v216 - 1;
    if (v212 == 0xffffffffffffffff) {
      v45 = v211 + v40;
      if (v214 <= v45)
        return 0;
      v46 = v207;
      if (v207 <= v216)
        v46 = v216;
      v26 = v207 - 1;
      if (v216 <= v26) {
        v29 = v211;
        while( true ) {
          while (!(v210 >> (*(unsigned char *)(v213 + v45) & 0x3fUL) & 1)) {
            v29 += v216;
            v45 = v29 + v40;
            if (v214 <= v45)
              return 0;
          }
          v31 = (char *)(v215 + v207);
          v44 = v29;
          v45 = v46;
          do {
            if (v207 == v45) {
              if (v207) goto label_1025ff354;
              goto label_1025ff3e0;
            }
            v34 = &v31[1];
            v159 = *v31;
            v1 = (char *)(v213 + v207 + v44);
            v44 += 1;
            v45 -= 1;
            v31 = v34;
          } while (v159 == *v1);
          v45 = v44 + v40;
          v29 = v44;
          if (v214 <= v45)
            return 0;
        }
      }
label_1025ff1fc:
      if (v210 >> (*(unsigned char *)(v213 + v45) & 0x3fUL) & 1) { // branch-flip
        v27 = -v211;
        v30 = v207 + v211;
        v33 = v46 - v207;
        v31 = (char *)(v215 + v207);
        do {
          if (!v33) {
            v45 = v207;
            goto label_1025ff248;
          }
          v34 = &v31[1];
          v159 = *v31;
          v1 = (char *)(v213 + v30);
          v27 -= 1;
          v30 += 1;
          v33 -= 1;
          v31 = v34;
        } while (v159 == *v1);
        v211 = -v27;
      }
      else {
        v211 += v216;
      }
      goto label_1025ff1f0;
    }
    v45 = v211 + v40;
    if (v214 <= v45)
      return 0;
label_1025ff124:
    if (v210 >> (*(unsigned char *)(v213 + v45) & 0x3fUL) & 1) { // branch-flip
      v45 = v212;
      if (v212 <= v207)
        v45 = v207;
      v46 = (v211 - v207) + v45;
      do {
        if (v216 <= v45) {
          v45 = v207;
          goto label_1025ff174;
        }
        v31 = (char *)(v215 + v45);
        v34 = (char *)(v213 + v211 + v45);
        v45 += 1;
        v46 += 1;
      } while (*v31 == *v34);
      v212 = 0;
      v211 = v46;
    }
    else {
      v212 = 0;
      v211 += v216;
    }
    goto label_1025ff114;
  }
  if (v209 & 0x10000)
    return 0;
  if (v207) {
    v25 = v207 == v214;
    if (v214 <= v207) { // branch-flip
      if ((bool)v25) goto label_1025ff26c;
    }
    else {
      v25 = *(char *)(v213 + v207) == '\xc0';
      if (*(char *)(v213 + v207) > '\xbf') goto label_1025ff26c;
    }
label_1025ff3ac:
    do {
      *(unsigned __int128 *)v4 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v213,v214,v207,v214,0x1096388f8);
      v214 = SUB168(*(unsigned __int128 *)v4,8);
      v213 = SUB168(*(unsigned __int128 *)v4,0);
      v207 = v35;
label_1025ff3bc:
      ;
    } while (!(bool)v25);
    goto label_1025ff3c0;
  }
label_1025ff26c:
  v29 = v207;
  if (v207 != v214) { // branch-flip
    v28 = (unsigned char *)(v213 + v207);
    v39 = *v28;
    if ((char)*v28 < '\0') {
      if (0xe0 <= v39) { // branch-flip
        v41 = v28[2] & 0x3f | (v28[1] & 0x3f) << 6;
        if (0xf0 <= v39) // branch-flip
          v39 = v28[3] & 0x3f | v41 << 6 | (v39 & 7) << 0x12;
        else {
          v39 = v41 | (v39 & 0x1f) << 0xc;
        }
      }
      else {
        v39 = v28[1] & 0x3f | (v39 & 0x1f) << 6;
      }
    }
    if (!(v209 & 1)) {
      if (0x80 <= v39) goto label_1025ff360;
      v40 = 1;
      goto label_1025ff38c;
    }
  }
  else if (!(v209 & 1))
    return 0;
label_1025ff3e0:
  if (v29) {
    v25 = a1 == v29;
    if (a1 <= v29) goto label_1025ff410;
    v25 = *(char *)(a0 + v29) == '\xbf';
    if (*(char *)(a0 + v29) <= '\xbf') {
      do {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1);
label_1025ff410:
        ;
      } while (!(bool)v25);
    }
  }
  v23 = dat_10774e81f;
  v22 = dat_10774e81e;
  v21 = dat_10774e81d;
  v20 = dat_10774e81c;
  v19 = dat_10774e81b;
  v18 = dat_10774e81a;
  v17 = dat_10774e819;
  v16 = dat_10774e818;
  v15 = dat_10774e817;
  v14 = dat_10774e816;
  v13 = dat_10774e815;
  v12 = dat_10774e814;
  v11 = dat_10774e813;
  v10 = dat_10774e812;
  v9 = dat_10774e811;
  v8 = dat_10774e810;
  v24 = (undefined6 *)(a0 + v29);
  v28 = (unsigned char *)(a1 - v29);
  if (v28) {
    v32 = NULL;
    v42 = (unsigned char *)(a0 + v29);
    do {
      v43 = &v42[1];
      v39 = *v42;
      v45 = v39;
      if ('\0' <= (char)*v42) { // branch-flip
        if (v39 <= 0x20 && 1L << (v45 & 0x3f) & 0x100003e00U) goto label_1025ff58c;
      }
      else if (0xe0 <= v39) { // branch-flip
        v41 = v42[2] & 0x3f | (v42[1] & 0x3f) << 6;
        if (0xf0 <= v39) { // branch-flip
          v43 = &v42[4];
          v39 = v42[3] & 0x3f | v41 << 6 | (v39 & 7) << 0x12;
          v45 = v39;
          if (v39 <= 0x20 && 1L << (v45 & 0x3f) & 0x100003e00U) goto label_1025ff58c;
        }
        else {
          v43 = &v42[3];
          v41 |= (v39 & 0x1f) << 0xc;
          v45 = v41;
          if (v41 <= 0x20 && 1L << (v45 & 0x3f) & 0x100003e00U) goto label_1025ff58c;
        }
      }
      else {
        v43 = &v42[2];
        v39 = v42[1] & 0x3f | (v39 & 0x1f) << 6;
        v45 = v39;
        if (v39 <= 0x20 && 1L << (v45 & 0x3f) & 0x100003e00U) goto label_1025ff58c;
      }
      v39 = v45;
      if (0x85 <= v39) {
        v41 = v39 >> 8;
        if (0x20 <= v41) { // branch-flip
          if (v41 != 0x20) { // branch-flip
            if ((v41 == 0x30) && (v39 == 0x3000)) goto label_1025ff58c;
          }
          else {
            v150 = (unsigned char)WHITESPACE_MAP[v45 & 0xff] >> 1;
label_1025ff580:
            if (v150 & 1) goto label_1025ff58c;
          }
        }
        else {
          if (!v41) {
            v150 = (unsigned char)WHITESPACE_MAP[v45 & 0xff];
            goto label_1025ff580;
          }
          if ((v41 == 0x16) && (v39 == 0x1680)) goto label_1025ff58c;
        }
      }
      v32 = &v43[v32 - v42];
      v42 = v43;
    } while (v43 != (unsigned char *)(a0 + a1));
    v32 = v28;
label_1025ff58c:
    if (v32) { // branch-flip
      if (v28 <= v32) { // branch-flip
        if (v32 != v28)
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v28,0,v32,0x109636740); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      else {
        if ((char)*(unsigned char *)((long)v24 + (long)v32) <= '\xbf') {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v24,v28,0,v32,0x109636740);
        }
        v28 = v32;
      }
    }
    else {
      v28 = NULL;
    }
  }
  v38 = (undefined6 *)((long)v24 + (long)v28);
  do {
    v37 = v38;
    if (v24 == v37)
      return 0;
    v38 = (undefined6 *)((long)v37 + -1);
    v150 = *(unsigned char *)v38;
    v39 = (unsigned int)(char)v150;
    if (0 <= (char)v150) { // branch-flip
      v151 = (char)v150 >> 7;
      v5 = -(unsigned int)(CONCAT13(v151 & dat_107e30a57,CONCAT12(v151 & dat_107e30a56,CONCAT11(v151 & dat_107e30a55,v150 & dat_107e30a54))) == dat_107e30a64);
      v6 = -(unsigned int)(CONCAT13(v151 & dat_107e30a5b,CONCAT12(v151 & dat_107e30a5a,CONCAT11(v151 & dat_107e30a59,v150 & dat_107e30a58))) == dat_107e30a68);
      v7 = -(unsigned int)(CONCAT13(v151 & dat_107e30a5f,CONCAT12(v151 & dat_107e30a5e,CONCAT11(v151 & dat_107e30a5d,v150 & dat_107e30a5c))) == dat_107e30a6c);
      v3[4] = (char)v5;
      *(unsigned int *)v3 = -(unsigned int)(CONCAT13(v151 & dat_107e30a53,CONCAT12(v151 & dat_107e30a52,CONCAT11(v151 & dat_107e30a51,v150 & dat_107e30a50))) == dat_107e30a60);
      v3[5] = (char)(v5 >> 8);
      v3[6] = (char)(v5 >> 0x10);
      v3[7] = (char)(v5 >> 0x18);
      v3[8] = (char)v6;
      v3[9] = (char)(v6 >> 8);
      v3[10] = (char)(v6 >> 0x10);
      v3[0xb] = (char)(v6 >> 0x18);
      v3[0xc] = (char)v7;
      v3[0xd] = (char)(v7 >> 8);
      v3[0xe] = (char)(v7 >> 0x10);
      v3[0xf] = (char)(v7 >> 0x18);
      v41 = NEON_umaxv(*(unsigned __int128 *)v3,4);
    }
    else {
      v38 = (undefined6 *)((long)v37 + -2);
      v151 = *(unsigned char *)v38;
      if ('\xc0' <= (char)v151) // branch-flip
        v41 = (int)(char)v151 & 0x1f;
      else {
        v38 = (undefined6 *)((long)v37 + -3);
        v152 = *(unsigned char *)v38;
        if ('\xc0' <= (char)v152) // branch-flip
          v39 = (int)(char)v152 & 0xf;
        else {
          v38 = (undefined6 *)((long)v37 + -4);
          v39 = v152 & 0x3f | (*(unsigned char *)v38 & 7) << 6;
        }
        v41 = v151 & 0x3f | v39 << 6;
      }
      v41 <<= 6;
      v39 = (int)(char)v150 & 0x3fU | v41;
      v152 = v41 >> 0x10;
      v151 = v41 >> 8;
      v150 = v39;
      v5 = -(unsigned int)(CONCAT12(v152 & dat_107e30a56,CONCAT11(v151 & dat_107e30a55,v150 & dat_107e30a54)) == dat_107e30a64);
      v6 = -(unsigned int)(CONCAT12(v152 & dat_107e30a5a,CONCAT11(v151 & dat_107e30a59,v150 & dat_107e30a58)) == dat_107e30a68);
      v7 = -(unsigned int)(CONCAT12(v152 & dat_107e30a5e,CONCAT11(v151 & dat_107e30a5d,v150 & dat_107e30a5c)) == dat_107e30a6c);
      v4[4] = (char)v5;
      *(unsigned int *)v4 = -(unsigned int)(CONCAT12(v152 & dat_107e30a52,CONCAT11(v151 & dat_107e30a51,v150 & dat_107e30a50)) == dat_107e30a60);
      v4[5] = (char)(v5 >> 8);
      v4[6] = (char)(v5 >> 0x10);
      v4[7] = (char)(v5 >> 0x18);
      v4[8] = (char)v6;
      v4[9] = (char)(v6 >> 8);
      v4[10] = (char)(v6 >> 0x10);
      v4[0xb] = (char)(v6 >> 0x18);
      v4[0xc] = (char)v7;
      v4[0xd] = (char)(v7 >> 8);
      v4[0xe] = (char)(v7 >> 0x10);
      v4[0xf] = (char)(v7 >> 0x18);
      v41 = NEON_umaxv(*(unsigned __int128 *)v4,4);
    }
  } while (((v41 & 1) || (v39 == 0x22)) || (v39 == 0x27));
  v45 = (long)v37 - (long)v24;
  if (7 <= v45) { // branch-flip
    if (0x15 <= v45) { // branch-flip
      v208 = "keys/";
      v209 = 5;
      v207 = v45;
      if (0x46 <= v45) { // branch-flip
        v40 = 0;
        do {
          v2 = (char (*)[16])(v29 + a0 + 0x20 + v40);
          v175 = v2[-1][0];
          v176 = v2[-1][1];
          v177 = v2[-1][2];
          v178 = v2[-1][3];
          v179 = v2[-1][4];
          v180 = v2[-1][5];
          v181 = v2[-1][6];
          v182 = v2[-1][7];
          v183 = v2[-1][8];
          v184 = v2[-1][9];
          v185 = v2[-1][10];
          v186 = v2[-1][0xb];
          v187 = v2[-1][0xc];
          v188 = v2[-1][0xd];
          v189 = v2[-1][0xe];
          v190 = v2[-1][0xf];
          v150 = -(v2[-2][0xb] == 's');
          v151 = -(v2[-2][0xc] == 's');
          v152 = -(v2[-2][0xd] == 's');
          v153 = -(v2[-2][0xe] == 's');
          v154 = -(v2[-2][0xf] == 's');
          v155 = -(v2[-1][0] == 's');
          v156 = -(v2[-1][1] == 's');
          v157 = -(v2[-1][2] == 's');
          v158 = -(v2[-1][3] == 's');
          v50[0] = -(v2[-2][0] == '/') & -(v2[-2][4] == 's');
          v50[1] = -(v2[-2][1] == '/') & -(v2[-2][5] == 's');
          v50[2] = -(v2[-2][2] == '/') & -(v2[-2][6] == 's');
          v50[3] = -(v2[-2][3] == '/') & -(v2[-2][7] == 's');
          v50[4] = -(v2[-2][4] == '/') & -(v2[-2][8] == 's');
          v50[5] = -(v2[-2][5] == '/') & -(v2[-2][9] == 's');
          v50[6] = -(v2[-2][6] == '/') & -(v2[-2][10] == 's');
          v50[7] = -(v2[-2][7] == '/') & v150;
          v50[8] = -(v2[-2][8] == '/') & v151;
          v50[9] = -(v2[-2][9] == '/') & v152;
          v50[10] = -(v2[-2][10] == '/') & v153;
          v50[0xb] = -(v2[-2][0xb] == '/') & v154;
          v50[0xc] = -(v2[-2][0xc] == '/') & v155;
          v50[0xd] = -(v2[-2][0xd] == '/') & v156;
          v50[0xe] = -(v2[-2][0xe] == '/') & v157;
          v50[0xf] = -(v2[-2][0xf] == '/') & v158;
          v191 = v2[-1][4];
          v192 = v2[-1][5];
          v193 = v2[-1][6];
          v194 = v2[-1][7];
          v195 = v2[-1][8];
          v196 = v2[-1][9];
          v197 = v2[-1][10];
          v198 = v2[-1][0xb];
          v199 = v2[-1][0xc];
          v200 = v2[-1][0xd];
          v201 = v2[-1][0xe];
          v202 = v2[-1][0xf];
          v203 = (*v2)[0];
          v204 = (*v2)[1];
          v205 = (*v2)[2];
          v206 = (*v2)[3];
          *(unsigned __int128 *)v61 = *v2;
          *(unsigned __int128 *)v4 = v2[1];
          v159 = (*v2)[4];
          v160 = (*v2)[5];
          v161 = (*v2)[6];
          v162 = (*v2)[7];
          v163 = (*v2)[8];
          v164 = (*v2)[9];
          v165 = (*v2)[10];
          v166 = (*v2)[0xb];
          v167 = (*v2)[0xc];
          v168 = (*v2)[0xd];
          v169 = (*v2)[0xe];
          v170 = (*v2)[0xf];
          v171 = v2[1][0];
          v172 = v2[1][1];
          v173 = v2[1][2];
          v174 = v2[1][3];
          *(unsigned __int128 *)v3 = *(char (*)[16])&v2[1][4];
          v149._1_15_ = SUB1615(ZEXT916(CONCAT18(v158,CONCAT17(v157,CONCAT16(v156,CONCAT15(v155,CONCAT14(v154,CONCAT13(v153,CONCAT12(v152,CONCAT11(v151,v150))))))))) << 0x38,1);
          v149[0] = NEON_umaxv(*(unsigned __int128 *)v50,1);
          if (SUB164(*(unsigned __int128 *)v149,0) & 1) { // branch-flip
            v54 = v50[0] & v8;
            v65[1] = v50[1] & v9;
            v65[2] = v50[2] & v10;
            v65[3] = v50[3] & v11;
            v65[4] = v50[4] & v12;
            v65[5] = v50[5] & v13;
            v65[6] = v50[6] & v14;
            v65[7] = v50[7] & v15;
            v65[8] = v50[8] & v16;
            v65[9] = v50[9] & v17;
            v65[10] = v50[10] & v18;
            v65[0xb] = v50[0xb] & v19;
            v65[0xc] = v50[0xc] & v20;
            v65[0xd] = v50[0xd] & v21;
            v65[0xe] = v50[0xe] & v22;
            v65[0xf] = v50[0xf] & v23;
            *(unsigned __int128 *)v50 = NEON_ext(*(unsigned __int128 *)v65,*(unsigned __int128 *)v65,8,1);
            *(int *)v77 = (unsigned int)v65[1] << 0x10;
            v77._5_11_ = SUB1611(*(unsigned __int128 *)v65,5);
            v77[4] = v65[2];
            v90._7_9_ = SUB169(*(unsigned __int128 *)v65,7);
            v90._0_6_ = SUB166(*(unsigned __int128 *)v77,0);
            v90[6] = v65[3];
            v102._9_7_ = SUB167(*(unsigned __int128 *)v65,9);
            *(unsigned long *)v102 = SUB168(*(unsigned __int128 *)v90,0);
            v102[8] = v65[4];
            v115._11_5_ = SUB165(*(unsigned __int128 *)v65,0xb);
            v115._0_10_ = SUB1610(*(unsigned __int128 *)v102,0);
            v115[10] = v65[5];
            v127._13_3_ = SUB163(*(unsigned __int128 *)v65,0xd);
            v127._0_12_ = SUB1612(*(unsigned __int128 *)v115,0);
            v127[0xc] = v65[6];
            v139._0_14_ = SUB1614(*(unsigned __int128 *)v127,0);
            v139[0xe] = v65[7];
            v139[0xf] = v65[0xf];
            v66._2_14_ = SUB1614(*(unsigned __int128 *)v139,2);
            *(short *)v66 = CONCAT11(SUB161(*(unsigned __int128 *)v50,0),v54);
            v78._4_12_ = SUB1612(*(unsigned __int128 *)v139,4);
            *(unsigned int *)v78 = CONCAT13(SUB161(*(unsigned __int128 *)v50,1),SUB163(*(unsigned __int128 *)v66,0));
            v89._6_10_ = SUB1610(*(unsigned __int128 *)v139,6);
            v89._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v50,2),SUB165(*(unsigned __int128 *)v78,0));
            *(unsigned long *)&v101[8] = SUB168(*(unsigned __int128 *)v139,8);
            *(unsigned long *)v101 = CONCAT17(SUB161(*(unsigned __int128 *)v50,3),SUB167(*(unsigned __int128 *)v89,0));
            v109._10_6_ = SUB166(*(unsigned __int128 *)v139,10);
            v109._0_9_ = SUB169(*(unsigned __int128 *)v101,0);
            v109[9] = SUB161(*(unsigned __int128 *)v50,4);
            *(unsigned int *)&v121[0xc] = SUB164(*(unsigned __int128 *)v139,0xc);
            v121._0_11_ = SUB1611(*(unsigned __int128 *)v109,0);
            v121[0xb] = SUB161(*(unsigned __int128 *)v50,5);
            *(unsigned short *)&v133[0xe] = SUB162(*(unsigned __int128 *)v139,0xe);
            v133._0_13_ = SUB1613(*(unsigned __int128 *)v121,0);
            v133[0xd] = SUB161(*(unsigned __int128 *)v50,6);
            v145._0_15_ = SUB1615(*(unsigned __int128 *)v133,0);
            v145[0xf] = SUB161(*(unsigned __int128 *)v50,7);
            v46 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&v24,v40,(unsigned short)(*(short *)v66 + (short)((unsigned int)*(unsigned int *)v78 >> 0x10) + (short)((undefined6)v89._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v101 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v50,4),v65[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v50,5),v65[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v50,6),v65[6]) + SUB162(*(unsigned __int128 *)v145,0xe)),0);
          }
          else {
            v46 = 0;
          }
          v51 = -(v175 == '/') & -(v191 == 's') & v8;
          v58[1] = -(v176 == '/') & -(v192 == 's') & v9;
          v58[2] = -(v177 == '/') & -(v193 == 's') & v10;
          v58[3] = -(v178 == '/') & -(v194 == 's') & v11;
          v58[4] = -(v179 == '/') & -(v195 == 's') & v12;
          v58[5] = -(v180 == '/') & -(v196 == 's') & v13;
          v58[6] = -(v181 == '/') & -(v197 == 's') & v14;
          v58[7] = -(v182 == '/') & -(v198 == 's') & v15;
          v58[8] = -(v183 == '/') & -(v199 == 's') & v16;
          v58[9] = -(v184 == '/') & -(v200 == 's') & v17;
          v58[10] = -(v185 == '/') & -(v201 == 's') & v18;
          v58[0xb] = -(v186 == '/') & -(v202 == 's') & v19;
          v58[0xc] = -(v187 == '/') & -(v203 == 's') & v20;
          v58[0xd] = -(v188 == '/') & -(v204 == 's') & v21;
          v58[0xe] = -(v189 == '/') & -(v205 == 's') & v22;
          v58[0xf] = -(v190 == '/') & -(v206 == 's') & v23;
          *(unsigned __int128 *)v50 = NEON_ext(*(unsigned __int128 *)v58,*(unsigned __int128 *)v58,8,1);
          *(int *)v71 = (unsigned int)v58[1] << 0x10;
          v71._5_11_ = SUB1611(*(unsigned __int128 *)v58,5);
          v71[4] = v58[2];
          v84._7_9_ = SUB169(*(unsigned __int128 *)v58,7);
          v84._0_6_ = SUB166(*(unsigned __int128 *)v71,0);
          v84[6] = v58[3];
          v96._9_7_ = SUB167(*(unsigned __int128 *)v58,9);
          *(unsigned long *)v96 = SUB168(*(unsigned __int128 *)v84,0);
          v96[8] = v58[4];
          v112._11_5_ = SUB165(*(unsigned __int128 *)v58,0xb);
          v112._0_10_ = SUB1610(*(unsigned __int128 *)v96,0);
          v112[10] = v58[5];
          v124._13_3_ = SUB163(*(unsigned __int128 *)v58,0xd);
          v124._0_12_ = SUB1612(*(unsigned __int128 *)v112,0);
          v124[0xc] = v58[6];
          v136._0_14_ = SUB1614(*(unsigned __int128 *)v124,0);
          v136[0xe] = v58[7];
          v136[0xf] = v58[0xf];
          v59._2_14_ = SUB1614(*(unsigned __int128 *)v136,2);
          *(short *)v59 = CONCAT11(SUB161(*(unsigned __int128 *)v50,0),v51);
          v72._4_12_ = SUB1612(*(unsigned __int128 *)v136,4);
          *(unsigned int *)v72 = CONCAT13(SUB161(*(unsigned __int128 *)v50,1),SUB163(*(unsigned __int128 *)v59,0));
          v83._6_10_ = SUB1610(*(unsigned __int128 *)v136,6);
          v83._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v50,2),SUB165(*(unsigned __int128 *)v72,0));
          *(unsigned long *)&v95[8] = SUB168(*(unsigned __int128 *)v136,8);
          *(unsigned long *)v95 = CONCAT17(SUB161(*(unsigned __int128 *)v50,3),SUB167(*(unsigned __int128 *)v83,0));
          v106._10_6_ = SUB166(*(unsigned __int128 *)v136,10);
          v106._0_9_ = SUB169(*(unsigned __int128 *)v95,0);
          v106[9] = SUB161(*(unsigned __int128 *)v50,4);
          *(unsigned int *)&v118[0xc] = SUB164(*(unsigned __int128 *)v136,0xc);
          v118._0_11_ = SUB1611(*(unsigned __int128 *)v106,0);
          v118[0xb] = SUB161(*(unsigned __int128 *)v50,5);
          *(unsigned short *)&v130[0xe] = SUB162(*(unsigned __int128 *)v136,0xe);
          v130._0_13_ = SUB1613(*(unsigned __int128 *)v118,0);
          v130[0xd] = SUB161(*(unsigned __int128 *)v50,6);
          v142._0_15_ = SUB1615(*(unsigned __int128 *)v130,0);
          v142[0xf] = SUB161(*(unsigned __int128 *)v50,7);
          v60 = *(short *)v59 + (short)((unsigned int)*(unsigned int *)v72 >> 0x10) + (short)((undefined6)v83._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v95 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v50,4),v58[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v50,5),v58[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v50,6),v58[6]) + SUB162(*(unsigned __int128 *)v142,0xe);
          if (v60)
            v46 = (unsigned int)v46 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&v24,v40 + 0x10,(unsigned short)v60,v46);
          v52 = -(SUB161(*(unsigned __int128 *)v61,0) == '/') & -(v159 == 's') & v8;
          v61[1] = -(SUB161(*(unsigned __int128 *)v61,1) == '/') & -(v160 == 's') & v9;
          v61[2] = -(SUB161(*(unsigned __int128 *)v61,2) == '/') & -(v161 == 's') & v10;
          v61[3] = -(SUB161(*(unsigned __int128 *)v61,3) == '/') & -(v162 == 's') & v11;
          v61[4] = -(SUB161(*(unsigned __int128 *)v61,4) == '/') & -(v163 == 's') & v12;
          v61[5] = -(SUB161(*(unsigned __int128 *)v61,5) == '/') & -(v164 == 's') & v13;
          v61[6] = -(SUB161(*(unsigned __int128 *)v61,6) == '/') & -(v165 == 's') & v14;
          v61[7] = -(SUB161(*(unsigned __int128 *)v61,7) == '/') & -(v166 == 's') & v15;
          v61[8] = -(SUB161(*(unsigned __int128 *)v61,8) == '/') & -(v167 == 's') & v16;
          v61[9] = -(SUB161(*(unsigned __int128 *)v61,9) == '/') & -(v168 == 's') & v17;
          v61[10] = -(SUB161(*(unsigned __int128 *)v61,10) == '/') & -(v169 == 's') & v18;
          v61[0xb] = -(SUB161(*(unsigned __int128 *)v61,0xb) == '/') & -(v170 == 's') & v19;
          v61[0xc] = -(SUB161(*(unsigned __int128 *)v61,0xc) == '/') & -(v171 == 's') & v20;
          v61[0xd] = -(SUB161(*(unsigned __int128 *)v61,0xd) == '/') & -(v172 == 's') & v21;
          v61[0xe] = -(SUB161(*(unsigned __int128 *)v61,0xe) == '/') & -(v173 == 's') & v22;
          v61[0xf] = -(SUB161(*(unsigned __int128 *)v61,0xf) == '/') & -(v174 == 's') & v23;
          *(unsigned __int128 *)v50 = NEON_ext(*(unsigned __int128 *)v61,*(unsigned __int128 *)v61,8,1);
          *(int *)v73 = (unsigned int)v61[1] << 0x10;
          v73._5_11_ = SUB1611(*(unsigned __int128 *)v61,5);
          v73[4] = v61[2];
          v86._7_9_ = SUB169(*(unsigned __int128 *)v61,7);
          v86._0_6_ = SUB166(*(unsigned __int128 *)v73,0);
          v86[6] = v61[3];
          v98._9_7_ = SUB167(*(unsigned __int128 *)v61,9);
          *(unsigned long *)v98 = SUB168(*(unsigned __int128 *)v86,0);
          v98[8] = v61[4];
          v113._11_5_ = SUB165(*(unsigned __int128 *)v61,0xb);
          v113._0_10_ = SUB1610(*(unsigned __int128 *)v98,0);
          v113[10] = v61[5];
          v125._13_3_ = SUB163(*(unsigned __int128 *)v61,0xd);
          v125._0_12_ = SUB1612(*(unsigned __int128 *)v113,0);
          v125[0xc] = v61[6];
          v137._0_14_ = SUB1614(*(unsigned __int128 *)v125,0);
          v137[0xe] = v61[7];
          v137[0xf] = v61[0xf];
          v62._2_14_ = SUB1614(*(unsigned __int128 *)v137,2);
          *(short *)v62 = CONCAT11(SUB161(*(unsigned __int128 *)v50,0),v52);
          v74._4_12_ = SUB1612(*(unsigned __int128 *)v137,4);
          *(unsigned int *)v74 = CONCAT13(SUB161(*(unsigned __int128 *)v50,1),SUB163(*(unsigned __int128 *)v62,0));
          v85._6_10_ = SUB1610(*(unsigned __int128 *)v137,6);
          v85._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v50,2),SUB165(*(unsigned __int128 *)v74,0));
          *(unsigned long *)&v97[8] = SUB168(*(unsigned __int128 *)v137,8);
          *(unsigned long *)v97 = CONCAT17(SUB161(*(unsigned __int128 *)v50,3),SUB167(*(unsigned __int128 *)v85,0));
          v107._10_6_ = SUB166(*(unsigned __int128 *)v137,10);
          v107._0_9_ = SUB169(*(unsigned __int128 *)v97,0);
          v107[9] = SUB161(*(unsigned __int128 *)v50,4);
          *(unsigned int *)&v119[0xc] = SUB164(*(unsigned __int128 *)v137,0xc);
          v119._0_11_ = SUB1611(*(unsigned __int128 *)v107,0);
          v119[0xb] = SUB161(*(unsigned __int128 *)v50,5);
          *(unsigned short *)&v131[0xe] = SUB162(*(unsigned __int128 *)v137,0xe);
          v131._0_13_ = SUB1613(*(unsigned __int128 *)v119,0);
          v131[0xd] = SUB161(*(unsigned __int128 *)v50,6);
          v143._0_15_ = SUB1615(*(unsigned __int128 *)v131,0);
          v143[0xf] = SUB161(*(unsigned __int128 *)v50,7);
          v60 = *(short *)v62 + (short)((unsigned int)*(unsigned int *)v74 >> 0x10) + (short)((undefined6)v85._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v97 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v50,4),v61[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v50,5),v61[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v50,6),v61[6]) + SUB162(*(unsigned __int128 *)v143,0xe);
          if (v60)
            v46 = (unsigned int)v46 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&v24,v40 + 0x20,(unsigned short)v60,v46);
          v53 = -(SUB161(*(unsigned __int128 *)v4,0) == '/') & -(SUB161(*(unsigned __int128 *)v3,0) == 's') & v8;
          v63[1] = -(SUB161(*(unsigned __int128 *)v4,1) == '/') & -(SUB161(*(unsigned __int128 *)v3,1) == 's') & v9;
          v63[2] = -(SUB161(*(unsigned __int128 *)v4,2) == '/') & -(SUB161(*(unsigned __int128 *)v3,2) == 's') & v10;
          v63[3] = -(SUB161(*(unsigned __int128 *)v4,3) == '/') & -(SUB161(*(unsigned __int128 *)v3,3) == 's') & v11;
          v63[4] = -(SUB161(*(unsigned __int128 *)v4,4) == '/') & -(SUB161(*(unsigned __int128 *)v3,4) == 's') & v12;
          v63[5] = -(SUB161(*(unsigned __int128 *)v4,5) == '/') & -(SUB161(*(unsigned __int128 *)v3,5) == 's') & v13;
          v63[6] = -(SUB161(*(unsigned __int128 *)v4,6) == '/') & -(SUB161(*(unsigned __int128 *)v3,6) == 's') & v14;
          v63[7] = -(SUB161(*(unsigned __int128 *)v4,7) == '/') & -(SUB161(*(unsigned __int128 *)v3,7) == 's') & v15;
          v63[8] = -(SUB161(*(unsigned __int128 *)v4,8) == '/') & -(SUB161(*(unsigned __int128 *)v3,8) == 's') & v16;
          v63[9] = -(SUB161(*(unsigned __int128 *)v4,9) == '/') & -(SUB161(*(unsigned __int128 *)v3,9) == 's') & v17;
          v63[10] = -(SUB161(*(unsigned __int128 *)v4,10) == '/') & -(SUB161(*(unsigned __int128 *)v3,10) == 's') & v18;
          v63[0xb] = -(SUB161(*(unsigned __int128 *)v4,0xb) == '/') & -(SUB161(*(unsigned __int128 *)v3,0xb) == 's') & v19;
          v63[0xc] = -(SUB161(*(unsigned __int128 *)v4,0xc) == '/') & -(SUB161(*(unsigned __int128 *)v3,0xc) == 's') & v20;
          v63[0xd] = -(SUB161(*(unsigned __int128 *)v4,0xd) == '/') & -(SUB161(*(unsigned __int128 *)v3,0xd) == 's') & v21;
          v63[0xe] = -(SUB161(*(unsigned __int128 *)v4,0xe) == '/') & -(SUB161(*(unsigned __int128 *)v3,0xe) == 's') & v22;
          v63[0xf] = -(SUB161(*(unsigned __int128 *)v4,0xf) == '/') & -(SUB161(*(unsigned __int128 *)v3,0xf) == 's') & v23;
          *(unsigned __int128 *)v4 = NEON_ext(*(unsigned __int128 *)v63,*(unsigned __int128 *)v63,8,1);
          *(int *)v75 = (unsigned int)v63[1] << 0x10;
          v75._5_11_ = SUB1611(*(unsigned __int128 *)v63,5);
          v75[4] = v63[2];
          v88._7_9_ = SUB169(*(unsigned __int128 *)v63,7);
          v88._0_6_ = SUB166(*(unsigned __int128 *)v75,0);
          v88[6] = v63[3];
          v100._9_7_ = SUB167(*(unsigned __int128 *)v63,9);
          *(unsigned long *)v100 = SUB168(*(unsigned __int128 *)v88,0);
          v100[8] = v63[4];
          v114._11_5_ = SUB165(*(unsigned __int128 *)v63,0xb);
          v114._0_10_ = SUB1610(*(unsigned __int128 *)v100,0);
          v114[10] = v63[5];
          v126._13_3_ = SUB163(*(unsigned __int128 *)v63,0xd);
          v126._0_12_ = SUB1612(*(unsigned __int128 *)v114,0);
          v126[0xc] = v63[6];
          v138._0_14_ = SUB1614(*(unsigned __int128 *)v126,0);
          v138[0xe] = v63[7];
          v138[0xf] = v63[0xf];
          v64._2_14_ = SUB1614(*(unsigned __int128 *)v138,2);
          *(short *)v64 = CONCAT11(SUB161(*(unsigned __int128 *)v4,0),v53);
          v76._4_12_ = SUB1612(*(unsigned __int128 *)v138,4);
          *(unsigned int *)v76 = CONCAT13(SUB161(*(unsigned __int128 *)v4,1),SUB163(*(unsigned __int128 *)v64,0));
          v87._6_10_ = SUB1610(*(unsigned __int128 *)v138,6);
          v87._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v4,2),SUB165(*(unsigned __int128 *)v76,0));
          *(unsigned long *)&v99[8] = SUB168(*(unsigned __int128 *)v138,8);
          *(unsigned long *)v99 = CONCAT17(SUB161(*(unsigned __int128 *)v4,3),SUB167(*(unsigned __int128 *)v87,0));
          v108._10_6_ = SUB166(*(unsigned __int128 *)v138,10);
          v108._0_9_ = SUB169(*(unsigned __int128 *)v99,0);
          v108[9] = SUB161(*(unsigned __int128 *)v4,4);
          *(unsigned int *)&v120[0xc] = SUB164(*(unsigned __int128 *)v138,0xc);
          v120._0_11_ = SUB1611(*(unsigned __int128 *)v108,0);
          v120[0xb] = SUB161(*(unsigned __int128 *)v4,5);
          *(unsigned short *)&v132[0xe] = SUB162(*(unsigned __int128 *)v138,0xe);
          v132._0_13_ = SUB1613(*(unsigned __int128 *)v120,0);
          v132[0xd] = SUB161(*(unsigned __int128 *)v4,6);
          v144._0_15_ = SUB1615(*(unsigned __int128 *)v132,0);
          v144[0xf] = SUB161(*(unsigned __int128 *)v4,7);
          v60 = *(short *)v64 + (short)((unsigned int)*(unsigned int *)v76 >> 0x10) + (short)((undefined6)v87._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v99 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v4,4),v63[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v4,5),v63[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v4,6),v63[6]) + SUB162(*(unsigned __int128 *)v144,0xe);
          if (v60)
            v46 = (unsigned int)v46 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&v24,v40 + 0x30,(unsigned short)v60,v46);
          v30 = v40 + 0x40;
          if (v40 + 0x85U >= v45) break;
          v40 += 0x40;
          v30 = v40;
        } while (!(v46 & 1));
      }
      else {
        v46 = 0;
        v30 = 0;
      }
      v23 = dat_10774e81f;
      v22 = dat_10774e81e;
      v21 = dat_10774e81d;
      v20 = dat_10774e81c;
      v19 = dat_10774e81b;
      v18 = dat_10774e81a;
      v17 = dat_10774e819;
      v16 = dat_10774e818;
      v15 = dat_10774e817;
      v14 = dat_10774e816;
      v13 = dat_10774e815;
      v12 = dat_10774e814;
      v11 = dat_10774e813;
      v10 = dat_10774e812;
      v9 = dat_10774e811;
      v8 = dat_10774e810;
      if ((!(v46 & 1)) && (v30 + 0x15U < v45)) {
        do {
          v31 = (char *)(a0 + v29 + v30);
          v47[0] = -(*v31 == '/') & -(v31[4] == 's');
          v47[1] = -(v31[1] == '/') & -(v31[5] == 's');
          v47[2] = -(v31[2] == '/') & -(v31[6] == 's');
          v47[3] = -(v31[3] == '/') & -(v31[7] == 's');
          v47[4] = -(v31[4] == '/') & -(v31[8] == 's');
          v47[5] = -(v31[5] == '/') & -(v31[9] == 's');
          v47[6] = -(v31[6] == '/') & -(v31[10] == 's');
          v47[7] = -(v31[7] == '/') & -(v31[0xb] == 's');
          v47[8] = -(v31[8] == '/') & -(v31[0xc] == 's');
          v47[9] = -(v31[9] == '/') & -(v31[0xd] == 's');
          v47[10] = -(v31[10] == '/') & -(v31[0xe] == 's');
          v47[0xb] = -(v31[0xb] == '/') & -(v31[0xf] == 's');
          v47[0xc] = -(v31[0xc] == '/') & -(v31[0x10] == 's');
          v47[0xd] = -(v31[0xd] == '/') & -(v31[0x11] == 's');
          v47[0xe] = -(v31[0xe] == '/') & -(v31[0x12] == 's');
          v47[0xf] = -(v31[0xf] == '/') & -(v31[0x13] == 's');
          v147._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v31[0x13] == 's'),CONCAT17(-(v31[0x12] == 's'),CONCAT16(-(v31[0x11] == 's'),CONCAT15(-(v31[0x10] == 's'),CONCAT14(-(v31[0xf] == 's'),CONCAT13(-(v31[0xe] == 's'),CONCAT12(-(v31[0xd] == 's'),CONCAT11(-(v31[0xc] == 's'),-(v31[0xb] == 's')))))))))) << 0x38,1);
          v147[0] = NEON_umaxv(*(unsigned __int128 *)v47,1);
          if (SUB164(*(unsigned __int128 *)v147,0) & 1) { // branch-flip
            v48 = v47[0] & v8;
            v56[1] = v47[1] & v9;
            v56[2] = v47[2] & v10;
            v56[3] = v47[3] & v11;
            v56[4] = v47[4] & v12;
            v56[5] = v47[5] & v13;
            v56[6] = v47[6] & v14;
            v56[7] = v47[7] & v15;
            v56[8] = v47[8] & v16;
            v56[9] = v47[9] & v17;
            v56[10] = v47[10] & v18;
            v56[0xb] = v47[0xb] & v19;
            v56[0xc] = v47[0xc] & v20;
            v56[0xd] = v47[0xd] & v21;
            v56[0xe] = v47[0xe] & v22;
            v56[0xf] = v47[0xf] & v23;
            *(unsigned __int128 *)v4 = NEON_ext(*(unsigned __int128 *)v56,*(unsigned __int128 *)v56,8,1);
            *(int *)v69 = (unsigned int)v56[1] << 0x10;
            v69._5_11_ = SUB1611(*(unsigned __int128 *)v56,5);
            v69[4] = v56[2];
            v82._7_9_ = SUB169(*(unsigned __int128 *)v56,7);
            v82._0_6_ = SUB166(*(unsigned __int128 *)v69,0);
            v82[6] = v56[3];
            v94._9_7_ = SUB167(*(unsigned __int128 *)v56,9);
            *(unsigned long *)v94 = SUB168(*(unsigned __int128 *)v82,0);
            v94[8] = v56[4];
            v111._11_5_ = SUB165(*(unsigned __int128 *)v56,0xb);
            v111._0_10_ = SUB1610(*(unsigned __int128 *)v94,0);
            v111[10] = v56[5];
            v123._13_3_ = SUB163(*(unsigned __int128 *)v56,0xd);
            v123._0_12_ = SUB1612(*(unsigned __int128 *)v111,0);
            v123[0xc] = v56[6];
            v135._0_14_ = SUB1614(*(unsigned __int128 *)v123,0);
            v135[0xe] = v56[7];
            v135[0xf] = v56[0xf];
            v57._2_14_ = SUB1614(*(unsigned __int128 *)v135,2);
            *(short *)v57 = CONCAT11(SUB161(*(unsigned __int128 *)v4,0),v48);
            v70._4_12_ = SUB1612(*(unsigned __int128 *)v135,4);
            *(unsigned int *)v70 = CONCAT13(SUB161(*(unsigned __int128 *)v4,1),SUB163(*(unsigned __int128 *)v57,0));
            v81._6_10_ = SUB1610(*(unsigned __int128 *)v135,6);
            v81._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v4,2),SUB165(*(unsigned __int128 *)v70,0));
            *(unsigned long *)&v93[8] = SUB168(*(unsigned __int128 *)v135,8);
            *(unsigned long *)v93 = CONCAT17(SUB161(*(unsigned __int128 *)v4,3),SUB167(*(unsigned __int128 *)v81,0));
            v105._10_6_ = SUB166(*(unsigned __int128 *)v135,10);
            v105._0_9_ = SUB169(*(unsigned __int128 *)v93,0);
            v105[9] = SUB161(*(unsigned __int128 *)v4,4);
            *(unsigned int *)&v117[0xc] = SUB164(*(unsigned __int128 *)v135,0xc);
            v117._0_11_ = SUB1611(*(unsigned __int128 *)v105,0);
            v117[0xb] = SUB161(*(unsigned __int128 *)v4,5);
            *(unsigned short *)&v129[0xe] = SUB162(*(unsigned __int128 *)v135,0xe);
            v129._0_13_ = SUB1613(*(unsigned __int128 *)v117,0);
            v129[0xd] = SUB161(*(unsigned __int128 *)v4,6);
            v141._0_15_ = SUB1615(*(unsigned __int128 *)v129,0);
            v141[0xf] = SUB161(*(unsigned __int128 *)v4,7);
            v46 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&v24,v30,(unsigned short)(*(short *)v57 + (short)((unsigned int)*(unsigned int *)v70 >> 0x10) + (short)((undefined6)v81._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v93 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v4,4),v56[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v4,5),v56[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v4,6),v56[6]) + SUB162(*(unsigned __int128 *)v141,0xe)),0);
          }
          else {
            v46 = 0;
          }
        } while ((v30 + 0x25U < v45) && (v30 = v30 + 0x10, !(v46 & 1)));
      }
      v31 = (char *)(a0 + v29 + (v45 - 0x15));
      v49[0] = -(*v31 == '/') & -(v31[4] == 's');
      v49[1] = -(v31[1] == '/') & -(v31[5] == 's');
      v49[2] = -(v31[2] == '/') & -(v31[6] == 's');
      v49[3] = -(v31[3] == '/') & -(v31[7] == 's');
      v49[4] = -(v31[4] == '/') & -(v31[8] == 's');
      v49[5] = -(v31[5] == '/') & -(v31[9] == 's');
      v49[6] = -(v31[6] == '/') & -(v31[10] == 's');
      v49[7] = -(v31[7] == '/') & -(v31[0xb] == 's');
      v49[8] = -(v31[8] == '/') & -(v31[0xc] == 's');
      v49[9] = -(v31[9] == '/') & -(v31[0xd] == 's');
      v49[10] = -(v31[10] == '/') & -(v31[0xe] == 's');
      v49[0xb] = -(v31[0xb] == '/') & -(v31[0xf] == 's');
      v49[0xc] = -(v31[0xc] == '/') & -(v31[0x10] == 's');
      v49[0xd] = -(v31[0xd] == '/') & -(v31[0x11] == 's');
      v49[0xe] = -(v31[0xe] == '/') & -(v31[0x12] == 's');
      v49[0xf] = -(v31[0xf] == '/') & -(v31[0x13] == 's');
      v148._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v31[0x13] == 's'),CONCAT17(-(v31[0x12] == 's'),CONCAT16(-(v31[0x11] == 's'),CONCAT15(-(v31[0x10] == 's'),CONCAT14(-(v31[0xf] == 's'),CONCAT13(-(v31[0xe] == 's'),CONCAT12(-(v31[0xd] == 's'),CONCAT11(-(v31[0xc] == 's'),-(v31[0xb] == 's')))))))))) << 0x38,1);
      v148[0] = NEON_umaxv(*(unsigned __int128 *)v49,1);
      if (SUB164(*(unsigned __int128 *)v148,0) & 1) { // branch-flip
        v55 = v49[0] & dat_10774e810;
        v67[1] = v49[1] & dat_10774e811;
        v67[2] = v49[2] & dat_10774e812;
        v67[3] = v49[3] & dat_10774e813;
        v67[4] = v49[4] & dat_10774e814;
        v67[5] = v49[5] & dat_10774e815;
        v67[6] = v49[6] & dat_10774e816;
        v67[7] = v49[7] & dat_10774e817;
        v67[8] = v49[8] & dat_10774e818;
        v67[9] = v49[9] & dat_10774e819;
        v67[10] = v49[10] & dat_10774e81a;
        v67[0xb] = v49[0xb] & dat_10774e81b;
        v67[0xc] = v49[0xc] & dat_10774e81c;
        v67[0xd] = v49[0xd] & dat_10774e81d;
        v67[0xe] = v49[0xe] & dat_10774e81e;
        v67[0xf] = v49[0xf] & dat_10774e81f;
        *(unsigned __int128 *)v4 = NEON_ext(*(unsigned __int128 *)v67,*(unsigned __int128 *)v67,8,1);
        *(int *)v79 = (unsigned int)v67[1] << 0x10;
        v79._5_11_ = SUB1611(*(unsigned __int128 *)v67,5);
        v79[4] = v67[2];
        v92._7_9_ = SUB169(*(unsigned __int128 *)v67,7);
        v92._0_6_ = SUB166(*(unsigned __int128 *)v79,0);
        v92[6] = v67[3];
        v104._9_7_ = SUB167(*(unsigned __int128 *)v67,9);
        *(unsigned long *)v104 = SUB168(*(unsigned __int128 *)v92,0);
        v104[8] = v67[4];
        v116._11_5_ = SUB165(*(unsigned __int128 *)v67,0xb);
        v116._0_10_ = SUB1610(*(unsigned __int128 *)v104,0);
        v116[10] = v67[5];
        v128._13_3_ = SUB163(*(unsigned __int128 *)v67,0xd);
        v128._0_12_ = SUB1612(*(unsigned __int128 *)v116,0);
        v128[0xc] = v67[6];
        v140._0_14_ = SUB1614(*(unsigned __int128 *)v128,0);
        v140[0xe] = v67[7];
        v140[0xf] = v67[0xf];
        v68._2_14_ = SUB1614(*(unsigned __int128 *)v140,2);
        *(short *)v68 = CONCAT11(SUB161(*(unsigned __int128 *)v4,0),v55);
        v80._4_12_ = SUB1612(*(unsigned __int128 *)v140,4);
        *(unsigned int *)v80 = CONCAT13(SUB161(*(unsigned __int128 *)v4,1),SUB163(*(unsigned __int128 *)v68,0));
        v91._6_10_ = SUB1610(*(unsigned __int128 *)v140,6);
        v91._0_6_ = CONCAT15(SUB161(*(unsigned __int128 *)v4,2),SUB165(*(unsigned __int128 *)v80,0));
        *(unsigned long *)&v103[8] = SUB168(*(unsigned __int128 *)v140,8);
        *(unsigned long *)v103 = CONCAT17(SUB161(*(unsigned __int128 *)v4,3),SUB167(*(unsigned __int128 *)v91,0));
        v110._10_6_ = SUB166(*(unsigned __int128 *)v140,10);
        v110._0_9_ = SUB169(*(unsigned __int128 *)v103,0);
        v110[9] = SUB161(*(unsigned __int128 *)v4,4);
        *(unsigned int *)&v122[0xc] = SUB164(*(unsigned __int128 *)v140,0xc);
        v122._0_11_ = SUB1611(*(unsigned __int128 *)v110,0);
        v122[0xb] = SUB161(*(unsigned __int128 *)v4,5);
        *(unsigned short *)&v134[0xe] = SUB162(*(unsigned __int128 *)v140,0xe);
        v134._0_13_ = SUB1613(*(unsigned __int128 *)v122,0);
        v134[0xd] = SUB161(*(unsigned __int128 *)v4,6);
        v146._0_15_ = SUB1615(*(unsigned __int128 *)v134,0);
        v146[0xf] = SUB161(*(unsigned __int128 *)v4,7);
        if (!(((unsigned int)v46 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cs8IpwkmZUuEM_11thread_view(&v24,v45 - 0x15,(unsigned short)(*(short *)v68 + (short)((unsigned int)*(unsigned int *)v80 >> 0x10) + (short)((undefined6)v91._0_6_ >> 0x20) + (short)((unsigned long)*(unsigned long *)v103 >> 0x30) + CONCAT11(SUB161(*(unsigned __int128 *)v4,4),v67[4]) + CONCAT11(SUB161(*(unsigned __int128 *)v4,5),v67[5]) + CONCAT11(SUB161(*(unsigned __int128 *)v4,6),v67[6]) + SUB162(*(unsigned __int128 *)v146,0xe)),(unsigned int)v46 & 1)) & 1))
          return 0;
      }
      else if (!(v46 & 1))
        return 0;
    }
    else {
      v45 += 1;
      while (*(int *)v24 != 0x79656b2f || ((short *)v24)[2] != 0x2f73) {
        v24 = (undefined6 *)((long)v24 + 1);
        v45 -= 1;
        if (v45 <= 6)
          return 0;
      }
    }
  }
  else {
    if (v45 != 6)
      return 0;
    v45 = ((unsigned long)*v24 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)*v24 & 0xff00ff00ff00ff) << 8;
    v46 = v45 & 0xffff0000ffff;
    v45 = v46 >> 0x10 | ((v45 & 0xffff0000ffff0000) >> 0x10 | v46 << 0x10) << 0x20;
    v39 = v45 < 0x2f6b6579732f0000;
    if (0x2f6b6579732f0001 <= v45)
      v39 = 0xffffffff;
    if (v39)
      return 0;
  }
  return a0 + v29;
  while (v31 = (char *)(v215 + -1 + v45), v34 = (char *)(v213 + -1 + v211 + v45), v45 = v45 - 1, *v31 == *v34) {
label_1025ff248:
    v29 = v211;
    if (!v45) goto label_1025ff3e0;
  }
  v211 += v209;
label_1025ff1f0:
  v45 = v211 + v40;
  if (v214 <= v45)
    return 0;
  goto label_1025ff1fc;
  while( true ) {
    if (v216 <= v26) goto label_1025ff354;
    v45 = v26;
    if (*(char *)(v215 + v26) != *(char *)(v213 + v211 + v26)) break;
label_1025ff174:
    v26 = v45 - 1;
    v29 = v211;
    if (v45 <= v212) goto label_1025ff3e0;
  }
  v211 += v209;
  v212 = v216 - v209;
label_1025ff114:
  v45 = v211 + v40;
  if (v214 <= v45)
    return 0;
  goto label_1025ff124;
label_1025ff354:
  v45 = 0x109630630;
  *(unsigned __int128 *)v4 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v26,v216);
  v214 = SUB168(*(unsigned __int128 *)v4,8);
  v213 = SUB168(*(unsigned __int128 *)v4,0);
  v207 = v45;
  v39 = v36;
label_1025ff360:
  if (0x800 <= v39) { // branch-flip
    v40 = 3;
    if (0x10000 <= v39)
      v40 = 4;
  }
  else {
    v40 = 2;
  }
label_1025ff38c:
  v207 = v40 + v207;
  if (v207) {
    v25 = v207 == v214;
    if (v214 <= v207) goto label_1025ff3bc;
    v25 = *(char *)(v213 + v207) == '\xc0';
    if (*(char *)(v213 + v207) <= '\xbf') goto label_1025ff3ac;
  }
label_1025ff3c0:
  v29 = v214;
  if (v207 != v214)
    v29 = v207;
  goto label_1025ff3e0;
}
