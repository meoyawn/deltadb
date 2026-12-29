// Generated c pseudocode; not original source.
// Address: 0x100942620; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan17apply_ranged_editNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1w_ECs8hsSsqM5tuH_9delta_app(unsigned long *a0,unsigned long *a1,long *a2,char (*a3)[16],char (*a4)[16],unsigned long a5,unsigned int a6)
{
  char v1; // stack - 0x100 | stack - 0x110 | stack - 0x128 | stack - 0x148 | stack - 0x288 | stack - 0x658 | w12 | w27
  char (*v2)[16]; // tmp
  void *v3; // stack - 0xfe0 | stack - 0xff8 | x11 | x8 | x9
  long **v4; // stack - 0x1008 | x5 | x8 | x9
  unsigned int v5; // stack - 0x11b | stack - 0x12b | stack - 0xd28 | stack - 0xd4b | w11
  unsigned int v6; // stack - 0x11c | stack - 0x14f | stack - 0x37d | stack - 0x4e7 | stack - 0x637 | stack - 0x78 | stack - 0xac | stack - 0xd24 | stack - 0xdf8 | w8 | w9
  char v7 [16]; // q2 | stack - 0x638 | stack - 0xcc0 | stack - 0xe38 | stack - 0xe3f | stack - 0xe40 | stack - 0xf58 | w20 | x0 | x5 | x8
  char v8 [16]; // q0 | q1 | q3 | stack - 0x390 | stack - 0xca8 | stack - 0xcb0 | stack - 0xe27 | stack - 0xe28 | stack - 0xe30 | x9
  char v9 [16]; // d0 | q0 | q1 | ram 0x106fe7050 | stack - 0x780 | stack - 0xd0 | stack - 0xd20 | stack - 0xd28 | stack - 0xd40 | stack - 0xd50 | stack - 0xd60 | stack - 0xd98 | stack - 0xda0 | stack - 0xf18 | stack - 0xf90 | x1:x0
  char v10 [16]; // d1 | q0 | q1 | stack - 0x128 | stack - 0x140 | stack - 0x148 | stack - 0x1b0 | stack - 0x210 | stack - 0x290 | stack - 0x380 | stack - 0x458 | stack - 0x658 | stack - 0xd30 | stack - 0xd81 | stack - 0xd88 | stack - 0xd90 | stack - 0xe50
  char v11 [16]; // d0 | d1 | q0 | q1 | stack - 0x137 | stack - 0x297 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x4d8 | stack - 0x4e0 | stack - 0x898 | stack - 0x8a0 | stack - 0xce0 | stack - 0xd30 | stack - 0xd37 | stack - 0xd38 | stack - 0xd3f | stack - 0xd40 | stack - 0xe58 | stack - 0xe60 | stack - 0xe88 | stack - 0xe90 | stack - 0xf78 | w8
  char v12 [16]; // q0 | stack - 0x6b8 | stack - 0xd37 | stack - 0xd38 | stack - 0xd3f | stack - 0xd40
  char v13 [16]; // q0 | stack - 0x598 | stack - 0xd37 | stack - 0xd38 | stack - 0xd3f | stack - 0xd40
  char v14 [16]; // q1 | stack - 0x6a8 | stack - 0xd24 | stack - 0xd28 | stack - 0xd2c | stack - 0xd30
  undefined7 v15; // stack - 0x13f | stack - 0x97 | stack - 0xbf | stack - 0xe6f
  char v16 [16]; // q0 | stack - 0xe50
  char v17 [16]; // q0 | q1 | q2 | stack - 0x138 | stack - 0x370 | stack - 0x777 | stack - 0x778 | stack - 0x77f | stack - 0x780 | stack - 0x870 | stack - 0xd20 | stack - 0xe90
  char v18 [16]; // q0 | stack - 0x230 | stack - 0x76f | stack - 0x770 | stack - 0xe80
  char v19 [16]; // d0 | q0 | stack - 0x468 | stack - 0x46d | stack - 0x470 | stack - 0x657 | stack - 0x658 | stack - 0x660 | stack - 0x878 | stack - 0xf98 | stack - 0xfb8 | w8 | x0 | x11 | x21 | x8 | x9
  void *v20; // x23
  char v21 [16]; // q0 | stack - 0x2e1 | stack - 0x520 | stack - 0x528 | stack - 0x7b0
  char v22 [16]; // d1 | q0 | q2 | stack - 0x140 | stack - 0x310 | stack - 0x427 | stack - 0x428 | stack - 0x42f | stack - 0x430 | stack - 0xd30 | w9
  char v23 [16]; // q0 | stack - 0x2e1 | stack - 0x2e8 | stack - 0x2e9 | stack - 0x2f0 | stack - 0x6b8
  unsigned long v24; // stack - 0xe20 | x11
  char v25 [16]; // q0 | stack - 0x150 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x2a7 | stack - 0x2a8 | stack - 0x2af | stack - 0x2b0 | stack - 0x3b0 | stack - 0xd40 | stack - 0xf38 | x1 | x19 | x28 | x8 | x9
  char v26 [16]; // q0 | stack - 0x217 | stack - 0x218 | stack - 0x21f | stack - 0x220 | stack - 0x768 | stack - 0xe60
  char v27 [16]; // d1 | q1 | stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x1f8 | stack - 0x200 | stack - 0x870
  char v28 [16]; // d1 | q1 | stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x1f8 | stack - 0x200 | stack - 0xcb0
  char v29 [16]; // q0 | stack - 0x123 | stack - 0x127 | stack - 0x130 | stack - 0x4f0 | stack - 0x634 | stack - 0x637 | stack - 0x78 | w8
  char v30 [16]; // stack - 0xcf4 | stack - 0xdf0
  char v31 [16]; // q1 | stack - 0x330 | stack - 0xc0 | stack - 0xcf4 | stack - 0xcf8
  char v32 [16]; // stack - 0xce0 | stack - 0xcf4
  char v33 [16]; // stack - 0xcd0 | stack - 0xcf4
  char v34 [16]; // stack - 0x840 | stack - 0xcf4
  char v35 [16]; // stack - 0xcc0
  unsigned short v36; // stack - 0x14b | stack - 0x74 | stack - 0xc78
  undefined7 v37; // stack - 0x137 | stack - 0x147 | stack - 0x8f | stack - 0xd3f | stack - 0xeb7
  char v38 [16]; // d1 | q1 | stack - 0x220 | stack - 0x458 | stack - 0x4f0 | stack - 0x4f8 | stack - 0x648 | stack - 0x858 | stack - 0x860 | x20
  unsigned char v39; // stack - 0x108 | stack - 0x138 | stack - 0x780 | stack - 0xc0 | w12
  undefined7 v40; // stack - 0x137 | stack - 0xb7 | stack - 0xe3f
  unsigned char v41; // stack - 0x130 | stack - 0x778
  int v42; // stack - 0x127 | stack - 0x818 | stack - 0xb0
  unsigned int v43; // stack - 0x123 | stack - 0x14f | stack - 0xac | stack - 0xda8 | w8
  int v44; // stack - 0x11f | stack - 0x7e8 | stack - 0xff
  undefined7 v45; // stack - 0x117 | stack - 0xbf | stack - 0xe27
  undefined7 v46; // stack - 0x10f | stack - 0xdd8 | stack - 0xf7
  unsigned char v47; // stack - 0x108 | stack - 0x138 | stack - 0x768
  undefined7 v48; // stack - 0x107 | stack - 0xdd0
  int v49; // stack - 0x11f | stack - 0x767 | stack - 0xff
  unsigned int v50; // stack - 0x123 | stack - 0xd2c | stack - 0xfb
  undefined7 v51; // stack - 0x10f | stack - 0xd88 | stack - 0xf7
  unsigned long v52; // stack - 0xe0 | stack - 0xe8 | stack - 0xea8
  unsigned long v53; // stack - 0xa8 | stack - 0xe0 | stack - 0xea0 | stack - 0xf0
  unsigned char v54; // stack - 0x140 | stack - 0x4a8 | stack - 0xc0 | w19
  undefined7 v55; // stack - 0x117 | stack - 0xbf | stack - 0xd80
  char v56; // stack - 0x100 | stack - 0x150 | stack - 0x2b0 | stack - 0x98 | stack - 0xb8
  undefined7 v57; // stack - 0x137 | stack - 0xb7 | stack - 0xd5f
  int v58; // stack - 0x127 | stack - 0x497 | stack - 0xb0 | w13
  unsigned int v59; // stack - 0x123 | stack - 0xac | stack - 0xd24 | stack - 0xfb
  unsigned long v60; // stack - 0x158 | stack - 0x80 | stack - 0xa8 | stack - 0xde0
  char v61; // stack - 0x148 | stack - 0x2a8 | stack - 0x98 | stack - 0xb8 | w8
  undefined7 v62; // stack - 0x13f | stack - 0x97 | stack - 0xd57
  undefined7 v63; // stack - 0x147 | stack - 0x8f | stack - 0xd47
  char v64; // stack - 0x88 | stack - 0x90 | stack - 0xd58
  int v65; // stack - 0x12f | stack - 0x41f | stack - 0x87 | w13
  undefined3 v66; // stack - 0x83 | stack - 0xdf4
  unsigned long v67; // stack - 0x80 | stack - 0xda0
  unsigned int v68; // stack - 0x14f | stack - 0x4e7 | stack - 0x637 | stack - 0x757 | stack - 0x78 | stack - 0xac | stack - 0xd1c | w8 | w9
  unsigned short v69; // stack - 0x14b | stack - 0x1ba | stack - 0x74
  char v70; // stack - 0x149 | stack - 0x72 | stack - 0xd50
  char (*v71)[16]; // tmp
  char (*v72)[16]; // tmp
  char (*v73)[16]; // tmp
  char v74; // stack - 0x150 | stack - 0x2b0 | stack - 0x98 | stack - 0xd40 | w8
  unsigned long v75; // stack - 0xe18
  undefined3 v76; // stack - 0xda4
  unsigned long v77; // stack - 0xd98
  unsigned long v78; // stack - 0xd90
  unsigned long v79; // stack - 0xd68
  undefined7 v80; // stack - 0xd3f
  undefined7 v81; // stack - 0xd37
  unsigned int v82; // stack - 0xd28
  unsigned int v83; // stack - 0xd20
  unsigned int v84; // stack - 0xd14
  unsigned char *v85; // stack - 0xd00 | x10
  unsigned long v86; // stack - 0xca0
  unsigned long v87; // stack - 0xc98
  unsigned long v88; // stack - 0xc90
  unsigned long v89; // stack - 0xc88
  unsigned long v90; // stack - 0xc80
  char v91; // stack - 0xbe8
  unsigned int v92; // stack - 0xbd8 | w27
  long v93; // stack - 0x890
  long v94; // stack - 0x888
  unsigned int v95; // stack - 0x878
  undefined3 v96; // stack - 0x874
  unsigned long v97; // stack - 0x860
  unsigned long v98; // stack - 0x858
  unsigned int v99; // stack - 0x848
  undefined3 v100; // stack - 0x844
  unsigned long v101; // stack - 0x830
  unsigned long v102; // stack - 0x828
  undefined3 v103; // stack - 0x814
  long *v104; // stack - 0x810
  unsigned char *v105; // stack - 0x808
  unsigned char *v106; // stack - 0x800
  long v107; // stack - 0x7f8
  long v108; // stack - 0x7f0
  undefined3 v109; // stack - 0x7e4
  long v110; // stack - 0x7e0
  long v111; // stack - 0x7d8
  unsigned long v112; // stack - 0x7d0
  long v113; // stack - 0x7c8
  long v114; // stack - 0x7c0
  long v115; // stack - 0x7b8
  unsigned char *v116; // stack - 0x7a0
  long v117; // stack - 0x798
  long v118; // stack - 0x790
  undefined7 v119; // stack - 0x77f
  undefined7 v120; // stack - 0x777
  char v121; // stack - 0x770
  undefined7 v122; // stack - 0x76f
  undefined3 v123; // stack - 0x763
  unsigned char *v124; // stack - 0x760 | x8
  unsigned __int128 v125; // stack - 0x6a8
  unsigned long v126; // stack - 0x698
  unsigned long v127; // stack - 0x660
  undefined7 v128; // stack - 0x657
  unsigned long v129; // stack - 0x650
  unsigned __int128 v130; // stack - 0x648
  unsigned long v131; // stack - 0x638
  unsigned __int128 v132; // q0 | stack - 0x598
  unsigned long v133; // d1 | stack - 0x588
  unsigned long v134; // q1 | stack - 0x580
  unsigned long v135; // stack - 0x578 | x8
  long *v136; // stack - 0x540
  undefined7 v137; // stack - 0x537
  char v138; // stack - 0x530
  undefined7 v139; // stack - 0x52f
  long v140; // stack - 0x528 | x8
  long v141; // stack - 0x520 | x8
  long v142; // stack - 0x518 | x19 | x8
  unsigned long v143; // d0 | stack - 0x510
  unsigned long v144; // q0 | stack - 0x508
  unsigned long v145; // d0 | stack - 0x500
  long v146; // q0 | stack - 0x4f8
  unsigned __int128 v147; // stack - 0x4f0
  long v148; // d0 | q1 | stack - 0x4e0 | stack - 0xd38
  long v149; // d0 | q0 | stack - 0x4d8 | stack - 0xd30
  long v150; // d0 | d1 | q0 | stack - 0x4d0 | stack - 0xd28
  long v151; // d1 | q0 | q1 | stack - 0x4c8 | stack - 0xd20
  long v152; // d0 | q1 | stack - 0x4c0 | stack - 0xd18
  long v153; // d0 | stack - 0x4b0 | x28
  undefined7 v154; // stack - 0x4a7
  char v155; // stack - 0x4a0
  undefined7 v156; // stack - 0x49f
  char v157; // stack - 0x498
  undefined3 v158; // stack - 0x493
  long v159; // d0 | stack - 0x490
  long v160; // q0 | stack - 0x488
  long v161; // stack - 0x480 | x9
  unsigned __int128 v162; // stack - 0x470
  long v163; // q0 | stack - 0x460
  long v164; // d0 | stack - 0x448 | x8
  long v165; // d0 | stack - 0x438 | x9
  unsigned char v166; // stack - 0x430 | w9
  undefined7 v167; // stack - 0x42f
  char v168; // stack - 0x428
  undefined7 v169; // stack - 0x427
  char v170; // stack - 0x420
  undefined3 v171; // stack - 0x41b
  long v172; // d0 | stack - 0x418
  long v173; // q0 | stack - 0x410
  long v174; // d0 | stack - 0x408
  long v175; // q0 | stack - 0x400
  long v176; // d0 | stack - 0x3f8
  long v177; // q0 | stack - 0x3f0
  long v178; // d0 | stack - 0x3e8
  unsigned long *v179; // stack - 0x3d8 | x20 | x9
  long v180; // d0 | q1 | stack - 0x3d0 | stack - 0x4e0 | stack - 0xd38 | stack - 0xe90
  long v181; // d0 | q0 | stack - 0x3c8 | stack - 0x4d8 | stack - 0xd30 | stack - 0xe88
  long v182; // d0 | d1 | q0 | stack - 0x3c0 | stack - 0x4d0 | stack - 0xd28 | stack - 0xe50 | stack - 0xe80
  long v183; // d1 | q0 | q1 | stack - 0x3b8 | stack - 0x4c8 | stack - 0xd20 | stack - 0xe48 | stack - 0xe78
  unsigned long *v184; // q0 | stack - 0x140 | stack - 0x150 | stack - 0x3b0 | stack - 0x3e0 | stack - 0xce8 | x26 | x28
  long *v185; // d0 | stack - 0x3a8 | stack - 0xcc8 | x9
  unsigned char v186; // stack - 0x3a0 | w9
  undefined7 v187; // stack - 0x39f
  char v188; // stack - 0x398
  undefined7 v189; // stack - 0x397
  char v190; // stack - 0x390
  int v191; // stack - 0x38f | w13
  undefined3 v192; // stack - 0x38b
  char v193; // stack - 0x388
  unsigned __int128 v194; // q0 | stack - 0x380
  unsigned char v195; // stack - 0x370
  undefined7 v196; // stack - 0x36f
  unsigned char v197; // stack - 0x368
  undefined7 v198; // stack - 0x367
  char v199; // stack - 0x360
  int v200; // stack - 0x35f | w14
  undefined3 v201; // stack - 0x35b
  unsigned long v202; // q0 | stack - 0x358
  int v203; // stack - 0x348 | stack - 0xaf | stack - 0xce7 | w8 | w9
  undefined3 v204; // stack - 0x344
  unsigned __int128 v205; // q0 | stack - 0x340
  unsigned __int128 v206; // q1 | stack - 0x330 | stack - 0xc0
  unsigned __int128 v207; // stack - 0x320
  unsigned __int128 v208; // q0 | stack - 0x310
  unsigned long v209; // d0 | d1 | stack - 0x130 | stack - 0x300 | stack - 0xd20
  long v210; // d0 | q0 | q1 | stack - 0x128 | stack - 0x2f8 | stack - 0x418 | stack - 0xd18
  undefined7 v211; // stack - 0x2f0
  char v212; // stack - 0x2e9
  undefined7 v213; // stack - 0x2e8
  char v214; // stack - 0x2e1
  unsigned long v215; // stack - 0x2e0
  undefined7 v216; // stack - 0x2d8
  char v217; // stack - 0x2d1
  undefined7 v218; // stack - 0x2d0
  long v219; // stack - 0x2c8
  undefined7 v220; // stack - 0x2af
  undefined7 v221; // stack - 0x147 | stack - 0x2a7
  unsigned char v222; // stack - 0x140 | stack - 0x220 | stack - 0x2a0
  undefined7 v223; // stack - 0x13f | stack - 0x21f | stack - 0x29f
  unsigned char v224; // stack - 0x138 | stack - 0x218 | stack - 0x298
  undefined7 v225; // stack - 0x137 | stack - 0x217 | stack - 0x297
  unsigned char v226; // stack - 0x130 | stack - 0x210 | stack - 0x290
  int v227; // stack - 0x12f | stack - 0x20f | stack - 0x28f
  unsigned int v228; // stack - 0x12b | stack - 0x28b
  int v229; // stack - 0x127 | stack - 0x207 | stack - 0x287
  undefined3 v230; // stack - 0x123 | stack - 0x283
  unsigned __int128 v231; // q0 | q1 | stack - 0x190 | stack - 0x280
  unsigned long v232; // d0 | stack - 0x180 | stack - 0x1f0 | stack - 0x270 | x8
  unsigned long v233; // d0 | q0 | stack - 0x178 | stack - 0x1e8 | stack - 0x268
  unsigned long v234; // d0 | d1 | q0 | stack - 0x170 | stack - 0x1e0 | stack - 0x260
  unsigned long v235; // d0 | q0 | q1 | stack - 0x168 | stack - 0x1d8 | stack - 0x258
  unsigned long v236; // d0 | q0 | stack - 0x160 | stack - 0x1d0 | stack - 0x250
  unsigned long v237; // q0 | stack - 0x158 | stack - 0x1c8 | stack - 0x248 | x8
  char v238; // stack - 0x1c0 | stack - 0x240 | w8 | w9
  unsigned long v239; // d0 | stack - 0x150 | stack - 0x230 | x11
  unsigned long v240; // q0 | stack - 0x148 | stack - 0x228 | x9
  unsigned char v241; // stack - 0x220
  undefined7 v242; // stack - 0x21f
  unsigned char v243; // stack - 0x218
  undefined7 v244; // stack - 0x217
  unsigned char v245; // stack - 0x130 | stack - 0x140 | stack - 0x210
  int v246; // stack - 0x12f | stack - 0x20f
  unsigned int v247; // stack - 0x12b | stack - 0x20b
  int v248; // stack - 0x207
  undefined3 v249; // stack - 0x123 | stack - 0x203
  unsigned long v250; // d1 | stack - 0x130 | stack - 0x200
  unsigned long v251; // q1 | stack - 0x128 | stack - 0x1f8
  unsigned long v252; // d0 | stack - 0x110 | stack - 0x120 | stack - 0x1f0 | x9
  unsigned long v253; // q0 | stack - 0x108 | stack - 0x1e8
  unsigned long v254; // d1 | stack - 0x100 | stack - 0x1e0
  unsigned long v255; // q1 | stack - 0x1d8 | stack - 0xf8
  unsigned long v256; // d0 | stack - 0x1d0
  unsigned long v257; // q0 | stack - 0x1c8 | x9
  char v258; // stack - 0x1c0
  unsigned char v259; // stack - 0x1bf | w8
  unsigned int v260; // stack - 0x1be
  unsigned __int128 v261; // q0 | stack - 0x1b0 | stack - 0xd40
  long *v262; // stack - 0x1a0 | stack - 0xd30 | x8
  unsigned long v263; // stack - 0x198
  unsigned __int128 v264; // stack - 0x190
  unsigned long v265; // stack - 0x180
  unsigned long v266; // stack - 0x178
  unsigned long v267; // stack - 0x170
  unsigned long v268; // stack - 0x168
  unsigned long v269; // stack - 0x160
  unsigned long v270; // stack - 0x158
  unsigned int v271; // stack - 0x14f
  unsigned short v272; // stack - 0x14b
  char v273; // stack - 0x149
  char v274; // stack - 0x148 | stack - 0xd38 | w9
  undefined7 v275; // stack - 0x147 | stack - 0xd37
  unsigned char v276; // stack - 0x130 | stack - 0x140 | stack - 0x210 | stack - 0xd30 | w8
  undefined7 v277; // stack - 0x13f
  unsigned char v278; // stack - 0x138 | stack - 0x208 | stack - 0xd28 | stack - 0xf78 | w8 | w9
  undefined7 v279; // stack - 0x137
  unsigned char v280; // stack - 0x120 | stack - 0x130 | stack - 0xd20
  int v281; // stack - 0x11f | stack - 0x12f | w12
  unsigned int v282; // stack - 0x12b
  int v283; // stack - 0x127 | stack - 0x287 | w17 | w9
  unsigned int v284; // stack - 0x123
  int v285; // stack - 0x11f
  unsigned int v286; // stack - 0x11b
  undefined7 v287; // stack - 0x117
  char v288; // stack - 0x110 | w11
  undefined7 v289; // stack - 0x10f
  unsigned char v290; // stack - 0x108 | stack - 0xc0
  undefined7 v291; // stack - 0x107 | stack - 0xbf
  char v292; // stack - 0x100 | stack - 0xb8
  int v293; // stack - 0xff | w15
  unsigned int v294; // stack - 0xfb
  undefined7 v295; // stack - 0xf7
  unsigned long v296; // stack - 0xf0
  unsigned long v297; // stack - 0xe8
  unsigned long v298; // stack - 0xe0
  long *v299; // d1 | stack - 0x1028 | stack - 0x120 | stack - 0xd10 | stack - 0xd8 | x12
  unsigned __int128 v300; // q0 | stack - 0x340 | stack - 0xd0
  unsigned char v301; // stack - 0x108 | stack - 0xc0 | w12
  undefined7 v302; // stack - 0x107 | stack - 0xbf
  char v303; // stack - 0x100 | stack - 0xb8
  undefined7 v304; // stack - 0xb7
  int v305; // stack - 0xb0
  unsigned int v306; // stack - 0xac | w8
  unsigned long v307; // stack - 0xa8 | x10
  long v308; // d0 | stack - 0xa0 | x10
  char v309; // stack - 0x98 | w10
  undefined7 v310; // stack - 0x97
  char v311; // stack - 0x90
  undefined7 v312; // stack - 0x8f
  char v313; // stack - 0x88
  int v314; // stack - 0x87 | w14
  undefined3 v315; // stack - 0x83
  unsigned long v316; // stack - 0x80 | x11
  unsigned int v317; // stack - 0x1be | stack - 0x78 | w10 | w8
  unsigned short v318; // stack - 0x1ba | stack - 0x74 | w8 | w9
  char v319; // stack - 0x72
  long v320; // stack - 0x150 | stack - 0xd37 | stack - 0xd38 | stack - 0xd3f | stack - 0xd40 | stack - 0xf78 | stack - 0xf80 | w28 | w8 | w9
  long v321; // stack - 0xe10 | stack - 0xff0 | x21 | x22 | x8
  unsigned long v322; // d0 | stack - 0x780 | stack - 0xf30
  unsigned long v323; // d0 | stack - 0x150 | stack - 0x510 | stack - 0x58 | stack - 0x660 | stack - 0xd40 | x10 | x21 | x25 | x27 | x8
  long v324; // d0 | stack - 0xdc0 | x8
  unsigned long v325; // d1 | q0 | stack - 0x148 | stack - 0x230 | stack - 0x508 | stack - 0xef0
  unsigned long *v326; // q0 | stack - 0x127 | stack - 0x140 | stack - 0x150 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3b0 | stack - 0x3e0 | stack - 0xce8 | stack - 0xf38 | x1 | x19 | x26 | x28
  char v327; // stack - 0x150 | stack - 0x2b0 | w8
  long v328; // stack - 0x2c8 | stack - 0x528 | x28 | x8
  char v329 [16]; // q0 | stack - 0x11c | stack - 0x11f | stack - 0x228 | stack - 0x37d | stack - 0x380 | stack - 0xce0 | w8 | x10 | x9
  long *v330; // stack - 0x1068 | stack - 0x1a0 | stack - 0x2b0 | stack - 0x3a8 | stack - 0x540 | stack - 0xf40 | x19 | x2 | x23 | x8
  long v331; // stack - 0x127 | stack - 0x207 | stack - 0x2c8 | stack - 0x528 | stack - 0xf78 | w8 | x28 | x8 | x9
  unsigned char v332; // stack - 0x780
  long *v333; // d1 | stack - 0x1028 | stack - 0x120 | stack - 0xd10 | stack - 0xd8 | x12 | x21 | x8
  char v334; // stack - 0x150 | stack - 0x2b0 | stack - 0xd40 | w8
  char v335; // stack - 0x758 | w25
  long v336; // stack - 0x730
  char v337 [40]; // stack - 0x708
  char v338 [40]; // stack - 0x6e0
  char v339 [48]; // stack - 0x690
  unsigned long v340; // q2 | stack - 0x638 | stack - 0x78 | w19 | w25 | w9
  char v341 [40]; // stack - 0x610
  char v342 [40]; // stack - 0x5e8
  char v343 [40]; // stack - 0x5c0
  char v344 [48]; // stack - 0x570
  unsigned int v345; // stack - 0x118 | stack - 0x11b
  unsigned long v346; // stack - 0x128 | stack - 0x4e4 | stack - 0x845 | stack - 0xd14 | stack - 0xd17 | stack - 0xd18 | stack - 0xda5 | stack - 0xda8 | stack - 0xdf5 | stack - 0xdf8 | w10 | w16 | w21 | w8 | w9
  undefined7 v347; // stack - 0xf7
  long *v348; // d0 | d1 | stack - 0x1028 | stack - 0x120 | stack - 0xd10 | x12 | x8 | x9
  char v349 [17]; // stack - 0x71
  long v350 [3]; // stack - 0x728 | x9
  unsigned long v351 [102]; // stack - 0xbd0
  unsigned char v352; // stack - 0x218 | stack - 0x298 | stack - 0x370
  char v353 [4]; // stack - 0x110 | stack - 0x120 | stack - 0x123 | stack - 0x130 | stack - 0x203 | stack - 0x283 | stack - 0xe40 | w12 | w24
  unsigned long *v354; // q0 | stack - 0x4b8 | stack - 0xf98 | x9
  unsigned char v355; // stack - 0x778 | w9
  long v356; // d3 | stack - 0x790 | stack - 0xcf0 | stack - 0xe6f | stack - 0xe70 | x13 | x14
  undefined7 v357; // stack - 0x147 | stack - 0x2a7 | stack - 0xd37
  undefined7 v358; // stack - 0x147 | stack - 0x2a7
  unsigned long v359; // d0 | stack - 0x150 | stack - 0x230 | stack - 0x2b0 | stack - 0x508 | x11 | x19
  char v360; // stack - 0x148 | stack - 0x2a8 | stack - 0xd38 | w9
  unsigned char v361; // stack - 0xd60 | w8
  unsigned long v362; // d0 | q0 | stack - 0xd68 | x8
  char v363; // stack - 0xd50
  char v364; // stack - 0xd58
  unsigned int v365 [2]; // stack - 0x140 | stack - 0xd24 | stack - 0xd28 | stack - 0xd2c | stack - 0xd30 | w16 | w8
  unsigned int v366; // stack - 0x138 | stack - 0xd28 | w8
  char v367; // stack - 0x148 | stack - 0xd38 | stack - 0xd40 | stack - 0xeb8
  bool v368; // tmpzr | w19 | zr
  unsigned int v369; // stack - 0x11b | stack - 0x12b | stack - 0xd18 | stack - 0xd28 | stack - 0xd30 | w0 | w19 | w8
  int v370; // stack - 0x11f | stack - 0x12f | stack - 0x87 | stack - 0xd4f | w0 | w8
  undefined8 v371; // d0 | d1 | q0 | q1 | stack - 0x130 | stack - 0x148 | stack - 0x158 | stack - 0x160 | stack - 0x198 | stack - 0x1d0 | stack - 0x250 | stack - 0x288 | stack - 0x3a0 | stack - 0x450 | stack - 0x468 | stack - 0x640 | stack - 0x768 | stack - 0x80 | stack - 0x860 | stack - 0xb0 | stack - 0xc8 | stack - 0xcc0 | stack - 0xda0 | stack - 0xe0 | stack - 0xf00 | stack - 0xf10 | stack - 0xf98 | x0 | x20 | x21 | x8
  unsigned long v372; // d1 | q0 | q1 | stack - 0x128 | stack - 0x158 | stack - 0x390 | stack - 0x858 | stack - 0x88 | stack - 0xa8 | stack - 0xcb0 | stack - 0xd98 | stack - 0xec0 | stack - 0xf0 | x0
  unsigned long v373; // d0 | d1 | q0 | stack - 0x1040 | stack - 0x140 | stack - 0x150 | stack - 0x228 | stack - 0x230 | stack - 0x2a0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x510 | stack - 0x660 | stack - 0xd30 | stack - 0xd38 | stack - 0xd40 | stack - 0xef0 | stack - 0xf28 | x1 | x10 | x14 | x19 | x20 | x21 | x24 | x27 | x8 | x9
  char v374; // stack - 0x100 | stack - 0x110 | stack - 0x120 | stack - 0x128 | stack - 0x148 | stack - 0x150 | stack - 0x208 | stack - 0xb0 | stack - 0xce8 | stack - 0xd18 | stack - 0xd38 | stack - 0xe40 | stack - 0xe70 | stack - 0xf68 | stack - 0xf8 | w10 | w21 | w24 | w8 | w9
  char (*v375)[16]; // stack - 0x2c0 | stack - 0xf68 | stack - 0xfa8 | x26 | x8
  long v376; // q1 | stack - 0x2c8 | stack - 0x470 | stack - 0x528 | stack - 0x768 | stack - 0xc8 | stack - 0xd50 | stack - 0xe00 | stack - 0xf08 | stack - 0xfb8 | x10 | x11 | x19 | x2 | x21 | x23 | x24 | x25 | x28 | x8 | x9
  unsigned long *v377; // q0 | stack - 0x140 | stack - 0x150 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3b0 | stack - 0x3e0 | stack - 0x4b8 | stack - 0xce8 | stack - 0xd40 | stack - 0xe68 | stack - 0xe98 | stack - 0xf18 | stack - 0xf38 | stack - 0xf98 | stack - 0xfa0 | x0 | x1 | x19 | x21 | x26 | x28 | x8 | x9
  char (*v378)[16]; // stack - 0x2c0 | stack - 0xf48 | stack - 0xf60 | stack - 0xf68 | stack - 0xfa8 | x11 | x13 | x24 | x26 | x4 | x8 | x9
  long v379; // stack - 0xa0 | stack - 0xe00 | stack - 0xe10 | stack - 0xed8 | stack - 0xff0 | x21 | x22 | x23 | x24 | x25 | x8
  unsigned long v380; // d0 | q0 | stack - 0x1030 | stack - 0x130 | stack - 0x148 | stack - 0x150 | stack - 0x230 | stack - 0x290 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x360 | stack - 0x650 | stack - 0xcd8 | stack - 0xd40 | stack - 0xe38 | stack - 0xef8 | stack - 0xf58 | stack - 0xf78 | x0 | x10 | x11 | x12 | x19 | x2 | x20 | x21 | x25 | x27 | x5 | x8 | x9
  unsigned long v381; // d0 | stack - 0x150 | stack - 0x510 | stack - 0x660 | stack - 0xd40 | stack - 0xee8 | x10 | x20 | x21 | x8 | x9
  long *v382; // d0 | d1 | stack - 0x1028 | stack - 0x120 | stack - 0x1a0 | stack - 0x290 | stack - 0x540 | stack - 0x710 | stack - 0xbe0 | stack - 0xd10 | stack - 0xd38 | stack - 0xd8 | stack - 0xe08 | stack - 0xfb0 | stack - 0xfc0 | stack - 0xfe8 | x0 | x12 | x20 | x21 | x22 | x23 | x27 | x8
  unsigned char *v383; // stack - 0x760 | stack - 0xd00 | stack - 0xd08 | stack - 0xd38 | x10 | x8
  long v384; // stack - 0x8a0 | x10 | x8
  char v385; // stack - 0x100 | stack - 0x110 | stack - 0x148 | stack - 0x538 | stack - 0xb8 | w9
  unsigned int v386; // stack - 0xd18 | stack - 0xd30 | w8 | w9
  unsigned long *v387; // q0 | stack - 0x1010 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3b0 | stack - 0x3d8 | stack - 0x440 | stack - 0x4b8 | stack - 0xd40 | stack - 0xe68 | stack - 0xe98 | stack - 0xf18 | stack - 0xf38 | stack - 0xf98 | stack - 0xfa0 | x0 | x1 | x10 | x15 | x19 | x20 | x21 | x22 | x24 | x28 | x8 | x9
  long *v388; // stack - 0x1048 | stack - 0x1a0 | stack - 0xbe0 | stack - 0xd8 | stack - 0xf80 | x0 | x10 | x13 | x8 | x9
  unsigned long *v389; // stack - 0x1000 | x0 | x23 | x9
  unsigned long *v390; // d0 | q0 | stack - 0x150 | stack - 0x4b8 | stack - 0xd40 | stack - 0xf98 | x10 | x28 | x8 | x9
  unsigned long *v391; // q0 | stack - 0x440 | x15 | x8 | x9
  unsigned long *v392; // q0 | stack - 0x140 | stack - 0x150 | stack - 0x3e0 | x26 | x28 | x9
  long *v393; // stack - 0xd8 | stack - 0xe08 | stack - 0xf60 | stack - 0xfb0 | stack - 0xfe8 | x10 | x20 | x21 | x23 | x27 | x8
  unsigned long *v394; // q0 | stack - 0x148 | stack - 0x2a8 | stack - 0x4b8 | stack - 0xce8 | stack - 0xe68 | stack - 0xf8 | stack - 0xf98 | x10 | x26 | x9
  unsigned long *v395; // x10
  unsigned long *v396; // x10
  unsigned long *v397; // x10 | x19 | x8
  long v398; // stack - 0x898 | x10 | x8
  long v399; // q0 | stack - 0x1018 | stack - 0x148 | stack - 0xd70 | x10 | x11 | x8 | x9
  long v400; // q0 | stack - 0x2c8 | stack - 0x420 | stack - 0x498 | stack - 0x4b0 | stack - 0x518 | stack - 0xd40 | stack - 0xdb8 | stack - 0xec8 | stack - 0xf78 | x0 | x14 | x16 | x19 | x21 | x25 | x28 | x8 | x9
  unsigned char v401; // stack - 0x120 | stack - 0x130 | stack - 0x138 | stack - 0x140 | stack - 0x150 | stack - 0x4a8 | stack - 0xc0 | stack - 0xd60 | stack - 0xf78 | w19 | w8 | w9
  unsigned long v402; // stack - 0x1038 | stack - 0xee0 | x10 | x11 | x19
  char (*v403)[16]; // x19
  char v404; // stack - 0x110 | stack - 0x120 | stack - 0x150 | stack - 0x490 | stack - 0x538 | stack - 0x638 | stack - 0x658 | stack - 0x98 | stack - 0xb8 | stack - 0xce8 | stack - 0xd18 | stack - 0xd38 | stack - 0xd40 | stack - 0xe40 | stack - 0xf78 | stack - 0xf80 | w10 | w12 | w15 | w20 | w24 | w28 | w8 | w9
  long v405; // stack - 0xa0 | stack - 0xdb0 | stack - 0xdc0 | stack - 0xed0 | x20 | x22 | x8 | x9
  long *v406; // stack - 0xd8 | stack - 0xe08 | stack - 0xf80 | stack - 0xfe8 | x10 | x19 | x20 | x21
  char v407; // stack - 0x149 | stack - 0x638 | stack - 0x72 | stack - 0xd18 | stack - 0xdd1 | w19 | w21 | w8
  char v408; // stack - 0x88 | stack - 0x90 | stack - 0xd81 | w21
  long *v409; // stack - 0xd8 | stack - 0xfd0 | x10 | x19 | x21 | x8 | x9
  unsigned long *v410; // q0 | stack - 0x440 | stack - 0xe68 | stack - 0xe98 | stack - 0xf18 | stack - 0xfa0 | x10 | x15 | x21 | x22 | x23 | x9
  unsigned int *v411; // x24
  char v412; // stack - 0x148 | stack - 0x150 | stack - 0x638 | stack - 0x758 | stack - 0xb0 | stack - 0xb8 | stack - 0xce8 | stack - 0xd18 | stack - 0xd40 | stack - 0xe40 | stack - 0xf68 | stack - 0xf8 | stack - 0xf80 | w10 | w12 | w15 | w20 | w21 | w24 | w25 | w28 | w8 | w9
  unsigned long v413; // stack - 0x58 | stack - 0x660 | stack - 0xd40 | stack - 0xee0 | stack - 0xf28 | stack - 0xf60 | stack - 0xfc8 | stack - 0xfd8 | x10 | x11 | x12 | x19 | x20 | x25 | x27 | x9
  char *v414; // x25 | x5 | x8 | x9
  unsigned long v415; // stack - 0x58 | stack - 0x660 | x27
  long v416; // stack - 0x1020 | stack - 0xdb0 | stack - 0xdb8 | stack - 0xf78 | tmp_ldxn | x0 | x10 | x28 | x8 | x9
  unsigned long v417; // d1 | q1 | stack - 0xd90 | stack - 0xe0 | stack - 0xe8 | stack - 0xeb0 | stack - 0xf0
  long *v418; // d1 | stack - 0x1028 | stack - 0x120 | stack - 0xd10 | x12
  long v419; // stack - 0xe10 | stack - 0xff0 | x21 | x22
  long *v420; // stack - 0xe08 | stack - 0xfe8 | x20 | x21
  long *v421; // stack - 0xfd0 | x10 | x19 | x8 | x9
  unsigned long v422; // stack - 0xfc8 | x11 | x9
  long *v423; // stack - 0xfc0 | x12 | x22 | x8
  long v424; // stack - 0x458 | stack - 0x470 | stack - 0xfb8 | x10 | x11 | x8 | x9
  long *v425; // stack - 0xfb0 | x20 | x27
  unsigned long *v426; // q0 | stack - 0x440 | stack - 0xe68 | stack - 0xe98 | stack - 0xf18 | stack - 0xfa0 | x15 | x21 | x9
  unsigned long *v427; // stack - 0x4b8 | stack - 0xd40 | stack - 0xf98 | x0 | x8 | x9
  char v428 [16]; // stack - 0xf8c | stack - 0xf90 | w8 | w9
  char v429; // stack - 0xf80
  char v430; // stack - 0xf78
  char v431; // stack - 0xf68
  unsigned long v432; // q0 | stack - 0x778 | stack - 0xf28 | stack - 0xf60 | stack - 0xfd8 | x10 | x19 | x25 | x27 | x8 | x9
  unsigned long v433; // d1 | stack - 0x770 | stack - 0xf20
  char v434 [16]; // q0 | stack - 0x760 | stack - 0xf18 | x8
  long v435; // stack - 0xf08 | x19
  unsigned long v436; // stack - 0xf00 | x21
  unsigned long v437; // d0 | stack - 0x510 | stack - 0xef8
  unsigned long v438; // q0 | stack - 0x508 | stack - 0xef0
  unsigned long v439; // stack - 0x500 | stack - 0xee8 | x8
  unsigned long v440; // stack - 0xee0 | x20
  long v441; // stack - 0xed8 | x24
  long v442; // stack - 0xed0 | x22
  long v443; // stack - 0xec8 | x25
  unsigned long v444; // d0 | stack - 0xd40 | stack - 0xec0
  char v445; // stack - 0xd38 | stack - 0xeb8
  undefined7 v446; // stack - 0xd37 | stack - 0xeb7
  unsigned long v447; // d1 | stack - 0xd30 | stack - 0xeb0
  unsigned long v448; // q1 | stack - 0xd28 | stack - 0xea8
  unsigned long v449; // d0 | stack - 0xd20 | stack - 0xea0
  unsigned long *v450; // d0 | q0 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3b0 | stack - 0x440 | stack - 0xd18 | stack - 0xd40 | stack - 0xe68 | stack - 0xe98 | stack - 0xf18 | stack - 0xf38 | stack - 0xfa0 | x1 | x15 | x19 | x21 | x28 | x9
  char v451 [16]; // d0 | d1 | q0 | q1 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x4d8 | stack - 0x4e0 | stack - 0x898 | stack - 0x8a0 | stack - 0xd08 | stack - 0xd10 | stack - 0xd30 | stack - 0xd38 | stack - 0xe58 | stack - 0xe60 | stack - 0xe88 | stack - 0xe90
  char v452 [16]; // d0 | d1 | d2 | q0 | q1 | q2 | stack - 0x3b8 | stack - 0x3c0 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x888 | stack - 0x890 | stack - 0xcf8 | stack - 0xd00 | stack - 0xd20 | stack - 0xd28 | stack - 0xe48 | stack - 0xe50 | stack - 0xe78 | stack - 0xe80
  char v453; // stack - 0xd18 | stack - 0xe70 | w8
  undefined7 v454; // stack - 0xe6f
  unsigned long *v455; // q0 | q3 | stack - 0x148 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3b0 | stack - 0x440 | stack - 0xce8 | stack - 0xe68 | stack - 0xe98 | stack - 0xf18 | stack - 0xf38 | stack - 0xfa0 | x1 | x10 | x15 | x19 | x21 | x22 | x26 | x28 | x8 | x9
  char v456 [16]; // d0 | d1 | q0 | q1 | stack - 0x290 | stack - 0x3b8 | stack - 0x3c0 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x888 | stack - 0x890 | stack - 0xcd0 | stack - 0xd20 | stack - 0xd24 | stack - 0xd28 | stack - 0xd2c | stack - 0xd30 | stack - 0xe48 | stack - 0xe50 | stack - 0xe78 | stack - 0xe80 | w8
  char v457; // stack - 0x120 | stack - 0x418 | stack - 0x638 | stack - 0xe40 | w10 | w20 | w24 | w8 | w9
  undefined7 v458; // stack - 0xe3f
  unsigned long v459; // stack - 0xe38 | stack - 0xf58 | x0 | x5 | x8
  unsigned long v460; // stack - 0xe30
  char v461; // stack - 0xe28
  undefined7 v462; // stack - 0xe27
  unsigned long v463; // d2 | stack - 0xca0 | stack - 0xe20
  unsigned long v464; // q2 | stack - 0xc98 | stack - 0xe18
  long *v465; // stack - 0xe08 | stack - 0xfe8 | x20 | x21 | x23 | x8
  long v466; // stack - 0xe00 | x19 | x23 | x8 | x9
  unsigned int v467; // stack - 0xdf8 | w9
  undefined3 v468; // stack - 0xdf4
  char v469 [16]; // d0 | q0 | stack - 0xdf0
  unsigned long v470; // d1 | stack - 0xde0
  undefined7 v471; // stack - 0xdd8
  char v472; // stack - 0xdd1
  undefined7 v473; // stack - 0xdd0
  long v474; // q0 | stack - 0xdb8 | x28 | x8
  long v475; // stack - 0xdb0 | x10 | x20
  unsigned int v476; // stack - 0xda8 | w9
  undefined3 v477; // stack - 0xda4
  unsigned long v478; // d0 | stack - 0xda0
  unsigned long v479; // q0 | stack - 0xd98
  unsigned long v480; // d1 | stack - 0xd90
  undefined7 v481; // stack - 0xd88
  char v482; // stack - 0xd81
  undefined7 v483; // stack - 0xd80
  long v484; // d0 | stack - 0xd70 | x9
  undefined7 v485; // stack - 0xd5f
  undefined7 v486; // stack - 0xd57
  int v487; // stack - 0xd4f | w12
  unsigned int v488; // stack - 0xd4b | w8
  undefined7 v489; // stack - 0xd47
  undefined7 v490; // stack - 0x147 | stack - 0xd37 | stack - 0xd3f | stack - 0xeb7
  unsigned int v491; // stack - 0xd24
  unsigned int v492; // stack - 0xd20 | w8
  unsigned int v493; // stack - 0xd1c
  unsigned char *v494; // q0 | q1 | stack - 0x760 | stack - 0xd08 | x8
  unsigned char *v495; // d0 | d1 | d2 | stack - 0x7a0 | stack - 0xd00 | x10 | x11 | x19
  char v496 [8]; // q0 | q1 | q2 | ram 0x106fe7050 | stack - 0x330 | stack - 0xc0 | stack - 0xcf8 | stack - 0xf90 | w8
  unsigned long *v497; // q0 | q3 | stack - 0x140 | stack - 0x150 | stack - 0x1a8 | stack - 0x2a8 | stack - 0x3b0 | stack - 0x3e0 | stack - 0xce8 | stack - 0xe68 | stack - 0xe98 | stack - 0xf38 | stack - 0xf8 | x1 | x19 | x26 | x28
  char v498 [16]; // q0 | stack - 0x380 | stack - 0xcd8 | stack - 0xce0 | stack - 0xe60 | x8 | x9
  char v499 [16]; // q0 | q1 | stack - 0xcd0 | stack - 0xe50
  unsigned long v500; // d0 | d2 | stack - 0xca0 | stack - 0xe20
  unsigned long v501; // q0 | q2 | stack - 0xc98 | stack - 0xe18
  unsigned long v502; // d0 | stack - 0xc90
  unsigned long v503; // q0 | stack - 0xc88
  unsigned long v504; // stack - 0xc80 | x9
  unsigned short v505; // stack - 0xc78
  char v506; // stack - 0xbe8
  long *v507; // stack - 0xbe0 | stack - 0xf80 | x0 | x10 | x8
  unsigned int v508; // stack - 0xbd8 | w27
  long v509; // d0 | d1 | stack - 0x8a0 | stack - 0xe60 | stack - 0xe90
  long v510; // q0 | q1 | stack - 0x898 | stack - 0xe58 | stack - 0xe88
  long v511; // d0 | d1 | stack - 0x890 | stack - 0xe80
  long v512; // q0 | q1 | stack - 0x888 | stack - 0xe78
  unsigned int v513; // stack - 0x470 | stack - 0x637 | stack - 0x878 | w8
  undefined3 v514; // stack - 0x874
  char v515 [16]; // q0 | stack - 0x870
  unsigned long v516; // d1 | stack - 0x860
  unsigned long v517; // q1 | stack - 0x858
  unsigned int v518; // stack - 0x848 | stack - 0xd17 | w8
  undefined3 v519; // stack - 0x844
  char v520 [16]; // q0 | stack - 0x840 | stack - 0xd38
  unsigned long v521; // d1 | stack - 0x830
  unsigned long v522; // q1 | stack - 0x828
  int v523; // stack - 0x7e8 | stack - 0x818 | stack - 0xce7 | w13 | w14 | w15 | w16
  undefined3 v524; // stack - 0x7e4 | stack - 0x814
  long *v525; // d0 | stack - 0x810
  unsigned char *v526; // q0 | stack - 0x808
  unsigned char *v527; // d0 | d1 | stack - 0x7a0 | stack - 0x800 | stack - 0xd00
  long v528; // q0 | q1 | stack - 0x798 | stack - 0x7f8 | stack - 0xcf8
  long v529; // stack - 0x790 | stack - 0x7f0 | stack - 0xcf0 | x13 | x14 | x15 | x16
  int v530; // stack - 0x7e5 | stack - 0x7e8 | stack - 0x815 | stack - 0x818 | stack - 0xce7 | w13 | w14
  undefined3 v531; // stack - 0x7e4
  long v532; // d0 | d1 | d2 | stack - 0x7e0 | stack - 0xd40 | x15
  long v533; // q0 | q1 | q2 | stack - 0x7d8 | stack - 0xd38 | x16
  unsigned long v534; // d0 | d1 | stack - 0x7d0 | stack - 0xd30
  long v535; // q0 | q1 | stack - 0x7c8 | stack - 0xd28
  long v536; // d0 | d1 | stack - 0x7c0 | stack - 0xd20
  long v537; // q0 | q1 | stack - 0x7b8 | stack - 0xd18
  char v538 [16]; // d0 | d1 | q0 | q1 | stack - 0x7a8 | stack - 0x7b0 | stack - 0xd08 | stack - 0xd10
  unsigned char *v539; // d0 | d1 | stack - 0x7a0 | stack - 0xd00
  long v540; // q0 | q1 | stack - 0x798 | stack - 0xcf8
  long v541; // stack - 0x790 | stack - 0xcf0 | x13 | x14
  undefined7 v542; // stack - 0x77f
  undefined7 v543; // stack - 0x777
  char v544; // stack - 0x770
  undefined7 v545; // stack - 0x76f
  unsigned char v546; // stack - 0x768
  int v547; // stack - 0x767 | w13
  undefined3 v548; // stack - 0x763
  unsigned char *v549; // stack - 0x760 | x8
  unsigned int v550; // stack - 0x757 | stack - 0x78 | w8
  undefined3 v551; // stack - 0x753
  long *v552; // stack - 0x710 | x8
  unsigned long v553; // stack - 0x698 | x8
  char v554; // stack - 0x658 | stack - 0xf78 | w8
  undefined7 v555; // stack - 0x657
  unsigned long v556; // d1 | q0 | stack - 0x228 | stack - 0x500 | stack - 0x650 | stack - 0x868 | x19
  unsigned long v557; // d1 | stack - 0x588
  unsigned long v558; // q1 | stack - 0x580
  unsigned long v559; // stack - 0x578 | x8
  char v560; // stack - 0x538 | w28
  undefined7 v561; // stack - 0x537
  char v562; // stack - 0x530
  undefined7 v563; // stack - 0x52f
  long v564; // stack - 0x520 | x8
  long v565; // stack - 0x2d1 | stack - 0x518 | x19 | x8
  unsigned long v566; // d0 | stack - 0x150 | stack - 0x510 | stack - 0xef8 | x10 | x21
  unsigned long v567; // d0 | d1 | q1 | stack - 0x140 | stack - 0x228 | stack - 0x500 | stack - 0xee8 | x8
  long v568; // d0 | q0 | q1 | stack - 0x138 | stack - 0x4f8
  long v569; // d0 | q1 | stack - 0x4e0 | stack - 0xd38
  long v570; // d0 | q0 | stack - 0x4d8 | stack - 0xd30
  long v571; // d0 | d1 | q0 | stack - 0x4d0 | stack - 0xd28
  long v572; // d1 | q0 | q1 | stack - 0x4c8 | stack - 0xd20
  long v573; // d0 | q1 | stack - 0x4c0 | stack - 0xd18
  long v574; // d0 | stack - 0x4b0 | x28
  unsigned char v575; // stack - 0x4a8 | w19
  undefined7 v576; // stack - 0x4a7
  char v577; // stack - 0x4a0
  undefined7 v578; // stack - 0x49f
  char v579; // stack - 0x498
  int v580; // stack - 0x497 | w13
  undefined3 v581; // stack - 0x493
  long v582; // d0 | stack - 0x490 | w24
  long v583; // q0 | stack - 0x488
  long v584; // stack - 0x480 | x9
  unsigned long v585; // d1 | q0 | stack - 0x460 | stack - 0x650 | x8
  char v586 [16]; // q0 | q1 | stack - 0x458 | stack - 0x648 | x0 | x24 | x8 | x9
  long v587; // d0 | stack - 0x448 | x8 | x9
  unsigned long *v588; // d1 | q0 | stack - 0x320 | stack - 0x440 | x15 | x9
  long v589; // d0 | q1 | stack - 0x318 | stack - 0x438 | x9
  unsigned char v590; // stack - 0x430 | w9
  undefined7 v591; // stack - 0x42f
  char v592; // stack - 0x428
  undefined7 v593; // stack - 0x427
  char v594; // stack - 0x420
  int v595; // stack - 0x41f | w13
  undefined3 v596; // stack - 0x41b
  long v597; // d0 | q1 | q3 | stack - 0x418 | stack - 0xe40 | w8
  long v598; // q0 | stack - 0x410
  long v599; // d0 | stack - 0x408
  long v600; // q0 | stack - 0x400
  long v601; // d0 | stack - 0x3f8
  long v602; // q0 | stack - 0x3f0
  long v603; // d0 | stack - 0x3e8
  unsigned long *v604; // q0 | stack - 0x140 | stack - 0x150 | stack - 0x3e0 | x26 | x28
  unsigned long *v605; // stack - 0x3d8 | x20 | x9
  long v606; // d0 | q1 | stack - 0x3d0 | stack - 0x4e0 | stack - 0xd38 | stack - 0xe90
  long v607; // d0 | q0 | stack - 0x3c8 | stack - 0x4d8 | stack - 0xd30 | stack - 0xe88
  long v608; // d0 | d1 | q0 | stack - 0x3c0 | stack - 0x4d0 | stack - 0xd28 | stack - 0xe50 | stack - 0xe80
  long v609; // d1 | q0 | q1 | stack - 0x3b8 | stack - 0x4c8 | stack - 0xd20 | stack - 0xe48 | stack - 0xe78
  long *v610; // d0 | stack - 0x1068 | stack - 0x1a0 | stack - 0x2b0 | stack - 0x3a8 | stack - 0x540 | stack - 0xcc8 | stack - 0xf40 | x19 | x2 | x8 | x9
  unsigned char v611; // stack - 0x3a0 | w9
  undefined7 v612; // stack - 0x39f
  char v613; // stack - 0x398
  undefined7 v614; // stack - 0x397
  char v615; // stack - 0x390
  int v616; // stack - 0x38f | w13
  undefined3 v617; // stack - 0x38b
  char v618; // stack - 0x388
  undefined7 v619; // stack - 0x387
  unsigned char v620; // stack - 0x218 | stack - 0x370 | w10
  undefined7 v621; // stack - 0x217 | stack - 0x36f
  unsigned char v622; // stack - 0x368
  undefined7 v623; // stack - 0x367
  char v624; // stack - 0x360
  int v625; // stack - 0x35f | w14
  undefined3 v626; // stack - 0x35b
  unsigned long v627; // q0 | stack - 0x358
  int v628; // stack - 0x345 | stack - 0x348 | stack - 0xac | stack - 0xaf | stack - 0xce7 | w8 | w9
  undefined3 v629; // stack - 0x344
  char v630 [16]; // d0 | d1 | q0 | q1 | stack - 0x110 | stack - 0x118 | stack - 0x148 | stack - 0x340 | stack - 0xd00 | stack - 0xd08
  char v631 [16]; // q1 | stack - 0x138 | stack - 0x330 | stack - 0xc0
  char v632 [16]; // d0 | q0 | q1 | q3 | stack - 0x148 | stack - 0x150 | stack - 0x318 | stack - 0x320 | stack - 0x438 | stack - 0xd38 | stack - 0xd40 | x8 | x9
  unsigned long v633; // d0 | d1 | d3 | stack - 0x130 | stack - 0x300 | stack - 0xd20
  long v634; // d0 | q0 | q1 | q3 | stack - 0x128 | stack - 0x2f8 | stack - 0x418 | stack - 0xd18
  undefined7 v635; // stack - 0x2f0 | stack - 0x537
  char v636; // stack - 0x2e9 | stack - 0x530
  undefined7 v637; // stack - 0x2e8 | stack - 0x52f
  char v638; // stack - 0x2e1
  unsigned long v639; // d1 | stack - 0x2e0
  undefined7 v640; // stack - 0x2d8
  char v641; // stack - 0x2d1
  undefined7 v642; // stack - 0x2d0
  char (*v643)[16]; // stack - 0x2c0 | stack - 0xf68 | x26
  unsigned long v644; // stack - 0x2b8 | x20
  undefined7 v645; // stack - 0x2af
  char v646; // stack - 0x148 | stack - 0x2a8 | w8
  unsigned char v647; // stack - 0x140 | stack - 0x220 | stack - 0x2a0 | w10
  undefined7 v648; // stack - 0x13f | stack - 0x21f | stack - 0x29f
  unsigned char v649; // stack - 0x138 | stack - 0x218 | stack - 0x298
  undefined7 v650; // stack - 0x137 | stack - 0x217 | stack - 0x297
  unsigned char v651; // stack - 0x130 | stack - 0x210 | stack - 0x290
  int v652; // stack - 0x12f | stack - 0x20f | stack - 0x28f | w14
  unsigned int v653; // stack - 0x12b | stack - 0x208 | stack - 0x20b | stack - 0x288 | stack - 0x28b
  int v654; // stack - 0x124 | stack - 0x127 | stack - 0x207 | stack - 0x287 | stack - 0x3b0 | w11 | w9
  undefined3 v655; // stack - 0x123 | stack - 0x283
  char v656 [16]; // d1 | q0 | q1 | stack - 0x190 | stack - 0x280
  unsigned long v657; // d0 | stack - 0x180 | stack - 0x1f0 | stack - 0x270 | x8
  unsigned long v658; // d0 | q0 | stack - 0x178 | stack - 0x1e8 | stack - 0x268
  unsigned long v659; // d0 | d1 | q0 | stack - 0x170 | stack - 0x1e0 | stack - 0x260
  unsigned long v660; // d0 | q0 | q1 | stack - 0x168 | stack - 0x1d8 | stack - 0x258
  unsigned long v661; // d0 | q0 | stack - 0x160 | stack - 0x1d0 | stack - 0x250
  unsigned long v662; // q0 | stack - 0x158 | stack - 0x1c8 | stack - 0x248 | x8
  char v663; // stack - 0x1c0 | stack - 0x240 | w8 | w9
  unsigned long v664; // q0 | stack - 0x148 | stack - 0x228 | stack - 0x2a8 | stack - 0x500 | stack - 0x650 | x11 | x9
  unsigned char v665; // stack - 0x140 | stack - 0x220 | stack - 0x2a0 | stack - 0x768 | w11
  undefined7 v666; // stack - 0x13f | stack - 0x21f | stack - 0x29f
  undefined7 v667; // stack - 0x217 | stack - 0x297 | stack - 0x36f
  unsigned char v668; // stack - 0x130 | stack - 0x140 | stack - 0x210 | stack - 0x290 | stack - 0x368
  int v669; // stack - 0x12f | stack - 0x20f | stack - 0x28f | w15
  unsigned int v670; // stack - 0x12b | stack - 0x138 | stack - 0x20b | w9
  int v671; // stack - 0x207 | stack - 0x287 | stack - 0x2c8 | w8
  undefined3 v672; // stack - 0x123 | stack - 0x203 | stack - 0x283
  unsigned long v673; // d1 | stack - 0x130 | stack - 0x200 | stack - 0x280
  unsigned long v674; // q1 | stack - 0x128 | stack - 0x1f8 | stack - 0x278
  unsigned long v675; // d0 | stack - 0x110 | stack - 0x120 | stack - 0x180 | stack - 0x1f0 | stack - 0x270 | x8 | x9
  unsigned long v676; // d0 | q0 | stack - 0x108 | stack - 0x178 | stack - 0x1e8 | stack - 0x268
  unsigned long v677; // d0 | d1 | q0 | stack - 0x100 | stack - 0x170 | stack - 0x1e0 | stack - 0x260
  unsigned long v678; // d0 | q0 | q1 | stack - 0x168 | stack - 0x1d8 | stack - 0x258 | stack - 0xf8
  unsigned long v679; // d0 | q0 | stack - 0x160 | stack - 0x1d0 | stack - 0x250
  unsigned long v680; // q0 | stack - 0x158 | stack - 0x1c8 | stack - 0x248 | x8 | x9
  char v681; // stack - 0x1c0 | stack - 0x240 | w8 | w9
  unsigned char v682; // stack - 0x1bf | w8
  unsigned int v683; // stack - 0x1be | stack - 0x78 | w10 | w8
  unsigned short v684; // stack - 0x1ba | stack - 0x74 | w8 | w9
  long *v685; // d0 | d1 | stack - 0x1048 | stack - 0x1068 | stack - 0x1a0 | stack - 0x290 | stack - 0x2b0 | stack - 0x3a8 | stack - 0x540 | stack - 0xd30 | stack - 0xf40 | x13 | x19 | x2 | x8
  unsigned long v686; // q0 | q1 | stack - 0x198 | stack - 0x288
  char v687 [16]; // q0 | q1 | stack - 0x12b | stack - 0x190 | stack - 0x280 | stack - 0x28b | stack - 0x28f | stack - 0x290 | w14
  unsigned long v688; // d0 | stack - 0x180 | stack - 0x1f0 | stack - 0x270 | x8
  unsigned long v689; // d0 | q0 | stack - 0x178 | stack - 0x1e8 | stack - 0x268
  unsigned long v690; // d0 | d1 | q0 | stack - 0x170 | stack - 0x1e0 | stack - 0x260
  unsigned long v691; // d0 | q0 | q1 | stack - 0x168 | stack - 0x1d8 | stack - 0x258
  unsigned long v692; // stack - 0x160
  unsigned long v693; // stack - 0x158
  unsigned int v694; // stack - 0x14f | w8
  unsigned short v695; // stack - 0x14b
  char v696; // stack - 0x149 | w8
  unsigned char v697; // stack - 0x130 | stack - 0x140 | stack - 0x150 | stack - 0x210 | stack - 0x220 | stack - 0x2a0 | stack - 0xd30 | w10 | w8
  undefined7 v698; // stack - 0x13f | stack - 0x21f | stack - 0x29f
  unsigned char v699; // stack - 0x138 | stack - 0x208 | stack - 0x218 | stack - 0x298 | stack - 0xd28 | stack - 0xf78 | w8 | w9
  undefined7 v700; // stack - 0x137 | stack - 0x217 | stack - 0x297
  unsigned char v701; // stack - 0x120 | stack - 0x130 | stack - 0x210 | stack - 0x290 | stack - 0xd20
  int v702; // stack - 0x11f | stack - 0x12f | stack - 0x20f | stack - 0x28f | w12 | w14
  unsigned int v703; // stack - 0x128 | stack - 0x12b | stack - 0x288 | stack - 0x28b | w27 | w8
  int v704; // stack - 0x127 | stack - 0x207 | stack - 0x287 | stack - 0x3b0 | w11 | w13 | w17 | w9
  int v705; // stack - 0x11f
  undefined7 v706; // stack - 0x117
  char v707; // stack - 0x110 | w11
  undefined7 v708; // stack - 0x10f
  unsigned char v709; // stack - 0x108 | stack - 0xc0
  undefined7 v710; // stack - 0x107 | stack - 0xbf
  char v711; // stack - 0x100 | stack - 0xb8
  int v712; // stack - 0xff | w15
  unsigned int v713; // stack - 0xf8 | stack - 0xfb | w11
  unsigned long v714; // d0 | stack - 0x1d0 | stack - 0xf0
  unsigned long v715; // q0 | stack - 0x1c8 | stack - 0xe8 | x9
  unsigned long v716; // stack - 0xe0
  char v717 [16]; // d0 | q0 | stack - 0x340 | stack - 0xc8 | stack - 0xd0 | x20 | x25 | x8 | x9
  unsigned char v718; // stack - 0x108 | stack - 0xc0 | w12
  undefined7 v719; // stack - 0x107 | stack - 0xbf
  char v720; // stack - 0x100 | stack - 0xb8
  undefined7 v721; // stack - 0xb7
  int v722; // stack - 0xb0
  unsigned int v723; // stack - 0xac | w8
  unsigned long v724; // stack - 0xa8 | w9 | x10
  long v725; // d0 | stack - 0xa0 | x10
  char v726; // stack - 0x98 | w10
  undefined7 v727; // stack - 0x97
  char v728; // stack - 0x90
  undefined7 v729; // stack - 0x8f
  char v730; // stack - 0x88
  int v731; // stack - 0x87 | w14
  undefined3 v732; // stack - 0x83
  unsigned long v733; // stack - 0x80 | w10 | x11
  unsigned int v734; // stack - 0x1be | stack - 0x4e7 | stack - 0x637 | stack - 0x757 | stack - 0x78 | w10 | w8 | w9
  unsigned short v735; // stack - 0x1ba | stack - 0x74 | w8 | w9
  char v736; // stack - 0x72
  
  v433 = 0;
  v453 = '\x02';
  v457 = '\x02';
  v445 = '\x02';
  v461 = 0;
  v442 = 8;
  v443 = 0;
  v460 = 0;
  v441 = 0;
  v435 = 0;
  v321 = 0;
  v465 = (long *)0x8;
  v410 = (unsigned long *)(a5 * 0x20);
  v466 = 0;
  if (a5) { // branch-flip
    v432 = 0;
    *(unsigned long *)v428 = (unsigned long)&a4[a5 * 2];
    v377 = (unsigned long *)&a4[1][8];
    v387 = v410;
    v413 = 0;
    do {
      v380 = *v377;
      v459 = a5;
      if (v377[-1] < v413 || v380 < v377[-1]) {
        v433 = 1;
        *(unsigned __int128 *)v434 = *(char (*)[16])&v377[-3];
        v322 = 1;
        goto label_100942c14;
      }
      v432 += 1;
      v377 = &v377[4];
      v387 = &v387[-4];
      v413 = v380;
    } while (v387);
    v425 = (long *)CONCAT44(((unsigned int *)&v425)[1],a6);
    v413 = 0;
    v375 = (char (*)[16])((unsigned long)&v320 | 1);
    v376 = *a2;
    v382 = (long *)(v376 + 0x28);
    v378 = a4;
    do {
      v322 = 1;
      v377 = *(unsigned long **)*v378;
      v371 = *(unsigned long *)&(*v378)[8];
      *(unsigned __int128 *)v434 = *v378;
      v433 = 1;
      v453 = '\x02';
      v457 = '\x02';
      v432 = v413; // branch-flip
      if (v377) {
        __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan14resolve_anchorNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1t_ECs8hsSsqM5tuH_9delta_app(&v320,a1,a2,(long)v377 - 1,&v322);
        if (((unsigned int)v346 & 0xff) == 2) goto label_100942c1c;
        v431 = (char)(unsigned int)v346;
        *(unsigned __int128 *)v469 = *v375;
        v471 = SUB167(v375[1],8);
        v470 = SUB168(v375[1],0);
        v473 = (undefined7)((unsigned long)*(unsigned long *)&v375[1][0xf] >> 8);
        v472 = (char)*(unsigned long *)&v375[1][0xf];
        v468 = (undefined3)((unsigned int)((unsigned int *)&v346)[1] >> 8);
        v467 = CONCAT13(((char *)&v346)[4],SUB83(v346,1));
      }
      else {
        v431 = 2;
      }
      v324 = 0;
      v474 = 8;
      v475 = 0;
      __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan13visible_spansNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(&v320,a2,v377,v371);
      v379 = CONCAT71(SUB87(v320,1),(char)v320);
      if (v379 == -1) goto label_100942c4c;
      v387 = (unsigned long *)CONCAT71(v490,v367);
      if (CONCAT44(v365[1],v365[0])) { // branch-flip
        v405 = 0;
        v400 = CONCAT44(v365[1],v365[0]) * 0x38;
        v411 = (unsigned int *)((long)v387 + 0x31);
        v416 = 8;
        do {
          v374 = ((char *)v411)[-1];
          if (v374 == '\x02') break;
          v450 = *(unsigned long **)((long)v411 + -0x29);
          v320._1_7_ = (undefined7)((unsigned long)v450 >> 8);
          *(char *)&v320 = (char)v450;
          v490 = (undefined7)((unsigned long)*(unsigned long *)((long)v411 + -0x21) >> 8);
          v367 = (char)*(unsigned long *)((long)v411 + -0x21);
          v365[1] = (unsigned int)((unsigned long)*(unsigned long *)((long)v411 + -0x19) >> 0x20);
          v365[0] = (unsigned int)*(unsigned long *)((long)v411 + -0x19);
          v491 = (unsigned int)((unsigned long)*(unsigned long *)((long)v411 + -0x11) >> 0x20);
          v366 = (unsigned int)*(unsigned long *)((long)v411 + -0x11);
          v493 = (unsigned int)((unsigned long)*(unsigned long *)((long)v411 + -9) >> 0x20);
          v492 = (unsigned int)*(unsigned long *)((long)v411 + -9);
          v346._1_3_ = (undefined3)*v411;
          *(unsigned int *)&v346 = CONCAT31(SUB83(v346,1),v374);
          ((unsigned int *)&v346)[1] = *(unsigned int *)((long)v411 + 3);
          *(unsigned __int128 *)v451 = *(char (*)[16])((long)v411 + -0x21);
          *(unsigned __int128 *)v452 = *(char (*)[16])((long)v411 + -0x11);
          v453 = v374;
          __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span18resolve_span_innerNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1z_NCINvB2_12resolve_spanB1e_B1z_B1z_E0NCB2E_s_0NCB2E_s0_0ECs8hsSsqM5tuH_9delta_app(&v323,a1,a2,&v320,*(unsigned long *)((long)v411 + -0x31));
          v415 = v323;
          if (v323 == 0xffffffffffffffff) {
            v404 = v554;
            if (v379)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v387,v379 * 0x38,8);
            goto label_100942c4c;
          }
          v380 = v556;
          v20 = (void *)CONCAT71(v555,v554);
          if (v556 <= (unsigned long)(v324 - v405)) { // branch-flip
            if (v556) goto label_100942954;
          }
          else {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v324,v405,v556,8,0x38);
            v405 = v475;
            v416 = v474;
label_100942954:
            memcpy((void *)(v416 + v405 * 0x38),v20,v380 * 0x38);
          }
          v405 += v380;
          v475 = v405;
          if (v415)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v415 * 0x38,8);
          v411 = &v411[0xe];
          v400 -= 0x38;
        } while (v400);
        v368 = v405 == 0;
      }
      else {
        v368 = 1;
      }
      if (v379)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v387,v379 * 0x38,8);
      if (v368) {
        v380 = *(unsigned long *)v378[1];
        v373 = *(unsigned long *)&v378[1][8];
        if ((v373 <= v380) || (!*(unsigned int *)(v376 + 0x20))) {
label_100942b00:
          v408 = 2;
          v407 = 2;
          goto label_100942aec;
        }
        v369 = 0;
        v387 = NULL;
        v393 = (long *)(v376 + 0x28);
        do {
          v406 = &v393[2];
          v369 |= (unsigned int)*v393;
          v387 = (unsigned long *)(v393[1] + (long)v387);
          v393 = v406;
        } while (v406 != &v382[*(unsigned int *)(v376 + 0x20) * 2UL]);
        if (!((v369 | v377 < v387) & 1)) goto label_100942b00;
        __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan14resolve_anchorNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1t_ECs8hsSsqM5tuH_9delta_app(&v320,a1,a2,v377,&v322);
        if (((unsigned int)v346 & 0xff) == 2) goto label_100942c4c;
        v478 = *(unsigned long *)*v375;
        v479 = *(unsigned long *)&(*v375)[8];
        v480 = *(unsigned long *)v375[1];
        v481 = (undefined7)*(unsigned long *)&v375[1][8];
        v483 = (undefined7)((unsigned long)*(unsigned long *)&v375[1][0xf] >> 8);
        v482 = (char)*(unsigned long *)&v375[1][0xf];
        v477 = (undefined3)((unsigned int)((unsigned int *)&v346)[1] >> 8);
        v476 = CONCAT13(((char *)&v346)[4],SUB83(v346,1));
        v379 = v466;
        if (v466 == v321) goto label_10094270c;
      }
      else {
        v404 = *(char *)(v474 + 8);
        v371 = *(unsigned long *)(v474 + 9);
        v372 = *(unsigned long *)(v474 + 0x11);
        v417 = *(unsigned long *)(v474 + 0x19);
        v481 = (undefined7)*(unsigned long *)(v474 + 0x21);
        v483 = (undefined7)((unsigned long)*(unsigned long *)(v474 + 0x28) >> 8);
        v482 = (char)*(unsigned long *)(v474 + 0x28);
        v407 = *(char *)(v474 + 0x30);
        v477 = (undefined3)((unsigned int)*(unsigned int *)(v474 + 0x34) >> 8);
        v476._0_3_ = (undefined3)*(unsigned int *)(v474 + 0x31);
        ((char *)&v476)[3] = (char)*(unsigned int *)(v474 + 0x34);
        v380 = *(unsigned long *)v378[1];
        v373 = *(unsigned long *)&v378[1][8];
label_100942aec:
        v379 = v466;
        if (v466 == v321) {
label_10094270c:
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan11PlannedEditNtNtBT_5delta7DeltaIdEE8grow_oneBT_(&v321);
          v466 = v379;
        }
      }
      v393 = &v465[v466 * 0x14];
      *v393 = v324;
      v393[1] = v474;
      *(unsigned long *)((long)v393 + 0x31) = *(unsigned long *)v469;
      *(unsigned long *)((long)v393 + 0x39) = *(unsigned long *)&v469[8];
      *(unsigned long *)((long)v393 + 0x41) = v470;
      *(unsigned long *)((long)v393 + 0x49) = CONCAT17(v472,v471);
      *(unsigned long *)&v9[8] = v479;
      *(unsigned long *)v9 = v478;
      memcpy(&v10[8],&v481,7);
      *(unsigned long *)v10 = v480;
      v10[0xf] = v482;
      *(char (*)[16])((long)v393 + 0x61) = *(unsigned __int128 *)v9;
      v378 = &v378[2];
      v413 += 1;
      v393[2] = v475;
      v393[3] = -1;
      *(char *)&v393[6] = v412;
      v393[10] = CONCAT71(v473,v472);
      *(char *)&v393[0xb] = v431;
      ((unsigned int *)v393)[0x17] = CONCAT31(v468,((char *)&v467)[3]);
      *(unsigned int *)((long)v393 + 0x59) = v467;
      *(char *)&v393[0xc] = v404;
      v393[0x10] = CONCAT71(v483,v482);
      *(char (*)[16])((long)v393 + 0x71) = *(unsigned __int128 *)v10;
      *(char *)&v393[0x11] = v407;
      ((unsigned int *)v393)[0x23] = CONCAT31(v477,((char *)&v476)[3]);
      *(unsigned int *)((long)v393 + 0x89) = v476;
      v393[0x12] = v380;
      v393[0x13] = v373;
      v466 += 1;
    } while (v378 != &a4[a5 * 2]);
  }
  else {
    v376 = 0;
    v322 = 0;
  }
  if (!(a6 & 1)) {
    v378 = a4;
    do {
      if (!v410) goto label_100942d48;
      v375 = &v378[1];
      v403 = &v378[1];
      v378 = &v378[2];
      v410 = &v410[-4];
    } while (*(unsigned long *)&(*v403)[8] <= *(unsigned long *)*v375);
    *(unsigned __int128 *)v10 = *a3;
    *(unsigned __int128 *)v38 = a3[1];
    v556 = SUB168(*(unsigned __int128 *)v10,8);
    v555 = SUB167(*(unsigned __int128 *)v10,1);
    v554 = SUB161(*(unsigned __int128 *)v10,0);
    v340 &= 0xffffffffffffff00;
    v323 = 0;
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17fragment_ids_fromCs8hsSsqM5tuH_9delta_app(&v320,a1,&v323);
    if (CONCAT71(SUB87(v320,1),(char)v320) != -1) { // branch-flip
      if (!v366) goto label_100942d38;
      v382 = *(long **)&(&v361)[v366 * 0x48UL];
      if ((*v382 != 1) || (v380 = (&v362)[v366 * 9UL], *(unsigned int *)&v382[0xe3] <= v380)) goto label_100942d38;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtB7_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1N_5delta7DeltaIdENtB5_11BTreeNodeIdEINtB16_18CowBTreeMapSummaryB1I_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v320);
      v362 = v382[v380 * 7 + 0xe6];
      v376 = v382[v380 * 7 + 0xe9];
      v485 = (undefined7)((unsigned long)v382[v380 * 7 + 0xe7] >> 8);
      v361 = v382[v380 * 7 + 0xe7];
      v486 = (undefined7)((unsigned long)v382[v380 * 7 + 0xe8] >> 8);
      v364 = (char)v382[v380 * 7 + 0xe8];
      v488._0_3_ = (undefined3)((unsigned long)v376 >> 0x28);
      v487 = (unsigned long)v376 >> 8;
      v363 = (char)v376;
      v484 = v382[v380 * 7 + 0xe5];
      v488 = CONCAT13(*(unsigned char *)&v382[v380 * 7 + 0xea],(undefined3)v488);
      *(unsigned __int128 *)v9 = *a3;
      v371 = *(unsigned long *)&a3[1][8];
      v543 = SUB167(*(unsigned __int128 *)v9,9);
      v355 = SUB161(*(unsigned __int128 *)v9,8);
      v542 = SUB167(*(unsigned __int128 *)v9,1);
      v332 = SUB161(*(unsigned __int128 *)v9,0);
      v545 = (undefined7)((unsigned long)*(unsigned long *)a3[1] >> 8);
      v544 = (char)*(unsigned long *)a3[1];
      v548 = (undefined3)((unsigned long)v371 >> 0x28);
      v547 = (unsigned long)v371 >> 8;
      v546 = (unsigned char)v371;
      if (!(*(unsigned char *)&v382[v380 * 7 + 0xea] & 1)) {
label_100942cec:
        if ((v362 == CONCAT71(v542,v332)) && (v361 == v355)) {
          if (v361 & 1) { // branch-flip
            if (CONCAT17(v363,v486) == CONCAT17(v546,v545) && CONCAT17(v364,v485) == CONCAT17(v544,v543)) {
label_100942c14:
              v404 = '\a';
              goto label_100942c1c;
            }
          }
          else if ((CONCAT17(v364,v485) == CONCAT17(v544,v543) && CONCAT17(v363,v486) == CONCAT17(v546,v545)) && v487 == v547) goto label_100942c14;
        }
      }
    }
    else {
      if (v492) {
        v382 = *(long **)&(&v363)[v492 * 0x40UL];
        if ((*v382 == 1) && (v380 = *(unsigned long *)&(&v364)[v492 * 0x40UL], v380 < *(unsigned int *)&v382[0xc3])) {
          v484 = v382[v380 * 6 + 0xc4];
          v362 = v382[v380 * 6 + 0xc5];
          *(unsigned __int128 *)v9 = *(char (*)[16])&v382[v380 * 6 + 0xc6];
          v486 = SUB167(*(unsigned __int128 *)v9,9);
          v364 = SUB161(*(unsigned __int128 *)v9,8);
          v485 = SUB167(*(unsigned __int128 *)v9,1);
          v361 = SUB161(*(unsigned __int128 *)v9,0);
          *(unsigned __int128 *)v9 = *(char (*)[16])&v382[v380 * 6 + 200];
          v489 = SUB167(*(unsigned __int128 *)v9,9);
          v488 = SUB164(*(unsigned __int128 *)v9,5);
          v487 = SUB164(*(unsigned __int128 *)v9,1);
          v363 = SUB161(*(unsigned __int128 *)v9,0);
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionB13_ENtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v367);
          if (((char *)&v488)[3] != '\x02') {
            *(unsigned __int128 *)v9 = *a3;
            v371 = *(unsigned long *)&a3[1][8];
            v543 = SUB167(*(unsigned __int128 *)v9,9);
            v355 = SUB161(*(unsigned __int128 *)v9,8);
            v542 = SUB167(*(unsigned __int128 *)v9,1);
            v332 = SUB161(*(unsigned __int128 *)v9,0);
            v545 = (undefined7)((unsigned long)*(unsigned long *)a3[1] >> 8);
            v544 = (char)*(unsigned long *)a3[1];
            v548 = (undefined3)((unsigned long)v371 >> 0x28);
            v547 = (unsigned long)v371 >> 8;
            v546 = (unsigned char)v371;
            if (!(v488 & 0x1000000)) goto label_100942cec;
          }
          goto label_100942d44;
        }
      }
label_100942d38:
      v488 = CONCAT13(2,(undefined3)v488);
    }
label_100942d44:
    v376 = v466;
  }
label_100942d48:
  if (v376) { // branch-flip
    ((unsigned int *)&v425)[1] = (unsigned int)((unsigned long)v425 >> 0x20);
    v425 = (long *)CONCAT44(((unsigned int *)&v425)[1],a6);
    v393 = &v465[v376 * 0x14];
    v410 = &v323;
    v404 = '\x02';
    v380 = 0;
    v382 = v465;
    v377 = a1;
    do {
      v373 = v380;
      if (v373 == a5) goto label_100945aa8;
      v433 = 1;
      *(unsigned __int128 *)v434 = a4[v373 * 2];
      *(unsigned long *)&v451[8] = v510;
      *(unsigned long *)v451 = v509;
      *(unsigned long *)&v452[8] = v512;
      *(unsigned long *)v452 = v511;
      v453 = '\x02';
      v457 = *(char *)&v382[0xb];
      v387 = v377;
      if (v457 != '\x02') {
        v387 = (unsigned long *)v382[6];
        v509 = v382[7];
        v510 = v382[8];
        v511 = v382[9];
        v512 = v382[10];
      }
      *(unsigned long *)&v456[8] = v512;
      *(unsigned long *)v456 = v511;
      *(unsigned long *)&v11[8] = v510;
      *(unsigned long *)v11 = v509;
      v450 = v377;
      v455 = v387;
      if ((v457 != '\x02') && (*(char *)&v382[0x11] != '\x02')) {
        v323 = v382[6];
        v556 = v382[8];
        v555 = (undefined7)((unsigned long)v382[7] >> 8);
        v554 = v382[7];
        *(unsigned __int128 *)v38 = *(char (*)[16])&v382[9];
        v340._0_5_ = CONCAT41(*(unsigned int *)((long)v382 + 0x59),v457);
        v340 = CONCAT44(((unsigned int *)v382)[0x17],(unsigned int)v340);
        *(unsigned __int128 *)v9 = *(char (*)[16])&v382[0xc];
        *(unsigned __int128 *)v10 = *(char (*)[16])&v382[0xe];
        v490 = SUB167(*(unsigned __int128 *)v9,9);
        v367 = SUB161(*(unsigned __int128 *)v9,8);
        v320._1_7_ = SUB167(*(unsigned __int128 *)v9,1);
        *(char *)&v320 = SUB161(*(unsigned __int128 *)v9,0);
        v491 = SUB164(*(unsigned __int128 *)v10,0xc);
        v366 = SUB164(*(unsigned __int128 *)v10,8);
        v365[1] = SUB164(*(unsigned __int128 *)v10,4);
        v365[0] = SUB164(*(unsigned __int128 *)v10,0);
        v493 = (unsigned int)((unsigned long)v382[0x10] >> 0x20);
        v492 = v382[0x10];
        v346._1_3_ = (undefined3)*(unsigned int *)((long)v382 + 0x89);
        *(unsigned int *)&v346 = CONCAT31(SUB83(v346,1),*(char *)&v382[0x11]);
        ((unsigned int *)&v346)[1] = ((unsigned int *)v382)[0x23];
        if (!((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(a1,&v323,&v320) ^ 0xffffffff) & 0xff)) {
          v412 = *(char *)&v382[0xb];
          goto label_100942e8c;
        }
label_100943060:
        v322 = 1;
        v432 = v373;
        goto label_100943068;
      }
label_100942e8c:
      if (v412 != '\x02') { // branch-flip
        v380 = v382[6];
        v376 = v382[10];
        v542 = (undefined7)((unsigned long)v382[7] >> 8);
        v332 = v382[7];
        v543 = (undefined7)((unsigned long)v382[8] >> 8);
        v355 = v382[8];
        v545 = (undefined7)((unsigned long)v382[9] >> 8);
        v544 = (char)v382[9];
        v548 = (undefined3)((unsigned long)v376 >> 0x28);
        v547 = (unsigned long)v376 >> 8;
        v546 = v376;
        v19._0_3_ = SUB43(*(unsigned int *)((long)v382 + 0x59),0);
        *(unsigned int *)&v19[3] = ((unsigned int *)v382)[0x17];
        if (v404 != '\x02') {
          *(unsigned long *)&v38[8] = v517;
          *(unsigned long *)v38 = v516;
          v555 = SUB167(*(unsigned __int128 *)v515,1);
          v554 = SUB161(*(unsigned __int128 *)v515,0);
          v556 = *(unsigned long *)&v515[8];
          v340._0_5_ = CONCAT41(v513,v404);
          v340 = CONCAT44(CONCAT31(v514,((char *)&v513)[3]),(unsigned int)v340);
          v320._1_7_ = (undefined7)(v380 >> 8);
          *(char *)&v320 = (char)v380;
          v490 = (undefined7)((unsigned long)v382[7] >> 8);
          v367 = v382[7];
          v365[1] = (unsigned int)((unsigned long)v382[8] >> 0x20);
          v365[0] = (unsigned int)v382[8];
          *(unsigned __int128 *)v9 = *(char (*)[16])&v382[9];
          v493 = SUB164(*(unsigned __int128 *)v9,0xc);
          v492 = SUB164(*(unsigned __int128 *)v9,8);
          v491 = SUB164(*(unsigned __int128 *)v9,4);
          v366 = SUB164(*(unsigned __int128 *)v9,0);
          v346._1_3_ = (undefined3)*(unsigned int *)((long)v382 + 0x59);
          *(unsigned int *)&v346 = CONCAT31(SUB83(v346,1),v412);
          ((unsigned int *)&v346)[1] = ((unsigned int *)v382)[0x17];
          v323 = v413;
          v369 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(a1,&v323,&v320);
          if (((v369 & 0xff) == 0xfe) || ('\x01' <= (char)v369)) goto label_100943060;
        }
        memcpy(&v17[1],&v542,7);
        v17[0] = v332;
        v17[8] = v355;
        memcpy(&v17[9],&v543,7);
        v371 = CONCAT71(v545,v544);
        v372 = CONCAT35(v548,CONCAT41(v547,v546));
        v514 = SUB163(*(unsigned __int128 *)v19,4);
        v376 = v382[2];
      }
      else {
        if (v404 != '\x02') goto label_100943060;
        v376 = v382[2];
      }
      if (v376) {
        v376 *= 0x38;
        v414 = (char *)(v382[1] + 0x30);
        do {
          v377 = *(unsigned long **)&v414[-0x28];
          v412 = *v414;
          *(unsigned __int128 *)v11 = *(char (*)[16])&v414[-0x20];
          *(unsigned __int128 *)v456 = *(char (*)[16])&v414[-0x10];
          v455 = v377;
          v457 = v412;
          if (v404 != '\x02') {
            *(unsigned long *)&v38[8] = v517;
            *(unsigned long *)v38 = v516;
            v555 = SUB167(*(unsigned __int128 *)v515,1);
            v554 = SUB161(*(unsigned __int128 *)v515,0);
            v556 = *(unsigned long *)&v515[8];
            v340._0_5_ = CONCAT41(v513,v404);
            v340 = CONCAT44(CONCAT31(v514,((char *)&v513)[3]),(unsigned int)v340);
            v380 = *(unsigned long *)&v414[-0x28];
            v320._1_7_ = (undefined7)(v380 >> 8);
            *(char *)&v320 = (char)v380;
            v490 = (undefined7)((unsigned long)*(unsigned long *)&v414[-0x20] >> 8);
            v367 = (char)*(unsigned long *)&v414[-0x20];
            v365[1] = (unsigned int)((unsigned long)*(unsigned long *)&v414[-0x18] >> 0x20);
            v365[0] = (unsigned int)*(unsigned long *)&v414[-0x18];
            v491 = (unsigned int)((unsigned long)*(unsigned long *)&v414[-0x10] >> 0x20);
            v366 = (unsigned int)*(unsigned long *)&v414[-0x10];
            *(unsigned __int128 *)v9 = *(char (*)[16])&v414[-8];
            ((unsigned int *)&v346)[1] = SUB164(*(unsigned __int128 *)v9,0xc);
            *(unsigned int *)&v346 = SUB164(*(unsigned __int128 *)v9,8);
            v493 = SUB164(*(unsigned __int128 *)v9,4);
            v492 = SUB164(*(unsigned __int128 *)v9,0);
            v323 = v413;
            if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(a1,&v323,&v320) ^ 0xffffffff) & 0xff) goto label_100943060;
            v377 = *(unsigned long **)&v414[-0x28];
            v412 = *v414;
          }
          v413 = (long)v377 + *(long *)&v414[-0x30] + -1;
          *(unsigned __int128 *)v515 = *(char (*)[16])&v414[-0x20];
          v516 = *(unsigned long *)&v414[-0x10];
          v517 = *(unsigned long *)&v414[-8];
          v514 = (undefined3)((unsigned int)*(unsigned int *)&v414[4] >> 8);
          v513._0_3_ = (undefined3)*(unsigned int *)&v414[1];
          ((char *)&v513)[3] = (char)*(unsigned int *)&v414[4];
          v414 = &v414[0x38];
          v376 -= 0x38;
        } while (v376);
      }
      v382 = &v382[0x14];
      v380 = v373 + 1;
      v377 = v387;
    } while (v382 != v393);
    v322 = 1;
  }
  else {
    v376 = 0;
  }
  v465 = v382;
  if (a6) {
    v413 = 0;
    v406 = &v382[v376 * 0x14];
    *(unsigned int *)v428 = 2;
    while( true ) {
      v380 = v413;
      if (v413 <= a5)
        v380 = a5;
      v378 = &a4[v413 * 2];
      v393 = &v382[-0x11];
      do {
        v373 = v413;
        v382 = v393;
        if (&v382[0x11] == v406) {
          v376 = v466;
          v382 = v465;
          goto label_1009437a0;
        }
        v322 = 1;
        v432 = v373;
        if (v380 == v373) goto label_100945a84;
        v433 = 1;
        v375 = &v378[2];
        *(unsigned __int128 *)v434 = *v378;
        v457 = *(char *)&v382[0x1c];
        if (v457 != '\x02') {
          v410 = (unsigned long *)v382[0x17];
          v320._1_7_ = (undefined7)((unsigned long)v382[0x18] >> 8);
          *(char *)&v320 = (char)v382[0x18];
          v490 = (undefined7)((unsigned long)v382[0x19] >> 8);
          v367 = v382[0x19];
          v365[1] = (unsigned int)((unsigned long)v382[0x1a] >> 0x20);
          v365[0] = (unsigned int)v382[0x1a];
          v491 = (unsigned int)((unsigned long)v382[0x1b] >> 0x20);
          v366 = v382[0x1b];
        }
        memcpy(&v11[1],(char *)&v320 + 1,7);
        v11[0] = (char)v320;
        v11[8] = v367;
        memcpy(&v11[9],&v490,7);
        *(unsigned int *)&v456[4] = v365[1];
        *(unsigned int *)v456 = v365[0];
        *(unsigned int *)&v456[0xc] = v491;
        *(unsigned int *)&v456[8] = v366;
        v381 = v382[0x23];
        v393 = &v382[0x14];
        v413 = v373 + 1;
        v373 = v382[0x24] - v381;
        v378 = v375;
        v455 = v410;
      } while ((unsigned long)v382[0x24] < v381 || !v373);
      v325 = *(unsigned long *)*a3;
      v567 = ((unsigned long *)*a3)[1];
      v568 = *(long *)a3[1];
      v380 = *(unsigned long *)&a3[1][8];
      v700 = (undefined7)((unsigned long)v568 >> 8);
      v699 = v568;
      v703._0_3_ = (undefined3)(v380 >> 0x28);
      v702 = v380 >> 8;
      v701 = v380;
      v357 = (undefined7)(v325 >> 8);
      v360 = v325;
      v698 = (undefined7)(v567 >> 8);
      v697 = v567;
      v703 = (unsigned int)(undefined3)v703;
      v696 = (char)(v381 >> 0x38);
      v695 = (unsigned short)(v381 >> 0x28);
      v694 = (unsigned int)(v381 >> 8);
      v334 = v381;
      v645 = (undefined7)((unsigned long)a2 >> 8);
      v327 = (char)a2;
      v358 = (undefined7)((unsigned long)a1 >> 8);
      v646 = (char)a1;
      v648 = (undefined7)((unsigned long)&v382[0x17] >> 8);
      v647 = (unsigned char)&v382[0x17];
      v650 = (undefined7)((unsigned long)&v382[0x1d] >> 8);
      v649 = (unsigned char)&v382[0x1d];
      v29[8] = 0;
      *(unsigned long *)v29 = v380;
      *(unsigned int *)&v29[9] = v704;
      memcpy(&v29[0xd],&v353,3);
      *(unsigned long *)&v329[8] = (unsigned long)&v326;
      *(unsigned long *)v329 = (unsigned long)&v325;
      v621 = (undefined7)((unsigned long)&v327 >> 8);
      v620 = (unsigned char)&v327;
      v380 = v381 + v373;
      v330 = a2;
      v566 = v381;
      v326 = a1;
      v610 = a2;
      if (CARRY8(v381,v373)) {
label_1009436a4:
        v376 = *v393;
      }
      else {
        *(unsigned long *)&v25[8] = a1;
        *(unsigned long *)v25 = 0x8000000000000000;
        v333 = NULL;
        *(unsigned __int128 *)v717 = ZEXT816(8);
        v685 = a2;
        if (v380 <= v381) { // branch-flip
          v376 = 0;
          v380 = 0;
          v409 = NULL;
          v401 = 8;
        }
        else {
          do {
            v328 = v380 - v381;
            v320._1_7_ = (undefined7)(v381 >> 8);
            memcpy(&v37,(char *)&v320 + 1,7);
            *(char *)&v320 = (char)v381;
            v404 = v320;
            v365[1] = (unsigned int)(v567 >> 0x20);
            v365[0] = (unsigned int)v567;
            v490 = (undefined7)(v325 >> 8);
            v367 = v325;
            v493 = SUB164(*(unsigned __int128 *)v29,4);
            v492 = SUB164(*(unsigned __int128 *)v29,0);
            v491 = (unsigned int)((unsigned long)v568 >> 0x20);
            v366 = v568;
            v346._1_3_ = SUB163(*(unsigned __int128 *)v29,9);
            *(unsigned int *)&v346 = (unsigned int)SUB83(v346,1) << 8;
            ((unsigned int *)&v346)[1] = *(unsigned int *)&v29[0xc];
            *(unsigned __int128 *)v9 = __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span17receiver_coverageNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a1,&v320,&v328);
            if (SUB168(*(unsigned __int128 *)v9,0) & 1) goto label_100943618;
            v412 = '\0';
            if (!(SUB168(*(unsigned __int128 *)v9,8) & 1)) {
label_100943324:
              if (*(unsigned long *)&v717[8]) { // branch-flip
                v376 = *(unsigned long *)v717 + *(unsigned long *)&v717[8] * 0x38;
                if (CARRY8(*(unsigned long *)(v376 + -0x38),*(unsigned long *)(v376 + -0x30))) goto label_1009433e8;
                v585 = *(long *)(v376 + -0x20);
                *(unsigned __int128 *)v586 = *(char (*)[16])(v376 + -0x18);
                v587 = *(long *)(v376 + -8);
                v365[1] = (unsigned int)(v567 >> 0x20);
                v365[0] = (unsigned int)v567;
                v490 = (undefined7)(v325 >> 8);
                v367 = v325;
                *(unsigned long *)&v19[8] = *(unsigned long *)(v376 + -0x28);
                *(unsigned long *)v19 = *(unsigned long *)(v376 + -0x38) + *(unsigned long *)(v376 + -0x30);
                v331 = v328;
                v493 = SUB164(*(unsigned __int128 *)v29,4);
                v492 = SUB164(*(unsigned __int128 *)v29,0);
                v491 = (unsigned int)((unsigned long)v568 >> 0x20);
                v366 = v568;
                v346._1_3_ = SUB163(*(unsigned __int128 *)v29,9);
                *(unsigned int *)&v346 = (unsigned int)SUB83(v346,1) << 8;
                ((unsigned int *)&v346)[1] = *(unsigned int *)&v29[0xc];
                *(char *)&v320 = v404;
                memcpy((char *)&v320 + 1,&v37,7);
                __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span15resolve_missingNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1w_NCINvB2_18resolve_span_innerB1b_B1w_B1w_NCINvB2_21resolve_span_filteredB1b_B1w_B1w_NCINvNtB4_9edit_plan12execute_editB1b_B1w_B1w_Es2_0NCB3W_s3_0NCB3W_s4_0Es_0NCB3f_s0_0NCB3f_s1_0E0B3d_B57_B5h_ECs8hsSsqM5tuH_9delta_app(&v323,a1,a2,v25,&v320,&v331,v19,v329,&v326,a2,&v326,&v330);
                if ((char)v340 != '\x02') {
                  v373 = CONCAT71(v555,v554);
                  v667 = SUB167(*(unsigned __int128 *)v38,9);
                  v352 = SUB161(*(unsigned __int128 *)v38,8);
                  v666 = SUB167(*(unsigned __int128 *)v38,1);
                  v665 = SUB161(*(unsigned __int128 *)v38,0);
                  v736 = (char)(v340 >> 0x38);
                  v735 = (unsigned short)(v340 >> 0x28);
                  goto label_100943500;
                }
              }
              else {
label_1009433e8:
                v587 = CONCAT71(SUB87(v587,1),2);
                v331 = v328;
              }
              memcpy(&v38[8],&v29,0x10);
              *(unsigned long *)v38 = v568;
              v556 = v567;
              v555 = (undefined7)(v325 >> 8);
              v554 = v325;
              *(int *)&v340 = *(unsigned int *)&v29[9] << 8;
              v340 = CONCAT44(*(unsigned int *)&v29[0xc],(int)v340);
              *(unsigned int *)&v346 = CONCAT31(SUB83(v346,1),2);
              v323 = v381;
              __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span15resolve_missingNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1w_NCINvB2_18resolve_span_innerB1b_B1w_B1w_NCINvB2_21resolve_span_filteredB1b_B1w_B1w_NCINvNtB4_9edit_plan12execute_editB1b_B1w_B1w_Es2_0NCB3W_s3_0NCB3W_s4_0Es_0NCB3f_s0_0NCB3f_s1_0E0B3d_B57_B5h_ECs8hsSsqM5tuH_9delta_app(&v332,a1,a2,v25,&v323,&v328,&v320,v329,&v326,a2,&v326,&v330);
              if (v335 != '\x02') {
                v373 = v332;
                v402 = v542;
                v359 = CONCAT71(v543,v355);
                v18[8] = v544;
                *(unsigned long *)v18 = v359;
                memcpy(&v18[9],&v545,7);
                v664 = SUB168(*(unsigned __int128 *)v18,8);
                v667 = (undefined7)((unsigned long)v549 >> 8);
                v352 = (unsigned char)v549;
                v666 = (undefined7)(CONCAT35(v548,CONCAT41(v547,v546)) >> 8);
                v665 = v546;
                v736 = (char)((undefined3)v551 >> 0x10);
                v735 = (unsigned short)v551;
                v734 = v550;
                v376 = v328;
                v412 = v335;
                if (v328) goto label_100943504;
              }
label_100943618:
              if (v333)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v717,(long)v333 * 0x38,8);
              if ((0 <= (long)*(unsigned long *)v25) && (*(unsigned long *)v25))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v25[8],*(unsigned long *)v25 << 4,8);
              v376 = *v393;
              goto label_100943674;
            }
            v365[1] = (unsigned int)(v567 >> 0x20);
            v365[0] = (unsigned int)v567;
            v490 = (undefined7)(v325 >> 8);
            v367 = v325;
            v493 = SUB164(*(unsigned __int128 *)v29,4);
            v492 = SUB164(*(unsigned __int128 *)v29,0);
            v491 = (unsigned int)((unsigned long)v568 >> 0x20);
            v366 = v568;
            v346._1_3_ = SUB163(*(unsigned __int128 *)v29,9);
            ((unsigned int *)&v346)[1] = *(unsigned int *)&v29[0xc];
            *(unsigned int *)&v346 = (unsigned int)SUB83(v346,1) << 8;
            v348 = &v328;
            *(char *)&v320 = v404;
            memcpy((char *)&v320 + 1,&v37,7);
            *(unsigned __int128 *)v9 = __RNCINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index10alias_span21resolve_span_filteredNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1E_NCINvNtB6_9edit_plan12execute_editB1j_B1E_B1E_Es2_0NCB2J_s3_0NCB2J_s4_0Es_0Cs8hsSsqM5tuH_9delta_app(v329,&v320,&v328);
            if (SUB168(*(unsigned __int128 *)v9,0) & 1) goto label_100943618;
            if (!(SUB168(*(unsigned __int128 *)v9,8) & 1)) goto label_100943324;
            v667 = SUB167(*(unsigned __int128 *)v29,1);
            v352 = SUB161(*(unsigned __int128 *)v29,0);
            v666 = (undefined7)((unsigned long)v568 >> 8);
            v665 = v568;
            v736 = SUB161(*(unsigned __int128 *)v29,0xf);
            v735 = SUB162(*(unsigned __int128 *)v29,0xd);
label_100943500:
            v402 = v373 >> 8;
            v373 &= 0xff;
            if (!v376) goto label_100943618;
label_100943504:
            v371 = *(unsigned long *)&v717[8];
            if ((long *)*(unsigned long *)&v717[8] == v333)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v333);
            v409 = v333;
            v401 = (unsigned char)*(unsigned long *)v717;
            v388 = (long *)(*(unsigned long *)v717 + v371 * 0x38);
            *v388 = v376;
            v388[1] = v373 | v402 << 8;
            v388[2] = v359;
            v388[3] = v664;
            memcpy(&v26[1],&v666,7);
            v26[0] = v665;
            v26[8] = v352;
            memcpy(&v26[9],&v667,7);
            *(char (*)[16])&v388[4] = *(unsigned __int128 *)v26;
            *(char *)&v388[6] = v412;
            *(unsigned int *)((long)v388 + 0x31) = v734;
            ((unsigned int *)v388)[0xd] = CONCAT13(v736,CONCAT21(v735,((char *)&v734)[3]));
            v376 = v371 + 1;
            *(unsigned long *)&v717[8] = v376;
            v381 = v328 + v381;
          } while (v381 < v380);
          v373 = (unsigned long)*(unsigned long *)v717 >> 0x28;
          v380 = (unsigned long)*(unsigned long *)v717 >> 8;
          if ((0 <= (long)*(unsigned long *)v25) && (*(unsigned long *)v25))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v25[8],*(unsigned long *)v25 << 4,8);
          if (v409 == (long *)0xffffffffffffffff) goto label_1009436a4;
          v380 = v380 & 0xffffffff | v373 << 0x20;
        }
        v380 = (unsigned long)v401 | v380 << 8;
        v323 = v382[0x17];
        v556 = v382[0x19];
        *(unsigned __int128 *)v38 = *(char (*)[16])&v382[0x1a];
        v340 = v382[0x1c];
        v555 = (undefined7)((unsigned long)v382[0x18] >> 8);
        v554 = v382[0x18];
        *(unsigned __int128 *)v9 = *(char (*)[16])&v382[0x1d];
        *(unsigned __int128 *)v10 = *(char (*)[16])&v382[0x1f];
        *(unsigned __int128 *)v17 = *(char (*)[16])&v382[0x21];
        v491 = SUB164(*(unsigned __int128 *)v10,0xc);
        v366 = SUB164(*(unsigned __int128 *)v10,8);
        v365[1] = SUB164(*(unsigned __int128 *)v10,4);
        v365[0] = SUB164(*(unsigned __int128 *)v10,0);
        ((unsigned int *)&v346)[1] = SUB164(*(unsigned __int128 *)v17,0xc);
        *(unsigned int *)&v346 = SUB164(*(unsigned __int128 *)v17,8);
        v493 = SUB164(*(unsigned __int128 *)v17,4);
        v492 = SUB164(*(unsigned __int128 *)v17,0);
        v490 = SUB167(*(unsigned __int128 *)v9,9);
        v367 = SUB161(*(unsigned __int128 *)v9,8);
        v320._1_7_ = SUB167(*(unsigned __int128 *)v9,1);
        *(char *)&v320 = SUB161(*(unsigned __int128 *)v9,0);
        if (!__RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan14reusable_spansNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1t_ECs8hsSsqM5tuH_9delta_app(a1,a2,v380,v376,&v323,&v320)) {
label_10094367c:
          if (v409)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v380,(long)v409 * 0x38,8);
          goto label_1009436a4;
        }
        if (*(unsigned int *)v428 != 2) {
          v365[1] = SUB164(*(unsigned __int128 *)v520,0xc);
          v365[0] = SUB164(*(unsigned __int128 *)v520,8);
          v490 = SUB167(*(unsigned __int128 *)v520,1);
          v367 = SUB161(*(unsigned __int128 *)v520,0);
          v493 = (unsigned int)((unsigned long)v522 >> 0x20);
          v492 = v522;
          v491 = (unsigned int)((unsigned long)v521 >> 0x20);
          v366 = v521;
          ((char *)&v346)[4] = (char)((unsigned int)v518 >> 0x18);
          v346._1_3_ = (undefined3)v518;
          ((unsigned int *)&v346)[1] = CONCAT31(v519,((char *)&v346)[4]);
          v320._1_7_ = (undefined7)((unsigned long)v427 >> 8);
          *(char *)&v320 = (char)v427;
          *(unsigned int *)&v346 = CONCAT31(SUB83(v346,1),SUB161(*(unsigned __int128 *)v428,0));
          if (!__RNCINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan12execute_editNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1t_Es5_0Cs8hsSsqM5tuH_9delta_app(a1,v380,v376,&v320)) goto label_10094367c;
        }
        if (v376) { // branch-flip
          v379 = v380 + v376 * 0x38;
          v427 = (unsigned long *)(*(long *)(v379 + -0x30) + *(long *)(v379 + -0x38) + -1);
          *(unsigned __int128 *)v520 = *(char (*)[16])(v379 + -0x28);
          v521 = *(unsigned long *)(v379 + -0x18);
          v522 = *(unsigned long *)(v379 + -0x10);
          memset(&v428[1],0,3);
          v428[0] = *(unsigned char *)(v379 + -8);
          v519 = (undefined3)((unsigned int)*(unsigned int *)(v379 + -4) >> 8);
          v518._0_3_ = (undefined3)*(unsigned int *)(v379 + -7);
          ((char *)&v518)[3] = (char)*(unsigned int *)(v379 + -4);
        }
        else {
          *(unsigned int *)v428 = 2;
        }
        if (1 <= *v393)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v382[0x15],*v393 * 0x38,8);
        *v393 = (long)v409;
        v382[0x15] = v380;
        v382[0x16] = v376;
        v376 = *v393;
      }
label_100943674:
      if (v376 == -1) {
        v376 = 0;
        if ((unsigned long)v382[0x23] <= (unsigned long)v382[0x24])
          v376 = v382[0x24] - v382[0x23];
        if (__RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan18insertion_overlapsNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a1,&v334,v376)) goto label_100943068;
      }
      v382 = &v382[0x25];
    }
  }
label_1009437a0:
  if (v376) {
    v379 = 0;
    v405 = v376 * 0xa0;
    v404 = '\x02';
    do {
      v348 = (long *)*(unsigned long *)v538;
      v494 = (unsigned char *)*(unsigned long *)&v538[8];
      v493 = (unsigned int)((unsigned long)v536 >> 0x20);
      v492 = v536;
      ((unsigned int *)&v346)[1] = (unsigned int)((unsigned long)v537 >> 0x20);
      *(unsigned int *)&v346 = (unsigned int)v537;
      v386 = v346;
      v495 = v539;
      v356 = v541;
      *(unsigned long *)v496 = (char[8])v540;
      v320._1_7_ = (undefined7)((unsigned long)v532 >> 8);
      *(char *)&v320 = (char)v532;
      v490 = (undefined7)((unsigned long)v533 >> 8);
      v367 = v533;
      v365[1] = (unsigned int)(v534 >> 0x20);
      v365[0] = (unsigned int)v534;
      v369 = v365[0];
      v491 = (unsigned int)((unsigned long)v535 >> 0x20);
      v366 = v535;
      v5 = v366;
      *(int *)&v497 = v530 << 8;
      v497 = (unsigned long)CONCAT44(CONCAT31(v531,((char *)&v530)[3]),(int)v497);
      v497 = (unsigned long *)CONCAT71(SUB87(v497,1),v404);
      if (v404 != '\x02') { // branch-flip
        *(char *)&v346 = (char)v537;
        if ((char)v346 != '\x02') {
          if ((((char)v346 == *(char *)&v382[v376 * 0x14 + -9]) && (v533 == v382[v376 * 0x14 + -0xd])) && (*(char *)&v365[0] = (char)v534, (char)v365[0] == (unsigned char)*(char *)&v382[v376 * 0x14 + -0xc])) {
            *(char *)&v366 = (char)v535; // branch-flip
            *(char *)&v492 = (char)v536;
            v37 = (undefined7)(v534 >> 8);
            v15 = (undefined7)((unsigned long)v535 >> 8);
            if (v534 & 1) {
              v400 = CONCAT17((char)v492,v15);
              if (v400 == *(long *)((long)v382 + v405 + -0x57) && CONCAT17((char)v366,v37) == *(long *)((long)v382 + v405 + -0x5f)) {
label_1009439c0:
                if (v532 == v382[v376 * 0x14 + -0xe]) goto label_10094390c;
              }
            }
            else {
              v400 = CONCAT17((char)v492,v15);
              if ((CONCAT17((char)v366,v37) == *(long *)((long)v382 + v405 + -0x5f) && v400 == *(long *)((long)v382 + v405 + -0x57)) && (int)((unsigned long)v536 >> 8) == *(int *)((long)v382 + v405 + -0x4f)) goto label_1009439c0;
            }
          }
          goto label_10094381c;
        }
        if (*(char *)&v382[v376 * 0x14 + -9] != '\x02') goto label_10094381c;
label_10094390c:
        v524 = v531;
        v523 = v530;
        v525 = (long *)*(unsigned long *)v538;
        v526 = (unsigned char *)*(unsigned long *)&v538[8];
        v527 = v539;
        v528 = v540;
        v529 = v541;
      }
      else {
label_10094381c:
        v525 = (long *)v382[v376 * 0x14 + -8];
        v526 = (unsigned char *)v382[v376 * 0x14 + -7];
        v527 = (unsigned char *)v382[v376 * 0x14 + -6];
        v528 = v382[v376 * 0x14 + -5];
        v529 = v382[v376 * 0x14 + -4];
        v412 = *(char *)&v382[v376 * 0x14 + -3];
        v523 = *(int *)((long)v382 + v405 + -0x17);
        v524 = (undefined3)((unsigned int)*(unsigned int *)((long)v382 + v405 + -0x14) >> 8);
      }
      *(unsigned long *)&v16[8] = (unsigned long)v526;
      *(unsigned long *)v16 = (unsigned long)v525;
      v382[v376 * 0x14 + -4] = v529;
      *(char (*)[16])&v382[v376 * 0x14 + -8] = *(unsigned __int128 *)v16;
      v382[v376 * 0x14 + -6] = (long)v527;
      v382[v376 * 0x14 + -5] = v528;
      *(char *)&v382[v376 * 0x14 + -3] = v412;
      *(unsigned int *)((long)v382 + v405 + -0x14) = CONCAT31(v524,((char *)&v523)[3]);
      *(int *)((long)v382 + v405 + -0x17) = v523;
      v365[0] = v369;
      v366 = v5;
      *(unsigned int *)&v346 = v386;
      if (v382[v376 * 0x14 + -0x11] != -1) {
        if (!v382[v376 * 0x14 + -0xf]) goto label_100945a94;
        v400 = v382[v376 * 0x14 + -0x10];
        v404 = *(char *)(v400 + 0x30);
        v531 = (undefined3)((unsigned int)*(unsigned int *)(v400 + 0x34) >> 8);
        v530._0_3_ = (undefined3)*(unsigned int *)(v400 + 0x31);
        ((char *)&v530)[3] = (char)*(unsigned int *)(v400 + 0x34);
        v534 = v382[v376 * 0x14 + -0xc];
        v535 = v382[v376 * 0x14 + -0xb];
        v536 = v382[v376 * 0x14 + -10];
        v537 = v382[v376 * 0x14 + -9];
        v532 = v382[v376 * 0x14 + -0xe];
        v533 = v382[v376 * 0x14 + -0xd];
        v320._1_7_ = (undefined7)((unsigned long)v532 >> 8);
        *(char *)&v320 = (char)v532;
        v490 = (undefined7)((unsigned long)v533 >> 8);
        v367 = v533;
        v365[1] = (unsigned int)(v534 >> 0x20);
        v365[0] = (unsigned int)v534;
        v491 = (unsigned int)((unsigned long)v535 >> 0x20);
        v366 = v535;
        v493 = (unsigned int)((unsigned long)v536 >> 0x20);
        v492 = v536;
        ((unsigned int *)&v346)[1] = (unsigned int)((unsigned long)v537 >> 0x20);
        *(unsigned int *)&v346 = (unsigned int)v537;
        v495 = *(unsigned char **)(v400 + 0x18);
        v540 = *(long *)*(char (*)[16])(v400 + 0x20);
        v348 = *(long **)*(char (*)[16])(v400 + 8);
        v494 = *(unsigned char **)(v400 + 0x10);
        *(unsigned __int128 *)v538 = *(char (*)[16])(v400 + 8);
        v541 = *(long *)(v400 + 0x28);
        *(unsigned __int128 *)v496 = *(char (*)[16])(v400 + 0x20);
        v539 = v495;
      }
      v379 += 0xa0;
      v382 = &v382[-0x14];
    } while (v405 - v379);
  }
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v332,a1);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v335,&a1[5]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v336,&a1[10]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v337,&a1[0xf]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v320,&a1[0x19]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v338,&a1[0x14]);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v339,&a1[0x1e]);
  memcpy(&v12[1],(char *)&v320 + 1,7);
  v12[0] = (char)v320;
  v12[8] = v367;
  memcpy(&v12[9],&v490,7);
  *(unsigned int *)&v14[4] = v365[1];
  *(unsigned int *)v14 = v365[0];
  *(unsigned int *)&v14[8] = v366;
  *(unsigned int *)&v14[0xc] = v491;
  v553 = CONCAT44(v493,v492);
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE26ensure_effective_seal_runsCs8hsSsqM5tuH_9delta_app(&v332);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v323,&v332);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v340,&v335);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v341,&v336);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v342,v337);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(&v320,v12);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v343,v338);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v344,v339);
  v406 = v465;
  v379 = v321;
  memcpy(&v9,&dat_106fe7050,0x10);
  memcpy(&v13[1],(char *)&v320 + 1,7);
  v13[0] = (char)v320;
  v13[8] = v367;
  memcpy(&v13[9],&v490,7);
  v557 = CONCAT44(v365[1],v365[0]);
  v558 = CONCAT44(v491,v366);
  v559 = CONCAT44(v493,v492);
  v330 = NULL;
  v561 = 0;
  v560 = '\b';
  v563 = 0;
  v562 = 0;
  v328 = 0;
  v564 = 8;
  v565 = 0;
  v405 = v466 * 0xa0;
  v393 = v465; // branch-flip
  if (v466) {
    v409 = &v465[v466 * 0x14];
    v419 = v321;
    v413 = 0;
    v389 = (unsigned long *)((unsigned long)&v334 | 1);
    v422 = v405 - 0xa0;
    v423 = &v465[0x18];
    v420 = v465;
    v412 = '\x02';
    v382 = v465;
    do {
      v404 = v720;
      v15 = v719;
      v39 = v718;
      v370 = v702;
      v401 = v701;
      v37 = v700;
      v393 = &v382[0x14];
      v376 = *v382;
      v421 = v409;
      if (v376 == -1) goto label_100945680;
      v574 = v382[0xd];
      v576 = (undefined7)((unsigned long)v382[0xe] >> 8);
      v575 = v382[0xe];
      v400 = v382[0x10];
      v578 = (undefined7)((unsigned long)v382[0xf] >> 8);
      v577 = (char)v382[0xf];
      v581 = (undefined3)((unsigned long)v400 >> 0x28);
      v580 = (unsigned long)v400 >> 8;
      v579 = (char)v400;
      v582 = v382[0x11];
      v583 = v382[0x12];
      v584 = v382[0x13];
      *(unsigned __int128 *)v29 = *(char (*)[16])&v382[5];
      v569 = v382[7];
      v570 = v382[8];
      v571 = v382[9];
      v572 = v382[10];
      v573 = v382[0xb];
      v354 = (unsigned long *)v382[0xc];
      v566 = v382[1];
      v325 = v382[2];
      v567 = v382[3];
      v568 = v382[4];
      v599 = v382[0xd];
      v600 = v382[0xe];
      v601 = v382[0xf];
      v602 = v382[0x10];
      v377 = (unsigned long *)v382[0x12];
      v603 = v382[0x11];
      v604 = v377;
      v387 = (unsigned long *)v382[0x13];
      v605 = v387;
      v587 = v382[5];
      v588 = (unsigned long *)v382[6];
      v589 = v382[7];
      v591 = (undefined7)((unsigned long)v382[8] >> 8);
      v590 = v382[8];
      v400 = v382[10];
      v593 = (undefined7)((unsigned long)v382[9] >> 8);
      v592 = (char)v382[9];
      v596 = (undefined3)((unsigned long)v400 >> 0x28);
      v595 = (unsigned long)v400 >> 8;
      v594 = (char)v400;
      v597 = v382[0xb];
      v598 = v382[0xc];
      *(unsigned long *)&v19[8] = v382[1];
      *(unsigned long *)v19 = v376;
      v585 = v382[2];
      *(unsigned __int128 *)v586 = *(char (*)[16])&v382[3];
      memcpy(&v10,&v586,0x10);
      v322 = 1;
      v432 = v413;
      if (v413 == a5) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a5,a5,0x10953c148); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c160); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v433 = 1;
      *(unsigned __int128 *)v434 = a4[v413 * 2];
      v450 = v426;
      *(unsigned long *)&v451[8] = v607;
      *(unsigned long *)v451 = v606;
      *(unsigned long *)&v452[8] = v609;
      *(unsigned long *)v452 = v608;
      v453 = '\x02';
      *(char *)&v597 = (char)v382[0xb];
      v368 = (char)v597 != '\x02';
      v410 = v426;
      if (v368) {
        v606 = v569;
        v607 = v570;
        v608 = v571;
        v609 = v572;
        v410 = v588;
      }
      *(unsigned long *)&v11[8] = v607;
      *(unsigned long *)v11 = v606;
      *(unsigned long *)&v456[8] = v609;
      *(unsigned long *)v456 = v608;
      v457 = v597;
      v424 = v376;
      v425 = v393;
      v455 = v410;
      if (*(unsigned long *)v586 == -1) {
        memcpy(&v586,&v10,0x10);
        if (v387 <= v377) goto label_100944e18;
        *(char *)&v320 = SUB161(*(unsigned __int128 *)v632,0);
        v490 = SUB167(*(unsigned __int128 *)v632,9);
        v367 = SUB161(*(unsigned __int128 *)v632,8);
        v494 = (unsigned char *)*(unsigned long *)v630;
        v495 = (unsigned char *)*(unsigned long *)&v630[8];
        v348 = v418;
        memcpy(&v496,&v631,0x10);
        v497._0_5_ = CONCAT41(v628,v412);
        v497 = (unsigned long *)CONCAT44(CONCAT31(v629,((char *)&v628)[3]),(unsigned int)v497);
        v719 = SUB167(*(unsigned __int128 *)v631,1);
        v718 = SUB161(*(unsigned __int128 *)v631,0);
        v720 = SUB161(*(unsigned __int128 *)v631,8);
        if (v412 != '\x02') { // branch-flip
          *(char *)&v346 = (char)v634;
          *(unsigned char *)&v365[0] = SUB161(*(unsigned __int128 *)v22,0);
          v701 = v633;
          *(unsigned char *)&v366 = SUB161(*(unsigned __int128 *)v22,8);
          v700 = SUB167(*(unsigned __int128 *)v22,9);
          v702 = (unsigned long)v633 >> 8;
          if ((char)v346 != '\x02') {
            v368 = (char)v346 == (char)v597;
            if (((v368) && (*(unsigned long *)&v632[8] == v382[7])) && ((unsigned char)v365[0] == v590)) {
              if (*(unsigned long *)v22 & 1) { // branch-flip
                if (CONCAT17(v701,v700) == CONCAT17(v594,v593) && SUB168(*(unsigned __int128 *)v22,1) == CONCAT17(v592,v591)) {
label_100945324:
                  if ((unsigned long *)*(unsigned long *)v632 == v588) goto label_1009444f4;
                }
              }
              else if ((SUB168(*(unsigned __int128 *)v22,1) == CONCAT17(v592,v591) && CONCAT17(v701,v700) == CONCAT17(v594,v593)) && v702 == v595) goto label_100945324;
            }
            goto label_1009443e4;
          }
          v368 = (char)v597 != '\x02';
          if (v368) goto label_1009443e4;
label_1009444f4:
          v703._0_3_ = (undefined3)((unsigned long)v633 >> 0x28);
          v353._0_3_ = SUB83((unsigned long)v634 >> 0x28,0);
          v704 = (unsigned long)v634 >> 8;
          v703 = CONCAT13((char)v346,(undefined3)v703);
          v345._0_3_ = (undefined3)((unsigned long)v418 >> 0x28);
          v705 = (unsigned long)v418 >> 8;
          v353[3] = SUB81(v418,0);
          v706 = SUB167(*(unsigned __int128 *)v630,1);
          ((char *)&v345)[3] = SUB161(*(unsigned __int128 *)v630,0);
          v713._0_3_ = SUB163(*(unsigned __int128 *)v631,0xd);
          v712 = SUB164(*(unsigned __int128 *)v631,9);
          v347 = (undefined7)((unsigned long)v497 >> 8);
          v713 = CONCAT13(v412,(undefined3)v713);
          v708 = SUB167(*(unsigned __int128 *)v630,9);
          v707 = SUB161(*(unsigned __int128 *)v630,8);
          v696 = SUB161(*(unsigned __int128 *)v632,7);
          v695 = SUB162(*(unsigned __int128 *)v632,5);
          v694 = SUB164(*(unsigned __int128 *)v632,1);
          v698 = SUB167(*(unsigned __int128 *)v22,1);
        }
        else {
label_1009443e4:
          v374 = '\x02';
          v713 = CONCAT13(2,(undefined3)v713);
        }
        v365[1] = (unsigned int)((unsigned long)v570 >> 0x20);
        v365[0] = (unsigned int)v570;
        v491 = (unsigned int)((unsigned long)v571 >> 0x20);
        v366 = v571;
        v493 = (unsigned int)((unsigned long)v572 >> 0x20);
        v492 = v572;
        ((unsigned int *)&v346)[1] = (unsigned int)((unsigned long)v573 >> 0x20);
        *(unsigned int *)&v346 = (unsigned int)v573;
        v369 = v346;
        v320._1_7_ = (undefined7)((unsigned long)v382[6] >> 8);
        *(char *)&v320 = (char)v382[6];
        v490 = (undefined7)((unsigned long)v569 >> 8);
        v367 = v569;
        *(char *)&v346 = (char)v573;
        v368 = v374 != '\x02';
        v388 = &v320;
        if (v368)
          v388 = (long *)&v353[3];
        v400 = *v388;
        v378 = (char (*)[16])&v367;
        if (v368)
          v378 = (char (*)[16])((long)&v345 + 3);
        *(unsigned __int128 *)v329 = *v378;
        *(unsigned __int128 *)v17 = v378[1];
        v623 = SUB167(*(unsigned __int128 *)v17,9);
        v622 = SUB161(*(unsigned __int128 *)v17,8);
        v621 = SUB167(*(unsigned __int128 *)v17,1);
        v620 = SUB161(*(unsigned __int128 *)v17,0);
        v3 = (void *)((long)&v346 + 1);
        if (v368)
          v3 = &v347;
        ((unsigned int *)&v331)[1] = (unsigned int)(CONCAT14(((char *)&v331)[7],*(unsigned int *)((long)v3 + 3)) >> 8);
        v331 = CONCAT44(((unsigned int *)&v331)[1],*(unsigned int *)v3);
        if (v412 != '\x02') {
          memcpy(&v717,&v630,0x10);
          v721 = SUB167(*(unsigned __int128 *)v631,9);
          v722 = v628 << 8;
          v6 = CONCAT31(v629,((char *)&v628)[3]);
          v333 = v418;
        }
        v722 = CONCAT31(SUB43(v722,1),v412);
        v5 = *(unsigned int *)(CONCAT71(v542,v332) + 0x20);
        if (!v5) {
          v380 = 0;
label_10094459c:
          v373 = 0;
          if (v377 <= v387)
            v373 = (long)v387 - (long)v377;
          if (!CARRY8(v380,v373)) goto label_1009445ac;
          goto label_100945750;
        }
        v386 = 0;
        v380 = 0;
        v397 = (unsigned long *)(CONCAT71(v542,v332) + 0x28);
        v395 = v397;
        do {
          v396 = &v395[2];
          v386 |= (unsigned int)*v395;
          v380 = v395[1] + v380;
          v395 = v396;
        } while (v396 != &v397[v5 * 2UL]);
        if (!(v386 & 1)) goto label_10094459c;
label_1009445ac:
        *(char *)&v582 = (char)v382[0x11];
        v404 = v582;
        v368 = (char)v582 != '\x02';
        *(unsigned int *)&v346 = v369;
        if (v368) {
          if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20split_at_fragment_idCs8hsSsqM5tuH_9delta_app(&v332,&v354) & 0xff) != 2) goto label_1009445d0;
          goto label_1009456fc;
        }
label_1009445d0:
        if (v374 == '\x02') {
          if (CONCAT71(v543,v355)) { // branch-flip
            if (v549) goto label_1009459f4;
            v348 = NULL;
            v494 = &v355;
          }
          else {
            v348 = (long *)0x1;
            if (!v549)
              v348 = (long *)0x2;
            v494 = v549;
          }
          v495 = &v332;
          *(unsigned int *)&v30[0xc] = 0;
          memcpy(&v30,&v496[4],0xc);
          *(unsigned __int128 *)v496 = *(unsigned __int128 *)v30 << 0x20;
          v490 = 0;
          v367 = '\0';
          memset((char *)&v320 + 1,0,7);
          *(char *)&v320 = '\0';
          v491 = 0;
          v366 = 0;
          v365[1] = 0;
          v365[0] = 0;
          v493 = 0;
          v492 = 2;
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v320);
label_100944758:
          v401 = v575;
          v400 = v574;
          v394 = v354;
          if (*(unsigned int *)v496) {
            v416 = CONCAT17(v579,v578);
            v382 = (long *)CONCAT17(v577,v576);
            v427 = v354;
            while( true ) {
              v399 = (unsigned long)*(unsigned int *)v496 << 3;
              v390 = &v356;
              v383 = v495;
              while( true ) {
                v384 = *(long *)v383;
                v391 = &v390[1];
                v380 = *v390;
                v373 = *(unsigned int *)(v384 + 0x228);
                if (*(unsigned int *)(v384 + 0x10) & 1) break;
                if (v373 <= v380) goto label_100945a30;
                v383 = (unsigned char *)(v384 + v380 * 8 + 0x230);
                v399 -= 8;
                v390 = v391;
                if (!v399) goto label_100945338;
              }
              if (v373 <= v380) break;
              v384 += v380 * 0x68;
              v373 = *(unsigned long *)(v384 + 0x248);
              v645 = (undefined7)(v373 >> 8);
              v327 = v373;
              v358 = (undefined7)((unsigned long)*(unsigned long *)(v384 + 0x250) >> 8);
              v646 = (char)*(unsigned long *)(v384 + 0x250);
              v648 = (undefined7)((unsigned long)*(unsigned long *)(v384 + 600) >> 8);
              v647 = (unsigned char)*(unsigned long *)(v384 + 600);
              v650 = (undefined7)((unsigned long)*(unsigned long *)(v384 + 0x260) >> 8);
              v649 = (unsigned char)*(unsigned long *)(v384 + 0x260);
              v380 = *(unsigned long *)(v384 + 0x268);
              v653._0_3_ = (undefined3)(v380 >> 0x28);
              v652 = v380 >> 8;
              v651 = v380;
              v381 = *(unsigned long *)*a3;
              v371 = ((unsigned long *)*a3)[1];
              v696 = (char)(v381 >> 0x38);
              v695 = (unsigned short)(v381 >> 0x28);
              v694 = (unsigned int)(v381 >> 8);
              v334 = v381;
              v357 = (undefined7)((unsigned long)v371 >> 8);
              v360 = (char)v371;
              v698 = (undefined7)((unsigned long)*(unsigned long *)a3[1] >> 8);
              v697 = (unsigned char)*(unsigned long *)a3[1];
              v700 = (undefined7)((unsigned long)*(unsigned long *)&a3[1][8] >> 8);
              v699 = (unsigned char)*(unsigned long *)&a3[1][8];
              v701 = 0;
              if (v380 & 1) break;
              v374 = v373 < v381;
              if (v381 < v373)
                v374 = '\xff';
              if ((v381 == v373) && (v374 = v360 - v646, !v374)) {
                v380 = 0x10;
                if (!v360)
                  v380 = 0x14;
                v370 = memcmp(&v357,&v358,v380);
                v374 = 0 < v370;
                if (v370 <= -1)
                  v374 = '\xff';
              }
              if ('\0' < v374) break;
              v371 = *(unsigned long *)(v384 + 0x260);
              v372 = *(unsigned long *)(v384 + 0x268);
              v703._0_3_ = (undefined3)((unsigned long)v371 >> 0x28);
              v702 = (unsigned long)v371 >> 8;
              v701 = (unsigned char)v371;
              v353._0_3_ = SUB83((unsigned long)v372 >> 0x28,0);
              v704 = (unsigned long)v372 >> 8;
              ((char *)&v703)[3] = (char)v372;
              v390 = *(unsigned long **)(v384 + 0x240);
              v399 = *(long *)(v384 + 0x248);
              v696 = (char)((unsigned long)v390 >> 0x38);
              v695 = (unsigned short)((unsigned long)v390 >> 0x28);
              v694 = (unsigned int)((unsigned long)v390 >> 8);
              v334 = (char)v390;
              v357 = (undefined7)((unsigned long)v399 >> 8);
              v360 = v399;
              *(unsigned __int128 *)v10 = *(char (*)[16])(v384 + 0x250);
              v700 = SUB167(*(unsigned __int128 *)v10,9);
              v699 = SUB161(*(unsigned __int128 *)v10,8);
              v698 = SUB167(*(unsigned __int128 *)v10,1);
              v697 = SUB161(*(unsigned __int128 *)v10,0);
              if (((char *)&v703)[3] != '\x02') { // branch-flip
                if ((((v404 != '\x02') && (((char *)&v703)[3] == v404)) && (v399 == v400)) && (v697 == v401)) {
                  if (v401) { // branch-flip
                    if (CONCAT17(v701,v700) == v416 && SUB168(*(unsigned __int128 *)v10,1) == v382) {
label_100944928:
                      if (v390 == v394) break;
                    }
                  }
                  else if ((SUB168(*(unsigned __int128 *)v10,1) == (long *)CONCAT17(v577,v576) && CONCAT17(v701,v700) == CONCAT17(v579,v578)) && v702 == v580) goto label_100944928;
                }
              }
              else if (v404 == '\x02') break;
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v320);
              if (!*(unsigned int *)v496) goto label_100945338;
            }
label_100944bec:
            v6 = v491;
            v369 = v366;
            if (!(v365[0] & 1)) {
              v373 = CONCAT44(v491,v366);
              v380 = 0;
              if (v377 <= v387)
                v380 = (long)v387 - (long)v377;
              v696 = 0;
              v695 = 0;
              v694 = 0;
              v334 = '\0';
              v357 = (undefined7)(v380 >> 8);
              v360 = v380;
              v698 = (undefined7)((unsigned long)v377 >> 8);
              v697 = (unsigned char)v377;
              v401 = v697;
              v371 = ((unsigned long *)*a3)[1];
              *(unsigned __int128 *)v10 = a3[1];
              v700 = (undefined7)((unsigned long)*(unsigned long *)*a3 >> 8);
              v699 = (unsigned char)*(unsigned long *)*a3;
              v703._0_3_ = (undefined3)((unsigned long)v371 >> 0x28);
              v702 = (unsigned long)v371 >> 8;
              v701 = (unsigned char)v371;
              v345._0_3_ = SUB163(*(unsigned __int128 *)v10,0xd);
              v705 = SUB164(*(unsigned __int128 *)v10,9);
              *(unsigned int *)v353 = SUB164(*(unsigned __int128 *)v10,5);
              v704 = SUB164(*(unsigned __int128 *)v10,1);
              ((char *)&v703)[3] = SUB161(*(unsigned __int128 *)v10,0);
              v345 = (unsigned int)(undefined3)v345;
              v710 = 0;
              v709 = 0;
              v37 = 0;
              v404 = '\0';
              v347 = 0;
              v713 = SUB164(ZEXT816(0),5);
              v370 = 0;
              v714 = 0;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(&v320,&v334,1);
              v696 = (char)((unsigned long)v377 >> 0x38);
              v407 = v696;
              v695 = (unsigned short)((unsigned long)v377 >> 0x28);
              v36 = v695;
              v694 = (unsigned int)((unsigned long)v377 >> 8);
              v43 = v694;
              *(unsigned __int128 *)v10 = *a3;
              *(unsigned __int128 *)v17 = a3[1];
              v698 = SUB167(*(unsigned __int128 *)v10,9);
              v697 = SUB161(*(unsigned __int128 *)v10,8);
              v357 = SUB167(*(unsigned __int128 *)v10,1);
              v360 = SUB161(*(unsigned __int128 *)v10,0);
              v703._0_3_ = SUB163(*(unsigned __int128 *)v17,0xd);
              v702 = SUB164(*(unsigned __int128 *)v17,9);
              v701 = SUB161(*(unsigned __int128 *)v17,8);
              v700 = SUB167(*(unsigned __int128 *)v17,1);
              v699 = SUB161(*(unsigned __int128 *)v17,0);
              v703 = (unsigned int)(undefined3)v703;
              __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE23record_new_fragment_idsAINtB6_10FragmentIdB15_Ej1_ECs8hsSsqM5tuH_9delta_app(&v332,&v334);
              if (v412 != '\x02') {
                *(unsigned __int128 *)v10 = *a3;
                *(unsigned __int128 *)v17 = a3[1];
                v698 = SUB167(*(unsigned __int128 *)v10,9);
                v697 = SUB161(*(unsigned __int128 *)v10,8);
                v357 = SUB167(*(unsigned __int128 *)v10,1);
                v360 = SUB161(*(unsigned __int128 *)v10,0);
                v703._0_3_ = SUB163(*(unsigned __int128 *)v17,0xd);
                v702 = SUB164(*(unsigned __int128 *)v17,9);
                v701 = SUB161(*(unsigned __int128 *)v17,8);
                v700 = SUB167(*(unsigned __int128 *)v17,1);
                v699 = SUB161(*(unsigned __int128 *)v17,0);
                v703 = (unsigned int)(undefined3)v703;
                if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs8hsSsqM5tuH_9delta_app(&v332,&v333,&v334) ^ 0xffffffff) & 0xff) goto label_100945750;
              }
              *(unsigned __int128 *)v630 = *a3;
              *(unsigned __int128 *)v631 = a3[1];
              v698 = SUB167(*(unsigned __int128 *)v630,9);
              v697 = SUB161(*(unsigned __int128 *)v630,8);
              v357 = SUB167(*(unsigned __int128 *)v630,1);
              v360 = SUB161(*(unsigned __int128 *)v630,0);
              v703._0_3_ = SUB163(*(unsigned __int128 *)v631,0xd);
              v702 = SUB164(*(unsigned __int128 *)v631,9);
              v701 = SUB161(*(unsigned __int128 *)v631,8);
              v700 = SUB167(*(unsigned __int128 *)v631,1);
              v699 = SUB161(*(unsigned __int128 *)v631,0);
              v703 = (unsigned int)(undefined3)v703;
              memcpy(&v22[1],&v591,7);
              v22[0] = v590;
              v22[8] = v592;
              memcpy(&v22[9],&v593,7);
              v633 = CONCAT35(v596,CONCAT41(v595,v594));
              v634 = v597;
              *(unsigned long *)&v632[8] = v589;
              *(unsigned long *)v632 = (unsigned long)v588;
              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE26effective_seal_at_fragmentCs8hsSsqM5tuH_9delta_app(&v320,&v332,&v334);
              if (__RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan15parent_observedNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a2,&v320) & 1) { // branch-flip
                if (CARRY8(v380,v373)) goto label_100945750;
                v320._1_7_ = (undefined7)(v373 >> 8);
                *(char *)&v320 = (char)v369;
                v365[1] = v6;
                v365[0] = v369;
                v491 = (unsigned int)(v380 + v373 >> 0x20);
                v366 = v380 + v373;
                v367 = v320;
                memcpy(&v490,(char *)&v320 + 1,7);
                __RINvMs1_NtCs3D23YHuNlAj_7deltadb5patchINtB6_5PatchjE16compose_in_placeAINtB6_4EditjEj1_ECs8hsSsqM5tuH_9delta_app(&v330,&v320);
                v400 = v565;
                if ((v565) && (v416 = v564 + v565 * 0x10, *(unsigned long **)(v416 + -8) == v377))
                  *(unsigned long **)(v416 + -8) = v387;
                else {
                  if (v565 == v328)
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs3pIKjI4cEDT_11apply_patch(&v328);
                  v397 = (unsigned long *)(v564 + v400 * 0x10);
                  *v397 = (unsigned long)v377;
                  v397[1] = (unsigned long)v387;
                  v565 = v400 + 1;
                }
              }
              else {
                if (CONCAT71(v543,v355)) { // branch-flip
                  if (v549) goto label_1009459f4;
                  v348 = NULL;
                  v494 = &v355;
                }
                else {
                  v348 = (long *)0x1;
                  if (!v549)
                    v348 = (long *)0x2;
                  v494 = v549;
                }
                v495 = &v332;
                *(unsigned int *)&v33[0xc] = 0;
                memcpy(&v33,&v496[4],0xc);
                *(unsigned __int128 *)v496 = *(unsigned __int128 *)v33 << 0x20;
                v490 = 0;
                v367 = '\0';
                memset((char *)&v320 + 1,0,7);
                *(char *)&v320 = '\0';
                v491 = 0;
                v366 = 0;
                v365[1] = 0;
                v365[0] = 0;
                v493 = 0;
                v492 = 2;
                __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(&v320,&v334);
                __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1c_5delta7DeltaIdENtB1a_6LengthNtNtB8_9allocator12ArcAllocatorE11update_withNCNvMNtB1a_14content_spliceINtB1a_13FragmentIndexB1X_B2x_E20delete_content_range0ECs8hsSsqM5tuH_9delta_app(&v320,1,a3);
              }
              v412 = '\0';
              goto label_100944e14;
            }
            goto label_100945750;
          }
label_100945338:
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
label_100942c4c:
          if (v324)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v474,v324 * 0x38,8);
          goto label_100942c1c;
        }
        v320._1_7_ = (undefined7)((unsigned long)v400 >> 8);
        *(char *)&v320 = (char)v400;
        *(unsigned int *)&v346 = CONCAT31(SUB83(v346,1),v374);
        __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24fragment_id_at_or_beforeCs8hsSsqM5tuH_9delta_app(&v334,&v332,&v320);
        v1 = ((char *)&v703)[3];
        if (((char *)&v703)[3] != '\x02') {
          v371 = v389[1];
          v372 = v389[2];
          v417 = v389[3];
          v397 = (unsigned long *)((unsigned long)&v327 | 1);
          *v397 = *v389;
          v397[1] = v371;
          v397[2] = v372;
          v397[3] = v417;
          *(unsigned long *)((long)v397 + 0x1f) = *(unsigned long *)((long)v389 + 0x1f);
          memcpy(&v655,&v353,3);
          v654 = v704;
          v327 = v334;
          v653 = CONCAT13(((char *)&v703)[3],(undefined3)v653);
          if (v400 == -1) {
            v404 = '\a';
            goto label_100945710;
          }
          v380 = v400 + 1;
          v666 = SUB167(*(unsigned __int128 *)v329,9);
          v665 = SUB161(*(unsigned __int128 *)v329,8);
          v664 = SUB168(*(unsigned __int128 *)v329,0);
          v670._0_3_ = (undefined3)((undefined7)v623 >> 0x20);
          v669 = (int)v623;
          v668 = v622;
          v667 = v621;
          v352 = v620;
          v670 = CONCAT13(v374,(undefined3)v670);
          v672 = (undefined3)((unsigned long)v331 >> 0x20);
          v359 = v380; // branch-flip
          v671 = (int)v331;
          if (CONCAT71(v543,v355)) {
            if (v549) {
              v380 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
label_100945a84:
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v380,a5,0x10953c178);
label_100945a94:
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x10953c130);
label_100945aa8:
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a5,a5,0x10953c190);
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a5,a5,0x10953c148);
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c160);
            }
            v385 = '\0';
            v383 = &v355;
          }
          else {
            v385 = '\x01';
            if (!v549)
              v385 = '\x02';
            v383 = v549;
          }
          v366 = 0;
          v365[1] = (unsigned int)((unsigned long)&v332 >> 0x20);
          v365[0] = (unsigned int)&v332;
          memset((char *)&v320 + 1,0,7);
          v490 = (undefined7)((unsigned long)v383 >> 8);
          v367 = (char)v383;
          __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(&v320,&v327);
          if (((v366) && (v382 = *(long **)&v365[v366 * 8UL], *v382 == 1)) && ((v373 = *(unsigned long *)&(&v366)[v366 * 8UL], v373 < *(unsigned int *)&v382[0x43] && (v1 == v374)))) {
            if ((CONCAT71(v358,v646) == v664) && (v647 == v665)) {
              v381 = v382[v373 * 0xd + 0x45];
              if (v647 & 1) { // branch-flip
                if (CONCAT17(v651,v650) == CONCAT17(v668,v667) && CONCAT17(v649,v648) == CONCAT17(v352,v666)) {
label_100944a30:
                  v24 = CONCAT71(v645,v327);
                  v402 = v380 - v24;
                  if (v24 <= v380) {
                    v1 = v381 < v402;
                    if (v402 < v381)
                      v1 = '\xff';
                    v369 = v382[v373 * 0xd + 0x44];
                    if (v369)
                      v1 = '\xff';
                    if (v1 <= '\0') {
                      if ((v380 == v24) || (!v1)) {
                        memcpy(&v25[1],&v645,7);
                        v25[0] = v327;
                        v25[8] = v646;
                        memcpy(&v25[9],&v358,7);
                        v685 = (long *)CONCAT71(v648,v647);
                        v686 = CONCAT71(v650,v649);
                        *(unsigned int *)&v687[1] = v652;
                        v687[0] = v651;
                        memcpy(&v687[5],&(undefined3)v653,3);
                        v326._0_3_ = (undefined3)v654;
                        v326._0_7_ = CONCAT43(CONCAT31(v655,((char *)&v654)[3]),(undefined3)v326);
                        if (v381 != v402)
                          v369 = 1;
                        if (CONCAT71(v543,v355)) { // branch-flip
                          if (v549) goto label_1009459f4;
                          v348 = NULL;
                          v494 = &v355;
                        }
                        else {
                          v348 = (long *)0x1;
                          if (!v549)
                            v348 = (long *)0x2;
                          v494 = v549;
                        }
                        v495 = &v332;
                        *(unsigned int *)&v31[0xc] = 0;
                        memcpy(&v31,&v496[4],0xc);
                        *(unsigned __int128 *)v496 = *(unsigned __int128 *)v31 << 0x20;
                        memset((char *)&v320 + 1,0,7);
                        *(char *)&v320 = '\0';
                        v490 = 0;
                        v367 = '\0';
                        v365[1] = 0;
                        v365[0] = 0;
                        v491 = 0;
                        v366 = 0;
                        v493 = 0;
                        v492 = 2;
                        v357 = v358;
                        v360 = v646;
                        v407 = (char)((undefined7)v645 >> 0x30);
                        v36 = (unsigned short)((undefined7)v645 >> 0x20);
                        v6 = (unsigned int)v645;
                        v700 = v650;
                        v699 = v649;
                        v698 = v648;
                        v697 = v647;
                        v702 = v652;
                        v701 = v651;
                        v703 = CONCAT13(v374,(undefined3)v653);
                        memcpy(&v353,&v655,3);
                        v704 = v654;
                        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(&v320,&v334);
                        if (!(v369 & 1))
                          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v320);
                        goto label_100944758;
                      }
                      if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20split_at_fragment_idCs8hsSsqM5tuH_9delta_app(&v332,&v359) & 0xff) != 2) {
                        if (CONCAT71(v543,v355)) { // branch-flip
                          if (v549) goto label_1009459f4;
                          v348 = NULL;
                          v494 = &v355;
                        }
                        else {
                          v348 = (long *)0x1;
                          if (!v549)
                            v348 = (long *)0x2;
                          v494 = v549;
                        }
                        v495 = &v332;
                        *(unsigned int *)&v32[0xc] = 0;
                        memcpy(&v32,&v496[4],0xc);
                        *(unsigned __int128 *)v496 = *(unsigned __int128 *)v32 << 0x20;
                        memset((char *)&v320 + 1,0,7);
                        *(char *)&v320 = '\0';
                        v490 = 0;
                        v367 = '\0';
                        v365[1] = 0;
                        v365[0] = 0;
                        v491 = 0;
                        v366 = 0;
                        v493 = 0;
                        v492 = 2;
                        v357 = (undefined7)(v664 >> 8);
                        v360 = v664;
                        v696 = (char)(v359 >> 0x38);
                        v695 = (unsigned short)(v359 >> 0x28);
                        v694 = (unsigned int)(v359 >> 8);
                        v334 = v359;
                        v700 = v667;
                        v699 = v352;
                        v702 = v669;
                        v701 = v668;
                        v703 = CONCAT13(v374,(undefined3)v670);
                        v353._0_3_ = SUB83((unsigned long)v331 >> 0x20,0);
                        __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(&v320,&v334);
                        goto label_100944bec;
                      }
                    }
                  }
                }
              }
              else if ((CONCAT17(v649,v648) == CONCAT17(v352,v666) && CONCAT17(v651,v650) == CONCAT17(v668,v667)) && v652 == v669) goto label_100944a30;
            }
label_1009456fc:
            v404 = '\x02';
            goto label_100945710;
          }
        }
        v404 = '\x02';
        goto label_100945710;
      }
      memcpy(&v586,&v10,0x10);
      if (!v587) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c160);
      }
      v427 = (unsigned long *)(*(unsigned long *)&v586[8] + v587 * 7 * 8);
      v387 = (unsigned long *)*(unsigned long *)&v586[8];
      do {
        memcpy(&v586,&v10,0x10);
        v610 = *(long **)*a3;
        v378 = (char (*)[16])((long)*a3 + 8);
        v371 = *(unsigned long *)*v378;
        v372 = *(unsigned long *)&a3[1][8];
        v612 = (undefined7)((unsigned long)v371 >> 8);
        v611 = (unsigned char)v371;
        v614 = (undefined7)((unsigned long)*(unsigned long *)a3[1] >> 8);
        v613 = (char)*(unsigned long *)a3[1];
        v617 = (undefined3)((unsigned long)v372 >> 0x28);
        v616 = (unsigned long)v372 >> 8;
        v615 = (char)v372;
        v618 = 0;
        v326 = v377;
        v380 = v387[5];
        v626 = (undefined3)(v380 >> 0x28);
        v625 = v380 >> 8;
        v624 = (char)v380;
        v627 = v387[6];
        *(unsigned __int128 *)v329 = *(char (*)[16])&v387[1];
        *(unsigned __int128 *)v17 = *(char (*)[16])&v387[3];
        memcpy(&v10,&v329,0x10);
        v623 = SUB167(*(unsigned __int128 *)v17,9);
        v622 = SUB161(*(unsigned __int128 *)v17,8);
        v621 = SUB167(*(unsigned __int128 *)v17,1);
        v620 = SUB161(*(unsigned __int128 *)v17,0);
        v380 = *v387;
        if (((v387[6] & 1) || (v610 != (long *)*(unsigned long *)&v329[8])) || (v611 != v620)) {
label_100943db4:
          *(unsigned long *)&v8[8] = (unsigned long)v619 << 8;
          *(unsigned long *)v8 = v372;
          v500 = v387[2];
          v501 = v387[3];
          v502 = v387[4];
          v503 = v387[5];
          v504 = v387[6];
          memset((char *)&v320 + 1,0,7);
          *(char *)&v320 = '\0';
          v493 = 0;
          v492 = 0;
          memcpy(&v496,&v9,0x10);
          *(unsigned long *)&v498[8] = v380;
          *(unsigned long *)v498 = *(unsigned long *)v329;
          *(unsigned long *)&v35[8] = 0;
          *(unsigned long *)v35 = (unsigned long)v610;
          *(unsigned __int128 *)v499 = *(unsigned __int128 *)v35 << 0x40;
          v505 = 0x101;
          v495 = &v332;
          v497 = v377;
          *(unsigned __int128 *)v7 = *v378;
          memcpy(&v329,&v10,0x10);
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtB2J_5array4iter8IntoIterBU_Kj1_EBK_NCINvMs6_BX_INtBX_13FragmentIndexB1Q_NtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE14insert_aliasesABU_B45_E0EE9from_iterCs8hsSsqM5tuH_9delta_app(&v331,&v320);
          v380 = v644;
          v378 = v643;
          v320._1_7_ = (undefined7)((unsigned long)v349 >> 8);
          *(char *)&v320 = (char)v349;
          if (2 <= v644) {
            if (0x15 <= v644) // branch-flip
              __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB14_5delta7DeltaIdENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtB12_8AliasKeyB1V_ENvMsx_B12_BZ_3keyE0INtNtB2q_3vec3VecBZ_EEB14_(v643,v644,&v320);
            else {
              __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1r_5delta7DeltaIdENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtB1p_8AliasKeyB2i_ENvMsx_B1p_B1m_3keyE0ECs8hsSsqM5tuH_9delta_app(v643,v644);
            }
          }
          v400 = v331;
          if (v350[0]) { // branch-flip
            if (v552) goto label_1009459f4;
            v404 = '\0';
            v382 = v350;
          }
          else {
            v404 = '\x01';
            if (!v552)
              v404 = '\x02';
            v382 = v552;
          }
          v508 = 0;
          v498[8] = 2;
          v505 = CONCAT11(((char *)&v505)[1],2);
          v506 = 0xff;
          v507 = &v336;
          memset((char *)&v320 + 1,0,7);
          v490 = (undefined7)((unsigned long)v382 >> 8);
          v367 = (char)v382;
          v403 = (char (*)[16])((long)v378 + v380 * 0x78);
          v375 = v378; // branch-flip
          if (v380) {
            do {
              v657 = *(unsigned long *)v375[4];
              v658 = *(unsigned long *)&v375[4][8];
              v659 = *(unsigned long *)v375[5];
              v660 = *(unsigned long *)&v375[5][8];
              v661 = *(unsigned long *)v375[6];
              v662 = *(unsigned long *)&v375[6][8];
              v2 = &v375[7];
              v663 = (*v2)[0];
              v380 = *(unsigned long *)*v375;
              v373 = *(unsigned long *)&(*v375)[8];
              *(unsigned __int128 *)v10 = *v375;
              v645 = (undefined7)(v380 >> 8);
              v327 = v380;
              v358 = (undefined7)(v373 >> 8);
              v646 = v373;
              v648 = (undefined7)((unsigned long)*(unsigned long *)v375[1] >> 8);
              v647 = (unsigned char)*(unsigned long *)v375[1];
              v650 = (undefined7)((unsigned long)*(unsigned long *)&v375[1][8] >> 8);
              v649 = (unsigned char)*(unsigned long *)&v375[1][8];
              v382 = *(long **)v375[2];
              v371 = *(unsigned long *)&v375[2][8];
              v653._0_3_ = (undefined3)((unsigned long)v382 >> 0x28);
              v652 = (unsigned long)v382 >> 8;
              v651 = (unsigned char)v382;
              v655 = (undefined3)((unsigned long)v371 >> 0x28);
              v654 = (unsigned long)v371 >> 8;
              ((char *)&v653)[3] = (char)v371;
              *(unsigned __int128 *)v656 = v375[3];
              v71 = &v375[7];
              v72 = &v375[7];
              v73 = &v375[7];
              v375 = (char (*)[16])&v375[7][8];
              v735 = *(unsigned short *)&(*v72)[6];
              v734 = *(unsigned int *)&(*v73)[2];
              if ((*v71)[1] == 2) goto label_1009442bc;
              v672 = v655;
              v670 = CONCAT13(((char *)&v653)[3],(undefined3)v653);
              v673 = *(unsigned long *)v656;
              v674 = *(unsigned long *)&v656[8];
              v359 = v380;
              v664 = v373;
              v665 = v647;
              v666 = v648;
              v352 = v649;
              v667 = v650;
              v668 = v651;
              v669 = v652;
              v671 = v654;
              v675 = v657;
              v676 = v658;
              v677 = v659;
              v678 = v660;
              v679 = v661;
              v680 = v662;
              v681 = (*v2)[0];
              v682 = (*v71)[1];
              v683 = *(unsigned int *)&(*v73)[2];
              v684 = *(unsigned short *)&(*v72)[6];
              memcpy(&v25,&v10,0x10);
              v685 = v382;
              v686 = v371;
              memcpy(&v687,&v656,0x10);
              v688 = v657;
              v689 = v658;
              v690 = v659;
              v691 = v660;
              v371 = v661;
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE4seekB2q_ECs8hsSsqM5tuH_9delta_app(&v320,v25,0);
              v380 = v508;
              if (!v508) goto label_100945338;
              v416 = v380 << 3;
              v382 = v507;
              v394 = v351;
              while( true ) {
                v399 = *v382;
                v390 = &v394[1];
                v381 = *v394;
                v373 = *(unsigned int *)(v399 + 0x1228);
                if (*(unsigned int *)(v399 + 0x10) & 1) break;
                if (v373 <= v381) {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v381,v373,0x10953b050);
                  goto label_100945a24;
                }
                v382 = (long *)(v399 + v381 * 8 + 0x1230);
                v416 -= 8;
                v394 = v390;
                if (!v416) goto label_100945338;
              }
              v353[3] = (char)v675;
              v404 = v353[3];
              v702 = (unsigned long)v673 >> 8;
              v701 = v673;
              if (v373 <= v381) { // branch-flip
label_100944210:
                v708 = (undefined7)((unsigned long)v675 >> 8);
                v710 = (undefined7)((unsigned long)v676 >> 8);
                v709 = v676;
                v713._0_3_ = (undefined3)((unsigned long)v677 >> 0x28);
                v712 = (unsigned long)v677 >> 8;
                v711 = v677;
                v347 = (undefined7)((unsigned long)v678 >> 8);
                ((char *)&v713)[3] = (char)v678;
                v714 = v679;
                v715 = v680;
                v371 = CONCAT26(v684,CONCAT42(v683,CONCAT11(v682,v681)));
                v696 = (char)(v359 >> 0x38);
                v695 = (unsigned short)(v359 >> 0x28);
                v694 = (unsigned int)(v359 >> 8);
                v334 = v359;
                v357 = (undefined7)(v664 >> 8);
                v360 = v664;
                v698 = v666;
                v697 = v665;
                v700 = v667;
                v699 = v352;
                *(unsigned long *)&v28[8] = v674;
                *(unsigned long *)v28 = v673;
                v704 = v671;
                v706 = (undefined7)((unsigned long)v674 >> 8);
                v345 = SUB164(*(unsigned __int128 *)v28,5);
                v353[3] = v701;
                memcpy(&v353,&v672,3);
                __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(&v320,&v334,1);
              }
              else {
                v399 += v381 * 0x78;
                *(unsigned long *)&v717[8] = *(long *)(v399 + 0x1250);
                v719 = (undefined7)((unsigned long)*(unsigned long *)(v399 + 0x1258) >> 8);
                v718 = (unsigned char)*(unsigned long *)(v399 + 0x1258);
                v371 = *(unsigned long *)(v399 + 0x1268);
                v721 = (undefined7)((unsigned long)*(unsigned long *)(v399 + 0x1260) >> 8);
                v720 = (char)*(unsigned long *)(v399 + 0x1260);
                v723 = (unsigned int)((unsigned long)v371 >> 0x20);
                v722 = (int)v371;
                v724 = *(unsigned long *)(v399 + 0x1270);
                v733 = *(unsigned long *)(v399 + 0x1298);
                v725 = *(long *)(v399 + 0x1278);
                v727 = (undefined7)((unsigned long)*(unsigned long *)(v399 + 0x1280) >> 8);
                v726 = (char)*(unsigned long *)(v399 + 0x1280);
                v372 = *(unsigned long *)(v399 + 0x1290);
                v729 = (undefined7)((unsigned long)*(unsigned long *)(v399 + 0x1288) >> 8);
                v728 = (char)*(unsigned long *)(v399 + 0x1288);
                v732 = (undefined3)((unsigned long)v372 >> 0x28);
                v731 = (unsigned long)v372 >> 8;
                v730 = (char)v372;
                v345._0_3_ = (undefined3)((unsigned long)v675 >> 0x28);
                v705 = (unsigned long)v675 >> 8;
                v698 = (undefined7)(CONCAT35((undefined3)v670,CONCAT41(v669,v668)) >> 8);
                v697 = v668;
                v700 = (undefined7)(CONCAT35(v672,CONCAT41(v671,((unsigned char *)&v670)[3])) >> 8);
                v699 = ((unsigned char *)&v670)[3];
                v703._0_3_ = (undefined3)((unsigned long)v673 >> 0x28);
                v353._0_3_ = SUB83((unsigned long)v674 >> 0x28,0);
                v704 = (unsigned long)v674 >> 8;
                ((char *)&v703)[3] = (char)v674;
                *(char *)&v724 = (char)*(unsigned long *)(v399 + 0x1270);
                if ((((char)v724 != v353[3]) || (*(long *)(v399 + 0x1250) != CONCAT71(v698,v668))) || (v718 != ((unsigned char *)&v670)[3])) goto label_100944210;
                *(char *)&v722 = (char)v371;
                if (v718) {
                  if ((*(unsigned long *)(v399 + 0x1230) == v359) && (CONCAT17((char)v722,v721) == CONCAT44(v703,v702) && CONCAT17(v720,v719) == CONCAT17(v701,v700))) goto label_100944114;
                  goto label_100944210;
                }
                if ((*(unsigned long *)(v399 + 0x1230) != v359) || ((CONCAT17(v720,v719) != CONCAT17(v701,v700) || CONCAT17((char)v722,v721) != CONCAT44(v703,v702)) || (int)((unsigned long)v371 >> 8) != v704)) goto label_100944210;
label_100944114:
                *(char *)&v733 = (char)*(unsigned long *)(v399 + 0x1298);
                if ((((char)v733 != ((char *)&v713)[3]) || (*(long *)(v399 + 0x1278) != CONCAT71(v706,((char *)&v345)[3]))) || (v726 != v707)) goto label_100944210;
                if (!v726) {
                  if ((CONCAT17(v728,v727) == CONCAT17(v709,v708) && CONCAT17(v730,v729) == CONCAT17(v711,v710)) && v731 == v712) goto label_100944198;
                  goto label_100944210;
                }
                if (CONCAT17(v730,v729) != CONCAT17(v711,v710) || CONCAT17(v728,v727) != CONCAT17(v709,v708)) goto label_100944210;
label_100944198:
                if (*(unsigned long *)(v399 + 0x1238) != v664) goto label_100944210;
                if (v682 & 1) { // branch-flip
label_1009441a8:
                  v708 = (undefined7)((unsigned long)v675 >> 8);
                  v707 = v675;
                  v710 = (undefined7)((unsigned long)v676 >> 8);
                  v709 = v676;
                  v713._0_3_ = (undefined3)((unsigned long)v677 >> 0x28);
                  v712 = (unsigned long)v677 >> 8;
                  v711 = v677;
                  v347 = (undefined7)((unsigned long)v678 >> 8);
                  ((char *)&v713)[3] = (char)v678;
                  v714 = v679;
                  v715 = v680;
                  v371 = CONCAT26(v684,CONCAT42(v683,CONCAT11(v682,v681)));
                  v696 = (char)(v359 >> 0x38);
                  v695 = (unsigned short)(v359 >> 0x28);
                  v694 = (unsigned int)(v359 >> 8);
                  v334 = v359;
                  v357 = (undefined7)(v664 >> 8);
                  v360 = v664;
                  v698 = v666;
                  v697 = v665;
                  v700 = v667;
                  v699 = v352;
                  *(unsigned long *)&v27[8] = v674;
                  *(unsigned long *)v27 = v673;
                  v704 = v671;
                  v706 = (undefined7)((unsigned long)v674 >> 8);
                  v345 = SUB164(*(unsigned __int128 *)v27,5);
                  v705 = (unsigned long)v673 >> 8;
                  v353[3] = (char)v673;
                  memcpy(&v353,&v672,3);
                  v371 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v507);
                  v414 = NULL;
                  if (CONCAT71(SUB87(v320,1),(char)v320) != 2)
                    v414 = (char *)&v320;
                  __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMs6_B14_INtB14_13FragmentIndexB1X_B2k_E14insert_aliasesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB48_7sources7from_fn6FromFnNCNvMso_B6_INtB6_5BTreeB11_B2k_E4iter0EEEs1_0ECs8hsSsqM5tuH_9delta_app(v371,v351,v380,&v334,1,v414);
                }
                else if (CONCAT71(v667,v352)) {
                  v416 = __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1b_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB19_8AliasKeyB22_EENtNtB7_9allocator12ArcAllocatorE4itemCs8hsSsqM5tuH_9delta_app(&v320);
                  if ((v416) && (!*(long *)(v416 + 0x18))) {
                    v380 = v508;
                    goto label_1009441a8;
                  }
                  v382 = (long *)CONCAT71(v667,v352);
                  if (v382) {
                    v416 = *v382;
                    *v382 = v416 + -1;
                    LORelease();
                    if (v416 == 1) {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(&v352);
                    }
                  }
                }
              }
            } while (v375 != v403);
          }
          else {
label_1009442bc:
            v380 = (long)v403 - (long)v375;
            if (v380) {
              v380 /= 0x78;
              v397 = (unsigned long *)&v375[1][8];
              do {
                v382 = (long *)*v397;
                if (v382) {
                  v416 = *v382;
                  *v382 = v416 + -1;
                  LORelease();
                  if (v416 == 1) {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v397);
                  }
                }
                v397 = &v397[0xf];
                v380 -= 1;
              } while (v380);
            }
          }
          if (v400)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v378,v400 * 0x78,8);
          v380 = *v387;
          memcpy(&v10,&v329,0x10);
        }
        else {
          if (!v611) {
            if ((CONCAT17(v613,v612) == SUB168(*(unsigned __int128 *)v17,1) && CONCAT17(v615,v614) == CONCAT17(v624,v623)) && v616 == v625) goto label_100943da8;
            goto label_100943db4;
          }
          if (CONCAT17(v615,v614) != CONCAT17(v624,v623) || CONCAT17(v613,v612) != SUB168(*(unsigned __int128 *)v17,1)) goto label_100943db4;
label_100943da8:
          if (v377 != (unsigned long *)*(unsigned long *)v329) goto label_100943db4;
        }
        memcpy(&v329,&v10,0x10);
        v387 = &v387[7];
        v377 = (unsigned long *)(v380 + (long)v377);
        memcpy(&v10,&v586,0x10);
      } while (v387 != v427);
      if (!v587) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953c160);
      }
      v400 = *(unsigned long *)&v586[8] + v587 * 0x38;
      v387 = (unsigned long *)(*(long *)(v400 + -0x30) + *(long *)(v400 + -0x38));
      *(unsigned __int128 *)v630 = *(char (*)[16])(v400 + -0x28);
      *(unsigned __int128 *)v631 = *(char (*)[16])(v400 + -0x18);
      v412 = *(char *)(v400 + -8);
      v629 = (undefined3)((unsigned int)*(unsigned int *)(v400 + -4) >> 8);
      v628._0_3_ = (undefined3)*(unsigned int *)(v400 + -7);
      ((char *)&v628)[3] = (char)*(unsigned int *)(v400 + -4);
      memcpy(&v22[1],&v591,7);
      v22[0] = v590;
      v22[8] = v592;
      memcpy(&v22[9],&v593,7);
      v633 = CONCAT35(v596,CONCAT41(v595,v594));
      v634 = v597;
      *(unsigned long *)&v632[8] = v589;
      *(unsigned long *)v632 = (unsigned long)v588;
label_100944e14:
      v418 = (long *)((long)v387 + -1);
label_100944e18:
      *(unsigned __int128 *)v25 = ZEXT816(8) << 0x40;
      v685 = NULL;
      v371 = *(unsigned long *)&v19[8];
      v427 = (unsigned long *)*(unsigned long *)&v19[8];
      if (v585) {
        v387 = (unsigned long *)(*(unsigned long *)&v19[8] + v585 * 7 * 8);
        v377 = (unsigned long *)*(unsigned long *)&v19[8];
        do {
          v382 = (long *)v329;
          v380 = *v377;
          v394 = (unsigned long *)v377[1];
          v645 = (undefined7)(v380 >> 8);
          v327 = v380;
          v358 = (undefined7)((unsigned long)v394 >> 8);
          v646 = (char)v394;
          v373 = v377[2];
          v648 = (undefined7)(v373 >> 8);
          v647 = v373;
          v650 = (undefined7)(v377[3] >> 8);
          v649 = v377[3];
          *(unsigned __int128 *)v10 = *(char (*)[16])&v377[4];
          v655 = SUB163(*(unsigned __int128 *)v10,0xd);
          v654 = SUB164(*(unsigned __int128 *)v10,9);
          v653 = SUB164(*(unsigned __int128 *)v10,5);
          v652 = SUB164(*(unsigned __int128 *)v10,1);
          v651 = SUB161(*(unsigned __int128 *)v10,0);
          v374 = *(char *)&v377[6];
          v6 = ((unsigned int *)v377)[0xd];
          v329._0_3_ = SUB43(*(unsigned int *)((long)v377 + 0x31),0);
          *(unsigned int *)&v329[3] = v6;
          if (v374 == '\x02') break;
          v696 = (char)(v380 >> 0x38);
          v695 = (unsigned short)(v380 >> 0x28);
          v694 = (unsigned int)(v380 >> 8);
          v353[3] = v374;
          memcpy(&v353,&v655,3);
          v345._0_3_ = (undefined3)((unsigned int)v6 >> 8);
          ((char *)&v705)[3] = (char)v6;
          v705 = CONCAT13(((char *)&v705)[3],v329._0_3_);
          memcpy(&v11[9],&v650,7);
          v11._0_9_ = *(void *)&v377[2];
          v390 = (unsigned long *)(v380 + (long)v394);
          v455 = v394;
          memcpy(&v456,&v10,0x10);
          v457 = v374;
          if (CARRY8(v380,(unsigned long)v394)) {
label_100945a24:
            v404 = '\a';
            goto label_100945618;
          }
          if ((__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20split_at_fragment_idCs8hsSsqM5tuH_9delta_app(&v332,&v360) & 0xff) == 2) {
            v404 = '\x03';
            goto label_100945618;
          }
          v320._1_7_ = (undefined7)((unsigned long)v390 >> 8);
          *(char *)&v320 = (char)v390;
          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20split_at_fragment_idCs8hsSsqM5tuH_9delta_app(&v332,&v320);
          if (CONCAT71(v543,v355)) { // branch-flip
            if (v549) goto label_1009459f4;
            v348 = NULL;
            v494 = &v355;
          }
          else {
            v348 = (long *)0x1;
            if (!v549)
              v348 = (long *)0x2;
            v494 = v549;
          }
          v495 = &v332;
          *(unsigned int *)&v34[0xc] = 0;
          memcpy(&v34,&v496[4],0xc);
          *(unsigned __int128 *)v496 = *(unsigned __int128 *)v34 << 0x20;
          v490 = 0;
          v367 = '\0';
          memset((char *)&v320 + 1,0,7);
          *(char *)&v320 = '\0';
          v491 = 0;
          v366 = 0;
          v365[1] = 0;
          v365[0] = 0;
          v493 = 0;
          v492 = 2;
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(&v320,&v360);
          if (v394 < v390) {
            v401 = v699;
            v400 = CONCAT71(v698,v697);
            v399 = CONCAT44(v703,v702);
            v416 = CONCAT17(v701,v700);
            do {
              if (!*(unsigned int *)v496) goto label_100945338;
              v384 = ZEXT48(*(unsigned int *)v496) << 3;
              v391 = &v356;
              v383 = v495;
              while( true ) {
                v398 = *(long *)v383;
                v392 = &v391[1];
                v380 = *v391;
                v373 = *(unsigned int *)(v398 + 0x228);
                if (*(unsigned int *)(v398 + 0x10) & 1) break;
                if (v373 <= v380) goto label_100945a30;
                v383 = (unsigned char *)(v398 + v380 * 8 + 0x230);
                v384 -= 8;
                v391 = v392;
                if (!v384) goto label_100945338;
              }
              if (v373 <= v380) goto label_10094560c;
              v382 = &v320;
              v398 += v380 * 0x68;
              if (((*(char *)(v398 + 0x268) == v374) && (*(long *)(v398 + 0x248) == v400)) && (*(unsigned char *)(v398 + 0x250) == v401)) {
                if (v401 & 1) { // branch-flip
                  if (*(long *)(v398 + 0x259) == v399 && *(long *)(v398 + 0x251) == v416) {
label_1009450cc:
                    if (*(unsigned long **)(v398 + 0x240) != v394) {
label_10094560c:
                      v404 = '\x03';
                      goto label_100945610;
                    }
                    v404 = '\a';
                    if (*(unsigned int *)(v398 + 0x230) & 1) goto label_100945610;
                    v380 = *(unsigned long *)(v398 + 0x238);
                    if ((unsigned long)((long)v390 - (long)v394) < v380) goto label_100945610;
                    v359 = *(unsigned long *)(v398 + 0x240);
                    v664 = *(unsigned long *)(v398 + 0x248);
                    v666 = (undefined7)((unsigned long)*(unsigned long *)(v398 + 0x250) >> 8);
                    v665 = (unsigned char)*(unsigned long *)(v398 + 0x250);
                    v667 = (undefined7)((unsigned long)*(unsigned long *)(v398 + 600) >> 8);
                    v352 = (unsigned char)*(unsigned long *)(v398 + 600);
                    *(unsigned __int128 *)v10 = *(char (*)[16])(v398 + 0x260);
                    v672 = SUB163(*(unsigned __int128 *)v10,0xd);
                    v671 = SUB164(*(unsigned __int128 *)v10,9);
                    v670 = SUB164(*(unsigned __int128 *)v10,5);
                    v669 = SUB164(*(unsigned __int128 *)v10,1);
                    v668 = SUB161(*(unsigned __int128 *)v10,0);
                    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE26effective_seal_at_fragmentCs8hsSsqM5tuH_9delta_app(&v333,&v323,&v359);
                    if (__RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan15parent_observedNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(a2,&v333)) {
                      v388 = v685;
                      v373 = *(unsigned long *)(v398 + 0x278);
                      if (*(unsigned long *)(v398 + 0x290) <= 1)
                        v373 = *(unsigned long *)(v398 + 0x290);
                      if (!v373) {
                        if (v365[0] & 1) goto label_100945a0c;
                        v373 = 0;
                        v391 = (unsigned long *)&((undefined8)*(unsigned long *)&v25[8])[(long)v685 * 4];
                        if ((v685) && (v391 != (unsigned long *)0x20))
                          v373 = v391[-3] - v391[-1];
                        v402 = CONCAT44(v491,v366);
                        v381 = v373 + v402;
                        if (CARRY8(v373,v402)) goto label_100945a0c;
                        v373 = v381 + v380;
                        if (CARRY8(v381,v380)) goto label_100945a0c;
                        if (v380) {
                          if (v685) { // branch-flip
                            if (v381 <= v391[-3]) { // branch-flip
                              v391[-3] = v373;
                              v391[-1] = v402;
                            }
                            else {
                              if (v685 == (long *)*(unsigned long *)v25)
                                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v25);
                              v391 = &(*(unsigned long **)&v25[8])[(long)v388 * 4];
                              *v391 = v381;
                              v391[1] = v373;
                              v391[2] = v402;
                              v391[3] = v402;
                              v685 = (long *)((long)v388 + 1);
                            }
                          }
                          else {
                            if (!(long *)*(unsigned long *)v25)
                              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(v25);
                            **(unsigned long **)&v25[8] = v381;
                            (*(unsigned long **)&v25[8])[1] = v373;
                            (*(unsigned long **)&v25[8])[2] = v402;
                            (*(unsigned long **)&v25[8])[3] = v402;
                            v685 = (long *)0x1;
                          }
                        }
                      }
                      v372 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1v_5delta7DeltaIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v495);
                      v4 = NULL;
                      if (v348 != (long *)0x2)
                        v4 = &v348;
                      __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB16_5delta7DeltaIdENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMNtB14_14content_spliceINtB14_13FragmentIndexB1R_B2e_E20delete_content_range0ECs8hsSsqM5tuH_9delta_app(v372,&v356,*(unsigned int *)v496,a3,1,v4);
                    }
                    v394 = (unsigned long *)(v380 + (long)v394);
                  }
                }
                else if ((*(long *)(v398 + 0x251) == CONCAT17(v701,v700) && *(long *)(v398 + 0x259) == CONCAT44(v703,v702)) && *(int *)(v398 + 0x261) == v704) goto label_1009450cc;
              }
              __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1b_5delta7DeltaIdENtB19_6LengthNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(&v320);
            } while (v394 < v390);
          }
          v377 = &v377[7];
        } while (v377 != v387);
      }
      if (v376)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v371,v376 * 0x38,8);
      if (v685) { // branch-flip
        v490 = SUB167(*(unsigned __int128 *)v25,9);
        v367 = SUB161(*(unsigned __int128 *)v25,8);
        v320._1_7_ = SUB167(*(unsigned __int128 *)v25,1);
        *(char *)&v320 = SUB161(*(unsigned __int128 *)v25,0);
        v365[1] = (unsigned int)((unsigned long)v685 >> 0x20);
        v365[0] = (unsigned int)v685;
        __RINvMs1_NtCs3D23YHuNlAj_7deltadb5patchINtB6_5PatchjE16compose_in_placeBA_ECs8hsSsqM5tuH_9delta_app(&v330,&v320);
      }
      else if (*(unsigned long *)v25)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v25[8],*(unsigned long *)v25 << 5,8);
      if ((*(unsigned long *)v586 != -1) && (*(unsigned long *)v586))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v586[8],*(unsigned long *)v586 * 0x38,8);
      v413 += 1;
      v422 -= 0xa0;
      v423 = &v423[0x14];
      v382 = v393;
      v426 = v410;
    } while (v393 != v409);
  }
  else {
label_100945680:
    v414 = &((char *)v406)[v405 - (long)v393];
    if (v414) {
      v413 = (unsigned long)v414 / 0xa0;
      v393 = &v393[4];
      do {
        if (v393[-4])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v393[-3],v393[-4] * 0x38,8);
        v376 = v393[-1];
        if (v376 != -1 && v376)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v393,v376 * 0x38,8);
        v393 = &v393[0x14];
        v413 -= 1;
      } while (v413);
    }
  }
  if (v379)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v406,v379 * 0xa0,8);
  memcpy(&v320,&v332,0x118);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(a1);
  memcpy(a1,&v320,0x118);
  v404 = v560;
  v382 = v330;
  v635 = v561;
  v637 = v563;
  v636 = v562;
  *(unsigned long *)&v21[8] = v564;
  *(unsigned long *)v21 = v328;
  v640 = (undefined7)((unsigned long)v564 >> 8);
  v639 = SUB168(*(unsigned __int128 *)v21,1);
  v638 = (char)v328;
  v642 = (undefined7)((unsigned long)v565 >> 8);
  v641 = (char)v565;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v323);
  v405 = v442;
  v379 = v441;
  v376 = v435;
  v542 = (undefined7)((unsigned long)v322 >> 8);
  v332 = v322;
  v543 = (undefined7)(v432 >> 8);
  v355 = v432;
  v545 = (undefined7)((unsigned long)v433 >> 8);
  v544 = (char)v433;
  v548 = SUB163(*(unsigned __int128 *)v434,5);
  v547 = SUB164(*(unsigned __int128 *)v434,1);
  v546 = SUB161(*(unsigned __int128 *)v434,0);
  v549 = (unsigned char *)*(unsigned long *)&v434[8];
  v566 = v437;
  v325 = v438;
  v567 = v439;
  v320._1_7_ = (undefined7)((unsigned long)v444 >> 8);
  *(char *)&v320 = (char)v444;
  v490 = v446;
  v367 = v445;
  v365[1] = (unsigned int)((unsigned long)v447 >> 0x20);
  v365[0] = (unsigned int)v447;
  v491 = (unsigned int)((unsigned long)v448 >> 0x20);
  v366 = v448;
  v348 = (long *)*(unsigned long *)v451;
  v494 = (unsigned char *)*(unsigned long *)&v451[8];
  v495 = (unsigned char *)*(unsigned long *)v452;
  memcpy((char *)&v356 + 1,&v454,7);
  *(char *)&v356 = v453;
  *(unsigned long *)v496 = (char[8])*(unsigned long *)&v452[8];
  v497 = v455;
  v493 = (unsigned int)((unsigned long)v449 >> 0x20);
  v492 = v449;
  ((unsigned int *)&v346)[1] = (unsigned int)((unsigned long)v450 >> 0x20);
  *(unsigned int *)&v346 = (unsigned int)v450;
  v8[8] = v461;
  *(unsigned long *)v8 = v460;
  memcpy(&v8[9],&v462,7);
  v500 = v463;
  v501 = v464;
  memcpy(&v7[1],&v458,7);
  v7[0] = v457;
  *(unsigned long *)&v7[8] = v459;
  memcpy(&v499,&v456,0x10);
  memcpy(&v498,&v11,0x10);
  if (v382 == (long *)0xffffffffffffffff) goto label_100945494;
  v23[7] = v636;
  memcpy(&v23,&v635,7);
  memcpy(&v23[8],&v637,7);
  v23[0xf] = v638;
  *(char (*)[16])((long)a0 + 0x11) = *(unsigned __int128 *)v23;
  *(unsigned long *)((long)a0 + 0x21) = v639;
  *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v641,v640);
  a0[6] = CONCAT71(v642,v641);
  *(char *)&a0[2] = v404;
  *a0 = 0;
  a0[1] = (unsigned long)v382;
  if (v443) {
    v410 = (unsigned long *)(v442 + 0x20);
    v400 = v443;
    do {
      if (2 <= *v410)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v410[-4],*v410 << 5,8);
      v410 = &v410[5];
      v400 -= 1;
    } while (v400);
  }
  if (v379)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v405,v379 * 0x28,8);
  if ((v376) && (2 <= v440))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v436,v440 << 5,8);
  return; // return-dupe
label_100943068:
  v404 = '\a';
label_100942c1c:
  v466 = v376;
  if (v376) {
    v382 = &v465[4];
    do {
      if (v382[-4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v382[-3],v382[-4] * 0x38,8);
      if (1 <= v382[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v382,v382[-1] * 0x38,8);
      v382 = &v382[0x14];
      v376 -= 1;
    } while (v376);
  }
  if (v321)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v465,v321 * 0xa0,8);
  while( true ) {
    v542 = (undefined7)((unsigned long)v322 >> 8);
    v332 = v322;
    v543 = (undefined7)(v432 >> 8);
    v355 = v432;
    v545 = (undefined7)((unsigned long)v433 >> 8);
    v544 = (char)v433;
    v548 = SUB163(*(unsigned __int128 *)v434,5);
    v547 = SUB164(*(unsigned __int128 *)v434,1);
    v546 = SUB161(*(unsigned __int128 *)v434,0);
    v549 = (unsigned char *)*(unsigned long *)&v434[8];
    v320._1_7_ = (undefined7)((unsigned long)v444 >> 8);
    *(char *)&v320 = (char)v444;
    v365[1] = (unsigned int)((unsigned long)v447 >> 0x20);
    v365[0] = (unsigned int)v447;
    v491 = (unsigned int)((unsigned long)v448 >> 0x20);
    v366 = v448;
    memcpy((char *)&v356 + 1,&v454,7);
    *(char *)&v356 = v453;
    v495 = (unsigned char *)*(unsigned long *)v452;
    *(unsigned long *)v496 = (char[8])*(unsigned long *)&v452[8];
    v493 = (unsigned int)((unsigned long)v449 >> 0x20);
    v492 = v449;
    ((unsigned int *)&v346)[1] = (unsigned int)((unsigned long)v450 >> 0x20);
    *(unsigned int *)&v346 = (unsigned int)v450;
    v348 = (long *)*(unsigned long *)v451;
    v494 = (unsigned char *)*(unsigned long *)&v451[8];
    v8[8] = v461;
    *(unsigned long *)v8 = v460;
    memcpy(&v8[9],&v462,7);
    memcpy(&v7[1],&v458,7);
    v7[0] = v457;
    *(unsigned long *)&v7[8] = v459;
label_100945494:
    v400 = v443;
    v405 = v442;
    v379 = v441;
    v413 = v440;
    v371 = v436;
    v376 = v435;
    v367 = v445;
    v490 = v446;
    v497 = v455;
    memcpy(&v498,&v11,0x10);
    memcpy(&v499,&v456,0x10);
    v500 = v463;
    v501 = v464;
    v566 = v437;
    v325 = v438;
    v567 = v439;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v389 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8);
    if (v389) break;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
label_1009459f4:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x109536de0);
label_100945a0c:
    v404 = '\a';
label_100945610:
    v393 = v425;
label_100945618:
    if (v424)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v427,v424 * 0x38,8);
    if (*(unsigned long *)v25)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v25[8],*(unsigned long *)v25 << 5,8);
    v424 = *(unsigned long *)v586;
    v409 = v421;
    v406 = v420;
    v379 = v419;
    v382 = v423;
    if ((unsigned long)(*(unsigned long *)v586 - 1) <= 0xfffffffffffffffd) {
      v371 = *(unsigned long *)&v586[8];
label_100945758:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v371,v424 * 0x38,8);
    }
label_10094576c:
    if (v409 != v393) {
      v413 = v422 / 0xa0;
      do {
        if (v382[-4])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v382[-3],v382[-4] * 0x38,8);
        v376 = v382[-1];
        if (v376 != -1 && v376)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v382,v376 * 0x38,8);
        v382 = &v382[0x14];
        v413 -= 1;
      } while (v413);
    }
    if (v379)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v406,v379 * 0xa0,8);
    if (v328)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v564,v328 << 4,8);
    if (v330)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v561,v560),(long)v330 << 5,8);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v323);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(&v332);
  }
  *v389 = CONCAT71(v542,v332);
  v389[1] = CONCAT71(v543,v355);
  v389[2] = CONCAT71(v545,v544);
  v389[3] = CONCAT35(v548,CONCAT41(v547,v546));
  v389[4] = (unsigned long)v549;
  v389[5] = v376;
  v389[6] = v371;
  v389[7] = v566;
  v389[8] = v325;
  v389[9] = v567;
  v389[10] = v413;
  v389[0xb] = v379;
  v389[0xc] = v405;
  v389[0xd] = v400;
  v389[0xe] = CONCAT71(SUB87(v320,1),(char)v320);
  v389[0xf] = CONCAT71(v490,v367);
  v389[0x10] = CONCAT44(v365[1],v365[0]);
  v389[0x11] = CONCAT44(v491,v366);
  v389[0x16] = (unsigned long)v495;
  v389[0x17] = *(unsigned long *)v496;
  v389[0x18] = v356;
  v389[0x19] = (unsigned long)v497;
  v389[0x12] = CONCAT44(v493,v492);
  v389[0x13] = CONCAT44(((unsigned int *)&v346)[1],(unsigned int)v346);
  v389[0x14] = (unsigned long)v348;
  v389[0x15] = (unsigned long)v494;
  *(char (*)[16])&v389[0x20] = *(unsigned __int128 *)v8;
  v389[0x22] = v500;
  v389[0x23] = v501;
  *(char (*)[16])&v389[0x1c] = *(unsigned __int128 *)v499;
  *(char (*)[16])&v389[0x1e] = *(unsigned __int128 *)v7;
  *(char (*)[16])&v389[0x1a] = *(unsigned __int128 *)v498;
  __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage3new(&v323,a3,(unsigned char)v404);
  v19[8] = v554;
  *(unsigned long *)v19 = v323;
  memcpy(&v19[9],&v555,7);
  v585 = v556;
  *(unsigned long *)v586 = *(unsigned long *)v38;
  v407 = (char)v340;
  v371 = *(unsigned long *)&v38[8];
  v376 = *(long *)(*(unsigned long *)&v38[8] + 0x68);
  if (v376) {
    v410 = (unsigned long *)(*(long *)(*(unsigned long *)&v38[8] + 0x60) + 0x20);
    do {
      if (2 <= *v410)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v410[-4],*v410 << 5,8);
      v410 = &v410[5];
      v376 -= 1;
    } while (v376);
  }
  if (*(long *)(v371 + 0x58))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v371 + 0x60),*(long *)(v371 + 0x58) * 0x28,8);
  if ((*(long *)(v371 + 0x28)) && (2 <= *(unsigned long *)(v371 + 0x50)))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v371 + 0x30),*(unsigned long *)(v371 + 0x50) << 5,8);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v371,0x120,8);
  a0[1] = *(unsigned long *)v19;
  a0[2] = *(unsigned long *)&v19[8];
  a0[3] = v585;
  a0[4] = *(unsigned long *)v586;
  a0[5] = (unsigned long)v389;
  *(char *)&a0[6] = v407;
  *a0 = 1;
  return;
label_100945a30:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v380,v373,0x10953b050);
label_100945750:
  v404 = '\a';
label_100945710:
  v420 = v406;
  v419 = v379;
  v382 = v423;
  if (!v376) goto label_10094576c;
  v371 = *(unsigned long *)&v19[8];
  goto label_100945758;
}
