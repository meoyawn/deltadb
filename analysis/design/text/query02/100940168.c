// Generated c pseudocode; not original source.
// Address: 0x100940168; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span18resolve_span_innerNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1z_NCINvB2_12resolve_spanB1e_B1z_B1z_E0NCB2E_s_0NCB2E_s0_0ECs8hsSsqM5tuH_9delta_app(char (*a0)[16],void *a1,void *a2,unsigned long *a3,unsigned long a4) // return-dupe x5
{
  long *v1; // stack - 0x550 | x11 | x19
  long *v2; // stack - 0x558 | x10 | x19
  unsigned char **v3; // stack - 0x5a0 | x9
  unsigned long *v4; // x24
  long v5; // stack - 0x418 | stack - 0x610 | stack - 0x620 | x10 | x11 | x13 | x24
  unsigned char **v6; // stack - 0x2d0 | stack - 0x608 | x0 | x9
  unsigned char **v7; // stack - 0x3e0 | x25
  unsigned char v8; // stack - 0x2a8 | stack - 0x480 | stack - 0x544 | w10 | w25 | w8 | w9
  unsigned char v9; // stack - 0x400 | stack - 0x5c8 | w16 | w24 | w26
  unsigned char v10; // w22 | w8
  char v11; // stack - 0x3b8 | w19
  char v12; // stack - 0x3b8 | w9
  char v13 [16]; // q0 | stack - 0x4f0 | stack - 0x4f8 | x8
  char v14 [16]; // q1 | stack - 0x460 | stack - 0x4b8 | stack - 0x4c0
  long v15; // stack - 0x4e8 | stack - 0x5b0 | x10 | x23 | x8 | x9
  long v16; // stack - 0x5a8 | x10 | x11
  char v17 [16]; // d0 | q0 | stack - 0x138 | stack - 0x140 | stack - 0x168 | stack - 0x2c8 | stack - 0x3ff | stack - 0x400 | stack - 0x4c8 | stack - 0x4d0 | w10 | x9
  long v18; // stack - 0x5c8 | stack - 0x5d0 | x16 | x19 | x2
  char v19 [16]; // q0 | q1 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x3d8 | stack - 0x3eb | stack - 0x3ef | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8 | stack - 0x400 | stack - 0xb8 | x1:x0
  char v20 [16]; // q1 | q2 | stack - 0x2d0 | stack - 0x3c8 | stack - 0x3eb | stack - 0x3ef | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8
  char v21 [16]; // d0 | q0 | stack - 0x288 | stack - 0x290 | stack - 0x3a0 | stack - 0x580 | stack - 0x88 | stack - 0x90 | x8
  char v22 [16]; // d1 | q1 | stack - 0x278 | stack - 0x280 | stack - 0x390 | stack - 0x80
  char v23 [16]; // q2 | stack - 0x267 | stack - 0x268 | stack - 0x380 | stack - 0x3ff | stack - 0x400 | w8
  char v24 [16]; // q3 | stack - 0x253 | stack - 0x257 | stack - 0x258 | stack - 0x25f | stack - 0x260 | stack - 0x370 | stack - 0x3eb | stack - 0x3ef | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8
  char v25 [16]; // q0 | stack - 0x14c | stack - 0x2b0
  undefined9 v26; // tmp
  bool v27; // tmp
  unsigned char v28; // stack - 0xc0
  bool v29; // tmp
  char v30 [12]; // tmp
  unsigned int v31; // stack - 0x514 | stack - 0x5f0 | w22 | w8 | w9
  unsigned char v32; // stack - 0x2a8 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x480 | stack - 0x498 | stack - 0x544 | stack - 0x58c | w10 | w22 | w25 | w8 | w9
  unsigned long v33; // d0 | ram 0x106fe7050 | stack - 0x5e0
  unsigned char **v34; // q0 | ram 0x106fe7058 | stack - 0x5d8
  unsigned long v35; // d0 | ram 0x106fe71f0 | stack - 0x530
  unsigned long v36; // q0 | ram 0x106fe71f8 | stack - 0x528
  unsigned char **v37; // q0 | stack - 0x4a0 | stack - 0x598 | x10 | x8
  char v38; // stack - 0x3e8 | stack - 0x5c0 | w14 | w25
  undefined7 v39; // stack - 0xbf
  undefined7 v40; // stack - 0xb7
  int v41; // stack - 0x148 | stack - 0x2a7 | stack - 0xaf | w8
  undefined3 v42; // stack - 0x144 | stack - 0x2a3 | stack - 0xab
  unsigned char v43; // stack - 0x2c0 | stack - 0x2d0
  unsigned long v44; // stack - 0x4e0 | x24 | x8 | x9
  char v45 [24]; // stack - 0x440
  unsigned char v46; // stack - 0x2b0 | stack - 0x2b8 | stack - 0xb8
  unsigned char **v47; // d0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x3e0 | stack - 0xb8 | stack - 0xd0 | stack - 0xf0 | x1 | x19 | x27 | x9
  unsigned char **v48; // d0 | stack - 0x1a0 | stack - 0x2d0 | stack - 0x3e0 | stack - 0xd0 | x10 | x24 | x25 | x27
  unsigned char v49; // stack - 0x441 | w8
  unsigned char *v50; // stack - 0x1c0 | x8
  unsigned char **v51; // d0 | stack - 0x3d8 | stack - 0xd0 | stack - 0xf0 | x8
  unsigned char *v52; // stack - 0x1e8 | x9
  unsigned char v53; // stack - 0x2c0 | stack - 0xc0 | stack - 0xc8 | w9
  unsigned char **v54; // d0 | stack - 0x120 | stack - 0x2c8 | stack - 0x3e0 | x27 | x9
  long v55; // stack - 0x248 | x8
  unsigned long v56; // stack - 0x510 | x8
  unsigned char **v57; // d0 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x4a8 | stack - 0x540 | x15 | x19 | x9
  unsigned long v58; // d0 | stack - 0x178 | stack - 0x2d0 | x19
  unsigned char **v59; // d0 | d1 | q0 | q2 | ram 0x106fe7058 | stack - 0x120 | stack - 0x170 | stack - 0x198 | stack - 0x2c8 | stack - 0x350 | stack - 0x3d8 | stack - 0x5d8 | stack - 0xc8 | stack - 0xd0 | x10 | x11 | x9
  unsigned char **v60; // d0 | d1 | q0 | stack - 0x140 | stack - 0x170 | stack - 0x2c8
  long v61; // stack - 0x428 | x8
  long v62; // stack - 0x4f8 | x8
  unsigned long *v63; // stack - 0x5d0 | stack - 0xc8 | x0 | x11 | x19 | x8
  void *v64; // stack - 0x500 | x0 | x1 | x8
  char v65; // w1
  unsigned char *v66; // x1 | x10
  void *v67; // x1
  unsigned long v68; // x1
  unsigned char **v69; // d0 | stack - 0x408 | stack - 0x5f0 | stack - 0xd0 | x1 | x15 | x19 | x22 | x9
  long v70; // x8
  long v71; // x8
  unsigned long *v72; // x0 | x8 | x9
  char (*v73)[16]; // x8
  unsigned char *v74; // d1 | q0 | stack - 0xc0 | x8
  unsigned long v75; // stack - 0x150 | x0 | x10 | x8 | x9
  unsigned long *v76; // stack - 0x5d0 | x11 | x19 | x8
  long v77; // stack - 0x5f8 | x0 | x11 | x13 | x17 | x27 | x8
  long v78; // stack - 0x418 | stack - 0x5c0 | x17 | x19 | x26 | x8
  unsigned long v79; // d0 | stack - 0x178 | stack - 0x2d0 | stack - 0x5f0 | x0 | x1 | x11 | x14 | x19 | x8 | x9
  unsigned long v80; // d0 | stack - 0x3f0 | stack - 0x490 | stack - 0xb0 | x10
  long *v81; // x11 | x19 | x22 | x27
  long *v82; // stack - 0x618 | x11 | x19 | x27
  long *v83; // stack - 0x608 | x12 | x22 | x27 | x8
  unsigned char **v84; // d0 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x4a8 | stack - 0x540 | x15 | x19 | x9
  long *v85; // x11 | x19
  unsigned char **v86; // d0 | q0 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x4a8 | stack - 0x540 | stack - 0xc8 | stack - 0xd0 | x1 | x11 | x15 | x19 | x9
  unsigned char v87; // stack - 0x2a8 | stack - 0xb8 | w22 | w8
  unsigned long v88; // stack - 0x568 | stack - 0x5b8 | x10 | x22 | x8 | x9
  unsigned char **v89; // stack - 0x2d0 | stack - 0x3e0 | stack - 0x408 | x22 | x24 | x25 | x27
  long v90; // x27
  long *v91; // stack - 0x610 | x10 | x22 | x27
  unsigned long v92; // d0 | stack - 0x410 | stack - 0x4e0 | x23 | x24
  unsigned long v93; // q0 | stack - 0x498
  unsigned int v94; // stack - 0x5e4 | w8
  unsigned long v95; // stack - 0x568 | stack - 0x5b8 | x10 | x22 | x8 | x9
  unsigned int v96; // stack - 0x56c | w19 | w23 | w8 | w9
  unsigned long v97; // stack - 0x568 | stack - 0x5b8 | x10 | x8 | x9
  unsigned int v98; // stack - 0x514 | stack - 0x5f0 | w22 | w25 | w8 | w9
  void *v99; // stack - 0x508 | stack - 0x538 | x1 | x27 | x8
  void *v100; // stack - 0x500 | stack - 0x560 | x1 | x2 | x8
  long v101; // stack - 0x4f0 | x8
  long v102; // stack - 0x4e8 | x23 | x8 | x9
  int v103; // stack - 0x148 | stack - 0x2a7 | stack - 0x3e7 | stack - 0x478 | stack - 0x4d8 | w8 | w9
  undefined3 v104; // stack - 0x144 | stack - 0x2a3 | stack - 0x474 | stack - 0x4d4
  unsigned long v105; // d0 | stack - 0x140 | stack - 0x4d0
  unsigned long v106; // q0 | stack - 0x138 | stack - 0x4c8
  unsigned long v107; // d1 | stack - 0x130 | stack - 0x160 | stack - 0x4c0
  unsigned long v108; // q1 | stack - 0x128 | stack - 0x158 | stack - 0x4b8
  unsigned char **v109; // d0 | q0 | stack - 0x2b8 | stack - 0x4a0 | stack - 0x598 | x10 | x8
  unsigned char v110; // stack - 0x498 | stack - 0x58c | w10 | w8 | w9
  undefined7 v111; // stack - 0x497
  char v112; // stack - 0x490
  undefined7 v113; // stack - 0x48f
  char v114; // stack - 0x488
  int v115; // stack - 0x487 | w12 | w14
  undefined3 v116; // stack - 0x483
  unsigned int v117; // stack - 0x480
  unsigned int v118; // stack - 0x47c | w8
  int v119; // stack - 0x478 | stack - 0x4d8 | w8 | w9
  undefined3 v120; // stack - 0x474 | stack - 0x4d4
  char v121 [16]; // d0 | q0 | stack - 0x470 | stack - 0x4c8 | stack - 0x4d0
  unsigned long *v122; // stack - 0x420 | x0 | x8 | x9
  long v123; // stack - 0x418 | stack - 0x610 | x10 | x19 | x24 | x8
  unsigned long v124; // d0 | stack - 0x410 | x23
  unsigned char **v125; // d0 | d1 | q0 | stack - 0x270 | stack - 0x408 | stack - 0x5f0 | x10 | x15 | x19 | x22
  unsigned char v126; // stack - 0x268 | stack - 0x400 | stack - 0x5c8 | w10 | w16 | w26
  undefined7 v127; // stack - 0x267 | stack - 0x3ff
  char v128; // stack - 0x260 | stack - 0x3f8
  undefined7 v129; // stack - 0x25f | stack - 0x3f7
  char v130; // stack - 0x258 | stack - 0x3f0
  int v131; // stack - 0x257 | stack - 0x3ef | w13 | w14 | w15
  undefined3 v132; // stack - 0x253 | stack - 0x3eb
  unsigned long v133; // q0 | stack - 0x148 | stack - 0x250 | stack - 0x3e8 | stack - 0x5c0 | w14 | w22 | w25 | w8 | w9 | x8
  unsigned char **v134; // d0 | q0 | stack - 0x198 | stack - 0x2c8 | stack - 0x3d8 | stack - 0xd0 | stack - 0xf0 | x10 | x8
  unsigned char v135; // stack - 0x2c0 | stack - 0x3d0 | stack - 0xc0 | w10 | w8
  undefined7 v136; // stack - 0x2bf | stack - 0x3cf | stack - 0xbf
  unsigned char v137; // stack - 0x2b8 | stack - 0x3c8 | stack - 0xb8
  undefined7 v138; // stack - 0x2b7 | stack - 0x3c7 | stack - 0xb7
  unsigned char v139; // stack - 0x2b0 | stack - 0x3c0 | stack - 0xb0
  int v140; // stack - 0x2af | stack - 0x3bf | stack - 0xaf | w12 | w14
  undefined3 v141; // stack - 0x2ab | stack - 0x3bb | stack - 0xab
  unsigned long v142; // q0 | q2 | stack - 0x2a8 | stack - 0x3b8 | stack - 0xa8
  unsigned long v143; // d1 | d3 | stack - 0x2a0 | stack - 0x3b0 | stack - 0xa0
  unsigned long v144; // q1 | q3 | stack - 0x298 | stack - 0x3a8 | stack - 0x98
  unsigned long v145; // stack - 0x250 | stack - 0x360 | stack - 0x3e8 | x8
  unsigned char **v146; // d0 | d2 | stack - 0x2d0 | stack - 0x358 | stack - 0xd0
  unsigned char **v147; // q0 | q2 | stack - 0x2c8 | stack - 0x350
  unsigned long v148; // d0 | stack - 0x348
  unsigned long v149; // q0 | stack - 0x340
  unsigned long v150; // d0 | stack - 0x338
  unsigned long v151; // q0 | stack - 0x2a8 | stack - 0x330 | stack - 0xa8
  unsigned long v152; // d1 | d3 | stack - 0x2a0 | stack - 0x328 | stack - 0xa0
  unsigned long v153; // q1 | q3 | stack - 0x298 | stack - 0x320 | stack - 0x98
  unsigned long v154; // d0 | d1 | stack - 0x290 | stack - 0x318 | stack - 0x90
  long v155; // q0 | q1 | stack - 0x288 | stack - 0x310 | stack - 0x588 | stack - 0x88 | x8
  unsigned long v156; // d0 | d1 | stack - 0x280 | stack - 0x308 | stack - 0x80
  unsigned long v157; // q0 | q1 | stack - 0x278 | stack - 0x300
  unsigned char **v158; // d0 | d1 | stack - 0x270 | stack - 0x2f8 | stack - 0x408
  unsigned long v159; // q0 | stack - 0x2f0
  unsigned long v160; // d2 | stack - 0x2e8
  unsigned long v161; // q2 | stack - 0x2e0
  unsigned long v162; // stack - 0x250 | stack - 0x2d8 | stack - 0x3e8 | x8
  unsigned int v163; // stack - 0x2cf | w10
  unsigned short v164; // stack - 0x2cb
  char v165; // stack - 0x2c9
  unsigned char v166; // stack - 0x118 | stack - 0x2c0 | stack - 0x2d0 | stack - 0xc0 | stack - 0xc8 | w9
  undefined7 v167; // stack - 0x117 | stack - 0x2bf | stack - 0xbf | stack - 0xc7
  unsigned char v168; // stack - 0x2b8 | stack - 0xb8 | stack - 0xc0
  undefined7 v169; // stack - 0x2b7 | stack - 0xb7 | stack - 0xbf
  unsigned char v170; // stack - 0x2b0 | stack - 0x3c0 | stack - 0xb0 | stack - 0xb8
  int v171; // stack - 0x2af | stack - 0x3bf | stack - 0xaf | w11 | w13
  unsigned int v172; // stack - 0x2a8 | stack - 0x2ab | w9
  int v173; // stack - 0x148 | stack - 0x1a8 | stack - 0x2a7 | stack - 0xaf | w8 | w9
  undefined3 v174; // stack - 0x144 | stack - 0x1a4 | stack - 0x2a3 | stack - 0xab
  unsigned long v175; // d0 | d1 | d3 | q0 | stack - 0x2a0 | stack - 0x488 | stack - 0xa0
  unsigned long v176; // q0 | q1 | q3 | stack - 0x298 | stack - 0x98
  unsigned long v177; // d0 | d1 | stack - 0x290 | stack - 0x90
  long v178; // q0 | q1 | stack - 0x288 | stack - 0x580 | stack - 0x588 | stack - 0x88 | x8
  unsigned long v179; // d0 | d1 | stack - 0x280 | stack - 0x80
  unsigned long v180; // q0 | q1 | stack - 0x278 | stack - 0x300
  unsigned char **v181; // d0 | d1 | stack - 0x270 | stack - 0x408 | x9
  unsigned char v182; // stack - 0x268 | stack - 0x400 | w9
  undefined7 v183; // stack - 0x267 | stack - 0x3ff
  char v184; // stack - 0x260 | stack - 0x3f8
  undefined7 v185; // stack - 0x25f | stack - 0x3f7
  char v186; // stack - 0x258 | stack - 0x3f0
  int v187; // stack - 0x257 | stack - 0x3ef | w13
  undefined3 v188; // stack - 0x253 | stack - 0x3eb
  unsigned long v189; // stack - 0x250 | stack - 0x3e8 | w9 | x8
  unsigned long v190; // stack - 0x240
  long v191; // stack - 0x230 | x8
  unsigned long v192; // stack - 0x228
  unsigned char v193; // stack - 0x1e0 | w9
  long v194; // stack - 0x1df | x10 | x9
  long v195; // stack - 0x1d7 | x11
  int v196; // stack - 0x1cf | w13
  char v197; // stack - 0x1c8 | w9
  void *v198; // stack - 0x1b8 | stack - 0x508 | stack - 0x538 | x1 | x27
  void *v199; // stack - 0x1b0 | stack - 0x500 | stack - 0x560 | x2 | x8
  int v200; // stack - 0x1a8 | stack - 0x2a7 | w9
  undefined3 v201; // stack - 0x1a4
  unsigned char **v202; // d0 | stack - 0x1a0 | stack - 0x2d0 | stack - 0x3e0 | stack - 0xd0 | x1 | x10 | x19 | x9
  unsigned char **v203; // d0 | q0 | stack - 0x198 | stack - 0x2c8 | stack - 0x3d8 | stack - 0xc8 | x10 | x11 | x9
  unsigned char *v204; // d1 | q0 | stack - 0x190 | stack - 0x2c0 | stack - 0x3d0 | stack - 0xc0
  long v205; // q1 | stack - 0x188 | stack - 0x2b8 | stack - 0x3c8
  long v206; // stack - 0x180 | stack - 0x2b0 | stack - 0x3c0 | x10 | x8 | x9
  unsigned long v207; // q0 | q1 | stack - 0x138 | stack - 0x168
  unsigned long v208; // d0 | d1 | stack - 0x160
  unsigned long v209; // q0 | q1 | stack - 0x158
  unsigned int v210; // stack - 0x150
  unsigned int v211; // stack - 0x145 | stack - 0x14c | w8
  int v212; // stack - 0x148 | stack - 0x2a7 | stack - 0x3e7 | stack - 0x4d8 | w8 | w9
  undefined3 v213; // stack - 0x144 | stack - 0x2a3 | stack - 0x4d4
  unsigned long v214; // d1 | stack - 0x130 | stack - 0x160 | stack - 0x2b8 | stack - 0x4c0
  unsigned long v215; // q1 | stack - 0x128 | stack - 0x158 | stack - 0x2b0 | stack - 0x4b8
  unsigned char v216; // stack - 0x118 | stack - 0x2c0 | w9
  undefined7 v217; // stack - 0x117 | stack - 0x2bf
  long v218; // d1 | stack - 0x110 | stack - 0x2b8
  long v219; // q1 | stack - 0x108 | stack - 0x2b0
  long v220; // stack - 0x100 | stack - 0x2a8 | x8 | x9
  int v221; // stack - 0x3b7 | stack - 0xf8 | w8
  undefined3 v222; // stack - 0xf4
  unsigned long v223; // q0 | stack - 0xc8 | stack - 0xe8
  unsigned long v224; // d1 | stack - 0xc0 | stack - 0xe0
  unsigned long v225; // q1 | stack - 0xb8 | stack - 0xd8
  undefined7 v226; // stack - 0x2bf | stack - 0xbf | stack - 0xc7
  unsigned char v227; // stack - 0x2b8 | stack - 0x2c0 | stack - 0xc0 | stack - 0xc8 | w11
  undefined7 v228; // stack - 0x2b7 | stack - 0x2bf | stack - 0xbf | stack - 0xc7
  undefined7 v229; // stack - 0x2b7 | stack - 0xb7
  unsigned char v230; // stack - 0x2a8 | stack - 0xb0 | w9
  int v231; // stack - 0xaf | w15
  undefined3 v232; // stack - 0x2ab | stack - 0xab
  unsigned long v233; // q0 | stack - 0x2a8 | stack - 0xa8
  unsigned long v234; // d1 | d3 | stack - 0x2a0 | stack - 0xa0
  unsigned long v235; // q1 | q3 | stack - 0x298 | stack - 0x98
  unsigned long v236; // d0 | d1 | stack - 0x290 | stack - 0x90
  long v237; // q0 | q1 | stack - 0x288 | stack - 0x580 | stack - 0x588 | stack - 0x88 | x8
  unsigned long v238; // d0 | d1 | stack - 0x280 | stack - 0x80
  char v239; // stack - 0x78
  undefined7 v240; // stack - 0x77
  
  v36 = dat_106fe71f8;
  v35 = dat_106fe71f0;
  v34 = dat_106fe7058;
  v33 = dat_106fe7050;
  if (a4) {
    v84 = (unsigned char **)*a3;
    v3 = (unsigned char **)((long)v84 + a4);
    if (!CARRY8((unsigned long)v84,a4)) {
      v56 = 0x8000000000000000;
      v62 = 0;
      v101 = 8;
      v102 = 0;
      if (v3 <= v84) {
        *(unsigned long *)*a0 = 0;
        *(unsigned long *)&(*a0)[8] = 8;
        *(unsigned long *)a0[1] = 0;
        return;
      }
      v97 = 0;
      v95 = 0;
      v8 = *(unsigned char *)&a3[5];
      v70 = ((long *)a1)[10];
      v1 = (long *)(v70 + 0x10);
      v71 = ((long *)a2)[10];
      v2 = (long *)(v71 + 0x10);
      v99 = a1;
      v100 = a2;
      do {
        v44 = (long)v3 - (long)v84;
        v165 = (char)((unsigned long)v84 >> 0x38);
        v164 = (unsigned short)((unsigned long)v84 >> 0x28);
        v163 = (unsigned int)((unsigned long)v84 >> 8);
        v43 = (unsigned char)v84;
        v32 = v43;
        v59 = (unsigned char **)a3[1];
        v167 = (undefined7)((unsigned long)a3[2] >> 8);
        v166 = (unsigned char)a3[2];
        *(unsigned __int128 *)v19 = *(char (*)[16])&a3[3];
        v172._0_3_ = SUB163(*(unsigned __int128 *)v19,0xd);
        v171 = SUB164(*(unsigned __int128 *)v19,9);
        v170 = SUB161(*(unsigned __int128 *)v19,8);
        v169 = SUB167(*(unsigned __int128 *)v19,1);
        v168 = SUB161(*(unsigned __int128 *)v19,0);
        v172 = CONCAT13(v8,(undefined3)v172);
        v174 = (undefined3)((unsigned int)((unsigned int *)a3)[0xb] >> 8);
        v173._0_3_ = (undefined3)*(unsigned int *)((long)a3 + 0x29);
        ((char *)&v173)[3] = (char)((unsigned int *)a3)[0xb];
        *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span17receiver_coverageNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a1,&v43,&v44);
        v65 = SUB161(*(unsigned __int128 *)v19,8);
        if (SUB168(*(unsigned __int128 *)v19,0) & 1) {
label_100941ae8:
          (*a0)[8] = v65;
          *(unsigned long *)*a0 = 0xffffffffffffffff;
label_100941b8c:
          if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v101,v62 * 0x38,8);
          if ((long)v56 <= -1)
            return;
          goto label_100941b40;
        }
        if (!(SUB168(*(unsigned __int128 *)v19,8) & 1)) {
          v80 = a3[3];
          v175 = a3[4];
          v113 = (undefined7)((unsigned long)v80 >> 8);
          v112 = (char)v80;
          v116 = (undefined3)((unsigned long)v175 >> 0x28);
          v115 = (unsigned long)v175 >> 8;
          v114 = (char)v175;
          v109 = (unsigned char **)a3[1];
          v93 = a3[2];
          v26 = *(void *)&a3[2];
          v111 = (undefined7)((unsigned long)v93 >> 8);
          v110 = v93;
          v117._1_3_ = (undefined3)*(unsigned int *)((long)a3 + 0x29);
          v117 = CONCAT31(SUB43(v117,1),v8);
          v118 = ((unsigned int *)a3)[0xb];
          v49 = 0;
          v167 = (undefined7)((unsigned long)v84 >> 8);
          v169 = (undefined7)((unsigned long)v109 >> 8);
          v168 = (unsigned char)v109;
          v174 = (undefined3)((unsigned long)v80 >> 0x28);
          v173 = (unsigned long)v80 >> 8;
          v172 = (unsigned int)((undefined9)v26 >> 0x28);
          v171 = (int)((undefined9)v26 >> 8);
          v170 = (unsigned char)v26;
          v176 = CONCAT44(v118,v117);
          v59 = v34;
          v165 = (char)((unsigned long)v33 >> 0x38);
          v164 = (unsigned short)((unsigned long)v33 >> 0x28);
          v163 = (unsigned int)((unsigned long)v33 >> 8);
          v43 = v33;
          v57 = v84;
          v166 = v32;
          __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1d_5delta7DeltaIdENtNtB8_7set_val9SetValZSTE27bulk_build_from_sorted_iterINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB3q_5array4iter8IntoIterB18_Kj1_ENCINvMse_NtB8_3setINtB4S_8BTreeSetB18_E16from_sorted_iterB45_E0EECs8hsSsqM5tuH_9delta_app(v45,&v43);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v63 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
          v32 = v110;
          v37 = v109;
          if (!v63) {
label_100941b98:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
label_100941ba4:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x68);
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c100); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          *v63 = (unsigned long)v57;
          v63[1] = (unsigned long)v109;
          v63[2] = CONCAT71(v111,v110);
          v63[3] = CONCAT71(v113,v112);
          v63[4] = CONCAT35(v116,CONCAT41(v115,v114));
          v63[5] = CONCAT44(v118,v117);
          *(char *)&v63[6] = 0;
          v61 = 1;
          v122 = v63;
          v16 = CONCAT17(v114,v113);
          v98 = 2;
          v94 = 2;
          v123 = 1;
          v15 = CONCAT17(v112,v111);
label_1009403f0:
          do {
            v123 -= 1;
            v73 = (char (*)[16])&v122[v123 * 7];
            v92 = *(unsigned long *)*v73;
            v125 = ((unsigned char ***)*v73)[1];
            *(unsigned __int128 *)v19 = v73[1];
            *(unsigned __int128 *)v20 = *v73;
            v129 = SUB167(*(unsigned __int128 *)v19,9);
            v128 = SUB161(*(unsigned __int128 *)v19,8);
            v127 = SUB167(*(unsigned __int128 *)v19,1);
            v126 = SUB161(*(unsigned __int128 *)v19,0);
            v80 = *(unsigned long *)v73[2];
            v133 = ((unsigned long *)v73[2])[1];
            v132 = (undefined3)((unsigned long)v80 >> 0x28);
            v131 = (unsigned long)v80 >> 8;
            v130 = (char)v80;
            v9 = v73[3][0];
            if (~v92 < v44)
              v44 = ~v92;
            v59 = SUB168(*(unsigned __int128 *)v20,8);
            v165 = SUB161(*(unsigned __int128 *)v20,7);
            v164 = SUB162(*(unsigned __int128 *)v20,5);
            v163 = SUB164(*(unsigned __int128 *)v20,1);
            v43 = SUB161(*(unsigned __int128 *)v20,0);
            v167 = (undefined7)((unsigned long)*(unsigned long *)v73[1] >> 8);
            v166 = (unsigned char)*(unsigned long *)v73[1];
            v169 = (undefined7)((unsigned long)((unsigned long *)v73[1])[1] >> 8);
            v168 = (unsigned char)((unsigned long *)v73[1])[1];
            *(unsigned __int128 *)v19 = v73[2];
            v174 = SUB163(*(unsigned __int128 *)v19,0xd);
            v173 = SUB164(*(unsigned __int128 *)v19,9);
            v172 = SUB164(*(unsigned __int128 *)v19,5);
            v171 = SUB164(*(unsigned __int128 *)v19,1);
            v170 = SUB161(*(unsigned __int128 *)v19,0);
            v124 = v92;
            *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span17receiver_coverageNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a1,&v43,&v44);
            v69 = SUB168(*(unsigned __int128 *)v19,8);
            v88 = v95;
            if (SUB168(*(unsigned __int128 *)v19,0) & 1) {
label_100941a4c:
              v98 = 2;
              v86 = v69;
              v31 = 2;
              goto label_100941a4c;
            }
            if ((unsigned long)v69 & 1) {
              if (v98 != 2) {
                v43 = v96;
                v163 = (unsigned int)v97;
                v165 = (char)(v97 >> 0x30);
                v164 = (unsigned short)(v97 >> 0x20);
                v59 = (unsigned char **)*(unsigned long *)v17;
                v167 = SUB167(*(unsigned __int128 *)v17,9);
                v166 = SUB161(*(unsigned __int128 *)v17,8);
                v169 = (undefined7)(v214 >> 8);
                v168 = v214;
                v172._0_3_ = (undefined3)((unsigned long)v215 >> 0x28);
                v171 = (unsigned long)v215 >> 8;
                v170 = v215;
                if (((v98 == (unsigned char)v133) && ((unsigned char **)*(unsigned long *)v17 == v125)) && (v166 == v126)) {
                  if (v166) { // branch-flip
                    if (!(CONCAT17(v170,v169) != CONCAT17(v130,v129) || CONCAT17(v168,v167) != CONCAT17(v128,v127))) {
label_100940518:
                      if (CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43))) != v92) {
                        v69 = (unsigned char **)0x5;
                        goto label_100941a4c;
                      }
                      goto label_100940524;
                    }
                  }
                  else if (!((CONCAT17(v168,v167) != CONCAT17(v128,v127) || CONCAT17(v170,v169) != CONCAT17(v130,v129)) || v171 != v131)) goto label_100940518;
                }
                v69 = (unsigned char **)0x5;
                goto label_100941a4c;
              }
label_100940524:
              v97 = v92 >> 8;
              v17[8] = v126;
              *(unsigned long *)v17 = (unsigned long)v125;
              memcpy(&v17[9],&v127,7);
              v214 = CONCAT71(v129,v128);
              v215 = CONCAT35(v132,CONCAT41(v131,v130));
              v213 = (undefined3)((unsigned long)v133 >> 0x28);
              v96 = v92;
              v98 = (unsigned int)(unsigned char)v133;
              v212 = *(int *)((char *)&v133 + 1);
              if (!(v9 & 1)) {
                v98 = (unsigned int)(unsigned char)v133;
                goto label_100940570;
              }
              goto label_100941240;
            }
label_100940570:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v63 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
            if (!v63) goto label_100941ba4;
            *v63 = 0;
            v63[1] = (unsigned long)v125;
            v63[2] = CONCAT71(v127,v126);
            memcpy(&v19[1],&v129,7);
            v19[0] = v128;
            v19[8] = v130;
            *(unsigned int *)&v19[9] = v131;
            memcpy(&v19[0xd],&v132,3);
            *(char (*)[16])&v63[3] = *(unsigned __int128 *)v19;
            v63[5] = v133;
            v63[6] = 0xffffffffffffffff;
            v63[7] = (unsigned long)v125;
            v63[8] = CONCAT71(v127,v126);
            *(char (*)[16])&v63[9] = *(unsigned __int128 *)v19;
            v63[0xb] = v133;
            *(char *)&v63[0xc] = 0;
            v47 = (unsigned char **)0x1;
            v226 = (undefined7)((unsigned long)v63 >> 8);
            v53 = (unsigned char)v63;
            v229 = (undefined7)((unsigned long)v36 >> 8);
            v40 = v229;
            v46 = v36;
            v87 = v46;
            v228 = (undefined7)((unsigned long)v35 >> 8);
            v39 = v228;
            v227 = v35;
            v28 = v227;
            v234 = 0;
            v235 = 0;
            v232 = 0;
            v231 = 0;
            v230 = 8;
            v233 = 0;
            v237 = 0;
            v238 = 0;
            v236 = 0;
            v239 = 0;
            if (*v1 != 1) { // branch-flip
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(&v46);
              v83 = (long *)CONCAT35(v232,CONCAT41(v231,v230));
              *v83 = (long)v1;
              v83[1] = 0;
              v233 = 1;
              __RNvMsi_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_13IntersectionsINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1a_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorINtB18_14AliasSourceKeyB21_EINtNtNtCs8Mbv00yxnRz_4core3ops5range14RangeInclusiveB2T_ENCINvMs6_B18_INtB18_13FragmentIndexB21_B2o_E30has_concurrent_alias_for_rangeB2o_E0E20advance_to_next_leafCs8hsSsqM5tuH_9delta_app(&v47);
            }
            else {
              v237 = v70 + 0x18;
            }
            v171 = v231;
            v170 = v230;
            v174 = (undefined3)((unsigned long)v233 >> 0x28);
            v173 = (unsigned long)v233 >> 8;
            ((char *)&v172)[3] = (char)v233;
            v172 = CONCAT13(((char *)&v172)[3],v232);
            v175 = v234;
            v176 = v235;
            v180 = CONCAT71(v240,v239);
            v177 = v236;
            v178 = v237;
            v179 = v238;
            v134 = (unsigned char **)CONCAT71(v226,v53);
            v165 = (char)((unsigned long)v47 >> 0x38);
            v164 = (unsigned short)((unsigned long)v47 >> 0x28);
            v163 = (unsigned int)((unsigned long)v47 >> 8);
            v43 = (unsigned char)v47;
            v167 = v228;
            v166 = v227;
            v169 = v229;
            v168 = v46;
            v181 = v125;
            v183 = v127;
            v182 = v126;
            v185 = v129;
            v184 = v128;
            v188 = v132;
            v187 = v131;
            v186 = v130;
            v189 = v133;
            v48 = v47;
            v142 = v233;
            v141 = v232;
            v143 = v234;
            v144 = v235;
            v136 = v228;
            v135 = v227;
            v138 = v229;
            v137 = v46;
            *(unsigned long *)&v21[8] = v237;
            *(unsigned long *)v21 = v236;
            *(unsigned long *)&v22[8] = v180;
            *(unsigned long *)v22 = v238;
            v23[8] = v126;
            *(unsigned long *)v23 = (unsigned long)v125;
            memcpy(&v23[9],&v127,7);
            memcpy(&v24[1],&v129,7);
            v24[0] = v128;
            v24[8] = v130;
            *(unsigned int *)&v24[9] = v131;
            memcpy(&v24[0xd],&v132,3);
            v145 = v133;
            v139 = v170;
            v140 = v171;
            v59 = v134;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v63 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
            if (!v63) goto label_100941ba4;
            *v63 = 0;
            v63[1] = (unsigned long)v125;
            v63[2] = CONCAT71(v127,v126);
            memcpy(&v20[1],&v129,7);
            v20[0] = v128;
            v20[8] = v130;
            *(unsigned int *)&v20[9] = v131;
            memcpy(&v20[0xd],&v132,3);
            *(char (*)[16])&v63[3] = *(unsigned __int128 *)v20;
            v63[5] = v133;
            v63[6] = 0xffffffffffffffff;
            v63[7] = (unsigned long)v125;
            v63[8] = CONCAT71(v127,v126);
            *(char (*)[16])&v63[9] = *(unsigned __int128 *)v20;
            v63[0xb] = v133;
            *(char *)&v63[0xc] = 0;
            v47 = (unsigned char **)0x1;
            v226 = (undefined7)((unsigned long)v63 >> 8);
            v53 = (unsigned char)v63;
            v234 = 0;
            v235 = 0;
            v232 = 0;
            v231 = 0;
            v230 = 8;
            v233 = 0;
            v237 = 0;
            v238 = 0;
            v236 = 0;
            v239 = 0;
            v227 = v28;
            v228 = v39;
            v46 = v87;
            v229 = v40;
            if (*v2 != 1) { // branch-flip
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(&v46);
              v83 = (long *)CONCAT35(v232,CONCAT41(v231,v230));
              *v83 = (long)v2;
              v83[1] = 0;
              v233 = 1;
              __RNvMsi_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_13IntersectionsINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1a_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorINtB18_14AliasSourceKeyB21_EINtNtNtCs8Mbv00yxnRz_4core3ops5range14RangeInclusiveB2T_ENCINvMs6_B18_INtB18_13FragmentIndexB21_B2o_E30has_concurrent_alias_for_rangeB2o_E0E20advance_to_next_leafCs8hsSsqM5tuH_9delta_app(&v47);
            }
            else {
              v237 = v71 + 0x18;
            }
            v171 = v231;
            v170 = v230;
            v174 = (undefined3)((unsigned long)v233 >> 0x28);
            v173 = (unsigned long)v233 >> 8;
            ((char *)&v172)[3] = (char)v233;
            v172 = CONCAT13(((char *)&v172)[3],v232);
            v175 = v234;
            v176 = v235;
            v157 = CONCAT71(v240,v239);
            v177 = v236;
            v178 = v237;
            v179 = v238;
            v147 = (unsigned char **)CONCAT71(v226,v53);
            v165 = (char)((unsigned long)v47 >> 0x38);
            v164 = (unsigned short)((unsigned long)v47 >> 0x28);
            v163 = (unsigned int)((unsigned long)v47 >> 8);
            v43 = (unsigned char)v47;
            v167 = v228;
            v166 = v227;
            v169 = v229;
            v168 = v46;
            v181 = v125;
            v183 = v127;
            v182 = v126;
            v185 = v129;
            v184 = v128;
            v188 = v132;
            v187 = v131;
            v186 = v130;
            v156 = v238;
            v159 = CONCAT71(v127,v126);
            v160 = CONCAT71(v129,v128);
            v161 = CONCAT35(v132,CONCAT41(v131,v130));
            v158 = v125;
            v146 = v47;
            v148 = CONCAT71(v228,v227);
            v149 = CONCAT71(v229,v46);
            v150 = CONCAT35(v232,CONCAT41(v231,v230));
            v151 = v233;
            v152 = v234;
            v153 = v235;
            v154 = v236;
            v155 = v237;
            v189 = v133;
            v162 = v133;
            v59 = v147;
            v180 = v157;
            memcpy(&v43,&v48,0x110);
            v28 = 0;
            v50 = &v49;
            v198 = a1;
            v199 = a2;
            v29 = 1;
            v87 = 2;
label_1009407a0:
            v51 = &v50;
            if (CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43))) != -1) {
label_1009407b8:
              do {
                do {
                  __RNvXsj_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_13IntersectionsINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1a_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorINtB18_14AliasSourceKeyB21_EINtNtNtCs8Mbv00yxnRz_4core3ops5range14RangeInclusiveB2T_ENCINvMs6_B18_INtB18_13FragmentIndexB21_B2o_E30has_concurrent_alias_for_rangeB2o_E0ENtNtNtNtB3s_4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(&v48,&v43);
                  if (v23[8] == '\x02') {
                    v78 = CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43)));
                    if (v78 != -1) {
                      if (v78)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v78 * 0x68,8);
                      if (CONCAT71(v169,v168))
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35((undefined3)v172,CONCAT41(v171,v170)),CONCAT71(v169,v168) << 4,8);
                    }
                    v165 = 0xff;
                    v164 = 0xffff;
                    v163 = 0xffffffff;
                    v43 = 0xff;
                    goto label_1009408b8;
                  }
                  v89 = v48;
                } while (((*(char *)&v48[8] != (char)v189) || ((unsigned char **)v48[4] != v181)) || (*(unsigned char *)&v48[5] != v182));
                if (*(unsigned char *)&v48[5] & 1) { // branch-flip
                  if (*(long *)((long)v48 + 0x31) != CONCAT17(v186,v185) || *(long *)((long)v48 + 0x29) != CONCAT17(v184,v183)) goto label_1009407b8;
                }
                else if ((*(long *)((long)v48 + 0x29) != CONCAT17(v184,v183) || *(long *)((long)v48 + 0x31) != CONCAT17(v186,v185)) || *(int *)((long)v48 + 0x39) != v187) goto label_1009407b8;
                v47 = v48;
                v53 = 1;
              } while (!(__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span15resolve_missingNtNtBX_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB2n_NCINvBT_18resolve_span_innerB22_B2n_B2n_NCINvBT_12resolve_spanB22_B2n_B2n_E0NCB46_s_0NCB46_s0_0E0B44_B4E_B4N_Es3_0INtB7_5FnMutTRTRINtBV_13FragmentAliasB22_EbEEE8call_mutCs8hsSsqM5tuH_9delta_app(&v51,&v47) & 1));
              v27 = 1;
label_100940994:
              v66 = *v89;
              v74 = v89[2];
              if (!CARRY8((unsigned long)v74,(unsigned long)v66)) goto label_1009409a4;
              v69 = (unsigned char **)0x6;
              v15 = CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43)));
              v86 = (unsigned char **)0x6;
              goto label_10094198c;
            }
label_1009408b8:
            if (v55 != -1) {
              v47 = &v52;
              v226 = (undefined7)((unsigned long)&v50 >> 8);
              v53 = (unsigned char)&v50;
              v229 = (undefined7)((unsigned long)v47 >> 8);
              v46 = (unsigned char)v47;
              v227 = v53;
              v228 = v226;
label_1009408f0:
              do {
                do {
                  __RNvXsj_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_13IntersectionsINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1a_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorINtB18_14AliasSourceKeyB21_EINtNtNtCs8Mbv00yxnRz_4core3ops5range14RangeInclusiveB2T_ENCINvMs6_B18_INtB18_13FragmentIndexB21_B2o_E30has_concurrent_alias_for_rangeB2o_E0ENtNtNtNtB3s_4iter6traits8iterator8Iterator4nextCs8hsSsqM5tuH_9delta_app(&v48,&v55);
                  if (v23[8] == '\x02') {
                    v78 = CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43)));
                    if (v78 != -1) {
                      if (v78)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v78 * 0x68,8);
                      if (CONCAT71(v169,v168))
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35((undefined3)v172,CONCAT41(v171,v170)),CONCAT71(v169,v168) << 4,8);
                    }
                    if (v55 != -1) {
                      if (v55)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,v55 * 0x68,8);
                      if (v191)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v191 << 4,8);
                    }
                    if (v87 != 2) goto label_1009410d4;
                    goto label_100940b74;
                  }
                  v89 = v48;
                } while (((*(char *)&v48[8] != v197) || (v48[4] != v52)) || (*(unsigned char *)&v48[5] != v193));
                if (*(unsigned char *)&v48[5] & 1) { // branch-flip
                  if (*(long *)((long)v48 + 0x31) != v195 || *(long *)((long)v48 + 0x29) != v194) goto label_1009408f0;
                }
                else if ((*(long *)((long)v48 + 0x29) != v194 || *(long *)((long)v48 + 0x31) != v195) || *(int *)((long)v48 + 0x39) != v196) goto label_1009408f0;
                v54 = v48;
                v216 = 0;
              } while (!(__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span15resolve_missingNtNtBX_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB2n_NCINvBT_18resolve_span_innerB22_B2n_B2n_NCINvBT_12resolve_spanB22_B2n_B2n_E0NCB46_s_0NCB46_s0_0E0B44_B4E_B4N_Es3_0INtB7_5FnMutTRTRINtBV_13FragmentAliasB22_EbEEE8call_mutCs8hsSsqM5tuH_9delta_app(&v53,&v54) & 1));
              v27 = 0;
              goto label_100940994;
            }
            if (v87 == 2) goto label_100940b74;
label_1009410d4:
            v165 = (char)((unsigned long)v202 >> 0x38);
            v164 = (unsigned short)((unsigned long)v202 >> 0x28);
            v163 = (unsigned int)((unsigned long)v202 >> 8);
            v43 = (unsigned char)v202;
            v167 = (undefined7)((unsigned long)v204 >> 8);
            v166 = (unsigned char)v204;
            v169 = (undefined7)((unsigned long)v205 >> 8);
            v168 = v205;
            v172._0_3_ = (undefined3)((unsigned long)v206 >> 0x28);
            v171 = (unsigned long)v206 >> 8;
            v170 = v206;
            if (((v49 == 1) && (v87 == v8)) && ((v203 == v37 && (v166 == v32)))) {
              if (v32) { // branch-flip
                if (CONCAT17(v170,v169) == v16 && CONCAT17(v168,v167) == v15) {
label_100941178:
                  v59 = v203;
                  if (v202 != v84) goto label_100941240;
                }
              }
              else if ((CONCAT17(v168,v167) == CONCAT17(v112,v111) && CONCAT17(v170,v169) == CONCAT17(v114,v113)) && v171 == v115) goto label_100941178;
            }
            v59 = v203;
            v172 = CONCAT13(v87,(undefined3)v172);
            v174 = v201;
            v173 = v200;
            *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span11first_visitNtNtB6_5delta7DeltaIdECs8hsSsqM5tuH_9delta_app(v45,&v43,v49 ^ 1);
            v78 = v123;
            v69 = SUB168(*(unsigned __int128 *)v19,8);
            if (SUB168(*(unsigned __int128 *)v19,0) & 1) goto label_100941a4c;
            if (!((unsigned long)v69 & 1)) goto label_100941240;
            if (v123 == v61)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v61);
            v83 = &v122[v78 * 7];
            *v83 = (long)v202;
            v83[1] = (long)v203;
            v83[2] = (long)v204;
            v83[3] = v205;
            v83[4] = v206;
            *(unsigned char *)&v83[5] = v87;
            *(int *)((long)v83 + 0x29) = v200;
            ((unsigned int *)v83)[0xb] = CONCAT31(v201,((char *)&v200)[3]);
            *(char *)&v83[6] = 1;
            v123 = v78 + 1;
          } while (v123);
          v123 = 0;
label_100941868:
          v31 = v98;
          if (v98 != 2) { // branch-flip
            v86 = (unsigned char **)(unsigned long)v96;
            v88 = v97;
            v103 = v212;
            v104 = v213;
            v105 = *(unsigned long *)v17;
            v106 = *(unsigned long *)&v17[8];
            v107 = v214;
            v108 = v215;
          }
          else {
            v86 = (unsigned char **)0x3;
          }
label_100941a4c:
          if (v61) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122,v61 * 0x38,8);
            v98 = v31;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3set8BTreeSetINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1F_5delta7DeltaIdEEECs8hsSsqM5tuH_9delta_app(v45);
          if (v98 != 2) {
            *(unsigned long *)&v121[8] = v106;
            *(unsigned long *)v121 = v105;
            *(unsigned long *)&v14[8] = v108;
            *(unsigned long *)v14 = v107;
            v95 = v88;
            v15 = v102;
            v92 = v44;
            v120 = v104;
            v119 = v103;
            v32 = v98;
            goto label_1009418e4;
          }
          (*a0)[8] = (char)v86;
          *(unsigned long *)*a0 = 0xffffffffffffffff;
          goto label_100941b8c;
        }
        v88 = (unsigned long)v84 >> 8;
        *(unsigned __int128 *)v121 = *(char (*)[16])&a3[1];
        *(unsigned __int128 *)v14 = *(char (*)[16])&a3[3];
        v120 = (undefined3)((unsigned int)((unsigned int *)a3)[0xb] >> 8);
        v119._0_3_ = (undefined3)*(unsigned int *)((long)a3 + 0x29);
        ((char *)&v119)[3] = (char)((unsigned int *)a3)[0xb];
        v86 = v84;
        v15 = v102;
        v92 = v44;
        v32 = v8;
label_1009418e4:
        v102 = v15;
        v44 = v92;
        if (!v92) {
          v65 = 6;
          goto label_100941ae8;
        }
        if (v15 == v62)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v62);
        v72 = (unsigned long *)(v101 + v15 * 0x38);
        *v72 = v92;
        v72[1] = (unsigned long)v86 & 0xff | v88 << 8;
        v72[2] = *(unsigned long *)v121;
        v72[3] = *(unsigned long *)&v121[8];
        *(char (*)[16])&v72[4] = *(unsigned __int128 *)v14;
        *(unsigned char *)&v72[6] = v32;
        *(int *)((long)v72 + 0x31) = v119;
        ((unsigned int *)v72)[0xd] = CONCAT31(v120,((char *)&v119)[3]);
        v102 = v15 + 1;
        v84 = (unsigned char **)(v44 + (long)v84);
      } while (v3 > v84);
      *(unsigned long *)&v13[8] = v101;
      *(unsigned long *)v13 = v62;
      *a0 = *(unsigned __int128 *)v13;
      *(long *)a0[1] = v102;
      if ((long)v56 <= -1)
        return;
label_100941b40:
      if (!v56)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v56 << 4,8);
      return;
    }
  }
  (*a0)[8] = 6;
  *(unsigned long *)*a0 = 0xffffffffffffffff;
  return;
label_1009409a4:
  if ((!__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v92,v66,1,&v74[(long)v66],&v44)) || (!v27 && !v29)) goto label_1009407a0;
  v66 = v89[1];
  v69 = (unsigned char **)&v66[v92 - (long)*v89];
  if (CARRY8(v92 - (long)*v89,(unsigned long)v66)) {
    v69 = (unsigned char **)0x6;
    v86 = (unsigned char **)0x6;
    goto label_10094198c;
  }
  v10 = *(unsigned char *)&v89[0xd];
  v86 = v69;
  if (v10 == 2) goto label_10094198c;
  v86 = (unsigned char **)v89[9];
  v74 = v89[10];
  v226 = (undefined7)((unsigned long)v86 >> 8);
  v53 = (unsigned char)v86;
  v228 = (undefined7)((unsigned long)v74 >> 8);
  v227 = (unsigned char)v74;
  *(unsigned __int128 *)v19 = *(char (*)[16])&v89[0xb];
  v232 = SUB163(*(unsigned __int128 *)v19,0xd);
  v231 = SUB164(*(unsigned __int128 *)v19,9);
  v230 = SUB161(*(unsigned __int128 *)v19,8);
  v229 = SUB167(*(unsigned __int128 *)v19,1);
  v46 = SUB161(*(unsigned __int128 *)v19,0);
  v233._0_5_ = CONCAT41(*(unsigned int *)((long)v89 + 0x69),(char)v233);
  v233 = CONCAT44(((unsigned int *)v89)[0x1b],(unsigned int)v233);
  v47 = v69;
  if (CARRY8((unsigned long)v66,(unsigned long)v89[2])) {
    v69 = (unsigned char **)0x6;
    v86 = v69;
    goto label_10094198c;
  }
  if (v87 == 2) goto label_100940ab4;
  v134 = v203;
  v48 = v202;
  v136 = (undefined7)((unsigned long)v204 >> 8);
  v135 = (unsigned char)v204;
  v138 = (undefined7)((unsigned long)v205 >> 8);
  v137 = v205;
  v141 = (undefined3)((unsigned long)v206 >> 0x28);
  v140 = (unsigned long)v206 >> 8;
  v139 = v206;
  if (((v87 == v10) && (v203 == v86)) && (v135 == v227)) {
    if ((unsigned long)v204 & 1) { // branch-flip
      if (CONCAT17(v139,v138) == SUB168(*(unsigned __int128 *)v19,1) && CONCAT17(v137,v136) == CONCAT17(v46,v228)) {
label_100940aa8:
        if (v202 == v69) {
label_100940ab4:
          v202 = v69;
          v203 = v86;
          v204 = v74;
          v205 = SUB168(*(unsigned __int128 *)v19,0);
          v206 = SUB168(*(unsigned __int128 *)v19,8);
          v201 = (undefined3)((unsigned int)((unsigned int *)v89)[0x1b] >> 8);
          v200._0_3_ = (undefined3)*(unsigned int *)((long)v89 + 0x69);
          ((char *)&v200)[3] = (char)((unsigned int *)v89)[0x1b];
          v28 |= v27;
          v29 = (bool)(v28 ^ 1);
          v87 = v10;
          goto label_1009407a0;
        }
      }
    }
    else if ((CONCAT17(v137,v136) == CONCAT17(v46,v228) && CONCAT17(v139,v138) == SUB168(*(unsigned __int128 *)v19,1)) && v140 == v231) goto label_100940aa8;
  }
  v69 = (unsigned char **)0x5;
  v86 = (unsigned char **)0x5;
label_10094198c:
  v15 = CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43)));
label_10094198c:
  if (v15 != -1) {
    if (v15) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v15 * 0x68,8);
      v69 = v86;
    }
    if (CONCAT71(v169,v168)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35((undefined3)v172,CONCAT41(v171,v170)),CONCAT71(v169,v168) << 4,8);
      v69 = v86;
    }
  }
  if (v55 == -1) goto label_100941a4c;
  if (v55) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,v55 * 0x68,8);
    v69 = v86;
  }
  if (!v191) goto label_100941a4c;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,v191 << 4,8);
  v41 = v173;
  v42 = v174;
  goto label_100941a30;
label_100940b74:
  if (!(v9 & 1)) {
    if (v49 & 1) {
      v79 = v56 ^ 0x8000000000000000;
      if (0 <= (long)v56)
        v79 = 1;
      if (v79 != 1) { // branch-flip
        if (v79) goto label_100941b94;
        v72 = (unsigned long *)__RNvMNtNtCs8Mbv00yxnRz_4core4cell4lazyINtB2_8LazyCellINtNtCshxvaOLs88l5_5alloc3vec3VecTRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1s_5delta7DeltaIdEbEENCINvNtB1q_10alias_span18resolve_span_innerB2j_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3u_NCINvB2O_12resolve_spanB2j_B3u_B3u_E0NCB4z_s_0NCB4z_s0_0E0E11really_initCs8hsSsqM5tuH_9delta_app(&v56);
      }
      else {
        v72 = &v56;
      }
      v9 = v126;
      v89 = v125;
      v63 = (unsigned long *)v72[1];
      v4 = &v63[v72[2] * 2];
      v38 = v133;
      v18 = CONCAT17(v130,v129);
      v78 = CONCAT17(v128,v127);
label_100940bc0:
      if (v9 & 1) { // branch-flip
        do {
          do {
            v76 = v63;
            if (v76 == v4) goto label_10094127c;
            v63 = &v76[2];
            v72 = (unsigned long *)*v76;
          } while ((((!v72[3]) || (*(char *)&v72[8] != v38)) || ((unsigned char **)v72[4] != v89)) || ((*(unsigned char *)&v72[5] != v9 || (*(long *)((long)v72 + 0x31) != v18 || *(long *)((long)v72 + 0x29) != v78))));
          v79 = *v72;
          v75 = v72[2];
          if (CARRY8(v75,v79)) goto label_100941a38;
          v63 = &v76[2];
        } while (!(__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v92,v79,1,v75 + v79,&v44) & 1));
      }
      else {
        do {
          if (v63 == v4) goto label_10094127c;
          v76 = v63;
          while( true ) {
            v63 = &v76[2];
            v72 = (unsigned long *)*v76;
            if (((v72[3]) && (*(char *)&v72[8] == v38)) && (((unsigned char **)v72[4] == v89 && ((*(unsigned char *)&v72[5] == v9 && ((*(long *)((long)v72 + 0x29) == CONCAT17(v128,v127) && *(long *)((long)v72 + 0x31) == CONCAT17(v130,v129)) && *(int *)((long)v72 + 0x39) == v131)))))) break;
            v76 = v63;
            if (v63 == v4) goto label_10094127c;
          }
          v79 = *v72;
          v75 = v72[2];
          if (CARRY8(v75,v79)) goto label_100941a38;
          v63 = &v76[2];
        } while (!(__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v92,v79,1,v75 + v79,&v44) & 1));
      }
      v63 = &v76[2];
      if (v94) {
        if (v94 != 2) {
          v94 = 1;
          goto label_10094127c;
        }
        v79 = v56 ^ 0x8000000000000000;
        if (0 <= (long)v56)
          v79 = 1;
        if (v79 != 1) { // branch-flip
          if (v79 == 2) goto label_100941b94;
          v77 = __RNvMNtNtCs8Mbv00yxnRz_4core4cell4lazyINtB2_8LazyCellINtNtCshxvaOLs88l5_5alloc3vec3VecTRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1s_5delta7DeltaIdEbEENCINvNtB1q_10alias_span18resolve_span_innerB2j_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3u_NCINvB2O_12resolve_spanB2j_B3u_B3u_E0NCB4z_s_0NCB4z_s0_0E0E11really_initCs8hsSsqM5tuH_9delta_app(&v56);
          *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span16reaches_observedNtNtB6_5delta7DeltaIdNCINvB2_12resolve_spanB1c_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1X_Es0_0ECs8hsSsqM5tuH_9delta_app(*(unsigned long *)(v77 + 8),*(unsigned long *)(v77 + 0x10),&v57,&v44);
          v69 = SUB168(*(unsigned __int128 *)v19,8);
          v79 = SUB168(*(unsigned __int128 *)v19,0);
        }
        else {
          *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span16reaches_observedNtNtB6_5delta7DeltaIdNCINvB2_12resolve_spanB1c_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1X_Es0_0ECs8hsSsqM5tuH_9delta_app(v99,v100,&v57,&v44);
          v69 = SUB168(*(unsigned __int128 *)v19,8);
          v79 = SUB168(*(unsigned __int128 *)v19,0);
        }
        if (v79 & 1) goto label_100941a4c;
        v94 = (unsigned int)v69 & 1;
        if ((unsigned long)v69 & 1) goto label_10094127c;
      }
      v83 = (long *)*v76;
      v77 = v83[3];
      if (!v77) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c100);
      }
      v79 = *(unsigned long *)(v77 + 0x28);
      v5 = (v92 - *v83) + v79;
      if (((CARRY8(v92 - *v83,v79)) || (CARRY8(v83[2],v79))) || (*(unsigned long *)(v77 + 0x20) < v83[2] + v79)) {
label_100941a38:
        v69 = (unsigned char **)0x6;
        goto label_100941a4c;
      }
      v79 = v56 ^ 0x8000000000000000;
      if (0 <= (long)v56)
        v79 = 1;
      if (v79 != 1) { // branch-flip
        if (v79 == 2) goto label_100941b94;
        v72 = (unsigned long *)__RNvMNtNtCs8Mbv00yxnRz_4core4cell4lazyINtB2_8LazyCellINtNtCshxvaOLs88l5_5alloc3vec3VecTRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1s_5delta7DeltaIdEbEENCINvNtB1q_10alias_span18resolve_span_innerB2j_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3u_NCINvB2O_12resolve_spanB2j_B3u_B3u_E0NCB4z_s_0NCB4z_s0_0E0E11really_initCs8hsSsqM5tuH_9delta_app(&v56);
        v64 = (void *)v72[2];
      }
      else {
        v72 = &v56;
        v64 = v100;
      }
      if (v64) {
        v81 = (long *)v72[1];
        v91 = &v81[(long)v64 * 2];
label_100940de4:
        v82 = v81;
        while( true ) {
          v85 = &v81[2];
          v77 = *v81;
          v90 = *(long *)(v77 + 0x18);
          if ((v90) && (*(unsigned char *)&v82[1] & 1)) {
            v79 = *(unsigned long *)(v83[3] + 0x20);
            if ((v79 == *(unsigned long *)(v90 + 0x20)) && (v67 = *(void **)(v90 + 0x18), v64 = *(void **)(v83[3] + 0x18), !memcmp(v64,v67,v79))) {
              v68 = *(unsigned long *)(v90 + 0x28);
              v75 = *(unsigned long *)(v77 + 0x10) + v68;
              if (CARRY8(*(unsigned long *)(v77 + 0x10),v68) || v79 < v75) goto label_100941a90;
              if (__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v5,v68,1,v75,&v44)) goto label_100940e90;
            }
          }
          v82 = v85;
          v81 = v85;
          if (v85 == v91) goto label_100940bc0;
        }
      }
      goto label_100940bc0;
    }
label_10094127c:
    v79 = v56 ^ 0x8000000000000000;
    if (0 <= (long)v56)
      v79 = 1;
    if (v79 != 1) { // branch-flip
      if (v79) {
label_100941b94:
        __RNvNtNtCs8Mbv00yxnRz_4core4cell4lazy14panic_poisoned();
        goto label_100941b98;
      }
      v72 = (unsigned long *)__RNvMNtNtCs8Mbv00yxnRz_4core4cell4lazyINtB2_8LazyCellINtNtCshxvaOLs88l5_5alloc3vec3VecTRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1s_5delta7DeltaIdEbEENCINvNtB1q_10alias_span18resolve_span_innerB2j_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3u_NCINvB2O_12resolve_spanB2j_B3u_B3u_E0NCB4z_s_0NCB4z_s0_0E0E11really_initCs8hsSsqM5tuH_9delta_app(&v56);
      v64 = (void *)v72[2];
      v69 = v125;
      v9 = v126;
    }
    else {
      v72 = &v56;
      v64 = v100;
      v69 = v125;
      v9 = v126;
    }
    v125 = v69;
    v126 = v9;
    if (v64) {
      v78 = (long)v64 * 0x10;
      v38 = v133;
      v77 = CONCAT17(v130,v129);
      v18 = CONCAT17(v128,v127);
      v83 = (long *)v72[1];
      v91 = (long *)v72[1];
      while( true ) {
        v78 -= 0x10;
        v81 = &v83[2];
        v63 = (unsigned long *)*v83;
        if ((!(((unsigned char *)v63)[0x71] & 1)) && (!v63[3])) {
          v89 = (unsigned char **)*v63;
          v7 = (unsigned char **)v63[1];
          v54 = (unsigned char **)v63[4];
          v218 = v63[6];
          v219 = v63[7];
          v217 = (undefined7)((unsigned long)v63[5] >> 8);
          v216 = (unsigned char)v63[5];
          v220 = v63[8];
          v51 = (unsigned char **)v63[9];
          v223 = v63[10];
          v224 = v63[0xb];
          v225 = v63[0xc];
          v11 = *(char *)&v63[0xd];
          v222 = (undefined3)((unsigned int)((unsigned int *)v63)[0x1b] >> 8);
          v221._0_3_ = (undefined3)*(unsigned int *)((long)v63 + 0x69);
          ((char *)&v221)[3] = (char)((unsigned int *)v63)[0x1b];
          v12 = *(char *)&v63[8];
          v80 = v63[0xd];
          v232 = (undefined3)((unsigned long)v80 >> 0x28);
          v231 = (unsigned long)v80 >> 8;
          v230 = v80;
          v226 = (undefined7)((unsigned long)v223 >> 8);
          v53 = v223;
          v228 = (undefined7)((unsigned long)v224 >> 8);
          v227 = v224;
          v229 = (undefined7)((unsigned long)v225 >> 8);
          v46 = v225;
          v47 = v51;
          if (v12 != '\x02') {
            *(unsigned __int128 *)v19 = *(char (*)[16])&v63[4];
            *(unsigned __int128 *)v20 = *(char (*)[16])&v63[6];
            v136 = SUB167(*(unsigned __int128 *)v19,9);
            v135 = SUB161(*(unsigned __int128 *)v19,8);
            v134 = SUB168(*(unsigned __int128 *)v19,0);
            v141 = SUB163(*(unsigned __int128 *)v20,0xd);
            v140 = SUB164(*(unsigned __int128 *)v20,9);
            v139 = SUB161(*(unsigned __int128 *)v20,8);
            v138 = SUB167(*(unsigned __int128 *)v20,1);
            v137 = SUB161(*(unsigned __int128 *)v20,0);
            *(int *)&v142 = *(int *)((long)v63 + 0x41) << 8;
            v142 = CONCAT44(((unsigned int *)v63)[0x11],(int)v142);
            v142 = CONCAT71(SUB87(v142,1),v12);
            v48 = v89;
            if (((v12 == v38) && (v134 == v69)) && (v135 == v9)) {
              if (v9 & 1) { // branch-flip
                if (SUB168(*(unsigned __int128 *)v20,1) == v77 && CONCAT17(v137,v136) == v18) {
label_1009413d4:
                  v79 = *(unsigned long *)(*v91 + 0x10);
                  v86 = (unsigned char **)0x6;
                  v41 = v173;
                  v42 = v174;
                  if ((CARRY8((unsigned long)v7,v79)) || (CARRY8(v79,(unsigned long)v89))) goto label_100941a30;
                  if (__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v92,v89,1,v79 + (long)v89,&v44)) {
                    v6 = (unsigned char **)((v92 - (long)v89) + (long)v7);
                    v165 = (char)((unsigned long)v6 >> 0x38);
                    v164 = (unsigned short)((unsigned long)v6 >> 0x28);
                    v163 = (unsigned int)((unsigned long)v6 >> 8);
                    v43 = (unsigned char)v6;
                    v174 = v232;
                    v173 = v231;
                    v59 = v47;
                    v167 = v226;
                    v166 = v53;
                    v169 = v228;
                    v168 = v227;
                    v172._0_3_ = (undefined3)((undefined7)v229 >> 0x20);
                    v172 = CONCAT13(v230,(undefined3)v172);
                    v171 = (int)v229;
                    v170 = v46;
                    if (((v49 != 1) || (v230 != v8)) || ((v47 != v37 || (v53 != v32)))) {
label_100941508:
                      v172 = CONCAT13(v230,(undefined3)v172);
                      *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span11first_visitNtNtB6_5delta7DeltaIdECs8hsSsqM5tuH_9delta_app(v45,&v43,v49 ^ 1);
                      v5 = v123;
                      v86 = SUB168(*(unsigned __int128 *)v19,8);
                      v41 = v173;
                      v42 = v174;
                      if (SUB168(*(unsigned __int128 *)v19,0) & 1) goto label_100941a30;
                      if ((unsigned long)v86 & 1) {
                        if (v123 == v61)
                          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v61);
                        v83 = &v122[v5 * 7];
                        *v83 = (long)v6;
                        v83[1] = (long)v47;
                        v83[2] = CONCAT71(v226,v53);
                        v83[3] = CONCAT71(v228,v227);
                        v83[4] = CONCAT71(v229,v46);
                        v83[5] = CONCAT35(v232,CONCAT41(v231,v230));
                        *(char *)&v83[6] = 0;
                        v123 = v5 + 1;
                      }
                    }
                    else if (v32) { // branch-flip
                      if ((v6 == v84) || (CONCAT17(v46,v228) != v16 || CONCAT17(v227,v226) != v15)) goto label_100941508;
                    }
                    else if ((v6 == v84) || ((CONCAT17(v227,v226) != CONCAT17(v112,v111) || CONCAT17(v46,v228) != CONCAT17(v114,v113)) || v171 != v115)) goto label_100941508;
                  }
                }
              }
              else if ((CONCAT17(v137,v136) == CONCAT17(v128,v127) && SUB168(*(unsigned __int128 *)v20,1) == CONCAT17(v130,v129)) && v140 == v131) goto label_1009413d4;
            }
            if (v11 != '\x02') {
              v136 = (undefined7)((unsigned long)v223 >> 8);
              v135 = v223;
              v134 = v51;
              v141 = (undefined3)((unsigned long)v225 >> 0x28);
              v140 = (unsigned long)v225 >> 8;
              v139 = v225;
              v138 = (undefined7)((unsigned long)v224 >> 8);
              v137 = v224;
              *(int *)&v142 = v221 << 8;
              v142 = CONCAT44(CONCAT31(v222,((char *)&v221)[3]),(int)v142);
              v142 = CONCAT71(SUB87(v142,1),v11);
              v48 = v7;
              if (((v11 == v38) && (v51 == v69)) && (v135 == v9)) {
                if (v9 & 1) { // branch-flip
                  if (CONCAT17(v139,v138) == v77 && CONCAT17(v137,v136) == v18) {
label_100941654:
                    v79 = *(unsigned long *)(*v91 + 0x10);
                    v86 = (unsigned char **)0x6;
                    v41 = v173;
                    v42 = v174;
                    if ((CARRY8((unsigned long)v89,v79)) || (CARRY8(v79,(unsigned long)v7))) goto label_100941a30;
                    if (__RNvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span13clip_at_range(v92,v7,1,v79 + (long)v7,&v44)) {
                      v89 = (unsigned char **)((v92 - (long)v7) + (long)v89);
                      v165 = (char)((unsigned long)v89 >> 0x38);
                      v164 = (unsigned short)((unsigned long)v89 >> 0x28);
                      v163 = (unsigned int)((unsigned long)v89 >> 8);
                      v43 = (unsigned char)v89;
                      v174 = (undefined3)((unsigned long)v220 >> 0x28);
                      v173 = (unsigned long)v220 >> 8;
                      ((unsigned char *)&v172)[3] = (unsigned char)v220;
                      v169 = (undefined7)((unsigned long)v218 >> 8);
                      v168 = v218;
                      v172._0_3_ = (undefined3)((unsigned long)v219 >> 0x28);
                      v171 = (unsigned long)v219 >> 8;
                      v170 = v219;
                      if (((v49 != 1) || (((unsigned char *)&v172)[3] != v8)) || ((v54 != v37 || (v216 != v32)))) {
label_100941794:
                        v167 = v217;
                        v166 = v216;
                        v59 = v54;
                        *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span11first_visitNtNtB6_5delta7DeltaIdECs8hsSsqM5tuH_9delta_app(v45,&v43,v49 ^ 1);
                        v5 = v123;
                        v86 = SUB168(*(unsigned __int128 *)v19,8);
                        v41 = v173;
                        v42 = v174;
                        if (SUB168(*(unsigned __int128 *)v19,0) & 1) goto label_100941a30;
                        if ((unsigned long)v86 & 1) {
                          if (v123 == v61)
                            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v61);
                          v83 = &v122[v5 * 7];
                          *v83 = (long)v89;
                          v83[1] = (long)v54;
                          v83[2] = CONCAT71(v217,v216);
                          v83[3] = v218;
                          v83[4] = v219;
                          v83[5] = v220;
                          *(char *)&v83[6] = 0;
                          v123 = v5 + 1;
                        }
                      }
                      else {
                        v59 = v54; // branch-flip
                        v166 = v216;
                        v167 = v217;
                        if (v32 & 1) {
                          if ((v89 == v84) || (CONCAT17(v170,v169) != v16 || CONCAT17(v168,v217) != v15)) goto label_100941794;
                        }
                        else if ((v89 == v84) || ((CONCAT17(v168,v217) != CONCAT17(v112,v111) || CONCAT17(v170,v169) != CONCAT17(v114,v113)) || v171 != v115)) goto label_100941794;
                      }
                    }
                  }
                }
                else if ((CONCAT17(v137,v136) == CONCAT17(v128,v127) && CONCAT17(v139,v138) == CONCAT17(v130,v129)) && v140 == v131) goto label_100941654;
              }
            }
          }
        }
        if (!v78) goto label_100941240;
        v83 = v81;
        v91 = v81;
      }
    }
  }
label_100941240:
  if (!v123) goto label_100941868;
  goto label_1009403f0;
label_100940e90:
  v81 = &v82[2];
  v72 = (unsigned long *)*v82;
  v75 = v5 - *(long *)(*(long *)(v77 + 0x18) + 0x28);
  v79 = v75 + *v72;
  if (CARRY8(v75,*v72)) {
label_100941a90:
    v86 = (unsigned char **)0x6;
    v41 = v173;
    v42 = v174;
    goto label_100941a30;
  }
  v75 = v72[8];
  v211 = (unsigned int)(v75 >> 0x20);
  v210 = v75;
  v59 = (unsigned char **)v72[4];
  v207 = v72[5];
  v208 = v72[6];
  v209 = *(unsigned long *)*(char (*)[12])&v72[7];
  v30 = *(char (*)[12])&v72[7];
  v165 = (char)(v79 >> 0x38);
  v164 = (unsigned short)(v79 >> 0x28);
  v163 = (unsigned int)(v79 >> 8);
  v43 = v79;
  v169 = (undefined7)(v208 >> 8);
  v168 = v208;
  v167 = (undefined7)(v207 >> 8);
  v166 = v207;
  *(unsigned int *)&v25[0xc] = v211;
  memcpy(&v25,&v30,0xc);
  v174 = (undefined3)(v75 >> 0x28);
  v173 = SUB164(*(unsigned __int128 *)v25,9);
  v172 = SUB124(v30,5);
  v171 = SUB124(v30,1);
  v170 = SUB121(v30,0);
  v58 = v79;
  v60 = v59;
  *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span17receiver_coverageNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a1,&v43,&v44);
  v86 = SUB168(*(unsigned __int128 *)v19,8);
  v41 = v173;
  v42 = v174;
  if (SUB168(*(unsigned __int128 *)v19,0) & 1) goto label_100941a30;
  if ((unsigned long)v86 & 1) {
    v75 = v56 ^ 0x8000000000000000;
    if (0 <= (long)v56)
      v75 = 1;
    if (v75 != 1) { // branch-flip
      if (v75 == 2) goto label_100941b94;
      v77 = __RNvMNtNtCs8Mbv00yxnRz_4core4cell4lazyINtB2_8LazyCellINtNtCshxvaOLs88l5_5alloc3vec3VecTRINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1s_5delta7DeltaIdEbEENCINvNtB1q_10alias_span18resolve_span_innerB2j_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB3u_NCINvB2O_12resolve_spanB2j_B3u_B3u_E0NCB4z_s_0NCB4z_s0_0E0E11really_initCs8hsSsqM5tuH_9delta_app(&v56);
      *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span16reaches_observedNtNtB6_5delta7DeltaIdNCINvB2_12resolve_spanB1c_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1X_Es0_0ECs8hsSsqM5tuH_9delta_app(*(unsigned long *)(v77 + 8),*(unsigned long *)(v77 + 0x10),&v58,&v44);
      v86 = SUB168(*(unsigned __int128 *)v19,8);
      v75 = SUB168(*(unsigned __int128 *)v19,0);
      v41 = v173;
      v42 = v174;
    }
    else {
      *(unsigned __int128 *)v19 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span16reaches_observedNtNtB6_5delta7DeltaIdNCINvB2_12resolve_spanB1c_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1X_Es0_0ECs8hsSsqM5tuH_9delta_app(v99,v100,&v58,&v44);
      v86 = SUB168(*(unsigned __int128 *)v19,8);
      v75 = SUB168(*(unsigned __int128 *)v19,0);
      v41 = v173;
      v42 = v174;
    }
    v174 = v213;
    v173 = v212;
    v212 = v173;
    v213 = v174;
    if (v75 & 1) goto label_100941a30;
    if (!((unsigned long)v86 & 1)) {
      v31 = v210 & 0xff;
      if (v98 != 2) {
        v167 = SUB167(*(unsigned __int128 *)v17,9);
        v166 = SUB161(*(unsigned __int128 *)v17,8);
        v59 = SUB168(*(unsigned __int128 *)v17,0);
        v43 = v96;
        v163 = (unsigned int)v97;
        v165 = (char)(v97 >> 0x30);
        v164 = (unsigned short)(v97 >> 0x20);
        v172._0_3_ = (undefined3)((unsigned long)v215 >> 0x28);
        v171 = (unsigned long)v215 >> 8;
        v170 = v215;
        v169 = (undefined7)(v214 >> 8);
        v168 = v214;
        v172 = CONCAT13((char)v98,(undefined3)v172);
        if ((v98 != v31) || (!(__RNvXs1c_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_7DeltaIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v59,&v60) & 1))) {
label_100941ab0:
          v86 = (unsigned char **)0x5;
          v41 = v173;
          v42 = v174;
          goto label_100941a30;
        }
        v41 = v173;
        v42 = v174;
        if (CONCAT17(v165,CONCAT25(v164,CONCAT41(v163,v43))) != v79) goto label_100941ab0;
      }
      v174 = v42;
      v173 = v41;
      v97 = v79 >> 8;
      *(unsigned long *)&v17[8] = v207;
      *(unsigned long *)v17 = (unsigned long)v60;
      v214 = v208;
      v215 = v209;
      v213 = (undefined3)((unsigned int)v211 >> 8);
      v212._0_3_ = (undefined3)(v210 >> 8);
      ((char *)&v212)[3] = (char)v211;
      v96 = v79;
      v98 = v31;
      v41 = v173;
      v42 = v174;
    }
  }
  v174 = v42;
  v173 = v41;
  if (v81 == v91) goto label_100940bc0;
  goto label_100940de4;
label_100941a30:
  v98 = 2;
  v31 = 2;
  v173 = v41;
  v174 = v42;
  goto label_100941a4c;
}
