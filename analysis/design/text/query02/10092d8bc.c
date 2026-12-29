// Generated c pseudocode; not original source.
// Address: 0x10092d8bc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
char (* __RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17apply_merge_innerB17_B17_B17_ECs8hsSsqM5tuH_9delta_app(char (*a0)[16],char (*a1)[16],void *a2,char (*a3)[16],char (*a4)[16],char (*a5)[16],char a6))[16]
{
  char (*v1)[16]; // stack - 0x1128 | stack - 0x1148 | stack - 0x1c48 | stack - 0x1c70 | stack - 0x2140 | stack - 0x25c0 | x11 | x23 | x25
  unsigned long v2; // stack - 0x10b7 | stack - 0xbc0 | x1 | x17 | x9
  undefined4 v3; // stack - 0x10a0 | stack - 0x10b4 | stack - 0x10cc | stack - 0x218c | stack - 0x219c | stack - 0x21a4 | w12
  undefined4 v4; // stack - 0x10ac | stack - 0x219c | w13
  unsigned char v5; // w22
  unsigned char v6; // stack - 0x1180 | w10 | w12 | w13 | w9
  char v7 [16]; // d0 | q0 | stack - 0x109c | stack - 0x10a0 | stack - 0x24a0 | stack - 0x24b0 | stack - 0x29b1 | stack - 0x2b20 | stack - 0x2c30 | x20
  void *v8; // x22
  char v9 [16]; // q0 | stack - 0x10b8 | stack - 0x29a8 | stack - 0x29a9 | stack - 0x29b0 | stack - 0x29b1 | stack - 0x2b31
  char v10 [16]; // q0 | stack - 0x2168
  char v11 [16]; // q0 | stack - 0x1140
  char v12 [16]; // q1 | stack - 0x25af | stack - 0x25b0 | stack - 0xea0
  char v13 [16]; // q0 | q1 | stack - 0x1140 | stack - 0x21a0 | stack - 0x21a8 | stack - 0x2490 | stack - 0x2498 | x8
  char v14 [16]; // q1 | stack - 0x21a4 | stack - 0x21a8 | stack - 0x21af | stack - 0x21b0 | stack - 0xba8
  char v15 [16]; // d0 | q0 | stack - 0x10d0 | stack - 0x21a4 | stack - 0x21a8 | stack - 0x2a18 | stack - 0x2bb0
  char v16 [16]; // q0 | stack - 0x2193 | stack - 0x2197 | stack - 0x2198 | stack - 0x219c | stack - 0x21a0
  char v17 [16]; // q0 | stack - 0x10c1 | stack - 0x10c2 | stack - 0x10c3 | stack - 0x10c4 | stack - 0x10c5 | stack - 0x10c6 | stack - 0x10c7 | stack - 0x10c8 | stack - 0x2500
  char v18 [8]; // d0 | q0 | q1 | stack - 0x10c2 | stack - 0x10c3 | stack - 0x10c4 | stack - 0x10c5 | stack - 0x10c6 | stack - 0x10c7 | stack - 0x10cc | stack - 0x10d0 | stack - 0x21a0 | stack - 0x21b0 | stack - 0x21c0 | stack - 0x24b0 | x20 | x25 | x8 | x9
  char v19 [16]; // q1 | stack - 0x10c1 | stack - 0x10c2 | stack - 0x10c3 | stack - 0x10c4 | stack - 0x10c5 | stack - 0x10c6 | stack - 0x10c7 | stack - 0x10c8 | stack - 0x21c0
  char v20 [16]; // q0 | stack - 0x10c1 | stack - 0x10c2 | stack - 0x10c3 | stack - 0x10c4 | stack - 0x10c5 | stack - 0x10c6 | stack - 0x10c7 | stack - 0x10c8 | stack - 0x29c0
  char (*v21 [2])[16]; // d0 | q0 | stack - 0x10bf | stack - 0x10c0 | stack - 0x2c08 | stack - 0x2c10
  char v22 [16]; // q1 | stack - 0x10b4 | stack - 0x10b8 | stack - 0x10bf | stack - 0x10c0 | stack - 0x24f0
  char v23 [16]; // q1 | stack - 0x10ac | stack - 0x10b0 | stack - 0x10b4 | stack - 0x10b8 | stack - 0x21a8 | stack - 0x2680
  char v24 [16]; // d0 | q2 | stack - 0x25c0 | stack - 0x2b90 | x21
  char v25 [16]; // q0 | stack - 0x109c | stack - 0x10a0 | stack - 0x2198 | stack - 0x2670
  char v26 [16]; // q0 | stack - 0x109c | stack - 0x10a0 | stack - 0x2640
  char v27 [16]; // q0 | stack - 0x109c | stack - 0x10a0 | stack - 0x2bf0
  char v28 [16]; // q1 | q2 | stack - 0x1084 | stack - 0x1088 | stack - 0x2178 | stack - 0x2620 | x8
  char v29 [16]; // q0 | stack - 0x10a8 | stack - 0x21a0 | stack - 0x21a8 | stack - 0x21b0 | stack - 0x21c0 | stack - 0x23c0 | stack - 0x23c8 | stack - 0xea0 | x1:x0
  char v30 [16]; // q1 | stack - 0x2168 | stack - 0x21b0 | stack - 0x2628
  char v31 [16]; // stack - 0x1ca0 | stack - 0x23c8
  char v32 [16]; // stack - 0x23c8
  char v33 [16]; // stack - 0x1b28 | stack - 0x23bf
  int v34; // stack - 0x2197
  undefined3 v35; // stack - 0x218f | stack - 0x219f
  undefined7 v36; // stack - 0x10c7 | stack - 0x21af
  char v37; // stack - 0x2180 | stack - 0x2190 | stack - 0x2198 | stack - 0x21b0 | w12
  unsigned int v38; // stack - 0x2193
  undefined4 v39; // stack - 0x218c
  char v40; // stack - 0x2180 | stack - 0x2198
  undefined7 v41; // stack - 0x217f
  char v42; // stack - 0x2178 | stack - 0x2190 | stack - 0x21a0
  undefined7 v43; // stack - 0x2177
  char v44; // stack - 0x2170 | stack - 0x2180
  int v45; // stack - 0x216f
  undefined3 v46; // stack - 0x216b
  unsigned long v47; // stack - 0x2128 | stack - 0x2130
  unsigned long v48; // stack - 0x2120 | stack - 0x2128
  unsigned long v49; // stack - 0x2118 | stack - 0x2120
  unsigned long v50; // stack - 0x2110 | stack - 0x2118
  unsigned long v51; // stack - 0x2108 | stack - 0x2110
  unsigned long v52; // stack - 0x2100 | stack - 0x2108
  unsigned long v53; // stack - 0x20f8 | stack - 0x2100
  unsigned int v54; // stack - 0x10b8 | stack - 0x1d90 | stack - 0x1eb8 | stack - 0x21a0
  unsigned long v55; // stack - 0x1cb0 | stack - 0x20f8
  unsigned long v56; // stack - 0x1ca8 | stack - 0x1cb0
  unsigned long v57; // stack - 0x1c90 | stack - 0x1ca8
  unsigned long v58; // stack - 0x1c88 | stack - 0x1c90
  unsigned long v59; // stack - 0x1c68 | stack - 0x1c88
  unsigned long v60; // stack - 0x1c60 | stack - 0x1c68
  unsigned long v61; // stack - 0x1c58 | stack - 0x1c60
  unsigned long v62; // stack - 0x1c50 | stack - 0x1c58
  unsigned long v63; // stack - 0x1b18 | stack - 0x1c50
  unsigned long v64; // stack - 0x1b10 | stack - 0x1b18
  unsigned long v65; // stack - 0x1b08 | stack - 0x1b10
  unsigned long v66; // stack - 0x1170 | stack - 0x1b08
  unsigned long v67; // stack - 0x1168 | stack - 0x1170
  unsigned long v68; // stack - 0x1160 | stack - 0x1168
  undefined8 v69; // stack - 0x1150 | stack - 0x1160
  char (*v70)[16]; // stack - 0x1120 | stack - 0x1128 | stack - 0x1148 | stack - 0x1c48 | stack - 0x1c78
  char (*v71)[16]; // stack - 0x10f0 | stack - 0x1118 | stack - 0x1120 | stack - 0x1128 | stack - 0x1148 | stack - 0x1c70 | x8
  undefined8 v72; // stack - 0x1110 | stack - 0x1150
  unsigned long v73; // stack - 0x1108 | stack - 0x1110
  char (*v74)[16]; // stack - 0x10f8 | stack - 0x1100 | stack - 0x1118 | stack - 0x1120 | stack - 0x1148 | x26
  char (*v75)[16]; // stack - 0x10f0 | stack - 0x10f8 | stack - 0x1100 | stack - 0x1118 | stack - 0x1128 | x22
  char (*v76)[16]; // stack - 0x10e0 | stack - 0x10e8 | stack - 0x10f0 | stack - 0x10f8 | stack - 0x1118
  char (*v77)[16]; // stack - 0x10a8 | stack - 0x10e0 | stack - 0x10e8 | stack - 0x10f0 | stack - 0x1100
  undefined4 v78; // stack - 0x10b4 | stack - 0x10cc
  char v79; // stack - 0x10c8 | stack - 0x2170
  undefined7 v80; // stack - 0x10c7
  char v81; // stack - 0x10c0 | stack - 0x10c8 | w21
  undefined7 v82; // stack - 0x10bf | stack - 0x29b8
  unsigned int v83; // stack - 0x10b8 | stack - 0x10d0 | stack - 0x1d90
  undefined4 v84; // stack - 0x10ac | stack - 0x10b4
  unsigned int v85; // stack - 0x10b0 | stack - 0x10b8 | stack - 0x10d0
  undefined4 v86; // stack - 0x10a0 | stack - 0x10ac
  char (*v87)[16]; // stack - 0x1098 | stack - 0x10a8 | stack - 0x10e0 | stack - 0x10e8 | stack - 0x10f8
  undefined4 v88; // stack - 0x109c | stack - 0x10a0
  undefined4 v89; // stack - 0x1084 | stack - 0x109c
  char (*v90)[16]; // stack - 0x1090 | stack - 0x1098 | stack - 0x10a8 | stack - 0x10e0 | stack - 0x10f0 | x22
  char (*v91)[16]; // stack - 0x1080 | stack - 0x1090 | stack - 0x1098 | stack - 0x10a8 | stack - 0x10e8
  int v92; // stack - 0x1088
  unsigned int v93; // stack - 0x1084 | stack - 0xea8
  char (*v94)[16]; // stack - 0x1078 | stack - 0x1080 | stack - 0x1090 | stack - 0x1098 | stack - 0x10e0
  char (*v95)[16]; // stack - 0x1070 | stack - 0x1078 | stack - 0x1080 | stack - 0x1090 | stack - 0x10a8
  char (*v96)[16]; // stack - 0x1050 | stack - 0x1070 | stack - 0x1078 | stack - 0x1080 | stack - 0x1098
  unsigned long v97; // stack - 0x1068 | stack - 0x1108
  unsigned long v98; // stack - 0x1058 | stack - 0x1068
  char (*v99)[16]; // stack - 0x1050 | stack - 0x1070 | stack - 0x1078 | stack - 0x1090 | stack - 0xf70
  unsigned long v100; // stack - 0x1048 | stack - 0x1058
  unsigned long v101; // stack - 0x1040 | stack - 0x1048
  char v102; // stack - 0x1008
  int v103; // stack - 0xfe8
  char v104; // stack - 0xf78
  char (*v105)[16]; // stack - 0x1050 | stack - 0x1070 | stack - 0x1080 | stack - 0xe90 | stack - 0xf70
  unsigned long v106; // stack - 0x1040 | stack - 0xf30
  unsigned long v107; // stack - 0xf20 | stack - 0xf30
  unsigned int v108; // stack - 0xca0 | stack - 0xea8
  char (*v109)[16]; // stack - 0x1050 | stack - 0x1078 | stack - 0xe90 | stack - 0xf70
  unsigned long v110; // stack - 0xe88 | stack - 0xf20
  int v111; // stack - 0xdc8
  undefined4 v112; // stack - 0xca0
  unsigned long v113; // stack - 0x98 | stack - 0xbb8 | stack - 0xe88
  char v114; // stack - 0x90
  unsigned long v115; // stack - 0x80 | stack - 0x98 | stack - 0xb98 | stack - 0xbb8
  char *v116; // stack - 0x1c80
  unsigned long v117; // stack - 0x80 | stack - 0xb88 | stack - 0xb98
  unsigned long v118; // stack - 0x98 | stack - 0xb88
  unsigned long v119; // stack - 0x80 | stack - 0x98
  unsigned int v120; // stack - 0x10b0 | stack - 0xf68
  unsigned int v121; // stack - 0xf68
  long v122; // stack - 0xb90
  unsigned long v123; // stack - 0x80
  char (*v124)[16]; // stack - 0x1070
  char (*v125)[16]; // stack - 0x1050
  char (*v126)[16]; // stack - 0xf70
  unsigned int *v127; // stack - 0xf28
  char (*v128)[16]; // stack - 0xe90
  char v129; // stack - 0x10c0
  undefined8 v130; // stack - 0x23d0 | x22
  char v131 [8]; // stack - 0x21c0 | x25
  unsigned int v132 [2]; // stack - 0x10cc | stack - 0x10d0 | w10 | w8
  char (*v133)[16]; // stack - 0x25c8 | x19 | x21 | x22 | x8
  char (*v134)[16]; // d0 | d2 | stack - 0x10a8 | stack - 0x21b8 | stack - 0x21c0 | stack - 0x23d8 | stack - 0x23e0 | stack - 0x29b8 | stack - 0x29c0 | stack - 0x2a60 | stack - 0x2b40 | stack - 0x2b88 | stack - 0x2c50 | x0 | x1 | x11 | x19 | x22 | x26 | x8
  char v135 [16]; // d0 | q0 | q1 | stack - 0x10d0 | stack - 0x23e0 | stack - 0xba8 | x0 | x12 | x13 | x19 | x22 | x23 | x25 | x26 | x8 | x9
  long v136; // stack - 0x10c0 | stack - 0x2c48 | x8 | x9
  char v137 [16]; // q0 | q1 | stack - 0x2188 | stack - 0x2630 | stack - 0x2c60 | x19 | x24 | x8 | x9
  unsigned long v138; // stack - 0x10b4 | stack - 0x10b7 | stack - 0x10b8 | stack - 0x21a4 | stack - 0x21a8 | stack - 0x29b1 | w8
  unsigned int v139; // stack - 0x10a0
  char v140 [16]; // stack - 0x1d88
  char v141 [17]; // stack - 0x71
  char v142; // stack - 0x25a0
  char v143; // stack - 0x2578
  char v144 [40]; // stack - 0x2550
  char v145 [40]; // stack - 0x2528
  char v146 [40]; // stack - 0x24d8
  char v147 [144]; // stack - 0x20f0
  unsigned int v148 [2]; // stack - 0x1ed0
  char v149 [280]; // stack - 0x1c40
  char v150 [2744]; // stack - 0xb50
  char v151 [280]; // stack - 0x28a8
  char v152 [184]; // stack - 0x2790
  long v153 [9]; // stack - 0x26d8 | x8
  long v154; // d1 | q0 | stack - 0x1060 | stack - 0x2150 | stack - 0x2440 | stack - 0x25f8 | x8
  char (*v155)[16]; // stack - 0x10f0 | stack - 0x1128 | stack - 0x2b20 | x8
  unsigned long v156; // d0 | stack - 0x21b8 | stack - 0x2690
  char v157 [16]; // q0 | stack - 0x24b0 | stack - 0x2c30 | x0 | x8
  char (*v158 [3])[16]; // stack - 0x2be0
  unsigned long v159; // d0 | stack - 0x21b8 | stack - 0x2660
  char (*v160)[16]; // d0 | stack - 0x29c0 | stack - 0x2a60
  unsigned long v161 [6]; // stack - 0xf60
  undefined7 v162; // stack - 0x29a8
  char (*v163)[16]; // d0 | d1 | stack - 0x10f8 | stack - 0x1100 | stack - 0x1120 | stack - 0x21b8 | x0 | x26
  char (*v164)[16]; // d0 | q0 | q1 | stack - 0x10f8 | stack - 0x1100 | stack - 0x1120 | stack - 0x21b8 | stack - 0x2b80 | x0 | x26 | x9
  unsigned long v165; // stack - 0x80 | stack - 0xf20 | stack - 0xf30 | x0 | x22
  long v166; // q0 | stack - 0x1050 | stack - 0x10c1 | stack - 0x10c8 | stack - 0x10e0 | stack - 0x21b8 | stack - 0x29b1 | stack - 0x29b8 | w8 | x0 | x19 | x23 | x25 | x26 | x5 | x8
  char v167 [8]; // stack - 0x10c7 | stack - 0x10c8 | w21
  char (*v168)[16]; // stack - 0x25c0 | x11 | x23 | x25 | x8
  char (*v169)[16]; // stack - 0x2a28
  long v170; // stack - 0x2af8 | x25
  char (*v171)[16]; // d0 | d2 | stack - 0x10a8 | stack - 0x29c0 | stack - 0x29f0 | stack - 0x2b88 | x8
  char v172 [6]; // q0 | stack - 0x1128 | stack - 0x294a | stack - 0x294e | stack - 0x2b1c | stack - 0x2b20 | w10 | w8 | w9 | x8
  long v173; // stack - 0x10bf | stack - 0x10c0 | stack - 0x21af | stack - 0x21b0 | stack - 0x29b8 | stack - 0x2ae8
  unsigned int v174 [2]; // stack - 0x1d78
  long v175 [2]; // stack - 0x1d70
  char v176 [176]; // stack - 0x1d60
  unsigned long v177 [2]; // stack - 0x1ec8
  unsigned int v178 [74]; // stack - 0x1eb8 | w8
  bool v179; // tmpzr | w8 | zr
  undefined8 v180; // d0 | d1 | q0 | stack - 0x1170 | stack - 0x1c68 | stack - 0x2158 | stack - 0x23d0 | stack - 0x23e0 | stack - 0x24b0 | stack - 0x2578 | stack - 0x25a0 | stack - 0x2630 | stack - 0x29b0 | stack - 0x2a18 | stack - 0x2a88 | stack - 0x2bb0 | stack - 0x2c60 | stack - 0x80 | stack - 0xf20 | stack - 0xf30 | x0 | x1 | x19 | x20 | x22 | x24 | x8 | x9
  char (*v181)[16]; // d0 | q0 | stack - 0x1050 | stack - 0x1090 | stack - 0x1098 | stack - 0x10a8 | stack - 0x10c0 | stack - 0x1100 | stack - 0x1118 | stack - 0x2140 | stack - 0x2188 | stack - 0x21b0 | stack - 0x21b8 | stack - 0x23d8 | stack - 0x23e0 | stack - 0x2478 | stack - 0x25c8 | stack - 0x29b8 | stack - 0x29c0 | stack - 0x2c50 | stack - 0x2c58 | stack - 0x2c80 | stack - 0x2c90 | x0 | x10 | x19 | x2 | x20 | x21 | x22 | x23 | x25 | x26 | x27 | x28 | x5 | x8 | x9
  undefined8 v182; // q0 | stack - 0x10d0 | stack - 0x1168 | stack - 0x1c60 | stack - 0x2148 | stack - 0x2158 | stack - 0x23d8 | stack - 0x2630 | stack - 0x2af0 | x0 | x19 | x22 | x23 | x24 | x25 | x26
  char (*v183)[16]; // d0 | q0 | stack - 0x1c48 | stack - 0x1c70 | stack - 0x1c78 | stack - 0x2140 | stack - 0x23d8 | stack - 0x23e0 | stack - 0x25c8 | stack - 0x2608 | stack - 0x2610 | stack - 0x2c50 | stack - 0x2c90 | x0 | x10 | x20 | x21 | x22 | x25 | x26 | x28 | x8 | x9
  char (**v184)[16]; // x0
  char *v185; // x0 | x8
  unsigned int v186; // stack - 0x10d0 | stack - 0x1d90 | stack - 0x1eb8 | w8
  long *v187; // stack - 0x10c8 | stack - 0x23d8 | stack - 0x2c70 | x10 | x11 | x19 | x8 | x9
  char (*v188)[16]; // d0 | stack - 0x10a8 | stack - 0x1c70 | stack - 0x1c78 | stack - 0x2140 | stack - 0x2188 | stack - 0x2610 | stack - 0x29c0 | stack - 0x2c50 | x0 | x19 | x20 | x22 | x25 | x27 | x28 | x8 | x9
  unsigned long v189; // stack - 0x1188 | x0 | x1 | x10 | x11 | x12 | x19 | x23 | x25 | x26 | x8
  char *v190; // x8
  unsigned long *v191; // stack - 0x2c98 | x0 | x11 | x13 | x14 | x23 | x24 | x8
  char *v192; // stack - 0x10d0 | x1 | x20 | x8
  char *v193; // stack - 0x1088 | stack - 0x10b8 | stack - 0x10c8 | stack - 0x10d0 | stack - 0x1c80 | stack - 0x21c0 | stack - 0x29f8 | stack - 0x2b90 | x1 | x19 | x20 | x28 | x8 | x9
  unsigned int v194; // stack - 0x10b0 | stack - 0x10d0 | stack - 0x21a0 | stack - 0x21a8 | stack - 0x2c80 | w8 | w9
  unsigned int v195; // stack - 0x10b0 | stack - 0x10cc | stack - 0x10d0 | stack - 0x21a0 | stack - 0x21a8 | w9
  unsigned long v196; // x10 | x19 | x23 | x24 | x9
  char (*v197)[16]; // stack - 0x10e8 | stack - 0x10f0 | stack - 0x10f8 | stack - 0x1100 | stack - 0x1120 | stack - 0xf70 | x9
  unsigned int v198; // stack - 0x10b0 | stack - 0x10b8 | stack - 0x10d0 | stack - 0xf68 | w10 | w8
  long v199; // stack - 0x10c8 | stack - 0x2150 | stack - 0x2198 | stack - 0x21af | stack - 0x2b20 | stack - 0x2c70 | stack - 0xbc0 | tmp_ldxn | x0 | x1 | x10 | x11 | x13 | x14 | x19 | x22 | x25 | x28 | x8 | x9
  unsigned long *v200; // x10
  unsigned long v201; // x10 | x19 | x23 | x24 | x25 | x8 | x9
  long *v202; // stack - 0x2c70 | x10 | x19
  unsigned long *v203; // x10 | x14 | x19 | x20 | x22 | x8
  unsigned long v204; // x10 | x2 | x24
  unsigned long v205; // x10 | x11
  unsigned int *v206; // x11
  unsigned long *v207; // x10 | x11 | x12 | x8
  long v208; // stack - 0x10bf | stack - 0x23d8 | stack - 0x2ca0 | stack - 0xb90 | stack - 0xbc0 | x0 | x10 | x13 | x15 | x19 | x20 | x21 | x22 | x28 | x8 | x9
  long v209; // stack - 0x21a7 | stack - 0x2ca8 | stack - 0xb90 | x15 | x16
  long *v210; // stack - 0x2c70 | x10 | x19
  char (*v211)[16]; // d0 | d1 | stack - 0x1080 | stack - 0x10a8 | stack - 0x10b8 | stack - 0x10e8 | stack - 0x1100 | stack - 0x1c78 | stack - 0x2140 | stack - 0x2188 | stack - 0x21b8 | stack - 0x23d8 | stack - 0x23e0 | stack - 0x25b8 | stack - 0x25c0 | stack - 0x2610 | stack - 0x29b8 | stack - 0x29c0 | stack - 0x2c50 | stack - 0x2c80 | stack - 0xe90 | x0 | x10 | x11 | x19 | x2 | x20 | x22 | x23 | x25 | x26 | x27 | x28 | x3 | x8 | x9
  unsigned long *v212; // stack - 0x2c60 | x10 | x11 | x12 | x20 | x21 | x8
  undefined8 v213; // stack - 0x10d0 | stack - 0x21c0 | stack - 0x23d0 | stack - 0x29b0 | x20 | x25 | x8
  char v214; // stack - 0x10c0 | stack - 0x10c8 | stack - 0x2198 | stack - 0x21a8 | stack - 0x21b0 | stack - 0x2ae8 | w21 | w8 | w9
  char *v215; // stack - 0x21c0 | stack - 0x2c70 | x1 | x20 | x21 | x28 | x9
  long v216; // stack - 0x10b8 | stack - 0x10d0 | stack - 0x1b10 | stack - 0x1b18 | stack - 0x2150 | stack - 0x21c0 | stack - 0x23d0 | stack - 0x23d8 | stack - 0x2af8 | stack - 0x2c30 | stack - 0x2c38 | tmp_ldxn | x0 | x1 | x10 | x11 | x13 | x19 | x20 | x21 | x22 | x25 | x28 | x3 | x8 | x9
  char (*v217)[16]; // stack - 0x21b8 | stack - 0x21c0 | stack - 0x25c0 | stack - 0xe90 | x23 | x26
  char (*v218)[16]; // stack - 0x10a8 | stack - 0x21b8 | stack - 0x2c60 | stack - 0xe90 | stack - 0xf70 | x0 | x19 | x24 | x25 | x8
  char (*v219)[16]; // d0 | stack - 0x1148 | stack - 0x1c48 | stack - 0x1c70 | stack - 0x1c78 | stack - 0x2188 | stack - 0x25c0 | stack - 0x2610 | stack - 0x2c50 | x10 | x11 | x20 | x22 | x23 | x25 | x28
  char (*v220)[16]; // stack - 0x10f8 | stack - 0x1120 | stack - 0x21b8 | stack - 0x23d8 | x0 | x23 | x26 | x28
  char (*v221)[16]; // stack - 0x10f8 | stack - 0x1100 | stack - 0x1118 | stack - 0x1120 | stack - 0x1128 | stack - 0x1c48 | stack - 0x21b8 | x0 | x26 | x9
  unsigned long v222; // stack - 0x1188 | stack - 0x1b28 | stack - 0x23d0 | x0 | x1 | x11 | x12 | x19 | x23 | x24 | x27 | x8 | x9
  char (*v223)[16]; // d0 | q0 | stack - 0x1090 | stack - 0x1098 | stack - 0x10a8 | stack - 0x10c0 | stack - 0x10f8 | stack - 0x2140 | stack - 0x2188 | stack - 0x23c0 | stack - 0x24a0 | stack - 0x25b8 | stack - 0x25c0 | stack - 0x29a0 | stack - 0x2ac8 | stack - 0x2c50 | stack - 0x2c58 | stack - 0x2c60 | stack - 0x2c78 | stack - 0x2c80 | stack - 0x2cd0 | stack - 0xf70 | x0 | x10 | x12 | x19 | x2 | x21 | x22 | x23 | x24 | x25 | x27 | x3 | x4 | x5 | x8 | x9
  unsigned long v224; // x10 | x19 | x23 | x26 | x28 | x8 | x9
  unsigned int *v225; // stack - 0xf28 | x1 | x28
  char v226 [16]; // d0 | q0
  undefined8 v227; // d1 | q0 | stack - 0x1160 | stack - 0x1c58 | stack - 0x2138 | stack - 0x2148 | stack - 0x23d0 | x26 | x8
  undefined8 v228; // d0 | q1 | stack - 0x1c50 | stack - 0x2130 | stack - 0x2138 | stack - 0x25c0 | stack - 0x2b88 | x21
  char (*v229)[16]; // stack - 0x10c0 | stack - 0x21b8 | stack - 0x2c58 | stack - 0x2c90 | x0 | x10 | x19 | x21 | x22 | x25 | x5 | x8
  long *v230; // stack - 0x10c0 | stack - 0x10c8 | stack - 0x2c88 | x11 | x8 | x9
  char (*v231)[16]; // stack - 0x1098 | stack - 0x10c8 | stack - 0x10d0 | stack - 0x21b8 | stack - 0x23d8 | stack - 0x23e0 | stack - 0x2c50 | stack - 0x2c80 | x0 | x10 | x22 | x26 | x27 | x3 | x8 | x9
  char (*v232)[16]; // stack - 0x2c70 | x0 | x8
  char (*v233)[16]; // stack - 0x10a8 | stack - 0x2c60 | x12 | x21 | x22 | x24 | x8 | x9
  char (*v234)[16]; // stack - 0x21b8 | stack - 0x23d8 | stack - 0x23e0 | stack - 0x29b8 | stack - 0x29c0 | stack - 0x2c50 | x0 | x10 | x2 | x20 | x22 | x23 | x24 | x25 | x26 | x8 | x9
  long v235; // stack - 0x10c8 | stack - 0x10d0 | stack - 0x2c40 | x11 | x8
  long v236; // stack - 0x2c38 | x10 | x20 | x22
  char (*v237)[16]; // stack - 0x1090 | stack - 0x24a0 | stack - 0x2c20 | x8 | x9
  unsigned long v238; // d1 | stack - 0x2c00
  unsigned long v239; // q1 | stack - 0x2bf8
  char (*v240)[16]; // q1 | stack - 0x29a0 | stack - 0x2bc8
  unsigned long v241; // d1 | stack - 0x10c0 | stack - 0x2a08 | stack - 0x2ba0
  unsigned long v242; // q1 | stack - 0x10b8 | stack - 0x2a00 | stack - 0x2b98
  char (*v243)[16]; // d0 | q0 | stack - 0x29e8 | stack - 0x2b80
  char (*v244)[16]; // d1 | d3 | q0 | stack - 0x1098 | stack - 0x29e0 | stack - 0x2b78
  char (*v245)[16]; // d1 | d2 | q1 | q3 | stack - 0x1090 | stack - 0x29d8 | stack - 0x2b70
  char (*v246)[16]; // q1 | q2 | stack - 0x1088 | stack - 0x25a0 | stack - 0x29a0 | stack - 0x29d0 | stack - 0x2b68 | x8 | x9
  char (*v247)[16]; // d0 | stack - 0x29c0 | stack - 0x2b40
  undefined7 v248; // stack - 0x10bf | stack - 0x29b8 | stack - 0x2b38
  char v249; // stack - 0x10b8 | stack - 0x29b1 | stack - 0x2b31
  char v250 [15]; // stack - 0x2b30
  char v251 [10]; // d0 | stack - 0x1120 | stack - 0x2b1a
  char (*v252)[16]; // q0 | stack - 0x1118 | stack - 0x2b10
  unsigned long v253; // stack - 0x1110 | stack - 0x2b08
  unsigned long v254; // stack - 0x1108 | stack - 0x2b00 | x8 | x9
  unsigned long v255; // stack - 0x2af0 | x24
  char v256; // stack - 0x10c0 | stack - 0x2ae8
  char v257 [15]; // stack - 0x2ae7
  char v258; // stack - 0x2ad8
  char v259 [15]; // stack - 0x2ad7
  char (*v260)[16]; // stack - 0x2ac8 | x22
  unsigned long v261; // d0 | stack - 0x23e0 | stack - 0x2ac0
  unsigned long v262; // q0 | stack - 0x23d8 | stack - 0x2ab8
  unsigned long v263; // d1 | stack - 0x23d0 | stack - 0x2ab0
  unsigned long v264; // q1 | stack - 0x23c8 | stack - 0x2aa8
  unsigned long v265; // d0 | stack - 0x23c0 | stack - 0x2aa0
  unsigned long v266; // q0 | stack - 0x23b8 | stack - 0x2a98
  unsigned long v267; // stack - 0x23b0 | stack - 0x2a90 | x8
  undefined8 v268; // stack - 0x24b0 | stack - 0x2a88 | x20
  unsigned long v269; // d0 | stack - 0x2a80
  unsigned long v270; // q0 | stack - 0x2a78
  unsigned long v271; // d0 | stack - 0x2a70
  unsigned long v272; // q0 | stack - 0x2a68
  unsigned long v273; // q0 | stack - 0x29b8 | stack - 0x2a58
  unsigned long v274; // d0 | stack - 0x2a50
  unsigned long v275; // q0 | stack - 0x2a48
  char v276 [16]; // q0 | stack - 0x29a0 | stack - 0x2a40
  char (*v277)[16]; // stack - 0x21b8 | stack - 0x2a20 | x19 | x25
  unsigned long v278; // d0 | stack - 0x2a18 | stack - 0x2bb0
  long v279; // q0 | stack - 0x2a10 | stack - 0x2ba8 | x1
  unsigned long v280; // d1 | stack - 0x10c0 | stack - 0x2a08 | stack - 0x2ba0
  unsigned long v281; // q1 | stack - 0x10b8 | stack - 0x2a00 | stack - 0x2b98
  char *v282; // stack - 0x29f8 | stack - 0x2b90 | x19 | x8
  char (*v283)[16]; // q0 | stack - 0x29e8 | stack - 0x2b80
  char (*v284)[16]; // d1 | d3 | stack - 0x1098 | stack - 0x29e0 | stack - 0x2b78
  char (*v285)[16]; // d2 | q1 | q3 | stack - 0x1090 | stack - 0x29d8 | stack - 0x2b70
  char (*v286)[16]; // q1 | q2 | stack - 0x1088 | stack - 0x29a0 | stack - 0x29d0 | stack - 0x2b68 | x8 | x9
  undefined7 v287; // stack - 0x10bf | stack - 0x29b8
  char v288; // stack - 0x10b8 | stack - 0x29b1
  undefined7 v289; // stack - 0x29b0
  char v290; // stack - 0x29a9
  char v291; // stack - 0x29a1
  char (*v292)[16]; // d0 | q1 | stack - 0x1088 | stack - 0x21b0 | stack - 0x23c0 | stack - 0x24a0 | stack - 0x29a0 | x12 | x8
  unsigned long v293; // d0 | q0 | stack - 0x21a8 | stack - 0x23b8 | stack - 0x2498 | stack - 0x2998 | stack - 0x2bc0
  unsigned long v294; // d1 | q0 | stack - 0x23b0 | stack - 0x2490 | stack - 0x2990 | stack - 0x2bb8
  char (*v295)[16]; // stack - 0x2988
  unsigned long v296; // d0 | stack - 0x2180 | stack - 0x2190 | stack - 0x23a0 | stack - 0x2480 | stack - 0x2980 | x8 | x9
  char (*v297)[16]; // d0 | q0 | stack - 0x2178 | stack - 0x2188 | stack - 0x2398 | stack - 0x2478 | stack - 0x2978 | x11
  char (*v298)[16]; // d0 | d1 | q0 | stack - 0x2170 | stack - 0x2180 | stack - 0x2390 | stack - 0x2470 | stack - 0x2970
  unsigned long v299; // d0 | q0 | q1 | stack - 0x2168 | stack - 0x2388 | stack - 0x2468 | stack - 0x2968
  unsigned long v300; // d0 | q0 | stack - 0x2160 | stack - 0x2380 | stack - 0x2460 | stack - 0x2960
  unsigned long v301; // q0 | stack - 0x2168 | stack - 0x2378 | stack - 0x2458 | stack - 0x2958 | x8 | x9
  char v302; // stack - 0x2370 | stack - 0x2950 | w8 | w9
  unsigned char v303; // stack - 0x294f | w8
  unsigned int v304; // stack - 0x294e | stack - 0x2b20 | w8 | w9
  unsigned short v305; // stack - 0x294a | stack - 0x2b1c | w10 | w8
  unsigned long v306; // q0 | stack - 0x21b0 | stack - 0x2688
  unsigned long v307; // q0 | stack - 0x21b0 | stack - 0x2658
  unsigned long v308; // d1 | stack - 0x21a8 | stack - 0x2650
  unsigned long v309; // q1 | stack - 0x21a0 | stack - 0x2648
  char (*v310)[16]; // d0 | stack - 0x1078 | stack - 0x2610 | x20
  char (*v311)[16]; // q0 | stack - 0x1070 | stack - 0x2608 | x21
  unsigned long v312; // d0 | d1 | stack - 0x1068 | stack - 0x2600
  long v313; // q0 | q1 | stack - 0x1060 | stack - 0x2150 | stack - 0x25f8 | x8
  unsigned long v314; // d0 | d2 | stack - 0x1058 | stack - 0x25f0
  char (*v315)[16]; // q0 | q2 | stack - 0x1050 | stack - 0x25e8
  unsigned long v316; // d0 | stack - 0x1048 | stack - 0x25e0
  unsigned long v317; // q0 | stack - 0x1040 | stack - 0x25d8
  char (*v318)[16]; // d0 | q0 | stack - 0x25b8 | stack - 0x2b80 | x26 | x27 | x9
  char v319; // stack - 0x25b0 | w12
  undefined7 v320; // stack - 0x25af
  char v321; // stack - 0x25a8
  undefined7 v322; // stack - 0x25a7
  int v323; // stack - 0x259f | w16
  undefined3 v324; // stack - 0x259b
  unsigned long v325; // stack - 0x2598 | w9 | x10
  char (*v326)[16]; // d0 | stack - 0x2590 | x10
  char v327; // stack - 0x2588 | w10
  undefined7 v328; // stack - 0x2587
  char v329; // stack - 0x2580
  undefined7 v330; // stack - 0x257f
  int v331; // stack - 0x2577 | w14
  undefined3 v332; // stack - 0x2573
  unsigned long v333; // stack - 0x2570 | w10 | x11
  unsigned long v334; // stack - 0x24e0 | x8
  char (*v335)[16]; // d0 | d1 | q0 | stack - 0x1090 | stack - 0x1118 | stack - 0x21b0 | stack - 0x23c0 | stack - 0x24a0 | stack - 0x29a0 | stack - 0x2b10 | stack - 0x2c20 | x8 | x9
  unsigned long v336; // q0 | q1 | stack - 0x1110 | stack - 0x21a8 | stack - 0x23b8 | stack - 0x2498 | stack - 0x2998 | stack - 0x2b08
  unsigned long v337; // d0 | d1 | stack - 0x1108 | stack - 0x21a0 | stack - 0x23b0 | stack - 0x2490 | stack - 0x2b00 | x8
  char (*v338)[16]; // q0 | stack - 0x2198 | stack - 0x2488
  unsigned long v339; // d0 | d1 | stack - 0x2190 | stack - 0x23a0 | stack - 0x2480 | stack - 0x2980 | x8 | x9
  char (*v340)[16]; // d0 | q0 | q1 | stack - 0x2398 | stack - 0x2478 | stack - 0x2978 | x22 | x8
  char (*v341)[16]; // d0 | d1 | q0 | stack - 0x1080 | stack - 0x2180 | stack - 0x2390 | stack - 0x2470 | stack - 0x2970 | stack - 0x2cb0 | x0 | x1 | x19 | x20 | x22 | x8 | x9
  unsigned long v342; // d0 | q0 | q1 | stack - 0x2178 | stack - 0x2388 | stack - 0x2468 | stack - 0x2968
  unsigned long v343; // d0 | q0 | stack - 0x2170 | stack - 0x2380 | stack - 0x2460 | stack - 0x2960
  unsigned long v344; // q0 | stack - 0x2168 | stack - 0x2378 | stack - 0x2458 | stack - 0x2958 | x8
  unsigned long v345; // d0 | stack - 0x2160 | stack - 0x2450
  unsigned long v346; // q0 | stack - 0x2448
  long v347; // d1 | stack - 0x2440
  unsigned long v348; // q1 | stack - 0x2438
  char (*v349)[16]; // d1 | stack - 0x2430
  unsigned long v350; // q1 | stack - 0x2428
  unsigned long v351; // d0 | stack - 0x2420
  unsigned long v352; // q0 | stack - 0x2418
  unsigned long v353; // d0 | stack - 0x2410
  unsigned long v354; // q0 | stack - 0x2408
  unsigned long v355; // d1 | stack - 0x2400
  unsigned long v356; // q1 | stack - 0x23f8
  unsigned long v357; // d0 | stack - 0x23f0
  unsigned long v358; // q0 | stack - 0x23e8
  char v359 [16]; // d1 | q0 | q1 | stack - 0x10c0 | stack - 0x23d0 | stack - 0xb98 | x1 | x19 | x20 | x21 | x22 | x26 | x27 | x8 | x9
  char v360 [8]; // d0 | q2 | stack - 0x23c0
  unsigned long v361; // q0 | stack - 0x23b8
  char v362 [16]; // d1 | q0 | q1 | stack - 0x1068 | stack - 0x23b0 | stack - 0x2488 | stack - 0x2490 | x8
  unsigned long v363; // d0 | stack - 0x23a0 | stack - 0x2480 | stack - 0x2980 | x8
  char (*v364)[16]; // d0 | q0 | stack - 0x2398 | stack - 0x2478 | stack - 0x2978
  char (*v365)[16]; // d0 | d1 | q0 | stack - 0x2390 | stack - 0x2470 | stack - 0x2970
  unsigned long v366; // d0 | q0 | q1 | stack - 0x2388 | stack - 0x2468 | stack - 0x2968
  unsigned long v367; // d0 | q0 | stack - 0x2380 | stack - 0x2460 | stack - 0x2960
  unsigned long v368; // q0 | stack - 0x2378 | stack - 0x2458 | stack - 0x2958 | x8
  char v369; // stack - 0x2370 | stack - 0x2950 | w8 | w9
  char v370; // stack - 0x10c0 | stack - 0x21b0
  undefined7 v371; // stack - 0x10bf | stack - 0x21af
  unsigned int v372; // stack - 0x10b8 | stack - 0x2198 | stack - 0x21a7 | stack - 0x21a8 | w9
  unsigned int v373; // stack - 0x10b4 | stack - 0x21a4
  unsigned int v374; // stack - 0x10b0 | stack - 0x21a0
  undefined4 v375; // stack - 0x10ac | stack - 0x218c | stack - 0x219c | w12
  char v376; // stack - 0x2198
  int v377; // stack - 0x2197 | w17
  unsigned int v378; // stack - 0x2180 | stack - 0x2190 | stack - 0x2193 | stack - 0x21a0 | w12
  undefined3 v379; // stack - 0x218f | stack - 0x219f
  undefined4 v380; // stack - 0x109c | stack - 0x10ac | stack - 0x218c
  char (*v381)[16]; // d0 | q0 | q1 | stack - 0x1098 | stack - 0x2178 | stack - 0x2188 | stack - 0x2478 | stack - 0x2978 | stack - 0x2988 | x11
  char v382; // stack - 0x2170 | stack - 0x2180 | w11
  undefined7 v383; // stack - 0x217f
  char v384; // stack - 0x2178
  undefined7 v385; // stack - 0x2177
  char v386; // stack - 0x2170
  int v387; // stack - 0x216f | w15
  undefined3 v388; // stack - 0x216b
  char v389 [16]; // d0 | q0 | q1 | stack - 0x2160 | stack - 0x2168 | stack - 0x2450 | stack - 0x2458 | stack - 0x2958 | stack - 0x2960 | stack - 0x2968 | w11 | x9
  unsigned long v390; // d0 | q0 | stack - 0x1068 | stack - 0x2158 | stack - 0x2168 | stack - 0x2448 | stack - 0x2600 | stack - 0x2958 | x9
  unsigned long v391; // d0 | d2 | q1 | stack - 0x1058 | stack - 0x2148 | stack - 0x2438 | stack - 0x25f0
  char (*v392)[16]; // d0 | d1 | q0 | q2 | stack - 0x1050 | stack - 0x2140 | stack - 0x2430 | stack - 0x25e8 | x19 | x8
  unsigned long v393; // d0 | q0 | q1 | stack - 0x1048 | stack - 0x2138 | stack - 0x2428 | stack - 0x25e0
  unsigned long v394; // d0 | q0 | stack - 0x1040 | stack - 0x2130 | stack - 0x2420 | stack - 0x25d8 | x8
  unsigned long v395; // q0 | stack - 0x2128 | stack - 0x2418
  unsigned long v396; // d0 | stack - 0x2120 | stack - 0x2410
  unsigned long v397; // q0 | stack - 0x2118 | stack - 0x2408
  unsigned long v398; // d1 | stack - 0x2110 | stack - 0x2400
  unsigned long v399; // q1 | stack - 0x2108 | stack - 0x23f8
  unsigned long v400; // d0 | stack - 0x2100 | stack - 0x23f0
  unsigned long v401; // q0 | stack - 0x20f8 | stack - 0x23e8
  unsigned long v402; // stack - 0x2060
  unsigned int v403; // stack - 0x1d90
  unsigned long v404; // stack - 0x1cb0
  unsigned long v405; // stack - 0x1ca8
  char v406 [16]; // q0 | stack - 0x1ca0
  unsigned long v407; // stack - 0x1c90
  unsigned long v408; // stack - 0x1c88
  char *v409; // stack - 0x1c80 | x19
  char (*v410)[16]; // d1 | stack - 0x1100 | stack - 0x1c78
  char (*v411)[16]; // q1 | stack - 0x10f8 | stack - 0x1c70
  unsigned long v412; // stack - 0x1c68
  unsigned long v413; // stack - 0x1c60
  unsigned long v414; // stack - 0x1c58
  unsigned long v415; // stack - 0x1c50
  char (*v416)[16]; // stack - 0x1c48
  char v417 [16]; // q0 | stack - 0x1b28 | x10 | x8 | x9
  long v418; // stack - 0x1b18 | x8
  long v419; // stack - 0x1b10
  unsigned long v420; // stack - 0x1b08
  unsigned long v421; // stack - 0x1188 | x0 | x8
  unsigned char v422; // stack - 0x1180 | w8
  unsigned long v423; // d0 | stack - 0x1170
  unsigned long v424; // q0 | stack - 0x1168
  unsigned long v425; // stack - 0x10c0 | stack - 0x1160 | x8
  undefined8 v426; // d0 | stack - 0x1150 | stack - 0x24a8
  char (*v427)[16]; // d1 | q0 | stack - 0x1148 | stack - 0x21b0 | stack - 0x24a0
  char v428 [16]; // q0 | stack - 0x1140
  char (*v429)[16]; // stack - 0x1120 | x26
  char (*v430)[16]; // q0 | stack - 0x1118 | stack - 0x2b10 | x22
  unsigned long v431; // stack - 0x1110 | stack - 0x2b08
  unsigned long v432; // stack - 0x1108 | stack - 0x2b00 | x8
  char (*v433)[16]; // q0 | stack - 0x10f0 | stack - 0x1128 | stack - 0x2b78 | x8
  char (*v434)[16]; // d1 | stack - 0x10e8 | stack - 0x2b70 | x23
  char (*v435)[16]; // q1 | stack - 0x10e0 | stack - 0x25a0 | stack - 0x2b68 | x8 | x9
  unsigned int v436; // stack - 0x10b0 | stack - 0x21a0
  undefined4 v437; // stack - 0x10ac | stack - 0x218c | stack - 0x219c | w13
  char (*v438)[16]; // d0 | d2 | q0 | stack - 0x10a8 | stack - 0x2198 | stack - 0x29c0 | stack - 0x2b88 | stack - 0x2c60 | x22 | x24 | x27 | x8
  undefined4 v439; // stack - 0x109c | stack - 0x218c
  char (*v440)[16]; // d0 | d1 | d3 | q1 | stack - 0x1098 | stack - 0x2188 | stack - 0x29e0 | stack - 0x2b78 | stack - 0x2c28 | x0 | x8
  char (*v441)[16]; // d1 | d2 | q0 | q1 | q3 | stack - 0x1090 | stack - 0x1098 | stack - 0x2180 | stack - 0x24a0 | stack - 0x29d8 | stack - 0x2b70 | stack - 0x2c20 | stack - 0x2c28 | x21 | x27 | x8 | x9
  int v442; // stack - 0x1088 | w8
  unsigned int v443; // stack - 0x1084
  char (*v444)[16]; // d0 | q0 | stack - 0x1080 | stack - 0x2170
  char (*v445)[16]; // d0 | q0 | stack - 0x1078 | stack - 0x2168
  char (*v446)[16]; // d0 | q0 | stack - 0x1070 | stack - 0x2160
  unsigned long v447; // d0 | d1 | q0 | stack - 0x1068 | stack - 0x2158 | stack - 0x23b0 | x8
  long v448; // d1 | q0 | q1 | stack - 0x1060 | stack - 0x2150
  unsigned long v449; // d0 | q1 | stack - 0x1058 | stack - 0x2148
  char (*v450)[16]; // d0 | q0 | stack - 0x1050 | stack - 0x2140 | x19 | x8
  unsigned long v451; // d0 | q0 | stack - 0x1048 | stack - 0x2138
  unsigned long v452; // q0 | stack - 0x1040 | stack - 0x2130 | x8
  char v453; // stack - 0x1008
  int v454; // stack - 0xfe8 | w8
  char v455; // stack - 0xf78
  char (*v456)[16]; // stack - 0xf70 | x10 | x9
  unsigned int v457; // stack - 0xf68 | w8
  unsigned long v458; // stack - 0xf30
  unsigned int *v459; // stack - 0xf28
  unsigned long v460; // stack - 0xf20
  unsigned int v461; // stack - 0xea8
  char v462 [16]; // stack - 0xea0
  char (*v463)[16]; // stack - 0xe90
  unsigned long v464; // stack - 0xe88
  int v465; // stack - 0xdc8 | w8
  unsigned int v466; // stack - 0xca0
  long v467; // stack - 0xbc0 | x8
  unsigned long v468; // stack - 0xbb8
  char v469 [16]; // q0 | stack - 0xba8
  unsigned long v470; // stack - 0x23d0 | stack - 0xb98 | x8
  long v471; // stack - 0xb90 | x8
  unsigned long v472; // stack - 0xb88
  unsigned long v473; // stack - 0x98
  char v474; // stack - 0x90
  
  v448 = 0;
  v402 = 0;
  v136 = 0;
  v235 = 8;
  v236 = 0;
  v216 = 0;
  if (((long *)a2)[5]) {
    v212 = ((unsigned long **)a2)[4];
    v199 = *(long *)&(*a4)[8];
    v191 = &v212[((long *)a2)[5] * 4];
    v187 = *(long **)a4[2];
    v230 = v187;
    if (v199)
      v230 = (long *)&(*a4)[8];
    v229 = (char (*)[16])0x1;
    if (!v187)
      v229 = (char (*)[16])0x2;
    v194 = v199 == 0;
    if (!v187)
      v194 = 1;
    v231 = (char (*)[16])CONCAT44(((unsigned int *)&v231)[1],v194);
    v208 = *(long *)*a5;
    v209 = *(long *)*a4;
    v233 = (char (*)[16])(v208 + 0x28);
    if (v199)
      v229 = NULL;
    do {
      v225 = v132;
      v193 = (char *)0x68;
      v220 = (char (*)[16])v212[2];
      v223 = (char (*)[16])v212[3];
      v181 = (char (*)[16])*v212;
      v211 = (char (*)[16])v212[1];
      v199 = 0;
      if (v220 <= v223)
        v199 = (long)v223 - (long)v220;
      v2 = 0;
      if (v181 <= v211)
        v2 = (long)v211 - (long)v181;
      v133 = v181;
      v168 = v211;
      if (v199 != v2) {
        v185 = "fragment alias source and target ranges have different lengthsselected insertion range splits a UTF-8 characterselected insertion range has incomplete inline backingselected range exceeds insertion extentmerge insertion recipe contains a cycleselected insertion backing is missingselected backing range is reversedmerge insertion recipe does not cover its fragment rangemerge insertion recipe length overflowed||||||| base\n>>>>>>> incoming\n\nselected marker range splits a UTF-8 charactermerge insertion dependency range overflowedmerge insertion blob range overflowedmerge insertion inline range is missingmerge insertion inline range overflowedselected merge inline range is not valid UTF-8imported insertion range splits a UTF-8 charactermerge insertion range overflowedassertion failed: edge.height == self.node.height - 1range start is greater than range end in BTreeSetworktree file inserted overlay is not valid UTF-8invalid worktree text merge identity copyWorktreeTextFile text not loadedcaptured source range overflowedcaptured source does not cover selected bytesassertion failed: self.height > 0merge source backing offset overflowedmerge blob offset overflowedcaptured merge text is not UTF-8planned merge source is not source-backedmerge payload length overflowedaccepted marker range splits a UTF-8 charactermerge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
        v180 = 0x3e;
label_10092f49c:
        v181 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(v185,v180);
label_10092f4a4:
        v166 = (char (*)[16])0x29;
        *(unsigned long *)v18 = 0x10778efc5;
        v371 = (undefined7)((unsigned long)v181 >> 8);
        v370 = (char)v181;
        v132[1] = 0xffffffff;
        v132[0] = 0xffffffff;
        v181 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs8hsSsqM5tuH_9delta_app(v18,v132);
        goto label_100930db4;
      }
      if (!*(unsigned int *)(v208 + 0x20)) {
        v188 = NULL;
label_10092da0c:
        if (v223 <= v188) goto label_10092da14;
        v185 = "fragment alias source range exceeds visible contentfragment alias target range exceeds visible contentfragment alias target range is not fully covered by visible fragmentsfragment alias source and target ranges have different lengthsselected insertion range splits a UTF-8 characterselected insertion range has incomplete inline backingselected range exceeds insertion extentmerge insertion recipe contains a cycleselected insertion backing is missingselected backing range is reversedmerge insertion recipe does not cover its fragment rangemerge insertion recipe length overflowed||||||| base\n>>>>>>> incoming\n\nselected marker range splits a UTF-8 charactermerge insertion dependency range overflowedmerge insertion blob range overflowedmerge insertion inline range is missingmerge insertion inline range overflowedselected merge inline range is not valid UTF-8imported insertion range splits a UTF-8 charactermerge insertion range overflowedassertion failed: edge.height == self.node.height - 1range start is greater than range end in BTreeSetworktree file inserted overlay is not valid UTF-8invalid worktree text merge identity copyWorktreeTextFile text not loadedcaptured source range overflowedcaptured source does not cover selected bytesassertion failed: self.height > 0merge source backing offset overflowedmerge blob offset overflowedcaptured merge text is not UTF-8planned merge source is not source-backedmerge payload length overflowedaccepted marker range splits a UTF-8 charactermerge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
label_10092f498:
        v180 = 0x33;
        goto label_10092f49c;
      }
      v195 = 0;
      v188 = NULL;
      v183 = (char (*)[16])(v208 + 0x28);
      do {
        v219 = &v183[1];
        v195 |= (unsigned int)*(unsigned long *)*v183;
        v188 = (char (*)[16])&(*v188)[*(long *)&(*v183)[8]];
        v183 = v219;
      } while (v219 != &v233[*(unsigned int *)(v208 + 0x20)]);
      if (!(v195 & 1)) goto label_10092da0c;
label_10092da14:
      if (*(unsigned int *)(v209 + 0x20)) { // branch-flip
        v195 = 0;
        v188 = NULL;
        v203 = (unsigned long *)(v209 + 0x28);
        do {
          v200 = &v203[2];
          v195 |= (unsigned int)*v203;
          v188 = (char (*)[16])&(*v188)[v203[1]];
          v203 = v200;
        } while (v200 != (unsigned long *)(v209 + 0x28 + *(unsigned int *)(v209 + 0x20) * 0x10UL));
        if (!(v195 & 1)) goto label_10092da58;
      }
      else {
        v188 = NULL;
label_10092da58:
        if (v188 < v211) {
          v185 = "fragment alias target range exceeds visible contentfragment alias target range is not fully covered by visible fragmentsfragment alias source and target ranges have different lengthsselected insertion range splits a UTF-8 characterselected insertion range has incomplete inline backingselected range exceeds insertion extentmerge insertion recipe contains a cycleselected insertion backing is missingselected backing range is reversedmerge insertion recipe does not cover its fragment rangemerge insertion recipe length overflowed||||||| base\n>>>>>>> incoming\n\nselected marker range splits a UTF-8 charactermerge insertion dependency range overflowedmerge insertion blob range overflowedmerge insertion inline range is missingmerge insertion inline range overflowedselected merge inline range is not valid UTF-8imported insertion range splits a UTF-8 charactermerge insertion range overflowedassertion failed: edge.height == self.node.height - 1range start is greater than range end in BTreeSetworktree file inserted overlay is not valid UTF-8invalid worktree text merge identity copyWorktreeTextFile text not loadedcaptured source range overflowedcaptured source does not cover selected bytesassertion failed: self.height > 0merge source backing offset overflowedmerge blob offset overflowedcaptured merge text is not UTF-8planned merge source is not source-backedmerge payload length overflowedaccepted marker range splits a UTF-8 charactermerge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
          goto label_10092f498;
        }
      }
      if (v220 < v223) {
        *(unsigned __int128 *)v135 = ZEXT816(8) << 0x40;
        *(unsigned long *)&v29[8] = 0;
        *(unsigned long *)v29 = *(unsigned long *)&v359[8];
        *(unsigned __int128 *)v359 = *(unsigned __int128 *)v29 << 0x40;
        if (v194) {
          *(unsigned int *)&v138 = 0;
          v173._1_7_ = (undefined7)((unsigned long)a4 >> 8);
          *(char *)&v173 = (char)a4;
          v3 = 0;
          v132[0] = (unsigned int)v229;
          v167._1_7_ = SUB87((unsigned long)v230 >> 8,0);
          v167[0] = (char)v230;
          __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB19_5delta7DeltaIdENtB17_6LengthNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v132,&v133,1);
          if ((unsigned int)v138) { // branch-flip
            v222 = 0;
            v234 = (char (*)[16])0x8;
            do {
              v189 = (unsigned long)(unsigned int)v138;
              v187 = (long *)(&v173)[v189 * 4];
              if ((((*v187 != 1) || (v201 = (&v138)[v189 * 4], *(unsigned int *)&v187[0x43] <= v201)) || (v132[v189 * 8] & 1)) || (v188 = *(char (**)[16])&v167[v189 * 0x20], v211 <= v188)) break;
              v189 = v187[v201 * 0xd + 0x4d];
              if ((unsigned long)v187[v201 * 0xd + 0x50] <= 1)
                v189 = v187[v201 * 0xd + 0x50];
              if (!v189) {
                v183 = v181; // branch-flip
                if (*(unsigned int *)&v187[v201 * 0xd + 0x44] & 1) {
                  if (v181 <= v188)
                    v183 = v188;
                  v216 = (long)v211 - (long)v183;
                  v219 = v211;
                  if (v183 <= v211 && v216) {
label_10092db88:
                    v371 = (undefined7)((unsigned long)v187[v201 * 0xd + 0x48] >> 8);
                    v370 = v187[v201 * 0xd + 0x48];
                    *(unsigned __int128 *)v29 = *(char (*)[16])&v187[v201 * 0xd + 0x49];
                    v375 = SUB164(*(unsigned __int128 *)v29,0xc);
                    v374 = SUB164(*(unsigned __int128 *)v29,8);
                    v373 = SUB164(*(unsigned __int128 *)v29,4);
                    v372 = SUB164(*(unsigned __int128 *)v29,0);
                    v199 = v187[v201 * 0xd + 0x4b];
                    v378._0_3_ = (undefined3)((unsigned long)v199 >> 0x28);
                    v377 = (unsigned long)v199 >> 8;
                    v376 = v199;
                    v166 = (char (*)[16])v187[v201 * 0xd + 0x47];
                    *(unsigned long *)v18 = (char[8])((long)v183 + (v187[v201 * 0xd + 0x46] - (long)v188));
                    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24aliases_for_mapped_rangeB1q_ECs8hsSsqM5tuH_9delta_app(&v134,a5,v220,(char (*)[16])&(*v220)[v216],v18);
                    v188 = v134;
                    v8 = (void *)CONCAT17(v288,v287);
                    v189 = CONCAT17(v290,v289);
                    if (v189 <= *(unsigned long *)v135 - v222) { // branch-flip
                      if (v189) goto label_10092dbf0;
                    }
                    else {
                      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v135,v222,v189,8,0x78);
                      v234 = (char (*)[16])*(unsigned long *)&v135[8];
                      v222 = *(unsigned long *)v359;
label_10092dbf0:
                      memcpy((void *)((long)v234 + v222 * 0x78),v8,v189 * 0x78);
                    }
                    v222 += v189;
                    *(unsigned long *)v359 = v222;
                    if (v188)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,(long)v188 * 0x78,8);
                    v220 = (char (*)[16])&(*v220)[v216];
                  }
                }
                else {
                  v219 = (char (*)[16])&(*v188)[v187[v201 * 0xd + 0x45]];
                  if (v181 <= v188)
                    v183 = v188;
                  v1 = v211;
                  if (v219 <= v211)
                    v1 = v219;
                  v216 = (long)v1 - (long)v183;
                  if (v183 <= v1 && v216) goto label_10092db88;
                }
                if (v211 <= v219) break;
              }
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v132);
            } while ((unsigned int)v138);
            if (v220 != v223) goto label_10092f4dc;
            v180 = *(unsigned long *)v135;
            v182 = *(unsigned long *)&v135[8];
            v181 = (char (*)[16])*(unsigned long *)&v135[8];
            if (*(unsigned long *)v135 != -1) {
              if (v222 <= (unsigned long)(v136 - v236)) { // branch-flip
                v216 = v236;
                if (v222) goto label_10092dc88;
              }
              else {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v136,v236,v222,8,0x78);
label_10092dc88:
                v216 = v236;
                memcpy((void *)(v235 + v236 * 0x78),(void *)v182,v222 * 0x78);
              }
              v216 += v222;
              if (v180) {
                v236 = v216;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v182,v180 * 0x78,8);
              }
              goto label_10092d99c;
            }
          }
          else {
label_10092f4dc:
            v181 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app("fragment alias target range is not fully covered by visible fragmentsfragment alias source and target ranges have different lengthsselected insertion range splits a UTF-8 characterselected insertion range has incomplete inline backingselected range exceeds insertion extentmerge insertion recipe contains a cycleselected insertion backing is missingselected backing range is reversedmerge insertion recipe does not cover its fragment rangemerge insertion recipe length overflowed||||||| base\n>>>>>>> incoming\n\nselected marker range splits a UTF-8 charactermerge insertion dependency range overflowedmerge insertion blob range overflowedmerge insertion inline range is missingmerge insertion inline range overflowedselected merge inline range is not valid UTF-8imported insertion range splits a UTF-8 charactermerge insertion range overflowedassertion failed: edge.height == self.node.height - 1range start is greater than range end in BTreeSetworktree file inserted overlay is not valid UTF-8invalid worktree text merge identity copyWorktreeTextFile text not loadedcaptured source range overflowedcaptured source does not cover selected bytesassertion failed: self.height > 0merge source backing offset overflowedmerge blob offset overflowedcaptured merge text is not UTF-8planned merge source is not source-backedmerge payload length overflowedaccepted marker range splits a UTF-8 charactermerge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code",0x45);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v135);
            if (*(unsigned long *)v135)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v135[8],*(unsigned long *)v135 * 0x78,8);
          }
          goto label_10092f4a4;
        }
        goto label_1009308e8;
      }
label_10092d99c:
      v212 = &v212[4];
    } while (v212 != v191);
  }
  if (((char *)a2)[0x58]) { // branch-flip
    if (((char *)a2)[0x58] == '\x02') {
      if (!__RINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE21identity_join_appliesB17_B17_B17_ECs8hsSsqM5tuH_9delta_app(a2,a0,a4,a5)) goto label_10092de3c;
      if (v216) {
        v216 *= 0x78;
        v206 = (unsigned int *)(v235 + 0x39);
        do {
          if (((char *)v206)[0x37] == '\x01') {
            v199 = *(long *)&v206[-4];
            v209 = *(long *)&v206[-2];
            v3 = *(unsigned int *)((long)v206 + 3);
            *(char *)&v374 = (char)((unsigned long)v209 >> 0x38);
            v194 = CONCAT31((undefined3)*v206,(char)v374);
            v373 = (unsigned int)((unsigned long)v209 >> 0x18);
            v372._1_3_ = (undefined3)v209;
            *(char *)&v372 = (char)((unsigned long)v199 >> 0x38);
            v371 = (undefined7)v199;
            v208 = *(long *)&v206[6];
            v2 = *(long *)&v206[8];
            v4 = *(unsigned int *)((long)v206 + 0x2b);
            *(char *)&v436 = (char)(v2 >> 0x38);
            v195 = CONCAT31((undefined3)v206[10],(char)v436);
            ((unsigned int *)&v138)[1] = (unsigned int)(v2 >> 0x18);
            v138._1_3_ = (undefined3)v2;
            *(char *)&v138 = (char)((unsigned long)v208 >> 0x38);
            v173._1_7_ = (undefined7)v208;
            if (((((char *)v206)[7] != ((char *)v206)[0x2f]) || (*(long *)((long)v206 + -0x19) != *(long *)((long)v206 + 0xf))) || ((((unsigned char *)v206)[0x17] ^ ((unsigned char *)v206)[-0x11]) & 1)) goto label_10092de3c;
            if (((unsigned char *)v206)[-0x11] & 1) // branch-flip
              v179 = v199 == v208 && v209 == v2;
            else {
              *(char *)&v375 = (char)v3;
              *(char *)&v437 = (char)v4;
              v179 = 0;
              if (v199 == v208 && v209 == v2)
                v179 = CONCAT13((char)v375,(undefined3)*v206) == CONCAT13((char)v437,(undefined3)v206[10]);
            }
            if ((*(long *)((long)v206 + -0x39) != *(long *)((long)v206 + -0x31)) || (!v179)) goto label_10092de3c;
          }
          v206 = &v206[0x1e];
          v216 -= 0x78;
        } while (v216);
      }
    }
    v216 = ((long *)a2)[1];
    v199 = v216 + ((long *)a2)[2] * 0x38;
    v134 = NULL;
    v132[1] = (unsigned int)((unsigned long)v216 >> 0x20);
    v132[0] = (unsigned int)v216;
    v167._1_7_ = SUB87((unsigned long)v199 >> 8,0);
    v167[0] = (char)v199;
    v173._1_7_ = (undefined7)((unsigned long)&v134 >> 8);
    *(char *)&v173 = (char)&v134;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBV_EEINtB2_12SpecFromIterBU_INtNtNtB12_4iter8adapters12GenericShuntINtNtB28_3map3MapINtNtNtB12_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history21WorktreeTextMergeHunkENCINvMsf_NtB3u_13worktree_textINtB4v_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20apply_incoming_hunksB5f_B5f_E0EINtNtB12_6result6ResultNtNtB12_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterCs8hsSsqM5tuH_9delta_app(v18,v132);
    v220 = v166;
    if (v134) {
      v181 = v134;
      if (!*(unsigned long *)v18) goto label_100930db4;
      v216 = (long)*(unsigned long *)v18 << 5;
      v231 = v166;
      goto label_10092e598;
    }
    v181 = v166;
    if (*(unsigned long *)v18 != 0xffffffffffffffff) {
      v233 = (char (*)[16])*(unsigned long *)v18;
      v234 = v166;
      v213 = (char (*)[16])CONCAT71(v371,v370);
      __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v134,a0);
      v223 = *(char (**)[16])*a0;
      v181 = *(char (**)[16])*a5;
      if ((v223 == *(char (**)[16])*a4) || (v223 == v181)) {
        *(unsigned __int128 *)v135 = ZEXT816(8) << 0x40;
        *(unsigned long *)&v32[8] = 0;
        *(unsigned long *)v32 = *(unsigned long *)&v359[8];
        *(unsigned __int128 *)v359 = *(unsigned __int128 *)v32 << 0x40;
        v215 = v18;
        v223 = &v223[1];
        v211 = &(*(char (**)[16])*a4)[1];
        v173._1_7_ = (undefined7)((unsigned long)v223 >> 8);
        *(char *)&v173 = (char)v223;
        ((unsigned int *)&v138)[1] = (unsigned int)((unsigned long)v211 >> 0x20);
        v3 = ((unsigned int *)&v138)[1];
        *(unsigned int *)&v138 = (unsigned int)v211;
        v54 = v138;
        v466 = 0;
        v473 = 0;
        v132[1] = (unsigned int)((unsigned long)dat_10778e950 >> 0x20);
        v195 = v132[1];
        v132[0] = (unsigned int)dat_10778e950;
        v194 = v132[0];
        v167._1_7_ = SUB87((unsigned long)dat_10778e958 >> 8,0);
        v36 = v167._1_7_;
        v167[0] = (char)dat_10778e958;
        v214 = v167[0];
        v474 = 0;
        *(unsigned __int128 *)v29 = ZEXT816(0);
        v439 = 0;
        v139 = 0;
        v438 = NULL;
        v441 = NULL;
        v436 = 1;
        v464 = 0;
        v461 = 1;
        __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(v132);
        memcpy(v18,v132,0x1048);
        v222 = v403;
        if (v421 < v222) {
          v218 = &v140;
          v220 = (char (*)[16])0x30;
          v189 = v421;
label_10092e6ec:
          do {
            v186 = v174[v189 * 0xc];
            if (v186 & 1) // branch-flip
              v216 = -2;
            else {
              v216 = v175[v189 * 6] - (unsigned long)(v175[v189 * 6] != 0);
            }
            if (v222 <= v189) goto label_10092fb64;
            v199 = v175[v189 * 6];
            if (!v176[v189 * 0x30]) {
              v203 = (unsigned long *)v175[v189 * 6 + 1];
              v222 = v203[9];
              if ((unsigned long)v203[0xc] <= 1)
                v222 = v203[0xc];
              v208 = v203[1];
              if (v222)
                v208 = 0;
              v186 |= (unsigned int)(v222 == 0) & (unsigned int)*v203;
              v199 = v208 + v199;
            }
            v208 = v199 + 1;
            if (v199 == -1)
              v208 = -1;
            if (v186)
              v208 = -1;
            v180 = *(unsigned long *)v359;
            if (*(unsigned long *)v359 == *(unsigned long *)v135)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs3pIKjI4cEDT_11apply_patch(v135);
            v187 = (long *)(*(unsigned long *)&v135[8] + v180 * 0x10);
            *v187 = v216;
            v187[1] = v208;
            *(unsigned long *)v359 = v180 + 1;
            v222 = v403;
            if (v421 < v222) {
              v421 += 1;
              v189 = v421;
              if (v421 < v222) goto label_10092e6ec;
            }
            if (v222)
              v403 = 0;
            v421 = 0;
            __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(v18);
            v222 = v403;
            v189 = v421;
          } while (v421 < v222);
        }
        if (v422 & 1) {
label_10092e964:
          if (*(unsigned long *)v135)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v135[8],*(unsigned long *)v135 << 4,8);
          v193 = (char *)0xffffffffffffffff;
          goto label_10092ea78;
        }
        v181 = &v181[1];
        v173._1_7_ = (undefined7)((unsigned long)v181 >> 8);
        *(char *)&v173 = (char)v181;
        v466 = 0;
        v473 = 0;
        v474 = 0;
        *(unsigned __int128 *)v29 = ZEXT816(0);
        v439 = 0;
        v139 = 0;
        v438 = NULL;
        v441 = NULL;
        v436 = 1;
        v464 = 0;
        v461 = 1;
        __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(v132);
        v181 = (char (*)[16])v18;
        memcpy(v18,v132,0x1048);
        v222 = v403;
        if (v421 < v222) {
          v218 = (char (*)[16])0x30;
          v189 = v421;
label_10092e884:
          do {
            v194 = v174[v189 * 0xc];
            if (v194 & 1) // branch-flip
              v216 = -2;
            else {
              v216 = v175[v189 * 6] - (unsigned long)(v175[v189 * 6] != 0);
            }
            if (v222 <= v189) goto label_10092fb64;
            v199 = v175[v189 * 6];
            if (!v176[v189 * 0x30]) {
              v203 = (unsigned long *)v175[v189 * 6 + 1];
              v222 = v203[9];
              if ((unsigned long)v203[0xc] <= 1)
                v222 = v203[0xc];
              v208 = v203[1];
              if (v222)
                v208 = 0;
              v194 |= (unsigned int)(v222 == 0) & (unsigned int)*v203;
              v199 = v208 + v199;
            }
            v208 = v199 + 1;
            if (v199 == -1)
              v208 = -1;
            if (v194)
              v208 = -1;
            v220 = (char (*)[16])*(unsigned long *)v359;
            if (*(unsigned long *)v359 == *(unsigned long *)v135)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs3pIKjI4cEDT_11apply_patch(v135);
            v187 = (long *)(*(unsigned long *)&v135[8] + (long)v220 * 0x10);
            *v187 = v216;
            v187[1] = v208;
            *(unsigned long *)v359 = (unsigned long)&(*v220)[1];
            v222 = v403;
            if (v421 < v222) {
              v421 += 1;
              v189 = v421;
              if (v421 < v222) goto label_10092e884;
            }
            if (v222)
              v403 = 0;
            v421 = 0;
            __RNvMsu_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_23BTreeChangesSinceCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1k_5delta7DeltaIdENtB1i_6LengthNtNtB7_9allocator12ArcAllocatorE7advanceCs8hsSsqM5tuH_9delta_app(v18);
            v222 = v403;
            v189 = v421;
          } while (v421 < v222);
        }
        if (v422 & 1) goto label_10092e964;
        v193 = v141;
        if (2 <= (unsigned long)*(unsigned long *)v359) {
          v191 = (unsigned long *)*(unsigned long *)&v135[8];
          v222 = *(unsigned long *)v359;
          if ((unsigned long)*(unsigned long *)v359 <= 0x14) {
            v216 = 0;
            v191 = (unsigned long *)(*(unsigned long *)&v135[8] + 0x10);
            v212 = (unsigned long *)*(unsigned long *)&v135[8];
            do {
              v207 = v191;
              v222 = v212[2];
              if (v222 < *v212) {
                v189 = v212[3];
                v199 = v216;
                do {
                  v208 = v199;
                  v203 = (unsigned long *)(*(unsigned long *)&v135[8] + v208);
                  v203[2] = *v203;
                  v203[3] = v203[1];
                  if (!v208) {
                    v191 = (unsigned long *)*(unsigned long *)&v135[8];
                    goto label_10092fafc;
                  }
                  v199 = v208 + -0x10;
                } while (v222 < (unsigned long)v203[-2]);
                v191 = (unsigned long *)(*(unsigned long *)&v135[8] + v208);
label_10092fafc:
                *v191 = v222;
                v191[1] = v189;
              }
              v191 = &v207[2];
              v216 += 0x10;
              v212 = v207;
            } while (v191 != (unsigned long *)(*(unsigned long *)&v135[8] + *(unsigned long *)v359 * 2 * 8));
            goto label_10092e9a0;
          }
          v132[1] = (unsigned int)((unsigned long)v193 >> 0x20); // crossjump-dupe
          v132[0] = (unsigned int)v193;
          __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortINtNtNtB8_3ops5range5RangejENCINvMB6_SBT_20sort_unstable_by_keyjNCNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB23_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3a_B3a_E20retained_run_changes0E0ECs4aaFWX6sHoc_10diff_store(v191,v222,v132);
        }
        goto label_10092e9a0;
      }
      v193 = (char *)0xffffffffffffffff;
      goto label_10092ea78;
    }
  }
  else {
label_10092de3c:
    v216 = ((long *)a2)[2];
    if (!v216) {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesB1q_ECs8hsSsqM5tuH_9delta_app(a0,a5);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEECs8hsSsqM5tuH_9delta_app(a0,&v136);
      return (char (*)[16])0;
    }
    v180 = __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30join_distinct_merge_insertionsB1q_ECs8hsSsqM5tuH_9delta_app(a0,a5);
    v187 = ((long **)a2)[1];
    v213 = (char (*)[16])(v216 << 5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v180);
    v199 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v213,8);
    v181 = a5;
    v223 = a4;
    if (v199) {
      v132[1] = (unsigned int)((unsigned long)v216 >> 0x20);
      v132[0] = (unsigned int)v216;
      v167._1_7_ = SUB87((unsigned long)v199 >> 8,0);
      v167[0] = (char)v199;
      ((unsigned int *)&v138)[1] = 0;
      *(unsigned int *)&v138 = 0;
      memset((char *)&v173 + 1,0,7);
      *(char *)&v173 = '\0';
      v437 = 0;
      v436 = 8;
      v438 = NULL;
      v230 = &v187[v216 * 7];
      v215 = (char *)0x48;
      v439 = 0;
      v139 = 0;
      v440 = (char (*)[16])0x8;
      v441 = NULL;
      *(unsigned long *)&v30[8] = 0;
      *(unsigned long *)v30 = *(unsigned long *)&v137[8];
      *(unsigned __int128 *)v137 = *(unsigned __int128 *)v30 << 0x40;
      v210 = v187;
      do {
        v180 = *(unsigned long *)v137;
        v233 = (char (*)[16])*(unsigned long *)v137;
        v133 = NULL;
        v168 = (char (*)[16])0x8;
        v318 = NULL;
        v202 = &v187[7];
        *(unsigned __int128 *)v135 = ZEXT816(8) << 0x40;
        *(unsigned long *)&v31[8] = 0;
        *(unsigned long *)v31 = *(unsigned long *)&v359[8];
        *(unsigned __int128 *)v359 = *(unsigned __int128 *)v31 << 0x40;
        if (*(char *)v187 != '\x01') { // branch-flip
          v181 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a5,2,v210[3],v210[4],a1,v137,&v133,v135);
          if (v181) goto label_10092f714;
          v181 = (char (*)[16])v210[1];
          v223 = (char (*)[16])v210[2];
          v216 = CONCAT71(SUB87(v173,1),(char)v173);
        }
        else {
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(0,v137,&v133);
          v223 = (char (*)[16])v210[1];
          v211 = (char (*)[16])v210[2];
          v181 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a4,1,v223,v211,a1,v137,&v133,v135);
          if (v181) goto label_10092f714;
          if (((unsigned char *)v210)[1] & 1)
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(4,v137,&v133);
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(1,v137,&v133);
          v181 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a3,0,v210[3],v210[4],a1,v137,&v133,v135);
          if (v181) goto label_10092f714;
          if (((unsigned char *)v210)[2] & 1)
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(4,v137,&v133);
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(2,v137,&v133);
          v181 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb13worktree_text25append_merge_source_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a5,2,v210[5],v210[6],a1,v137,&v133,v135);
          if (v181) goto label_10092f714;
          if (((unsigned char *)v210)[3] & 1)
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(4,v137,&v133);
          __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(3,v137,&v133);
          v216 = CONCAT71(SUB87(v173,1),(char)v173);
        }
        v318 = v223;
        if ((v216) && (v234 < *(char (**)[16])(CONCAT71(v80,v79) + v216 * 0x20 + -0x18))) goto label_10092f70c;
        if (a6 == '\x01') {
          v213 = (char[8])a1;
          v217 = v168;
          v218 = (char (*)[16])v180;
          while( true ) {
            v211 = v223;
            if (v223 != (char (*)[16])0x1) { // branch-flip
              if (!v223) break;
              v211 = (char (*)[16])0x1;
              v185 = &v217[8][8];
              do {
                v190 = &v185[0x48];
                if (v185[-0x48] != '\x02' || *v185 != '\x02') goto label_10092e0ac;
                v211 = (char (*)[16])&(*v211)[1];
                v185 = v190;
              } while (v223 != v211);
              v211 = v223;
            }
            else {
label_10092e0ac:
              if (v223 < v211) {
                __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("mid > lenassertion failed: len > 0assertion failed: old_right_len + count <= CAPACITYassertion failed: old_left_len >= countassertion failed: old_left_len + count <= CAPACITYassertion failed: old_right_len >= countinternal nodes are nonemptynon-root leaves are nonemptyfragment indexes require parent trackinglocate_fragment_id positioned the cursorstored seal intervals must resolve while rebuilding effective seal runsrebuilt effective seal runs must be uniquecaptured payload would replace existing inline backingcaptured payload would replace existing merge backingretained insertion source range overflowedretained insertion stored range overflowedretained insertion stored range splits a UTF-8 characterretained insertion stored range exceeds its byte storageretained insertion source range exceeds its logical extentretained insertion runs must be ordered and disjointretained insertion run must not be emptyselected insertion backing is unboundedinsertion extent overflowedinsertion extent splits a UTF-8 characterinsertion extent exceeds its byte storagesplit prefixes are boundedinternal error: entered unreachable code: empty internal node",0x13,0x10953c980);
                goto label_10092f844;
              }
            }
            v220 = (char (*)[16])((long)v217 + (long)v211 * 0x48);
            v188 = (char (*)[16])v213;
            if (v217[4][0] == '\x02') {
              v166 = v220;
              *(unsigned long *)v18 = (char[8])v217;
              v371 = 0;
              v370 = '\0';
              v375 = 0;
              v374 = 0;
              __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VechEINtB2_12SpecFromIterhINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtB1q_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb13worktree_text17PlannedMergeChunkENtNtNtB1q_3str4iter5BytesNCINvMsk_B2G_NtB2G_21WorktreeTextMergePlan10from_hunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB4U_B4U_B4U_Es0_0EE9from_iterCs8hsSsqM5tuH_9delta_app(&v134,v18);
              v182 = 0;
              v181 = (char (*)[16])CONCAT17(v290,v289);
              if (v290 < '\0') goto label_100930e9c;
              v225 = (unsigned int *)CONCAT17(v288,v287);
              if (v181) { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
                v183 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v181,1);
                if (!v183) goto label_100930e94;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(memcpy(v183,v225,(unsigned long)v181));
                v188 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
              }
              else {
                v183 = (char (*)[16])0x1;
                v229 = (char (*)[16])0x1;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
                v188 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
              }
              if (!v188) {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
                a0 = v211;
                a4 = v223;
                v223 = v231;
                goto label_10092f904;
              }
              *(unsigned long *)&v226[8] = 1;
              *(unsigned long *)v226 = 1;
              *v188 = *(unsigned __int128 *)v226;
              *(char (**)[16])v188[1] = v181;
              *(char (**)[16])&v188[1][8] = v183;
              *(char (**)[16])v188[2] = v181;
              *(unsigned long *)&v188[2][8] = 0;
              v130 = *(unsigned long *)v359;
              if (*(unsigned long *)v359 == *(unsigned long *)v135)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v135);
              v191 = (unsigned long *)(*(unsigned long *)&v135[8] + v130 * 0x78);
              *v191 = (unsigned long)v218;
              v191[1] = (unsigned long)v218;
              v191[2] = (unsigned long)v181;
              v191[3] = (unsigned long)v188;
              *(unsigned __int128 *)v29 = *a1;
              *(unsigned __int128 *)v30 = a1[1];
              *(char (*)[16])&v191[4] = *(unsigned __int128 *)v29;
              *(char (*)[16])&v191[6] = *(unsigned __int128 *)v30;
              *(char *)&v191[8] = 0;
              *(char (*)[16])&v191[9] = *(unsigned __int128 *)v29;
              *(char (*)[16])&v191[0xb] = *(unsigned __int128 *)v30;
              *(char *)&v191[0xd] = 0;
              *(unsigned short *)&v191[0xe] = 1;
              *(unsigned long *)v359 = v130 + 1;
              if (v134)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v225,v134,1);
            }
            v216 = 0;
            v199 = 0;
            v223 = (char (*)[16])((long)v223 - (long)v211);
            v181 = &v217[4];
            do {
              v6 = (*v181)[0] - 2;
              if ((unsigned char)(*v181)[0] <= 1)
                v6 = 1;
              if (2 <= v6) { // branch-flip
                v187 = (long *)((long)v217 + v216 * 0x48 + 0x18);
                if (v6 != 2)
                  v187 = (long *)&v181[-3][8];
              }
              else if (v6) // branch-flip
                v187 = (long *)((long)v217 + v216 * 0x48 + 0x10);
              else {
                v187 = (long *)((unsigned char)v181[-3][0] * 8UL + 0x107790028);
              }
              v199 = *v187 + v199;
              v216 += 1;
              v181 = (char (*)[16])&v181[4][8];
              v211 = (char (*)[16])&v211[-1][0xf];
            } while (v211);
            v218 = (char (*)[16])&(*v218)[v199];
            v213 = (char[8])v188;
            v217 = v220;
          }
        }
        v225 = v132;
        if (a6) { // branch-flip
label_10092e274:
          v182 = *(unsigned long *)v137;
          v216 = CONCAT71(SUB87(v173,1),(char)v173);
          if (v216 == CONCAT44(v132[1],v132[0]))
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v132);
          v211 = v318;
          v223 = v168;
          v181 = v133;
          v203 = (unsigned long *)(CONCAT71(v167._1_7_,v167[0]) + v216 * 0x20);
          *v203 = (unsigned long)v234;
          v203[1] = (unsigned long)v231;
          v203[2] = v180;
          v203[3] = v182;
          v173._1_7_ = (undefined7)((unsigned long)(v216 + 1) >> 8);
          *(char *)&v173 = (char)(v216 + 1);
          if (v318 <= (char (*)[16])(CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138) - (long)v438)) { // branch-flip
            v188 = v438;
            if (v318) goto label_10092e2e4;
          }
          else {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v138,v438,v318,8,0x48);
label_10092e2e4:
            v188 = v438;
            memcpy((void *)(CONCAT44(v437,v436) + (long)v438 * 0x48),v223,(long)v211 * 0x48);
          }
          v211 = (char (*)[16])&(*v211)[(long)*v188];
          if (v181)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v223,(long)v181 * 0x48,8);
          v182 = *(unsigned long *)&v135[8];
          v180 = *(unsigned long *)v135;
          v227 = *(unsigned long *)v359;
          if ((unsigned long)*(unsigned long *)v359 <= (unsigned long)(CONCAT44(v439,v139) - (long)v441)) { // branch-flip
            v181 = v441;
            if (*(unsigned long *)v359) goto label_10092e344;
          }
          else {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v139,v441,*(unsigned long *)v359,8,0x78);
label_10092e344:
            v181 = v441;
            memcpy((void *)((long)v440 + (long)v441 * 0x78),(void *)v182,v227 * 0x78);
          }
          v181 = (char (*)[16])&(*v181)[v227];
          if (v180)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v182,v180 * 0x78,8);
        }
        else {
          v199 = *(unsigned long *)v359 * 0x78;
          v216 = *(unsigned long *)&v135[8];
          do {
            v208 = v216;
            if (!v199) goto label_10092e274;
            v216 = v208 + 0x78;
            v199 -= 0x78;
          } while (!(*(unsigned char *)(v208 + 0x70) & 1));
          if (__RNCINvNvNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator3all5checkRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1h_5delta7DeltaIdENCINvMsk_NtB1h_13worktree_textNtB2E_21WorktreeTextMergePlan10from_hunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3E_B3E_B3E_Es3_0E0Cs8hsSsqM5tuH_9delta_app(a0,a4,v208) & 1) goto label_10092e274;
          if (v199) {
            v208 = 0;
            do {
              if ((*(char *)(v216 + v208 + 0x70) == '\x01') && (__RNCINvNvNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator3all5checkRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1h_5delta7DeltaIdENCINvMsk_NtB1h_13worktree_textNtB2E_21WorktreeTextMergePlan10from_hunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3E_B3E_B3E_Es3_0E0Cs8hsSsqM5tuH_9delta_app(a0,a4,v216 + v208) & 1)) goto label_10092e274;
              v208 += 0x78;
            } while (v199 != v208);
          }
          v216 = CONCAT71(SUB87(v173,1),(char)v173);
          if (v216 == CONCAT44(v132[1],v132[0]))
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v132);
          v203 = (unsigned long *)(CONCAT71(v167._1_7_,v167[0]) + v216 * 0x20);
          *v203 = (unsigned long)v234;
          v203[1] = (unsigned long)v231;
          v203[2] = v180;
          v203[3] = v180;
          v173._1_7_ = (undefined7)((unsigned long)(v216 + 1) >> 8);
          *(char *)&v173 = (char)(v216 + 1);
          *(unsigned __int128 *)v137 = CONCAT88(*(unsigned long *)&v137[8],v180);
          if (*(unsigned long *)v359) {
            v203 = (unsigned long *)(*(unsigned long *)&v135[8] + 0x18);
            v216 = *(unsigned long *)v359;
            do {
              v187 = (long *)*v203;
              if (v187) {
                v199 = *v187;
                *v187 = v199 + -1;
                LORelease();
                if (v199 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v203);
                }
              }
              v203 = &v203[0xf];
              v216 -= 1;
            } while (v216);
          }
          if (*(unsigned long *)v135)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v135[8],*(unsigned long *)v135 * 0x78,8);
          if (v133)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,(long)v133 * 0x48,8);
        }
        v218 = v438;
        v187 = v202;
        v210 = v202;
      } while (v202 != v230);
      v213 = (char (*)[16])CONCAT44(v132[1],v132[0]);
      v231 = (char (*)[16])CONCAT71(v167._1_7_,v167[0]);
      v215 = (char *)CONCAT71(SUB87(v173,1),(char)v173);
      v230 = (long *)CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138);
      v223 = (char (*)[16])CONCAT44(v437,v436);
      *(unsigned int *)&v7[4] = v439;
      *(unsigned int *)v7 = v139;
      *(unsigned long *)&v7[8] = (unsigned long)v440;
      v335 = v441;
      v181 = v231;
      if (v213 == 0xffffffffffffffff) goto label_100930db4;
      v237 = v441;
      memcpy(&v157,&v7,0x10);
      if (a6) {
        if (a6 == '\x01') {
          v193 = &((char *)v440)[(long)v441 * 0x78];
          v132[1] = 0;
          v132[0] = 0;
          v437 = 0;
          v436 = 0;
          v441 = v440;
          v443 = (unsigned int)((unsigned long)v193 >> 0x20);
          v442 = (int)v193;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB2F_6cloned6ClonedINtNtNtB2J_5slice4iter4IterBU_EEBK_NCINvMs6_BX_INtBX_13FragmentIndexB1Q_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesB3w_E0EE9from_iterCs8hsSsqM5tuH_9delta_app(&v155,v132);
          v192 = v141;
          v181 = v430;
          v220 = v429;
          v234 = v231;
          if ((char (*)[16])0x2 <= v430) goto label_10092fb70;
          v216 = *(long *)&a0[5][8];
          v193 = *(char **)a0[7];
          goto label_10092f440;
        }
        *(unsigned long *)&v135[8] = (unsigned long)v231;
        *(unsigned long *)v135 = (unsigned long)v231;
        *(unsigned long *)&v359[8] = (unsigned long)&v231[(long)v215 * 2];
        *(unsigned long *)v359 = v213;
        v450 = NULL;
        __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBK_Ej4_EINtNtNtNtBR_4iter6traits7collect6ExtendBJ_E6extendINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterBJ_EECs8hsSsqM5tuH_9delta_app(v132,v135);
        v390 = v447;
        v154 = v448;
        v391 = v449;
        v392 = v450;
        v375 = v437;
        v374 = v436;
        v378._0_3_ = (undefined3)((unsigned long)v438 >> 0x28);
        v377 = (unsigned long)v438 >> 8;
        v376 = (char)v438;
        v380 = v439;
        v379 = (undefined3)((unsigned int)v139 >> 8);
        ((char *)&v378)[3] = (char)v139;
        v381 = v440;
        v383 = (undefined7)((unsigned long)v441 >> 8);
        v382 = (char)v441;
        v385 = (undefined7)(CONCAT44(v443,v442) >> 8);
        v384 = (char)v442;
        v388 = (undefined3)((unsigned long)v444 >> 0x28);
        v387 = (unsigned long)v444 >> 8;
        v386 = (char)v444;
        *(unsigned long *)&v389[8] = (unsigned long)v446;
        *(unsigned long *)v389 = (unsigned long)v445;
        *(unsigned int *)&v18[4] = v132[1];
        *(unsigned int *)v18 = v132[0];
        *(char *)&v166 = v167[0];
        v18[9] = v167[1];
        v18[10] = v167[2];
        v18[0xb] = v167[3];
        v18[0xc] = v167[4];
        v18[0xd] = v167[5];
        v18[0xe] = v167[6];
        ((char *)&v166)[7] = v167[7];
        v373 = ((unsigned int *)&v138)[1];
        v372 = v138;
        __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v133,&a0[0xf]);
        v211 = v392;
        memcpy(&v29,&v360,0x10);
        v131 = *(unsigned long *)v18;
        v181 = v166;
        v213 = *(unsigned long *)v18;
        if (v392 <= (char (*)[16])0x4) {
          v181 = v392;
          v213 = (char[8])v18;
        }
        v216 = (long)v181 << 5;
        v193 = (char *)v213;
        do {
          if (!v216) goto label_10092f68c;
          v191 = (unsigned long *)&v193[0x10];
          v212 = (unsigned long *)&v193[0x18];
          v193 = &v193[0x20];
          v216 -= 0x20;
        } while (*v212 <= *v191);
        *(unsigned __int128 *)v135 = *a1;
        *(unsigned __int128 *)v359 = a1[1];
        v33[0xf] = 0;
        memcpy(&v33,&v360[1],0xf);
        *(unsigned __int128 *)v360 = *(unsigned __int128 *)v33 << 8;
        v167._1_7_ = SUB167(*(unsigned __int128 *)v135,9);
        v167[0] = SUB161(*(unsigned __int128 *)v135,8);
        v132[1] = SUB164(*(unsigned __int128 *)v135,4);
        v132[0] = SUB164(*(unsigned __int128 *)v135,0);
        ((unsigned int *)&v138)[1] = SUB164(*(unsigned __int128 *)v359,0xc);
        *(unsigned int *)&v138 = SUB164(*(unsigned __int128 *)v359,8);
        v173._1_7_ = SUB167(*(unsigned __int128 *)v359,1);
        *(char *)&v173 = SUB161(*(unsigned __int128 *)v359,0);
        v437 = SUB164(*(unsigned __int128 *)v29,4);
        v436 = SUB164(*(unsigned __int128 *)v360,0);
        if (!(__RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE8containsCs8hsSsqM5tuH_9delta_app(&a0[0xf],v132) & 1))
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE11insert_withCs8hsSsqM5tuH_9delta_app(&a0[0xf],v135,1);
label_10092f68c:
        __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan30apply_edit_with_payload_rangesNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1J_ECs8hsSsqM5tuH_9delta_app(&v134,a0,a4,a1,v213,v181);
        v231 = v223;
        if (!v134) {
          v223 = (char (*)[16])__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v133);
          if ((char (*)[16])0x5 <= v211)
            v223 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,(long)v211 << 5,8);
          v240 = v292;
          v181 = (char (*)[16])v158;
          goto label_1009300cc;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&a0[0xf]);
        *(unsigned long *)&v11[8] = (unsigned long)v168;
        *(unsigned long *)v11 = (unsigned long)v133;
        v12[8] = v319;
        *(unsigned long *)v12 = (unsigned long)v318;
        memcpy(&v12[9],&v320,7);
        a0[0xf] = *(unsigned __int128 *)v11;
        a0[0x10] = *(unsigned __int128 *)v12;
        *(unsigned long *)a0[0x11] = CONCAT71(v322,v321);
        if ((char (*)[16])0x5 <= v211)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131,(long)v211 << 5,8);
        v240 = v292;
        v184 = v158;
        goto label_100930c1c;
      }
      v181 = (char (*)[16])__RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECs8hsSsqM5tuH_9delta_app(&a0[0x23],&a3[0x23]);
      if ((v181) || (v181 = (char (*)[16])__RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECs8hsSsqM5tuH_9delta_app(&a0[0x23],&a4[0x23]), v181)) {
label_10092f558:
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v157);
        if (*(unsigned long *)v157)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v157[8],*(unsigned long *)v157 * 0x78,8);
        if (v230)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v223,(long)v230 * 0x48,8);
        if (!v213) goto label_100930db4;
        v216 = (long)v213 << 5;
        goto label_10092e598;
      }
      v181 = (char (*)[16])__RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECs8hsSsqM5tuH_9delta_app(&a0[0x23],&a5[0x23]);
      v183 = v231;
      if (v181) goto label_10092f558;
label_10092f904:
      v231 = v223;
      *(unsigned long *)&v135[8] = (unsigned long)v183;
      *(unsigned long *)v135 = (unsigned long)v183;
      *(unsigned long *)&v359[8] = (unsigned long)&v183[(long)v215 * 2];
      *(unsigned long *)v359 = v213;
      *(unsigned __int128 *)v29 = *a1;
      *(unsigned __int128 *)v30 = a1[1];
      v373 = SUB164(*(unsigned __int128 *)v30,0xc);
      v372 = SUB164(*(unsigned __int128 *)v30,8);
      v371 = SUB167(*(unsigned __int128 *)v30,1);
      v370 = SUB161(*(unsigned __int128 *)v30,0);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_editB1q_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtB2P_3ops5range5RangejEB4j_EENCINvMsf_NtB8_13worktree_textINtB51_16WorktreeTextFileB1q_E17apply_merge_innerB1q_B1q_B1q_Es0_0EECs8hsSsqM5tuH_9delta_app(v132,a0,v18,v135,a4);
      v160 = *(char (**)[16])&v225[2];
      v273 = *(unsigned long *)&v225[4];
      v274 = *(unsigned long *)&v225[6];
      v275 = *(unsigned long *)&v225[8];
      *(unsigned __int128 *)v276 = *(char (*)[16])&v225[10];
      if (CONCAT44(v132[1],v132[0]) != 1) {
        v288 = (char)((unsigned long)v273 >> 0x38);
        v287 = (undefined7)v273;
        v291 = (char)((unsigned long)v275 >> 0x38);
        v162 = (undefined7)v275;
        v290 = (unsigned long)v274 >> 0x38;
        v289 = (undefined7)v274;
        v293 = SUB168(*(unsigned __int128 *)v276,8);
        v292 = SUB168(*(unsigned __int128 *)v276,0);
        v193 = &((char *)v231)[(long)v218 * 0x48];
        v132[1] = (unsigned int)((unsigned long)v231 >> 0x20);
        v132[0] = (unsigned int)v231;
        v167._1_7_ = SUB87((unsigned long)v231 >> 8,0);
        v167[0] = (char)v231;
        v173._1_7_ = (undefined7)((unsigned long)v230 >> 8);
        *(char *)&v173 = (char)v230;
        ((unsigned int *)&v138)[1] = (unsigned int)((unsigned long)v193 >> 0x20);
        *(unsigned int *)&v138 = (unsigned int)v193;
        v134 = v160;
        __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionChunkEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterNtB10_17PlannedMergeChunkENCINvMsf_B10_INtB10_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17apply_merge_innerB4V_B4V_B4V_Es1_0EE9from_iterCs8hsSsqM5tuH_9delta_app(v18,v132);
        __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12insert_mergeCs8hsSsqM5tuH_9delta_app(&a0[0x23],a1,v18);
        __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_editCs8hsSsqM5tuH_9delta_app(v18,a0,a1,&v134);
        if ((char)v166 == '\x02') {
          if (*(long *)&a0[0x2e][8])
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&a0[0x2e][8]);
          *(unsigned long *)&a0[0x2e][8] = 0;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditECs8hsSsqM5tuH_9delta_app(&v160);
          goto label_100930b00;
        }
        memcpy(&v14[1],&v371,7);
        v14[0] = v370;
        *(unsigned int *)&v14[8] = v372;
        *(unsigned int *)&v14[0xc] = v373;
        *(char (*)[8])v225 = *(unsigned long *)v18;
        *(char (**)[16])&v225[2] = v166;
        *(char (*)[16])&v225[4] = *(unsigned __int128 *)v14;
        *(unsigned int *)&v16[4] = v375;
        *(unsigned int *)v16 = v374;
        v16[8] = v376;
        *(unsigned int *)&v16[9] = v377;
        memcpy(&v16[0xd],&(undefined3)v378,3);
        *(char (*)[16])&v225[8] = *(unsigned __int128 *)v16;
        v181 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCs8hsSsqM5tuH_9delta_app(v132);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb14fragment_index19AppliedFragmentEditECs8hsSsqM5tuH_9delta_app(&v160);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v157);
        if (!*(unsigned long *)v157) goto label_100930db4;
        v231 = (char (*)[16])*(unsigned long *)&v157[8];
        v216 = *(unsigned long *)v157;
label_10092f820:
        v216 *= 0x78;
        goto label_10092e598;
      }
      goto label_10092fa88;
    }
label_100930e88:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v213);
label_100930e94:
    v182 = 1;
    v229 = v181;
label_100930e9c:
    *(unsigned __int128 *)v29 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v182,v229);
    v193 = (char *)CONCAT44(v132[1],v132[0]);
    v191 = SUB168(*(unsigned __int128 *)v29,0);
    v222 = SUB168(*(unsigned __int128 *)v29,8);
    a4 = v223;
    v132[1] = (unsigned int)((unsigned long)v193 >> 0x20);
    v132[0] = (unsigned int)v193;
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortINtNtNtB8_3ops5range5RangejENCINvMB6_SBT_20sort_unstable_by_keyjNCNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB23_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3a_B3a_E20retained_run_changes0E0ECs4aaFWX6sHoc_10diff_store(v191,v222,v132);
label_10092e9a0:
    v132[1] = 0;
    v132[0] = 0;
    v167[1] = '\0';
    v167[2] = '\0';
    v167[3] = '\0';
    v167[4] = '\0';
    v167[5] = '\0';
    v167[6] = '\0';
    v167[7] = '\0';
    v167[0] = '\b';
    memset((char *)&v173 + 1,0,7);
    *(char *)&v173 = '\0';
    v182 = *(unsigned long *)&v135[8];
    v180 = *(unsigned long *)v135;
    if (*(unsigned long *)v359) {
      v212 = (unsigned long *)(*(unsigned long *)&v135[8] + *(unsigned long *)v359 * 2 * 8);
      v191 = (unsigned long *)*(unsigned long *)&v135[8];
      do {
        while( true ) {
          v189 = *v191;
          v222 = v191[1];
          v220 = (char (*)[16])CONCAT71(SUB87(v173,1),(char)v173);
          if (v220) break;
label_10092ea0c:
          if (v220 == (char (*)[16])CONCAT44(v132[1],v132[0]))
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs3pIKjI4cEDT_11apply_patch(v132);
          v207 = (unsigned long *)(CONCAT71(v167._1_7_,v167[0]) + (long)v220 * 0x10);
          *v207 = v189;
          v207[1] = v222;
          v173._1_7_ = (undefined7)((unsigned long)&(*v220)[1] >> 8);
          *(char *)&v173 = (char)&(*v220)[1];
          v191 = &v191[2];
          if (v191 == v212) goto label_10092ea40;
        }
        v216 = CONCAT71(v167._1_7_,v167[0]) + (long)v220 * 0x10;
        v201 = *(unsigned long *)(v216 + -8);
        if (v201 < v189) goto label_10092ea0c;
        if (v222 <= v201)
          v222 = v201;
        *(unsigned long *)(v216 + -8) = v222;
        v191 = &v191[2];
      } while (v191 != v212);
    }
label_10092ea40:
    if (v180)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v182,v180 << 4,8);
    v193 = (char *)CONCAT44(v132[1],v132[0]);
    v181 = (char (*)[16])CONCAT71(v167._1_7_,v167[0]);
    v223 = (char (*)[16])CONCAT71(SUB87(v173,1),(char)v173);
label_10092ea78:
    v225 = v132;
    v211 = &v7;
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v133,a0);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v142,&a0[2][8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v143,&a0[5]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v144,&a0[7][8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v132,&a0[0xc][8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v145,&a0[10]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v146,&a0[0xf]);
    v192 = (char *)CONCAT44(v132[1],v132[0]);
    v17[8] = v167[0];
    *(unsigned long *)v17 = (unsigned long)v192;
    v17[9] = v167[1];
    v17[10] = v167[2];
    v17[0xb] = v167[3];
    v17[0xc] = v167[4];
    v17[0xd] = v167[5];
    v17[0xe] = v167[6];
    v17[0xf] = v167[7];
    memcpy(&v22[1],(char *)&v173 + 1,7);
    v22[0] = (char)v173;
    *(unsigned int *)&v22[8] = (unsigned int)v138;
    *(unsigned int *)&v22[0xc] = ((unsigned int *)&v138)[1];
    v334 = CONCAT44(v437,v436);
    v181 = *(char (**)[16])a0[2];
    if (*(long *)*(char (*)[16])&(*a0)[8]) { // branch-flip
      if (v181) goto label_10092fa70;
      v339 = 0;
      v181 = (char (*)[16])&(*a0)[8];
    }
    else {
      v339 = 1;
      if (!v181)
        v339 = 2;
    }
    v342 &= 0xffffffff00000000;
    *(unsigned __int128 *)v7 = ZEXT816(0);
    v336 = 0;
    v335 = NULL;
    v337 = 2;
    v187 = *(long **)a4[2];
    v340 = v181;
    v341 = a0;
    if (*(long *)&(*a4)[8]) {
      if (!v187) {
        *(unsigned long *)v135 = 0;
        v187 = (long *)&(*a4)[8];
        goto label_10092eb68;
      }
label_1009308e8:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
label_100930900:
      if (v168) {
        v184 = &v168;
label_10093091c:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v184);
      }
      v180 = 0;
label_1009309c0:
      __RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent6finish(&v138,&v169,a1);
      v182 = *(unsigned long *)&v225[0x416];
      *(unsigned long *)*v220 = *(unsigned long *)&v225[0x414];
      *(unsigned long *)&(*v220)[8] = v182;
      v173._1_7_ = (undefined7)((unsigned long)v425 >> 8);
      *(char *)&v173 = (char)v425;
      v214 = v173;
      v216 = CONCAT44(v132[1],v132[0]);
      v182 = CONCAT71(v167._1_7_,v167[0]);
      v227 = *(unsigned long *)&v220[2][8];
      *(unsigned long *)&a4[10][0xf] = *(unsigned long *)v220[2];
      *(unsigned long *)&a4[0xb][7] = v227;
      v227 = *(unsigned long *)&v220[1][9];
      *(unsigned long *)a4[10] = *(unsigned long *)&v220[1][1];
      *(unsigned long *)&a4[10][8] = v227;
      v223 = (char (*)[16])CONCAT44(v439,v139);
      *(unsigned long *)v362 = v447;
      *(unsigned __int128 *)v360 = *(char (*)[16])&v220[5][8];
      *(unsigned __int128 *)v359 = *(char (*)[16])&v220[4][8];
      *(unsigned __int128 *)v135 = *(char (*)[16])&v220[3][8];
      if (v193)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v211,(long)v234 << 4,8);
      if (v216 == -1) goto label_100930bdc;
      v227 = *(unsigned long *)&a4[10][8];
      *(unsigned long *)a4[8] = *(unsigned long *)a4[10];
      *(unsigned long *)&a4[8][8] = v227;
      v227 = *(unsigned long *)&a4[0xb][7];
      *(unsigned long *)&a4[8][0xf] = *(unsigned long *)&a4[10][0xf];
      *(unsigned long *)&a4[9][7] = v227;
      v261 = *(unsigned long *)v135;
      v262 = *(unsigned long *)&v135[8];
      v263 = *(unsigned long *)v359;
      v264 = *(unsigned long *)&v359[8];
      v265 = *(unsigned long *)v360;
      v266 = v361;
      v269 = *(unsigned long *)&v225[0x41c];
      v270 = *(unsigned long *)&v225[0x41e];
      v271 = *(unsigned long *)&v225[0x420];
      v272 = *(unsigned long *)&v225[0x422];
      v259._0_15_ = SUB1615(*(char (*)[16])&a4[8][0xf],1);
      v258 = SUB161(a4[8],0xf);
      v257._0_15_ = SUB1615(a4[8],0);
      v267 = *(unsigned long *)v362;
      v170 = v216;
      v255 = v182;
      v256 = v214;
      v260 = v223;
      v268 = v180;
      v181 = (char (*)[16])__RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planCs8hsSsqM5tuH_9delta_app(a0,a1,&v170);
      if (!v181) {
        if (*(unsigned long *)v137)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v137[8],*(unsigned long *)v137 << 5,8);
        if (*(unsigned long *)&v28[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v310,*(unsigned long *)&v28[8] << 4,8);
label_100930b00:
        v216 = v235 + v236 * 0x78;
        v132[1] = (unsigned int)((unsigned long)v235 >> 0x20);
        v132[0] = (unsigned int)v235;
        v167._1_7_ = SUB87((unsigned long)v235 >> 8,0);
        v167[0] = (char)v235;
        v173._1_7_ = (undefined7)((unsigned long)v136 >> 8);
        *(char *)&v173 = (char)v136;
        ((unsigned int *)&v138)[1] = (unsigned int)((unsigned long)v216 >> 0x20);
        *(unsigned int *)&v138 = (unsigned int)v216;
        __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendCs8hsSsqM5tuH_9delta_app(v157,v132);
        __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesB1q_ECs8hsSsqM5tuH_9delta_app(a0,a5);
        __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEECs8hsSsqM5tuH_9delta_app(a0,v157);
        if (!a6)
          return (char (*)[16])0;
        if (v230) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v231,(long)v230 * 0x48,8);
          return (char (*)[16])0;
        }
        return (char (*)[16])0;
      }
      goto label_100930d48;
    }
    *(unsigned long *)v135 = 1;
    if (!v187)
      *(unsigned long *)v135 = 2;
label_10092eb68:
    *(unsigned int *)&v359[8] = 0;
    *(unsigned long *)v359 = (unsigned long)a4;
    *(unsigned long *)&v135[8] = (unsigned long)v187;
    v187 = *(long **)a5[2];
    if (*(long *)&(*a5)[8]) { // branch-flip
      if (v187) goto label_1009308e8;
      v194 = 0;
      v187 = (long *)&(*a5)[8];
    }
    else {
      v194 = 1;
      if (!v187)
        v194 = 2;
    }
    *(unsigned int *)&v138 = 0;
    v173._1_7_ = (undefined7)((unsigned long)a5 >> 8);
    *(char *)&v173 = (char)a5;
    v3 = 0;
    v167._1_7_ = SUB87((unsigned long)v187 >> 8,0);
    v167[0] = (char)v187;
    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(v7);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(v135);
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(v132);
    memcpy(v147,v135,0x220);
    v396 = v353;
    v397 = v354;
    v398 = v355;
    v399 = v356;
    v400 = v357;
    v401 = v358;
    v390 = v346;
    v154 = v347;
    v391 = v348;
    v392 = v349;
    v393 = v350;
    v394 = v351;
    v395 = v352;
    v375 = SUB84((unsigned long)v337 >> 0x20,0);
    v374 = v337;
    v378._0_3_ = (undefined3)((unsigned long)v338 >> 0x28);
    v377 = (unsigned long)v338 >> 8;
    v376 = (char)v338;
    v380 = SUB84((unsigned long)v339 >> 0x20,0);
    v379 = (undefined3)((unsigned long)v339 >> 8);
    ((char *)&v378)[3] = (char)v339;
    v381 = v340;
    v383 = (undefined7)((unsigned long)v341 >> 8);
    v382 = (char)v341;
    v385 = (undefined7)(v342 >> 8);
    v384 = (char)v342;
    v388 = (undefined3)((unsigned long)v343 >> 0x28);
    v387 = (unsigned long)v343 >> 8;
    v386 = v343;
    *(unsigned long *)&v389[8] = v345;
    *(unsigned long *)v389 = v344;
    memcpy(&v18,&v7,0x10);
    v371 = (undefined7)((unsigned long)v335 >> 8);
    v370 = (char)v335;
    v373 = (unsigned int)((unsigned long)v336 >> 0x20);
    v372 = v336;
    memcpy(v148,v132,0x220);
    v180 = *(unsigned long *)*a1;
    v182 = *(unsigned long *)&(*a1)[8];
    v227 = *(unsigned long *)a1[1];
    v228 = *(unsigned long *)&a1[1][8];
    memcpy(v149,&v133,0x118);
    *(unsigned __int128 *)v417 = ZEXT816(0);
    v419 = 0xffffffffffffffff;
    v409 = v193;
    v410 = v163;
    v411 = v164;
    v420 = 0;
    v404 = 0;
    v405 = 8;
    *(unsigned __int128 *)v406 = ZEXT816(0);
    v407 = 8;
    v408 = 0;
    if (v213) { // branch-flip
      v189 = 0;
      v222 = 0;
      v181 = v234;
      do {
        v419 = 0xffffffffffffffff;
        v224 = *(unsigned long *)*v181;
        v201 = *(unsigned long *)v181[1];
        v216 = v201 - v189;
        if (*(unsigned long *)v417 <= v222 && v222 - *(unsigned long *)v417)
          __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v18,v222 - *(unsigned long *)v417,0,1);
        if (*(unsigned long *)v417 <= v224 && v224 - *(unsigned long *)v417)
          __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v18,v224 - *(unsigned long *)v417,0,0);
        v222 = *(unsigned long *)&(*v181)[8];
        v216 = 0;
        if (v224 <= v222)
          v216 = v222 - v224;
        v189 = *(unsigned long *)&v181[1][8];
        v418 = 0xffffffffffffffff;
        v224 = (unsigned long)v178[0];
        if (!v178[0]) {
label_10092f6f4:
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10778dedf,0x2f,0x10953abe8);
          a1 = &v234[(long)v213 * 2];
label_10092f70c:
          v181 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InvalidWorktreeMergeE4fromCs8hsSsqM5tuH_9delta_app(a1);
label_10092f714:
          if (*(unsigned long *)v359) {
            v203 = (unsigned long *)(*(unsigned long *)&v135[8] + 0x18);
            v216 = *(unsigned long *)v359;
            do {
              v187 = (long *)*v203;
              if (v187) {
                v199 = *v187;
                *v187 = v199 + -1;
                LORelease();
                if (v199 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v203);
                }
              }
              v203 = &v203[0xf];
              v216 -= 1;
            } while (v216);
          }
          if (*(unsigned long *)v135)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v135[8],*(unsigned long *)v135 * 0x78,8);
          if (v133)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v168,(long)v133 * 0x48,8);
          if (CONCAT44(v132[1],v132[0]))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v167._1_7_,v167[0]),CONCAT44(v132[1],v132[0]) << 5,8);
          if (CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v437,v436),CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138) * 0x48,8);
          if (v441) {
            v203 = (unsigned long *)&v440[1][8];
            v223 = v441;
            do {
              v187 = (long *)*v203;
              if (v187) {
                v216 = *v187;
                *v187 = v216 + -1;
                LORelease();
                if (v216 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v203);
                }
              }
              v203 = &v203[0xf];
              v223 = (char (*)[16])&v223[-1][0xf];
            } while (v223);
          }
          v216 = CONCAT44(v439,v139);
          if (!v216) goto label_100930db4;
          v231 = v440;
          goto label_10092f820;
        }
        if (v148[v224 * 8] & 1) { // branch-flip
          v196 = 0;
          v187 = (long *)v177[v224 * 4 + 1];
          if (*v187 != 1) goto label_10092ed9c;
label_10092ed74:
          v204 = *(unsigned long *)&v178[v224 * 8];
          if (*(unsigned int *)&v187[0x43] <= v204) goto label_10092ed9c;
          v205 = v187[v204 * 0xd + 0x4d];
          if ((unsigned long)v187[v204 * 0xd + 0x50] <= 1)
            v205 = v187[v204 * 0xd + 0x50];
          if (v205) goto label_10092ed9c;
          v199 = v201 - (*(unsigned long *)&v417[8] + v196);
          if (*(unsigned long *)&v417[8] + v196 <= v201 && v199) goto label_10092eda4;
        }
        else {
          v196 = v177[v224 * 4];
          v187 = (long *)v177[v224 * 4 + 1];
          if (*v187 == 1) goto label_10092ed74;
label_10092ed9c:
          v199 = v201 - v196;
          if (v196 <= v201 && v199) {
label_10092eda4:
            v419 = 0;
            __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v18,v199,1,1);
            v224 = (unsigned long)v178[0];
            if (!v178[0]) goto label_10092f6f4;
          }
        }
        if (v148[v224 * 8] & 1) { // branch-flip
          v201 = 0;
          v187 = (long *)v177[v224 * 4 + 1];
          if (*v187 != 1) goto label_10092ee1c;
label_10092edf4:
          v224 = *(unsigned long *)&v178[v224 * 8];
          if (*(unsigned int *)&v187[0x43] <= v224) goto label_10092ee1c;
          v196 = v187[v224 * 0xd + 0x4d];
          if ((unsigned long)v187[v224 * 0xd + 0x50] <= 1)
            v196 = v187[v224 * 0xd + 0x50];
          if (v196) goto label_10092ee1c;
          v199 = v189 - (*(unsigned long *)&v417[8] + v201);
          if (*(unsigned long *)&v417[8] + v201 <= v189 && v199) goto label_10092ee24;
        }
        else {
          v201 = v177[v224 * 4];
          v187 = (long *)v177[v224 * 4 + 1];
          if (*v187 == 1) goto label_10092edf4;
label_10092ee1c:
          v199 = v189 - v201;
          if (v201 <= v189 && v199) {
label_10092ee24:
            __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v18,v199,1,0);
          }
        }
        v419 = 0xffffffffffffffff;
        v181 = &v181[2];
      } while (v181 != &v234[(long)v213 * 2]);
      v418 = 0xffffffffffffffff;
      if (*(unsigned long *)v417 <= v222 && v222 - *(unsigned long *)v417)
        __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v18,v222 - *(unsigned long *)v417,0,1);
      v222 = *(unsigned long *)v417;
      if (*(unsigned long *)v417 != 0xffffffffffffffff) goto label_10092eebc;
    }
    else {
      v222 = 0;
      v418 = 0xffffffffffffffff;
label_10092eebc:
      __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v18,~v222,0,0);
    }
    memcpy(v132,v18,0x6c0);
    __RNvMs8_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_20WorktreeFragmentJoinNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1b_B1b_E5mergeCs8hsSsqM5tuH_9delta_app(v132,0xffffffffffffffff,0,1);
    memcpy(&v135,&v469,0x10);
    *(unsigned long *)v359 = v470;
    if (v454)
      v454 = 0;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v150);
    if (v442)
      v442 = 0;
    if (v465)
      v465 = 0;
    if ((v471 != -1) && (v471))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v472,v471 << 4,8);
    if (v467)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v468,v467 * 0x38,8);
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_10FragmentIdB15_EEECs8hsSsqM5tuH_9delta_app(a0,v135);
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesB1q_ECs8hsSsqM5tuH_9delta_app(a0,a5);
    __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECs8hsSsqM5tuH_9delta_app(v132,a1,v134,a0,&v134,a5,a6 == '\0');
    v156 = CONCAT71(v167._1_7_,v167[0]);
    v306 = CONCAT71(SUB87(v173,1),(char)v173);
    *(unsigned int *)&v23[4] = ((unsigned int *)&v138)[1];
    *(unsigned int *)v23 = (unsigned int)v138;
    *(unsigned int *)&v23[8] = v436;
    *(unsigned int *)&v23[0xc] = v437;
    *(unsigned int *)&v25[8] = v139;
    *(unsigned long *)v25 = (unsigned long)v438;
    *(unsigned int *)&v25[0xc] = v439;
    if (CONCAT44(v132[1],v132[0]) != -1) { // branch-flip
      *(unsigned long *)&v389[8] = (unsigned long)v446;
      *(unsigned long *)v389 = (unsigned long)v445;
      v390 = v447;
      v154 = v448;
      v391 = v449;
      v392 = v450;
      v393 = v451;
      v394 = v452;
      v381 = v440;
      v383 = (undefined7)((unsigned long)v441 >> 8);
      v382 = (char)v441;
      v385 = (undefined7)(CONCAT44(v443,v442) >> 8);
      v384 = (char)v442;
      v388 = (undefined3)((unsigned long)v444 >> 0x28);
      v387 = (unsigned long)v444 >> 8;
      v386 = (char)v444;
      memcpy(&v371,(char *)&v173 + 1,7);
      v370 = v173;
      v375 = v437;
      v374 = v436;
      v380 = v439;
      v35 = (undefined3)((unsigned int)v139 >> 8);
      v378 = CONCAT13((char)v139,(undefined3)((unsigned long)v438 >> 0x28));
      v34 = (unsigned long)v438 >> 8;
      v214 = (char)v438;
      v166 = (char (*)[16])v156;
      *(unsigned long *)v18 = (char[8])CONCAT44(v132[1],v132[0]);
      if (!a6) {
        v181 = (char (*)[16])__RINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19import_missing_fromB15_ECs8hsSsqM5tuH_9delta_app(&a0[0x23],&a5[0x23]);
        if (v181) // branch-flip
          v216 = CONCAT71(v371,v370);
        else {
          if (v154)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v154);
          v154 = 0;
          v216 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23validate_splice_backingCs8hsSsqM5tuH_9delta_app(&a0[0x23],v166,CONCAT71(v371,v370));
          v132[1] = (unsigned int)((unsigned long)v216 >> 0x20);
          v132[0] = (unsigned int)v216;
          if (!v216) goto label_10092f044;
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v132);
          __RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1n_ECs8hsSsqM5tuH_9delta_app(v132,a1,v134,a0,&v134,a5,0);
          v216 = CONCAT44(v132[1],v132[0]);
          v159 = CONCAT71(v167._1_7_,v167[0]);
          v307 = CONCAT71(SUB87(v173,1),(char)v173);
          v308 = CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138);
          v309 = CONCAT44(v437,v436);
          *(unsigned int *)&v26[8] = v139;
          *(unsigned long *)v26 = (unsigned long)v438;
          *(unsigned int *)&v26[0xc] = v439;
          if (v216 != -1) {
            v310 = v445;
            v311 = v446;
            v312 = v447;
            v313 = v448;
            v314 = v449;
            v315 = v450;
            v316 = v451;
            v317 = v452;
            *(unsigned long *)&v137[8] = (unsigned long)v441;
            *(unsigned long *)v137 = (unsigned long)v440;
            *(unsigned int *)&v28[4] = v443;
            *(unsigned int *)v28 = v442;
            *(unsigned long *)&v28[8] = (unsigned long)v444;
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v18);
            if (*(unsigned long *)v18)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v166,(long)*(unsigned long *)v18 * 0x38,8);
            if (CONCAT44(v373,v372))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v375,v374),CONCAT44(v373,v372) * 0x38,8);
            (**(void **)(CONCAT35(v388,CONCAT41(v387,v386)) + 0x20))(v390,*(unsigned long *)v389,*(unsigned long *)&v389[8]);
            if (v154)
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v154);
            v371 = (undefined7)((unsigned long)v307 >> 8);
            v370 = v307;
            v373 = (unsigned int)((unsigned long)v308 >> 0x20);
            v372 = v308;
            v375 = SUB84((unsigned long)v309 >> 0x20,0);
            v374 = v309;
            v377 = SUB164(*(unsigned __int128 *)v26,1);
            v376 = SUB161(*(unsigned __int128 *)v26,0);
            v380 = SUB164(*(unsigned __int128 *)v26,0xc);
            v379 = SUB163(*(unsigned __int128 *)v26,9);
            v378 = SUB164(*(unsigned __int128 *)v26,5);
            v390 = v312;
            v154 = v313;
            v391 = v314;
            v392 = v315;
            v393 = v316;
            v394 = v317;
            *(unsigned long *)&v10[8] = (unsigned long)v311;
            *(unsigned long *)v10 = (unsigned long)v310;
            v383 = SUB167(*(unsigned __int128 *)v137,9);
            v382 = SUB161(*(unsigned __int128 *)v137,8);
            v381 = SUB168(*(unsigned __int128 *)v137,0);
            v166 = (char (*)[16])v159;
            *(unsigned long *)v18 = (char[8])v216;
            v388 = SUB163(*(unsigned __int128 *)v28,0xd);
            v387 = SUB164(*(unsigned __int128 *)v28,9);
            v386 = SUB161(*(unsigned __int128 *)v28,8);
            v385 = SUB167(*(unsigned __int128 *)v28,1);
            v384 = SUB161(*(unsigned __int128 *)v28,0);
            if (v313)
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v154);
            v154 = 0;
            __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v135,v18);
            v446 = (char (*)[16])*(unsigned long *)&v389[8];
            v447 = v390;
            v448 = v154;
            v449 = v391;
            v450 = v392;
            v451 = v393;
            v452 = v394;
            v181 = (char (*)[16])CONCAT35((undefined3)v378,CONCAT41(v377,v376));
            v3 = CONCAT31(v379,((char *)&v378)[3]);
            v437 = v375;
            v436 = v374;
            v439 = v380;
            v440 = v381;
            v223 = (char (*)[16])CONCAT71(v383,v382);
            v211 = (char (*)[16])CONCAT35(v388,CONCAT41(v387,v386));
            v443 = (unsigned int)((undefined7)v385 >> 0x18);
            v442 = (int)CONCAT71(v385,v384);
            v445 = (char (*)[16])*(unsigned long *)v389;
            v167._1_7_ = SUB167(*(unsigned __int128 *)v18,9);
            v167[0] = SUB161(*(unsigned __int128 *)v18,8);
            v132[1] = SUB164(*(unsigned __int128 *)v18,4);
            v132[0] = SUB164(*(unsigned __int128 *)v18,0);
            ((unsigned int *)&v138)[1] = v373;
            *(unsigned int *)&v138 = v372;
            v181 = (char (*)[16])__RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planCs8hsSsqM5tuH_9delta_app(a0,a1,v132);
            if (!v181) {
              v180 = __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23validate_splice_backingCs8hsSsqM5tuH_9delta_app(&a0[0x23],*(unsigned long *)&v135[8],*(unsigned long *)v359);
              __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage3new(v132,a1,4);
              v181 = (char (*)[16])__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E7contextNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageECs8hsSsqM5tuH_9delta_app(v180,v132);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index14content_splice13ContentSpliceNtNtBM_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v135);
            if (*(unsigned long *)v135)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v135[8],*(unsigned long *)v135 * 0x38,8);
            goto label_10092f8c4;
          }
label_10092f844:
          v181 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCs8hsSsqM5tuH_9delta_app(&v159);
          v216 = CONCAT71(v371,v370);
        }
        if (v216) {
          v166 = SUB168(*(unsigned __int128 *)v29,8);
          v203 = (unsigned long *)&v166[2][8];
          do {
            if (v203[-1])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v203,v203[-1] << 6,8);
            v203 = &v203[7];
            v216 -= 1;
          } while (v216);
        }
        if (*(unsigned long *)v18)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v166,(long)*(unsigned long *)v18 * 0x38,8);
        if (CONCAT44(v373,v372))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v375,v374),CONCAT44(v373,v372) * 0x38,8);
        (**(void **)(CONCAT35(v388,CONCAT41(v387,v386)) + 0x20))(v390,*(unsigned long *)v389,*(unsigned long *)&v389[8]);
        if (v154)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v154);
        goto label_10092f8c4;
      }
label_10092f044:
      v446 = (char (*)[16])*(unsigned long *)&v389[8];
      v447 = v390;
      v448 = v154;
      v449 = v391;
      v450 = v392;
      v451 = v393;
      v452 = v394;
      v181 = (char (*)[16])CONCAT35((undefined3)v378,CONCAT41(v377,v376));
      v3 = CONCAT31(v379,((char *)&v378)[3]);
      v437 = v375;
      v436 = v374;
      v439 = v380;
      v440 = v381;
      v223 = (char (*)[16])CONCAT71(v383,v382);
      v211 = (char (*)[16])CONCAT35(v388,CONCAT41(v387,v386));
      v443 = (unsigned int)((undefined7)v385 >> 0x18);
      v442 = (int)CONCAT71(v385,v384);
      v445 = (char (*)[16])*(unsigned long *)v389;
      v167._1_7_ = SUB167(*(unsigned __int128 *)v18,9);
      v167[0] = SUB161(*(unsigned __int128 *)v18,8);
      v132[1] = SUB164(*(unsigned __int128 *)v18,4);
      v132[0] = SUB164(*(unsigned __int128 *)v18,0);
      ((unsigned int *)&v138)[1] = v373;
      *(unsigned int *)&v138 = v372;
      v181 = (char (*)[16])__RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18apply_content_planCs8hsSsqM5tuH_9delta_app(a0,a1,v132);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v134);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v151);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v152);
      if (v153[0])
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v153);
    }
    else {
      v181 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCs8hsSsqM5tuH_9delta_app(&v156);
label_10092f8c4:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v134);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v151);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v152);
      if (v153[0])
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v153);
    }
    if (v223)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v211,(long)v223 << 5,8);
  }
  if (!v181) {
    __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_13FragmentAliasB15_EEECs8hsSsqM5tuH_9delta_app(a0,&v136);
    return (char (*)[16])0;
  }
label_100930db4:
  if (v236) {
    v203 = (unsigned long *)(v235 + 0x18);
    v216 = v236;
    do {
      v187 = (long *)*v203;
      if (v187) {
        v199 = *v187;
        *v187 = v199 + -1;
        LORelease();
        if (v199 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v203);
        }
      }
      v203 = &v203[0xf];
      v216 -= 1;
    } while (v216);
  }
  if (v136)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v235,v136 * 0x78,8);
  return v181;
label_10092fb64:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v189,v222,0x10953b650);
  v192 = (char *)CONCAT44(v132[1],v132[0]);
  v223 = v231;
label_10092fb70:
  v231 = v223;
  v132[1] = (unsigned int)((unsigned long)v192 >> 0x20);
  v132[0] = (unsigned int)v192;
  if (0x15 <= v181) // branch-flip
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB14_5delta7DeltaIdENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtB12_8AliasKeyB1V_ENvMsx_B12_BZ_3keyE0INtNtB2q_3vec3VecBZ_EEB14_(v220,v181,v132);
  else {
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1r_5delta7DeltaIdENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtB1p_8AliasKeyB2i_ENvMsx_B1p_B1m_3keyE0ECs8hsSsqM5tuH_9delta_app(v220,v181);
  }
  v192 = (char *)CONCAT44(v132[1],v132[0]);
  v216 = *(long *)&a0[5][8];
  v193 = *(char **)a0[7];
label_10092f440:
  if (v216) { // branch-flip
    if (!v193) {
      v198 = 0;
      v193 = &a0[5][8];
      goto label_10092fbb4;
    }
label_10092fa70:
    v132[1] = (unsigned int)((unsigned long)v192 >> 0x20);
    v132[0] = (unsigned int)v192;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x109536de0);
label_10092fa88:
    v184 = &v160;
label_100930c1c:
    v181 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCs8hsSsqM5tuH_9delta_app(v184);
  }
  else {
    v198 = 1;
    if (!v193)
      v198 = 2;
label_10092fbb4:
    v197 = &a0[5];
    v457 = 0;
    v447._1_7_ = (undefined7)((unsigned long)v97 >> 8);
    v447 = CONCAT71(SUB87(v447,1),2);
    v453 = 2;
    v455 = 0xff;
    v112 = 0;
    v167._1_7_ = SUB87((unsigned long)v193 >> 8,0);
    v167[0] = (char)v193;
    v211 = (char (*)[16])((long)v221 + (long)v181 * 0x78);
    v233 = v218;
    if (v181) {
      v181 = (char (*)[16])&v133;
      v193 = v135;
      do {
        v220 = (char (*)[16])&v221[7][8];
        v363 = *(unsigned long *)v221[4];
        v364 = *(char (**)[16])&v221[4][8];
        v365 = *(char (**)[16])v221[5];
        v366 = *(unsigned long *)&v221[5][8];
        v367 = *(unsigned long *)v221[6];
        v368 = *(unsigned long *)&v221[6][8];
        v369 = v221[7][0];
        *(unsigned __int128 *)v135 = *v221;
        v180 = *(unsigned long *)v221[1];
        *(unsigned __int128 *)v359 = v221[1];
        v223 = *(char (**)[16])v221[2];
        *(unsigned __int128 *)v360 = v221[2];
        *(unsigned __int128 *)v362 = v221[3];
        *(unsigned short *)&v172[4] = *(unsigned short *)&v221[7][6];
        *(unsigned int *)v172 = *(unsigned int *)&v221[7][2];
        if (v221[7][1] == 2) break;
        v288 = (char)((unsigned long)*(unsigned long *)&(*v221)[8] >> 0x38);
        v287 = (undefined7)*(unsigned long *)&(*v221)[8];
        v290 = (unsigned long)v180 >> 0x38;
        v289 = (undefined7)v180;
        v291 = (char)((unsigned long)*(unsigned long *)&v221[1][8] >> 0x38);
        v162 = (undefined7)*(unsigned long *)&v221[1][8];
        v294 = *(unsigned long *)v362;
        v295 = (char (*)[16])*(unsigned long *)&v362[8];
        v7[0xf] = v288;
        v7._0_15_ = *(char (*)[15])*v221;
        v134 = *(char (**)[16])*v221;
        v292 = v223;
        v293 = *(unsigned long *)&v221[2][8];
        v296 = v363;
        v297 = v364;
        v298 = v365;
        v299 = v366;
        v300 = v367;
        v301 = v368;
        v302 = v369;
        v303 = v221[7][1];
        v304 = *(unsigned int *)&v221[7][2];
        v305 = *(unsigned short *)&v221[7][6];
        v335 = v223;
        v336 = *(unsigned long *)&v221[2][8];
        v337 = *(unsigned long *)v362;
        v338 = (char (*)[16])*(unsigned long *)&v362[8];
        v339 = v363;
        v340 = v364;
        v341 = v365;
        v342 = v366;
        v343 = v367;
        v344 = v368;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE4seekB2q_ECs8hsSsqM5tuH_9delta_app(v132,v7,0);
        if (!v457) {
label_100930984:
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
          goto label_10093099c;
        }
        v216 = (unsigned long)v457 << 3;
        v188 = (char (*)[16])v161;
        v223 = v456;
        while( true ) {
          v199 = *(long *)*v223;
          v222 = *(unsigned long *)*v188;
          v189 = *(unsigned int *)(v199 + 0x1228);
          if (*(unsigned int *)(v199 + 0x10) & 1) break;
          v223 = (char (*)[16])v161;
          if (v189 <= v222) goto label_100930e7c;
          v223 = (char (*)[16])(v199 + v222 * 8 + 0x1230);
          v216 -= 8;
          v188 = (char (*)[16])&(*v188)[8];
          if (!v216) goto label_100930984;
        }
        ((char *)&v378)[3] = (char)v296;
        v37 = ((char *)&v378)[3];
        *(char *)&v372 = (char)v293;
        v214 = v372;
        v375 = SUB84((unsigned long)v294 >> 0x20,0);
        v3 = v375;
        v382 = (char)v298;
        ((char *)&v378)[3] = (char)v294;
        v42 = ((char *)&v378)[3];
        v379 = (undefined3)((unsigned long)v294 >> 8);
        v35 = v379;
        if (v189 <= v222) { // branch-flip
label_10092ff54:
          v383 = (undefined7)((unsigned long)v296 >> 8);
          v385 = (undefined7)((unsigned long)v297 >> 8);
          v384 = SUB81(v297,0);
          v388 = (undefined3)((unsigned long)v298 >> 0x28);
          v387 = (unsigned long)v298 >> 8;
          *(unsigned long *)&v389[8] = v300;
          *(unsigned long *)v389 = v299;
          v390 = v301;
          v216 = CONCAT26(v305,CONCAT42(v304,CONCAT11(v303,v302)));
          ((char *)&v166)[7] = v288;
          memcpy(&v166,&v287,7);
          *(unsigned long *)v18 = (char[8])v134;
          v371 = (undefined7)(CONCAT17(v290,v289) >> 8);
          v370 = (char)v289;
          v373 = (unsigned int)(CONCAT17(v291,v162) >> 0x20);
          v372 = (unsigned int)v162;
          v378._0_3_ = (undefined3)((unsigned long)v293 >> 0x28);
          v377 = (unsigned long)v293 >> 8;
          v375 = SUB84((unsigned long)v292 >> 0x20,0);
          v374 = (unsigned int)v292;
          v381 = v295;
          v378 = CONCAT13(v42,(undefined3)v378);
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(v132,v18,1);
        }
        else {
          v199 += v222 * 0x78;
          v318 = *(char (**)[16])(v199 + 0x1250);
          v320 = (undefined7)((unsigned long)*(unsigned long *)(v199 + 0x1258) >> 8);
          v319 = (char)*(unsigned long *)(v199 + 0x1258);
          v180 = *(unsigned long *)(v199 + 0x1268);
          v322 = (undefined7)((unsigned long)*(unsigned long *)(v199 + 0x1260) >> 8);
          v321 = (char)*(unsigned long *)(v199 + 0x1260);
          v324 = (undefined3)((unsigned long)v180 >> 0x28);
          v323 = (unsigned long)v180 >> 8;
          v142 = (char)v180;
          v325 = *(unsigned long *)(v199 + 0x1270);
          v333 = *(unsigned long *)(v199 + 0x1298);
          v326 = *(char (**)[16])(v199 + 0x1278);
          v328 = (undefined7)((unsigned long)*(unsigned long *)(v199 + 0x1280) >> 8);
          v327 = (char)*(unsigned long *)(v199 + 0x1280);
          v180 = *(unsigned long *)(v199 + 0x1290);
          v330 = (undefined7)((unsigned long)*(unsigned long *)(v199 + 0x1288) >> 8);
          v329 = (char)*(unsigned long *)(v199 + 0x1288);
          v332 = (undefined3)((unsigned long)v180 >> 0x28);
          v331 = (unsigned long)v180 >> 8;
          v143 = (char)v180;
          v380 = SUB84((unsigned long)v296 >> 0x20,0);
          v379 = (undefined3)((unsigned long)v296 >> 8);
          v371 = (undefined7)((unsigned long)v292 >> 8);
          v370 = (char)v292;
          v373 = (unsigned int)((unsigned long)v293 >> 0x20);
          v372 = v293;
          v378._0_3_ = (undefined3)((unsigned long)v295 >> 0x28);
          v378 = CONCAT13(v37,(undefined3)v378);
          v377 = (unsigned long)v295 >> 8;
          v376 = (char)v295;
          v374 = v294;
          v381 = v297;
          v383 = (undefined7)((unsigned long)v298 >> 8);
          v388 = (undefined3)((unsigned long)v300 >> 0x28);
          v387 = (unsigned long)v300 >> 8;
          v386 = v300;
          v385 = (undefined7)(v299 >> 8);
          v384 = (char)v299;
          *(unsigned long *)v389 = v301;
          if ((((char)v325 != v37) || (v318 != v292)) || (v319 != v214)) goto label_10092ff54;
          v36 = (undefined7)((unsigned long)v293 >> 8);
          v41 = (undefined7)((unsigned long)v294 >> 8);
          if (v319) {
            if ((*(char (**)[16])(v199 + 0x1230) == v134) && (CONCAT17(v142,v322) == CONCAT17(v376,v41) && CONCAT17(v321,v320) == CONCAT17(v42,v36))) goto label_10092fe70;
            goto label_10092ff54;
          }
          if ((*(char (**)[16])(v199 + 0x1230) != v134) || ((CONCAT17(v321,v320) != CONCAT17(v42,v36) || CONCAT17(v142,v322) != CONCAT17(v376,v41)) || v323 != v377)) goto label_10092ff54;
label_10092fe70:
          v389[0] = (char)v301;
          if ((((char)v333 != v389[0]) || (v326 != v297)) || (v327 != v382)) goto label_10092ff54;
          if (!v327) {
            if ((CONCAT17(v329,v328) == CONCAT17(v384,v383) && CONCAT17(v143,v330) == CONCAT17(v386,v385)) && v331 == v387) goto label_10092fefc;
            goto label_10092ff54;
          }
          if (CONCAT17(v143,v330) != CONCAT17(v386,v385) || CONCAT17(v329,v328) != CONCAT17(v384,v383)) goto label_10092ff54;
label_10092fefc:
          if (*(long *)(v199 + 0x1238) != CONCAT17(v288,v287)) goto label_10092ff54;
          if (v303 & 1) { // branch-flip
label_10092ff0c:
            v383 = (undefined7)((unsigned long)v296 >> 8);
            v382 = v296;
            v385 = (undefined7)((unsigned long)v297 >> 8);
            v384 = SUB81(v297,0);
            v388 = (undefined3)((unsigned long)v298 >> 0x28);
            v387 = (unsigned long)v298 >> 8;
            v386 = (char)v298;
            *(unsigned long *)&v389[8] = v300;
            *(unsigned long *)v389 = v299;
            v390 = v301;
            v216 = CONCAT26(v305,CONCAT42(v304,CONCAT11(v303,v302)));
            ((char *)&v166)[7] = v288;
            memcpy(&v166,&v287,7);
            *(unsigned long *)v18 = (char[8])v134;
            v371 = (undefined7)(CONCAT17(v290,v289) >> 8);
            v370 = (char)v289;
            v373 = (unsigned int)(CONCAT17(v291,v162) >> 0x20);
            v372 = (unsigned int)v162;
            v378._0_3_ = (undefined3)((unsigned long)v293 >> 0x28);
            v377 = (unsigned long)v293 >> 8;
            v376 = v293;
            v375 = SUB84((unsigned long)v292 >> 0x20,0);
            v374 = (unsigned int)v292;
            v381 = v295;
            v380 = SUB84((unsigned long)v294 >> 0x20,0);
            v379 = (undefined3)((unsigned long)v294 >> 8);
            ((char *)&v378)[3] = (char)v294;
            __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMs6_B1a_INtB1a_13FragmentIndexB23_B3o_E14insert_aliasesINtNtNtNtB2v_4iter8adapters6cloned6ClonedINtNtNtB2v_5slice4iter4IterB17_EEEs1_0ECs8hsSsqM5tuH_9delta_app(v132,1,v18);
          }
          else if (CONCAT17(v291,v162)) {
            v216 = __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1b_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB19_8AliasKeyB22_EENtNtB7_9allocator12ArcAllocatorE4itemCs8hsSsqM5tuH_9delta_app(v132);
            if ((v216) && (!*(long *)(v216 + 0x18))) goto label_10092ff0c;
            v187 = (long *)CONCAT17(v291,v162);
            if (v187) {
              v216 = *v187;
              *v187 = v216 + -1;
              LORelease();
              if (v216 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(&v162);
              }
            }
          }
        }
        v221 = v220;
      } while (v220 != v211);
    }
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v163);
    v288 = (char)((unsigned long)v234 >> 0x38);
    v287 = SUB87(v234,0);
    v290 = (unsigned long)v213 >> 0x38;
    v289 = SUB87(v213,0);
    v291 = (char)((unsigned long)&v234[(long)v215 * 2] >> 0x38);
    v162 = SUB87(&v234[(long)v215 * 2],0);
    v450 = NULL;
    v134 = v234;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBK_Ej4_EINtNtNtNtBR_4iter6traits7collect6ExtendBJ_E6extendINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterBJ_EECs8hsSsqM5tuH_9delta_app(v132,&v134);
    v181 = v450;
    v392 = v450;
    v390 = v447;
    v154 = v448;
    v391 = v449;
    v375 = v437;
    v374 = v436;
    v378._0_3_ = (undefined3)((unsigned long)v438 >> 0x28);
    v377 = (unsigned long)v438 >> 8;
    v376 = (char)v438;
    v380 = v439;
    v379 = (undefined3)((unsigned int)v139 >> 8);
    ((char *)&v378)[3] = (char)v139;
    v381 = v440;
    v383 = (undefined7)((unsigned long)v441 >> 8);
    v382 = (char)v441;
    v385 = (undefined7)(CONCAT44(v443,v442) >> 8);
    v384 = (char)v442;
    v388 = (undefined3)((unsigned long)v444 >> 0x28);
    v387 = (unsigned long)v444 >> 8;
    v386 = (char)v444;
    *(unsigned long *)&v389[8] = (unsigned long)v446;
    *(unsigned long *)v389 = (unsigned long)v445;
    v215 = (char *)CONCAT44(v132[1],v132[0]);
    v19[8] = v167[0];
    *(unsigned long *)v19 = (unsigned long)v215;
    v19[9] = v167[1];
    v19[10] = v167[2];
    v19[0xb] = v167[3];
    v19[0xc] = v167[4];
    v19[0xd] = v167[5];
    v19[0xe] = v167[6];
    v19[0xf] = v167[7];
    v373 = ((unsigned int *)&v138)[1];
    v372 = v138;
    v166 = SUB168(*(unsigned __int128 *)v19,8);
    v193 = v215;
    if (v450 <= (char (*)[16])0x4) {
      v166 = v450;
      v193 = v18;
    }
    v223 = (char (*)[16])__RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan30apply_edit_with_payload_rangesNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1J_ECs8hsSsqM5tuH_9delta_app(v132,a0,a4,a1,v193,v166);
    if ((char (*)[16])0x5 <= v181)
      v223 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v215,(long)v181 << 5,8);
    memcpy((char *)&v21[1] + 1,(char *)&v173 + 1,7);
    *(char *)&v21[1] = (char)v173;
    v21[0] = (char (*)[16])CONCAT71(v167._1_7_,v167[0]);
    v238 = CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138);
    v239 = CONCAT44(v437,v436);
    *(unsigned int *)&v27[8] = v139;
    *(unsigned long *)v27 = (unsigned long)v438;
    *(unsigned int *)&v27[0xc] = v439;
    if (v132[0] & 1) {
      v184 = v21;
      goto label_100930c1c;
    }
    v181 = (char (*)[16])v21;
label_1009300cc:
    v188 = (char (*)[16])v132;
    *(unsigned __int128 *)v28 = v181[1];
    v211 = *(char (**)[16])v181[2];
    v183 = ((char (**)[16])v181[2])[1];
    *(unsigned __int128 *)v137 = *v181;
    *(unsigned __int128 *)v18 = ZEXT816(8) << 0x40;
    v373 = 0;
    v372 = 0;
    v371 = 0;
    v370 = '\0';
    v380 = 0;
    v379 = 0;
    v375 = 0;
    v374 = 1;
    v378 = 0;
    v377 = 0;
    v376 = '\0';
    v310 = v211; // branch-flip
    v311 = v183;
    if (*(long *)&a0[0x2e][8]) {
      v223 = (char (*)[16])__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3newCs8hsSsqM5tuH_9delta_app(v132);
      v134 = (char (*)[16])CONCAT44(v132[1],v132[0]);
      v20[8] = v167[0];
      *(unsigned long *)v20 = (unsigned long)v134;
      v20[9] = v167[1];
      v20[10] = v167[2];
      v20[0xb] = v167[3];
      v20[0xc] = v167[4];
      v20[0xd] = v167[5];
      v20[0xe] = v167[6];
      v20[0xf] = v167[7];
      v288 = SUB71(v167._1_7_,6);
      v287 = SUB167(*(unsigned __int128 *)v20,8);
      v290 = (char)((undefined7)SUB87(v173,1) >> 0x30);
      v289 = (undefined7)CONCAT71(SUB87(v173,1),(char)v173);
      v291 = (char)((unsigned int)((unsigned int *)&v138)[1] >> 0x18);
      v162 = (undefined7)CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138);
      v292 = (char (*)[16])CONCAT44(v437,v436);
    }
    else {
      v134 = NULL;
    }
    if (v218) { // branch-flip
      v179 = 0;
      v234 = &v211[(long)v183];
      v233 = (char (*)[16])((long)v231 + (long)v218 * 0x48);
      v222 = 0;
      v181 = v231;
      do {
        v5 = v181[4][0];
        v6 = v5 - 2;
        if (v5 <= 1)
          v6 = 1;
        if (2 <= v6) // branch-flip
          v183 = (char (*)[16])&v181[1][8];
        else {
          v183 = &v181[1];
          if (!v6)
            v183 = (char (*)[16])((unsigned char)v181[1][0] * 8UL + 0x107790028);
        }
        v189 = *(unsigned long *)*v183 + v222;
        if (CARRY8(*(unsigned long *)*v183,v222)) {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v132);
          v185 = "merge payload length overflowedaccepted marker range splits a UTF-8 charactermerge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
          v180 = 0x1f;
          goto label_100930d08;
        }
        if (v179) {
          v183 = v211;
          if (v188) goto label_1009301ec;
        }
        else if (v211 != v234) { // branch-flip
          v183 = &v211[1];
          v188 = v211;
label_1009301ec:
          v201 = *(unsigned long *)*v188;
          v211 = v183;
          if (v201 < v189) {
            v224 = v222;
            if (v222 <= v201)
              v224 = v201;
            v204 = *(unsigned long *)&(*v188)[8];
            v196 = v189;
            if (v204 <= v189)
              v196 = v204;
            v216 = v196 - v224;
            v211 = v223;
            if (v224 <= v196 && v216) {
              v224 -= v222;
              if (v5 != 2) { // branch-flip
                v214 = (*v181)[0];
                if (v214 != '\xff') { // branch-flip
                  if (!CARRY8(*(unsigned long *)&(*v181)[8],v224)) {
                    if (v214) { // branch-flip
                      if (v214 != '\x01') // branch-flip
                        v223 = a5;
                      else {
                        v223 = a4;
                      }
                    }
                    else {
                      v223 = a3;
                    }
                    v223 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB11_ECs8hsSsqM5tuH_9delta_app(v223,&v181[1],v224,v216,*(unsigned long *)&(*v181)[8] + v224,v18,&v134);
                    v211 = NULL;
                    if (!v223) goto label_10093031c;
                    goto label_100930d0c;
                  }
label_100930ce8:
                  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v132);
                  v185 = "merge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
                  v180 = 0x20;
                }
                else {
label_100930cc4:
                  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v132);
                  v185 = "merge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
                  v180 = 0x17;
                }
              }
              else {
                v196 -= v222;
                if (v224 <= v196) {
                  v205 = *(unsigned long *)((unsigned char)v181[1][0] * 8UL + 0x107790028);
                  if ((v196 <= v205) && ((v199 = *(long *)((unsigned char)v181[1][0] * 8UL + 0x10953ccb0), v224 == v205 || (((v201 <= v222 || ('\xc0' <= *(char *)(v199 + v224))) && ((v196 == v205 || ('\xc0' <= *(char *)(v199 + v196))))))))) {
                    v223 = (char (*)[16])__RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v18,v199 + v224,v216);
                    if (!v223) {
                      v211 = NULL;
                      if (v134) {
                        v180 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3lenCs8hsSsqM5tuH_9delta_app(&v134);
                        v211 = (char (*)[16])__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8hsSsqM5tuH_9delta_app(&v134,v180,v180,v199 + v224,v216);
                      }
                      goto label_10093031c;
                    }
                    goto label_100930d0c;
                  }
                }
label_100930c7c:
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v132);
                v185 = "accepted marker range splits a UTF-8 charactermerge source is missingmerge source position overflowedmerge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code";
                v180 = 0x2e;
              }
label_100930d08:
              v223 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(v185,v180,v132);
              goto label_100930d0c;
            }
label_10093031c:
            v223 = v211;
            if (v204 <= v189) {
              if (v5 == 2) {
                do {
                  v219 = v183;
                  if (v219 == v234) {
                    v188 = NULL;
                    v211 = v219;
                    break;
                  }
                  v211 = &v219[1];
                  v201 = *(unsigned long *)*v219;
                  v188 = v219;
                  if (v189 <= v201) {
                    break;
                  }
                  v224 = v222;
                  if (v222 <= v201)
                    v224 = v201;
                  v204 = *(unsigned long *)&(*v219)[8];
                  v196 = v189;
                  if (v204 <= v189)
                    v196 = v204;
                  v216 = v196 - v224;
                  if (v224 <= v196 && v216) {
                    v224 -= v222;
                    v205 = *(unsigned long *)((unsigned char)v181[1][0] * 8UL + 0x107790028);
                    v196 -= v222;
                    if ((v196 < v224 || v205 < v196) || ((v199 = *(long *)((unsigned char)v181[1][0] * 8UL + 0x10953ccb0), v224 != v205 && (((v222 < v201 && (*(char *)(v199 + v224) < '\xc0')) || ((v196 != v205 && (*(char *)(v199 + v196) <= '\xbf')))))))) goto label_100930c7c;
                    v223 = (char (*)[16])__RNvMsj_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_15CapturedContent9push_text(v18,v199 + v224,v216);
                    if (v223) goto label_100930d0c;
                    v223 = NULL;
                    if (v134) {
                      v139 = 0;
                      ((unsigned int *)&v138)[1] = 0;
                      *(unsigned int *)&v138 = 0;
                      v36 = 0;
                      v214 = '\0';
                      v438 = NULL;
                      v3 = 0;
                      v194 = 0;
                      v167[1] = '\0';
                      v167[2] = '\0';
                      v167[3] = '\0';
                      v167[4] = '\0';
                      v167[5] = '\0';
                      v167[6] = '\0';
                      v167[7] = '\0';
                      v167[0] = '\0';
                      if (*(unsigned int *)v134[2]) { // branch-flip
                        v208 = *(unsigned int *)v134[2] * 0x38UL;
                        v193 = &v134[2][8];
                        do {
                          v215 = &v193[0x38];
                          __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v132,v193,1);
                          v208 -= 0x38;
                          v193 = v215;
                        } while (v208);
                        v180 = CONCAT44(v132[1],v132[0]);
                      }
                      else {
                        v180 = 0;
                      }
                      v223 = (char (*)[16])__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8hsSsqM5tuH_9delta_app(&v134,v180,v180,v199 + v224,v216);
                    }
                  }
                  v183 = v211;
                } while (v204 <= v189);
                goto label_100930168;
              }
              do {
                v211 = v183;
                if (v211 == v234) {
                  v188 = NULL;
                  v183 = v211;
                  goto label_10093052c;
                }
                v201 = *(unsigned long *)*v211;
                if (v189 <= v201) break;
                v224 = v222;
                if (v222 <= v201)
                  v224 = v201;
                v196 = *(unsigned long *)&(*v211)[8];
                v201 = v189;
                if (v196 <= v189)
                  v201 = v196;
                if (v224 <= v201 && v201 - v224) {
                  v214 = (*v181)[0];
                  if (v214 == '\xff') goto label_100930cc4;
                  v204 = v224 - v222;
                  if (CARRY8(*(unsigned long *)&(*v181)[8],v204)) goto label_100930ce8;
                  if (v214 != '\x02') { // branch-flip
                    if (v214 != '\x01') // branch-flip
                      v223 = a3;
                    else {
                      v223 = a4;
                    }
                  }
                  else {
                    v223 = a5;
                  }
                  v223 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb13worktree_text20capture_merge_sourceNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB11_ECs8hsSsqM5tuH_9delta_app(v223,&v181[1],v204,v201 - v224,*(unsigned long *)&(*v181)[8] + v204,v18,&v134);
                  if (v223) goto label_100930d0c;
                }
                v183 = &v211[1];
              } while (v196 <= v189);
              v183 = &v211[1];
              v188 = v211;
            }
label_10093052c:
            v211 = v183;
          }
        }
        else {
          v188 = NULL;
          v211 = v234;
        }
label_100930168:
        v181 = (char (*)[16])&v181[4][8];
        v179 = 1;
        v222 = v189;
      } while (v181 != v233);
      if (!v188) goto label_10093054c;
label_100930634:
      v223 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app("merge payload selection exceeds its recipemerge source sparse fragments do not cover the selected rangemerge source base range has no backing blobinsertion payloads differ for the same delta idattempt to join into collection with len > usize::MAXvalueassertion failed: src.len() == dst.len()internal error: entered unreachable code",0x2a);
label_100930d0c:
      if (v134) { // branch-flip
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v134);
        if (*(unsigned long *)v18) goto label_100930e50;
label_100930d24:
        v216 = CONCAT44(v373,v372);
      }
      else {
        if (!*(unsigned long *)v18) goto label_100930d24;
label_100930e50:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v166,(long)*(long *)v18 * 0x38,8);
        v216 = CONCAT44(v373,v372);
      }
      v218 = v223;
      if (v216)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v4,v195),v216,1);
label_100930d38:
      v181 = (char (*)[16])__RNCINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB8_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17apply_merge_innerB19_B19_B19_Es_0Cs8hsSsqM5tuH_9delta_app(a1,v218);
    }
    else {
      if (v183) goto label_100930634;
label_10093054c:
      v213 = *(unsigned long *)v18;
      v181 = v166;
      v194 = CONCAT31(v379,((char *)&v378)[3]);
      v180 = CONCAT71(v371,v370);
      *(unsigned int *)&v15[8] = v372;
      *(unsigned long *)v15 = v180;
      *(unsigned int *)&v15[0xc] = v373;
      v241 = CONCAT44(v375,v374);
      v242 = CONCAT35((undefined3)v378,CONCAT41(v377,v376));
      v220 = (char (*)[16])v132;
      v167._1_7_ = SUB167(*(unsigned __int128 *)v15,9);
      v214 = v372;
      v3 = SUB74((undefined7)v371 >> 0x18,0);
      v195 = (unsigned int)v180;
      v173._1_7_ = (undefined7)((unsigned long)v241 >> 8);
      *(char *)&v173 = (char)v374;
      ((unsigned int *)&v138)[1] = (unsigned int)((unsigned long)v242 >> 0x20);
      *(unsigned int *)&v138 = (unsigned int)CONCAT41(v377,v376);
      v244 = (char (*)[16])CONCAT17(v290,v289);
      v245 = (char (*)[16])CONCAT17(v291,v162);
      v438 = v134;
      v439 = SUB84(CONCAT17(v288,v287) >> 0x20,0);
      v139 = (unsigned int)v287;
      v437 = v380;
      v443 = (unsigned int)((unsigned long)v292 >> 0x20);
      v442 = (int)v292;
      v243 = (char (*)[16])CONCAT44(v439,v139);
      v246 = v292;
      a4 = (char (*)[16])v158;
      v193 = (char *)CONCAT44(v380,v194);
      *(unsigned long *)&v24[8] = (unsigned long)v134;
      *(unsigned long *)v24 = (unsigned long)v193;
      v218 = v166;
      if (*(unsigned long *)v18 == 0xffffffffffffffff) goto label_100930d38;
      v169 = (char (*)[16])*(unsigned long *)v18;
      v277 = v166;
      v279 = *(unsigned long *)&v15[8];
      v171 = v134;
      *(unsigned __int128 *)v172 = *(char (*)[16])&a0[0x2e][8];
      v253 = SUB168(*(char (*)[16])&a0[0x2f][8],8);
      v252 = SUB168(*(char (*)[16])&a0[0x2f][8],0);
      v254 = *(unsigned long *)&a0[0x30][8];
      *(unsigned long *)*(char (*)[16])&a0[0x2e][8] = 0;
      v278 = v180; // branch-flip
      v280 = v241;
      v281 = v242;
      v282 = v193;
      v283 = v243;
      v284 = v244;
      v285 = v245;
      v286 = v246;
      if (v193) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v223);
        v211 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
        if (!v211) {
          *(unsigned __int128 *)v29 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
          v189 = SUB168(*(unsigned __int128 *)v29,8);
          v222 = SUB168(*(unsigned __int128 *)v29,0);
          v223 = a4;
label_100930e7c:
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v222,v189,0x10953b050);
          goto label_100930e88;
        }
        *(unsigned long *)*v211 = 0;
        *(char **)&(*v211)[8] = v193;
        v234 = (char (*)[16])0x1;
      }
      else {
        v234 = NULL;
        v211 = (char (*)[16])0x8;
      }
      v225 = (unsigned int *)v18;
      *(unsigned __int128 *)v29 = *a1;
      *(unsigned __int128 *)v30 = a1[1];
      v373 = SUB164(*(unsigned __int128 *)v30,0xc);
      v372 = SUB164(*(unsigned __int128 *)v30,8);
      v371 = SUB167(*(unsigned __int128 *)v30,1);
      v370 = SUB161(*(unsigned __int128 *)v30,0);
      __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20edit_content_splices(v132,v18,v137,v211,v234);
      v214 = v167[0];
      if (v167[0] == '\x02') {
        v227 = CONCAT44(v437,v436);
        v180 = CONCAT71(SUB87(v173,1),(char)v173);
        v182 = CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138);
        v228 = *(unsigned long *)&v24[8];
        v168 = (char (*)[16])*(unsigned long *)&v24[8];
        v318 = v243;
        v322 = (undefined7)((unsigned long)v245 >> 8);
        v321 = SUB81(v245,0);
        v320 = (undefined7)((unsigned long)v244 >> 8);
        v319 = (char)v244;
        v324 = (undefined3)((unsigned long)v246 >> 0x28);
        v323 = (unsigned long)v246 >> 8;
        v142 = SUB81(v246,0);
        v133 = &v137;
        if (!*(char (**)[16])v172) goto label_100930900;
        v429 = (char (*)[16])*(unsigned long *)&v251[2];
        v430 = v252;
        v432 = v254;
        v431 = v253;
        v155 = *(char (**)[16])v172;
        if (!(char (*)[16])*(unsigned long *)&v24[8]) {
          v184 = &v155;
          goto label_10093091c;
        }
        v164 = v243;
        v433 = v244;
        v434 = v245;
        v435 = v246;
        v163 = (char (*)[16])*(unsigned long *)&v24[8];
        memcpy(&v7,&v172,0x10);
        v336 = v253;
        v335 = v252;
        v337 = v254;
        v232 = (char (*)[16])__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3lenCs8hsSsqM5tuH_9delta_app(&v163);
        if (*(unsigned long *)v28) { // branch-flip
          v212 = (unsigned long *)(*(unsigned long *)&v137[8] + *(unsigned long *)v28 * 4 * 8);
          v191 = (unsigned long *)*(unsigned long *)&v137[8];
          v181 = NULL;
          do {
            v220 = (char (*)[16])v191[2];
            v222 = 0;
            if (v220 <= (char (*)[16])v191[3])
              v222 = (long)(char (*)[16])v191[3] - (long)v220;
            a4 = (char (*)[16])&(*v181)[v222];
            if (CARRY8(v222,(unsigned long)v181)) {
label_100930928:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v7);
              v180 = 0;
              goto label_1009309b0;
            }
            v216 = 0;
            if (*v191 <= v191[1])
              v216 = v191[1] - *v191;
            v379 = 0;
            *(unsigned __int128 *)v29 = ZEXT816(0);
            v373 = 0;
            v372 = 0;
            v36 = 0;
            v214 = '\0';
            v378 = 0;
            v377 = 0;
            v376 = '\0';
            v3 = 0;
            v194 = 0;
            if (*(unsigned int *)*(char (*)[16])(v228 + 0x20)) { // branch-flip
              v199 = *(unsigned int *)*(char (*)[16])(v228 + 0x20) * 0x38UL;
              v215 = &(*(char (*)[16])(v228 + 0x20))[8];
              do {
                v192 = &v215[0x38];
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v18,v215,1);
                v199 -= 0x38;
                v215 = v192;
              } while (v199);
              v213 = *(unsigned long *)v18;
            }
            else {
              v213 = 0;
            }
            if ((((unsigned long)v213 < a4) || (!__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE16is_char_boundaryCs8hsSsqM5tuH_9delta_app(&v163,v181))) || (!__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE16is_char_boundaryCs8hsSsqM5tuH_9delta_app(&v163,a4))) goto label_100930928;
            *(unsigned __int128 *)v29 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27checked_char_boundary_rangeCs8hsSsqM5tuH_9delta_app(&v163,v181,a4,0x10953c2c8);
            v225 = SUB168(*(unsigned __int128 *)v29,8);
            v180 = SUB168(*(unsigned __int128 *)v29,0);
            if (v164) { // branch-flip
              if (v435) goto label_1009308e8;
              *(unsigned long *)v18 = 0;
              v166 = (char (*)[16])&v164;
            }
            else {
              *(unsigned long *)v18 = 1;
              if (!v435)
                *(unsigned long *)v18 = 2;
              v166 = v435;
            }
            v372 = 0;
            v371 = (undefined7)((unsigned long)&v163 >> 8);
            v214 = '\0';
            __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECs8hsSsqM5tuH_9delta_app(v18,&v165,1);
            memcpy(&v29,&v18,0x10);
            v213 = *(unsigned long *)v18;
            memcpy(&v134,&v166,0x198);
            if (v213 == 0xffffffffffffffff) goto label_100930928;
            v132[1] = SUB164(*(unsigned __int128 *)v29,4);
            v132[0] = SUB164(*(unsigned __int128 *)v29,0);
            memcpy(v167,&v134,0x198);
            if (!(__RINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20replace_cached_rangeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorINtNtB6_4rope15RopeSliceChunksB1n_EECs8hsSsqM5tuH_9delta_app(v7,v220,v216,v132) & 1)) goto label_100930928;
            v191 = &v191[4];
            v181 = a4;
          } while (v191 != v212);
        }
        else {
          a4 = NULL;
        }
        memcpy(&v18,&v7,0x10);
        v371 = (undefined7)((unsigned long)v335 >> 8);
        v370 = (char)v335;
        v373 = (unsigned int)((unsigned long)v336 >> 0x20);
        v372 = v336;
        v375 = SUB84((unsigned long)v337 >> 0x20,0);
        v374 = v337;
        if (a4 != v232) { // branch-flip
label_10093099c:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v18);
          v180 = 0;
        }
        else {
          v426 = *(unsigned long *)&v7[8];
          v427 = v335;
          *(unsigned long *)&v13[8] = v337;
          *(unsigned long *)v13 = v336;
          v180 = *(unsigned long *)v7;
        }
label_1009309b0:
        v220 = (char (*)[16])v132;
        v225 = (unsigned int *)v18;
        a4 = (char (*)[16])v158;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v163);
        goto label_1009309c0;
      }
      v223 = v438;
      v289 = (undefined7)(CONCAT44(((unsigned int *)&v138)[1],(unsigned int)v138) >> 8);
      v162 = (undefined7)(CONCAT44(v437,v436) >> 8);
      v290 = v436;
      v247 = (char (*)[16])CONCAT17((char)v173,v167._1_7_);
      v288 = (char)v138;
      memcpy(&v287,(char *)&v173 + 1,7);
      v182 = CONCAT44(v132[1],v132[0]);
      memcpy(&v248,(char *)&v173 + 1,7);
      memcpy(&v9[1],&v289,7);
      v9[0] = (char)v138;
      v9[8] = v290;
      memcpy(&v9[9],&v162,7);
      v250._0_15_ = SUB1615(*(unsigned __int128 *)v9,1);
      v249 = (char)v138;
      v134 = v247; // branch-flip
      if (v193) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v211,(long)v234 << 4,8);
        if (v171) goto label_100930c40;
label_100930bbc:
        ;
      }
      else {
        if (!v171) goto label_100930bbc;
label_100930c40:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v171);
      }
      if (v199)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v172);
      if (v213)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v181,(long)v213 * 0x38,8);
      if (v279)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v280,v279,1);
label_100930bdc:
      v180 = *(unsigned long *)&a4[10][8];
      *(unsigned long *)a4[8] = *(unsigned long *)a4[10];
      *(unsigned long *)&a4[8][8] = v180;
      v180 = *(unsigned long *)&a4[0xb][7];
      *(unsigned long *)&a4[8][0xf] = *(unsigned long *)&a4[10][0xf];
      *(unsigned long *)&a4[9][7] = v180;
      v180 = *(unsigned long *)&a4[8][8];
      *(unsigned long *)&(*v220)[9] = *(unsigned long *)a4[8];
      *(unsigned long *)&v220[1][1] = v180;
      *(char (*)[16])&v220[1][8] = *(char (*)[16])&a4[8][0xf];
      (*v220)[8] = v214;
      v132[1] = (unsigned int)((unsigned long)v182 >> 0x20);
      v132[0] = (unsigned int)v182;
      v181 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromCs8hsSsqM5tuH_9delta_app(v132);
    }
label_100930d48:
    if (*(unsigned long *)v137)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v137[8],*(unsigned long *)v137 << 5,8);
    if (*(unsigned long *)&v28[8])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v310,*(unsigned long *)&v28[8] << 4,8);
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v157);
  if (*(unsigned long *)v157)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v157[8],*(unsigned long *)v157 * 0x78,8);
  if (!v230) goto label_100930db4;
  v216 = (long)v230 * 0x48;
label_10092e598:
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v231,v216,8);
  goto label_100930db4;
}
