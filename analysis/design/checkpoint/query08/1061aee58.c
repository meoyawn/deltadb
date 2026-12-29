// Generated c pseudocode; not original source.
// Address: 0x1061aee58; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(unsigned long *a0,char *a1,long a2) // return-dupe
{
  long *******v1; // stack - 0x2a8 | stack - 0x2b0 | stack - 0x3f0 | stack - 0x458 | stack - 0x4b0 | stack - 0x888 | stack - 0x8b0 | stack - 0x8d0 | x1 | x10 | x20 | x21 | x22 | x9
  long *******v2; // stack - 0x4b0 | stack - 0x870 | x10 | x12 | x24 | x8
  char v3 [16]; // q0 | stack - 0x497 | stack - 0x498 | stack - 0x49f | stack - 0x4a0 | stack - 0x88 | stack - 0x90
  char v4 [16]; // q0 | stack - 0x310 | stack - 0x470 | stack - 0x478 | stack - 0x6b0
  char v5 [16]; // q0 | stack - 0x3c0 | stack - 0x400 | stack - 0x408 | stack - 0x760
  char v6 [16]; // q1 | stack - 0x5d0
  unsigned long v7; // stack - 0x468 | stack - 0x640 | stack - 0x6f0 | stack - 0x80 | x0 | x20 | x8
  unsigned long v8; // stack - 0x440 | stack - 0x710 | x8
  unsigned long v9; // d0 | stack - 0x420 | stack - 0x730
  unsigned long v10; // q0 | stack - 0x418 | stack - 0x728
  unsigned long v11; // d2 | stack - 0x450 | stack - 0x720
  unsigned long v12; // q2 | stack - 0x448 | stack - 0x718
  unsigned long v13; // d1 | stack - 0x430 | stack - 0x740
  unsigned long v14; // q1 | stack - 0x428 | stack - 0x738
  unsigned long v15; // stack - 0x3f8 | stack - 0x750 | x8
  char v16; // stack - 0x4a8 | stack - 0x874 | w28 | w8
  unsigned int v17; // stack - 0x21c | stack - 0x4ac | w27 | w9
  long *******v18; // d0 | stack - 0x21c | stack - 0x220 | stack - 0x4ac | stack - 0x4b0 | stack - 0x858 | stack - 0x8c0 | w27 | w8 | w9 | x20 | x22 | x24 | x8
  char *v19; // stack - 0x868 | x0 | x9
  long *******v20; // stack - 0x220 | stack - 0x858 | x20
  long *******v21; // stack - 0x21c | stack - 0x220 | stack - 0x238 | stack - 0x24c | stack - 0x250 | stack - 0x2c0 | w21 | w8 | w9 | x1 | x20 | x21 | x8
  char v22 [17]; // stack - 0x611
  char v23 [15]; // stack - 0x143 | stack - 0x600
  char v24 [17]; // stack - 0x505
  long *******v25; // stack - 0x498 | stack - 0x768 | stack - 0x8a8 | x1 | x20 | x24 | x8
  long *******v26; // stack - 0x220 | stack - 0x250
  char v27 [17]; // stack - 0x4f4
  long *******v28; // stack - 0x638 | x0 | x1 | x22 | x8
  long *******v29; // stack - 0x4b0 | stack - 0x660 | x20 | x25 | x8
  char v30 [17]; // stack - 0x4e3
  char v31 [17]; // stack - 0x294
  long *******v32; // stack - 0x2a0 | x0 | x1 | x20 | x8
  long *******v33; // stack - 0x2a8 | x1 | x20 | x22 | x8
  long *******v34; // stack - 0x2c0 | x1 | x20 | x8
  char v35 [17]; // stack - 0x283
  long *******v36; // stack - 0x2b8 | x1 | x20 | x8
  char v37 [17]; // stack - 0x272
  long *******v38; // stack - 0x2b0 | x1 | x20 | x21 | x8
  long *******v39; // stack - 0x238 | stack - 0x2c0 | x1 | x20
  long *******v40; // stack - 0x230 | stack - 0x2b8 | x1 | x20 | x8
  long *******v41; // stack - 0x228 | stack - 0x2b0 | x1 | x20 | x21
  char v42 [17]; // stack - 0x4d2
  char v43 [17]; // stack - 0x4c1
  long *******v44 [3]; // stack - 0x4b0 | stack - 0x630 | x24
  char v45 [17]; // stack - 0x261
  bool v46; // tmpzr | w20 | w24 | zr
  long ******v47; // tmp_ldxn | x8
  long *******v48; // stack - 0x460 | stack - 0x4b0 | stack - 0x660 | stack - 0x8a0 | x0 | x20 | x25 | x26 | x8 | x9
  long *******v49; // stack - 0x220 | stack - 0x3f0 | stack - 0x498 | stack - 0x658 | stack - 0x768 | stack - 0x888 | stack - 0x8a8 | x0 | x1 | x10 | x20 | x22 | x26 | x9
  undefined8 v50; // d0 | stack - 0x478 | stack - 0x650 | stack - 0x700 | x0 | x21
  undefined8 v51; // q0 | stack - 0x470 | stack - 0x648 | stack - 0x6f8 | x0 | x28
  long *******v52; // stack - 0x218 | stack - 0x238 | stack - 0x2a0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x460 | stack - 0x498 | stack - 0x4b0 | stack - 0x638 | stack - 0x658 | stack - 0x768 | stack - 0x890 | stack - 0x8a8 | stack - 0x8c0 | x0 | x1 | x10 | x20 | x21 | x22 | x24
  unsigned long *v53; // x0
  unsigned long *v54; // x1
  char *v55; // x9
  char *v56; // x9
  char *v57; // stack - 0x3e8 | stack - 0x868 | stack - 0x880 | x9
  char *v58; // x9
  char *v59; // x9
  char *v60; // stack - 0x868 | x9
  unsigned long v61; // stack - 0x8b8 | x12
  long *******v62; // stack - 0x220 | stack - 0x460 | stack - 0x890 | stack - 0x8b0 | x10 | x21 | x8
  long *******v63; // stack - 0x2b0 | stack - 0x458 | stack - 0x4b0 | stack - 0x638 | stack - 0x658 | stack - 0x8b0 | stack - 0x8c0 | stack - 0x8d0 | x1 | x20 | x21 | x22 | x8
  long *******v64; // stack - 0x4b0 | stack - 0x638 | stack - 0x658 | stack - 0x8c0 | x1 | x22
  bool v65; // w23
  int v66; // w20 | w24
  unsigned long v67; // stack - 0x438 | stack - 0x898 | x24
  char v68; // stack - 0x4a8 | stack - 0x8dc | w27 | w8
  unsigned __int128 v69; // x1:x0
  long *******v70; // stack - 0x4b0 | stack - 0x8d8 | x22 | x8
  long *******v71; // stack - 0x2b0 | stack - 0x458 | stack - 0x8b0 | stack - 0x8d0 | x1 | x10 | x20 | x21 | x22 | x8
  unsigned long v72; // stack - 0x438 | stack - 0x480 | stack - 0x898 | stack - 0x8c8 | x24 | x8
  long *******v73; // stack - 0x4b0 | stack - 0x8c0 | x22 | x8
  unsigned long v74; // stack - 0x480 | stack - 0x8b8 | x12 | x8
  long *******v75; // stack - 0x458 | stack - 0x8b0 | x21 | x8
  long *******v76; // stack - 0x410 | stack - 0x498 | stack - 0x768 | stack - 0x8a8 | x1 | x20 | x8
  long *******v77; // stack - 0x460 | stack - 0x8a0 | x26 | x8 | x9
  unsigned long v78; // stack - 0x438 | stack - 0x898 | x24 | x8
  long *******v79; // stack - 0x460 | stack - 0x890 | x10 | x21 | x8
  long *******v80; // stack - 0x3f0 | stack - 0x888 | x10 | x20 | x9
  char *v81; // stack - 0x3e8 | stack - 0x868 | stack - 0x880 | x8 | x9
  char v82; // stack - 0x4a8 | stack - 0x874 | w28 | w8
  long *******v83; // stack - 0x4b0 | stack - 0x870 | x12 | x24 | x8
  long v84; // stack - 0x860 | x1 | x8
  long *******v85; // d0 | stack - 0x5e0 | stack - 0x850
  long *******v86; // q0 | stack - 0x210 | stack - 0x5d8 | stack - 0x848
  char v87 [16]; // q1 | stack - 0x5d0 | stack - 0x840
  unsigned long v88; // d0 | d1 | stack - 0x1f8 | stack - 0x488 | stack - 0x5c0 | stack - 0x830
  unsigned long v89; // q0 | q1 | stack - 0x1f0 | stack - 0x480 | stack - 0x5b8 | stack - 0x828
  unsigned long v90; // d0 | d1 | stack - 0x1e8 | stack - 0x478 | stack - 0x5b0 | stack - 0x820
  unsigned long v91; // q0 | q1 | stack - 0x1e0 | stack - 0x470 | stack - 0x5a8 | stack - 0x818
  unsigned long v92; // d0 | d1 | stack - 0x1d8 | stack - 0x468 | stack - 0x5a0 | stack - 0x810
  long *******v93; // q0 | q1 | stack - 0x1d0 | stack - 0x460 | stack - 0x598 | stack - 0x808
  long *******v94; // d0 | d1 | stack - 0x1c8 | stack - 0x458 | stack - 0x590 | stack - 0x800
  unsigned long v95; // q0 | q1 | stack - 0x1c0 | stack - 0x450 | stack - 0x588 | stack - 0x7f8
  char v96 [16]; // d0 | q0 | q2 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x440 | stack - 0x448 | stack - 0x578 | stack - 0x580 | stack - 0x7f0
  unsigned long v97; // d0 | d1 | stack - 0x1a8 | stack - 0x438 | stack - 0x570 | stack - 0x7e0
  unsigned long v98; // q0 | q1 | stack - 0x1a0 | stack - 0x430 | stack - 0x568 | stack - 0x7d8
  unsigned long v99; // d0 | stack - 0x198 | stack - 0x428 | stack - 0x560 | stack - 0x7d0
  unsigned long v100; // q0 | stack - 0x190 | stack - 0x420 | stack - 0x558 | stack - 0x7c8
  unsigned long v101; // d0 | d1 | stack - 0x188 | stack - 0x418 | stack - 0x550 | stack - 0x7c0
  long *******v102; // q0 | q1 | stack - 0x180 | stack - 0x410 | stack - 0x548 | stack - 0x7b8
  unsigned long v103; // d0 | stack - 0x178 | stack - 0x408 | stack - 0x540 | stack - 0x7b0
  unsigned long v104; // q0 | stack - 0x170 | stack - 0x400 | stack - 0x538 | stack - 0x7a8
  unsigned long v105; // d0 | d1 | stack - 0x168 | stack - 0x3f8 | stack - 0x530 | stack - 0x7a0
  long *******v106; // q0 | q1 | stack - 0x160 | stack - 0x3f0 | stack - 0x528 | stack - 0x798
  char *v107; // d0 | stack - 0x158 | stack - 0x3e8 | stack - 0x520 | stack - 0x790
  unsigned long v108; // q0 | stack - 0x150 | stack - 0x3e0 | stack - 0x518 | stack - 0x788
  unsigned int v109; // stack - 0x148 | stack - 0x3d8 | stack - 0x510 | stack - 0x780 | w8
  unsigned char v110; // stack - 0x144 | stack - 0x77c | w24 | w8
  char v111 [15]; // stack - 0x143 | stack - 0x600 | stack - 0x77b
  unsigned int v112; // stack - 0x134 | stack - 0x3c4 | stack - 0x5f1 | stack - 0x76c | w8 | w9
  unsigned long v113; // stack - 0x3b0 | stack - 0x3f8 | stack - 0x750 | x8
  unsigned long v114; // d1 | stack - 0x430 | stack - 0x740
  unsigned long v115; // q1 | stack - 0x428 | stack - 0x738
  unsigned long v116; // d0 | stack - 0x390 | stack - 0x420 | stack - 0x730
  unsigned long v117; // q0 | stack - 0x388 | stack - 0x418 | stack - 0x728
  unsigned long v118; // d1 | d2 | stack - 0x380 | stack - 0x450 | stack - 0x720
  unsigned long v119; // q1 | q2 | stack - 0x378 | stack - 0x448 | stack - 0x718
  unsigned long v120; // stack - 0x370 | stack - 0x440 | stack - 0x710 | x8
  unsigned long v121; // d0 | stack - 0x360 | stack - 0x478 | stack - 0x700
  unsigned long v122; // q0 | stack - 0x358 | stack - 0x470 | stack - 0x6f8
  unsigned long v123; // stack - 0x350 | stack - 0x468 | stack - 0x6f0 | x8
  unsigned long v124; // d0 | stack - 0x340 | stack - 0x6e0
  unsigned long v125; // q0 | stack - 0x338 | stack - 0x6d8
  unsigned long v126; // d1 | stack - 0x330 | stack - 0x6d0
  undefined7 v127; // stack - 0x328 | stack - 0x48f | stack - 0x6c8
  char v128; // stack - 0x321 | stack - 0x488 | stack - 0x6c1
  undefined7 v129; // stack - 0x320 | stack - 0x487 | stack - 0x6c0
  unsigned long v130; // stack - 0x300 | stack - 0x468 | stack - 0x6a0 | x8
  unsigned long v131; // d0 | stack - 0x2f0 | stack - 0x690
  unsigned long v132; // q0 | stack - 0x2e8 | stack - 0x688
  unsigned long v133; // d1 | stack - 0x2e0 | stack - 0x680
  undefined7 v134; // stack - 0x2d8 | stack - 0x48f | stack - 0x678
  char v135; // stack - 0x2d1 | stack - 0x488 | stack - 0x671
  undefined7 v136; // stack - 0x2d0 | stack - 0x487 | stack - 0x670
  long *******v137; // stack - 0x658 | x22 | x26
  char v138 [16]; // q0 | stack - 0x650 | stack - 0x90 | x21 | x28
  unsigned long v139; // stack - 0x640 | stack - 0x80 | x20 | x8
  unsigned int v140; // stack - 0x134 | stack - 0x5f1 | w8 | w9
  long *******v141; // d0 | stack - 0x5e0
  long *******v142; // q0 | stack - 0x210 | stack - 0x5d8
  unsigned long v143; // d0 | stack - 0x1f8 | stack - 0x5c0
  unsigned long v144; // q0 | stack - 0x1f0 | stack - 0x5b8
  unsigned long v145; // d1 | stack - 0x1e8 | stack - 0x5b0
  unsigned long v146; // q1 | stack - 0x1e0 | stack - 0x5a8
  unsigned long v147; // d0 | stack - 0x1d8 | stack - 0x5a0
  long *******v148; // q0 | stack - 0x1d0 | stack - 0x598
  long *******v149; // d1 | stack - 0x1c8 | stack - 0x590
  unsigned long v150; // q1 | stack - 0x1c0 | stack - 0x588
  unsigned long v151; // d0 | stack - 0x1b8 | stack - 0x580
  unsigned long v152; // q0 | stack - 0x1b0 | stack - 0x578
  unsigned long v153; // d1 | stack - 0x1a8 | stack - 0x570
  unsigned long v154; // q1 | stack - 0x1a0 | stack - 0x568
  unsigned long v155; // d0 | stack - 0x198 | stack - 0x560
  unsigned long v156; // q0 | stack - 0x190 | stack - 0x558
  unsigned long v157; // d1 | stack - 0x188 | stack - 0x550
  long *******v158; // q1 | stack - 0x180 | stack - 0x548
  unsigned long v159; // d0 | stack - 0x178 | stack - 0x540
  unsigned long v160; // q0 | stack - 0x170 | stack - 0x538
  unsigned long v161; // d1 | stack - 0x168 | stack - 0x530
  long *******v162; // q1 | stack - 0x160 | stack - 0x528
  char *v163; // d0 | stack - 0x158 | stack - 0x520
  unsigned long v164; // q0 | stack - 0x150 | stack - 0x518
  unsigned int v165; // stack - 0x148 | stack - 0x510 | w8
  char v166; // stack - 0x4a8 | stack - 0x874 | stack - 0x8dc | w8
  undefined7 v167; // stack - 0x4a7
  char v168; // stack - 0x4a0
  undefined7 v169; // stack - 0x49f
  char v170; // stack - 0x498
  undefined7 v171; // stack - 0x497
  char v172; // stack - 0x490
  undefined7 v173; // stack - 0x48f | stack - 0x6c8
  char v174; // stack - 0x488 | stack - 0x6c1
  undefined7 v175; // stack - 0x487 | stack - 0x6c0
  unsigned long v176; // d0 | q0 | q1 | stack - 0x1f0 | stack - 0x480 | stack - 0x5b8 | stack - 0x828 | stack - 0x8b8 | x12 | x24
  unsigned long v177; // d0 | d1 | q0 | stack - 0x1e8 | stack - 0x478 | stack - 0x5b0 | stack - 0x700 | stack - 0x820
  unsigned long v178; // d0 | q0 | q1 | stack - 0x1e0 | stack - 0x470 | stack - 0x5a8 | stack - 0x6f8 | stack - 0x818
  unsigned long v179; // d0 | d1 | q0 | stack - 0x1d8 | stack - 0x468 | stack - 0x5a0 | stack - 0x6f0 | stack - 0x810 | x8
  long *******v180; // d4 | q0 | q1 | stack - 0x1d0 | stack - 0x460 | stack - 0x598 | stack - 0x808 | stack - 0x890 | x10 | x9
  long *******v181; // d0 | d1 | q4 | stack - 0x1c8 | stack - 0x458 | stack - 0x590 | stack - 0x800 | stack - 0x8b0 | x21
  unsigned long v182; // d2 | d3 | q0 | q1 | stack - 0x1c0 | stack - 0x450 | stack - 0x588 | stack - 0x720 | stack - 0x7f8
  unsigned long v183; // d0 | q2 | q3 | stack - 0x448 | stack - 0x718 | stack - 0x7f0
  unsigned long v184; // d1 | q0 | stack - 0x440 | stack - 0x710 | stack - 0x7e8 | x8
  unsigned long v185; // d0 | d1 | q1 | stack - 0x1a8 | stack - 0x438 | stack - 0x570 | stack - 0x7e0 | stack - 0x898 | x24
  unsigned long v186; // d1 | q0 | q1 | stack - 0x1a0 | stack - 0x430 | stack - 0x568 | stack - 0x740 | stack - 0x7d8
  unsigned long v187; // d0 | q1 | stack - 0x198 | stack - 0x428 | stack - 0x560 | stack - 0x738 | stack - 0x7d0
  unsigned long v188; // d0 | d4 | q0 | stack - 0x190 | stack - 0x420 | stack - 0x558 | stack - 0x730 | stack - 0x7c8
  unsigned long v189; // d0 | d1 | q0 | q4 | stack - 0x188 | stack - 0x418 | stack - 0x550 | stack - 0x728 | stack - 0x7c0
  long *******v190; // d0 | q0 | q1 | stack - 0x180 | stack - 0x410 | stack - 0x548 | stack - 0x7b8 | stack - 0x8a8 | x20
  unsigned long v191; // d0 | q0 | stack - 0x178 | stack - 0x408 | stack - 0x540 | stack - 0x7b0
  unsigned long v192; // d1 | q0 | stack - 0x170 | stack - 0x400 | stack - 0x538 | stack - 0x7a8
  unsigned long v193; // d0 | d1 | q1 | stack - 0x168 | stack - 0x3f8 | stack - 0x530 | stack - 0x750 | stack - 0x7a0 | x8
  long *******v194; // d1 | q0 | q1 | stack - 0x160 | stack - 0x3f0 | stack - 0x528 | stack - 0x798 | stack - 0x888 | x9
  char *v195; // d0 | q1 | stack - 0x158 | stack - 0x3e8 | stack - 0x520 | stack - 0x790 | x9
  unsigned long v196; // d2 | q0 | stack - 0x150 | stack - 0x3e0 | stack - 0x518 | stack - 0x788
  unsigned int v197; // stack - 0x148 | stack - 0x3d8 | stack - 0x510 | stack - 0x780 | w8
  unsigned int v198; // stack - 0x3d3 | stack - 0x3d4
  unsigned long v199; // d1 | stack - 0x3d0
  unsigned int v200; // stack - 0x3c8
  unsigned int v201; // stack - 0x134 | stack - 0x3c4 | stack - 0x5f1 | stack - 0x76c | w8 | w9
  char v202 [16]; // d2 | q0 | q2 | stack - 0x3c0 | stack - 0x760
  unsigned long v203; // stack - 0x3b0 | stack - 0x3f8 | stack - 0x750 | x8 | x9
  char v204 [16]; // d0 | d1 | q0 | q1 | stack - 0x3a0 | stack - 0x428 | stack - 0x430 | stack - 0x738 | stack - 0x740
  unsigned long v205; // d0 | d1 | stack - 0x390 | stack - 0x420 | stack - 0x730
  unsigned long v206; // q0 | q1 | stack - 0x388 | stack - 0x418 | stack - 0x728
  unsigned long v207; // d0 | d1 | d2 | stack - 0x380 | stack - 0x450 | stack - 0x720
  unsigned long v208; // q0 | q1 | q2 | stack - 0x378 | stack - 0x448 | stack - 0x718
  unsigned long v209; // stack - 0x370 | stack - 0x440 | stack - 0x710 | x8 | x9
  unsigned long v210; // d0 | stack - 0x360 | stack - 0x478 | stack - 0x700
  unsigned long v211; // q0 | stack - 0x358 | stack - 0x470 | stack - 0x6f8
  unsigned long v212; // stack - 0x350 | stack - 0x468 | stack - 0x6f0 | x8 | x9
  unsigned long v213; // d0 | stack - 0x340 | stack - 0x6e0
  unsigned long v214; // q0 | stack - 0x338 | stack - 0x6d8
  unsigned long v215; // d1 | stack - 0x330 | stack - 0x6d0
  undefined7 v216; // stack - 0x328 | stack - 0x48f | stack - 0x6c8
  char v217; // stack - 0x321 | stack - 0x488 | stack - 0x6c1
  undefined7 v218; // stack - 0x320 | stack - 0x487 | stack - 0x6c0
  char v219 [16]; // d0 | q0 | stack - 0x310 | stack - 0x6b0
  unsigned long v220; // stack - 0x300 | stack - 0x468 | stack - 0x6a0 | x8
  unsigned long v221; // d0 | stack - 0x2f0 | stack - 0x690
  unsigned long v222; // q0 | stack - 0x2e8 | stack - 0x688
  unsigned long v223; // d1 | stack - 0x2e0 | stack - 0x680
  undefined7 v224; // stack - 0x2d8 | stack - 0x48f | stack - 0x678
  char v225; // stack - 0x2d1 | stack - 0x488 | stack - 0x671
  undefined7 v226; // stack - 0x2d0 | stack - 0x487 | stack - 0x670
  long *******v227; // stack - 0x248
  long *******v228; // d0 | stack - 0x218 | x0 | x10 | x8
  long *******v229; // q0 | stack - 0x210 | stack - 0x2b0 | x1 | x20 | x21
  long *******v230; // stack - 0x208 | stack - 0x2a8 | x1 | x20 | x22
  long *******v231; // stack - 0x200 | stack - 0x2a0 | x0 | x1 | x20 | x8
  unsigned long v232; // d0 | stack - 0x1f8
  unsigned long v233; // q0 | stack - 0x1f0
  unsigned long v234; // d1 | stack - 0x1e8
  unsigned long v235; // q1 | stack - 0x1e0
  unsigned long v236; // d0 | stack - 0x1d8
  long *******v237; // q0 | stack - 0x1d0
  long *******v238; // d1 | stack - 0x1c8
  unsigned long v239; // q1 | stack - 0x1c0
  unsigned long v240; // d0 | stack - 0x1b8
  unsigned long v241; // q0 | stack - 0x1b0
  unsigned long v242; // d1 | stack - 0x1a8
  unsigned long v243; // q1 | stack - 0x1a0
  unsigned long v244; // d0 | stack - 0x198
  unsigned long v245; // q0 | stack - 0x190
  unsigned long v246; // d1 | stack - 0x188
  long *******v247; // q1 | stack - 0x180
  unsigned long v248; // d0 | stack - 0x178
  unsigned long v249; // q0 | stack - 0x170
  unsigned long v250; // d1 | stack - 0x168
  long *******v251; // q1 | stack - 0x160
  char *v252; // d0 | stack - 0x158
  unsigned long v253; // q0 | stack - 0x150
  unsigned int v254; // stack - 0x148 | w8
  unsigned char v255; // stack - 0x144 | stack - 0x3d4 | stack - 0x77c | w24
  char v256 [15]; // stack - 0x143
  unsigned int v257; // stack - 0x134 | w9
  unsigned long v258; // stack - 0x118
  unsigned long v259; // stack - 0x98
  unsigned long v260; // stack - 0x80 | x8
  long *******v261; // stack - 0x220 | stack - 0x78 | x20
  
  v19 = a1;
  v84 = a2;
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v18,&v19);
  v17 = ((unsigned int *)&v18)[1];
  if ((char)v18 != '\xff') {
    v52 = (long *******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v21);
    goto label_1061af800;
  }
  v110 = 2;
  v48 = (long *******)&v20;
  v25 = NULL;
  v29 = NULL;
  v28 = NULL;
  v44[0] = (long *******)0xffffffffffffffff;
  v57 = v55; // branch-flip
  if (((unsigned int *)&v18)[1]) {
    v22[0] = 0;
    __RINvXs1m_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB7_10HistoryDagNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEBb_(&v21,&v19,v22);
    v49 = v21;
    v67 = v255;
    if (v255 != 2) { // branch-flip
      v165 = v254;
      v62 = (long *******)v23;
      v159 = v248;
      v160 = v249;
      v161 = v250;
      v162 = v251;
      v163 = v252;
      v164 = v253;
      v151 = v240;
      v152 = v241;
      v153 = v242;
      v154 = v243;
      v155 = v244;
      v156 = v245;
      v157 = v246;
      v158 = v247;
      v143 = v232;
      v144 = v233;
      v145 = v234;
      v146 = v235;
      v147 = v236;
      v148 = v237;
      v149 = v238;
      v150 = v239;
      *(unsigned long *)&v6[8] = (unsigned long)v231;
      *(unsigned long *)v6 = (unsigned long)v230;
      v141 = (long *******)v228;
      v142 = v229;
      memcpy(&v23,&v256,0xf);
      v140 = v257;
      if (v110 != 2)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7history3dag10HistoryDagEBH_(&v20);
      v103 = v159;
      v104 = v160;
      v105 = v161;
      v106 = v162;
      v107 = v163;
      v108 = v164;
      *(unsigned long *)&v96[8] = v152;
      *(unsigned long *)v96 = v151;
      v97 = v153;
      v98 = v154;
      v99 = v155;
      v100 = v156;
      v101 = v157;
      v102 = v158;
      v88 = v143;
      v89 = v144;
      v90 = v145;
      v91 = v146;
      v92 = v147;
      v93 = v148;
      v94 = v149;
      v95 = v150;
      v85 = v141;
      v86 = v142;
      memcpy(&v87,&v6,0x10);
      v20 = v49;
      v109 = v165;
      v110 = v255;
      memcpy(&v111,&v23,0xf);
      v112 = v140;
      if (v17 == 1) {
        v83 = (long *******)0xffffffffffffffff;
        v82 = '\xff';
        v68 = '\xff';
        v18 = v49;
        goto label_1061af0a8;
      }
      v24[0] = 0;
      v69 = __RINvXsu_NtCs3D23YHuNlAj_7deltadb7storageINtB6_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB8_7history14HistoryVersionINtB23_15HistorySnapshotNtB6_16StorageAllocatorNtNtB8_18history_checkpoint22CheckpointWorktreeFileNtB3j_23CheckpointScratchBufferEB2U_EENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,v24);
      v49 = SUB168(v69,8);
      if (SUB168(v69,0) == 1) {
        *(unsigned long *)v3 = (unsigned long)0x1091cc262;
        *(unsigned long *)&v3[8] = 0x123;
        v62 = (long *******)v3;
        v228 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v21 = v62;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v18,0x10942dccd,&v21);
        v171 = SUB167(v69,9);
        v170 = SUB161(v69,8);
        v21 = (long *******)0xffffffffffffffff;
        v49 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v18,&v21);
        *(unsigned long *)&v3[8] = 0x34;
        *(unsigned long *)v3 = 0x1091c5907;
        v228 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v21 = v62;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v18,0x10943030a,&v21);
        v171 = (undefined7)((unsigned long)v49 >> 8);
        v170 = SUB81(v49,0);
        v21 = (long *******)0xffffffffffffffff;
        v53 = &v18;
        v54 = &v21;
        goto label_1061af6e0;
      }
      v57 = v56;
      if (v25) {
        __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history14HistoryVersionINtB22_15HistorySnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileNtB3i_23CheckpointScratchBufferEB2T_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v25);
        v57 = (char *)0xffffffffffffffff;
        v47 = *v25;
        *v25 = (long ******)((long)v47 + -1);
        LORelease();
        if (v47 == (long ******)0x1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v25);
          v57 = v58;
        }
      }
      v25 = v49;
      if (v17 < 3) {
        v83 = (long *******)0xffffffffffffffff;
        v82 = '\xff';
        v68 = '\xff';
        goto label_1061af094;
      }
      v52 = (long *******)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&v19);
      if (v52) {
label_1061af958:
        v65 = 0;
        v46 = 0;
        v68 = '\xff';
        v82 = '\xff';
        goto label_1061af6f8;
      }
      v57 = v59;
      if (v17 == 3) goto label_1061af070;
      if (!v84) {
        v52 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
        goto label_1061af6e4;
      }
      v57 = &v19[1];
      if (*v19 != '\xc0') { // branch-flip
        v27[0] = 0;
        __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint24CheckpointReplayProgressENtB6_9Versioned16decode_versionedRShEB1a_(&v21,&v19,v27);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint24CheckpointReplayProgressENtB5_5ErrorEINtB5_7ContextB1a_B2H_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2U_B1y_NtB1y_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0EB1A_(&v18,&v21);
        v52 = v18;
        if (v166 == '\xff') goto label_1061af958;
        v124 = CONCAT17(v168,v167);
        v125 = CONCAT17(v170,v169);
        v126 = CONCAT17(v172,v171);
        *(unsigned long *)&v5[8] = v192;
        *(unsigned long *)v5 = v191;
        v123 = v179;
        v52 = v180;
        v120 = v184;
        v113 = v193;
        v1 = v194;
        v121 = v177;
        v122 = v178;
        v116 = v188;
        v117 = v189;
        v114 = v186;
        v115 = v187;
        v118 = v182;
        v119 = v183;
        v50 = v177;
        v51 = v178;
        v7 = v179;
        v8 = v184;
        v9 = v188;
        v10 = v189;
        v11 = v182;
        v12 = v183;
        v13 = v186;
        v14 = v187;
        v79 = v180;
        v80 = v194;
        v15 = v193;
        v74 = v176;
        v75 = v181;
        v76 = v190;
        v78 = v185;
        v127 = v173;
        v128 = v174;
        v129 = v175;
        v73 = v18;
        v63 = v181;
        v67 = v185;
        v57 = v195;
        v68 = v166;
      }
      else {
        v84 -= 1;
        v68 = '\xff';
        v52 = v79;
        v1 = v80;
        v50 = v121;
        v51 = v122;
        v7 = v123;
        v8 = v120;
        v9 = v116;
        v10 = v117;
        v11 = v118;
        v12 = v119;
        v13 = v114;
        v14 = v115;
        v15 = v113;
        v74 = v61;
        v75 = v62;
        v76 = v49;
        v78 = v67;
        v19 = v57;
        v73 = v64;
        v63 = v62;
      }
      v49 = v1;
      v62 = v52;
      if (v17 <= 4) {
        v83 = (long *******)0xffffffffffffffff;
        v82 = '\xff';
        v64 = v73;
        v113 = v15;
        v114 = v13;
        v115 = v14;
        v116 = v9;
        v117 = v10;
        v118 = v11;
        v119 = v12;
        v120 = v8;
        v121 = v50;
        v122 = v51;
        v123 = v7;
        goto label_1061af094;
      }
      if (!v84) {
        v52 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_1061b0000:
        v65 = 0;
        v46 = 0;
        v82 = '\xff';
        goto label_1061af6f8;
      }
      v60 = &v19[1];
      if (*v19 != '\xc0') { // branch-flip
        v30[0] = 0;
        __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint20CachedCheckpointBaseENtB6_9Versioned16decode_versionedRShEB1a_(&v21,&v19,v30);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint20CachedCheckpointBaseENtB5_5ErrorEINtB5_7ContextB1a_B2D_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2U_B1y_NtB1y_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB1A_(&v18,&v21);
        v52 = v18;
        if (v166 == '\xff') goto label_1061b0000;
        v131 = CONCAT17(v168,v167);
        v132 = CONCAT17(v170,v169);
        v133 = CONCAT17(v172,v171);
        v134 = v173;
        v136 = v175;
        v135 = v174;
        *(unsigned long *)&v4[8] = v178;
        *(unsigned long *)v4 = v177;
        v77 = v180;
        v70 = v18;
        v130 = v179;
        v72 = v176;
        v82 = v166;
      }
      else {
        v84 -= 1;
        v52 = v73;
        v72 = v67;
        v19 = v60;
        v82 = '\xff';
      }
      v79 = v62;
      v80 = v49;
      if (v17 == 5) {
        v83 = (long *******)0xffffffffffffffff;
        v64 = v52;
        goto label_1061af094;
      }
      v48 = v77;
      if (!v84) {
        v52 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_1061afe9c:
        v65 = 0;
        v46 = 0;
        goto label_1061af6f8;
      }
      v60 = &v19[1];
      if (*v19 != '\xc0') { // branch-flip
        __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v21,&v19);
        if ((char)v21 != '\xff') { // branch-flip
          v26 = v21;
          v227 = (long *******)v228;
          v228 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v26);
          v21 = NULL;
        }
        else {
          v34 = NULL;
          v36 = NULL;
          v38 = NULL;
          v33 = NULL;
          v32 = NULL;
          if (!((unsigned int *)&v21)[1]) goto label_1061afb38;
          v31[0] = 0;
          v69 = __RINvXsu_NtCs3D23YHuNlAj_7deltadb7storageINtB6_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB8_7history10RegisterIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_3git7BlobOidENtB6_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,v31);
          v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB1f_7history10RegisterIdINtNtBD_6option6OptionNtNtB1f_3git7BlobOidENtB1d_16StorageAllocatorEENtB5_5ErrorEINtB5_7ContextB1a_B4B_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsH_B1Z_INtB1Z_10CowHashMapB32_B3u_B4b_ENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShE0EB1f_(SUB168(v69,0),SUB168(v69,8));
          v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtBD_6option6OptionNtNtB2g_3git7BlobOidENtNtB2g_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B4c_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2N_NtB2g_18history_checkpointNtB5L_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs_0EB2g_(SUB168(v69,0) & 1,SUB168(v69,8));
          v52 = SUB168(v69,8);
          if (SUB168(v69,0) & 1) { // branch-flip
label_1061af9c8:
            v21 = NULL;
            v228 = (void *)v52;
            if (v32) {
              __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_18history_checkpoint32CheckpointScratchBufferObjectRefENtB5_16StorageAllocatorEENtNtNtB2B_3ops4drop4Drop4dropB7_(&v32);
              v47 = *v32;
              *v32 = (long ******)((long)v47 + -1);
              LORelease();
              if (v47 == (long ******)0x1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v32);
              }
            }
            if (v33) { // branch-flip
              __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIduNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v33);
              v47 = *v33;
              *v33 = (long ******)((long)v47 + -1);
              LORelease();
              v63 = (long *******)0x1;
              v46 = 1;
label_1061aff0c:
              if (v47 == (long ******)0x1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v33);
              }
            }
            else {
              v63 = (long *******)0x1;
              v46 = 1;
            }
          }
          else {
            if (v34) {
              __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10RegisterIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_3git7BlobOidENtB5_16StorageAllocatorEENtNtNtB2w_3ops4drop4Drop4dropB7_(&v34);
              v47 = *v34;
              *v34 = (long ******)((long)v47 + -1);
              LORelease();
              if (v47 == (long ******)0x1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v34);
              }
            }
            v34 = v52;
            if (((unsigned int *)&v21)[1] != 1) { // branch-flip
              v35[0] = 0;
              v69 = __RINvXsu_NtCs3D23YHuNlAj_7deltadb7storageINtB6_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB8_7history5MapIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_3git7BlobOidENtB6_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,v35);
              v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB1f_7history5MapIdINtNtBD_6option6OptionNtNtB1f_3git7BlobOidENtB1d_16StorageAllocatorEENtB5_5ErrorEINtB5_7ContextB1a_B4v_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsH_B1Z_INtB1Z_10CowHashMapB32_B3o_B45_ENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShE0EB1f_(SUB168(v69,0),SUB168(v69,8));
              v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtBD_6option6OptionNtNtB2g_3git7BlobOidENtNtB2g_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B46_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2N_NtB2g_18history_checkpointNtB5F_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs1_0EB2g_(SUB168(v69,0) & 1,SUB168(v69,8));
              v52 = SUB168(v69,8);
              if (SUB168(v69,0) & 1) goto label_1061af9c8;
              if (v36) {
                __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history5MapIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_3git7BlobOidENtB5_16StorageAllocatorEENtNtNtB2q_3ops4drop4Drop4dropB7_(&v36);
                v47 = *v36;
                *v36 = (long ******)((long)v47 + -1);
                LORelease();
                if (v47 == (long ******)0x1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v36);
                }
              }
              v36 = v52;
              if (3 <= ((unsigned int *)&v21)[1]) {
                v37[0] = 0;
                v69 = __RINvXsu_NtCs3D23YHuNlAj_7deltadb7storageINtB6_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB8_7history15ScratchBufferIduNtB6_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,v37);
                v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB1f_7history15ScratchBufferIduNtB1d_16StorageAllocatorEENtB5_5ErrorEINtB5_7ContextB1a_B40_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsH_B1Z_INtB1Z_10CowHashMapB32_uB3A_ENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShE0EB1f_(SUB168(v69,0),SUB168(v69,8));
                v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIduNtNtB2g_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B3B_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2N_NtB2g_18history_checkpointNtB5a_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0EB2g_(SUB168(v69,0) & 1,SUB168(v69,8));
                v52 = SUB168(v69,8);
                if (SUB168(v69,0) & 1) goto label_1061af9c8;
                if (v38) {
                  __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIduNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v38);
                  v47 = *v38;
                  *v38 = (long ******)((long)v47 + -1);
                  LORelease();
                  if (v47 == (long ******)0x1) {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v38);
                  }
                }
                v38 = v52;
                if (((unsigned int *)&v21)[1] != 3) {
                  v45[0] = 0;
                  v69 = __RINvXsu_NtCs3D23YHuNlAj_7deltadb7storageINtB6_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB8_7history10WorktreeIduNtB6_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,v45);
                  v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB1f_7history10WorktreeIduNtB1d_16StorageAllocatorEENtB5_5ErrorEINtB5_7ContextB1a_B3V_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsH_B1Z_INtB1Z_10CowHashMapB32_uB3v_ENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShE0EB1f_(SUB168(v69,0),SUB168(v69,8));
                  v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduNtNtB2g_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B3w_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2N_NtB2g_18history_checkpointNtB55_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB2g_(SUB168(v69,0) & 1,SUB168(v69,8));
                  v52 = SUB168(v69,8);
                  if (SUB168(v69,0) & 1) goto label_1061af9c8;
                  if (v33) {
                    __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIduNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v33);
                    v47 = *v33;
                    *v33 = (long ******)((long)v47 + -1);
                    LORelease();
                    if (v47 == (long ******)0x1) {
                      DataMemoryBarrier(2,1);
                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v33);
                    }
                  }
                  v33 = v52;
                  if (5 <= ((unsigned int *)&v21)[1]) {
                    if (!v84) {
                      v52 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
                      goto label_1061af9c8;
                    }
                    v60 = &v19[1];
                    if (*v19 != '\xc0') { // branch-flip
                      v26 = (long *******)((unsigned long)v26 & 0xffffffffffffff00);
                      v69 = __RINvXsu_NtCs3D23YHuNlAj_7deltadb7storageINtB6_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB8_7history15ScratchBufferIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB8_18history_checkpoint32CheckpointScratchBufferObjectRefENtB6_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,&v26);
                      v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb7storage11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB1f_7history15ScratchBufferIdINtNtBD_6option6OptionNtNtB1f_18history_checkpoint32CheckpointScratchBufferObjectRefENtB1d_16StorageAllocatorEENtB5_5ErrorEINtB5_7ContextB1a_B5m_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXsH_B1Z_INtB1Z_10CowHashMapB32_B3z_B4W_ENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShE0EB1f_(SUB168(v69,0),SUB168(v69,8));
                      v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdINtNtBD_6option6OptionNtNtB2g_18history_checkpoint32CheckpointScratchBufferObjectRefENtNtB2g_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B4X_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2N_B3p_NtB3p_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB2g_(SUB168(v69,0) & 1,SUB168(v69,8));
                      v52 = SUB168(v69,8);
                      if (SUB168(v69,0) & 1) goto label_1061af9c8;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdIBC_NtNtB23_18history_checkpoint32CheckpointScratchBufferObjectRefENtNtB23_7storage16StorageAllocatorEEEB23_(&v32);
                      v32 = v52;
                    }
                    else {
                      v84 -= 1;
                      v19 = v60;
                    }
                    for (v66 = ((unsigned int *)&v21)[1] - 5; v66; v66 = v66 + -1) {
                      v52 = (long *******)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&v19);
                      if (v52) {
                        v228 = (void *)v52;
                        v21 = NULL;
                        v46 = 1;
                        v63 = (long *******)0x1;
                        goto label_1061b00b8;
                      }
                    }
                  }
                }
              }
label_1061afb38:
              v52 = v34;
              if (v34) goto label_1061afb40;
              v228 = (long *******)__RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0Bb_();
              v21 = NULL;
              v63 = (long *******)0x1;
              v52 = (long *******)v228;
            }
            else {
label_1061afb40:
              v1 = v33;
              v63 = v38;
              v39 = v52;
              if (v36) {
                v40 = v36;
                if (v38) { // branch-flip
                  v41 = v38;
                  if (v33) { // branch-flip
                    v231 = v32;
                    v228 = (void *)v36;
                    v21 = v52;
                    if (!v32) {
                      v258 = 0;
                      v21 = (long *******)0x1;
                      v231 = (long *******)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_18history_checkpoint32CheckpointScratchBufferObjectRefENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
                      v228 = (void *)v40;
                      v21 = v39;
                    }
                    v229 = v63;
                    v230 = v1;
                  }
                  else {
                    v228 = (void *)__RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0Bb_();
                    v21 = NULL;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIduNtNtB1H_7storage16StorageAllocatorEEB1H_(&v41);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtB4_6option6OptionNtNtB1H_3git7BlobOidENtNtB1H_7storage16StorageAllocatorEEB1H_(&v40);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtB4_6option6OptionNtNtB1H_3git7BlobOidENtNtB1H_7storage16StorageAllocatorEEB1H_(&v39);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdIBC_NtNtB23_18history_checkpoint32CheckpointScratchBufferObjectRefENtNtB23_7storage16StorageAllocatorEEEB23_(&v32);
                  }
                }
                else {
                  v228 = (void *)__RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsa_0Bb_();
                  v21 = NULL;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtB4_6option6OptionNtNtB1H_3git7BlobOidENtNtB1H_7storage16StorageAllocatorEEB1H_(&v40);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtB4_6option6OptionNtNtB1H_3git7BlobOidENtNtB1H_7storage16StorageAllocatorEEB1H_(&v39);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdIBC_NtNtB23_18history_checkpoint32CheckpointScratchBufferObjectRefENtNtB23_7storage16StorageAllocatorEEEB23_(&v32);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduNtNtB23_7storage16StorageAllocatorEEEB23_(&v33);
                }
                goto label_1061afd00;
              }
              v228 = (void *)__RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0Bb_();
              v21 = NULL;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtB4_6option6OptionNtNtB1H_3git7BlobOidENtNtB1H_7storage16StorageAllocatorEEB1H_(&v39);
              v63 = NULL;
              v52 = (long *******)v228;
            }
            v46 = 0;
label_1061b00b8:
            if (v32) {
              __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_18history_checkpoint32CheckpointScratchBufferObjectRefENtB5_16StorageAllocatorEENtNtNtB2B_3ops4drop4Drop4dropB7_(&v32);
              v47 = *v32;
              *v32 = (long ******)((long)v47 + -1);
              LORelease();
              v52 = (long *******)v228;
              if (v47 == (long ******)0x1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v32);
                v52 = (long *******)v228;
              }
            }
            v228 = (void *)v52;
            if (v33) {
              __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIduNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v33);
              v47 = *v33;
              *v33 = (long ******)((long)v47 + -1);
              LORelease();
              goto label_1061aff0c;
            }
          }
          if (v38) {
            __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIduNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v38);
            v47 = *v38;
            *v38 = (long ******)((long)v47 + -1);
            LORelease();
            if (v47 == (long ******)0x1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v38);
            }
          }
          if (((int)v63) && (v36)) {
            __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history5MapIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_3git7BlobOidENtB5_16StorageAllocatorEENtNtNtB2q_3ops4drop4Drop4dropB7_(&v36);
            v47 = *v36;
            *v36 = (long ******)((long)v47 + -1);
            LORelease();
            if (v47 == (long ******)0x1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v36);
            }
          }
          if ((v46) && (v34)) {
            __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10RegisterIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_3git7BlobOidENtB5_16StorageAllocatorEENtNtNtB2w_3ops4drop4Drop4dropB7_(&v34);
            v47 = *v34;
            *v34 = (long ******)((long)v47 + -1);
            LORelease();
            if (v47 == (long ******)0x1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v34);
            }
          }
        }
label_1061afd00:
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint27CheckpointReplayObjectIndexNtB5_5ErrorEINtB5_7ContextB1a_B2n_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2U_B1c_NtB1c_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB1e_(&v18,&v21);
        v1 = v18;
        v52 = (long *******)CONCAT71(v167,v166);
        if (!v18) goto label_1061afe9c;
        memcpy(&v3[1],&v169,7);
        v3[0] = v168;
        v3[8] = v170;
        memcpy(&v3[9],&v171,7);
        v260 = CONCAT71(v173,v172);
        if (v29)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint27CheckpointReplayObjectIndexEBF_(&v29);
        v29 = v1;
        memcpy(&v138,&v3,0x10);
        v139 = v260;
        v137 = v52;
      }
      else {
        v84 -= 1;
        v19 = v60;
      }
      if (v17 < 7) {
label_1061afdc4:
        v83 = (long *******)0xffffffffffffffff;
        v64 = v52;
        goto label_1061af094;
      }
      if (v84) { // branch-flip
        v60 = &v19[1];
        if (*v19 == '\xc0') {
          v84 -= 1;
          v19 = v60;
label_1061afdb8:
          if (v17 == 7) goto label_1061afdc4;
          if (v84) {
            v60 = &v19[1];
            if (*v19 != '\xc0') { // branch-flip
              v43[0] = 0;
              __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtB14_14HistoryVersionEENtB6_9Versioned16decode_versionedRShEB16_(&v21,&v19,v43);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtB1K_14HistoryVersionEENtB5_5ErrorEINtB5_7ContextB1a_B2S_E12with_contextNtNtB1f_6string6StringNCINvXs2U_NtB1M_18history_checkpointNtB4b_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0EB1M_(&v18,&v21);
              v83 = v18;
              v63 = (long *******)CONCAT71(v167,v166);
              if (v18 == (long *******)0xffffffffffffffff) {
                v52 = v63;
                goto label_1061aff18;
              }
              v52 = (long *******)CONCAT71(v169,v168);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtB1x_14HistoryVersionEEEEB1z_(v44);
              v44[0] = v83;
            }
            else {
              v84 -= 1;
              v83 = (long *******)0xffffffffffffffff;
              v19 = v60;
            }
            v64 = v52;
            v71 = v63;
            if (9 <= v17) {
              v66 = v17 - 8;
              do {
                v52 = (long *******)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&v19);
                if (v52) {
                  v46 = 0;
                  v65 = 0;
                  goto label_1061aff4c;
                }
                v66 -= 1;
              } while (v66);
            }
            goto label_1061af094;
          }
          goto label_1061b008c;
        }
        v42[0] = 0;
        v69 = __RINvXsH_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapyINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtB1h_7storage16StorageAllocatorNtNtB1h_18history_checkpoint22CheckpointWorktreeFileNtB2C_23CheckpointScratchBufferEB22_ENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB1h_(&v19,v42);
        v69 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapyINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtB2i_7storage16StorageAllocatorNtNtB2i_18history_checkpoint22CheckpointWorktreeFileNtB3D_23CheckpointScratchBufferEB33_ENtB5_5ErrorEINtB5_7ContextB1a_B52_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2U_B3D_NtB3D_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0EB2i_(SUB168(v69,0),SUB168(v69,8));
        v52 = SUB168(v69,8);
        if (!(SUB168(v69,0) & 1)) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map10CowHashMapyINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtB25_7storage16StorageAllocatorNtNtB25_18history_checkpoint22CheckpointWorktreeFileNtB3q_23CheckpointScratchBufferEB2Q_EEEB25_(&v28);
          v28 = v52;
          goto label_1061afdb8;
        }
      }
      else {
label_1061b008c:
        v52 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
      }
label_1061aff18:
      v65 = 0;
      v46 = 0;
    }
    else {
      v26 = (long *******)0x1091c5907;
      v227 = (long *******)0x34;
      v18 = (long *******)&v26;
      v167 = 0x1062ff8;
      v166 = 'L';
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x109430432,&v18);
      v261 = v49;
      v18 = (long *******)0xffffffffffffffff;
      v53 = (unsigned long *)v3;
      v54 = &v18;
label_1061af6e0:
      v52 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v53,v54);
label_1061af6e4:
      v65 = 0;
      v46 = 0;
      v68 = '\xff';
      v82 = '\xff';
    }
  }
  else {
label_1061af070:
    v83 = (long *******)0xffffffffffffffff;
    v82 = '\xff';
    v68 = '\xff';
label_1061af094:
    if (v110 != 2) { // branch-flip
      v18 = v20;
      v255 = v110;
      v81 = v57;
label_1061af0a8:
      v52 = v25;
      v197 = v109;
      v191 = v103;
      v192 = v104;
      v193 = v105;
      v194 = v106;
      v195 = v107;
      v196 = v108;
      v183 = *(unsigned long *)v96;
      v184 = *(unsigned long *)&v96[8];
      v185 = v97;
      v186 = v98;
      v187 = v99;
      v188 = v100;
      v189 = v101;
      v190 = v102;
      v175 = (undefined7)((unsigned long)v88 >> 8);
      v174 = (char)v88;
      v176 = v89;
      v177 = v90;
      v178 = v91;
      v179 = v92;
      v180 = v93;
      v181 = v94;
      v182 = v95;
      v169 = (undefined7)((unsigned long)v86 >> 8);
      v168 = SUB81(v86,0);
      v167 = (undefined7)((unsigned long)v85 >> 8);
      v166 = (char)v85;
      v171 = SUB167(*(unsigned __int128 *)v87,1);
      v170 = SUB161(*(unsigned __int128 *)v87,0);
      v173 = SUB167(*(unsigned __int128 *)v87,9);
      v172 = SUB161(*(unsigned __int128 *)v87,8);
      v200 = SUB154(v111._0_15_,0xb);
      v199 = SUB158(v111._0_15_,3);
      v198._1_3_ = SUB153(v111._0_15_,0);
      v201 = v112;
      v198 = CONCAT31(SUB43(v198,1),v255);
      if (v25) {
        if (v68 != '\xff') { // branch-flip
          *(unsigned long *)&v204[8] = v115;
          *(unsigned long *)v204 = v114;
          v212 = v123;
          v209 = v120;
          v203 = v113;
          memcpy(&v202,&v5,0x10);
          v213 = v124;
          v214 = v125;
          v210 = v121;
          v211 = v122;
          v205 = v116;
          v206 = v117;
          v215 = v126;
          v207 = v118;
          v208 = v119;
          v216 = v127;
          v217 = v128;
          v218 = v129;
        }
        else {
          v68 = '\x02';
          v124 = v213;
          v125 = v214;
          v126 = v215;
          v121 = v210;
          v122 = v211;
          v123 = v212;
          v116 = v205;
          v117 = v206;
          v118 = v207;
          v119 = v208;
          v120 = v209;
          v113 = v203;
          memcpy(&v5,&v202,0x10);
        }
        if (v82 != '\xff') { // branch-flip
          memcpy(&v219,&v4,0x10);
          v220 = v130;
          v221 = v131;
          v222 = v132;
          v223 = v133;
          v224 = v134;
          v225 = v135;
          v226 = v136;
          v16 = v82;
        }
        else {
          v82 = '\x02';
          v16 = v82;
          v82 = '\x02';
          memcpy(&v202,&v5,0x10);
          v203 = v113;
          v205 = v116;
          v206 = v117;
          v207 = v118;
          v208 = v119;
          v209 = v120;
          v210 = v121;
          v211 = v122;
          v212 = v123;
          v213 = v124;
          v214 = v125;
          v215 = v126;
        }
        if (v29) { // branch-flip
          v48 = v29;
          v49 = v137;
          v50 = *(unsigned long *)v138;
          v51 = *(unsigned long *)&v138[8];
          v7 = v139;
        }
        else {
          v258 = 0;
          v21 = (long *******)0x1;
          v48 = (long *******)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10RegisterIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_3git7BlobOidENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
          v258 = 0;
          v21 = (long *******)0x1;
          v49 = (long *******)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history5MapIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_3git7BlobOidENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
          v248 = 0;
          v21 = (long *******)0x1;
          v50 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIduNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
          v248 = 0;
          v21 = (long *******)0x1;
          v51 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIduNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
          v258 = 0;
          v21 = (long *******)0x1;
          v7 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB7_18history_checkpoint32CheckpointScratchBufferObjectRefENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
          v82 = v16;
        }
        if (!v28) {
          v259 = 0;
          v21 = (long *******)0x1;
          v28 = (long *******)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeyINtNtB7_7history15HistorySnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileNtB2X_23CheckpointScratchBufferEB2y_EEINtNtBZ_9allocator4NodeBU_E3newB7_(&v21);
        }
        a0[0x19] = v192;
        a0[0x1a] = v193;
        a0[0x1b] = (unsigned long)v194;
        a0[0x1c] = (unsigned long)v195;
        a0[0x1d] = v196;
        a0[0x1e] = CONCAT44(v198,v197);
        a0[0x1f] = v199;
        a0[0x20] = CONCAT44(v201,v200);
        a0[0x11] = v184;
        a0[0x12] = v185;
        a0[0x13] = v186;
        a0[0x14] = v187;
        a0[0x15] = v188;
        a0[0x16] = v189;
        a0[0x17] = (unsigned long)v190;
        a0[0x18] = v191;
        a0[9] = v176;
        a0[10] = v177;
        a0[0xb] = v178;
        a0[0xc] = v179;
        a0[0xd] = (unsigned long)v180;
        a0[0xe] = (unsigned long)v181;
        a0[0xf] = v182;
        a0[0x10] = v183;
        a0[3] = (unsigned long)v18;
        a0[4] = CONCAT71(v167,v166);
        a0[5] = CONCAT71(v169,v168);
        a0[6] = CONCAT71(v171,v170);
        a0[7] = CONCAT71(v173,v172);
        a0[8] = CONCAT71(v175,v174);
        v46 = v83 != (long *******)0xffffffffffffffff;
        v63 = NULL;
        if (v46)
          v63 = v64;
        v1 = (long *******)0x8;
        if (v46)
          v1 = v71;
        v2 = NULL;
        if (v46)
          v2 = v83;
        *a0 = (unsigned long)v2;
        a0[1] = (unsigned long)v1;
        a0[2] = (unsigned long)v63;
        a0[0x21] = (unsigned long)v73;
        *(char *)&a0[0x22] = v68;
        *(unsigned long *)((long)a0 + 0x111) = v213;
        *(unsigned long *)((long)a0 + 0x119) = v214;
        *(unsigned long *)((long)a0 + 0x121) = v215;
        *(unsigned long *)((long)a0 + 0x129) = CONCAT17(v217,v216);
        a0[0x26] = CONCAT71(v218,v217);
        a0[0x27] = v74;
        a0[0x28] = v210;
        a0[0x29] = v211;
        a0[0x2a] = v212;
        a0[0x2b] = (unsigned long)v79;
        a0[0x2c] = (unsigned long)v75;
        a0[0x2d] = v207;
        a0[0x2e] = v208;
        a0[0x2f] = v209;
        a0[0x30] = v78;
        a0[0x31] = *(unsigned long *)v204;
        a0[0x32] = *(unsigned long *)&v204[8];
        a0[0x33] = v205;
        a0[0x34] = v206;
        a0[0x35] = (unsigned long)v76;
        a0[0x36] = *(unsigned long *)v202;
        a0[0x37] = *(unsigned long *)&v202[8];
        a0[0x38] = v203;
        a0[0x39] = (unsigned long)v80;
        a0[0x3a] = (unsigned long)v81;
        a0[0x3b] = (unsigned long)v70;
        *(char *)&a0[0x3c] = v82;
        a0[0x40] = CONCAT71(v226,v225);
        *(unsigned long *)((long)a0 + 0x1e1) = v221;
        *(unsigned long *)((long)a0 + 0x1e9) = v222;
        *(unsigned long *)((long)a0 + 0x1f1) = v223;
        *(unsigned long *)((long)a0 + 0x1f9) = CONCAT17(v225,v224);
        a0[0x41] = v72;
        a0[0x44] = v220;
        a0[0x42] = *(unsigned long *)v219;
        a0[0x43] = *(unsigned long *)&v219[8];
        a0[0x45] = (unsigned long)v77;
        a0[0x46] = (unsigned long)v52;
        a0[0x47] = (unsigned long)v48;
        a0[0x48] = (unsigned long)v49;
        a0[0x49] = v50;
        a0[0x4a] = v51;
        a0[0x4b] = v7;
        a0[0x4c] = (unsigned long)v28;
        return;
      }
      v52 = (long *******)__RNCINvXs2U_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0Bb_();
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7history3dag10HistoryDagEBH_(&v18);
      v46 = 1;
    }
    else {
      v52 = (long *******)__RNCINvXs2U_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsc_0Bb_();
      v46 = 0;
    }
    v65 = 1;
    v62 = v79;
    v49 = v80;
label_1061aff4c:
    if (v83 != (long *******)0xffffffffffffffff) {
      if (v64) {
        v48 = &v71[8];
        do {
          if ((long ******)0x2 <= *v48)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48[-4],(long)*v48 << 5,8);
          v48 = &v48[9];
          v64 = (long *******)((long)v64 + -1);
        } while (v64);
      }
      if (v83)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,(long)v83 * 0x48,8);
    }
    v48 = v77;
  }
label_1061af6f8:
  if (v28) {
    __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeyINtNtB7_7history15HistorySnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileNtB2X_23CheckpointScratchBufferEB2y_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v28);
    v47 = *v28;
    *v28 = (long ******)((long)v47 + -1);
    LORelease();
    if (v47 == (long ******)0x1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v28);
    }
  }
  if (v29)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint27CheckpointReplayObjectIndexEBF_(&v29);
  if (((v82 != '\x02') && (v82 != '\xff')) && ((long *******)0x2 <= v48))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,(long)v48 << 5,8);
  if ((v68 != '\x02') && (v68 != '\xff')) {
    if (2 <= v62)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,(long)v62 << 5,8);
    if (2 <= v78)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v78 << 5,8);
    if ((long *******)0x2 <= v49)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,(long)v49 << 5,8);
  }
  if (!v25)
    v46 = 1;
  if (!v46) {
    __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history14HistoryVersionINtB22_15HistorySnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileNtB3i_23CheckpointScratchBufferEB2T_EENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v25);
    v47 = *v25;
    *v25 = (long ******)((long)v47 + -1);
    LORelease();
    if (v47 == (long ******)0x1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v25);
    }
  }
  if (v110 == 2)
    v65 = 1;
  if (!v65)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7history3dag10HistoryDagEBH_(&v20);
label_1061af800:
  v20 = (long *******)0x1091c5907;
  v85 = (long *******)0x34;
  v21 = (long *******)&v20;
  v228 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v18,0x109434de3,&v21);
  v171 = (undefined7)((unsigned long)v52 >> 8);
  v170 = SUB81(v52,0);
  v21 = (long *******)0xffffffffffffffff;
  v50 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v18,&v21);
  *a0 = 0xffffffffffffffff;
  a0[1] = v50;
  return;
}
