// Generated c pseudocode; not original source.
// Address: 0x1055d86d4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtCshvfOvuTnwyl_21delta_remote_protocol13ServerMessageNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCselsIFnXOfRf_12delta_remote(char *a0,char *a1,char *a2,char *a3,char *a4,char *a5,char *a6,unsigned char a7,unsigned long a8) // return-dupe
{
  char v1 [2]; // d1 | q0 | q1 | stack - 0x389 | stack - 0x38a | stack - 0x38b | stack - 0x38c | stack - 0x390 | stack - 0x470 | stack - 0x580 | stack - 0xa0 | w8 | x22
  undefined7 v2; // stack - 0x57f | x8
  undefined7 v3; // x9
  char v4 [16]; // stack - 0x46f
  char v5 [16]; // stack - 0x46f
  char v6 [16]; // stack - 0x46f
  char v7 [16]; // stack - 0x46f | x1:x0
  unsigned long v8; // x13
  unsigned long v9; // x9
  unsigned int v10; // stack - 0x17c | stack - 0x39c | w20 | w21 | w23 | w9
  unsigned int v11; // stack - 0x397
  unsigned short v12; // stack - 0x393
  unsigned char v13; // stack - 0x178 | stack - 0x391
  unsigned char v14; // stack - 0x391
  unsigned int v15; // stack - 0x177
  unsigned char v16; // stack - 0x171 | stack - 0x5b9
  unsigned int v17; // stack - 0x170
  char *v18; // d0 | stack - 0x180 | stack - 0x568 | stack - 0x5f8 | w8 | x12 | x20 | x21 | x22 | x8 | x9
  char *v19; // stack - 0x5f0 | x0 | x9
  unsigned int v20; // stack - 0x19c | stack - 0x2a0 | stack - 0x57f | w8
  char v21 [7]; // stack - 0x2a0
  char *v22; // d0 | d1 | stack - 0x108 | stack - 0x17c | stack - 0x180 | stack - 0x200 | stack - 0x39c | stack - 0x3a0 | stack - 0x400 | stack - 0x500 | w20 | w21 | w23 | w8 | w9 | x0 | x20 | x22 | x23 | x8
  char *v23; // stack - 0x19c | stack - 0x3a0 | stack - 0x470 | stack - 0x580 | stack - 0x5fc | w10 | w8 | w9 | x1 | x13 | x20 | x22 | x26 | x8
  char v24 [17]; // stack - 0x28f
  char v25 [17]; // stack - 0x27a
  char *v26; // d0 | stack - 0x240 | stack - 0xc0
  char *v27; // d0 | stack - 0x108 | stack - 0x200 | w8
  char v28 [17]; // stack - 0x2b5
  char v29 [17]; // stack - 0x492
  char v30 [17]; // stack - 0x481
  unsigned int v31; // stack - 0x167 | stack - 0x1b0 | stack - 0x250 | w8
  char v32; // stack - 0x194 | stack - 0x218
  char v33 [17]; // stack - 0x269
  char *v34; // d0 | q1 | stack - 0x240 | stack - 0x3b8 | stack - 0x4b8 | stack - 0x5e0 | stack - 0xc0 | w8
  char *v35; // q0 | stack - 0x140 | stack - 0x150 | stack - 0x388 | stack - 0x448 | stack - 0x548 | stack - 0x628 | x0 | x2 | x27 | x8
  unsigned long v36; // x0 | x10
  unsigned long *v37; // x0
  char *v38; // stack - 0x1f8 | stack - 0x388 | stack - 0x3a0 | stack - 0x468 | stack - 0x578 | x0 | x14 | x16 | x20 | x21 | x23 | x25 | x28 | x8
  char *v39; // x1
  char *v40; // d1 | stack - 0x138 | stack - 0x148 | stack - 0x380 | stack - 0x440 | stack - 0x540 | stack - 0x630 | x0 | x1 | x8
  unsigned long *v41; // x1
  char v42; // stack - 0x109 | stack - 0x1e0 | stack - 0x501 | stack - 0x658 | w6 | w8
  char v43; // w8
  char *v44; // x9
  char *v45; // x9
  char *v46; // x9
  char *v47; // stack - 0x5f0 | stack - 0x610 | x9
  char *v48; // x9
  unsigned char v49; // w10
  unsigned char v50; // w10
  unsigned char v51; // stack - 0x119 | stack - 0x1c8 | stack - 0x21c | stack - 0x398 | stack - 0x511 | stack - 0x561 | stack - 0x570 | stack - 0x608 | w10 | w20 | w8
  unsigned char v52; // w10
  unsigned char v53; // w10
  unsigned char v54; // w10
  unsigned char v55; // w10
  unsigned char v56; // w10
  unsigned char v57; // w10
  unsigned char v58; // w10
  unsigned char v59; // w10
  unsigned char v60; // w10
  unsigned char v61; // w10
  unsigned char v62; // w10
  unsigned long v63; // x10
  unsigned long v64; // x10
  unsigned long v65; // stack - 0x660 | x11 | x23 | x24 | x6 | x9
  char *v66; // x12
  char *v67; // x12
  char *v68; // x12
  char *v69; // x12
  char *v70; // x12
  char *v71; // x13
  char *v72; // x13
  char *v73; // x13
  char *v74; // x13
  char *v75; // x13
  char *v76; // x13
  char *v77; // x13
  char *v78; // stack - 0x150 | stack - 0x299 | stack - 0x568 | stack - 0x578 | stack - 0x580 | stack - 0x620 | stack - 0x658 | x1 | x10 | x12 | x13 | x20 | x22 | x26 | x8
  char *v79; // x13
  char *v80; // x13
  char *v81; // x14
  char *v82; // x14
  char *v83; // x14
  char *v84; // x14
  char *v85; // x14
  char *v86; // x14
  char *v87; // x15
  char *v88; // x15
  char *v89; // x15
  char *v90; // x15
  char *v91; // d0 | stack - 0x148 | stack - 0x158 | stack - 0x450 | stack - 0x550 | stack - 0x578 | stack - 0x638 | x1 | x15 | x16 | x20 | x28 | x8 | x9
  char *v92; // x15
  char *v93; // x16
  char *v94; // x16
  char *v95; // x16
  char *v96; // x16
  char *v97; // x16
  char *v98; // x16
  char *v99; // x16
  char *v100; // x16
  char *v101; // x16
  char *v102; // x17
  char *v103; // x17
  char *v104; // x17
  char *v105; // x17
  char *v106; // x17
  char *v107; // x17
  char *v108; // x17
  char *v109; // x17
  char *v110; // x17
  char *v111; // x17
  char *v112; // x17
  char *v113; // x17
  char *v114; // x17
  char *v115; // x17
  char *v116; // stack - 0x568 | x20
  unsigned int v117; // stack - 0x390 | stack - 0x397 | w21 | w26
  int v118; // stack - 0x39c | w20 | w21 | w22 | w23
  char *v119; // stack - 0x3a0 | stack - 0x470 | stack - 0x568 | stack - 0x578 | stack - 0x580 | x22
  char *v120; // stack - 0x220 | stack - 0x380 | stack - 0x3a0 | x0 | x12 | x20 | x23
  unsigned long v121; // stack - 0xa8 | x11 | x24
  unsigned int v122; // stack - 0x17c | stack - 0x39c | w20 | w25 | w9
  char *v123; // q1 | stack - 0x3e8 | stack - 0x4e8 | stack - 0x580 | stack - 0xf0 | x1 | x13 | x20 | x26
  unsigned long v124; // stack - 0x610 | x11 | x24 | x26 | x8
  char *v125; // d0 | stack - 0x3e0 | stack - 0x4e0 | stack - 0x5c0 | stack - 0xe8 | x0 | x27
  char *v126; // d1 | stack - 0x3c0 | stack - 0x4c0 | stack - 0x578 | stack - 0xc8 | x16 | x20 | x28
  char *v127; // stack - 0x388 | stack - 0x640 | x2 | x8
  char *v128; // stack - 0x578 | stack - 0x610 | x15 | x20 | x9
  char *v129; // stack - 0x578 | stack - 0x5e8 | stack - 0x608 | x14 | x20 | x23 | x8
  unsigned char v130; // stack - 0x168 | stack - 0x178 | stack - 0x568 | stack - 0x570 | stack - 0x57f | stack - 0x5fc | w11 | w8 | w9
  char *v131; // stack - 0x388 | stack - 0x3a0 | stack - 0x460 | stack - 0x578 | stack - 0x5f8 | x0 | x12 | x20 | x23 | x8
  char *v132; // stack - 0x5e8 | stack - 0x608 | x1 | x8
  unsigned long v133; // d0 | q0 | stack - 0x238 | stack - 0x3b0 | stack - 0x4b0 | stack - 0x5d8 | stack - 0xb8
  unsigned long v134; // q0 | stack - 0x230 | stack - 0x3a8 | stack - 0x4a8 | stack - 0x5d0 | stack - 0xb0 | x8 | x9
  unsigned char v135; // stack - 0x178 | stack - 0x5c0
  unsigned short v136; // stack - 0x5bf
  unsigned int v137; // stack - 0x17c | stack - 0x59d | stack - 0x5bd | w8
  unsigned char v138; // stack - 0x171 | stack - 0x219 | stack - 0x4d0 | stack - 0x5b9
  unsigned char v139; // stack - 0x218 | stack - 0x5b8
  undefined6 v140; // stack - 0x5b7
  char v141; // stack - 0x211 | stack - 0x4c8 | stack - 0x5b1 | stack - 0xd0
  undefined7 v142; // stack - 0x210 | stack - 0x4c7 | stack - 0x5b0 | stack - 0xcf
  unsigned int v143; // stack - 0x118 | stack - 0x1d8 | stack - 0x510 | stack - 0x5a0 | w8 | w9
  undefined3 v144; // stack - 0x114 | stack - 0x1d4 | stack - 0x59c
  unsigned int v145; // stack - 0x128 | stack - 0x1c0 | stack - 0x520 | stack - 0x598 | w8 | w9
  undefined3 v146; // stack - 0x1bc | stack - 0x594
  unsigned int v147; // stack - 0x170 | stack - 0x588 | w10 | w9
  char *v148; // stack - 0x299 | stack - 0x468 | stack - 0x578 | stack - 0x608 | stack - 0x610 | stack - 0x658 | w21 | x12 | x14 | x16 | x20 | x22 | x23 | x25 | x28 | x5 | x8 | x9
  unsigned char v149; // stack - 0x570 | stack - 0x608 | w10 | w11 | w21 | w8
  unsigned int v150; // stack - 0x56f | w9
  unsigned short v151; // stack - 0x56b | w9
  char v152; // stack - 0x569
  unsigned char v153; // stack - 0x178 | stack - 0x398 | stack - 0x568 | stack - 0x5fc | w11 | w8
  unsigned int v154; // stack - 0x177 | stack - 0x220 | stack - 0x397 | stack - 0x567 | w8
  unsigned short v155; // stack - 0x173 | stack - 0x21c | stack - 0x393 | stack - 0x563 | w8
  unsigned char v156; // stack - 0x171 | stack - 0x391 | stack - 0x561 | w14 | w20
  char v157 [16]; // q0 | stack - 0x460 | stack - 0x560 | x13 | x2
  char *v158; // d0 | stack - 0x450 | stack - 0x550 | x16
  char *v159; // q0 | stack - 0x448 | stack - 0x548 | x0
  char *v160; // d1 | stack - 0x440 | stack - 0x540 | x1
  char *v161; // q1 | stack - 0x438 | stack - 0x538 | x17
  char *v162; // d1 | stack - 0x430 | stack - 0x530 | x4
  char *v163; // q1 | stack - 0x428 | stack - 0x528 | x3
  unsigned int v164; // stack - 0x520 | w9
  unsigned int v165; // stack - 0x51c
  undefined7 v166; // stack - 0x518
  unsigned char v167; // stack - 0x511 | w10
  unsigned int v168; // stack - 0x510 | w9
  unsigned int v169; // stack - 0x50c
  undefined7 v170; // stack - 0x508
  char v171; // stack - 0x501 | w6
  char *v172; // d0 | d1 | stack - 0x400 | stack - 0x500
  unsigned long v173; // q0 | q1 | stack - 0x398 | stack - 0x3f8 | stack - 0x4f8
  unsigned long v174; // d1 | stack - 0x390 | stack - 0x3f0 | stack - 0x4f0 | x9
  char *v175; // q1 | stack - 0x3e8 | stack - 0x4e8 | x26
  char *v176; // d0 | stack - 0x3e0 | stack - 0x4e0 | x27
  unsigned char v177; // stack - 0x4d8 | w23
  undefined7 v178; // stack - 0x4d7
  unsigned char v179; // stack - 0x4d0
  undefined7 v180; // stack - 0x4cf
  char v181; // stack - 0x4c8
  undefined7 v182; // stack - 0x4c7
  char *v183; // d1 | stack - 0x3c0 | stack - 0x4c0 | x28
  char *v184; // d0 | q1 | stack - 0x3b8 | stack - 0x4b8
  unsigned long v185; // d0 | q0 | stack - 0x3b0 | stack - 0x4b0
  unsigned long v186; // q0 | stack - 0x3a8 | stack - 0x4a8 | x9
  char v187; // stack - 0x27c | stack - 0x2a2 | stack - 0x46e | stack - 0x57d | w8
  char v188 [13]; // stack - 0x46d
  char *v189; // stack - 0x388 | stack - 0x468 | stack - 0x578 | x25
  char v190 [16]; // d1 | q0 | q1 | stack - 0x458 | stack - 0x460 | stack - 0x88 | stack - 0x90
  char *v191; // d0 | stack - 0x370 | stack - 0x450
  char *v192; // q0 | stack - 0x368 | stack - 0x448
  char *v193; // d1 | stack - 0x360 | stack - 0x440
  char *v194; // q1 | stack - 0x358 | stack - 0x438
  char *v195; // d1 | stack - 0x350 | stack - 0x430
  char *v196; // q1 | stack - 0x348 | stack - 0x428
  unsigned long v197; // d0 | stack - 0x340 | stack - 0x420 | stack - 0x520
  unsigned long v198; // q0 | stack - 0x338 | stack - 0x418 | stack - 0x518
  unsigned long v199; // d0 | stack - 0x330 | stack - 0x410 | stack - 0x510
  unsigned long v200; // q0 | stack - 0x328 | stack - 0x408 | stack - 0x508
  char *v201; // d1 | stack - 0x320 | stack - 0x400
  unsigned long v202; // q1 | stack - 0x318 | stack - 0x3f8
  unsigned long v203; // d1 | stack - 0x310 | stack - 0x3f0
  char *v204; // q1 | stack - 0x308 | stack - 0x3e8
  char *v205; // d0 | stack - 0x300 | stack - 0x3e0
  unsigned long v206; // q0 | stack - 0x2f8 | stack - 0x3d8 | stack - 0x4d8
  unsigned long v207; // d0 | stack - 0x2f0 | stack - 0x3d0 | stack - 0x4d0
  unsigned long v208; // q0 | stack - 0x2e8 | stack - 0x3c8 | stack - 0x4c8
  char *v209; // d1 | stack - 0x2e0 | stack - 0x3c0
  char *v210; // q1 | stack - 0x2d8 | stack - 0x3b8
  unsigned long v211; // d0 | stack - 0x2d0 | stack - 0x3b0
  unsigned long v212; // q0 | stack - 0x2c8 | stack - 0x3a8
  unsigned char v213; // stack - 0x178 | stack - 0x398 | w24
  unsigned int v214; // stack - 0x177 | stack - 0x397 | w8
  unsigned short v215; // stack - 0x173 | stack - 0x393 | w8
  unsigned char v216; // stack - 0x171 | stack - 0x391
  unsigned int v217; // stack - 0x170 | stack - 0x390 | stack - 0x588 | w10 | w26 | w9
  unsigned char v218; // stack - 0x16c | stack - 0x38c | w10
  unsigned char v219; // stack - 0x16b | stack - 0x38b | w8
  char v220; // stack - 0x16a | stack - 0x38a
  unsigned char v221; // stack - 0x169 | stack - 0x389 | stack - 0x608 | w8
  char *v222; // stack - 0x1f8 | stack - 0x299 | stack - 0x388 | stack - 0x3a0 | stack - 0x468 | stack - 0x578 | stack - 0x580 | stack - 0x5f8 | stack - 0x608 | stack - 0x610 | stack - 0x628 | stack - 0x658 | x0 | x12 | x14 | x16 | x20 | x21 | x22 | x23 | x25 | x28 | x5 | x8 | x9
  char *v223; // stack - 0x220 | stack - 0x380 | stack - 0x630 | x1 | x23 | x8
  char *v224; // stack - 0x378 | stack - 0x618 | x17 | x8
  char *v225; // d0 | stack - 0x370
  char *v226; // q0 | stack - 0x368
  char *v227; // d1 | stack - 0x360
  char *v228; // q1 | stack - 0x358
  char *v229; // d1 | stack - 0x350
  char *v230; // q1 | stack - 0x348
  unsigned long v231; // d0 | stack - 0x340
  unsigned long v232; // q0 | stack - 0x338
  unsigned long v233; // d0 | stack - 0x330
  unsigned long v234; // q0 | stack - 0x328
  char *v235; // d1 | stack - 0x320
  unsigned long v236; // q1 | stack - 0x318
  unsigned long v237; // d1 | stack - 0x310
  char *v238; // q1 | stack - 0x308
  char *v239; // d0 | stack - 0x300
  unsigned long v240; // q0 | stack - 0x2f8
  unsigned long v241; // d0 | stack - 0x2f0
  unsigned long v242; // q0 | stack - 0x2e8
  char *v243; // d1 | stack - 0x2e0
  char *v244; // q1 | stack - 0x2d8
  unsigned long v245; // d0 | stack - 0x2d0
  unsigned long v246; // q0 | stack - 0x2c8
  unsigned short v247; // stack - 0x2a4 | stack - 0x470 | stack - 0x57f | w8
  char v248; // stack - 0x2a2 | stack - 0x46e | stack - 0x57d | w8
  char v249; // stack - 0x299
  unsigned short v250; // stack - 0x27e | stack - 0x470 | stack - 0x57f | w8
  char v251; // stack - 0x27c | stack - 0x46e | stack - 0x57d | w8
  unsigned int v252; // stack - 0x250 | stack - 0x258 | stack - 0x397 | w8
  unsigned short v253; // stack - 0x24c | stack - 0x254 | stack - 0x393 | w8
  unsigned int v254; // stack - 0x167 | stack - 0x177 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x220 | stack - 0x250 | stack - 0x258 | stack - 0x397 | stack - 0x567 | stack - 0x56f | stack - 0x5e0 | w10 | w8 | w9
  unsigned short v255; // stack - 0x163 | stack - 0x173 | stack - 0x1ac | stack - 0x1b4 | stack - 0x24c | stack - 0x254 | stack - 0x393 | stack - 0x56b | stack - 0x5dc | w10 | w8 | w9
  unsigned int v256; // stack - 0x248 | stack - 0x580 | stack - 0x7f | w8
  undefined3 v257; // stack - 0x244 | stack - 0x57c | stack - 0x7b
  unsigned long v258; // q0 | stack - 0x238 | stack - 0xb8
  unsigned long v259; // stack - 0x230 | stack - 0xb0 | x8
  unsigned int v260; // stack - 0x220 | stack - 0x250 | stack - 0x567 | stack - 0x57e | w10 | w8
  unsigned char v261; // stack - 0x21c | w10
  char v262; // stack - 0x21b
  char v263; // stack - 0x21a
  unsigned char v264; // stack - 0x219
  unsigned char v265; // stack - 0x159 | stack - 0x218 | w14 | w8
  unsigned short v266; // stack - 0x217
  unsigned int v267; // stack - 0x215
  char v268; // stack - 0x211 | stack - 0xd0
  undefined7 v269; // stack - 0x210 | stack - 0xcf
  char *v270; // q0 | stack - 0x100 | stack - 0x1f8 | stack - 0x398 | x20
  unsigned long v271; // stack - 0x1f0 | stack - 0x390 | stack - 0xf8 | x8
  char v272; // stack - 0x1e8
  undefined7 v273; // stack - 0x1e7
  char v274; // stack - 0x109 | stack - 0x1e0 | w6 | w8
  unsigned int v275; // stack - 0x118 | stack - 0x1d8 | stack - 0x5a0 | w8
  undefined3 v276; // stack - 0x114 | stack - 0x1d4
  char v277; // stack - 0x121 | stack - 0x1d0
  undefined7 v278; // stack - 0x120 | stack - 0x1cf
  unsigned char v279; // stack - 0x119 | stack - 0x1c8 | w10 | w8
  unsigned int v280; // stack - 0x128 | stack - 0x1c0 | stack - 0x598 | w8
  undefined3 v281; // stack - 0x1bc
  unsigned int v282; // stack - 0x177 | stack - 0x1b8 | w8
  unsigned short v283; // stack - 0x173 | stack - 0x1b4 | w8
  unsigned short v284; // stack - 0x163 | stack - 0x1ac | stack - 0x24c | w8 | w9
  undefined3 v285; // stack - 0x198
  unsigned short v286; // stack - 0x193 | stack - 0x217
  unsigned int v287; // stack - 0x191 | stack - 0x215 | stack - 0x57c | stack - 0x595 | w8
  unsigned char v288; // stack - 0x178 | stack - 0x398 | stack - 0x5fc | w11 | w21 | w8
  unsigned int v289; // stack - 0x177 | stack - 0x397 | w23 | w8
  unsigned short v290; // stack - 0x173 | stack - 0x393 | w26 | w8
  unsigned char v291; // stack - 0x171 | stack - 0x391 | stack - 0x5b9 | w24
  unsigned int v292; // stack - 0x170 | stack - 0x588 | w10 | w9
  unsigned char v293; // stack - 0x16c | w10
  unsigned char v294; // stack - 0x16b | w8
  char v295; // stack - 0x16a
  unsigned char v296; // stack - 0x169 | stack - 0x608 | w14 | w8
  unsigned char v297; // stack - 0x168 | stack - 0x5fc | w11 | w8
  unsigned int v298; // stack - 0x167 | stack - 0x1b0 | w8 | w9
  unsigned short v299; // stack - 0x163 | stack - 0x1ac | w8 | w9
  unsigned char v300; // stack - 0x161 | w15
  undefined7 v301; // stack - 0x160
  unsigned char v302; // stack - 0x159 | stack - 0x218 | w14 | w8
  char *v303; // stack - 0x158 | stack - 0x638 | stack - 0x640 | x1 | x16 | x2 | x8 | x9
  char *v304; // stack - 0x150 | stack - 0x620 | stack - 0x628 | x0 | x10 | x13 | x2 | x8
  char *v305; // stack - 0x148 | stack - 0x630 | stack - 0x638 | x0 | x1 | x16 | x8
  char *v306; // q1 | stack - 0x130 | stack - 0x140 | stack - 0x378 | stack - 0x438 | stack - 0x538 | stack - 0x618 | stack - 0x628 | x0 | x17 | x8
  char *v307; // stack - 0x138 | stack - 0x630 | stack - 0x650 | x1 | x4 | x8 | x9
  char *v308; // stack - 0x130 | stack - 0x618 | stack - 0x648 | x17 | x3 | x8
  unsigned int v309; // stack - 0x128 | w8
  unsigned int v310; // stack - 0x124
  undefined7 v311; // stack - 0x120
  unsigned char v312; // stack - 0x119 | w8
  unsigned int v313; // stack - 0x118 | w8
  undefined3 v314; // stack - 0x114
  unsigned long v315; // stack - 0x111 | stack - 0x1e8 | x8
  char v316; // stack - 0x109 | w8
  char *v317; // d0 | stack - 0x108
  char *v318; // q0 | stack - 0x100
  unsigned long v319; // stack - 0xf8 | x8
  char *v320; // stack - 0xf0 | x26
  char *v321; // stack - 0xe8 | x27
  unsigned char v322; // stack - 0xe0 | w23
  unsigned long v323; // d0 | stack - 0x220 | stack - 0xdf
  undefined7 v324; // stack - 0xd7
  char v325; // stack - 0xd0
  undefined7 v326; // stack - 0xcf
  char *v327; // stack - 0xc8 | x28
  char *v328; // d0 | stack - 0xc0
  unsigned long v329; // q0 | stack - 0xb8
  unsigned long v330; // stack - 0xb0 | x8
  unsigned long v331; // stack - 0xa8 | x24
  char v332 [16]; // q0 | stack - 0xa0
  unsigned long v333; // d1 | stack - 0x460 | stack - 0x90
  unsigned long v334; // q1 | stack - 0x458 | stack - 0x88
  unsigned char v335; // stack - 0x80 | w20
  unsigned int v336; // stack - 0x7f | w8
  undefined3 v337; // stack - 0x7b
  
  v65 = a7;
  v19 = a1;
  v132 = a2;
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECselsIFnXOfRf_12delta_remote(&v18,&v19);
  v42 = (char)v65;
  if (v294 == 2) {
    v38 = (char *)v18;
    goto label_1055da43c;
  }
  v122 = (unsigned int)&v20;
  v147 = v292;
  if (v293 <= 0xe) {
    v125 = v21;
    v120 = (char *)&v22;
    v116 = (char *)&v23;
    switch(v293) {
      case 0:
        if (!(v294 & 1)) {
          v22 = (char *)((unsigned long)v22 & 0xffffffffffffff00);
          __RINvXsN_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_13HistoryDeltasNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,&v22);
          v156 = v291;
          v155 = v290;
          v154 = v289;
          v153 = v288;
          v116 = (char *)CONCAT17(v291,CONCAT25(v290,CONCAT41(v289,v288)));
          if (v18 != (char **)0xffffffffffffffff) {
            v43 = 0;
            v131 = (char *)CONCAT17(v296,CONCAT16(v295,CONCAT15(v294,CONCAT14(v293,v292))));
            v254 = v298;
            v255 = v299;
            v128 = (char *)CONCAT71(v301,v300);
            v129 = (char *)(unsigned long)v302;
            v117 = (unsigned int)CONCAT41(v289,v288) & 0xff;
            v47 = (char *)((unsigned long)v116 >> 8);
            a5 = (char *)CONCAT44(v310,v309);
            v35 = v306;
            v40 = v307;
            a3 = v303;
            v78 = v304;
            v91 = v305;
            v306 = v308;
            v119 = (char *)v18;
            v130 = v297;
            v51 = v49;
            goto label_1055d9474;
          }
          v189 = (char *)0x24;
          *(char **)v1 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
          v22 = v1;
          v216 = 0;
          v215 = 0;
          v214 = 0x1056540;
          v213 = 0x1c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v23,0x109417ff5,&v22);
          v22 = (char *)0xffffffffffffffff;
          v37 = &v23;
          v41 = &v22;
label_1055da434:
          v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v37,v41);
          goto label_1055da43c;
        }
        break;
      case 1:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v122 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else {
            v116 = (char *)(unsigned long)((unsigned int *)&v22)[1];
            if (((unsigned int *)&v22)[1]) { // branch-flip
              v27 = (char *)((unsigned long)v27 & 0xffffffffffffff00);
              __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v27);
              if ((char)v23 != '\x01') { // branch-flip
                v34._0_6_ = (undefined6)((unsigned long)v23 >> 0x10);
                if (v122 == 1) {
                  v38 = (char *)__RNCINvXs3f_CshvfOvuTnwyl_21delta_remote_protocolNtB9_15HistoryPresenceNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0CselsIFnXOfRf_12delta_remote();
                  goto label_1055d9fec;
                }
                v130 = ((unsigned char *)&v23)[1];
                v129 = (char *)(unsigned long)v149;
                v128 = v148;
                v6[0xf] = 0;
                memcpy(&v6,&v1[1],0xf);
                *(unsigned __int128 *)v1 = *(unsigned __int128 *)v6 << 8;
                *(unsigned __int128 *)v7 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,v1);
                v38 = v148;
                v119 = v23;
                v40 = SUB168(*(unsigned __int128 *)v7,8);
                v35 = SUB168(*(unsigned __int128 *)v7,0);
                v42 = (char)v65;
                if (v23 != (char *)0xffffffffffffffff) {
                  v131 = (char *)CONCAT17(v152,CONCAT25(v151,CONCAT41(v150,v149)));
                  v78 = v73;
                  v91 = v95;
                  v306 = v105;
                  v51 = v52;
                  if (3 <= v122) {
                    v116 = (char *)(unsigned long)(v122 - 2);
                    do {
                      *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                      v40 = SUB168(*(unsigned __int128 *)v7,8);
                      v38 = SUB168(*(unsigned __int128 *)v7,0);
                      v42 = (char)v65;
                      if (v38) {
                        if (v119)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v148,(long)v119 << 4,1);
                        goto label_1055d9fec;
                      }
                      v122 = (int)v116 - 1;
                      v116 = (char *)(unsigned long)v122;
                      v35 = NULL;
                      v78 = v74;
                      v91 = v96;
                      v306 = v106;
                      v51 = v53;
                    } while (v122);
                  }
                  v254 = (unsigned int)v34;
                  v255 = ((unsigned short *)&v34)[2];
                  v117 = (unsigned int)v148 & 0xff;
                  v47 = (char *)((unsigned long)v148 >> 8);
                  v43 = 1;
label_1055d9644:
                  v122 = (unsigned int)v148;
                  goto label_1055d9474;
                }
                v26 = (char *)0x10911790c;
                v258 = 0x26;
                v18 = &v26;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109415458,&v18);
                v222 = v38;
              }
              else {
                v26 = (char *)0x109117625;
                v258 = 0x1b;
                v18 = &v26;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
                v222 = v148;
                v18 = (char **)0xffffffffffffffff;
                v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
                v23 = (char *)0x10911790c;
                v148 = (char *)0x26;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                v18 = (char **)&v23;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
                v222 = v38;
              }
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
            }
            else {
              v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
            }
          }
label_1055d9fec:
          v36 = 0x109417fa6;
label_1055da380:
          v18 = (unsigned long *)&v23;
          v148 = (char *)0x24;
          v23 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
label_1055da384:
          v291 = 0;
          v290 = 0;
          v289 = 0x1056540;
          v288 = 0x1c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,v36,&v18);
          v222 = v38;
label_1055da42c:
          v18 = (char **)0xffffffffffffffff;
          v37 = &v22;
          v41 = &v18;
          goto label_1055da434;
        }
        break;
      case 5:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          if ((char)v22 != '\xff') {
label_1055d9708:
            v18 = (unsigned long)CONCAT44(((unsigned int *)&v22)[1],CONCAT31((undefined3)((unsigned long)v22 >> 8),(char)v22));
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
            goto label_1055da43c;
          }
          v10 = ((unsigned int *)&v22)[1];
          v23 = (char *)0xffffffffffffffff;
          if (((unsigned int *)&v22)[1]) { // branch-flip
            v29[0] = 0;
            __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v27,&v19,v29);
            if ((int)v27 != 1) {
              v122 = (unsigned long)v27 >> 0x20;
              if (v10 != 1) {
                v30[0] = 0;
                __RINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB7_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,v30);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyNtB5_5ErrorEINtB5_7ContextB1a_B21_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9v_B1c_NtB1c_13ServerMessageNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0ECselsIFnXOfRf_12delta_remote(&v22,&v18);
                v119 = v22;
                v38 = (char *)CONCAT17(v216,CONCAT25(v215,CONCAT41(v214,v213)));
                if (v22 == (char *)0xffffffffffffffff) goto label_1055d9b78;
                v207 = v241;
                v208 = v242;
                v209 = v243;
                v210 = v244;
                v211 = v245;
                v212 = v246;
                v199 = v233;
                v200 = v234;
                v201 = v235;
                v202 = v236;
                v203 = v237;
                v204 = v238;
                v205 = v239;
                v206 = v240;
                v191 = v225;
                v192 = v226;
                v193 = v227;
                v194 = v228;
                v195 = v229;
                v196 = v230;
                v197 = v231;
                v198 = v232;
                v1[4] = v218;
                *(unsigned int *)v1 = v217;
                v1[5] = v219;
                v1[6] = v220;
                v1[7] = v221;
                v189 = v222;
                *(unsigned long *)&v190[8] = (unsigned long)v224;
                *(unsigned long *)v190 = (unsigned long)v223;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyEECselsIFnXOfRf_12delta_remote(&v23);
                v23 = v119;
                v180 = (undefined7)((unsigned long)v207 >> 8);
                v179 = v207;
                v182 = (undefined7)((unsigned long)v208 >> 8);
                v181 = (char)v208;
                v183 = v209;
                v184 = v210;
                v185 = v211;
                v186 = v212;
                v169 = (unsigned int)((unsigned long)v199 >> 0x20);
                v168 = (unsigned int)v199;
                v171 = (char)((unsigned long)v200 >> 0x38);
                v170 = (undefined7)v200;
                v172 = v201;
                v173 = v202;
                v174 = v203;
                v175 = v204;
                v176 = v205;
                v178 = (undefined7)((unsigned long)v206 >> 8);
                v177 = v206;
                v158 = v191;
                v159 = v192;
                v160 = v193;
                v161 = v194;
                v162 = v195;
                v163 = v196;
                v165 = (unsigned int)((unsigned long)v197 >> 0x20);
                v164 = (unsigned int)v197;
                v167 = (unsigned long)v198 >> 0x38;
                v166 = (undefined7)v198;
                v152 = SUB161(*(unsigned __int128 *)v1,7);
                v151 = SUB162(*(unsigned __int128 *)v1,5);
                v150 = SUB164(*(unsigned __int128 *)v1,1);
                v149 = SUB161(*(unsigned __int128 *)v1,0);
                v156 = SUB161(*(unsigned __int128 *)v1,0xf);
                v155 = SUB162(*(unsigned __int128 *)v1,0xd);
                v154 = SUB164(*(unsigned __int128 *)v1,9);
                v153 = SUB161(*(unsigned __int128 *)v1,8);
                memcpy(&v157,&v190,0x10);
                v148 = v38;
                if (3 <= v10) {
                  v118 = v10 - 2;
                  do {
                    v38 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                    if (v38) goto label_1055d9b78;
                    v118 -= 1;
                  } while (v118);
                }
              }
              if (v23 != (char *)0xffffffffffffffff) {
                v254 = v150;
                v255 = v151;
                v128 = (char *)CONCAT26(v155,CONCAT42(v154,CONCAT11(v153,v152)));
                v129 = (char *)(unsigned long)v156;
                v146 = (undefined3)v165;
                v145 = v164;
                a6 = (char *)CONCAT71(v166,((char *)&v165)[3]);
                v144 = (undefined3)v169;
                v143 = v168;
                a8 = CONCAT71(v170,((char *)&v169)[3]);
                v221 = (unsigned long)v174 >> 0x38;
                v220 = (char)((unsigned long)v174 >> 0x30);
                v219 = (unsigned long)v174 >> 0x28;
                v218 = (unsigned long)v174 >> 0x20;
                v217 = v174;
                v22 = v172;
                v216 = (unsigned long)v173 >> 0x38;
                v215 = (unsigned long)v173 >> 0x28;
                v214 = (unsigned long)v173 >> 8;
                v213 = v173;
                v120 = (char *)(unsigned long)v177;
                v142 = v182;
                v138 = v179;
                v137 = (unsigned int)((undefined7)v178 >> 0x18);
                v136 = (unsigned short)((undefined7)v178 >> 8);
                v135 = (unsigned char)v178;
                v141 = v181;
                v140 = (undefined6)((undefined7)v180 >> 8);
                v139 = (unsigned char)v180;
                v134 = v186;
                v117 = (unsigned int)v23 & 0xff;
                v47 = (char *)((unsigned long)v23 >> 8);
                v43 = 2;
                v34 = v184;
                v133 = v185;
                v35 = v159;
                v40 = v160;
                a3 = (char *)*(unsigned long *)v157;
                a4 = v163;
                a5 = v162;
                v131 = v148;
                v78 = (char *)*(unsigned long *)&v157[8];
                v91 = v158;
                v306 = v161;
                v123 = v175;
                v125 = v176;
                v126 = v183;
                v130 = v149;
                v51 = v167;
                v42 = v171;
                goto label_1055d9474;
              }
              v38 = (char *)__RNCINvXs9v_CshvfOvuTnwyl_21delta_remote_protocolNtB9_13ServerMessageNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0CselsIFnXOfRf_12delta_remote();
              goto label_1055da43c;
            }
            v38 = v270;
            v189 = (char *)0x24;
            *(char **)v1 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
            v18 = (char *)v1;
            v291 = 0;
            v290 = 0;
            v289 = 0x1056540;
            v288 = 0x1c;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109414d98,&v18);
            v222 = v38;
            v18 = (char **)0xffffffffffffffff;
            v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
          }
          else {
            v38 = (char *)__RNCINvXs9v_CshvfOvuTnwyl_21delta_remote_protocolNtB9_13ServerMessageNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0CselsIFnXOfRf_12delta_remote();
          }
label_1055d9b78:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyEECselsIFnXOfRf_12delta_remote(&v23);
          goto label_1055da43c;
        }
        break;
      case 7:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          if ((char)v22 != '\xff') goto label_1055d9708;
          v118 = ((int *)&v22)[1];
          if (!((int *)&v22)[1]) {
label_1055d977c:
            v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
            goto label_1055da43c;
          }
          v28[0] = 0;
          *(unsigned __int128 *)v7 = __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,v28);
          v40 = SUB168(*(unsigned __int128 *)v7,8);
          v35 = SUB168(*(unsigned __int128 *)v7,0);
          if ((char)v23 != '\x01') {
            v247 = *(unsigned short *)((char *)&v23 + 1);
            v248 = ((char *)&v23)[3];
            v122 = (unsigned long)v23 >> 0x20;
            v117 = v149;
            v47 = v45;
            v36 = v63;
            v131 = v67;
            v78 = v71;
            v129 = v82;
            v128 = v88;
            v91 = v93;
            v306 = v103;
            do {
              v42 = (char)v65;
              v51 = v36;
              v118 -= 1;
              if (!v118) {
                v187 = v248;
                *(unsigned short *)v1 = (char[2])v247;
                v43 = 3;
                v116 = NULL;
                v119 = v148;
                v130 = 0;
                goto label_1055d9474;
              }
              *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
              v40 = SUB168(*(unsigned __int128 *)v7,8);
              v38 = SUB168(*(unsigned __int128 *)v7,0);
              v35 = NULL;
              v47 = v46;
              v36 = v64;
              v131 = v68;
              v78 = v72;
              v129 = v83;
              v128 = v89;
              v91 = v94;
              v306 = v104;
            } while (!v38);
            goto label_1055da43c;
          }
label_1055d9784:
          v189 = (char *)0x1b;
          *(char **)v1 = (char *)0x109117625;
          v18 = (char *)v1;
          v291 = 0;
          v290 = 0;
          v289 = 0x1056540;
          v288 = 0x1c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
          v222 = v148;
          v18 = (char **)0xffffffffffffffff;
          v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
          v18 = (unsigned long *)&v23;
          v23 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
          v148 = (char *)0x24;
          v291 = 0;
          v290 = 0;
          v289 = 0x1056540;
          v288 = 0x1c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
          v222 = v38;
          goto label_1055da42c;
        }
        break;
      case 8:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v10 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else if (((unsigned int *)&v22)[1]) { // branch-flip
            v26 = (char *)((unsigned long)v26 & 0xffffffffffffff00);
            __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v26);
            if ((char)v23 != '\x01') { // branch-flip
              v129 = v148;
              if (v10 != 1) { // branch-flip
                v122 = (unsigned char)((unsigned long)v23 >> 0x38);
                v123 = (char *)((unsigned long)v23 >> 0x28 & 0xffff);
                memcpy(&v2,(char *)&v23 + 1,7);
                v126 = (char *)((unsigned long)v23 >> 8 & 0xffffffff);
                v124 = v149;
                v27 = (char *)((unsigned long)v27 & 0xffffffffffffff00);
                __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v22,&v19,&v27);
                v13 = v216;
                v12 = v215;
                v117 = v214;
                v51 = v213;
                v78 = (char *)CONCAT17(v216,CONCAT25(v215,CONCAT41(v214,v213)));
                if (v22 == (char *)0x1) {
                  v34 = (char *)0x109117a30;
                  v133 = 0x2f;
                  v18 = (unsigned long *)&v34;
                  v291 = 0;
                  v290 = 0;
                  v289 = 0x1056540;
                  v288 = 0x1c;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v23,0x1094140f8,&v18);
                  v156 = v13;
                  v155 = v12;
                  v154 = v117;
                  v153 = v51;
                  v37 = &v23;
                  goto label_1055d9f30;
                }
                v35 = v222;
                if (3 <= v10) { // branch-flip
                  v91 = (char *)CONCAT17(v221,CONCAT16(v220,CONCAT15(v219,CONCAT14(v218,v217))));
                  v4[0xf] = 0;
                  memcpy(&v4,&v1[1],0xf);
                  *(unsigned __int128 *)v1 = *(unsigned __int128 *)v4 << 8;
                  __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,v1);
                  v119 = v23;
                  v42 = (char)v65;
                  v117 = (unsigned int)(unsigned char)v148;
                  if (v117 != 2) {
                    v51 = v156;
                    v130 = v153;
                    v125 = (char *)((unsigned long)v148 >> 0x38);
                    v9 = (unsigned long)v148 >> 0x28;
                    v121 = (unsigned long)v148 >> 0x28 & 0xffff;
                    v8 = (unsigned long)v148 >> 8;
                    v131 = (char *)CONCAT17(v152,CONCAT25(v151,CONCAT41(v150,v149)));
                    v262 = (char)(v155 >> 8);
                    v261 = v155;
                    v116 = (char *)(unsigned long)v156;
                    v118 = v10 - 3;
                    v254 = v154;
                    while (v118) {
                      v260 = v254;
                      v38 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                      v42 = (char)v65;
                      if (v38) goto label_1055da2b8;
                      v118 -= 1;
                      v254 = v260;
                    }
                    v47 = (char *)(v8 & 0xffffffff | v9 << 0x20);
                    v255 = CONCAT11(v262,v261);
                    v128 = (char *)CONCAT71(v2,v51);
                    v43 = 4;
                    a3 = (char *)((unsigned long)v129 >> 8 | v124 << 0x38);
                    v120 = NULL;
                    v40 = v223;
                    v306 = v224;
                    v51 = v261;
                    goto label_1055d9474;
                  }
                  v34 = (char *)0x10911728b;
                  v133 = 0x1a;
                  v18 = (unsigned long *)&v34;
                  v291 = 0;
                  v290 = 0;
                  v289 = 0x1056540;
                  v288 = 0x1c;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
                  v222 = v23;
                  v18 = (char **)0xffffffffffffffff;
                  v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
                  v23 = (char *)0x109117a30;
                  v148 = (char *)0x2f;
                  v291 = 0;
                  v290 = 0;
                  v289 = 0x1056540;
                  v288 = 0x1c;
                  v18 = (char **)&v23;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094155e8,&v18);
                  v222 = v38;
                  v18 = (char **)0xffffffffffffffff;
                  v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
                }
                else {
                  v38 = (char *)__RNCINvXs3p_CshvfOvuTnwyl_21delta_remote_protocolNtB9_24HistoryConcurrencyCutoffNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0CselsIFnXOfRf_12delta_remote();
                }
label_1055da2b8:
                if ((char *)0x2 <= v224)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,(long)v224 << 5,8);
              }
              else {
                v38 = (char *)__RNCINvXs3X_CshvfOvuTnwyl_21delta_remote_protocolNtB9_33HistoryCheckpointSnapshotDownloadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0CselsIFnXOfRf_12delta_remote();
              }
            }
            else {
              v34 = (char *)0x109117625;
              v133 = 0x1b;
              v18 = (unsigned long *)&v34;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
              v222 = v148;
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
              v23 = (char *)0x109117a30;
              v148 = (char *)0x2f;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              v18 = (char **)&v23;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
              v222 = v38;
              v37 = &v22;
label_1055d9f30:
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v37,&v18);
            }
          }
          else {
            v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
          }
          v36 = 0x109418042;
          goto label_1055da380;
        }
        break;
      case 9:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v10 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else if (((unsigned int *)&v22)[1]) { // branch-flip
            v26 = (char *)((unsigned long)v26 & 0xffffffffffffff00);
            __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v26);
            if ((char)v23 != '\x01') { // branch-flip
              v51 = v149;
              a6 = v148;
              v286 = (unsigned short)((unsigned long)v23 >> 0x10);
              v32 = (char)((unsigned long)v23 >> 8);
              v287 = ((unsigned int *)&v23)[1];
              if (v10 == 1) {
                v38 = (char *)__RNCINvXs3j_CshvfOvuTnwyl_21delta_remote_protocolNtB9_35HistoryConnectionStateActorSnapshotNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0CselsIFnXOfRf_12delta_remote();
                goto label_1055da354;
              }
              v27 = (char *)((unsigned long)v27 & 0xffffffffffffff00);
              __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,&v27);
              if ((char)v18 == '\x01') {
                v38 = (char *)CONCAT17(v291,CONCAT25(v290,CONCAT41(v289,v288)));
                v23 = (char *)0x1091179fc;
                v148 = (char *)0x34;
                v18 = (unsigned long *)&v23;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094147d9,&v18);
                v222 = v38;
                goto label_1055d9f88;
              }
              v136 = (unsigned short)((unsigned long)v18 >> 0x10);
              v135 = (unsigned long)v18 >> 8;
              v137 = ((unsigned int *)&v18)[1];
              if (v10 < 3) {
                v38 = (char *)__RNCINvXs3l_CshvfOvuTnwyl_21delta_remote_protocolNtB9_33HistoryWideConnectionStateUpdatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0CselsIFnXOfRf_12delta_remote();
                goto label_1055da354;
              }
              a8 = CONCAT17(v291,CONCAT25(v290,CONCAT41(v289,v288)));
              v42 = (char)v292;
              v5[0xf] = 0;
              memcpy(&v5,&v1[1],0xf);
              *(unsigned __int128 *)v1 = *(unsigned __int128 *)v5 << 8;
              __RINvXsT_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_22HistoryConnectionStateNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,v1);
              v119 = (char *)v18;
              v117 = v288;
              if (v117 != 2) {
                v130 = v297;
                v121 = v291;
                v123 = (char *)(unsigned long)v290;
                v3 = CONCAT16(v291,CONCAT24(v290,v289));
                v120 = (char *)(unsigned long)v289;
                v131 = (char *)CONCAT17(v296,CONCAT16(v295,CONCAT15(v294,CONCAT14(v293,v292))));
                v264 = (unsigned char)((undefined7)v301 >> 0x30);
                v263 = (char)((undefined7)v301 >> 0x28);
                v262 = (char)((undefined7)v301 >> 0x20);
                v261 = (unsigned char)((undefined7)v301 >> 0x18);
                v260 = (unsigned int)CONCAT71(v301,v300);
                a5 = (char *)CONCAT44(v310,v309);
                a4 = (char *)CONCAT17(v312,v311);
                v118 = v10 - 3;
                v254 = v298;
                v255 = v299;
                v265 = v302;
                while (v118) {
                  v31 = v254;
                  v284 = v255;
                  v38 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                  if (v38) {
                    if ((char *)0x2 <= v306)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v265,CONCAT16(v264,CONCAT15(v263,CONCAT14(v262,CONCAT13(v261,SUB43(v260,1)))))),(long)v306 << 5,8);
                    if (v307)
                      (**(void **)&v307[0x20])(a4,v308,a5);
                    goto label_1055da354;
                  }
                  v118 -= 1;
                  v254 = v31;
                  v255 = v284;
                }
                v47 = (char *)(unsigned long)v3;
                v128 = (char *)CONCAT17(v264,CONCAT16(v263,CONCAT15(v262,CONCAT14(v261,v260))));
                v146 = (undefined3)((unsigned int)v287 >> 8);
                ((char *)&v145)[3] = (char)v287;
                v145 = CONCAT13(((char *)&v145)[3],CONCAT21(v286,v32));
                v144 = (undefined3)((unsigned int)v137 >> 8);
                ((char *)&v143)[3] = (char)v137;
                v143 = CONCAT13(((char *)&v143)[3],CONCAT21(v136,v135));
                v43 = 5;
                v129 = (char *)(unsigned long)v265;
                v116 = NULL;
                v35 = v306;
                v40 = v307;
                a3 = v303;
                v78 = v304;
                v91 = v305;
                v306 = v308;
                goto label_1055d9474;
              }
              v34 = (char *)0x1091179fc;
              v133 = 0x34;
              v22 = (unsigned long *)&v34;
              v216 = 0;
              v215 = 0;
              v214 = 0x1056540;
              v213 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v23,0x1094155b3,&v22);
              v156 = (unsigned long)v119 >> 0x38;
              v155 = (unsigned long)v119 >> 0x28;
              v154 = (unsigned long)v119 >> 8;
              v153 = (unsigned char)v119;
              v22 = (char *)0xffffffffffffffff;
              v37 = &v23;
              v41 = &v22;
            }
            else {
              v34 = (char *)0x109117625;
              v133 = 0x1b;
              v18 = (unsigned long *)&v34;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
              v222 = v148;
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
              v23 = (char *)0x1091179fc;
              v148 = (char *)0x34;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              v18 = (char **)&v23;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
              v222 = v38;
label_1055d9f88:
              v18 = (char **)0xffffffffffffffff;
              v37 = &v22;
              v41 = &v18;
            }
            v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v37,v41);
          }
          else {
            v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
          }
label_1055da354:
          v36 = 0x1094180a2;
          goto label_1055da380;
        }
        break;
      case 10:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v122 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else {
            v116 = (char *)(unsigned long)((unsigned int *)&v22)[1];
            if (((unsigned int *)&v22)[1]) { // branch-flip
              v26 = (char *)((unsigned long)v26 & 0xffffffffffffff00);
              __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v26);
              if ((char)v23 != '\x01') { // branch-flip
                v260 = *(unsigned int *)((char *)&v23 + 2);
                v262 = (char)((unsigned long)v23 >> 0x38);
                v261 = (unsigned long)v23 >> 0x30;
                if (v122 == 1) {
                  v38 = (char *)__RNCINvXs3h_CshvfOvuTnwyl_21delta_remote_protocolNtB9_30HistoryConnectionStateSnapshotNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0CselsIFnXOfRf_12delta_remote();
                  goto label_1055da070;
                }
                v130 = ((unsigned char *)&v23)[1];
                v129 = (char *)(unsigned long)v149;
                v128 = v148;
                v27 = (char *)((unsigned long)v27 & 0xffffffffffffff00);
                *(unsigned __int128 *)v7 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtCshvfOvuTnwyl_21delta_remote_protocol35HistoryConnectionStateActorSnapshotENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v27);
                v38 = v148;
                v119 = v23;
                v40 = SUB168(*(unsigned __int128 *)v7,8);
                v35 = SUB168(*(unsigned __int128 *)v7,0);
                v42 = (char)v65;
                if (v23 != (char *)0xffffffffffffffff) {
                  v131 = (char *)CONCAT17(v152,CONCAT25(v151,CONCAT41(v150,v149)));
                  v189 = v148;
                  *(char **)v1 = v23;
                  *(unsigned long *)v190 = (unsigned long)v131;
                  v78 = v75;
                  v91 = v97;
                  v306 = v107;
                  v51 = v54;
                  if (3 <= v122) {
                    v116 = (char *)(unsigned long)(v122 - 2);
                    do {
                      *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                      v40 = SUB168(*(unsigned __int128 *)v7,8);
                      v38 = SUB168(*(unsigned __int128 *)v7,0);
                      v42 = (char)v65;
                      if (v38) {
                        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCshvfOvuTnwyl_21delta_remote_protocol35HistoryConnectionStateActorSnapshotENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(v1);
                        if (v119)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v148,(long)v119 * 0x50,8);
                        goto label_1055da070;
                      }
                      v122 = (int)v116 - 1;
                      v116 = (char *)(unsigned long)v122;
                      v35 = NULL;
                      v78 = v76;
                      v91 = v98;
                      v306 = v108;
                      v51 = v55;
                    } while (v122);
                  }
                  v254 = v260;
                  v255 = CONCAT11(v262,v261);
                  v117 = (unsigned int)v148 & 0xff;
                  v47 = (char *)((unsigned long)v148 >> 8);
                  v43 = 6;
                  goto label_1055d9644;
                }
                v34 = (char *)0x109117932;
                v133 = 0x35;
                v18 = (unsigned long *)&v34;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x10941548e,&v18);
                v222 = v38;
              }
              else {
                v34 = (char *)0x109117625;
                v133 = 0x1b;
                v18 = (unsigned long *)&v34;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
                v222 = v148;
                v18 = (char **)0xffffffffffffffff;
                v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
                v23 = (char *)0x109117932;
                v148 = (char *)0x35;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                v18 = (char **)&v23;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
                v222 = v38;
              }
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
            }
            else {
              v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
            }
          }
label_1055da070:
          v36 = 0x1094180ff;
          goto label_1055da380;
        }
        break;
      case 0xb:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v10 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else if (((unsigned int *)&v22)[1]) { // branch-flip
            v31 &= 0xffffff00;
            __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v31);
            if ((char)v23 != '\x01') { // branch-flip
              v78 = v148;
              v285 = (undefined3)((unsigned long)v23 >> 0x28);
              v20 = *(unsigned int *)((char *)&v23 + 1);
              if (v10 == 1) {
                v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0CselsIFnXOfRf_12delta_remote();
                goto label_1055da0f8;
              }
              v65 = v149;
              v32 = 0;
              __RINvXs1P_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19HistoryTimelineInfoNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,&v32);
              v131 = (char *)v18;
              v116 = (char *)(unsigned long)v335;
              if (v335 != 2) {
                v130 = v288;
                v282 = v289;
                v283 = v290;
                v128 = (char *)CONCAT17(v295,CONCAT16(v294,CONCAT15(v293,CONCAT41(v292,v291))));
                v129 = (char *)(unsigned long)v296;
                a3 = (char *)CONCAT17(v300,CONCAT25(v299,CONCAT41(v298,v297)));
                v281 = (undefined3)v310;
                v280 = v309;
                v279 = v312;
                v278 = v311;
                v277 = ((char *)&v310)[3];
                v276 = v314;
                v275 = v313;
                v274 = v316;
                v273 = (undefined7)((unsigned long)v315 >> 8);
                v272 = (char)v315;
                v271 = v319;
                v27 = v317;
                v270 = v318;
                v120 = (char *)(unsigned long)v322;
                v269 = v326;
                v264 = (unsigned long)v323 >> 0x38;
                v263 = (char)((unsigned long)v323 >> 0x30);
                v262 = (char)((unsigned long)v323 >> 0x28);
                v261 = (unsigned long)v323 >> 0x20;
                v260 = v323;
                v268 = v325;
                v267 = (unsigned int)((undefined7)v324 >> 0x18);
                v266 = (unsigned short)((undefined7)v324 >> 8);
                v265 = (unsigned char)v324;
                v259 = v330;
                v26 = v328;
                v258 = v329;
                memcpy(&v1,&v332,0x10);
                *(unsigned long *)&v190[8] = v334;
                *(unsigned long *)v190 = v333;
                v257 = v337;
                v256 = v336;
                if (3 <= v10) {
                  v118 = v10 - 2;
                  do {
                    v38 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                    if (v38) {
                      if ((char *)0x2 <= v320)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v274,v273),(long)v320 << 5,8);
                      if ((v322 != 2) && (2 <= v331))
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v327,v331 << 5,8);
                      if (v288 != 2) {
                        if (2 <= CONCAT17(v279,v278))
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v306,CONCAT17(v279,v278) << 5,8);
                        (**(void **)&((char *)CONCAT17(v302,v301))[0x20])(v305,v303,v304);
                      }
                      goto label_1055da0f8;
                    }
                    v118 -= 1;
                  } while (v118);
                }
                v254 = v282;
                v255 = v283;
                v146 = v281;
                v145 = v280;
                a6 = (char *)CONCAT71(v278,v277);
                v144 = v276;
                v143 = v275;
                a8 = CONCAT71(v273,v272);
                v221 = (unsigned long)v271 >> 0x38;
                v220 = (char)((unsigned long)v271 >> 0x30);
                v219 = (unsigned long)v271 >> 0x28;
                v218 = (unsigned long)v271 >> 0x20;
                v217 = v271;
                v22 = v27;
                v216 = (unsigned long)v270 >> 0x38;
                v215 = (unsigned long)v270 >> 0x28;
                v214 = (unsigned long)v270 >> 8;
                v213 = (unsigned char)v270;
                v142 = v269;
                v138 = v264;
                v137 = (unsigned int)(CONCAT16(v263,CONCAT15(v262,CONCAT14(v261,v260))) >> 0x18);
                v136 = (unsigned short)(v260 >> 8);
                v135 = v260;
                v141 = v268;
                v140 = (undefined6)(CONCAT43(v267,CONCAT21(v266,v265)) >> 8);
                v139 = v265;
                v134 = v259;
                v34 = v26;
                v133 = v258;
                v296 = SUB161(*(unsigned __int128 *)v190,7);
                v295 = SUB161(*(unsigned __int128 *)v190,6);
                v294 = SUB161(*(unsigned __int128 *)v190,5);
                v293 = SUB161(*(unsigned __int128 *)v190,4);
                v292 = SUB164(*(unsigned __int128 *)v190,0);
                v300 = SUB161(*(unsigned __int128 *)v190,0xf);
                v299 = SUB162(*(unsigned __int128 *)v190,0xd);
                v298 = SUB164(*(unsigned __int128 *)v190,9);
                v297 = SUB161(*(unsigned __int128 *)v190,8);
                v18 = (char **)*(char **)v1;
                v291 = SUB161(*(unsigned __int128 *)v1,0xf);
                v290 = SUB162(*(unsigned __int128 *)v1,0xd);
                v289 = SUB164(*(unsigned __int128 *)v1,9);
                v288 = SUB161(*(unsigned __int128 *)v1,8);
                v23 = (char *)(unsigned long)CONCAT34(v257,v256);
                v249 = SUB81(v78,0);
                v117 = (unsigned int)v78 >> 8 & 0xff;
                v47 = (char *)(((unsigned long)v78 >> 8 | v65 << 0x38) >> 8);
                v43 = 7;
                v35 = v304;
                v40 = v305;
                a4 = v308;
                a5 = v307;
                v78 = (char *)CONCAT17(v302,v301);
                v91 = v303;
                v119 = (char *)CONCAT44(CONCAT13(v249,v285),v20);
                v121 = v331;
                v123 = v320;
                v125 = v321;
                v126 = v327;
                v51 = v279;
                v42 = v274;
                goto label_1055d9474;
              }
              v34 = (char *)0x1091178b1;
              v133 = 0x2d;
              v22 = (unsigned long *)&v34;
              v216 = 0;
              v215 = 0;
              v214 = 0x1056540;
              v213 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v23,0x1094153b1,&v22);
              v156 = (unsigned long)v131 >> 0x38;
              v155 = (unsigned long)v131 >> 0x28;
              v154 = (unsigned long)v131 >> 8;
              v153 = (unsigned char)v131;
              v22 = (char *)0xffffffffffffffff;
              v37 = &v23;
              v41 = &v22;
            }
            else {
              v34 = (char *)0x109117625;
              v133 = 0x1b;
              v18 = (unsigned long *)&v34;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
              v222 = v148;
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
              v23 = (char *)0x1091178b1;
              v148 = (char *)0x2d;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              v18 = (char **)&v23;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
              v222 = v38;
              v18 = (char **)0xffffffffffffffff;
              v37 = &v22;
              v41 = &v18;
            }
            v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v37,v41);
          }
          else {
            v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
          }
label_1055da0f8:
          v36 = 0x10941815e;
label_1055da414:
          v18 = (unsigned long *)&v23;
          v291 = 0;
          v290 = 0;
          v289 = 0x1056540;
          v288 = 0x1c;
          v148 = (char *)0x24;
          v23 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,v36,&v18);
          v222 = v38;
          goto label_1055da42c;
        }
        break;
      case 0xc:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v122 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else {
            v116 = (char *)(unsigned long)((unsigned int *)&v22)[1];
            if (((unsigned int *)&v22)[1]) { // branch-flip
              v26 = (char *)((unsigned long)v26 & 0xffffffffffffff00);
              __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v26);
              if ((char)v23 != '\x01') { // branch-flip
                v260 = *(unsigned int *)((char *)&v23 + 2);
                v262 = (char)((unsigned long)v23 >> 0x38);
                v261 = (unsigned long)v23 >> 0x30;
                if (v122 == 1) {
                  v38 = (char *)__RNCINvXs3d_CshvfOvuTnwyl_21delta_remote_protocolNtB9_23HistoryTimelineSnapshotNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0CselsIFnXOfRf_12delta_remote();
                  goto label_1055da1cc;
                }
                v130 = ((unsigned char *)&v23)[1];
                v129 = (char *)(unsigned long)v149;
                v128 = v148;
                v27 = (char *)((unsigned long)v27 & 0xffffffffffffff00);
                *(unsigned __int128 *)v7 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v27);
                v38 = v148;
                v119 = v23;
                v40 = SUB168(*(unsigned __int128 *)v7,8);
                v35 = SUB168(*(unsigned __int128 *)v7,0);
                v42 = (char)v65;
                if (v23 != (char *)0xffffffffffffffff) {
                  v131 = (char *)CONCAT17(v152,CONCAT25(v151,CONCAT41(v150,v149)));
                  v189 = v148;
                  *(char **)v1 = v23;
                  *(unsigned long *)v190 = (unsigned long)v131;
                  v78 = v79;
                  v91 = v100;
                  v306 = v112;
                  v51 = v59;
                  if (3 <= v122) {
                    v116 = (char *)(unsigned long)(v122 - 2);
                    do {
                      *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                      v40 = SUB168(*(unsigned __int128 *)v7,8);
                      v38 = SUB168(*(unsigned __int128 *)v7,0);
                      v42 = (char)v65;
                      if (v38) {
                        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(v1);
                        if (v119)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v148,(long)v119 * 0x108,8);
                        goto label_1055da1cc;
                      }
                      v122 = (int)v116 - 1;
                      v116 = (char *)(unsigned long)v122;
                      v35 = NULL;
                      v78 = v80;
                      v91 = v101;
                      v306 = v113;
                      v51 = v60;
                    } while (v122);
                  }
                  v254 = v260;
                  v255 = CONCAT11(v262,v261);
                  v117 = (unsigned int)v148 & 0xff;
                  v47 = (char *)((unsigned long)v148 >> 8);
                  v43 = 8;
                  goto label_1055d9644;
                }
                v34 = (char *)0x1091178de;
                v133 = 0x2e;
                v18 = (unsigned long *)&v34;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109415421,&v18);
                v222 = v38;
              }
              else {
                v34 = (char *)0x109117625;
                v133 = 0x1b;
                v18 = (unsigned long *)&v34;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
                v222 = v148;
                v18 = (char **)0xffffffffffffffff;
                v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
                v23 = (char *)0x1091178de;
                v148 = (char *)0x2e;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                v18 = (char **)&v23;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
                v222 = v38;
              }
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
            }
            else {
              v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
            }
          }
label_1055da1cc:
          v36 = 0x1094181b5;
          goto label_1055da380;
        }
        break;
      case 0xd:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          v10 = ((unsigned int *)&v22)[1];
          if ((char)v22 != '\xff') { // branch-flip
            v291 = v216;
            v290 = v215;
            v289 = v214;
            v288 = v213;
            v38 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v18);
          }
          else if (((unsigned int *)&v22)[1]) { // branch-flip
            v26 = (char *)((unsigned long)v26 & 0xffffffffffffff00);
            __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,&v26);
            if ((char)v23 != '\x01') { // branch-flip
              v129 = v148;
              v286 = (unsigned short)((unsigned long)v23 >> 0x10);
              v32 = (char)((unsigned long)v23 >> 8);
              v287 = ((unsigned int *)&v23)[1];
              if (v10 == 1) {
                v38 = (char *)__RNCINvXs3j_CshvfOvuTnwyl_21delta_remote_protocolNtB9_35HistoryConnectionStateActorSnapshotNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0CselsIFnXOfRf_12delta_remote();
                goto label_1055da3e8;
              }
              v124 = v149;
              v27 = (char *)((unsigned long)v27 & 0xffffffffffffff00);
              __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,&v27);
              v17 = v292;
              v16 = v291;
              v15 = v289;
              v13 = v288;
              if ((char)v18 == '\x01') {
                v38 = (char *)CONCAT17(v291,CONCAT25(v290,CONCAT41(v289,v288)));
                v23 = (char *)0x1091179c4;
                v148 = (char *)0x38;
                v18 = (unsigned long *)&v23;
                v291 = 0;
                v290 = 0;
                v289 = 0x1056540;
                v288 = 0x1c;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094147d9,&v18);
                v222 = v38;
                goto label_1055da170;
              }
              if (v10 < 3) {
                v38 = (char *)__RNCINvXs3l_CshvfOvuTnwyl_21delta_remote_protocolNtB9_33HistoryWideConnectionStateUpdatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0CselsIFnXOfRf_12delta_remote();
                goto label_1055da3e8;
              }
              v116 = (char *)((unsigned long)v18 >> 0x38);
              v126 = (char *)((unsigned long)v18 >> 0x28 & 0xffff);
              v8 = (unsigned long)v18 >> 8;
              v121 = (unsigned long)v18 >> 8 & 0xffffffff;
              v2 = CONCAT25(v290,CONCAT41(v289,v288));
              v125 = (char *)CONCAT17(v291,v2);
              v7[0xf] = 0;
              memcpy(&v7,&v1[1],0xf);
              *(unsigned __int128 *)v1 = *(unsigned __int128 *)v7 << 8;
              *(unsigned __int128 *)v7 = __RINvXsZ_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_31HistoryWideConnectionStateValueNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v22,&v19,v1);
              v117 = v217;
              v14 = v216;
              v12 = v215;
              v11 = v214;
              v51 = v213;
              v40 = SUB168(*(unsigned __int128 *)v7,8);
              v35 = SUB168(*(unsigned __int128 *)v7,0);
              v42 = (char)v65;
              v119 = (char *)CONCAT17(v216,CONCAT25(v215,CONCAT41(v214,v213)));
              if (v22 != (char *)0x1) {
                v131 = v222;
                v123 = (char *)CONCAT17(v221,CONCAT16(v220,CONCAT15(v219,CONCAT14(v218,v217))));
                v118 = v10 - 3;
                v306 = v109;
                v51 = v56;
                while (v118) {
                  *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                  v40 = SUB168(*(unsigned __int128 *)v7,8);
                  v38 = SUB168(*(unsigned __int128 *)v7,0);
                  v42 = (char)v65;
                  if (v38) {
                    if (v119)
                      (**(void **)&v119[0x20])(v223,v123,v131);
                    goto label_1055da3e8;
                  }
                  v35 = NULL;
                  v118 -= 1;
                  v306 = v110;
                  v51 = v57;
                }
                v264 = (unsigned long)v223 >> 0x38;
                v138 = v16;
                v137 = (unsigned int)((undefined7)v2 >> 0x18);
                v136 = (unsigned short)v15;
                v135 = v13;
                v139 = v17;
                v254 = (unsigned long)v223 >> 8;
                v255 = (unsigned long)v223 >> 0x28;
                v128 = (char *)CONCAT44(v287,CONCAT22(v286,CONCAT11(v32,v264)));
                v117 &= 0xff;
                v47 = (char *)((unsigned long)v123 >> 8);
                a3 = (char *)((unsigned long)v129 >> 8 | v124 << 0x38);
                v43 = 9;
                v91 = (char *)CONCAT17(v139,CONCAT16(v16,(undefined6)((undefined7)v2 >> 8)));
                v78 = (char *)(v8 | (long)v125 << 0x38);
                v120 = v223;
                v130 = (unsigned char)v223;
                goto label_1055d9474;
              }
              v34 = (char *)0x1091179c4;
              v133 = 0x38;
              v18 = (unsigned long *)&v34;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v23,0x1094155b3,&v18);
              v156 = v14;
              v155 = v12;
              v154 = v11;
              v153 = v51;
              v37 = &v23;
            }
            else {
              v34 = (char *)0x109117625;
              v133 = 0x1b;
              v18 = (unsigned long *)&v34;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109413bc2,&v18);
              v222 = v148;
              v18 = (char **)0xffffffffffffffff;
              v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
              v23 = (char *)0x1091179c4;
              v148 = (char *)0x38;
              v291 = 0;
              v290 = 0;
              v289 = 0x1056540;
              v288 = 0x1c;
              v18 = (char **)&v23;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094153e7,&v18);
              v222 = v38;
label_1055da170:
              v37 = &v22;
            }
            v18 = (char **)0xffffffffffffffff;
            v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v37,&v18);
          }
          else {
            v38 = (char *)__RNCINvXs3b_CshvfOvuTnwyl_21delta_remote_protocolNtB9_22HistoryTimelineCreatedNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
          }
label_1055da3e8:
          v36 = 0x10941820d;
          goto label_1055da414;
        }
        break;
      case 0xe:
        if (!(v294 & 1)) {
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v22,&v19);
          if ((char)v22 != '\xff') goto label_1055d9708;
          v10 = ((unsigned int *)&v22)[1];
          v116 = (char *)(unsigned long)((unsigned int *)&v22)[1];
          if (!((unsigned int *)&v22)[1]) goto label_1055d977c;
          v24[0] = 0;
          __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,v24);
          if ((char)v23 == '\x01') goto label_1055d9784;
          v119 = v148;
          v250 = *(unsigned short *)((char *)&v23 + 1);
          v251 = ((char *)&v23)[3];
          if (v10 == 1) {
            v38 = (char *)__RNCINvXs9v_CshvfOvuTnwyl_21delta_remote_protocolNtB9_13ServerMessageNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsx_0CselsIFnXOfRf_12delta_remote();
            goto label_1055da43c;
          }
          v122 = (unsigned long)v23 >> 0x20;
          v117 = v149;
          v25[0] = 0;
          __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v23,&v19,v25);
          v78 = v23;
          v42 = (char)v65;
          if (v23 != (char *)0xffffffffffffffff) {
            v35 = (char *)CONCAT17(v152,CONCAT25(v151,CONCAT41(v150,v149)));
            v131 = v66; // branch-flip
            v40 = v39;
            v306 = v102;
            if (3 <= v10) {
              if (!v132) {
                v38 = (char *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECselsIFnXOfRf_12delta_remote("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_1055da60c:
                if (v78)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v148,v78,1);
                goto label_1055da43c;
              }
              v47 = &v19[1];
              if (*v19 != '\xc0') { // branch-flip
                v33[0] = 0;
                __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v18,&v19,v33);
                v40 = SUB168(__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdENtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9v_CshvfOvuTnwyl_21delta_remote_protocolNtB3O_13ServerMessageNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsv_0ECselsIFnXOfRf_12delta_remote(&v22,&v18),8);
                v121 = v213;
                v38 = v22;
                if (v213 == 0xff) goto label_1055da60c;
                v252 = v214;
                v253 = v215;
                v47 = (char *)CONCAT17(v220,CONCAT16(v219,CONCAT15(v218,CONCAT41(v217,v216))));
                v129 = (char *)(unsigned long)v221;
                v127 = v222;
                v131 = v69;
                v38 = v85;
                v91 = v90;
                v306 = v114;
                v120 = v22;
                v128 = v47;
                v51 = v61;
              }
              else {
                v129 = &v132[-1];
                v121 = 0xff;
                v51 = 0xc0;
                v38 = v81;
                v91 = v87;
                v19 = v47;
                v132 = v129;
              }
              v42 = (char)v65;
              v118 = v10 - 3;
              while (v118) {
                *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(&v19);
                v40 = SUB168(*(unsigned __int128 *)v7,8);
                v38 = SUB168(*(unsigned __int128 *)v7,0);
                v42 = (char)v65;
                if (v38) goto label_1055da60c;
                v118 -= 1;
                v47 = v48;
                v131 = v70;
                v38 = v86;
                v91 = v92;
                v306 = v115;
                v51 = v62;
              }
              v116 = NULL;
              v123 = v78;
              v125 = v35;
              v126 = v148;
              if ((int)v121 != 0xff) { // branch-flip
                v65 = v121;
                v131 = v120;
                v254 = v252;
                v255 = v253;
              }
              else {
                v127 = a3;
                v65 = 2;
                v129 = v38;
                v128 = v91;
              }
            }
            else {
              v65 = 2;
              v127 = a3;
              v47 = v44;
              v129 = v81;
              v128 = v87;
              v51 = v50;
            }
            v187 = v251;
            *(unsigned short *)v1 = (char[2])v250;
            v43 = 10;
            a3 = v127;
            v91 = v148;
            v130 = v65;
            goto label_1055d9474;
          }
          v189 = (char *)0x24;
          *(char **)v1 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
          v18 = (unsigned long *)v1;
          v36 = 0x10941826f;
          v38 = v148;
          goto label_1055da384;
        }
      
    }
  }
  v22 = (char *)v18;
  v216 = v291;
  v215 = v290;
  v214 = v289;
  v213 = v288;
  v217 = v292;
  v218 = v293;
  v219 = v294;
  v221 = v296;
  v220 = v295;
  *(unsigned __int128 *)v7 = __RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECselsIFnXOfRf_12delta_remote(&v18,&v19,&v22);
  v116 = (char *)CONCAT17(v291,CONCAT25(v290,CONCAT41(v289,v288)));
  v38 = v116;
  if (v18) {
    v131 = (char *)CONCAT17(v296,CONCAT16(v295,CONCAT15(v294,CONCAT14(v293,v292))));
    v254 = v298;
    v255 = v299;
    v128 = (char *)(unsigned long)v300;
    v117 = (unsigned int)CONCAT41(v289,v288) & 0xff;
    v47 = (char *)((unsigned long)v116 >> 8);
    v43 = 0xb;
    v35 = SUB168(*(unsigned __int128 *)v7,0);
    v40 = SUB168(*(unsigned __int128 *)v7,8);
    v78 = v77;
    v129 = v84;
    v91 = v99;
    v306 = v111;
    v119 = (char *)v18;
    v130 = v297;
    v51 = v58;
label_1055d9474:
    *a0 = v43;
    *(char (*)[2])&a0[1] = *(unsigned short *)v1;
    a0[3] = v187;
    *(unsigned int *)&a0[4] = v122;
    *(char **)&a0[8] = v119;
    *(unsigned long *)&a0[0x10] = (unsigned long)v117 | (long)v47 << 8;
    *(char **)&a0[0x18] = v131;
    a0[0x20] = v130;
    *(unsigned int *)&a0[0x21] = v254;
    *(unsigned short *)&a0[0x25] = v255;
    *(char **)&a0[0x27] = v128;
    a0[0x2f] = (char)v129;
    *(char **)&a0[0x30] = a3;
    *(char **)&a0[0x38] = v78;
    *(char **)&a0[0x40] = v91;
    *(char **)&a0[0x48] = v35;
    *(char **)&a0[0x50] = v40;
    *(char **)&a0[0x58] = v306;
    *(char **)&a0[0x60] = a5;
    *(char **)&a0[0x68] = a4;
    *(unsigned int *)&a0[0x73] = CONCAT31(v146,((char *)&v145)[3]);
    *(unsigned int *)&a0[0x70] = v145;
    *(char **)&a0[0x77] = a6;
    a0[0x7f] = v51;
    *(unsigned int *)&a0[0x83] = CONCAT31(v144,((char *)&v143)[3]);
    *(unsigned int *)&a0[0x80] = v143;
    *(unsigned long *)&a0[0x87] = a8;
    a0[0x8f] = v42;
    *(char **)&a0[0x90] = v22;
    *(unsigned long *)&a0[0x98] = CONCAT17(v216,CONCAT25(v215,CONCAT41(v214,v213)));
    *(unsigned long *)&a0[0xa0] = CONCAT17(v221,CONCAT16(v220,CONCAT15(v219,CONCAT14(v218,v217))));
    *(char **)&a0[0xa8] = v123;
    *(char **)&a0[0xb0] = v125;
    a0[0xb8] = (char)v120;
    *(unsigned long *)&a0[200] = CONCAT71(v142,v141);
    *(char **)&a0[0xd0] = v126;
    *(unsigned long *)&a0[0xb9] = CONCAT17(v138,CONCAT43(v137,CONCAT21(v136,v135)));
    *(unsigned long *)&a0[0xc1] = CONCAT17(v141,CONCAT61(v140,v139));
    *(char **)&a0[0xd8] = v34;
    *(unsigned long *)&a0[0xe0] = v133;
    *(unsigned long *)&a0[0xe8] = v134;
    *(unsigned long *)&a0[0xf0] = v121;
    *(unsigned long *)&a0[0x108] = CONCAT17(v296,CONCAT16(v295,CONCAT15(v294,CONCAT14(v293,v292))));
    *(unsigned long *)&a0[0x110] = CONCAT17(v300,CONCAT25(v299,CONCAT41(v298,v297)));
    *(char ***)&a0[0xf8] = v18;
    *(unsigned long *)&a0[0x100] = CONCAT17(v291,CONCAT25(v290,CONCAT41(v289,v288)));
    a0[0x118] = (char)v116;
    *(unsigned int *)&a0[0x11c] = *(unsigned int *)((char *)&v23 + 3);
    *(unsigned int *)&a0[0x119] = (unsigned int)v23;
    return;
  }
label_1055da43c:
  v23 = "delta_remote_protocol::ServerMessagedeltadb::delta::ActorIddeltadb::remote::HistoryDeltasdeltadb::repository::dag::RepositoryDeltaVersiondeltadb::file_tree::SetLineEndingsDeltadeltadb::remote::HistoryConnectionStatedeltadb::remote::HistoryWideConnectionStateValuedeltadb::history_records::HistoryRecordPutOutcomedeltadb::repository::RepositoryDirEntrydeltadb::history_replication::ReplicatedTimelineUpdatedeltadb::file_tree::CreateFileDeltadeltadb::repository::RepositoryFileEntrydeltadb::remote::HistoryCheckpointBackfillPlandeltadb::text::InsertionId<deltadb::delta::DeltaId>deltadb::file_tree::SetModeDeltadeltadb::remote::HistoryCheckpointBackfillRangedeltadb::repository::RepositorySymlinkEntrydeltadb::file_tree_state::InodeIddeltadb::stub::Stub<deltadb::worktree::Worktree>alloc::vec::Vec<deltadb::history::HistoryDeltaBatch>delta_remote_protocol::UploadGitBlobPackErrordelta_remote_protocol::UploadHistoryBlobResponse";
  v148 = (char *)0x24;
  v18 = (unsigned long *)&v23;
  v291 = 0;
  v290 = 0;
  v289 = 0x1056540;
  v288 = 0x1c;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x1094188d5,&v18);
  v18 = (char **)0xffffffffffffffff;
  v222 = v38;
  *(unsigned long *)&a0[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v22,&v18);
  *a0 = 0xff;
  return;
}
