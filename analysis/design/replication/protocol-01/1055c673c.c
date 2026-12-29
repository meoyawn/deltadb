// Generated c pseudocode; not original source.
// Address: 0x1055c673c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
char (* __RNvMsa_NtCselsIFnXOfRf_12delta_remote6remoteNtB5_23HistoryConnectionDriver21handle_server_message(char a0[16],char a1[16],char a2[8],char (*a3)[16],char (*a4)[16],char (*a5)[16],unsigned long *a6,unsigned long a7))[16] // return-dupe
{
  unsigned long v1; // x10
  int v2; // stack - 0x438 | w21
  char v3 [16]; // q0 | ram 0x11 | ram 0x2 | ram 0x9 | ram 0xd | stack - 0x3b0
  char v4 [16]; // q0 | ram 0x11 | ram 0x2 | ram 0x9 | ram 0xd | stack - 0x170 | stack - 0x7b0 | stack - 0xa0
  char v5 [16]; // q0 | ram 0x11 | ram 0x2 | ram 0x9 | ram 0xd | stack - 0x6c0
  char v6 [16]; // q0 | ram 0x11 | ram 0x2 | ram 0x9 | ram 0xd | stack - 0xa0
  char v7 [16]; // q0 | ram 0x11 | ram 0x2 | ram 0x9 | ram 0xd | stack - 0xa0
  char v8 [16]; // q0 | ram 0x11 | ram 0x2 | ram 0x9 | ram 0xd | stack - 0xa0
  char v9 [16]; // q0 | ram 0x11 | ram 0x12 | ram 0x18 | ram 0x19 | stack - 0x7b0
  char v10 [16]; // q0 | ram 0x61 | ram 0x62 | ram 0x69 | ram 0x6a | stack - 0x440 | stack - 0x768
  char v11 [16]; // q0 | ram 0x1 | ram 0x10 | ram 0xa1 | ram 0xa9
  char v12 [16]; // q0 | stack - 0x771 | stack - 0x777 | stack - 0x778 | stack - 0x77f | stack - 0x780
  char v13 [16]; // q0 | stack - 0x160 | stack - 0x771 | stack - 0x777 | stack - 0x778 | stack - 0x77f | stack - 0x780
  char v14 [16]; // d0 | d1 | q0 | q1 | stack - 0x5f8 | stack - 0x600 | stack - 0x718 | stack - 0x71c | stack - 0x71f | stack - 0x761 | stack - 0x765 | stack - 0x76c | stack - 0x770 | stack - 0xe8 | stack - 0xf0
  char v15 [16]; // q1 | stack - 0x761 | stack - 0x765 | stack - 0x767 | stack - 0x768 | stack - 0x76c | stack - 0x770
  char v16 [16]; // q1 | stack - 0x150 | stack - 0x761 | stack - 0x765 | stack - 0x767 | stack - 0x768 | stack - 0x76c | stack - 0x770
  undefined7 v17; // ram 0x2 | stack - 0x758 | stack - 0x79f
  char v18 [16]; // q0 | ram 0xb1 | stack - 0x751 | stack - 0x758 | stack - 0x759 | stack - 0x760
  char v19 [16]; // q0 | ram 0xb1 | stack - 0x751 | stack - 0x758 | stack - 0x759 | stack - 0x760
  unsigned long v20; // q0 | stack - 0x2c0 | stack - 0x33f | stack - 0x4af | stack - 0x680 | stack - 0x6fc | stack - 0x700 | stack - 0x7a8 | stack - 0xc8 | w10 | w8 | w9 | x1 | x11 | x17 | x2 | x20 | x8 | x9
  undefined3 v21; // tmp
  char v22; // stack - 0x6ff
  undefined2 v23; // tmp
  char v24; // stack - 0x6fe
  char v25; // stack - 0x6fd
  char v26 [16]; // q0 | stack - 0x180 | stack - 0x688
  char v27 [16]; // q1 | stack - 0x170 | stack - 0x678 | stack - 0x67a | stack - 0x67b | stack - 0x67c | stack - 0x680
  char v28 [16]; // q0 | stack - 0x1e0 | stack - 0x2b8
  char v29 [16]; // q1
  char v30 [16]; // q0 | ram 0xb1 | stack - 0x180 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x440 | stack - 0x7b0 | stack - 0xa0 | x1:x0
  char v31 [16]; // stack - 0x418
  char v32 [16]; // stack - 0x5a8
  unsigned short v33; // stack - 0x767
  undefined5 v34; // stack - 0x6bd | stack - 0x727
  undefined3 v35; // stack - 0x6c0
  char v36; // stack - 0x749 | stack - 0x78a | stack - 0x78b | stack - 0x78c
  unsigned char v37; // ram 0x1 | stack - 0x780 | stack - 0x798 | w8
  undefined6 v38; // stack - 0x717 | stack - 0x797
  char v39; // stack - 0x735 | stack - 0x78a | stack - 0x78b
  char v40; // stack - 0x734 | stack - 0x771 | stack - 0x78a
  unsigned int v41; // stack - 0x765 | stack - 0x76c | stack - 0x788 | w8
  char v42; // stack - 0x751 | stack - 0x768
  unsigned int v43; // stack - 0x6fc | stack - 0x784
  unsigned char v44; // ram 0x1 | stack - 0x701 | stack - 0x780
  undefined7 v45; // ram 0x2 | stack - 0x77f
  unsigned char v46; // stack - 0x728 | stack - 0x778
  undefined6 v47; // stack - 0x707 | stack - 0x777
  char v48; // stack - 0x733 | stack - 0x759 | stack - 0x771
  unsigned int v49; // stack - 0x770
  unsigned int v50; // stack - 0x720 | stack - 0x76c | w15
  unsigned int v51; // stack - 0x71c | stack - 0x765 | w17
  char v52; // stack - 0x732 | stack - 0x749 | stack - 0x761
  undefined7 v53; // stack - 0x760
  char v54; // stack - 0x729 | stack - 0x759
  undefined7 v55; // stack - 0x750 | stack - 0x758
  char v56; // stack - 0x738 | stack - 0x751
  undefined7 v57; // stack - 0x730 | stack - 0x750
  char v58; // stack - 0x722 | stack - 0x749
  char v59; // stack - 0x721 | stack - 0x722
  char v60; // stack - 0x711 | stack - 0x721
  unsigned char v61; // stack - 0x700 | stack - 0x728 | stack - 0xa0 | w8
  undefined2 v62; // stack - 0x6ff | stack - 0x737 | w9
  char v63; // stack - 0x6fd | stack - 0x718 | stack - 0x9d | w9
  unsigned int v64; // stack - 0x6fc | stack - 0x9c | w24 | w9
  unsigned int v65; // stack - 0x6ac | stack - 0x6c4 | w0 | w2
  char v66 [16]; // stack - 0x7a1 | stack - 0x7a5 | w8
  char v67 [7]; // stack - 0x758
  char v68; // stack - 0x731
  char v69; // stack - 0x711
  unsigned char v70; // stack - 0x710
  undefined7 v71; // stack - 0x70f
  unsigned char v72; // stack - 0x708
  unsigned char v73; // stack - 0x701
  unsigned char v74; // stack - 0x700
  undefined2 v75; // stack - 0x6ff
  char v76; // stack - 0x6fd
  undefined5 v77; // stack - 0x6bd
  unsigned int v78; // stack - 0x6ac | w2
  undefined3 v79; // stack - 0x6a8
  undefined5 v80; // stack - 0x6a5
  char v81 [8]; // d0 | q0 | stack - 0x4c | stack - 0x6f8 | stack - 0x70f | stack - 0x710 | stack - 0x788 | stack - 0x7a9 | stack - 0x7ac | stack - 0x7b0 | w14 | w15 | w9 | x0 | x12 | x19 | x20 | x8
  undefined4 v82; // stack - 0x2c0 | stack - 0x33f | stack - 0x4af | stack - 0x7a8 | w10 | w8 | w9
  char v83 [16]; // q0 | q1 | ram 0x1098c8788 | stack - 0x178 | stack - 0x2c0 | stack - 0x438 | stack - 0x440 | stack - 0x5b0 | w21 | x20 | x22 | x8 | x9
  unsigned char v84 [15]; // stack - 0x708 | stack - 0x710 | stack - 0x797 | stack - 0x798 | stack - 0x79f | stack - 0x7a0 | w8 | w9
  char v85 [16]; // d0 | q0 | ram 0x1098c46b8 | stack - 0x2c0 | stack - 0x440 | stack - 0x5a8 | stack - 0x5b0
  char v86 [16]; // d0 | q0 | stack - 0x178 | stack - 0x180 | stack - 0x430 | x8
  char v87 [17]; // stack - 0x71
  char v88 [16]; // q0 | stack - 0x1b0
  int v89; // stack - 0x694 | w9
  char v90 [16]; // stack - 0x2f0
  unsigned long v91; // stack - 0x2d0 | x0
  char (*v92)[16]; // d0 | stack - 0x690 | x9
  char v93 [16]; // stack - 0x1c0
  char v94 [16]; // q0 | stack - 0x1e0 | x1
  char v95 [16]; // d0 | q0 | ram 0x107bba670 | stack - 0x418 | stack - 0x420 | stack - 0x590
  char v96 [16]; // q0 | stack - 0x590
  char v97 [8]; // d0 | q0 | stack - 0x6fc | stack - 0x6fd | stack - 0x700 | stack - 0x720 | stack - 0x731 | stack - 0x732 | stack - 0x733 | stack - 0x734 | stack - 0x735 | stack - 0x738 | stack - 0x9c | stack - 0x9d | stack - 0xa0 | w24 | w8 | w9 | x23
  char (*v98)[16]; // q0 | q1 | q2 | q5 | stack - 0x398 | stack - 0x6f8 | stack - 0x770 | stack - 0x7b0 | stack - 0x98 | x0 | x10 | x11 | x20 | x26 | x8
  undefined3 v99; // stack - 0x6c0
  char (*v100)[16]; // stack - 0x6e8 | x10 | x11 | x13 | x14 | x15 | x16
  void *v101; // q0 | q1 | q2 | stack - 0x128 | stack - 0x748 | x14
  unsigned char v102 [3]; // stack - 0x6ff | stack - 0x700 | stack - 0xa0 | w8 | w9
  unsigned long v103; // stack - 0x731 | stack - 0x732 | stack - 0x733 | stack - 0x734 | stack - 0x735 | stack - 0x737 | stack - 0x738 | stack - 0x9d | stack - 0xa0 | w8 | w9
  char (*v104)[16]; // d0 | d1 | stack - 0x5e0 | stack - 0xd0 | x20
  char v105; // stack - 0x721 | stack - 0x731
  char v106; // stack - 0x722 | stack - 0x732
  char *v107; // d1 | d2 | stack - 0x5c0 | stack - 0xb0
  unsigned char v108; // stack - 0x710
  char v109; // stack - 0x711 | stack - 0x749
  unsigned char v110; // stack - 0x700 | stack - 0x778
  char *v111; // d0 | d1 | d2 | d4 | stack - 0x120 | stack - 0x3e0 | stack - 0x740 | x12 | x8
  unsigned int v112; // stack - 0x720 | w15
  char v113 [7]; // stack - 0x77f
  undefined7 v114; // stack - 0x730
  undefined8 v115; // q0 | stack - 0x729 | stack - 0x730 | stack - 0x98 | w25 | x0 | x8
  unsigned char v116; // stack - 0x728 | stack - 0x780
  char v117 [16]; // stack - 0x830
  undefined8 v118; // d1 | stack - 0x560
  char *v119; // d1 | stack - 0x640
  char *v120; // d0 | stack - 0x5d0
  undefined7 v121; // ram 0x82 | stack - 0x760
  unsigned int v122; // stack - 0x788
  char (*v123)[16]; // d0 | d1 | d4 | stack - 0x370 | stack - 0x6d0 | stack - 0x8d | stack - 0x90 | w8 | w9 | x25
  unsigned long v124; // d1 | stack - 0x90
  unsigned char v125; // stack - 0x701
  char *v126; // d0 | stack - 0x5d0 | stack - 0xc0 | x21
  unsigned int v127; // stack - 0x770
  char v128; // stack - 0x771
  char v129; // stack - 0x749 | w8
  unsigned int v130; // stack - 0x790 | stack - 0x7a8 | w9
  char (*v131)[16]; // d2 | d3 | d4 | stack - 0x390 | stack - 0x6f0 | w0 | w15 | x14 | x24 | x28
  unsigned long *v132; // sp | x9
  char *v133; // sp
  char *v134; // sp
  char *v135; // sp
  char *v136; // sp
  bool v137; // tmpzr | zr
  char v138; // cy | tmpcy
  bool v139; // stack - 0x6e2 | stack - 0x711 | stack - 0x722 | stack - 0x731 | stack - 0x733 | stack - 0x744 | stack - 0x749 | stack - 0x771 | tmpzr | w20 | w8 | zr
  unsigned long *v140; // tmp_ldxn | x8
  unsigned long *v141; // sp | stack - 0xa0 | tmp_stxn | x0 | x19 | x22 | x8 | x9
  undefined8 v142; // d0 | d1 | q0 | q1 | q2 | ram 0x31 | ram 0x69 | stack - 0x178 | stack - 0x2b8 | stack - 0x410 | stack - 0x418 | stack - 0x4f0 | stack - 0x5f0 | stack - 0x700 | stack - 0x718 | stack - 0x738 | stack - 0x768 | stack - 0x770 | stack - 0x778 | stack - 0x788 | stack - 0x790 | stack - 0x798 | stack - 0x7a0 | x0 | x1 | x10 | x19 | x2 | x20 | x21 | x22 | x8
  char (*v143)[16]; // d0 | ram 0x1 | ram 0x9 | stack - 0x690 | stack - 0x6d0 | stack - 0xd0 | x0 | x13 | x19 | x20 | x25
  char (**v144)[16]; // stack - 0xa0 | x0 | x8
  char **v145; // ram 0xb1 | stack - 0x560 | stack - 0xa0 | x0 | x26 | x8
  long v146; // d0 | ram 0x1099fcbc0 | ram 0x41 | stack - 0x610 | tmp_ldxn | tmp_stxn | x0 | x11 | x19 | x20 | x22 | x23 | x8 | x9
  undefined4 v147; // stack - 0x2c0 | stack - 0x2c8 | stack - 0x33f | stack - 0x4af | stack - 0x765 | stack - 0x788 | stack - 0x790 | stack - 0x7a8 | stack - 0x9c | w1 | w8 | w9
  long v148; // x1
  long v149; // d0 | ram 0x1099fcbc0 | stack - 0x100 | stack - 0x780 | stack - 0x790 | stack - 0xa0 | tmp_ldxn | tmp_stxn | x0 | x1 | x10 | x12 | x13 | x20 | x21 | x22 | x23 | x24 | x27 | x8 | x9
  undefined8 v150; // d0 | d1 | d2 | q0 | q1 | q2 | ram 0xa9 | stack - 0x170 | stack - 0x408 | stack - 0x420 | stack - 0x4e8 | stack - 0x510 | stack - 0x670 | stack - 0x708 | stack - 0x728 | stack - 0x748 | stack - 0x768 | stack - 0x778 | stack - 0x780 | stack - 0x790 | stack - 0x798 | x2 | x25 | x28 | x9
  void *v151; // pc | q1 | q2 | stack - 0x3e8 | stack - 0x638 | stack - 0x748 | x0 | x1 | x10 | x11 | x13 | x14 | x16 | x19 | x3 | x8 | x9
  unsigned char v152; // b0 | d0 | h0 | ram 0x1 | s0 | stack - 0x55e | stack - 0x67b | stack - 0x701 | stack - 0x770 | stack - 0x78b | stack - 0x7a0 | stack - 0x7a8 | w10 | w20 | w27 | w8
  unsigned int v153; // ram 0x55 | ram 0xb5 | stack - 0x784 | w11 | w24 | w8 | w9
  char (*v154)[16]; // d1 | stack - 0x438 | stack - 0x6f0 | stack - 0x6f8 | stack - 0x770 | stack - 0x780 | stack - 0x788 | stack - 0x7a0 | stack - 0x7a8 | stack - 0xa0 | stack - 0xd0 | x11 | x14 | x15 | x16 | x20 | x8
  long v155; // x8
  char (*v156)[16]; // x8
  char (*v157)[16]; // x8
  char (*v158)[16]; // x8
  char (*v159)[16]; // x8
  char (*v160)[16]; // x8
  char v161; // stack - 0x560 | stack - 0x759 | stack - 0x78b | stack - 0x78c | stack - 0x791 | w9
  int v162; // stack - 0x694 | w24 | w25 | w9
  char (*v163)[16]; // x9
  char (*v164)[16]; // q0 | ram 0x1 | stack - 0x428 | stack - 0x438 | stack - 0x690 | stack - 0x6f0 | stack - 0x6f8 | stack - 0x790 | stack - 0x7a0 | stack - 0x98 | stack - 0xb8 | x0 | x1 | x10 | x11 | x14 | x16 | x17 | x20 | x21 | x22 | x25 | x8 | x9
  char (*v165)[16]; // x10
  char (*v166)[16]; // pc | q1 | ram 0x9 | stack - 0x438 | stack - 0x5d8 | stack - 0x798 | x10 | x15 | x8
  char v167; // stack - 0x722 | stack - 0x733 | w11
  char v168; // ram 0x51 | ram 0x91 | ram 0x99 | stack - 0x340 | stack - 0x55f | stack - 0x759 | stack - 0x761 | stack - 0x78c | w11
  unsigned short v169; // stack - 0x67a | stack - 0x78a | w11
  char (*v170)[16]; // stack - 0x438 | stack - 0x6e0 | stack - 0x6e8 | stack - 0x6f8 | stack - 0x788 | stack - 0x7a0 | x10 | x11 | x15 | x16 | x20 | x8
  char (*v171)[16]; // x11
  char (*v172)[16]; // x11
  char (*v173)[16]; // stack - 0x790 | x12 | x13 | x20 | x23
  unsigned long v174; // x12
  char (*v175)[16]; // stack - 0x788 | stack - 0xb8 | x13 | x14 | x23
  long v176; // ram 0x29 | stack - 0x780 | x12 | x13 | x16 | x23 | x24 | x8
  void *v177; // stack - 0x770 | x10 | x11 | x13 | x14 | x16 | x8
  char (*v178)[16]; // stack - 0x6f0 | stack - 0x790 | stack - 0x7a0 | x0 | x14 | x15 | x25 | x28
  unsigned long v179; // x12 | x14 | x9
  char (*v180)[16]; // x14
  unsigned int v181; // stack - 0x6b0 | stack - 0x6ec | w15
  char (*v182)[16]; // stack - 0x798 | x15
  char (*v183)[16]; // stack - 0x6e0 | stack - 0x7a0 | x16
  unsigned long v184; // x12 | x16 | x9
  void *v185; // x10 | x11 | x13 | x14 | x16
  unsigned int v186; // stack - 0x6b0 | stack - 0x6c8 | stack - 0x71c | w17
  char (*v187)[16]; // x17 | x20
  char (*v188)[16]; // x17
  char (*v189)[16]; // ram 0x1 | stack - 0x748 | stack - 0x780 | stack - 0x788 | stack - 0x7c8 | x0 | x19 | x3 | x8
  char (*v190)[16]; // d1 | q1 | ram 0x69 | stack - 0x5e0 | stack - 0x6f8 | stack - 0x720 | stack - 0x748 | stack - 0x770 | stack - 0x788 | stack - 0x7a8 | stack - 0xc8 | x0 | x11 | x17 | x20 | x8
  unsigned long v191; // q1 | stack - 0x178 | stack - 0x438 | stack - 0x440 | x11 | x20 | x24
  char *v192; // d0 | stack - 0x428 | stack - 0x430 | stack - 0x630 | stack - 0xa8 | stack - 0xc0 | x21
  long *v193; // x21
  char (*v194)[16]; // q0 | stack - 0x5c8 | stack - 0x7a8 | stack - 0xc8 | stack - 0xd0 | x14 | x15 | x17 | x20 | x22
  undefined8 v195; // ram 0x1 | stack - 0x720 | stack - 0xa0 | x23
  char (*v196)[16]; // stack - 0x6f0 | x24
  unsigned long v197; // stack - 0x50 | x26
  char (*v198)[16]; // stack - 0x6f8 | stack - 0x770 | x26
  unsigned long v199; // d0 | ram 0x51 | stack - 0x2d0 | stack - 0x778 | x0 | x13 | x15 | x22 | x24 | x27 | x8
  unsigned long v200; // stack - 0x60 | x28 | x8
  char (*v201)[16]; // stack - 0x6f0 | x28
  unsigned long v202; // stack - 0x728 | stack - 0x738 | x30
  char *v203; // d0 | d1 | ram 0x39 | stack - 0x3e0 | stack - 0x5d0 | stack - 0x730 | stack - 0x740 | stack - 0x7c0 | stack - 0xb0 | stack - 0xc0 | x15 | x21 | x29 | x8 | x9
  unsigned long v204; // d0 | d1 | q1 | stack - 0x440 | stack - 0x680 | stack - 0x88 | x22
  unsigned long v205; // d0
  unsigned long v206; // d0 | d3 | q0 | q1 | q2 | stack - 0x118 | stack - 0x440 | stack - 0x4e0 | stack - 0x508 | stack - 0x650 | stack - 0x798 | stack - 0x7a0 | x1 | x8
  unsigned long v207; // d0 | d3 | q0 | q1 | q3 | stack - 0x108 | stack - 0x438 | stack - 0x530 | stack - 0x5e8 | stack - 0x790 | stack - 0x798
  unsigned long v208; // d0 | d4 | q0 | stack - 0x430 | stack - 0x628 | stack - 0x790 | stack - 0xa0
  unsigned long v209; // d0 | d5 | q0 | stack - 0x420 | stack - 0x608 | stack - 0x780 | stack - 0xe0
  unsigned long v210; // q0 | q5 | stack - 0x418 | stack - 0x668 | stack - 0x778 | stack - 0x98
  unsigned long v211; // q0 | stack - 0x648 | stack - 0xf8
  unsigned long v212; // q0 | stack - 0x688 | stack - 0xd8
  char *v213; // d1 | q1 | stack - 0x5c0 | stack - 0xa8
  char *v214; // d1 | stack - 0x620
  undefined8 v215; // d1 | stack - 0x600 | stack - 0x90
  undefined8 v216; // d1 | stack - 0x660 | stack - 0xf0
  char *v217; // d1 | stack - 0x640
  char *v218; // q1 | stack - 0x5b8
  undefined8 v219; // q1 | stack - 0x618 | stack - 0xe8
  undefined8 v220; // q1 | stack - 0x5f8
  unsigned long v221; // q1 | stack - 0x658
  unsigned long v222; // q1 | stack - 0x678
  char v223 [16]; // d2 | q2
  char v224 [16]; // d2 | q2
  char v225 [12]; // w1:x0
  unsigned long v226; // d0 | stack - 0x820
  unsigned long v227; // q0 | stack - 0x818
  unsigned long v228; // d1 | stack - 0x810 | x8
  char v229 [16]; // d0 | q0 | q1 | stack - 0x808
  char v230 [16]; // q0 | q1 | stack - 0x7f8 | x8
  unsigned long v231; // stack - 0x7e0
  unsigned long v232; // stack - 0x7d8
  unsigned long v233; // stack - 0x7d0
  char (*v234)[16]; // ram 0x1 | stack - 0x748 | stack - 0x780 | stack - 0x788 | stack - 0x7c8 | x0 | x19 | x3 | x8
  char *v235; // stack - 0x730 | stack - 0x740 | stack - 0x7c0 | x29
  char v236; // stack - 0x791
  char v237; // stack - 0x734 | stack - 0x78c
  unsigned char v238; // stack - 0x733 | stack - 0x78b
  char v239; // stack - 0x732 | stack - 0x78a
  char v240; // ram 0x50 | stack - 0x731 | stack - 0x789
  unsigned int v241; // ram 0x55 | stack - 0x784
  undefined6 v242; // stack - 0x777
  unsigned int v243; // stack - 0x76c
  char v244; // ram 0x61 | ram 0x99 | stack - 0x768
  unsigned short v245; // stack - 0x767
  unsigned int v246; // stack - 0x765
  char v247; // ram 0xa0 | stack - 0x718 | stack - 0x761
  char v248; // ram 0x98 | stack - 0x759
  char v249 [7]; // ram 0xd | stack - 0x758
  char v250; // ram 0x11 | stack - 0x751
  undefined7 v251; // stack - 0x750
  char v252; // stack - 0x729
  unsigned char v253; // stack - 0x728 | stack - 0x738 | w28
  undefined5 v254; // stack - 0x727
  unsigned int v255; // stack - 0x71c | stack - 0x765 | w17
  char v256; // stack - 0x718 | stack - 0x761
  undefined6 v257; // stack - 0x717
  undefined7 v258; // stack - 0x70f
  unsigned char v259; // stack - 0x708
  undefined6 v260; // stack - 0x707
  char v261; // stack - 0x6fd | stack - 0x9d | w9
  unsigned int v262; // stack - 0x6fc | stack - 0x9c | w24 | w9
  char (*v263)[16]; // d0 | d2 | d3 | d5 | stack - 0x380 | stack - 0x6e0 | x16 | x9
  unsigned long v264; // q0 | q2 | q3 | q5 | stack - 0x378 | stack - 0x6d8 | stack - 0x780 | x8
  unsigned int v265; // stack - 0x6c8 | w26
  unsigned int v266; // stack - 0x6c4 | w0
  undefined5 v267; // stack - 0x6bd
  char (*v268)[16]; // q0 | q1 | q2 | q5 | ram 0x49 | ram 0x9 | stack - 0x358 | stack - 0x6b8 | stack - 0x798 | x0 | x8
  unsigned int v269; // stack - 0x6b0
  unsigned int v270; // stack - 0x6ac | w2
  undefined3 v271; // stack - 0x6a8
  undefined5 v272; // stack - 0x6a5
  unsigned long v273; // d0 | stack - 0x6a0
  unsigned int v274; // stack - 0x698
  unsigned long v275; // q0 | stack - 0x688 | stack - 0x7b0 | x10 | x8
  unsigned int v276; // stack - 0x680 | stack - 0x7a8 | w10
  unsigned char v277; // stack - 0x67c | w10
  unsigned char v278; // stack - 0x67b | w8
  unsigned short v279; // stack - 0x67a | w11
  unsigned long v280; // q0 | q1 | stack - 0x678
  unsigned long v281; // d0 | stack - 0x160 | stack - 0x670
  unsigned long v282; // q0 | stack - 0x158 | stack - 0x668
  unsigned long v283; // d1 | stack - 0x150 | stack - 0x660
  unsigned long v284; // q1 | stack - 0x148 | stack - 0x658
  unsigned long v285; // d0 | stack - 0x650
  unsigned long v286; // q0 | stack - 0x648
  void *v287; // q1 | stack - 0x638
  char *v288; // d0 | stack - 0x630
  unsigned long v289; // q0 | stack - 0x628
  char *v290; // d1 | stack - 0x620
  unsigned long v291; // q1 | stack - 0x618
  long v292; // d0 | stack - 0x610 | stack - 0x760 | x26
  unsigned long v293; // q0 | stack - 0x608 | stack - 0x758 | x19 | x21
  undefined8 v294; // d1 | stack - 0x600 | stack - 0x750 | x27
  undefined8 v295; // q1 | stack - 0x5f8
  unsigned long v296; // d0 | stack - 0x5f0
  unsigned long v297; // q0 | stack - 0x5e8
  char (*v298)[16]; // d1 | stack - 0x5e0
  char (*v299)[16]; // q1 | stack - 0x5d8
  char (*v300)[16]; // q0 | stack - 0x5c8
  char *v301; // d1 | stack - 0x5c0
  char *v302; // q1 | stack - 0x5b8
  char v303 [16]; // d1 | q1 | ram 0x1098c46c8 | ram 0x1098c46d0 | stack - 0x430 | stack - 0x598 | stack - 0x5a0
  char v304 [16]; // q1 | stack - 0x580
  unsigned long v305; // d0 | stack - 0x570
  unsigned long v306; // q0 | stack - 0x568
  void *v307; // q1 | stack - 0x558
  unsigned long v308; // d0 | stack - 0x550
  unsigned long v309; // q0 | stack - 0x548
  unsigned long v310; // d1 | stack - 0x540
  unsigned long v311; // q1 | stack - 0x538
  unsigned long v312; // d0 | stack - 0x530
  char (*v313)[16]; // q0 | stack - 0x528 | stack - 0x6f8
  unsigned int v314; // stack - 0x520 | stack - 0x6f0 | w0 | w8
  unsigned int v315; // stack - 0x51c
  unsigned long v316; // q1 | stack - 0x3a8 | stack - 0x518
  unsigned long v317; // d0 | stack - 0x510
  unsigned long v318; // q0 | stack - 0x508
  unsigned int v319; // stack - 0x500 | stack - 0x720 | w12 | w15
  unsigned int v320; // stack - 0x4fc
  unsigned long v321; // q1 | stack - 0x4f8
  unsigned long v322; // d0 | stack - 0x4f0
  unsigned long v323; // q0 | stack - 0x4e8
  unsigned long v324; // d1 | stack - 0x4e0 | x8
  unsigned long v325; // q1 | stack - 0x4d8
  unsigned long v326; // d0 | stack - 0x4d0
  unsigned long v327; // q0 | stack - 0x4c8
  unsigned long v328; // d1 | stack - 0x4c0
  unsigned long v329; // q1 | stack - 0x4b8
  char v330; // stack - 0x340 | stack - 0x4b0
  undefined4 v331; // stack - 0x2c0 | stack - 0x33f | stack - 0x4af | stack - 0x7a8 | w8 | w9
  undefined3 v332; // stack - 0x2bc | stack - 0x4ab
  char v333 [16]; // d0 | d1 | q0 | q1 | ram 0x107bba660 | ram 0x107bba668 | ram 0x1098c8798 | stack - 0x180 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x428 | stack - 0x430 | stack - 0x598 | stack - 0x5a0 | stack - 0x788 | stack - 0x790 | x8
  char v334 [16]; // d3 | q0 | q1 | q3 | q4 | ram 0x107bba678 | stack - 0x408 | stack - 0x410 | stack - 0x580 | stack - 0x768 | stack - 0x770
  unsigned long v335; // d0 | d1 | d2 | d3 | ram 0x71 | stack - 0x400 | stack - 0x570 | stack - 0x760 | x8
  unsigned long v336; // d0 | q0 | q1 | q2 | q3 | ram 0x109116120 | ram 0x79 | stack - 0x3f8 | stack - 0x568 | stack - 0x758
  unsigned long v337; // d0 | d1 | d2 | stack - 0x3f0 | stack - 0x750
  void *v338; // q0 | q1 | q2 | stack - 0x3e8 | stack - 0x558 | stack - 0x748
  char *v339; // d0 | d1 | d2 | d4 | stack - 0x3e0 | stack - 0x740 | x8
  unsigned long v340; // d0 | q0 | q1 | q2 | q4 | stack - 0x3d8 | stack - 0x548 | stack - 0x738
  unsigned long v341; // d1 | d4 | d5 | q0 | stack - 0x3d0 | stack - 0x540 | stack - 0x730 | x8
  unsigned long v342; // q1 | q4 | q5 | stack - 0x3c8 | stack - 0x538 | stack - 0x728
  unsigned long v343; // d0 | d2 | d3 | d5 | stack - 0x3c0 | stack - 0x530 | stack - 0x720
  unsigned long v344; // q2 | q3 | q5 | stack - 0x3b8 | stack - 0x718
  char v345 [16]; // stack - 0x3b0
  unsigned long v346; // d0 | d1 | d2 | d5 | stack - 0x3a0 | stack - 0x510 | stack - 0x700
  char (*v347)[16]; // q1 | q2 | q5 | stack - 0x398
  char (*v348)[16]; // d3 | d4 | stack - 0x390
  char (*v349)[16]; // q3 | q4 | stack - 0x388
  char (*v350)[16]; // d2 | d3 | d5 | stack - 0x380
  unsigned long v351; // q0 | q2 | q3 | q5 | stack - 0x378 | stack - 0x4e8
  char (*v352)[16]; // d0 | d1 | d4 | stack - 0x370
  unsigned long v353; // q0 | q1 | q4 | stack - 0x368 | stack - 0x4d8 | stack - 0x6c8
  unsigned long v354; // d0 | d1 | d2 | d5 | stack - 0x360 | stack - 0x4d0 | stack - 0x6c0
  char (*v355)[16]; // q1 | q2 | q5 | stack - 0x358
  unsigned long v356; // d0 | d1 | d4 | stack - 0x350 | stack - 0x4c0 | stack - 0x6b0
  unsigned long v357; // q0 | q1 | q4 | stack - 0x348 | stack - 0x4b8 | stack - 0x6a8
  char v358; // stack - 0x340
  undefined4 v359; // stack - 0x33f
  undefined3 v360; // stack - 0x2bc | stack - 0x33b | stack - 0x4ab
  char v361; // stack - 0x338
  unsigned long v362; // stack - 0x2e0
  unsigned int v363; // stack - 0x2c8 | w1
  unsigned int v364; // stack - 0x2bc
  unsigned long v365; // q0 | q1 | stack - 0x2b8 | stack - 0x438 | stack - 0x5a8
  char *v366; // d2 | stack - 0x2b0
  unsigned long v367; // q1 | q2 | stack - 0x2a8 | stack - 0x428 | stack - 0x598 | x8
  unsigned long v368; // stack - 0x2a0 | x8
  unsigned long v369; // stack - 0x1d0 | stack - 0x2a8 | x8
  char *v370; // stack - 0x1a0
  unsigned long v371; // stack - 0x198
  unsigned long v372; // stack - 0x190
  char v373 [16]; // d1 | q1 | stack - 0x168 | stack - 0x170
  char v374 [16]; // d0 | q0 | stack - 0x158 | stack - 0x160 | stack - 0x668 | stack - 0x670 | x8
  char v375 [16]; // d1 | q1 | stack - 0x148 | stack - 0x150 | stack - 0x658 | stack - 0x660
  unsigned long v376; // d0 | stack - 0x140 | stack - 0x650
  unsigned long v377; // q0 | stack - 0x138 | stack - 0x648
  char *v378; // d1 | stack - 0x130 | stack - 0x640
  void *v379; // q1 | stack - 0x128 | stack - 0x638
  char *v380; // d0 | d1 | d2 | d4 | stack - 0x120 | stack - 0x3e0 | stack - 0x630 | stack - 0x740 | x12 | x8
  unsigned long v381; // q0 | stack - 0x118 | stack - 0x628
  char *v382; // d0 | d1 | stack - 0x110 | stack - 0x620 | stack - 0x740 | x12
  unsigned long v383; // q0 | q1 | stack - 0x108 | stack - 0x618
  long v384; // d0 | stack - 0x100 | stack - 0x610
  unsigned long v385; // q0 | stack - 0x608 | stack - 0xf8
  unsigned long v386; // d0 | d1 | ram 0x81 | stack - 0x5f0 | stack - 0xe0 | x8
  unsigned long v387; // q0 | q1 | stack - 0x5e8 | stack - 0xd8
  char (*v388)[16]; // q0 | q1 | stack - 0x5d8 | stack - 0xc8 | x17 | x20
  char (*v389)[16]; // q0 | stack - 0x5c8 | stack - 0x6f8 | stack - 0xb8 | x11 | x20
  char *v390; // q1 | q2 | stack - 0x5b8 | stack - 0xa8 | w23 | x21
  unsigned long v391; // q1 | stack - 0x751 | stack - 0x88 | x8
  unsigned long v392; // stack - 0x80
  char v393; // stack - 0x4c | stack - 0x768 | stack - 0x789 | stack - 0x7a9 | w25 | w28 | w9
  
  v80 = v272;
  v79 = v271;
  v78 = v270;
  v181 = v269;
  v77 = v267;
  v35 = v99;
  v65 = v266;
  v186 = v265;
  v43 = v262;
  v76 = v261;
  v75 = *(unsigned short *)&v102[1];
  v74 = v102[0];
  v73 = v125;
  v47 = v260;
  v72 = v259;
  v71 = v258;
  v70 = v108;
  v69 = v109;
  v38 = v257;
  v63 = v256;
  v51 = v255;
  v50 = v112;
  v59 = v105;
  v58 = v106;
  v34 = v254;
  v46 = v253;
  v54 = v252;
  v57 = v114;
  v68 = ((char *)&v103)[7];
  v52 = ((char *)&v103)[6];
  v48 = ((char *)&v103)[5];
  v40 = ((char *)&v103)[4];
  v39 = ((char *)&v103)[3];
  v62 = *(unsigned short *)((char *)&v103 + 1);
  v56 = v103;
  v36 = v129;
  v55 = v251;
  v42 = v250;
  memcpy(&v67,&v249,7);
  v161 = v248;
  v53 = v121;
  v168 = v247;
  v41 = v246;
  v33 = v245;
  v393 = v244;
  v153 = v241;
  v147 = v122;
  memcpy(&v4,&v81,0x10);
  v17 = dat_2;
  v37 = dat_1;
  v177 = (void *)CONCAT44(v243,v127);
  v203 = &Stackfffffffffffffff0;
  v133 = v81;
  v132 = (char *)v81;
  *(unsigned long *)&v30[8] = 0;
  *(unsigned long *)v30 = (unsigned long)v20;
  *(unsigned __int128 *)v81 = *(unsigned __int128 *)v30 << 0x40;
  memcpy(&v30,&v81,0x10);
  v151 = (void *)&v82;
  v143 = &v83;
  v195 = (char (*)[16])v84;
  v152 = (*a5)[0];
  v154 = (char (*)[16])(unsigned long)v152;
  v173 = (char (*)[16])0x1;
  v164 = &dat_10911512a;
  v169 = *(unsigned short *)((long)v154 * 2 + 0x10911512a);
  v170 = (char (*)[16])(unsigned long)v169;
  v166 = (char (*)[16])((long)v170 * 4 + 0x1055c67b4);
  v175 = (char (*)[16])0x1;
  v178 = (char (*)[16])0x1;
  v199 = 1;
  v198 = (char (*)[16])0x1;
  v192 = (char *)0x1;
  v196 = (char (*)[16])0x1;
  v201 = (char (*)[16])0x1;
  v194 = (char (*)[16])0x1;
  v190 = (char (*)[16])0x1;
  v162 = (int)v143;
  v265 = (unsigned int)v353;
  v266 = (unsigned int)((unsigned long)v353 >> 0x20);
  v99 = (undefined3)v354;
  v267 = (undefined5)((unsigned long)v354 >> 0x18);
  v269 = (unsigned int)v356;
  v270 = (unsigned int)((unsigned long)v356 >> 0x20);
  v271 = (undefined3)v357;
  v272 = (undefined5)((unsigned long)v357 >> 0x18);
  v112 = (unsigned int)v343;
  v255 = (unsigned int)((unsigned long)v343 >> 0x20);
  v256 = (char)v344;
  v109 = (char)((unsigned long)v344 >> 0x38);
  v257 = (undefined6)((unsigned long)v344 >> 8);
  v108 = SUB161(*(unsigned __int128 *)v345,0);
  v258 = SUB167(*(unsigned __int128 *)v345,1);
  v259 = SUB161(*(unsigned __int128 *)v345,8);
  v125 = SUB161(*(unsigned __int128 *)v345,0xf);
  v260 = SUB166(*(unsigned __int128 *)v345,9);
  *(unsigned short *)&v102[1] = SUB82((unsigned long)v346 >> 8,0);
  v102[0] = (unsigned char)v346;
  v261 = (char)((unsigned long)v346 >> 0x18);
  v262 = (unsigned long)v346 >> 0x20;
  v248 = (char)((unsigned long)v335 >> 0x38);
  v121 = (undefined7)v335;
  v250 = (unsigned long)v336 >> 0x38;
  v249._0_7_ = SUB87(v336,0);
  v129 = (char)((unsigned long)v337 >> 0x38);
  v251 = (undefined7)v337;
  *(unsigned short *)((char *)&v103 + 1) = SUB82((unsigned long)v340 >> 8,0);
  *(char *)&v103 = (char)v340;
  ((char *)&v103)[3] = (char)((unsigned long)v340 >> 0x18);
  ((char *)&v103)[4] = (char)((unsigned long)v340 >> 0x20);
  ((char *)&v103)[5] = (char)((unsigned long)v340 >> 0x28);
  ((char *)&v103)[6] = (char)((unsigned long)v340 >> 0x30);
  ((char *)&v103)[7] = (char)((unsigned long)v340 >> 0x38);
  v252 = (char)((unsigned long)v341 >> 0x38);
  v114 = SUB87(v341,0);
  v253 = v342;
  v61 = v253;
  v106 = (char)((unsigned long)v342 >> 0x30);
  v167 = v106;
  v105 = (char)((unsigned long)v342 >> 0x38);
  v60 = v105;
  v254 = SUB85((unsigned long)v342 >> 8,0);
  v245 = SUB162(*(unsigned __int128 *)v334,9);
  v244 = SUB161(*(unsigned __int128 *)v334,8);
  v247 = SUB161(*(unsigned __int128 *)v334,0xf);
  v246 = SUB164(*(unsigned __int128 *)v334,0xb);
  v253 = v202;
  v106 = (char)((unsigned long)v202 >> 0x30);
  v105 = (char)((unsigned long)v202 >> 0x38);
  dat_1 = (unsigned char)a5;
  v44 = dat_1;
  dat_2 = (undefined7)((unsigned long)a5 >> 8);
  v45 = dat_2;
  v122 = SUB84(a5,0);
  v241 = (unsigned long)a5 >> 0x20;
  v134 = v81;
  v135 = v81;
  v136 = v81;
  v141 = (unsigned long *)v81;
  v189 = a5;
  switch(v152) {
    case 0:
    case 0x12:
      if (*(long *)a5[6] != *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] || *(long *)&a5[5][8] != *(long *)*(char (*)[16])*(char (**)[16])a2) break;
      v194 = NULL;
      v142 = *(unsigned long *)a5[3];
      v150 = *(unsigned long *)a5[4];
      v113._0_7_ = SUB87((unsigned long)*(unsigned long *)&a5[2][8] >> 8,0);
      v116 = (unsigned char)*(unsigned long *)&a5[2][8];
      v128 = (char)((unsigned long)v142 >> 0x38);
      v242 = (undefined6)((unsigned long)v142 >> 8);
      v110 = (unsigned char)v142;
      v243 = (unsigned int)((unsigned long)*(unsigned long *)&a5[3][8] >> 0x20);
      v127 = (unsigned int)*(unsigned long *)&a5[3][8];
      v247 = (char)((unsigned long)v150 >> 0x38);
      v246 = (unsigned int)((unsigned long)v150 >> 0x18);
      v245 = (unsigned short)((unsigned long)v150 >> 8);
      v244 = (char)v150;
      v151 = *(void **)a5[6];
      v248 = (char)((unsigned long)*(unsigned long *)&a5[4][8] >> 0x38);
      v121 = (undefined7)*(unsigned long *)&a5[4][8];
      v250 = (unsigned long)*(unsigned long *)a5[5] >> 0x38;
      v249._0_7_ = SUB87(*(unsigned long *)a5[5],0);
      v129 = (char)((unsigned long)*(unsigned long *)&a5[5][8] >> 0x38);
      v251 = (undefined7)*(unsigned long *)&a5[5][8];
      v142 = *(unsigned long *)a5[1];
      v191 = 2;
      v150 = *(unsigned long *)&a5[1][8];
      v84._1_7_ = SUB87((unsigned long)*(unsigned long *)&(*a5)[8] >> 8,0);
      v84[0] = (unsigned char)*(unsigned long *)&(*a5)[8];
      v236 = (char)((unsigned long)v142 >> 0x38);
      v84._9_6_ = SUB86((unsigned long)v142 >> 8,0);
      v84[8] = (unsigned char)v142;
      v240 = (unsigned long)v150 >> 0x38;
      v239 = (char)((unsigned long)v150 >> 0x30);
      v238 = (unsigned long)v150 >> 0x28;
      v237 = (char)((unsigned long)v150 >> 0x20);
      v130 = (unsigned int)v150;
      v241 = (unsigned long)*(unsigned long *)a5[2] >> 0x20;
      v122 = (unsigned int)*(unsigned long *)a5[2];
      v173 = v175;
      v175 = v178;
      v178 = (char (*)[16])0x1;
label_1055c6dec:
      v142 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xc0))[8];
      v150 = *(unsigned long *)*(char (*)[16])((long)v195 + 0xd0);
      v206 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xd0))[8];
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x2b0) = *(unsigned long *)*(char (*)[16])((long)v195 + 0xc0);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x2b0))[8] = v142;
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x2c0) = v150;
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x2c0))[8] = v206;
      v142 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xe0))[8];
      v150 = *(unsigned long *)*(char (*)[16])((long)v195 + 0xf0);
      v206 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xf0))[8];
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x2d0) = *(unsigned long *)*(char (*)[16])((long)v195 + 0xe0);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x2d0))[8] = v142;
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x2e0) = v150;
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x2e0))[8] = v206;
      v142 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x80))[8];
      v150 = *(unsigned long *)*(char (*)[16])((long)v195 + 0x90);
      v206 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x90))[8];
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x270) = *(unsigned long *)*(char (*)[16])((long)v195 + 0x80);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x270))[8] = v142;
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x280) = v150;
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x280))[8] = v206;
      v142 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xa0))[8];
      v150 = *(unsigned long *)*(char (*)[16])((long)v195 + 0xb0);
      v206 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xb0))[8];
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x290) = *(unsigned long *)*(char (*)[16])((long)v195 + 0xa0);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x290))[8] = v142;
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x2a0) = v150;
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x2a0))[8] = v206;
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x230) = CONCAT17(v248,v121);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x230))[8] = CONCAT17(v250,v249._0_7_);
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x240) = CONCAT17(v129,v251);
      *(char (**)[16])&(*(char (*)[16])((long)v195 + 0x240))[8] = v101;
      *(char **)*(char (*)[16])((long)v195 + 0x250) = v111;
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x250))[8] = CONCAT17(((char *)&v103)[7],CONCAT16(((char *)&v103)[6],CONCAT15(((char *)&v103)[5],CONCAT14(((char *)&v103)[4],CONCAT13(((char *)&v103)[3],CONCAT21(*(unsigned short *)((char *)&v103 + 1),(char)v103))))));
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x260) = CONCAT17(v252,v114);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x260))[8] = CONCAT17(v105,CONCAT16(v106,CONCAT51(v254,v253)));
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x1f0) = CONCAT71(v84._1_7_,v84[0]);
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x1f0))[8] = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
      *(unsigned long *)*(char (*)[16])((long)v195 + 0x200) = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x200))[8] = CONCAT44(v241,v122);
      memcpy(&v12[1],&v113,7);
      v12[0] = v116;
      v12[8] = v110;
      memcpy(&v12[9],&v242,6);
      v12[0xf] = v128;
      *(unsigned int *)&v15[4] = v243;
      *(unsigned int *)v15 = v127;
      v15[8] = v244;
      *(unsigned short *)&v15[9] = v245;
      *(unsigned int *)&v15[0xb] = v246;
      v15[0xf] = v247;
      *(char (*)[16])((long)v195 + 0x210) = *(unsigned __int128 *)v12;
      *(char (*)[16])((long)v195 + 0x220) = *(unsigned __int128 *)v15;
      v168 = (char)v191;
      v330 = v168;
      v147 = *(unsigned int *)&v20;
      v332 = SUB163(*(unsigned __int128 *)v81,0xc);
      if (a3) {
        v164 = *(char (**)[16])&(*(char (*)[16])((long)v195 + 0xc0))[8];
        v203 = *(char **)*(char (*)[16])((long)v195 + 0xd0);
        v213 = *(char **)&(*(char (*)[16])((long)v195 + 0xd0))[8];
        v126 = *(char **)*(char (*)[16])((long)v195 + 0xc0);
        v389 = v164;
        v107 = v203;
        v390 = v213;
        v208 = *(unsigned long *)*(char (*)[16])((long)v195 + 0xe0);
        v210 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xe0))[8];
        v215 = *(unsigned long *)*(char (*)[16])((long)v195 + 0xf0);
        v204 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xf0))[8];
        *(unsigned __int128 *)v97 = *(char (*)[16])((long)v195 + 0xe0);
        v124 = v215;
        v391 = v204;
        v149 = *(long *)*(char (*)[16])((long)v195 + 0x80);
        v211 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x80))[8];
        v216 = *(unsigned long *)*(char (*)[16])((long)v195 + 0x90);
        v219 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x90))[8];
        v384 = v149;
        v385 = v211;
        *(unsigned long *)v14 = v216;
        *(unsigned long *)&v14[8] = v219;
        v209 = *(unsigned long *)*(char (*)[16])((long)v195 + 0xa0);
        v212 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0xa0))[8];
        v154 = *(char (**)[16])*(char (*)[16])((long)v195 + 0xb0);
        v190 = *(char (**)[16])&(*(char (*)[16])((long)v195 + 0xb0))[8];
        v386 = v209;
        v387 = v212;
        v104 = v154;
        v388 = v190;
        v376 = CONCAT17(v248,v121);
        v377 = CONCAT17(v250,v249._0_7_);
        v378 = (char *)CONCAT17(v129,v251);
        v379 = (void *)v101;
        v206 = CONCAT17(((char *)&v103)[7],CONCAT16(((char *)&v103)[6],CONCAT15(((char *)&v103)[5],CONCAT14(((char *)&v103)[4],CONCAT13(((char *)&v103)[3],CONCAT21(*(unsigned short *)((char *)&v103 + 1),(char)v103))))));
        v207 = CONCAT17(v105,CONCAT16(v106,CONCAT51(v254,v253)));
        v380 = v111;
        v381 = v206;
        v382 = (char *)CONCAT17(v252,v114);
        v383 = v207;
        v142 = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
        v150 = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
        *(unsigned long *)&v86[8] = v142;
        *(unsigned long *)v86 = CONCAT71(v84._1_7_,v84[0]);
        *(unsigned long *)&v373[8] = CONCAT44(v241,v122);
        *(unsigned long *)v373 = v150;
        memcpy(&v13[1],&v113,7);
        v13[0] = v116;
        v13[8] = v110;
        memcpy(&v13[9],&v242,6);
        v13[0xf] = v128;
        *(unsigned int *)&v16[4] = v243;
        *(unsigned int *)v16 = v127;
        v16[8] = v244;
        *(unsigned short *)&v16[9] = v245;
        *(unsigned int *)&v16[0xb] = v246;
        v16[0xf] = v247;
        memcpy(&v374,&v13,0x10);
        memcpy(&v375,&v16,0x10);
        v364 = CONCAT13(((char *)&v364)[3],v332);
        v143 = *(char (**)[16])*a3;
        if (v143) { // branch-flip
          v179 = *(unsigned long *)v143[2];
          do {
            if (0 <= (long)v179) goto label_1055c7060;
            a3 = v194;
            if (!((v179 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) goto label_1055c78f4;
            v1 = v179 + 1;
            v184 = *(unsigned long *)v143[2];
            v139 = v184 != v179;
            v179 = v184;
          } while (v139);
          *(unsigned long *)v143[2] = v1 | 0x8000000000000000;
          *(unsigned int *)&v81[4] = (int)v175;
          *(unsigned int *)v81 = (int)v178;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v141 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
          v195 = (char[8])v173;
          if (!v141) goto label_1055c790c;
          v141[0x19] = (unsigned long)v126;
          v141[0x1a] = (unsigned long)v389;
          v141[0x1b] = (unsigned long)v107;
          v141[0x1c] = (unsigned long)v390;
          v141[0x1d] = *(unsigned long *)v97;
          v141[0x1e] = (unsigned long)v115;
          v141[0x1f] = v124;
          v141[0x20] = v391;
          v141[0x11] = v384;
          v141[0x12] = v385;
          v141[0x13] = *(unsigned long *)v14;
          v141[0x14] = *(unsigned long *)&v14[8];
          v141[0x15] = v386;
          v141[0x16] = v387;
          v141[0x17] = (unsigned long)v104;
          v141[0x18] = (unsigned long)v388;
          v141[9] = v376;
          v141[10] = v377;
          v141[0xb] = (unsigned long)v378;
          v141[0xc] = (unsigned long)v379;
          v141[0xd] = (unsigned long)v380;
          v141[0xe] = v381;
          v141[0xf] = (unsigned long)v382;
          v141[0x10] = v383;
          v141[1] = *(unsigned long *)v86;
          v141[2] = *(unsigned long *)&v86[8];
          v141[3] = *(unsigned long *)v373;
          v141[4] = *(unsigned long *)&v373[8];
          *(char (*)[16])&v141[5] = *(unsigned __int128 *)v374;
          *v141 = 0;
          *(char (*)[16])&v141[7] = *(unsigned __int128 *)v375;
          *(char *)&v141[0x21] = v168;
          *(unsigned int *)((long)v141 + 0x109) = v82;
          ((unsigned int *)v141)[0x43] = CONCAT31((undefined3)v364,((char *)&v82)[3]);
          LOAcquire();
          v140 = *(unsigned long **)v143[1];
          *(unsigned long **)v143[1] = v141;
          LORelease();
          *v140 = (unsigned long)v141;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v143[3]);
          v190 = (char (*)[16])0x1;
          v178 = (char (*)[16])(unsigned long)(unsigned int)*(unsigned int *)v81;
          v175 = (char (*)[16])(unsigned long)(unsigned int)*(unsigned int *)&v81[4];
        }
        else {
label_1055c7060:
          *(char **)*(char (*)[16])((long)v195 + 0x420) = *(char **)*(char (*)[16])((long)v195 + 0xc0);
          *(char (**)[16])&(*(char (*)[16])((long)v195 + 0x420))[8] = v164;
          *(char **)*(char (*)[16])((long)v195 + 0x430) = v203;
          *(char **)&(*(char (*)[16])((long)v195 + 0x430))[8] = v213;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x440) = v208;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x440))[8] = v210;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x450) = v215;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x450))[8] = v204;
          *(long *)*(char (*)[16])((long)v195 + 0x3e0) = v149;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x3e0))[8] = v211;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x3f0) = v216;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x3f0))[8] = v219;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x400) = v209;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x400))[8] = v212;
          *(char (**)[16])*(char (*)[16])((long)v195 + 0x410) = v154;
          *(char (**)[16])&(*(char (*)[16])((long)v195 + 0x410))[8] = v190;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x3a0) = CONCAT17(v248,v121);
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x3a0))[8] = CONCAT17(v250,v249._0_7_);
          *(char **)*(char (*)[16])((long)v195 + 0x3b0) = (char *)CONCAT17(v129,v251);
          *(char (**)[16])&(*(char (*)[16])((long)v195 + 0x3b0))[8] = v101;
          *(char **)*(char (*)[16])((long)v195 + 0x3c0) = v111;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x3c0))[8] = v206;
          *(char **)*(char (*)[16])((long)v195 + 0x3d0) = (char *)CONCAT17(v252,v114);
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x3d0))[8] = v207;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x360) = CONCAT71(v84._1_7_,v84[0]);
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x360))[8] = v142;
          *(unsigned long *)*(char (*)[16])((long)v195 + 0x370) = v150;
          *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x370))[8] = CONCAT44(v241,v122);
          *(char (*)[16])((long)v195 + 0x380) = *(unsigned __int128 *)v13;
          *(char (*)[16])((long)v195 + 0x390) = *(unsigned __int128 *)v16;
          v360 = v332;
          v361 = 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventECselsIFnXOfRf_12delta_remote(v83);
          v190 = NULL;
        }
        goto label_1055c7638;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventECselsIFnXOfRf_12delta_remote(v85);
      goto label_1055c7634;
    case 1:
      if (*(long *)&a5[2][8] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)a5[2] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v192 = *(char **)&(*a5)[8];
        v191 = *(unsigned long *)a5[1];
        v149 = *(long *)&a5[1][8];
        v164 = (char (*)[16])(v191 + v149 * 0x10);
        memcpy(&v85,&dat_1098c46b8,0x10);
        *(unsigned long *)&v303[8] = dat_1098c46d0;
        *(unsigned long *)v303 = dat_1098c46c8;
        if (v149) goto label_1055c7918;
        goto label_1055c6910;
      }
      break;
    case 2:
      v154 = NULL;
      v164 = (char (*)[16])(unsigned long)*(unsigned int *)&(*a5)[4];
      goto label_1055c6960;
    case 3:
      if (*(long *)&(*a5)[9] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)&(*a5)[1] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v191 = 0xc;
        v173 = v175;
        v175 = v178;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 4:
      if (*(long *)a5[3] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)&a5[2][8] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v335 = *(unsigned long *)&a5[5][8];
        v142 = *(unsigned long *)a5[5];
        v150 = *(unsigned long *)a5[4];
        v206 = *(unsigned long *)a5[1];
        v207 = *(unsigned long *)&a5[1][8];
        v98 = v347;
        v131 = v348;
        v100 = (void *)v349;
        v268 = v355;
        v263 = v350;
        v264 = v351;
        v123 = v352;
        v111 = v339;
        v113._0_7_ = SUB87((unsigned long)*(unsigned long *)&a5[3][8] >> 8,0);
        v116 = (unsigned char)*(unsigned long *)&a5[3][8];
        v128 = (char)((unsigned long)v150 >> 0x38);
        v242 = (undefined6)((unsigned long)v150 >> 8);
        v110 = (unsigned char)v150;
        v243 = (unsigned int)((unsigned long)*(unsigned long *)&a5[4][8] >> 0x20);
        v127 = (unsigned int)*(unsigned long *)&a5[4][8];
        v247 = (char)((unsigned long)v142 >> 0x38);
        v246 = (unsigned int)((unsigned long)v142 >> 0x18);
        v245 = (unsigned short)((unsigned long)v142 >> 8);
        v244 = (char)v142;
        v84._1_7_ = SUB87((unsigned long)*(unsigned long *)&(*a5)[8] >> 8,0);
        v84[0] = (unsigned char)*(unsigned long *)&(*a5)[8];
        v236 = (char)((unsigned long)v206 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v206 >> 8,0);
        v84[8] = (unsigned char)v206;
        v240 = (unsigned long)v207 >> 0x38;
        v239 = (char)((unsigned long)v207 >> 0x30);
        v238 = (unsigned long)v207 >> 0x28;
        v237 = (char)((unsigned long)v207 >> 0x20);
        v130 = (unsigned int)v207;
        v241 = (unsigned long)*(unsigned long *)a5[2] >> 0x20;
        v122 = (unsigned int)*(unsigned long *)a5[2];
        v191 = 0xb;
        v248 = (char)((unsigned long)v335 >> 0x38);
        v121 = (undefined7)v335;
        v101 = (char (*)[16])v338;
        v173 = NULL;
        v175 = v178;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 5:
      if (*(long *)&a5[7][8] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)a5[7] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v340 = *(unsigned long *)a5[8];
        v341 = *(unsigned long *)&a5[8][8];
        v339 = *(char **)&a5[6][8];
        v142 = *(unsigned long *)*(char (*)[16])&a5[3][8];
        v150 = *(unsigned long *)a5[4];
        v335 = *(unsigned long *)&a5[4][8];
        v336 = *(unsigned long *)a5[5];
        v337 = *(unsigned long *)&a5[5][8];
        v338 = *(void **)a5[6];
        v206 = *(unsigned long *)*(char (*)[16])&(*a5)[8];
        v207 = *(unsigned long *)a5[1];
        v208 = *(unsigned long *)*(char (*)[16])&a5[1][8];
        *(unsigned __int128 *)v83 = *(char (*)[16])&(*a5)[8];
        *(unsigned __int128 *)v333 = *(char (*)[16])&a5[1][8];
        v209 = *(unsigned long *)*(char (*)[16])&a5[2][8];
        v210 = *(unsigned long *)a5[3];
        *(unsigned __int128 *)v95 = *(char (*)[16])&a5[2][8];
        *(unsigned __int128 *)v334 = *(char (*)[16])&a5[3][8];
        v113._0_7_ = SUB87((unsigned long)v209 >> 8,0);
        v116 = v209;
        v128 = (char)((unsigned long)v210 >> 0x38);
        v242 = (undefined6)((unsigned long)v210 >> 8);
        v110 = v210;
        v243 = (unsigned int)((unsigned long)v142 >> 0x20);
        v127 = (unsigned int)v142;
        v247 = (char)((unsigned long)v150 >> 0x38);
        v246 = (unsigned int)((unsigned long)v150 >> 0x18);
        v245 = (unsigned short)((unsigned long)v150 >> 8);
        v244 = (char)v150;
        v84._1_7_ = SUB87((unsigned long)v206 >> 8,0);
        v84[0] = (unsigned char)v206;
        v236 = (char)((unsigned long)v207 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v207 >> 8,0);
        v84[8] = (unsigned char)v207;
        v240 = (unsigned long)v208 >> 0x38;
        v239 = (char)((unsigned long)v208 >> 0x30);
        v238 = (unsigned long)v208 >> 0x28;
        v237 = (char)((unsigned long)v208 >> 0x20);
        v130 = (unsigned int)v208;
        v241 = (unsigned long)*(unsigned long *)a5[2] >> 0x20;
        v122 = (unsigned int)*(unsigned long *)a5[2];
        v191 = 8;
        v252 = (char)((unsigned long)v341 >> 0x38);
        v114 = SUB87(v341,0);
        v129 = (char)((unsigned long)v337 >> 0x38);
        v251 = (undefined7)v337;
        ((char *)&v103)[7] = (char)((unsigned long)v340 >> 0x38);
        ((char *)&v103)[6] = (char)((unsigned long)v340 >> 0x30);
        ((char *)&v103)[5] = (char)((unsigned long)v340 >> 0x28);
        ((char *)&v103)[4] = (char)((unsigned long)v340 >> 0x20);
        ((char *)&v103)[3] = (char)((unsigned long)v340 >> 0x18);
        *(unsigned short *)((char *)&v103 + 1) = SUB82((unsigned long)v340 >> 8,0);
        *(char *)&v103 = (char)v340;
        v248 = (char)((unsigned long)v335 >> 0x38);
        v121 = (undefined7)v335;
        v250 = (unsigned long)v336 >> 0x38;
        v249._0_7_ = SUB87(v336,0);
        v173 = v175;
        v175 = v178;
        v178 = NULL;
        goto label_1055c6dec;
      }
      break;
    case 6:
      if (*(long *)&a5[2][8] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)a5[2] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        *(unsigned __int128 *)v4 = *(char (*)[16])&a5[1][8];
        v191 = *(unsigned long *)a5[1];
        *(unsigned __int128 *)v30 = *(char (*)[16])&(*a5)[8];
        *(unsigned long *)v374 = *(unsigned long *)&a5[2][8];
        v192 = (char *)(v191 + *(long *)*(char (*)[16])&a5[1][8] * 0x50);
        memcpy(&v83,&dat_1098c8788,0x10);
        memcpy(&v333,&dat_1098c8798,0x10);
        __RINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2a_4iter6traits7collect6ExtendTBP_B1v_EE6extendINtNtNtB3x_8adapters10filter_map9FilterMapINtNtNtB2a_5slice4iter4IterNtCshvfOvuTnwyl_21delta_remote_protocol35HistoryConnectionStateActorSnapshotENCNvMsa_NtCselsIFnXOfRf_12delta_remote6remoteNtB6P_23HistoryConnectionDriver21handle_server_message0EEB6R_(v83,v191,v192);
        v365 = SUB168(*(unsigned __int128 *)v83,8);
        v364 = SUB164(*(unsigned __int128 *)v83,4);
        v82 = SUB164(*(unsigned __int128 *)v83,0);
        v366 = (char *)*(unsigned long *)v333;
        v367 = *(unsigned long *)&v333[8];
        if (a3) {
          v196 = *(char (**)[16])*a3;
          if (!v196) {
label_1055c7348:
            v350 = (char (*)[16])v322;
            v351 = v323;
            v352 = (char (*)[16])v324;
            v353 = v325;
            v354 = v326;
            v355 = (char (*)[16])v327;
            v356 = v328;
            v357 = v329;
            v343 = v312;
            v344 = (unsigned long)v313;
            v346 = v317;
            v347 = (char (*)[16])v318;
            v349 = (char (*)[16])v321;
            v335 = v305;
            v336 = v306;
            v337 = (unsigned long)v118;
            v338 = v307;
            v339 = (char *)v308;
            v340 = v309;
            v341 = v310;
            v342 = v311;
            memcpy(&v95,&v96,0x10);
            memcpy(&v334,&v304,0x10);
            v358 = 9;
            v361 = 1;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6remote23DeltaRemoteHistoryEventECselsIFnXOfRf_12delta_remote(v83);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCshvfOvuTnwyl_21delta_remote_protocol35HistoryConnectionStateActorSnapshotENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(v86);
            if (*(unsigned long *)v86)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v86[8],*(unsigned long *)v86 * 0x50,8);
            if ((10 < (unsigned char)(*a5)[0]) || (!(0x7f7U >> (unsigned long)((unsigned char)(*a5)[0] & 0x1f) & 1)))
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshvfOvuTnwyl_21delta_remote_protocol13ServerMessageECselsIFnXOfRf_12delta_remote(a5);
            return NULL;
          }
          v179 = *(unsigned long *)v196[2];
          do {
            if (0 <= (long)v179) goto label_1055c7348;
            if (!((v179 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) goto label_1055c78f4;
            v1 = v179 + 1;
            v184 = *(unsigned long *)v196[2];
            v139 = v184 != v179;
            v179 = v184;
          } while (v139);
          *(unsigned long *)v196[2] = v1 | 0x8000000000000000;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v141 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
          if (!v141) goto label_1055c790c;
          v141[0x19] = v322;
          v141[0x1a] = v323;
          v141[0x1b] = v324;
          v141[0x1c] = v325;
          v141[0x1d] = v326;
          v141[0x1e] = v327;
          v141[0x1f] = v328;
          v141[0x20] = v329;
          v141[0x11] = v312;
          v141[0x12] = (unsigned long)v313;
          v141[0x13] = CONCAT44(v315,v314);
          v141[0x14] = v316;
          v141[0x15] = v317;
          v141[0x16] = v318;
          v141[0x17] = CONCAT44(v320,v319);
          v141[0x18] = v321;
          v141[9] = v305;
          v141[10] = v306;
          v141[0xb] = (unsigned long)v118;
          v141[0xc] = (unsigned long)v307;
          v141[0xd] = v308;
          v141[0xe] = v309;
          v141[0xf] = v310;
          v141[0x10] = v311;
          v141[1] = *(unsigned long *)v85;
          v141[2] = *(unsigned long *)&v85[8];
          v141[3] = *(unsigned long *)v303;
          v141[4] = *(unsigned long *)&v303[8];
          *(char (*)[16])&v141[5] = *(unsigned __int128 *)v96;
          *v141 = 0;
          *(char (*)[16])&v141[7] = *(unsigned __int128 *)v304;
          *(char *)&v141[0x21] = 9;
          LOAcquire();
          v140 = *(unsigned long **)v196[1];
          *(unsigned long **)v196[1] = v141;
          LORelease();
          *v140 = (unsigned long)v141;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&v196[3]);
        }
        *(unsigned long *)&v83[8] = (char (*)[16])v191;
        *(unsigned long *)v83 = v191;
        *(unsigned long *)&v333[8] = (unsigned long)v192;
        *(unsigned long *)v333 = *(unsigned long *)v86;
        *(unsigned long *)&v31[8] = 0;
        *(unsigned long *)v31 = *(unsigned long *)&v95[8];
        *(unsigned __int128 *)v95 = *(unsigned __int128 *)v31 << 0x40;
        v337 = 0;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb6remote28RemoteHistoryConnectionStateEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB4_9into_iter8IntoIterNtCshvfOvuTnwyl_21delta_remote_protocol35HistoryConnectionStateActorSnapshotEINtNtB2C_3map3MapIB3u_NtB13_22HistoryConnectionStateENCNCNvMsa_NtCselsIFnXOfRf_12delta_remote6remoteNtB6a_23HistoryConnectionDriver21handle_server_messages_00ENCB64_s_0EE9from_iterB6c_(v84,v83);
        if (!a3)
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&v82);
        v199 = 0;
        v191 = 7;
        v198 = (char (*)[16])0x1;
        v192 = (char *)0x1;
        v196 = (char (*)[16])0x1;
        v201 = (char (*)[16])0x1;
        v194 = (char (*)[16])0x1;
        v173 = (char (*)[16])0x1;
        v175 = (char (*)[16])0x1;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 7:
      if (*(long *)a5[1] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)&(*a5)[8] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v201 = NULL;
        v263 = *(char (**)[16])&a5[0xd][8];
        v264 = *(unsigned long *)a5[0xe];
        v123 = *(char (**)[16])&a5[0xe][8];
        v266 = (unsigned int)((unsigned long)*(unsigned long *)a5[0xf] >> 0x20);
        v265 = (unsigned int)*(unsigned long *)a5[0xf];
        v142 = *(unsigned long *)a5[10];
        v150 = *(unsigned long *)a5[0xb];
        v255 = (unsigned int)((unsigned long)*(unsigned long *)&a5[9][8] >> 0x20);
        v112 = (unsigned int)*(unsigned long *)&a5[9][8];
        v109 = (char)((unsigned long)v142 >> 0x38);
        v257 = (undefined6)((unsigned long)v142 >> 8);
        v256 = (char)v142;
        v258 = (undefined7)((unsigned long)*(unsigned long *)&a5[10][8] >> 8);
        v108 = (unsigned char)*(unsigned long *)&a5[10][8];
        v125 = (unsigned long)v150 >> 0x38;
        v260 = (undefined6)((unsigned long)v150 >> 8);
        v259 = (unsigned char)v150;
        v142 = *(unsigned long *)&a5[0xb][8];
        v262 = (unsigned long)v142 >> 0x20;
        v261 = (char)((unsigned long)v142 >> 0x18);
        *(unsigned short *)&v102[1] = SUB82((unsigned long)v142 >> 8,0);
        v102[0] = (unsigned char)v142;
        v98 = *(char (**)[16])a5[0xc];
        v131 = *(char (**)[16])&a5[0xc][8];
        v100 = (void *)*(char (**)[16])a5[0xd];
        v151 = *(void **)a5[7];
        v248 = (char)((unsigned long)*(unsigned long *)&a5[5][8] >> 0x38);
        v121 = (undefined7)*(unsigned long *)&a5[5][8];
        v250 = (unsigned long)*(unsigned long *)a5[6] >> 0x38;
        v249._0_7_ = SUB87(*(unsigned long *)a5[6],0);
        v129 = (char)((unsigned long)*(unsigned long *)&a5[6][8] >> 0x38);
        v251 = (undefined7)*(unsigned long *)&a5[6][8];
        v203 = *(char **)&a5[7][8];
        v142 = *(unsigned long *)a5[8];
        v150 = *(unsigned long *)a5[9];
        ((char *)&v103)[7] = (char)((unsigned long)v142 >> 0x38);
        ((char *)&v103)[6] = (char)((unsigned long)v142 >> 0x30);
        ((char *)&v103)[5] = (char)((unsigned long)v142 >> 0x28);
        ((char *)&v103)[4] = (char)((unsigned long)v142 >> 0x20);
        ((char *)&v103)[3] = (char)((unsigned long)v142 >> 0x18);
        *(unsigned short *)((char *)&v103 + 1) = SUB82((unsigned long)v142 >> 8,0);
        *(char *)&v103 = (char)v142;
        v252 = (char)((unsigned long)*(unsigned long *)&a5[8][8] >> 0x38);
        v114 = SUB87(*(unsigned long *)&a5[8][8],0);
        v105 = (char)((unsigned long)v150 >> 0x38);
        v106 = (char)((unsigned long)v150 >> 0x30);
        v254 = SUB85((unsigned long)v150 >> 8,0);
        v253 = (unsigned char)v150;
        v142 = *(unsigned long *)a5[2];
        v150 = *(unsigned long *)&a5[2][8];
        v84._1_7_ = SUB87((unsigned long)*(unsigned long *)&a5[1][8] >> 8,0);
        v84[0] = (unsigned char)*(unsigned long *)&a5[1][8];
        v236 = (char)((unsigned long)v142 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v142 >> 8,0);
        v84[8] = (unsigned char)v142;
        v240 = (unsigned long)v150 >> 0x38;
        v239 = (char)((unsigned long)v150 >> 0x30);
        v238 = (unsigned long)v150 >> 0x28;
        v237 = (char)((unsigned long)v150 >> 0x20);
        v130 = (unsigned int)v150;
        v241 = (unsigned long)*(unsigned long *)a5[3] >> 0x20;
        v122 = (unsigned int)*(unsigned long *)a5[3];
        v142 = *(unsigned long *)a5[4];
        v150 = *(unsigned long *)a5[5];
        v113._0_7_ = SUB87((unsigned long)*(unsigned long *)&a5[3][8] >> 8,0);
        v116 = (unsigned char)*(unsigned long *)&a5[3][8];
        v128 = (char)((unsigned long)v142 >> 0x38);
        v242 = (undefined6)((unsigned long)v142 >> 8);
        v110 = (unsigned char)v142;
        v243 = (unsigned int)((unsigned long)*(unsigned long *)&a5[4][8] >> 0x20);
        v127 = (unsigned int)*(unsigned long *)&a5[4][8];
        v247 = (char)((unsigned long)v150 >> 0x38);
        v246 = (unsigned int)((unsigned long)v150 >> 0x18);
        v245 = (unsigned short)((unsigned long)v150 >> 8);
        v244 = (char)v150;
        v267 = (undefined5)((unsigned long)*(unsigned long *)&a5[0xf][8] >> 0x18);
        v99 = (undefined3)*(unsigned long *)&a5[0xf][8];
        v268 = *(char (**)[16])a5[0x10];
        v270 = (unsigned int)((unsigned long)*(unsigned long *)&a5[0x10][8] >> 0x20);
        v269 = (unsigned int)*(unsigned long *)&a5[0x10][8];
        v272 = (undefined5)((unsigned long)*(unsigned long *)a5[0x11] >> 0x18);
        v271 = (undefined3)*(unsigned long *)a5[0x11];
        ((char *)&v20)[7] = SUB161(*(unsigned __int128 *)v4,0xf);
        *(unsigned int *)&v66[3] = *(unsigned int *)&a5[0x11][0xc];
        v66._0_3_ = (undefined3)*(unsigned int *)&a5[0x11][9];
        v66[7] = ((char *)&v20)[7];
        *(unsigned long *)&v66[8] = 0;
        *(unsigned __int128 *)v81 = *(unsigned __int128 *)v66 << 0x40;
        v191 = (unsigned char)a5[0x11][8];
        v173 = v175;
        v175 = v178;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 8:
      if (*(long *)&a5[2][8] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)a5[2] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v196 = NULL;
        v142 = *(unsigned long *)a5[1];
        v84._1_7_ = SUB87((unsigned long)*(unsigned long *)&(*a5)[8] >> 8,0);
        v84[0] = (unsigned char)*(unsigned long *)&(*a5)[8];
        v236 = (char)((unsigned long)v142 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v142 >> 8,0);
        v84[8] = (unsigned char)v142;
        v191 = 4;
        v142 = *(unsigned long *)&a5[1][8];
        v240 = (unsigned long)v142 >> 0x38;
        v239 = (char)((unsigned long)v142 >> 0x30);
        v238 = (unsigned long)v142 >> 0x28;
        v237 = (char)((unsigned long)v142 >> 0x20);
        v130 = (unsigned int)v142;
        v173 = v175;
        v175 = v178;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 9:
      if (*(long *)a5[3] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)&a5[2][8] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v142 = *(unsigned long *)a5[4];
        v263 = v350;
        v264 = v351;
        v123 = v352;
        v268 = v355;
        v98 = v347;
        v131 = v348;
        v100 = (void *)v349;
        v101 = (char (*)[16])v338;
        v150 = *(unsigned long *)&a5[1][8];
        v111 = v339;
        v206 = *(unsigned long *)a5[1];
        v191 = 10;
        v84._1_7_ = SUB87((unsigned long)*(unsigned long *)&(*a5)[8] >> 8,0);
        v84[0] = (unsigned char)*(unsigned long *)&(*a5)[8];
        v236 = (char)((unsigned long)v206 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v206 >> 8,0);
        v84[8] = (unsigned char)v206;
        v240 = (unsigned long)v150 >> 0x38;
        v239 = (char)((unsigned long)v150 >> 0x30);
        v238 = (unsigned long)v150 >> 0x28;
        v237 = (char)((unsigned long)v150 >> 0x20);
        v130 = (unsigned int)v150;
        v241 = (unsigned long)*(unsigned long *)a5[2] >> 0x20;
        v122 = (unsigned int)*(unsigned long *)a5[2];
        v113._0_7_ = SUB87((unsigned long)*(unsigned long *)&a5[3][8] >> 8,0);
        v116 = (unsigned char)*(unsigned long *)&a5[3][8];
        v128 = (char)((unsigned long)v142 >> 0x38);
        v242 = (undefined6)((unsigned long)v142 >> 8);
        v110 = (unsigned char)v142;
        v243 = SUB164(*(unsigned __int128 *)v334,4);
        v127 = SUB164(*(unsigned __int128 *)v334,0);
        v173 = v175;
        v175 = NULL;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 10:
      if (*(long *)&(*a5)[9] == *(long *)&(*(char (*)[16])*(char (**)[16])a2)[8] && *(long *)&(*a5)[1] == *(long *)*(char (*)[16])*(char (**)[16])a2) {
        v198 = NULL;
        *(unsigned long *)v333 = *(unsigned long *)&a5[4][8];
        *(unsigned long *)&v333[8] = *(unsigned long *)&a5[1][8];
        v150 = *(unsigned long *)a5[2];
        v142 = *(unsigned long *)&a5[2][8];
        *(unsigned long *)v334 = *(unsigned long *)a5[3];
        *(unsigned __int128 *)v95 = a5[2];
        v263 = v350;
        v264 = v351;
        v123 = v352;
        v268 = v355;
        v98 = v347;
        v131 = v348;
        v100 = (void *)v349;
        v101 = (char (*)[16])v338;
        v206 = *(unsigned long *)a5[4];
        v111 = v339;
        v84._1_7_ = SUB87((unsigned long)*(unsigned long *)&a5[3][8] >> 8,0);
        v84[0] = (unsigned char)*(unsigned long *)&a5[3][8];
        v236 = (char)((unsigned long)v206 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v206 >> 8,0);
        v84[8] = (unsigned char)v206;
        v240 = (unsigned long)*(unsigned long *)v333 >> 0x38;
        v239 = (char)((unsigned long)*(unsigned long *)v333 >> 0x30);
        v238 = (unsigned long)*(unsigned long *)v333 >> 0x28;
        v237 = (char)((unsigned long)*(unsigned long *)v333 >> 0x20);
        v130 = (unsigned int)*(unsigned long *)v333;
        v241 = (unsigned long)*(unsigned long *)&v333[8] >> 0x20;
        v122 = (unsigned int)*(unsigned long *)&v333[8];
        v191 = 6;
        v113._0_7_ = SUB87((unsigned long)v150 >> 8,0);
        v116 = (unsigned char)v150;
        v128 = (char)((unsigned long)v142 >> 0x38);
        v242 = (undefined6)((unsigned long)v142 >> 8);
        v110 = (unsigned char)v142;
        v243 = (unsigned int)((unsigned long)*(unsigned long *)v334 >> 0x20);
        v127 = (unsigned int)*(unsigned long *)v334;
        v173 = v175;
        v175 = v178;
        v178 = (char (*)[16])0x1;
        goto label_1055c6dec;
      }
      break;
    case 0xb:
      goto label_1055c7638;
    case 0xc:
      v231 = 1;
      v232 = 1;
      v233 = 1;
      v226 = *a6;
      v227 = a6[1];
      v228 = a6[2];
      *(unsigned __int128 *)v229 = *a4;
      *(unsigned __int128 *)v230 = a4[1];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x508,8);
      if (v143) {
        *(unsigned long *)*v143 = v226;
        *(unsigned long *)&(*v143)[8] = v227;
        *(unsigned long *)v143[1] = v228;
        *(unsigned long *)&v143[1][8] = *(unsigned long *)v229;
        *(unsigned long *)v143[2] = *(unsigned long *)&v229[8];
        *(unsigned long *)&v143[2][8] = *(unsigned long *)v230;
        v142 = *(unsigned long *)&(*a3)[8];
        *(unsigned long *)v143[4] = *(unsigned long *)*a3;
        *(unsigned long *)&v143[4][8] = v142;
        *(unsigned long *)v143[5] = CONCAT44(v364,v82);
        *(unsigned long *)&v143[5][8] = v365;
        *(unsigned long *)v143[3] = *(unsigned long *)&v230[8];
        *(char (*)[8])&v143[3][8] = *(char (**)[16])a2;
        *(char **)v143[6] = v366;
        *(unsigned long *)&v143[6][8] = v367;
        *(unsigned long *)v143[7] = v368;
        v143[7][8] = 0;
        return v143;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x508); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xd:
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v115,*(char (**)[16])a2,&v114);
      v392 = 1;
      v252 = 0xff;
      v114 = 0xffffffffffffff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v115,&v114);
      *(unsigned long *)*a5 = 0xfffffffffffffffe;
      *(char (**)[16])&(*a5)[8] = v143;
      return v143;
    case 0xe:
      v252 = (char)((unsigned long)v203 >> 0x38);
      v114 = SUB87(v203,0);
      v254 = SUB85((unsigned long)v202 >> 8,0);
      if (*(long *)*(char (*)[16])*(char (**)[16])a2) {
        v143 = *(char (**)[16])&(*(char (*)[16])*(char (**)[16])a2)[8];
        *(long *)*v154 = *(long *)*(char (*)[16])*(char (**)[16])a2;
        *(char (**)[16])&(*v154)[8] = v143;
        return v143;
      }
      v142 = *(unsigned long *)&(*(char (*)[16])*(char (**)[16])a2)[8];
      v20 = (char (*)[16])0x1f;
      *(unsigned long *)v81 = 0x1091176ac;
      v113._0_7_ = SUB87((unsigned long)v81 >> 8,0);
      v116 = (unsigned char)v81;
      v128 = 0;
      v242 = 0x1056540;
      v110 = 0x1c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,0x109414ee7,&v116);
      v241 = (unsigned long)v142 >> 0x20;
      v122 = (unsigned int)v142;
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      *(unsigned long *)*v154 = 0;
      *(char (**)[16])&(*v154)[8] = v143;
      return v143;
    case 0xf:
      *(char (**)[16])*a5 = v154;
      *(char (*)[8])&(*a5)[8] = *(char (**)[16])a2;
      return (char (*)[16])*(char (**)[16])a2;
    case 0x10:
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v154,*(char (**)[16])a2,a3);
      __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(&v123,1);
      v153 = dat_55;
      if ((char)v123 != '\xff') { // branch-flip
        dat_b2 = dat_52;
        memcpy(&v30,&dat_b1,0x10);
        *(unsigned int *)&v124 = CONCAT13(((char *)&v123)[3],(undefined3)v124);
        dat_ba = dat_5a;
        dat_b9 = dat_59;
        v124 = CONCAT71(SUB87(v124,1),(char)v123);
        dat_b1 = SUB164(*(unsigned __int128 *)v30,0);
        dat_b5 = dat_55;
        v190 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v124);
      }
      else if (dat_55) { // branch-flip
        v139 = v162 != 0;
        if (v139) {
          v18[7] = v248;
          memcpy(&v18,&v121,7);
          memcpy(&v18[8],&v249,7);
          v18[0xf] = v250;
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v114,&v124,0);
        }
        v145 = &v107;
        __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v107,1,(long)&v103 + 7);
        v168 = dat_91;
        v142 = CONCAT17(dat_98,CONCAT43(dat_94,CONCAT21(dat_92,dat_91)));
        if ((char)v390 != '\x02') { // branch-flip
          *(unsigned long *)&v11[7] = dat_a1;
          v11._0_7_ = CONCAT16(dat_a0,dat_9a);
          v11[0xf] = dat_a9;
          dat_d = SUB164(*(unsigned __int128 *)v11,0xc);
          dat_9 = (int)((unsigned long)dat_a1 >> 8);
          dat_2 = CONCAT16((char)dat_a1,(undefined6)(CONCAT16(dat_a0,dat_9a) >> 8));
          dat_1 = (unsigned char)dat_9a;
          dat_12 = (undefined6)((undefined7)dat_aa >> 8);
          dat_11 = (char)dat_aa;
          dat_10 = dat_a9;
          dat_d = CONCAT13(dat_a9,(undefined3)((unsigned long)dat_a1 >> 0x28));
          if (v153 == 1) {
            v190 = (char (*)[16])__RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0CselsIFnXOfRf_12delta_remote();
            goto label_1055e300c;
          }
          if (v162) {
            v19[7] = v248;
            memcpy(&v19,&v121,7);
            memcpy(&v19[8],&v249,7);
            v19[0xf] = v250;
            v143 = (char (*)[16])0x1;
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v102,&v124,1);
          }
          v152 = (unsigned char)v143;
          v143 = (char (*)[16])__RINvXsv_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB6_7InodeIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v123,1,&v125);
          v168 = dat_51;
          v150 = CONCAT44(dat_55,CONCAT13(dat_54,CONCAT21(dat_52,dat_51)));
          if ((char)v265 != '\x02') {
            dat_32 = (undefined7)(CONCAT17(dat_61,dat_5a) >> 8);
            dat_31 = (char)dat_5a;
            dat_3a = (undefined6)((undefined7)dat_62 >> 8);
            dat_39 = (char)dat_62;
            dat_4a = (undefined6)((unsigned long)dat_71 >> 0x10);
            dat_49 = (char)((unsigned long)dat_71 >> 8);
            dat_48 = (char)dat_71;
            dat_42 = (undefined6)((undefined7)dat_6a >> 8);
            dat_41 = (char)dat_6a;
            dat_40 = dat_69;
            if (3 <= v153) {
              v162 = v153 - 2;
              do {
                v190 = (char (*)[16])__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(1);
                if (v190) goto label_1055e300c;
                v162 -= 1;
                v143 = NULL;
              } while (v162);
            }
            v239 = (char)((undefined6)dat_42 >> 0x28);
            v238 = (unsigned char)((undefined6)dat_42 >> 0x20);
            v237 = (char)((undefined6)dat_42 >> 0x18);
            v130 = (unsigned int)(CONCAT62(dat_42,CONCAT11(dat_41,dat_40)) >> 8);
            v241._0_3_ = (undefined3)((undefined6)dat_4a >> 0x18);
            v122 = (unsigned int)(CONCAT62(dat_4a,CONCAT11(dat_49,dat_48)) >> 8);
            v242 = (undefined6)(CONCAT44(dat_d,dat_9) >> 8);
            v110 = (unsigned char)dat_9;
            *(unsigned long *)&(*a5)[9] = CONCAT71(dat_2,dat_1);
            *(unsigned long *)&a5[1][1] = CONCAT17(dat_10,CONCAT61(v242,v110));
            *(unsigned long *)&a5[1][8] = CONCAT62(dat_12,CONCAT11(dat_11,dat_10));
            *(unsigned long *)a5[2] = v150;
            a5[2][8] = (char)v265;
            *(unsigned long *)&a5[2][9] = CONCAT71(dat_32,dat_31);
            *(unsigned long *)&a5[3][1] = CONCAT17(dat_40,CONCAT61(dat_3a,dat_39));
            *(unsigned long *)&a5[3][8] = CONCAT17(v239,CONCAT16(v238,CONCAT15(v237,CONCAT41(v130,dat_40))));
            *(unsigned long *)a5[4] = CONCAT35((undefined3)v241,CONCAT41(v122,dat_48));
            *(unsigned long *)*a5 = v142;
            (*a5)[8] = (char)v390;
            return v143;
          }
          dat_82 = 0x1091176;
          dat_81 = 0x94;
          dat_89 = 0x18;
          dat_b1 = &v126;
          dat_b9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v107,0x109414e3b,&v124);
          dat_aa = (undefined7)((unsigned long)v150 >> 8);
          dat_a9 = v168;
          v145 = &v107;
        }
        else {
          dat_82 = 0x1091178;
          dat_81 = 0x10;
          dat_89 = 0x1c;
          dat_b1 = &v126;
          dat_b9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v123,0x109413bc2,&v124);
          dat_6a = (undefined7)((unsigned long)v142 >> 8);
          dat_69 = v168;
          dat_b1 = (char **)0xffffffffffffffff;
          v142 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v123,&v124);
          dat_98 = 0;
          dat_94 = 0x109;
          dat_92 = 0x1176;
          dat_91 = 0x94;
          dat_a0 = '\0';
          dat_9a = 0;
          dat_99 = 0x18;
          dat_b9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v123,0x109414e73,&v124);
          dat_6a = (undefined7)((unsigned long)v142 >> 8);
          dat_69 = (char)v142;
          v145 = (char **)&v123;
        }
        dat_b1 = (char **)0xffffffffffffffff;
        v190 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v145,&v124);
      }
      else {
        v190 = (char (*)[16])__RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0CselsIFnXOfRf_12delta_remote();
      }
label_1055e300c:
      dat_98 = 0;
      dat_94 = 0x109;
      dat_92 = 0x1176;
      dat_91 = 0xb;
      dat_a0 = '\0';
      dat_9a = 0;
      dat_99 = 0x1a;
      dat_b9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
      dat_b1 = &v107;
      *(char (**)[16])a2 = 0x109414000;
label_1055e2c94:
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v123,&(*(char (*)[16])((long)*(char (**)[16])a2 + 0xd00))[0xd],&v124);
      dat_6a = (undefined7)((unsigned long)v190 >> 8);
      dat_69 = SUB81(v190,0);
      dat_b1 = (char **)0xffffffffffffffff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v123,&v124);
      *(char (**)[16])*a5 = v143;
      (*a5)[8] = '\xff';
      return v143;
    case 0x11:
label_1055c6960:
      v162 = (int)v164;
      v142 = *(unsigned long *)a5[0xb];
      v207 = *(unsigned long *)&a5[0xb][8];
      v190 = *(char (**)[16])a5[0xc];
      v166 = *(char (**)[16])&a5[0xc][8];
      v203 = *(char **)a5[0xd];
      v194 = *(char (**)[16])&a5[0xd][8];
      v213 = *(char **)a5[0xe];
      v218 = *(char **)&a5[0xe][8];
      v192 = *(char **)a5[7];
      v208 = *(unsigned long *)&a5[7][8];
      v214 = *(char **)a5[8];
      v219 = *(unsigned long *)&a5[8][8];
      v146 = *(long *)a5[9];
      v209 = *(unsigned long *)&a5[9][8];
      v215 = *(unsigned long *)a5[10];
      v220 = *(unsigned long *)&a5[10][8];
      v150 = *(unsigned long *)a5[3];
      v210 = *(unsigned long *)&a5[3][8];
      v216 = *(unsigned long *)a5[4];
      v221 = *(unsigned long *)&a5[4][8];
      v206 = *(unsigned long *)a5[5];
      v211 = *(unsigned long *)&a5[5][8];
      v217 = *(char **)a5[6];
      v151 = *(void **)&a5[6][8];
      v143 = *(char (**)[16])a5[1];
      v212 = *(unsigned long *)&a5[1][8];
      v204 = *(unsigned long *)a5[2];
      v222 = *(unsigned long *)&a5[2][8];
      v279 = (unsigned long)v204 >> 0x30;
      v278 = (unsigned long)v204 >> 0x28;
      v277 = (unsigned long)v204 >> 0x20;
      v276 = (unsigned int)v204;
      v152 = (unsigned long)((long)v164 * 0x517cc1b727220a95) >> 0x39;
      v149 = *(long *)*a4;
      v191 = ((unsigned long *)*a4)[1];
      v179 = (long)v164 * 0x517cc1b727220a95 & v191;
      *(unsigned long *)v223 = *(unsigned long *)(v149 + v179);
      *(unsigned long *)&v223[8] = 0;
      v199 = CONCAT17(-((unsigned char)(*(unsigned long *)v223 >> 0x38) == v152),CONCAT16(-((unsigned char)(*(unsigned long *)v223 >> 0x30) == v152),CONCAT15(-((unsigned char)(*(unsigned long *)v223 >> 0x28) == v152),CONCAT14(-((unsigned char)(*(unsigned long *)v223 >> 0x20) == v152),CONCAT13(-((unsigned char)(*(unsigned long *)v223 >> 0x18) == v152),CONCAT12(-((unsigned char)(*(unsigned long *)v223 >> 0x10) == v152),CONCAT11(-((unsigned char)(*(unsigned long *)v223 >> 8) == v152),-((unsigned char)*(unsigned long *)v223 == v152)))))))) & 0x8080808080808080;
label_1055c69d8:
      if (!v199) {
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v224,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v224,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v224,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v224,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v224,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v224,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v224,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v224,0) == '\xff')))))))),1) & 1)) {
          v154 = (char (*)[16])&(*v154)[8];
          v179 = (unsigned long)&(*v154)[v179] & v191;
          *(unsigned long *)v224 = *(unsigned long *)(v149 + v179);
          *(unsigned long *)&v224[8] = 0;
          v199 = CONCAT17(-((unsigned char)(*(unsigned long *)v224 >> 0x38) == v152),CONCAT16(-((unsigned char)(*(unsigned long *)v224 >> 0x30) == v152),CONCAT15(-((unsigned char)(*(unsigned long *)v224 >> 0x28) == v152),CONCAT14(-((unsigned char)(*(unsigned long *)v224 >> 0x20) == v152),CONCAT13(-((unsigned char)(*(unsigned long *)v224 >> 0x18) == v152),CONCAT12(-((unsigned char)(*(unsigned long *)v224 >> 0x10) == v152),CONCAT11(-((unsigned char)(*(unsigned long *)v224 >> 8) == v152),-((unsigned char)*(unsigned long *)v224 == v152)))))))) & 0x8080808080808080;
          goto label_1055c69d8;
        }
        goto label_1055c72b4;
      }
      v184 = (v199 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v199 >> 7 & 0xff00ff00ff00ff) << 8;
      v184 = (v184 & 0xffff0000ffff0000) >> 0x10 | (v184 & 0xffff0000ffff) << 0x10;
      v184 = v179 + ((unsigned long)LZCOUNT(v184 >> 0x20 | v184 << 0x20) >> 3) & v191;
      v176 = v149 + v184 * -0x180;
      if (v162 != *(int *)(v176 + -0x180)) {
        v199 = v199 - 1 & v199;
        goto label_1055c69d8;
      }
      v155 = ((long)(v184 * 0x180) >> 7) * -0x5555555555555555;
      v141 = (unsigned long *)(v149 + (v155 - 8U & v191));
      v204 = *v141;
      v205 = *(unsigned long *)(v149 + v155);
      v199 = CONCAT17(-((char)((unsigned long)v205 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v205 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v205 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v205 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v205 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v205 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v205 >> 8) == '\xff'),-((char)v205 == '\xff'))))))));
      v199 = (v199 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v199 & 0x5555555555555555) << 1;
      v199 = (v199 & 0xcccccccccccccccc) >> 2 | (v199 & 0x3333333333333333) << 2;
      v199 = (v199 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v199 & 0xf0f0f0f0f0f0f0f) << 4;
      v199 = (v199 & 0xff00ff00ff00ff00) >> 8 | (v199 & 0xff00ff00ff00ff) << 8;
      v199 = (v199 & 0xffff0000ffff0000) >> 0x10 | (v199 & 0xffff0000ffff) << 0x10;
      if (8 <= ((unsigned long)LZCOUNT(v199 >> 0x20 | v199 << 0x20) >> 3) + ((unsigned long)LZCOUNT(CONCAT17(-((char)((unsigned long)v204 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v204 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v204 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v204 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v204 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v204 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v204 >> 8) == '\xff'),-((char)v204 == '\xff'))))))))) >> 3)) // branch-flip
        v167 = 0x80;
      else {
        *(long *)a4[1] = *(long *)a4[1] + 1;
        v167 = 0xff;
      }
      *(char *)(v149 + v155) = v167;
      *(char *)&v141[1] = v167;
      *(long *)&a4[1][8] = *(long *)&a4[1][8] + -1;
      v2 = *(int *)(v176 + -0x168);
      if (v2 != -1) {
        v204 = *(unsigned long *)(v176 + -0x170);
        memcpy(v85,(void *)(v176 + -0x164),0x164);
        *(unsigned int *)&v83[8] = v2;
        *(unsigned long *)v83 = v204;
        memcpy((void *)((unsigned long)v83 | 0xc),v85,0x164);
        v225 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(v83);
        v147 = SUB124(v225,8);
        v199 = SUB128(v225,0);
        if (5 <= v199) { // branch-flip
          if (3 <= dat_109a3e0f8) {
            *(unsigned __int128 *)v30 = *(char (*)[16])*(char (**)[16])a2;
            v368 = 0x1098c4da8;
            v142 = 3;
label_1055c7490:
            *(unsigned long *)&v375[8] = (unsigned long)__RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
            *(unsigned long *)v375 = (unsigned long)&v91;
            *(unsigned long *)&v374[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
            *(unsigned long *)v374 = (unsigned long)v90;
            *(unsigned long *)&v373[8] = (unsigned long)__RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
            *(unsigned long *)v373 = (unsigned long)&v89;
            *(unsigned long *)&v86[8] = (unsigned long)__RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            *(unsigned long *)v86 = (unsigned long)v88;
            v367 = 0x14;
            v366 = "delta_remote::remotecheckpoint bundle ended before its declared payload sizeAuthorizationContent-Typeapplication/octet-streamserver could not provide replication-pack downloadsserver replication-pack download plan exceeded its response limitserver returned an unknown fetch-deltas errorserver returned an unknown fetch-deltas responsereplication pack repeated a batch retained from another canonical packfetch-deltas response did not supply an ordered nonempty request prefixContent-Lengthcheckpoint bundle payload size overflowed u64The server could not provide a required history checkpoint";
            v365 = 0x14;
            v364 = 1;
            v82 = 0x911519f;
            __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECselsIFnXOfRf_12delta_remote(0x1094138c3,v86,v142,&v82,0);
          }
        }
        else if (4 <= dat_109a3e0f8) {
          *(unsigned __int128 *)v30 = *(char (*)[16])*(char (**)[16])a2;
          v368 = 0x1098c4d90;
          v142 = 4;
          goto label_1055c7490;
        }
        v386 = v296;
        v387 = v297;
        v104 = v298;
        v388 = v299;
        v126 = v120;
        v389 = v300;
        v107 = v301;
        v390 = v302;
        v380 = v288;
        v381 = v289;
        v382 = v290;
        v383 = v291;
        v384 = v292;
        v385 = v293;
        *(unsigned long *)v14 = v294;
        *(unsigned long *)&v14[8] = v295;
        *(unsigned long *)&v374[8] = v282;
        *(unsigned long *)v374 = v281;
        *(unsigned long *)&v375[8] = v284;
        *(unsigned long *)v375 = v283;
        v376 = v285;
        v377 = v286;
        v378 = v119;
        v379 = v287;
        *(unsigned long *)&v26[8] = v275;
        *(unsigned long *)v26 = (unsigned long)v92;
        v27[4] = v277;
        *(unsigned int *)v27 = v276;
        v27[5] = v278;
        *(unsigned short *)&v27[6] = v279;
        *(unsigned long *)&v27[8] = v280;
        __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyNtNtCselsIFnXOfRf_12delta_remote6remote11RemoteErrorEE4sendB2u_(&v82,v362,v86);
        v149 = CONCAT44(v364,v82);
        if (v149 != -2) {
          if (v149 != -1) { // branch-flip
            if (v149 != 0x1b) { // branch-flip
label_1055c75f0:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyECselsIFnXOfRf_12delta_remote(&v82);
            }
            else {
              *(unsigned long *)&v28[8] = (unsigned long)v366;
              *(unsigned long *)v28 = v365;
              v369 = v367;
              if (2 <= dat_109a3e0f8) {
                *(unsigned __int128 *)v30 = *(char (*)[16])*(char (**)[16])a2;
                *(unsigned long *)&v86[8] = (unsigned long)__RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                *(unsigned long *)v86 = (unsigned long)v93;
                *(unsigned long *)&v373[8] = (unsigned long)__RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
                *(unsigned long *)v373 = (unsigned long)&v89;
                *(unsigned long *)&v374[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
                *(unsigned long *)v374 = (unsigned long)v90;
                *(unsigned long *)&v375[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                *(unsigned long *)v375 = (unsigned long)v94;
                *(unsigned long *)&v88[8] = 0x14;
                *(unsigned long *)v88 = 0x10911519f;
                v370 = "delta_remote::remotecheckpoint bundle ended before its declared payload sizeAuthorizationContent-Typeapplication/octet-streamserver could not provide replication-pack downloadsserver replication-pack download plan exceeded its response limitserver returned an unknown fetch-deltas errorserver returned an unknown fetch-deltas responsereplication pack repeated a batch retained from another canonical packfetch-deltas response did not supply an ordered nonempty request prefixContent-Lengthcheckpoint bundle payload size overflowed u64The server could not provide a required history checkpoint";
                v371 = 0x14;
                v372 = 0x1098c4dc0;
                __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECselsIFnXOfRf_12delta_remote(0x109413907,v86,2,v88,0);
              }
              if (*(unsigned long *)v94)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v94[8],*(unsigned long *)v94,1);
              v149 = CONCAT44(v364,v82);
              if (v149 != 0x1b) {
                if (v149 == -1) goto label_1055c75fc;
                if (v149 != -2) goto label_1055c75f0;
              }
            }
          }
          else {
label_1055c75fc:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyNtNtCselsIFnXOfRf_12delta_remote6remote11RemoteErrorEEB1S_(&v82);
          }
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshvfOvuTnwyl_21delta_remote_protocol11RequestBodyECselsIFnXOfRf_12delta_remote(v95);
        goto label_1055c7610;
      }
label_1055c72b4:
      if (2 <= dat_109a3e0f8) {
        *(unsigned __int128 *)v30 = *(char (*)[16])*(char (**)[16])a2;
        *(unsigned long *)&v85[8] = (unsigned long)__RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        *(unsigned long *)v85 = (unsigned long)v86;
        *(unsigned long *)&v303[8] = (unsigned long)__RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        *(unsigned long *)v303 = (unsigned long)&v89;
        *(unsigned long *)&v83[8] = (char (*)[16])0x14;
        *(unsigned long *)v83 = 0x10911519f;
        *(unsigned long *)&v333[8] = 0x14;
        *(unsigned long *)v333 = 0x10911519f;
        *(unsigned long *)v95 = 0x1098c4dd8;
        __RINvNtCsclKHzy5pq0g_3log13___private_api8log_implNtB2_12GlobalLoggerECselsIFnXOfRf_12delta_remote(0x10941394b,v85,2,v83,0);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshvfOvuTnwyl_21delta_remote_protocol12ResponseBodyECselsIFnXOfRf_12delta_remote(&v92);
label_1055c7610:
      v173 = (char (*)[16])0x1;
      v175 = (char (*)[16])0x1;
      v178 = (char (*)[16])0x1;
      v199 = 1;
      v198 = (char (*)[16])0x1;
      v192 = (char *)0x1;
      v196 = (char (*)[16])0x1;
      v201 = (char (*)[16])0x1;
      v194 = (char (*)[16])0x1;
label_1055c7634:
      v190 = (char (*)[16])0x1;
      goto label_1055c7638;
    case 0x13:
    case 0x14:
    case 0x15:
    case 0x16:
      if (v292 != -1) { // branch-flip
        v84[1] = 0;
        v84[2] = 0;
        v84[3] = 0;
        v84[4] = 0;
        v84[5] = 0;
        v84[6] = 0;
        v84[7] = 0;
        v84[0] = 1;
        v248 = (char)((unsigned long)v292 >> 0x38);
        v121 = (undefined7)v292;
        v250 = (unsigned long)v293 >> 0x38;
        v249._0_7_ = SUB87(v293,0);
        v129 = SUB81(v294,7);
        v251 = (undefined7)v294;
        v181 = SUB84(v182,0);
        v186 = SUB84(v187,0);
        if (v101) { // branch-flip
          v142 = CONCAT71(v71,v70);
          v150 = CONCAT17(v54,v57);
          v206 = CONCAT17(v59,CONCAT16(v58,CONCAT51(v34,v46)));
          v319 = v50;
          v207 = CONCAT44(v43,CONCAT13(v76,CONCAT21(v75,v74)));
          v313 = v98;
          v314 = (unsigned int)v131;
          v151 = (void *)CONCAT17(v73,CONCAT61(v47,v72));
          v177 = (void *)CONCAT17(v69,CONCAT61(v38,v63));
          v185 = (void *)CONCAT17(v68,CONCAT16(v52,CONCAT15(v48,CONCAT14(v40,CONCAT13(v39,CONCAT21(v62,v56))))));
          v186 = v51;
          v181 = ((unsigned int *)&v131)[1];
        }
        else {
          v149 = dat_1099fcbc0 + 1;
          if (((dat_1099fcbc0 < 0) || (v146 = dat_1099fcbc0 + 2, v149 < 0)) || ((v149 = dat_1099fcbc0 + 3, v146 < 0 || ((v146 = dat_1099fcbc0 + 4, v149 < 0 || (dat_1099fcbc0 = dat_1099fcbc0 + 5, v146 < 0)))))) {
            v143 = (char (*)[16])(*(void *)SoftwareBreakpoint(1,0x1056071d0))(); // jump-as-call
            return v143;
          }
          v263 = NULL;
          v142 = 0;
          v111 = NULL;
          v318 = 0;
          v317 = 0;
          v319 = 0;
          v100 = STATIC_INNER_SLICE;
          v313 = NULL;
          v312 = 0;
          v314 = 0;
          v151 = v100;
          v177 = v100;
          v101 = (char (*)[16])v100;
          v185 = v100;
        }
        *(unsigned int *)a5[10] = v65;
        v17 = CONCAT43(v41,CONCAT21(v33,v393));
        v143 = (char (*)[16])(CONCAT17(v168,v17) | CONCAT44(v243,v127) << 0x20);
        ((char *)&v266)[3] = SUB41(v65,3);
        *(unsigned int *)&a5[10][3] = CONCAT31(v35,((char *)&v266)[3]);
        *(unsigned int *)&a5[0xb][4] = v78;
        ((char *)&v270)[3] = SUB41(v78,3);
        *(unsigned int *)&a5[0xb][7] = CONCAT31(v79,((char *)&v270)[3]);
        *(unsigned long *)*a5 = 1;
        *(unsigned long *)&(*a5)[8] = 1;
        *(unsigned long *)a5[1] = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
        *(long *)&a5[1][8] = v292;
        *(unsigned long *)a5[2] = v293;
        *(unsigned long *)&a5[2][8] = v294;
        *(char (**)[16])a5[3] = v101;
        *(char **)&a5[3][8] = v111;
        *(void **)a5[4] = v185;
        *(unsigned long *)&a5[4][8] = v317;
        *(unsigned long *)a5[5] = v318;
        *(unsigned int *)&a5[5][8] = v319;
        *(unsigned int *)&a5[5][0xc] = v186;
        *(void **)a5[6] = v177;
        *(unsigned long *)&a5[6][8] = v142;
        *(void **)a5[7] = v151;
        *(unsigned long *)&a5[7][8] = v312;
        *(char (**)[16])a5[8] = v313;
        *(unsigned int *)&a5[8][8] = v314;
        *(unsigned int *)&a5[8][0xc] = v181;
        *(void **)a5[9] = v100;
        *(char (**)[16])&a5[9][8] = v263;
        *(unsigned long *)&a5[10][7] = CONCAT44(v153,v147);
        *(int *)&a5[10][0xf] = (int)v17;
        a5[0xb][3] = (char)((unsigned long)v143 >> 0x20);
        *(unsigned long *)&a5[0xb][0xb] = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
        *(int *)&a5[0xc][3] = (int)CONCAT71(v113._0_7_,v116);
        a5[0xc][7] = SUB71(v113._0_7_,3) | v110;
      }
      else {
        *(unsigned long *)*a5 = 0xffffffffffffffff;
        *(unsigned long *)&(*a5)[8] = v293;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git17GitCommitMetadataEECselsIFnXOfRf_12delta_remote(&v101);
        v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(1,0x14,1);
      }
      return v143;
    case 0x17:
      goto label_1055ded4c;
    case 0x18:
      goto label_1055e1958;
    case 0x19:
    case 0x4f:
    case 0x59:
    case 0xd0:
    case 0xed:
      goto label_1055df948;
    case 0x1a:
    case 0x31:
      __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(v154,*(char (**)[16])a2);
      v152 = dat_1;
      if ((char)v103 == '\xff') {
        v153 = CONCAT13(((char *)&v103)[7],CONCAT12(((char *)&v103)[6],CONCAT11(((char *)&v103)[5],((char *)&v103)[4])));
        v196 = (char (*)[16])(unsigned long)v153;
        v240 = '\xff';
        v239 = 0xff;
        v238 = 0xff;
        v237 = 0xff;
        v130 = 0xffffffff;
        if (!v153) {
          v143 = (char (*)[16])__RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0CselsIFnXOfRf_12delta_remote();
          *(unsigned long *)*a5 = 0xffffffffffffffff;
          *(char (**)[16])&(*a5)[8] = v143;
          return v143;
        }
        v199 = (unsigned long)dat_1;
        v139 = dat_1 == 1;
        if (v139) {
          *(unsigned int *)&v6[7] = dat_9;
          memcpy(&v6,&dat_2,7);
          *(unsigned int *)&v6[0xb] = dat_d;
          v6[0xf] = dat_11;
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v127,v97,0);
        }
        __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,1,&v128);
        memcpy(&v30,&v97,0x10);
        v143 = (char (*)[16])(unsigned long)(unsigned char)v115;
        v195 = *(unsigned long *)v97;
        if ((unsigned char)v115 != 2) {
          v17 = (undefined7)((unsigned long)dat_89 >> 8);
          v168 = (char)dat_89;
          v121 = dat_82;
          v251 = (undefined7)((unsigned long)v391 >> 8);
          v250 = v391;
          if (v153 == 1) {
label_1055e38d8:
            v142 = __RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0CselsIFnXOfRf_12delta_remote();
            *(unsigned long *)*a5 = 0xffffffffffffffff;
            *(unsigned long *)&(*a5)[8] = v142;
            return (char (*)[16])__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEEECselsIFnXOfRf_12delta_remote(&v130);
          }
          v164 = (char (*)[16])__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(1);
          if (!v164) {
            if (v153 <= 2) goto label_1055e38d8;
            v139 = v152 != 0;
            if (v139) {
              *(unsigned int *)&v7[7] = dat_9;
              memcpy(&v7,&dat_2,7);
              *(unsigned int *)&v7[0xb] = dat_d;
              v7[0xf] = dat_11;
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v101,v97,2);
            }
            v154 = (char (*)[16])&v103;
            a3 = (char (*)[16])&v129;
            goto label_1055e3938;
          }
          goto label_1055e38d0;
        }
        v126 = (char *)0x109117967;
        v389 = (char (*)[16])0x23;
        v145 = &v126;
        v115 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v103,0x10941440c,v97);
        v255 = SUB164(*(unsigned __int128 *)v30,4);
        v112 = SUB164(*(unsigned __int128 *)v30,0);
        v145 = (char **)&v103;
        goto label_1055e3b44;
      }
      dat_7a = *(unsigned short *)((char *)&v103 + 1);
      v97[3] = ((char *)&v103)[3];
      memcpy(&v30,&v97,0x10);
      v97[5] = ((char *)&v103)[5];
      v97[4] = ((char *)&v103)[4];
      v97[6] = ((char *)&v103)[6];
      v97[7] = ((char *)&v103)[7];
      v147 = *(unsigned int *)&v97[4];
      ((char *)&v115)[7] = v252;
      memcpy(&v115,&v114,7);
      v142 = (unsigned long)v115;
      v97._1_15_ = SUB1615(*(unsigned __int128 *)v30,1);
      v97[0] = (char)v103;
      *(unsigned long *)v97 = (char[8])CONCAT44(v147,*(unsigned int *)v97);
      *(unsigned __int128 *)v97 = CONCAT88(v142,*(unsigned long *)v97);
      v164 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v97);
      goto label_1055e38d0;
    case 0x1b:
      while( true ) {
        while( true ) {
          if ((char (*)[16])0x2 <= v154)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v194,(long)v154 << 5,8);
          v194 = &v194[5];
          v192 = &v192[-1];
          if (!v192) {
            v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5,0x50,8); // return-dupe, tail-call
            return v143;
          }
label_1055ce960:
          v154 = *(char (**)[16])&v194[-1][8];
          if (v154 <= (char (*)[16])0x1) break;
label_1055ce97c:
          *(char (**)[16])a2 = *(char (*)[8])&v194[-3][8];
label_1055ce980:
          a3 = (char (*)[16])((long)v154 << 5);
label_1055ce984:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(char (**)[16])a2,a3,8);
          v154 = *(char (**)[16])v194[2];
        }
label_1055ce96c:
        v154 = *(char (**)[16])v194[2];
      }
    default:
      goto label_1055dfd7c;
    case 0x1d:
    case 0x5d:
    case 0x91:
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,*(char (**)[16])a2,&v116);
      v154 = (char (*)[16])0xffffffffffffffff;
      goto label_1055df948;
    case 0x1e:
    case 0x29:
    case 0x36:
    case 0x85:
    case 0xb6:
    case 0xdd:
    case 0xf2:
      goto label_1055e2c94;
    case 0x1f:
    case 0xde:
      goto label_1055e3548;
    case 0x20:
    case 0x47:
    case 0xdf:
      goto label_1055e2574;
    case 0x21:
    case 0xe0:
      if (v137) {
        dat_1 = v37;
        dat_2 = v17;
        return (char (*)[16])*(char (**)[16])a2;
      }
      v138 = (char (*)[16])0x2 <= v143;
      goto label_1055e357c;
    case 0x22:
    case 0x53:
      goto label_1055ce948;
    case 0x23:
      v389 = (char (*)[16])0x1;
      v154 = (char (*)[16])0xffffffffffffffff;
      goto label_1055e2544;
    case 0x24:
      goto label_1055e4d44;
    case 0x25:
      goto label_1055e24d0;
    case 0x26:
    case 0x49:
      goto label_1055ce984;
    case 0x27:
      __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(1,&v113[5]);
      v149 = CONCAT17(v250,v249._0_7_);
      if (v149 != -1) { // branch-flip
        v143 = (char (*)[16])__RNCINvXs4q_CshvfOvuTnwyl_21delta_remote_protocolNtB9_9ActorUserNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0CselsIFnXOfRf_12delta_remote();
        *(char (**)[16])*a5 = v143;
        *(unsigned long *)a5[1] = 0xffffffffffffffff;
        if (v149)
          v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v129,v251),v149,1);
      }
      else {
        v111 = (char *)0x109117eb3;
        ((char *)&v103)[7] = 0;
        ((char *)&v103)[6] = 0;
        ((char *)&v103)[5] = 0;
        ((char *)&v103)[4] = 0;
        ((char *)&v103)[3] = 0;
        *(unsigned short *)((char *)&v103 + 1) = 0;
        *(char *)&v103 = 0x22;
        v145 = &v111;
        dat_d = 1;
        dat_9 = 0x565401c;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v114,0x1094167d5,v97);
        v109 = v129;
        v257 = (undefined6)((undefined7)v251 >> 8);
        v256 = (char)v251;
        *(unsigned long *)v97 = 0xffffffffffffffff;
        v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v114,v97);
        *(char (**)[16])*a5 = v143;
        *(unsigned long *)a5[1] = 0xffffffffffffffff;
      }
      return v143;
    case 0x28:
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v97,2);
      v98._0_6_ = CONCAT15(1,SUB85(v98,0));
      __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtCshvfOvuTnwyl_21delta_remote_protocol18SharedThreadMemberENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,1,(long)&v98 + 5);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtCshvfOvuTnwyl_21delta_remote_protocol18SharedThreadMemberENtB5_5ErrorEINtB5_7ContextB1a_B2F_E12with_contextNtNtB1f_6string6StringNCINvXs4V_B1J_NtB1J_23GetSharedThreadResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0ECselsIFnXOfRf_12delta_remote(&v99,v97);
      v149 = CONCAT53(v267,v99);
      if (v149 != -1) {
        v192 = (char *)CONCAT44(v270,v269);
        v236 = (char)((unsigned long)v268 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v268 >> 8,0);
        v84[8] = (unsigned char)v268;
        v143 = (char (*)[16])__RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECselsIFnXOfRf_12delta_remote(v97,1);
        if (v97[0] != '\x01') {
          v191 = CONCAT17(v129,v251);
          if (v97[1] & 1) { // branch-flip
            v146 = -2;
            v268 = v143;
          }
          else {
            v139 = dat_1 == 1;
            if (v139) {
              *(unsigned int *)&v3[7] = dat_9;
              memcpy(&v3,&dat_2,7);
              *(unsigned int *)&v3[0xb] = dat_d;
              v3[0xf] = dat_11;
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v100 + 7,v97,3);
            }
            v100._0_7_ = CONCAT16(v139,(undefined6)v100);
            __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,1,(long)&v100 + 6);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB5_5ErrorEINtB5_7ContextB1a_B29_E12with_contextB1w_NCINvXs4V_CshvfOvuTnwyl_21delta_remote_protocolNtB3a_23GetSharedThreadResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0ECselsIFnXOfRf_12delta_remote(&v99,v97);
            v146 = CONCAT53(v267,v99);
            if (v146 == -2) {
              v190 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
              goto label_1055d1a28;
            }
            v199 = CONCAT44(v270,v269);
            v191 = CONCAT17(v129,v251);
          }
          dat_89 = CONCAT17(v250,v249._0_7_);
          if (!(v191 & 1))
            dat_89 = 0;
          if (v195 == 0xfffffffffffffffe)
            v195 = 0xffffffffffffffff;
          v139 = v149 != -1;
          v176 = 0;
          if (v139)
            v176 = v149;
          v142 = 0x10;
          if (v139)
            v142 = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
          v203 = NULL;
          if (v139)
            v203 = v192;
          if (v146 == -2)
            v146 = -1;
          dat_2 = (undefined7)((unsigned long)v195 >> 8);
          dat_1 = SUB81(v195,0);
          dat_d = SUB74(v113._0_7_,3);
          dat_9 = (unsigned int)CONCAT71(v113._0_7_,v116);
          dat_18 = (char)(v241 >> 0x18);
          dat_12 = (undefined6)(CONCAT44(v241,v122) >> 8);
          dat_11 = (char)v122;
          dat_2a = (undefined7)((unsigned long)v176 >> 8);
          dat_29 = (char)v176;
          dat_32 = (undefined7)((unsigned long)v142 >> 8);
          dat_31 = (char)v142;
          dat_40 = (char)((unsigned long)v203 >> 0x38);
          dat_3a = (undefined6)((unsigned long)v203 >> 8);
          dat_39 = SUB81(v203,0);
          dat_48 = (char)((unsigned long)v146 >> 0x38);
          dat_42 = (undefined6)((unsigned long)v146 >> 8);
          dat_41 = (char)v146;
          dat_50 = (char)((unsigned long)v268 >> 0x38);
          dat_4a = (undefined6)((unsigned long)v268 >> 8);
          dat_49 = SUB81(v268,0);
          dat_55 = (unsigned int)(v199 >> 0x20);
          dat_54 = (char)(v199 >> 0x18);
          dat_52 = (unsigned short)(v199 >> 8);
          dat_51 = (char)v199;
          dat_62 = SUB167(*(unsigned __int128 *)v334,1);
          dat_61 = SUB161(*(unsigned __int128 *)v334,0);
          dat_6a = SUB167(*(unsigned __int128 *)v334,9);
          dat_69 = SUB161(*(unsigned __int128 *)v334,8);
          dat_7c = (undefined5)((unsigned long)v336 >> 0x18);
          dat_7a = (unsigned short)((unsigned long)v336 >> 8);
          dat_79 = (char)v336;
          dat_82 = (undefined7)((unsigned long)v386 >> 8);
          dat_81 = (char)v386;
          dat_94 = (unsigned int)((undefined7)v121 >> 0x18);
          dat_92 = (unsigned short)((undefined7)v121 >> 8);
          dat_91 = (char)v121;
          dat_9a = (undefined6)(CONCAT43(v246,CONCAT21(v245,v244)) >> 8);
          dat_19 = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
          dat_21 = CONCAT17(v128,CONCAT61(v242,v110));
          dat_59 = 0xff;
          dat_5a = 0xffffffffffffff;
          dat_71 = v335;
          dat_98 = v248;
          dat_99 = v244;
          dat_a0 = v247;
          dat_a1 = CONCAT44(v243,v127);
          return v268;
        }
        v190 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
        v268 = (char (*)[16])v115;
      }
label_1055d1a28:
      dat_2 = 0xffffffffffffff;
      dat_1 = 0xfe;
      dat_d = (unsigned int)((unsigned long)v268 >> 0x20);
      dat_9 = SUB84(v268,0);
      if (v149 != -1) {
        if (v192) {
          v143 = &v190[3];
          do {
            if (*(long *)&(*v143)[8])
              v268 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v143[1],*(long *)&(*v143)[8],1);
            if (*(long *)v143[2])
              v268 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v143[2][8],*(long *)v143[2],1);
            if (2 <= *(unsigned long *)v143[-2])
              v268 = (char (*)[16])(**(void **)(*(long *)&v143[-2][8] + 0x20))(*(unsigned long *)*v143,*(unsigned long *)v143[-1],*(unsigned long *)&v143[-1][8]);
            v143 = &v143[7];
            v192 = &v192[-1];
          } while (v192);
        }
        if (v149)
          v268 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,v149 * 0x70,0x10);
      }
      if (v195 == 3)
        v268 = (char (*)[16])(**(void **)(CONCAT71(v113._0_7_,v116) + 0x20))(CONCAT17(v128,CONCAT61(v242,v110)),CONCAT44(v241,v122),CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130)))));
      if ((CONCAT17(v129,v251)) && (CONCAT17(v250,v249._0_7_)))
        v268 = (char (*)[16])(**(void **)(CONCAT17(v250,v249._0_7_) + 0x20))(CONCAT44(v243,v127),CONCAT17(v248,v121),CONCAT17(v247,CONCAT43(v246,CONCAT21(v245,v244))));
      return v268;
    case 0x2a:
    case 0x51:
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x6f0))[1],&v116);
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      *(unsigned long *)*v154 = 0xffffffffffffffff;
      *(char (**)[16])&(*v154)[8] = v143;
      return v143;
    case 0x2c:
      while( true ) {
        a3 = *(char (**)[16])&v194[-1][8];
label_1055e0984:
        if (a3)
          *(char (**)[16])a2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v194,a3,1);
        v194 = (char (*)[16])&v194[6][8];
        v192 = &v192[-1];
        if (!v192) break;
label_1055e0968:
        if (*(long *)v194[-2])
          *(char (**)[16])a2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v194[-2][8],*(long *)v194[-2] << 5,8);
      }
      goto label_1055e0998;
    case 0x2d:
    case 0x39:
    case 0x48:
      goto label_1055e2158;
    case 0x2e:
      goto label_1055ce950;
    case 0x2f:
      *(char (**)[16])a2 = (char (*)[16])__RINvCscrEF41KkH36_9versioned17read_enum_variantRShECselsIFnXOfRf_12delta_remote();
      goto label_1055e3d3c;
    case 0x30:
    case 0xfb:
      goto label_1055e0984;
    case 0x32:
      do {
        v190 = &v190[2];
        v192 = &v192[-0x20];
        if (!v192)
          return NULL;
label_1055e1560:
        *(char (**)[16])a2 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v190,a5);
label_1055e156c:
        ;
      } while (!*(char (**)[16])a2);
      return (char (*)[16])*(char (**)[16])a2;
    case 0x33:
    case 0x69:
      v243 = 0;
      v127 = v152;
      v247 = 0;
      v246 = 0x109;
      v245 = 0x1151;
      v244 = '*';
      goto label_1055e2158;
    case 0x34:
    case 0xd1:
    case 0xee:
    case 0xf9:
      v241 = 0;
      v122 = 1;
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      *(char (**)[16])&(*a5)[8] = v143;
      (*a5)[0] = '\x01';
      return v143;
    case 0x35:
    case 0x4b:
    case 0x4e:
      goto label_1055df96c;
    case 0x37:
    case 0xb7:
    case 0xc1:
    case 0xf3:
      goto label_1055e3948;
    case 0x38:
      if (v154 == a3) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,a3,1,1,1);
        a3 = *(char (**)[16])a5[1];
      }
      (*a3)[*(long *)&(*a5)[8]] = '\x92';
      v151 = (void *)&(*a3)[1];
      *(void **)a5[1] = v151;
      if (*(void **)*a5 == v151) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,v151,1,1,1);
        v151 = *(void **)a5[1];
      }
      v151[*(long *)&(*a5)[8]] = '\f';
      v151 = &v151[1];
      *(void **)a5[1] = v151;
      if (*(void **)*a5 == v151) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,v151,1,1,1);
        v151 = *(void **)a5[1];
      }
      v151[*(long *)&(*a5)[8]] = '\x91';
      *(void **)a5[1] = &v151[1];
      __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,dat_9);
      if (*(unsigned long *)v81 == 2)
        return NULL;
      v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(long *)v81,v20); // return-dupe, tail-call
      return v143;
    case 0x3a:
      goto label_1055df950;
    case 0x3b:
    case 0xc4:
      goto label_1055e1948;
    case 0x3c:
    case 0xc5:
      goto label_1055ded84;
    case 0x3d:
      v164 = *(char (**)[16])&(*a3)[8];
      v166 = (char (*)[16])0x92;
      goto label_1055e3138;
    case 0x3e:
    case 0x42:
      goto label_1055e1d48;
    case 0x3f:
    case 0x43:
    case 0x80:
      goto label_1055e3970;
    case 0x40:
      if (v152 & 1) { // branch-flip
        v84[1] = 0x51;
        v84[2] = 0x11;
        v84[3] = 9;
        v84[4] = 1;
        v84[5] = 0;
        v84[6] = 0;
        v84[7] = 0;
        v84[0] = 0x2a;
        v36 = 0;
        v38 = 0;
        v161 = 0;
        *(unsigned int *)&v20 = SUB164(*(unsigned __int128 *)v4,8);
        v130 = *(unsigned int *)&v20;
        v168 = (char)v169;
        v240 = (unsigned long)v166 >> 8;
        v239 = SUB81(v166,0);
        v143 = (char (*)[16])__RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECselsIFnXOfRf_12delta_remote(&v99,1,v84);
        v149 = CONCAT53(v267,v99);
        if (!v149) {
          v149 = -1;
label_1055d593c:
          *(long *)*a5 = v149;
          *(char (**)[16])&(*a5)[8] = v268;
          return v143;
        }
        *(unsigned long *)&a5[1][8] = CONCAT44(v270,v269);
        *(unsigned long *)a5[2] = CONCAT53(v272,v271);
        v142 = 0x1c;
      }
      else {
        if (v37 == 1) {
          *(unsigned int *)&v5[7] = dat_9;
          memcpy(&v5,&v17,7);
          *(unsigned int *)&v5[0xb] = dat_d;
          v5[0xf] = dat_11;
          v268 = SUB168(*(unsigned __int128 *)v5,8);
          v34 = CONCAT14((char)dat_9,(int)((undefined7)v17 >> 0x18));
          v35 = (undefined3)v17;
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&Stackffffffffffffffc0,&v99,0x24);
        }
        __RINvXs3R_CshvfOvuTnwyl_21delta_remote_protocolNtB7_35FetchHistoryCheckpointRangeResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v99,1,&Stackffffffffffffffbf);
        v143 = (char (*)[16])__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol35FetchHistoryCheckpointRangeResponseNtB5_5ErrorEINtB5_7ContextB1a_B2o_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsx_0ECselsIFnXOfRf_12delta_remote(v84,&v99);
        v149 = CONCAT71(v84._1_7_,v84[0]);
        v268 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
        if (v149 == -1) goto label_1055d593c;
        *(unsigned long *)&a5[1][8] = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
        *(unsigned long *)a5[2] = CONCAT44(v241,v122);
        *(unsigned long *)&a5[2][8] = CONCAT71(v113._0_7_,v116);
        v142 = 0x11;
      }
      *(unsigned long *)*a5 = v142;
      *(long *)&(*a5)[8] = v149;
      *(char (**)[16])a5[1] = v268;
      return v143;
    case 0x41:
      a5[0x10911512][10] = v152;
      return (char (*)[16])*(char (**)[16])a2;
    case 0x44:
      goto label_1055df548;
    case 0x45:
      goto label_1055dfd54;
    case 0x46:
    case 0x9d:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v154,*(char (**)[16])a2,a3);
      if (*(unsigned long *)v81 != 2) {
        v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(unsigned long *)v81,v20); // tail-call
        return v143;
      }
      v190 = (char (*)[16])0x1;
      v192 = (char *)0x20;
      goto label_1055e1560;
    case 0x4a:
label_1055e3d3c:
      if (v278 == 2) {
        *(unsigned long *)*a5 = 0xffffffffffffffff;
        *(char (**)[16])&(*a5)[8] = v92;
        return (char (*)[16])*(char (**)[16])a2;
      }
      *(unsigned long *)v81 = (char[8])v275;
      v164 = v92;
label_1055e3d70:
      *(unsigned int *)&v20 = v276;
      v166 = (char (*)[16])(unsigned long)v277;
      v138 = 0x16 <= v277;
      v137 = v277 == 0x16;
      v169 = v279;
label_1055e3d84:
      if (!(bool)v138 || v137) {
        v143 = (char (*)[16])(*(void *)(*(unsigned short *)((long)v166 * 2 + 0x1091189e2) * 4UL + 0x1055e3da0))(); // jump-as-call
        return v143;
      }
      v84._1_7_ = SUB87((unsigned long)v164 >> 8,0);
      v84[0] = (unsigned char)v164;
      v236 = SUB161(*(unsigned __int128 *)v81,7);
      v84._9_6_ = SUB166(*(unsigned __int128 *)v81,1);
      v84[8] = SUB161(*(unsigned __int128 *)v81,0);
      v130 = *(unsigned int *)&v20;
      v168 = SUB81(v166,0);
      v240 = v169 >> 8;
      v239 = (char)v169;
      v143 = (char (*)[16])__RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECselsIFnXOfRf_12delta_remote(&v92,1,v84);
      if (!v92) {
label_1055e4a5c:
        *(unsigned long *)*a5 = 0xffffffffffffffff;
        *(unsigned long *)&(*a5)[8] = v275;
        return v143;
      }
      *(unsigned long *)&a5[1][8] = CONCAT26(v279,CONCAT15(v278,CONCAT14(v277,v276)));
      *(unsigned long *)a5[2] = v280;
      v142 = 0x8000000000000016;
label_1055e4240:
      *(unsigned long *)*a5 = v142;
      *(char (**)[16])&(*a5)[8] = v92;
      *(unsigned long *)a5[1] = v275;
      return v143;
    case 0x4c:
      goto label_1055dfd64;
    case 0x4d:
    case 0xa5:
      v20 = (char (*)[16])0x1e;
      *(unsigned long *)v81 = 0x10911512a;
      v113._0_7_ = SUB87((unsigned long)v81 >> 8,0);
      v116 = (unsigned char)v81;
      v128 = 0;
      v242 = 0x1056540;
      v110 = 0x1c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,0x109415894,&v116);
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      *(char (**)[16])*v154 = v143;
      (*v154)[8] = '\x02';
      return v143;
    case 0x50:
    case 0xef:
      v142 = *(unsigned long *)*(char (*)[16])*(char (**)[16])a2;
      v20 = (char (*)[16])0x1e;
      *(unsigned long *)v81 = 0x109117ae2;
      v113._0_7_ = SUB87((unsigned long)v81 >> 8,0);
      v116 = (unsigned char)v81;
      v128 = 0;
      v242 = 0x1056540;
      v110 = 0x1c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,0x10941584b,&v116);
      v241 = (unsigned long)v142 >> 0x20;
      v122 = (unsigned int)v142;
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      *(char (**)[16])*v154 = v143;
      (*v154)[8] = '\xff';
      return v143;
    case 0x52:
      goto label_1055e3170;
    case 0x54:
    case 0xaa:
    case 0xb2:
      goto label_1055e3958;
    case 0x55:
    case 0xab:
    case 0xc6:
      goto label_1055ce980;
    case 0x56:
    case 0x84:
    case 0xa8:
    case 0xda:
      v164 = *(char (**)[16])*(char (*)[16])*(char (**)[16])a2;
      goto label_1055dfd48;
    case 0x57:
      *(char (**)[16])a2 = (char (*)[16])__RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v154,*(char (**)[16])a2,a3);
      v170 = v172;
      v190 = v187;
label_1055e1948:
      v187 = v190;
      v183 = &v14;
      v182 = (char (*)[16])&v118;
      v178 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
label_1055e1958:
      v173 = (char (*)[16])CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
      v175 = (char (*)[16])CONCAT44(v241,v122);
      v154 = (char (*)[16])CONCAT44(dat_d,dat_9);
      if (!v154) {
        v164 = NULL;
        v152 = 0;
label_1055e1d70:
        v168 = SUB81(v170,0);
        v161 = SUB81(v164,0);
        goto label_1055e1d80;
      }
      v164 = (char (*)[16])&((char *)CONCAT71(dat_2,dat_1))[1];
      v170 = (char (*)[16])(long)*(char *)CONCAT71(dat_2,dat_1);
label_1055e196c:
      v166 = (char (*)[16])&v154[-1][0xf];
      v154 = (char (*)[16])(unsigned long)((unsigned int)v170 & 0xff);
label_1055e1974:
      v152 = (unsigned char)v154;
      dat_2 = (undefined7)((unsigned long)v164 >> 8);
      dat_1 = (unsigned char)v164;
      dat_d = (unsigned int)((unsigned long)v166 >> 0x20);
      dat_9 = SUB84(v166,0);
      v84[0] = (unsigned char)v178;
      v84._1_7_ = SUB87((unsigned long)v178 >> 8,0);
      v237 = (char)((unsigned long)v173 >> 0x20);
      v238 = (unsigned long)v173 >> 0x28;
      v239 = (char)((unsigned long)v173 >> 0x30);
      v240 = (unsigned long)v173 >> 0x38;
      v130 = SUB84(v173,0);
      v122 = SUB84(v175,0);
      v241 = (unsigned long)v175 >> 0x20;
      if ((int)v170 > -1) {
        v168 = 0;
label_1055e1d7c:
        v161 = 2;
label_1055e1d80:
        *(unsigned short *)&v118 = CONCAT11(v168,v161);
        v118._0_3_ = CONCAT12(v152,*(unsigned short *)&v118);
        v307 = (void *)0x1098d04b0;
        v142 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v118);
        v119 = (char *)0x10911731e;
        v287 = (void *)0x25;
        v145 = &v119;
        v307 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v120,0x109414245,&v118);
        v302 = (char *)v142;
        v118 = (char **)0xffffffffffffffff;
        v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v120,&v118);
        *(char (**)[16])*a5 = v143;
        a5[0x10][0] = '\x02';
        v191 = CONCAT44(v241,v122);
        v199 = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
        if (((v162 != 2) && (v162 != 0xff)) && (2 <= v199))
          v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v84._1_7_,v84[0]),v199 << 5,8);
        if (2 <= v191)
          v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130)))),v191 << 5,8);
        return v143;
      }
      v153 = (unsigned int)v154;
      if (v153 <= 0x8f) {
        v152 &= 0xf;
        v164 = (char (*)[16])0x2;
        v170 = (char (*)[16])0x80;
label_1055e1d38:
        v168 = SUB81(v170,0);
        v161 = SUB81(v164,0);
        goto label_1055e1d80;
      }
      if (v153 <= 0x9f) {
        v152 &= 0xf;
label_1055e1d48:
        v161 = 2;
        v168 = 0x90;
        goto label_1055e1d80;
      }
      if (v153 <= 0xbf) {
label_1055e1d58:
        v240 = (unsigned long)v173 >> 0x38;
        v239 = (char)((unsigned long)v173 >> 0x30);
        v238 = (unsigned long)v173 >> 0x28;
        v237 = (char)((unsigned long)v173 >> 0x20);
        v130 = SUB84(v173,0);
        v241 = (unsigned long)v175 >> 0x20;
        v122 = SUB84(v175,0);
        v152 &= 0x1f;
        v161 = 2;
        v168 = 0xa0;
        goto label_1055e1d80;
      }
      if (0xe0 <= v153)
        v153 = 0xe0;
      v168 = (char)v153;
      if (v153 != 0xc2) { // branch-flip
        if (v153 != 0xc3) goto label_1055e1d7c;
        v190 = (char (*)[16])0x1;
      }
      else {
        v190 = NULL;
      }
      if (v162 != 0xff) { // branch-flip
        v207 = CONCAT17(((char *)&v103)[7],CONCAT16(((char *)&v103)[6],CONCAT15(((char *)&v103)[5],CONCAT14(((char *)&v103)[4],CONCAT13(((char *)&v103)[3],CONCAT21(*(unsigned short *)((char *)&v103 + 1),(char)v103))))));
        v382 = v111;
        *(unsigned long *)&v182[9][0xf] = CONCAT71(v114,((char *)&v103)[7]);
        v142 = CONCAT17(v248,v121);
        v150 = CONCAT17(v250,v249._0_7_);
        v206 = CONCAT17(v129,v251);
      }
      else {
        v143 = (char (*)[16])0x2;
      }
      v195 = 2;
      v164 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
      *(unsigned long *)&a5[0xe][9] = v273;
      *(unsigned long *)&a5[0xf][1] = CONCAT44(v89,v274);
      *(unsigned long *)&a5[7][8] = CONCAT71(v113._0_7_,v116);
      *(unsigned long *)a5[8] = CONCAT17(v128,CONCAT61(v242,v110));
      *(unsigned long *)&(*a5)[9] = *(unsigned long *)v14;
      *(unsigned long *)&a5[1][1] = *(unsigned long *)&v14[8];
      *(unsigned long *)&a5[1][9] = v386;
      *(unsigned long *)&a5[2][1] = v387;
      *(unsigned long *)&v29[8] = (unsigned long)v389;
      *(unsigned long *)v29 = (unsigned long)v126;
      *(char (**)[16])&a5[2][9] = v104;
      *(char (**)[16])&a5[3][1] = v388;
      *(unsigned long *)&a5[6][8] = *(unsigned long *)&v183[5][0xf];
      *(char (**)[16])a5[7] = v173;
      *(char (*)[8])&a5[5][9] = *(unsigned long *)v97;
      *(void **)&a5[6][1] = v115;
      *(char **)&a5[4][9] = v107;
      *(char **)&a5[5][1] = v390;
      *(unsigned long *)&a5[0xf][8] = CONCAT62(dat_9a,CONCAT11(dat_99,dat_98));
label_1055e1834:
      *(unsigned long *)&a5[8][8] = CONCAT44(v243,v127);
      *(char (**)[16])a5[9] = v175;
      *(unsigned long *)*a5 = 1;
      (*a5)[8] = (char)v195;
      *(char (*)[16])&a5[3][9] = *(unsigned __int128 *)v29;
      *(char (**)[16])&a5[9][8] = v187;
      a5[10][0] = (char)v143;
      *(unsigned long *)a5[0xb] = *(unsigned long *)&v182[9][0xf];
      *(char (**)[16])&a5[0xb][8] = v178;
      *(char **)&a5[10][1] = v382;
      *(unsigned long *)&a5[10][9] = v383;
      *(unsigned long *)a5[0xc] = v322;
      *(unsigned long *)&a5[0xc][8] = v323;
      *(unsigned long *)a5[0xd] = v324;
      *(char (**)[16])&a5[0xd][8] = v164;
      *(unsigned long *)a5[0xe] = 1;
      a5[0xe][8] = '\x01';
      a5[0x10][0] = (char)v190;
      return (char (*)[16])*(char (**)[16])a2;
    case 0x58:
label_1055e3138:
      (*v154)[(long)*v164] = (char)v166;
      v154 = (char (*)[16])&(*v154)[1];
      *(char (**)[16])a3[1] = v154;
      v164 = *(char (**)[16])*a3;
label_1055e3148:
      v137 = v164 == v154;
label_1055e314c:
      if (v137) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a3,v154,1,1,1);
        v154 = *(char (**)[16])a3[1];
      }
      (*v154)[*(long *)&(*a3)[8]] = '\x01';
      v154 = (char (*)[16])&(*v154)[1];
      *(char (**)[16])a3[1] = v154;
      if (*(char (**)[16])*a3 == v154) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a3,v154,1,1,1);
        v154 = *(char (**)[16])a3[1];
      }
label_1055e3170:
      (*v154)[*(long *)&(*a3)[8]] = '\x92';
      *(char **)a3[1] = &(*v154)[1];
      *(char (**)[16])a2 = (char[8])a5;
label_1055e3188:
      v143 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(*(char (**)[16])a2,a3);
      if (!v143) {
        v149 = *(long *)a3[1];
        if (*(long *)*a3 == v149) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a3,v149,1,1,1);
          v149 = *(long *)a3[1];
        }
        *(char *)(*(long *)&(*a3)[8] + v149) = 0x92;
        *(long *)a3[1] = v149 + 1;
        v143 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a5[2],a3);
        if (!v143) {
          __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a3,*(unsigned int *)a5[4]);
          if (*(unsigned long *)v81 == 2)
            return NULL;
          v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(unsigned long *)v81,v20); // tail-call
          return v143;
        }
      }
      return v143;
    case 0x5a:
    case 0x81:
    case 0xe7:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(*(char (**)[16])a2,a3,a4,v151,a6);
      v149 = *(long *)a5[1];
      *(char *)(*(long *)&(*a5)[8] + v149) = 0x94;
      *(long *)a5[1] = v149 + 1;
      v143 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(1,a5);
      if (v143)
        return v143;
      v149 = CONCAT17(dat_48,CONCAT61(dat_42,dat_41));
      v191 = CONCAT71(dat_62,dat_61);
      v199 = CONCAT17(dat_50,CONCAT61(dat_4a,dat_49));
      if (v191 <= 1)
        v199 = v191;
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,v199);
      if (*(unsigned long *)v81 == 2) {
        if (v191 <= 1)
          v149 = 0x41;
        if (v199) {
          v146 = v199 << 5;
          do {
            v143 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v149,a5);
            if (v143)
              return v143;
            v149 += 0x20;
            v146 -= 0x20;
          } while (v146);
        }
        *(unsigned __int128 *)v30 = __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3bin9write_binINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(a5,CONCAT71(dat_2a,dat_29),CONCAT71(dat_32,dat_31));
        v149 = SUB168(*(unsigned __int128 *)v30,0);
        v142 = SUB168(*(unsigned __int128 *)v30,8);
        if (SUB168(*(unsigned __int128 *)v30,0) != 2) {
          v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(v149,v142); // return-dupe, tail-call
          return v143;
        }
        __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,CONCAT71(dat_6a,dat_69));
        if (*(unsigned long *)v81 == 2)
          return NULL;
      }
      v149 = (long)*(long *)v81;
      v142 = (unsigned long)v20;
      v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(v149,v142);
      return v143;
    case 0x5b:
      goto label_1055e4d38;
    case 0x5c:
    case 0x90:
      *(char (**)[16])a2 = (char (*)[16])__RNCINvXs21_NtCs3D23YHuNlAj_7deltadb7historyNtB9_20TimelineForkMetadataNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0CselsIFnXOfRf_12delta_remote();
      *(char (*)[8])*a5 = *(char (**)[16])a2;
      goto label_1055e256c;
    case 0x5e:
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&(*v154)[1],&v114,1);
      v101 = (undefined8)CONCAT17(1,SUB87(v101,0));
      *(char (**)[16])a2 = (char (*)[16])__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history20TimelineForkMetadataENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v114,1,(long)&v101 + 7);
      v201 = (char (*)[16])(unsigned long)v253;
      v192 = (char *)CONCAT17(v252,v114);
      if (v253 == 0xff) {
        v104 = (char (*)[16])0x1091176cb;
        v388 = (char (*)[16])0x25;
        v144 = &v104;
        v115 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v126,0x109414f54,v97);
        *(unsigned long *)v97 = 0xffffffffffffffff;
        v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v126,v97);
        *(char (**)[16])*a5 = v143;
        (*a5)[8] = '\xff';
        return v143;
      }
      v243 = (unsigned int)(CONCAT17((char)v112,CONCAT16(v105,CONCAT15(v106,v254))) >> 0x20);
      v127 = (unsigned int)v254;
      v150 = CONCAT71(v258,v108);
      v121 = (undefined7)(CONCAT17(v109,CONCAT61(v257,v256)) >> 8);
      v247 = v256;
      v142 = CONCAT17(v125,CONCAT61(v260,v259));
      v22 = v102[1];
      v24 = v102[2];
      *(char *)&v20 = v102[0];
      v25 = v261;
      ((unsigned int *)&v20)[1] = v262;
      v84._1_7_ = SUB87((unsigned long)v142 >> 8,0);
      v84[0] = v259;
      v236 = (char)((undefined7)v258 >> 0x30);
      v84._9_6_ = SUB76(v258,0);
      v84[8] = v108;
      *(unsigned long *)v81 = (char[8])v98;
      v195 = (char (*)[16])&v114;
      v241 = dat_55;
      v122 = CONCAT13(dat_54,CONCAT21(dat_52,dat_51));
      v36 = (char)((undefined6)dat_4a >> 0x28);
      v161 = (char)((undefined6)dat_4a >> 0x20);
      v168 = (char)((undefined6)dat_4a >> 0x18);
      v147 = (unsigned int)CONCAT61(dat_4a,dat_49);
      v113._0_7_ = SUB87((unsigned long)v264 >> 8,0);
      v116 = v264;
      v194 = (char (*)[16])CONCAT44(v266,v265);
      if (v253 == 0xff) {
        v393 = '\x02';
        *(unsigned long *)v81 = (char[8])v174;
        goto label_1055e34d8;
      }
      *(unsigned int *)&v14[4] = v243;
      *(unsigned int *)v14 = v127;
      *(unsigned int *)&v14[0xb] = v255;
      memcpy(&v14[8],(char *)&v112 + 1,3);
      v14[0xf] = v256;
      v196 = v131;
      v143 = v123;
      goto label_1055e3538;
    case 0x60:
      v84[1] = 0x58;
      v84[2] = 0x8c;
      v84[3] = 9;
      v84[4] = 1;
      v84[5] = 0;
      v84[6] = 0;
      v84[7] = 0;
      v84[0] = 0x60;
      v20 = (char (*)[16])&Stackffffffffffffffe8;
      *(unsigned long *)v81 = 6;
      v143 = (char (*)[16])__RNvMsa_NtCs8Mbv00yxnRz_4core3fmtNtB5_9Formatter26debug_struct_field2_finish(v154,"HistoryTimelineCreatedrecordHistoryTimelineSnapshotrecordsHistoryPresenceactorsHistoryConnectionStateSnapshotstates_by_actorHistoryConnectionStateActorSnapshotstateshistory_wide_stateHistoryWideConnectionStateUpdatedstateHistoryConnectionStateUpdatedHistoryConcurrencyCutoffUpdateHistoryUpdateHistoryResponseresultUpdateHistoryRejectionrejected_delta_idMaxConcurrencyIntervalExceededMissingParentLamportTimestampViolationNotAdmittedFetchHistoryTimelinesFetchHistoryTimelinesResponsetimeline_versionsFetchActorUsersFetchActorUsersResponseusersCreateSharedThreadResponsefailureOrganizationNotFoundGetSharedThreadGetSharedThreadResponsestub_bytesvisibilitymembersorganizationGetSharedThreadSettingsGetSharedThreadSettingsResponsepending_invite_emailsActorUseruser_idavatar_urlUserProfileCreateSharedThreadrepository_idSharedThreadOrganizationSharedThreadMemberOwnerEditorPrivateOrganizationUpdateSharedThreadUpdateSharedThreadResponseFetchUserProfilesFetchUserProfilesResponsePublishSharedWorktreeStubUpdatedNotVisibleSyncRepositoryMetadataSyncRepositoryMetadataResponseDeclareThreadWorktreesCreateSharedWorktreeCreatedGetSharedWorktreeSharedWorktreevisible_thread_idGetSharedWorktreeResponseFindSharedWorktreeFindSharedWorktreeResponseworktree_idSetSharedWorktreeVisibilityGetHistoryRecordsListHistoryRecordsErrorRecordsStoredUserId",0x16,"history_idCreateHistoryTimelinetimeline_idversionCreateHistoryTimelineResponseTerminalSessionIdHistoryIdApplicationMetadataTooLargeImmutableRecordConflictInvalidParentOrVersionRetryableDeltaBatchIdPullHistoryidFetchHistorySinceFetchHistoryDeltasFetchHistoryCheckpointFetchHistoryCheckpointBackfillFoundseed_snapshotUnavailableBaseUnreachableFetchHistoryCheckpointRangeidsSupersededInvalidRangecheckpointArchiveBaseUnreachableHistoryCheckpointDownloadarchived_delta_partsarchive_seed_snapshotHistoryCheckpointSnapshotDownloadurloidHistoryDeltaArchivePartDownloaddelta_batch_countHistoryTimelineCreatedrecordHistoryTimelineSnapshotrecordsHistoryPresenceactorsHistoryConnectionStateSnapshotstates_by_actorHistoryConnectionStateActorSnapshotstateshistory_wide_stateHistoryWideConnectionStateUpdatedstateHistoryConnectionStateUpdatedHistoryConcurrencyCutoffUpdateHistoryUpdateHistoryResponseresultUpdateHistoryRejectionrejected_delta_idMaxConcurrencyIntervalExceededMissingParentLamportTimestampViolationNotAdmittedFetchHistoryTimelinesFetchHistoryTimelinesResponsetimeline_versionsFetchActorUsersFetchActorUsersResponseusersCreateSharedThreadResponsefailureOrganizationNotFoundGetSharedThreadGetSharedThreadResponsestub_bytesvisibilitymembersorganizationGetSharedThreadSettingsGetSharedThreadSettingsResponsepending_invite_emailsActorUseruser_idavatar_urlUserProfileCreateSharedThreadrepository_idSharedThreadOrganizationSharedThreadMemberOwnerEditorPrivateOrganizationUpdateSharedThreadUpdateSharedThreadResponseFetchUserProfilesFetchUserProfilesResponsePublishSharedWorktreeStubUpdatedNotVisibleSyncRepositoryMetadataSyncRepositoryMetadataResponseDeclareThreadWorktreesCreateSharedWorktreeCreatedGetSharedWorktreeSharedWorktreevisible_thread_idGetSharedWorktreeResponseFindSharedWorktreeFindSharedWorktreeResponseworktree_idSetSharedWorktreeVisibilityGetHistoryRecordsListHistoryRecordsErrorRecordsStoredUserId",10,a7,0x1098c5680,"recordHistoryTimelineSnapshotrecordsHistoryPresenceactorsHistoryConnectionStateSnapshotstates_by_actorHistoryConnectionStateActorSnapshotstateshistory_wide_stateHistoryWideConnectionStateUpdatedstateHistoryConnectionStateUpdatedHistoryConcurrencyCutoffUpdateHistoryUpdateHistoryResponseresultUpdateHistoryRejectionrejected_delta_idMaxConcurrencyIntervalExceededMissingParentLamportTimestampViolationNotAdmittedFetchHistoryTimelinesFetchHistoryTimelinesResponsetimeline_versionsFetchActorUsersFetchActorUsersResponseusersCreateSharedThreadResponsefailureOrganizationNotFoundGetSharedThreadGetSharedThreadResponsestub_bytesvisibilitymembersorganizationGetSharedThreadSettingsGetSharedThreadSettingsResponsepending_invite_emailsActorUseruser_idavatar_urlUserProfileCreateSharedThreadrepository_idSharedThreadOrganizationSharedThreadMemberOwnerEditorPrivateOrganizationUpdateSharedThreadUpdateSharedThreadResponseFetchUserProfilesFetchUserProfilesResponsePublishSharedWorktreeStubUpdatedNotVisibleSyncRepositoryMetadataSyncRepositoryMetadataResponseDeclareThreadWorktreesCreateSharedWorktreeCreatedGetSharedWorktreeSharedWorktreevisible_thread_idGetSharedWorktreeResponseFindSharedWorktreeFindSharedWorktreeResponseworktree_idSetSharedWorktreeVisibilityGetHistoryRecordsListHistoryRecordsErrorRecordsStoredUserId");
      return v143;
    case 0x61:
      goto label_1055e3988;
    case 0x62:
      goto label_1055e2554;
    case 99:
      v154 = *(char (**)[16])*(char (*)[16])((long)*(char (**)[16])a2 + 0x10);
      v164 = (char (*)[16])0xffffffffffffffff;
      goto label_1055e0d84;
    case 100:
      v129 = 0;
      v251 = 1;
      ((char *)&v103)[5] = (char)((unsigned long)v202 >> 0x28);
      ((char *)&v103)[4] = (char)((unsigned long)v202 >> 0x20);
      ((char *)&v103)[3] = (char)((unsigned long)v202 >> 0x18);
      *(unsigned short *)((char *)&v103 + 1) = SUB82((unsigned long)v202 >> 8,0);
      v20 = (char (*)[16])0x1e;
      *(unsigned long *)v81 = 0x109117ae2;
      v113._0_7_ = SUB87((unsigned long)v81 >> 8,0);
      v116 = (unsigned char)v81;
      v128 = 0;
      v242 = 0x1056540;
      v110 = 0x1c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,0x109415802,&v116);
      v241 = (unsigned long)*(char (**)[16])a2 >> 0x20;
      v122 = SUB84(*(char (**)[16])a2,0);
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      return v143;
    case 0x65:
    case 0x89:
    case 0xe5:
label_1055e0d84:
      v149 = *(long *)*v154;
      *(char **)*v154 = &(*v164)[v149];
      LORelease();
      v137 = v149 == 1;
label_1055e0d8c:
      if (v137) {
        DataMemoryBarrier(2,1);
        v143 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((char (*)[16])((long)*(char (**)[16])a2 + 0x10)); // tail-call
        return v143;
      }
      return (char (*)[16])*(char (**)[16])a2;
    case 0x66:
    case 0x8a:
    case 0xae:
    case 0xe6:
    case 0xff:
      goto label_1055e2170;
    case 0x67:
      v190 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(*(char (**)[16])a2,a3);
      v154 = (char (*)[16])0x1091175a4;
      goto label_1055e24d0;
    case 0x68:
      goto label_1055e396c;
    case 0x6a:
    case 0x75:
      goto label_1055d1d84;
    case 0x6b:
      if (v137) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,a3,1,1,1);
        a3 = *(char (**)[16])a5[1];
      }
      (*a3)[*(long *)&(*a5)[8]] = '\x92';
      *(char **)a5[1] = &(*a3)[1];
      if (dat_11 != '\x02') {
        __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,2);
        if (*(unsigned long *)v81 == 2) {
          __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,0);
          if (*(unsigned long *)v81 != 2) {
            v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(long *)v81,v20);
            return v143;
          }
          v143 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(9,a5);
          if (v143)
            return v143;
          v143 = (char (*)[16])__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(0x29,a5); // return-dupe, tail-call
          return v143;
        }
        v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(long *)v81,v20);
        return v143;
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,2);
      goto label_1055e4d38;
    case 0x6c:
    case 0xeb:
      goto label_1055dfd74;
    case 0x6d:
label_1055e2938:
      v152 = (unsigned char)v154;
      if ((int)v154 == 2) {
        v142 = 0x10941475e;
        goto label_1055e2a2c;
      }
      *(unsigned long *)&(*a5)[9] = CONCAT17(v84[8],v84._1_7_);
      *(unsigned long *)&a5[1][1] = CONCAT17((char)v130,CONCAT16(v236,v84._9_6_));
      goto label_1055e2948;
    case 0x6e:
    case 0x97:
    case 0xa3:
      goto label_1055e1974;
    case 0x6f:
    case 0x98:
      goto label_1055df558;
    case 0x70:
    case 0x99:
    case 0xec:
    case 0xf0:
label_1055e3938:
      __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v154,1,a3);
      v192 = (char *)CONCAT17(v252,v114);
      v137 = CONCAT17(((char *)&v103)[7],CONCAT16(((char *)&v103)[6],CONCAT15(((char *)&v103)[5],CONCAT14(((char *)&v103)[4],CONCAT13(((char *)&v103)[3],CONCAT21(*(unsigned short *)((char *)&v103 + 1),(char)v103)))))) == 1;
      goto label_1055e3948;
    case 0x71:
    case 0x9a:
      goto label_1055e2558;
    case 0x72:
      *(unsigned __int128 *)v81 = ZEXT116(v152) << 0x40;
      *(unsigned int *)&v4[7] = dat_9;
      memcpy(&v4,&v17,7);
      *(unsigned int *)&v4[0xb] = dat_d;
      v4[0xf] = dat_11;
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v111,v97,4);
      v101 = (undefined8)CONCAT17(1,SUB87(v101,0));
      __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,1,(long)&v101 + 7);
      v143 = (char (*)[16])__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextB1a_NCINvXs4q_CshvfOvuTnwyl_21delta_remote_protocolNtB2N_9ActorUserNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0ECselsIFnXOfRf_12delta_remote(&v112,v97);
      memcpy(&v30,&v81,0x10);
      v149 = CONCAT44(v255,v112);
      v142 = CONCAT17(v109,CONCAT61(v257,v256));
      if (v149 != -1) { // branch-flip
        memcpy(&v81[1],&v258,7);
        v81[0] = v108;
        v20 = SUB168(*(unsigned __int128 *)v30,8);
        for (v162 = v162 + -5; v162; v162 = v162 + -1) {
          v143 = (char (*)[16])__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(1);
          if (v143) {
            *(char (**)[16])*a5 = v143;
            *(unsigned long *)&a5[3][8] = 0xffffffffffffffff;
            if (v149)
              v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,v149,1);
            goto label_1055d2754;
          }
        }
        *(unsigned int *)*a5 = v41;
        ((char *)&v243)[3] = (char)((unsigned int)v41 >> 0x18);
        *(unsigned int *)&(*a5)[3] = CONCAT22(v33,CONCAT11(v42,((char *)&v243)[3]));
        *(char (*)[8])a5[2] = v195;
        *(unsigned long *)&a5[2][8] = CONCAT71(v17,v152);
        *(unsigned long *)&(*a5)[7] = CONCAT17(v393,CONCAT16(v40,CONCAT15(v39,CONCAT14(v36,v147))));
        (*a5)[0xf] = (char)v241;
        v199 = CONCAT17(v161,CONCAT61(v38,v37)) | 0x101000100000000;
        v199 = (v199 & 0xff00ff00ff00ff00) >> 8 | (v199 & 0xff00ff00ff00ff) << 8;
        v199 = (v199 & 0xffff0000ffff0000) >> 0x10 | (v199 & 0xffff0000ffff) << 0x10;
        *(unsigned long *)a5[1] = 1;
        *(unsigned long *)&a5[1][8] = v199 >> 0x20 | v199 << 0x20;
        *(unsigned long *)v81 = SUB168(*(unsigned __int128 *)v30,0);
        v20 = SUB168(*(unsigned __int128 *)v30,8);
        *(char (**)[16])a5[3] = v20;
        *(long *)&a5[3][8] = v149;
        *(unsigned long *)a5[4] = v142;
        *(char (*)[8])&a5[4][8] = *(unsigned long *)v81;
      }
      else {
        *(unsigned long *)*a5 = v142;
        *(unsigned long *)&a5[3][8] = 0xffffffffffffffff;
label_1055d2754:
        if (v195)
          v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v84._1_7_,v84[0]),v195,1);
      }
      return v143;
    case 0x73:
      goto label_1055df570;
    case 0x74:
      goto label_1055dfd84;
    case 0x76:
      goto label_1055e3980;
    case 0x78:
      goto label_1055e1d38;
    case 0x79:
    case 0xaf:
    case 0xb3:
      goto label_1055dfd80;
    case 0x7a:
    case 0xb4:
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v154,*(char (**)[16])a2,a3);
      __RINvXs4r_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v92,1,&Stackffffffffffffffb8);
      v143 = (char (*)[16])__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19CreateWorktreeDeltaNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0ECselsIFnXOfRf_12delta_remote(v84,&v92);
      v92 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
      v275 = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
      if (v92 == (char (*)[16])0xfffffffffffffffd) goto label_1055e4a5c;
      *(unsigned long *)&a5[5][8] = CONCAT17(v129,v251);
      *(char (**)[16])a5[6] = v101;
      *(char **)&a5[6][8] = v111;
      *(unsigned long *)a5[7] = CONCAT17(((char *)&v103)[7],CONCAT16(((char *)&v103)[6],CONCAT15(((char *)&v103)[5],CONCAT14(((char *)&v103)[4],CONCAT13(((char *)&v103)[3],CONCAT21(*(unsigned short *)((char *)&v103 + 1),(char)v103))))));
      *(unsigned long *)&a5[7][8] = CONCAT17(v252,v114);
      *(unsigned long *)a5[8] = CONCAT17(v105,CONCAT16(v106,CONCAT51(v254,v253)));
      *(unsigned long *)&a5[1][8] = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
      *(unsigned long *)a5[2] = CONCAT44(v241,v122);
      *(unsigned long *)&a5[2][8] = CONCAT71(v113._0_7_,v116);
      *(unsigned long *)a5[3] = CONCAT17(v128,CONCAT61(v242,v110));
      *(unsigned long *)&a5[3][8] = CONCAT44(v243,v127);
      *(unsigned long *)a5[4] = CONCAT17(v247,CONCAT43(v246,CONCAT21(v245,v244)));
      *(unsigned long *)&a5[8][8] = CONCAT44(v255,v112);
      *(unsigned long *)&a5[4][8] = CONCAT17(v248,v121);
      *(unsigned long *)a5[5] = CONCAT17(v250,v249._0_7_);
      v142 = 0x8000000000000008;
      goto label_1055e4240;
    case 0x7b:
    case 0x93:
    case 0xb5:
    case 199:
    case 0xca:
    case 0xe1:
    case 0xfc:
      goto label_1055e3148;
    case 0x7c:
    case 0xfd:
      memset(&v113,0xff,7);
      v116 = 0xff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      dat_2 = (undefined7)((unsigned long)v143 >> 8);
      dat_1 = SUB81(v143,0);
      dat_9 = 2;
      dat_9 = CONCAT31(dat_a,2);
      return v143;
    case 0x7d:
      goto label_1055e3d70;
    case 0x7e:
      goto label_1055df964;
    case 0x7f:
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&(*v154)[1],&v121,1);
      v143 = (char (*)[16])__RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v20,1,&Stackffffffffffffffa0);
      if ((char)v20 != '\x01') {
        *(unsigned int *)&(*a5)[9] = *(unsigned int *)((char *)&v20 + 1);
        *(unsigned int *)&(*a5)[0xc] = ((unsigned int *)&v20)[1];
        (*a5)[8] = '\x02';
        *(unsigned long *)a5[1] = CONCAT71(v84._1_7_,v84[0]);
        a5[1][8] = v84[8];
        return v143;
      }
      v190 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
      v154 = (char (*)[16])0x109117000;
      goto label_1055e2170;
    case 0x82:
    case 200:
      goto label_1055e257c;
    case 0x83:
      goto label_1055e0d8c;
    case 0x86:
    case 0xe2:
label_1055e2948:
      *(unsigned long *)&a5[1][8] = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
      *(char (**)[16])*a5 = v190;
label_1055e2954:
      (*a5)[8] = v152;
      return (char (*)[16])*(char (**)[16])a2;
    case 0x87:
    case 0xe3:
      v143 = (char (*)[16])(*v151)(*(char (**)[16])a2,a3,a4); // return-dupe, jump-as-call
      return v143;
    case 0x88:
    case 0xe4:
      v113._0_7_ = 0x1091151;
      v116 = 0x2a;
      v128 = 0;
      v242 = 0x1056540;
      v110 = 0x1c;
      goto label_1055ded4c;
    case 0x8b:
      v143 = (char (*)[16])__RINvCscrEF41KkH36_9versioned17read_enum_variantRShECselsIFnXOfRf_12delta_remote();
      if ((char)(v197 >> 0x28) == '\x02') {
        *(unsigned long *)*a5 = v200;
        goto label_1055e2880;
      }
      v393 = v197 >> 0x20;
      v81[7] = v393;
      v35 = (undefined3)((unsigned int)dat_9 >> 8); // branch-flip
      v168 = (char)dat_9;
      if (v393) {
        if ((v393 == '\x01') && (!(v197 & 0x10000000000))) {
          if (dat_1 == 1) {
            v250 = dat_11;
            *(unsigned int *)&v249[3] = dat_d;
            memcpy(&v249,&v35,3);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&Stackffffffffffffffa1,&v121,1);
          }
          v154 = (char (*)[16])&v20;
          a3 = (char (*)[16])&Stackffffffffffffffa0;
          goto label_1055e2980;
        }
      }
      else if (!(v197 & 0x10000000000)) {
        if (dat_1 == 1) {
          v250 = dat_11;
          *(unsigned int *)&v249[3] = dat_d;
          memcpy(&v249,&v35,3);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&Stackffffffffffffffa1,&v121,0);
        }
        *(char (**)[16])a2 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v20,1,&Stackffffffffffffffa0);
        v154 = (char (*)[16])(unsigned long)v84[0];
        v190 = v20;
        goto label_1055e2938;
      }
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v122,0x10935f570,&Stackffffffffffffffa0);
      *(char (**)[16])a2 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECselsIFnXOfRf_12delta_remote(&v122);
      *(char (*)[8])*a5 = *(char (**)[16])a2;
      v152 = 0xff;
      goto label_1055e2954;
    case 0x8c:
    case 0xe8:
      v20 = (char (*)[16])0x1e;
      *(unsigned long *)v81 = 0x109117ae2;
      goto label_1055df548;
    case 0x8d:
    case 0xe9:
      goto label_1055ce960;
    case 0x8e:
label_1055e2544:
      *(unsigned long *)v97 = (char[8])v154;
      v144 = &v104;
label_1055e254c:
      *(char (**)[16])a2 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v144,v97);
label_1055e2554:
      *(char (*)[8])*a5 = *(char (**)[16])a2;
label_1055e2558:
      (*a5)[8] = '\x02';
      return (char (*)[16])*(char (**)[16])a2;
    case 0x8f:
    case 0xbf:
      goto label_1055e2190;
    case 0x92:
      goto label_1055e3580;
    case 0x94:
    case 0xcb:
      goto label_1055dfd8c;
    case 0x95:
    case 0xcc:
      goto label_1055ce97c;
    case 0x9b:
      goto label_1055d1d6c;
    case 0x9c:
      goto label_1055ded74;
    case 0x9e:
      if ((*(char (*)[16])*(char (**)[16])a2)[8] != '\xff') {
        v142 = *(unsigned long *)&(*(char (*)[16])*(char (**)[16])a2)[8];
        v150 = *(unsigned long *)*(char (*)[16])((long)*(char (**)[16])a2 + 0x10);
        v206 = *(unsigned long *)&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x10))[8];
        *(unsigned long *)*v154 = *(unsigned long *)*(char (*)[16])*(char (**)[16])a2;
        *(unsigned long *)&(*v154)[8] = v142;
        *(unsigned long *)v154[1] = v150;
        *(unsigned long *)&v154[1][8] = v206;
        v142 = *(unsigned long *)&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x20))[8];
        v150 = *(unsigned long *)*(char (*)[16])((long)*(char (**)[16])a2 + 0x30);
        v206 = *(unsigned long *)&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x30))[8];
        *(unsigned long *)v154[2] = *(unsigned long *)*(char (*)[16])((long)*(char (**)[16])a2 + 0x20);
        *(unsigned long *)&v154[2][8] = v142;
        *(unsigned long *)v154[3] = v150;
        *(unsigned long *)&v154[3][8] = v206;
        return (char (*)[16])*(char (**)[16])a2;
      }
      v132 = (char *)v117;
      v233 = 1;
      v189 = *(char (**)[16])*(char (*)[16])*(char (**)[16])a2;
      goto label_1055df868;
    case 0x5f:
      v149 = *(long *)a5[1];
      if (*(long *)*a5 == v149) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,v149,1,1,1);
        v149 = *(long *)a5[1];
      }
      *(char *)(*(long *)&(*a5)[8] + v149) = 0x92;
      v149 += 1;
      *(long *)a5[1] = v149;
      if (*(long *)*a5 == v149) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,v149,1,1,1);
        v149 = *(long *)a5[1];
      }
      *(char *)(*(long *)&(*a5)[8] + v149) = 0x12;
      v149 += 1;
      *(long *)a5[1] = v149;
      if (*(long *)*a5 == v149) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(a5,v149,1,1,1);
        v149 = *(long *)a5[1];
      }
      *(char *)(*(long *)&(*a5)[8] + v149) = 0x92;
      *(long *)a5[1] = v149 + 1;
      v143 = (char (*)[16])__RINvXs2F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15ScratchBufferIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(9,a5);
      if (!v143) {
        v143 = (char (*)[16])__RINvXsA_CscrEF41KkH36_9versionedSINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorENtB6_16VersionedUnsized16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(CONCAT71(dat_2a,dat_29) + 0x10,CONCAT71(dat_32,dat_31),a5); // tail-call
        return v143;
      }
      return v143;
    case 0x9f:
    case 0xd5:
      v122._1_3_ = SUB43(v147,1);
      *(unsigned long *)&a5[2][1] = CONCAT17(v116,CONCAT43(v153,SUB43(v122,1)));
      *(unsigned long *)&a5[2][9] = CONCAT17(v110,v113._0_7_);
      *(unsigned long *)&a5[3][1] = CONCAT17((char)v127,CONCAT16(v128,v242));
      *(unsigned long *)&a5[3][9] = CONCAT17(v393,CONCAT43(v243,SUB43(v127,1)));
      *(unsigned long *)a5[4] = CONCAT17(v168,CONCAT43(v41,CONCAT21(v33,v393)));
      *(unsigned long *)*a5 = 0x8000000000000002;
      *(char (**)[16])&(*a5)[8] = v154;
      a5[1][0] = '*';
      return (char (*)[16])*(char (**)[16])a2;
    case 0xa0:
      goto label_1055e196c;
    case 0xa1:
      goto label_1055ded70;
    case 0xa2:
    case 0xa9:
    case 0xba:
    case 0xf6:
      a5 = *(char (**)[16])&(*(char (*)[16])*(char (**)[16])a2)[8];
      v192 = *(char **)*(char (*)[16])((long)*(char (**)[16])a2 + 0x10);
      goto label_1055ce948;
    case 0xa4:
    case 0xbb:
    case 0xfe:
      dat_2 = v17;
      dat_1 = v37;
      return (char (*)[16])*(char (**)[16])a2;
    case 0xa6:
      goto label_1055df594;
    case 0xa7:
label_1055dfd48:
      v137 = v164 == (char (*)[16])0xffffffffffffffff;
label_1055dfd4c:
      if (!v137) {
        *(unsigned __int128 *)v8 = *(char (*)[16])((long)*(char (**)[16])a2 + 0x20);
        *(unsigned __int128 *)v29 = *(char (*)[16])((long)*(char (**)[16])a2 + 0x30);
label_1055dfd54:
        v154[2] = *(unsigned __int128 *)v8;
        v154[3] = *(unsigned __int128 *)v29;
        v142 = *(unsigned long *)&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x40))[8];
        *(unsigned long *)v154[4] = *(unsigned long *)*(char (*)[16])((long)*(char (**)[16])a2 + 0x40);
        *(unsigned long *)&v154[4][8] = v142;
        *(unsigned __int128 *)v29 = *(char (*)[16])*(char (**)[16])a2;
        *(unsigned __int128 *)v8 = *(char (*)[16])((long)*(char (**)[16])a2 + 0x10);
label_1055dfd64:
        *v154 = *(unsigned __int128 *)v29;
        v154[1] = *(unsigned __int128 *)v8;
        return (char (*)[16])*(char (**)[16])a2;
      }
label_1055dfd6c:
      v133 = v117;
      v233 = 1;
label_1055dfd74:
      *(char **)&v133[0x70] = v203;
      *(unsigned long *)&v133[0x78] = v202;
      v134 = v133;
label_1055dfd7c:
      a5 = *(char (**)[16])&(*(char (*)[16])*(char (**)[16])a2)[8];
      v135 = v134;
label_1055dfd80:
      v164 = (char (*)[16])0x109117000;
      v136 = v135;
label_1055dfd84:
      v164 = (char (*)[16])&v164[0xae][2];
      v166 = (char (*)[16])0x1e;
      v141 = (unsigned long *)v136;
label_1055dfd8c:
      *v141 = (unsigned long)v164;
      v141[1] = (unsigned long)v166;
      v141[6] = (unsigned long)v141;
      v141[7] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v141[2],0x109415c12,&v141[6]);
      v141[5] = (unsigned long)a5;
      v141[6] = 0xffffffffffffffff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v141[2],&v141[6]);
      *(unsigned long *)*v154 = 0xffffffffffffffff;
      *(char (**)[16])&(*v154)[8] = v143;
      return v143;
    case 0xad:
label_1055e2980:
      v143 = (char (*)[16])__RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v154,1,a3);
      if ((char)v20 != '\x01') {
        *(unsigned int *)&(*a5)[9] = *(unsigned int *)((char *)&v20 + 1);
        *(unsigned int *)&(*a5)[0xc] = ((unsigned int *)&v20)[1];
        (*a5)[8] = '\x02';
        *(unsigned long *)a5[1] = CONCAT71(v84._1_7_,v84[0]);
        a5[1][8] = v84[8];
        return v143;
      }
      v190 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
      v142 = 0x109414719;
label_1055e2a2c:
      v247 = 0;
      v246 = 0;
      v245 = 0;
      v244 = 0x21;
      v243 = 1;
      v127 = 0x91175ea;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v121,v142,&Stackffffffffffffffa0);
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v121,&Stackffffffffffffffa0);
      *(char (**)[16])*a5 = v143;
label_1055e2880:
      (*a5)[8] = '\xff';
      return v143;
    case 0xb0:
      goto label_1055e1834;
    case 0xb1:
      goto label_1055e1d58;
    case 0xb8:
      goto label_1055e3188;
    case 0xb9:
    case 0xf5:
      goto label_1055dfd6c;
    case 0xbc:
      v149 = 0x20;
      do {
        v143 = (char (*)[16])__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v192,a5);
        if (v143)
          return v143;
        v192 = &v192[0x20];
        v149 -= 0x20;
      } while (v149);
      v149 = CONCAT17(dat_18,CONCAT61(dat_12,dat_11));
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,v149);
      if (*(unsigned long *)v81 != 2) {
        v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(unsigned long *)v81,v20); // tail-call
        return v143;
      }
      if (!v149)
        return NULL;
      v146 = CONCAT44(dat_d,dat_9);
      v149 *= 0x110;
      do {
        v143 = (char (*)[16])__RINvXs3z_NtCs3D23YHuNlAj_7deltadb7historyNtB7_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v146,a5);
        if (v143)
          return v143;
        v146 += 0x110;
        v149 -= 0x110;
      } while (v149);
      return NULL;
    case 0xbd:
      goto label_1055e156c;
    case 0xbe:
    case 0xfa:
label_1055e256c:
      (*a5)[8] = '\x02';
label_1055e2574:
      if ((char (*)[16])0x2 <= v143)
        return (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(1,(long)v143 * 0x20,8);
label_1055e257c:
      return (char (*)[16])*(char (**)[16])a2;
    case 0xc0:
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
      dat_d = (unsigned int)((unsigned long)v143 >> 0x20);
      dat_9 = SUB84(v143,0);
      dat_1 = v44;
      dat_2 = v45;
      return v143;
    case 0xc2:
    case 0xf1:
      v190 = *(char (**)[16])*(char (*)[16])*(char (**)[16])a2;
      if (v190 == (char (*)[16])0xffffffffffffffff) {
        dat_1 = v37;
        dat_2 = v17;
        return (char (*)[16])*(char (**)[16])a2;
      }
      a5 = *(char (**)[16])&(*(char (*)[16])*(char (**)[16])a2)[8];
      v192 = *(char **)*(char (*)[16])((long)*(char (**)[16])a2 + 0x10);
      if (v192) {
        v194 = &a5[2];
        goto label_1055e0968;
      }
label_1055e0998:
      if (v190) {
        v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5,(long)v190 * 0x68,8); // tail-call
        return v143;
      }
      return (char (*)[16])*(char (**)[16])a2;
    case 0xc3:
label_1055df868:
      *v132 = (unsigned long)0x109117ae2;
      v132[1] = 0x1e;
      v132[6] = (unsigned long)v132;
      v132[7] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v132[2],0x109415718,&v132[6]);
      v132[5] = (unsigned long)v189;
      v132[6] = 0xffffffffffffffff;
      v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v132[2],&v132[6]);
      *(char (**)[16])*v154 = v143;
      (*v154)[8] = '\xff';
      return v143;
    case 0xc9:
label_1055e357c:
      if ((bool)v138) {
label_1055e3580:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(1,(long)v143 * 0x20,8);
      }
      v151 = *(void **)(CONCAT17(v236,CONCAT61(v84._9_6_,v84[8])) + 0x20);
      return (char (*)[16])(*v151)(*(unsigned long *)v81,CONCAT71(v84._1_7_,v84[0]),v20);
    case 0xce:
      goto label_1055e3d84;
    case 0xcf:
      goto label_1055e217c;
    case 0xd2:
    case 0xd6:
      goto label_1055ce96c;
    case 0xd3:
      goto label_1055e2188;
    case 0xd4:
      goto label_1055e2160;
    case 0xd7:
      goto label_1055dfd4c;
    case 0xd8:
      goto label_1055df584;
    case 0xd9:
      dat_1 = v37;
      __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECselsIFnXOfRf_12delta_remote(v154,a3);
      if (v102[0] != 0xff) {
        dat_92 = v102[1];
        dat_93 = v102[2];
        v97[3] = v261;
        v97[0] = v102[0];
        *(unsigned int *)&v97[4] = v262;
        v115 = (void *)v98;
        v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(v97);
        *(unsigned long *)*a5 = 0xfffffffffffffffe;
        *(char (**)[16])&(*a5)[8] = v143;
        return v143;
      }
      v196 = (char (*)[16])(unsigned long)v262;
      v154 = (char (*)[16])0xff;
      *(char (**)[16])a2 = (char[8])a3;
      v164 = v163;
      v166 = v165;
      v170 = v171;
      v178 = v180;
label_1055d1d6c:
      v199 = 0xfffffffffffffffe;
      v128 = 0xff;
      v242 = 0xffffffffffff;
      v110 = 0xfe;
      if (!(int)v196) {
        v146 = -1;
        v194 = (char (*)[16])0xffffffffffffffff;
        v149 = -1;
        v20 = v187;
        goto label_1055d1f1c;
      }
      if (!*(unsigned long *)&v83[8]) {
        v164 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECselsIFnXOfRf_12delta_remote("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_1055d2138:
        v194 = (char (*)[16])0xffffffffffffffff;
        memset(&v113,0xff,7);
        v116 = 0xfe;
label_1055d21c4:
        *(unsigned long *)*a5 = 0xfffffffffffffffe;
        *(char (**)[16])&(*a5)[8] = v164;
label_1055d21cc:
        if (v194 != (char (*)[16])0xffffffffffffffff) {
          if (v192) {
            v141 = &((unsigned long *)v20)[6];
            do {
              if (v141[1])
                v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v141[2],v141[1],1);
              if (v141[4])
                v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v141[5],v141[4],1);
              if (2 <= (unsigned long)v141[-4])
                v164 = (char (*)[16])(**(void **)(v141[-3] + 0x20))(*v141,v141[-2],v141[-1]);
              v141 = &v141[0xe];
              v192 = &v192[-1];
            } while (v192);
          }
          if (v194)
            v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(long)v194 * 0x70,0x10);
        }
        if (CONCAT71(v113._0_7_,v116) == 3) {
          v206 = CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
          v151 = *(void **)(CONCAT44(v241,v122) + 0x20);
          v142 = CONCAT71(v84._1_7_,v84[0]);
          v150 = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
          return (char (*)[16])(*v151)(v142,v206,v150);
        }
        return v164;
      }
      v154 = *(unsigned long *)&v83[8];
      v164 = (char (*)[16])*(unsigned long *)v83;
label_1055d1d84:
      v153 = (unsigned int)v196;
      if ((*v164)[0] != '\xc0') { // branch-flip
        v139 = dat_1 == 1;
        if (v139) {
          dat_a0 = dat_11;
          dat_9a = CONCAT42(dat_d,(short)((unsigned int)dat_9 >> 0x10));
          v168 = (char)((unsigned int)dat_9 >> 8);
          dat_98 = (char)dat_9;
          dat_94 = (unsigned int)((undefined7)dat_2 >> 0x18);
          dat_92 = (unsigned short)((undefined7)dat_2 >> 8);
          dat_91 = (char)dat_2;
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v101 + 5,v97,0);
        }
        v101._0_5_ = CONCAT14(v139,*(unsigned int *)&v101);
        *(char (**)[16])a2 = (char (*)[16])__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCshvfOvuTnwyl_21delta_remote_protocol16ThreadVisibilityENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v102,v143,(long)&v101 + 4);
        v176 = CONCAT44(v262,CONCAT13(v261,CONCAT21(*(unsigned short *)&v102[1],v102[0])));
        if (v176 == -2) {
          v107 = (char *)0x109117cb8;
          v390 = (char *)0x36;
          v145 = &v107;
          v115 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v104,0x109416334,v97);
          v389 = v98;
          *(unsigned long *)v97 = 0xffffffffffffffff;
          v164 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v104,v97);
          goto label_1055d2138;
        }
        v166 = v156;
        v170 = v98;
        v190 = v98;
        v178 = v131;
        v182 = (char (*)[16])v100;
        v183 = v263;
        v187 = v188;
        v164 = v188;
        if (v153 == 1) goto label_1055d1da4;
label_1055d1e24:
        v241 = (unsigned long)v170 >> 0x20;
        v122 = SUB84(v170,0);
        v113._0_7_ = SUB87((unsigned long)v176 >> 8,0);
        v116 = v176;
        v236 = (char)((unsigned long)v182 >> 0x38);
        v84._9_6_ = SUB86((unsigned long)v182 >> 8,0);
        v84[8] = (unsigned char)v182;
        v240 = (unsigned long)v178 >> 0x38;
        v239 = (char)((unsigned long)v178 >> 0x30);
        v238 = (unsigned long)v178 >> 0x28;
        v237 = (char)((unsigned long)v178 >> 0x20);
        v130 = SUB84(v178,0);
        v84._1_7_ = SUB87((unsigned long)v183 >> 8,0);
        v84[0] = (unsigned char)v183;
        if (!*(unsigned long *)&v83[8]) {
          v164 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECselsIFnXOfRf_12delta_remote("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
          v194 = (char (*)[16])0xffffffffffffffff;
          goto label_1055d21c4;
        }
        if (*(char *)*(unsigned long *)v83 != '\xc0') { // branch-flip
          v139 = dat_1 == 1;
          if (v139) {
            dat_a0 = dat_11;
            dat_9a = CONCAT42(dat_d,(short)((unsigned int)dat_9 >> 0x10));
            v168 = (char)((unsigned int)dat_9 >> 8);
            dat_98 = (char)dat_9;
            dat_94 = (unsigned int)((undefined7)dat_2 >> 0x18);
            dat_92 = (unsigned short)((undefined7)dat_2 >> 8);
            dat_91 = (char)dat_2;
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v103 + 6,v97,1);
          }
          v164 = (char (*)[16])__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtCshvfOvuTnwyl_21delta_remote_protocol18SharedThreadMemberENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(&v104,v143,(long)&v103 + 5);
          if (v104 == (char (*)[16])0xffffffffffffffff) {
            v107 = (char *)0x109117cb8;
            v390 = (char *)0x36;
            v145 = &v107;
            v115 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v102,0x10941627c,v97);
            v100 = (void *)v388;
            v194 = (char (*)[16])0xffffffffffffffff;
            *(unsigned long *)v97 = 0xffffffffffffffff;
            v164 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v102,v97);
            goto label_1055d21c4;
          }
          v190 = (char (*)[16])CONCAT44(v241,v122);
          v176 = CONCAT71(v113._0_7_,v116);
          v194 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
          v178 = (char (*)[16])CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
          v154 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
        }
        else {
          *(char (**)[16])&v83[8] = (char (*)[16])((long)*(unsigned long *)&v83[8] + -1);
          *(unsigned long *)v83 = (unsigned long)(*(unsigned long *)v83 + 1);
          v194 = (char (*)[16])0xffffffffffffffff;
        }
        if (3 <= v153) { // branch-flip
          *(unsigned long *)&v83[8] = SUB168(*(unsigned __int128 *)v30,8);
          if (!*(unsigned long *)&v83[8]) {
            v164 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECselsIFnXOfRf_12delta_remote("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
            goto label_1055d21c4;
          }
          *(unsigned long *)v83 = SUB168(*(unsigned __int128 *)v30,0);
          if (*(char *)*(unsigned long *)v83 != '\xc0') { // branch-flip
            v139 = dat_1 == 1;
            if (v139) {
              dat_9a = CONCAT42(dat_d,(short)((unsigned int)dat_9 >> 0x10));
              v168 = (char)((unsigned int)dat_9 >> 8);
              dat_98 = (char)dat_9;
              dat_94 = (unsigned int)((undefined7)dat_2 >> 0x18);
              dat_92 = (unsigned short)((undefined7)dat_2 >> 8);
              dat_91 = (char)dat_2;
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v105,v97,2);
            }
            __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBz_6string6StringENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,v143,&v106);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB1f_6string6StringENtB5_5ErrorEINtB5_7ContextB1a_B24_E12with_contextB1H_NCINvXs4Z_CshvfOvuTnwyl_21delta_remote_protocolNtB35_31GetSharedThreadSettingsResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0ECselsIFnXOfRf_12delta_remote(v102,v97);
            v146 = CONCAT44(v262,CONCAT13(v261,CONCAT21(*(unsigned short *)&v102[1],v102[0])));
            v164 = v98;
            if (v146 == -1) goto label_1055d21c4;
            v190 = (char (*)[16])CONCAT44(v241,v122);
            v176 = CONCAT71(v113._0_7_,v116);
            v154 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
            v178 = (char (*)[16])CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
            v164 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
          }
          else {
            *(char (**)[16])&v83[8] = (char (*)[16])((long)*(unsigned long *)&v83[8] + -1);
            *(unsigned long *)v83 = (unsigned long)(*(unsigned long *)v83 + 1);
            v146 = -1;
          }
          if (v153 != 3) {
            v20 = SUB168(*(unsigned __int128 *)v30,8);
            *(unsigned long *)v81 = *(char (**)[16])a2;
            v164 = (char (*)[16])__RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECselsIFnXOfRf_12delta_remote(v97,v143);
            if (v97[0] == '\x01') {
              *(unsigned long *)*a5 = 0xfffffffffffffffe;
              *(void **)&(*a5)[8] = v115;
label_1055d2084:
              if (v146 != -1) {
                if (v201) {
                  v141 = (unsigned long *)((long)*(unsigned long *)v81 + 8);
                  do {
                    if (v141[-1])
                      v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v141,v141[-1],1);
                    v141 = &v141[3];
                    v201 = (char (*)[16])&v201[-1][0xf];
                  } while (v201);
                }
                if (v146)
                  v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v81,v146 * 0x18,8);
              }
              goto label_1055d21cc;
            }
            v166 = (char (*)[16])(unsigned long)v97[1];
            if (!(v97[1] & 1)) {
              v139 = dat_1 == 1;
              if (v139) {
                dat_a0 = dat_11;
                dat_9a = CONCAT42(dat_d,(short)((unsigned int)dat_9 >> 0x10));
                v168 = (char)((unsigned int)dat_9 >> 8);
                dat_98 = (char)dat_9;
                dat_94 = (unsigned int)((undefined7)dat_2 >> 0x18);
                dat_92 = (unsigned short)((undefined7)dat_2 >> 8);
                dat_91 = (char)dat_2;
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v108,v97,3);
              }
              __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCshvfOvuTnwyl_21delta_remote_protocol24SharedThreadOrganizationENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,v143,&v109);
              v164 = (char (*)[16])__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtCshvfOvuTnwyl_21delta_remote_protocol24SharedThreadOrganizationENtB5_5ErrorEINtB5_7ContextB1a_B2A_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs4Z_B1y_NtB1y_31GetSharedThreadSettingsResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0ECselsIFnXOfRf_12delta_remote(v102,v97);
              v199 = CONCAT44(v262,CONCAT13(v261,CONCAT21(*(unsigned short *)&v102[1],v102[0])));
              if (v199 == 0xfffffffffffffffe) {
                *(unsigned long *)*a5 = 0xfffffffffffffffe;
                *(char (**)[16])&(*a5)[8] = v98;
                goto label_1055d2084;
              }
              dat_6a = (undefined7)((unsigned long)dat_19 >> 8);
              dat_69 = (char)dat_19;
              dat_62 = (undefined7)(CONCAT17(dat_18,CONCAT61(dat_12,dat_11)) >> 8);
              dat_61 = dat_11;
              dat_7c = (undefined5)((undefined7)dat_2a >> 0x10);
              dat_7a = SUB72(dat_2a,0);
              dat_79 = dat_29;
              dat_71 = dat_21;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionIBC_NtCshvfOvuTnwyl_21delta_remote_protocol24SharedThreadOrganizationEEECselsIFnXOfRf_12delta_remote(&v110);
              v128 = (char)(v262 >> 0x18);
              v242 = (undefined6)(v199 >> 8);
              v110 = v102[0];
              v243 = (unsigned int)((unsigned long)v98 >> 0x20);
              v127 = (unsigned int)v98;
              memcpy(&v10[1],&dat_62,7);
              v10[0] = dat_61;
              v10[8] = dat_69;
              memcpy(&v10[9],&dat_6a,7);
              v248 = (char)((undefined7)dat_6a >> 0x30);
              v121 = SUB167(*(unsigned __int128 *)v10,8);
              v168 = (char)((undefined7)dat_62 >> 0x30);
              v147 = (unsigned int)((undefined7)dat_62 >> 0x10);
              v33 = (unsigned short)dat_62;
              v250 = (unsigned long)dat_71 >> 0x38;
              v249._0_7_ = SUB87(dat_71,0);
              v129 = (char)((undefined5)dat_7c >> 0x20);
              v251 = (undefined7)CONCAT53(dat_7c,CONCAT21(dat_7a,dat_79));
              v166 = v159;
              v198 = v98;
            }
            v190 = (char (*)[16])CONCAT44(v241,v122);
            v176 = CONCAT71(v113._0_7_,v116);
            v182 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
            v178 = (char (*)[16])CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
            v183 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
            *(unsigned long *)a2 = *(unsigned long *)v81;
            if (5 <= v153) {
              v162 = v153 - 4;
              do {
                v164 = (char (*)[16])__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(v143);
                if (v164) {
                  *(unsigned long *)*a5 = 0xfffffffffffffffe;
                  *(char (**)[16])&(*a5)[8] = v164;
                  if (v199 <= 0xfffffffffffffffd) {
                    if (v199)
                      v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v199,1);
                    if (CONCAT17(v248,v121))
                      v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v250,v249._0_7_),CONCAT17(v248,v121),1);
                  }
                  goto label_1055d2084;
                }
                v162 -= 1;
              } while (v162);
              v190 = (char (*)[16])CONCAT44(v241,v122);
              v176 = CONCAT71(v113._0_7_,v116);
              v182 = (char (*)[16])CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
              v178 = (char (*)[16])CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130))));
              v183 = (char (*)[16])CONCAT71(v84._1_7_,v84[0]);
              *(unsigned long *)a2 = *(unsigned long *)v81;
              v166 = v160;
            }
          }
        }
        else {
          v146 = -1;
        }
      }
      else {
        v166 = (char (*)[16])&v154[-1][0xf];
        *(unsigned long *)&v83[8] = v166;
        *(unsigned long *)v83 = (unsigned long)&(*v164)[1];
        v176 = -2;
        v190 = v170;
        v164 = v187;
        if (v153 != 1) goto label_1055d1e24;
label_1055d1da4:
        v20 = v164;
        v146 = -1;
        v194 = (char (*)[16])0xffffffffffffffff;
      }
      v170 = v166;
      v164 = v166;
      v154 = v166;
      if (v176 != -2) {
        v170 = v183;
        v166 = v182;
        v164 = v178;
        v154 = v190;
      }
      v149 = -1;
      if (v176 != -2)
        v149 = v176;
label_1055d1f1c:
      v139 = v194 != (char (*)[16])0xffffffffffffffff;
      v143 = NULL;
      if (v139)
        v143 = v194;
      v194 = (char (*)[16])0x10;
      if (v139)
        v194 = v20;
      v203 = NULL;
      if (v139)
        v203 = v192;
      v139 = v146 != -1;
      v176 = 0;
      if (v139)
        v176 = v146;
      v190 = (char (*)[16])0x8;
      if (v139)
        v190 = (char (*)[16])*(char (**)[16])a2;
      v178 = NULL;
      if (v139)
        v178 = v201;
      if (v199 != 0xfffffffffffffffe) { // branch-flip
        dat_32 = (undefined7)(CONCAT44(v243,v127) >> 8);
        dat_31 = (char)v127;
        dat_40 = v247;
        dat_3a = (undefined6)(CONCAT43(v246,CONCAT21(v245,v244)) >> 8);
        dat_39 = v244;
        dat_48 = v248;
        dat_42 = (undefined6)((undefined7)v121 >> 8);
        dat_41 = (char)v121;
        dat_50 = v250;
        dat_4a = SUB76(v249._0_7_,1);
        dat_49 = SUB71(v249._0_7_,0);
        v270 = (unsigned int)(CONCAT17(v129,v251) >> 0x20);
        v269 = (unsigned int)v251;
      }
      else {
        v199 = 0xffffffffffffffff;
      }
      *(long *)*a5 = v149;
      *(char (**)[16])&(*a5)[8] = v154;
      *(char (**)[16])a5[1] = v164;
      *(char (**)[16])&a5[1][8] = v166;
      *(char (**)[16])a5[2] = v170;
      *(char (**)[16])&a5[2][8] = v143;
      *(char (**)[16])a5[3] = v194;
      *(char **)&a5[3][8] = v203;
      *(long *)a5[4] = v176;
      *(char (**)[16])&a5[4][8] = v190;
      *(char (**)[16])a5[5] = v178;
      *(unsigned long *)&a5[5][8] = v199;
      *(unsigned long *)a5[6] = CONCAT71(dat_32,dat_31);
      *(unsigned long *)&a5[6][8] = CONCAT17(dat_40,CONCAT61(dat_3a,dat_39));
      *(unsigned long *)a5[7] = CONCAT17(dat_48,CONCAT61(dat_42,dat_41));
      *(unsigned long *)&a5[7][8] = CONCAT17(dat_50,CONCAT61(dat_4a,dat_49));
      *(unsigned long *)a5[8] = CONCAT44(v270,v269);
      return v178;
    case 0xdb:
      goto label_1055e3964;
    case 0xdc:
label_1055e3538:
      *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x90))[0xf] = CONCAT71(v121,v247);
      v267 = (undefined5)(CONCAT17(v240,CONCAT16(v239,CONCAT15(v238,CONCAT14(v237,v130)))) >> 0x18);
      v99 = (undefined3)v130;
      v268 = (char (*)[16])CONCAT44(v241,v122);
label_1055e3548:
      v123 = v143;
      v131 = v196;
      v393 = (char)v201;
      v270 = SUB74(v113._0_7_,3);
      v269 = (unsigned int)CONCAT71(v113._0_7_,v116);
      v142 = CONCAT71(v84._1_7_,v84[0]);
      v150 = CONCAT17(v236,CONCAT61(v84._9_6_,v84[8]));
label_1055e34d8:
      *(char **)*a5 = v192;
      (*a5)[8] = v393;
      *(unsigned long *)&(*a5)[9] = *(unsigned long *)v14;
      *(unsigned long *)&a5[1][1] = *(unsigned long *)&v14[8];
      *(unsigned long *)&a5[1][8] = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x90))[0xf];
      *(unsigned long *)a5[2] = v150;
      *(unsigned long *)&a5[2][8] = v142;
      *(char (**)[16])a5[3] = v20;
      *(char (*)[8])&a5[3][8] = *(unsigned long *)v81;
      *(char (**)[16])a5[4] = v131;
      *(unsigned long *)&a5[4][8] = CONCAT53(v267,v99);
      *(char (**)[16])a5[5] = v268;
      *(unsigned long *)&a5[5][8] = CONCAT44(v270,v269);
      *(char (**)[16])a5[6] = v123;
      *(char (**)[16])&a5[6][8] = v194;
      *(unsigned int *)a5[7] = 1;
      return (char (*)[16])*(char (**)[16])a2;
    case 0xf4:
      dat_1 = v37;
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v154);
      v152 = (*a5)[0];
      if (2 <= v152) { // branch-flip
        if (v152 == 2)
          return a5;
      }
      else if (v152) {
        a3 = *(char (**)[16])a5[1];
        v151 = *(void **)(*(long *)&(*a5)[8] + 0x20);
        a4 = *(char (**)[16])&a5[1][8];
        *(char (**)[16])a2 = *(char (*)[8])a5[2];
        v143 = (char (*)[16])(*v151)(*(char (**)[16])a2,a3,a4);
        return v143;
      }
      v143 = (char (*)[16])&(*a5)[8];
      v149 = **(long **)*v143;
      **(long **)*v143 = v149 + -1;
      LORelease();
      if (v149 == 1) {
        DataMemoryBarrier(2,1);
        v143 = (char (*)[16])__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v143); // tail-call
        return v143;
      }
      return v143;
    case 0xf7:
      goto label_1055e314c;
    case 0xf8:
      goto label_1055e1d70;
    
  }
  if (2 <= dat_109a3e0f8) {
    v142 = *(unsigned long *)&(*(char (*)[16])*(char (**)[16])a2)[8];
    v364 = (unsigned int)((unsigned long)*(unsigned long *)*(char (*)[16])*(char (**)[16])a2 >> 0x20);
    v82 = SUB84(*(unsigned long *)*(char (*)[16])*(char (**)[16])a2,0);
    *(unsigned long *)&v86[8] = (unsigned long)__RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v86 = (unsigned long)&v82;
    *(unsigned long *)&v32[8] = 0;
    *(unsigned long *)v32 = *(unsigned long *)&v85[8];
    *(unsigned __int128 *)v85 = *(unsigned __int128 *)v32 << 0x40;
    v335 = 0x14;
    v151 = (void *)v86;
    v337 = 0x109413989;
    *(unsigned __int128 *)v83 = ZEXT816(0x10911519f) << 0x40;
    *(unsigned long *)&v333[8] = dat_107bba668;
    *(unsigned long *)v333 = dat_107bba660;
    *(unsigned long *)&v95[8] = dat_107bba670;
    *(unsigned long *)v95 = (unsigned long)"crates/delta_remote/src/remote.rs";
    *(unsigned long *)&v334[8] = 0x10911519f;
    *(unsigned long *)v334 = dat_107bba678;
    v336 = dat_109116120;
    v203 = v85;
    v340 = 0x1098d0098;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v87,v83);
    v173 = (char (*)[16])0x1;
    v175 = (char (*)[16])0x1;
    v178 = (char (*)[16])0x1;
  }
label_1055c7638:
  switch((*a5)[0]) {
    case 0:
      if (!(int)v194)
        return v190;
      v149 = *(long *)&a5[1][8];
      if (v149) {
        v193 = *(long **)a5[1];
        do {
          if (2 <= (unsigned long)v193[0xb])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v193[7],v193[0xb] << 5,8);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(v193);
          if (*v193)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v193[1],*v193 * 0x110,8);
          v193 = &v193[0xc];
          v149 -= 1;
        } while (v149);
      }
      if (*(long *)&(*a5)[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a5[1],*(long *)&(*a5)[8] * 0x60,8);
      v149 = *(long *)a5[3];
      if (v149) {
        v141 = (unsigned long *)(*(long *)&a5[2][8] + 0x60);
        do {
          if (2 <= (unsigned long)v141[-4])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v141[-8],v141[-4] << 5,8);
          if (v141[-3])
            (**(void **)(v141[-3] + 0x20))(*v141,v141[-2],v141[-1]);
          v141 = &v141[0xf];
          v149 -= 1;
        } while (v149);
      }
      if (!*(long *)a5[2])
        return v190;
      v142 = *(unsigned long *)&a5[2][8];
      v149 = *(long *)a5[2] * 0x78;
      goto label_1055c78c8;
    case 1:
      if (!(int)v192)
        return v190;
      if (!*(long *)&(*a5)[8])
        return v190;
      v142 = *(unsigned long *)a5[1];
      v149 = *(long *)&(*a5)[8] << 4;
      v150 = 1; // return-dupe
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,v149,v150); // return-dupe
      return v190;
    case 2:
      break;
    default:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshvfOvuTnwyl_21delta_remote_protocol13ServerMessageECselsIFnXOfRf_12delta_remote(a5);
      break;
    case 4:
      if (!(int)v173)
        return v190;
      if (*(unsigned long *)&a5[5][8] <= 1)
        return v190;
      v142 = *(unsigned long *)&a5[3][8];
      v149 = *(unsigned long *)&a5[5][8] << 5;
      goto label_1055c78c8;
    case 5:
      if ((unsigned long)v178 & 1) {
        if (2 <= *(unsigned long *)&a5[4][8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a5[2][8],*(unsigned long *)&a5[4][8] << 5,8);
        if (*(long *)a5[5])
          (**(void **)(*(long *)a5[5] + 0x20))(*(unsigned long *)&a5[6][8],*(unsigned long *)&a5[5][8],*(unsigned long *)a5[6]);
      }
      break;
    case 6:
      if (!(int)v199)
        return v190;
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCshvfOvuTnwyl_21delta_remote_protocol35HistoryConnectionStateActorSnapshotENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&(*a5)[8]);
      if (!*(long *)&(*a5)[8])
        return v190;
      v142 = *(unsigned long *)a5[1];
      v149 = *(long *)&(*a5)[8] * 0x50;
      goto label_1055c78c8;
    case 7:
      if ((int)v201) {
        if (2 <= *(unsigned long *)&a5[10][8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a5[8][8],*(unsigned long *)&a5[10][8] << 5,8);
        if ((a5[0xb][8] != '\x02') && (2 <= *(unsigned long *)a5[0xf]))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a5[0xd],*(unsigned long *)a5[0xf] << 5,8);
        if (a5[2][0] != '\x02') {
          if (2 <= *(unsigned long *)&a5[7][8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a5[5][8],*(unsigned long *)&a5[7][8] << 5,8);
          (**(void **)(*(long *)&a5[3][8] + 0x20))(*(unsigned long *)a5[5],*(unsigned long *)a5[4],*(unsigned long *)&a5[4][8]);
        }
      }
      break;
    case 8:
      if (!((unsigned long)v196 & 1))
        return v190;
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history19HistoryTimelineInfoENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&(*a5)[8]);
      if (!*(long *)&(*a5)[8])
        return v190;
      v142 = *(unsigned long *)a5[1];
      v149 = *(long *)&(*a5)[8] * 0x108;
label_1055c78c8:
      v150 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,v149,v150);
      break;
    case 9:
      if (((unsigned long)v175 & 1) && (*(long *)&(*a5)[8]))
        (**(void **)(*(long *)&(*a5)[8] + 0x20))(*(unsigned long *)a5[2],*(unsigned long *)a5[1],*(unsigned long *)&a5[1][8]);
      break;
    case 10:
      if (!(int)v198)
        return v190;
      v149 = *(long *)&a5[3][8];
      if (!v149)
        return v190;
      v142 = *(unsigned long *)a5[4];
      v150 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,v149,v150);
      return v190;
    
  }
  return v190;
label_1055e2170:
  v177 = (void *)&v154[0x40][6];
  v247 = 0;
  v246 = 0;
  v245 = 0;
  v244 = '\x17';
label_1055e217c:
label_1055e2188:
  *(char (**)[16])a2 = 0x109414000;
label_1055e2190:
  v151 = (void *)&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x710))[9];
  goto label_1055e1fe8;
label_1055e24d0:
  v388 = (char (*)[16])0x26;
  *(unsigned long *)v97 = 1;
  v115 = (void *)0x1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v103,0x109414c5d,v97);
  v255 = (unsigned int)((unsigned long)v190 >> 0x20);
  v112 = SUB84(v190,0);
  *(unsigned long *)v97 = v195;
  v144 = (char (**)[16])&v103;
  goto label_1055e254c;
label_1055ce948:
  if (!v192) {
    v143 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5,0x50,8);
    return v143;
  }
  v194 = (char (*)[16])&a5[2][8];
label_1055ce950:
  goto label_1055ce960;
label_1055c78f4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateSelectNextSome polled after terminatedinvalid signal numberSendTerminalControlStartTurnOpenInteractiveShellProvideBackgroundTerminalOutputErrorUnknownPoisonErrorBinarycannot clone `Sender` -- too many outstanding sendersClose",0x46,0x1098c8950);
label_1055c790c:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
  v149 = v148;
  v164 = a3;
  a3 = v143;
label_1055c7918:
  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v85,v149,v96,1);
label_1055c6910:
  *(unsigned long *)&v83[8] = (char (*)[16])v191;
  *(unsigned long *)v83 = v191;
  *(unsigned long *)&v333[8] = (unsigned long)v164;
  *(unsigned long *)v333 = (unsigned long)v192;
  __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB1K_8adapters3map8map_foldBX_TBX_uEuNCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB3x_7HashSetBX_INtNtB1M_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB1I_7collect6ExtendBX_E6extendBI_E0NCINvNvB1E_8for_each4callB3h_NCINvXs1i_NtB3z_3mapINtB6G_7HashMapBX_uB4j_EIB5q_B3h_E6extendINtB2K_3MapBI_B3o_EE0E0E0ECselsIFnXOfRf_12delta_remote(v83,v85);
  v192 = NULL;
  v191 = 5;
  v142 = *(unsigned long *)&(*(char (*)[16])((long)v195 + 0x1f0))[8];
  v150 = *(unsigned long *)*(char (*)[16])((long)v195 + 0x200);
  v84._1_7_ = SUB87((unsigned long)*(unsigned long *)*(char (*)[16])((long)v195 + 0x1f0) >> 8,0);
  v84[0] = (unsigned char)*(unsigned long *)*(char (*)[16])((long)v195 + 0x1f0);
  v236 = (char)((unsigned long)v142 >> 0x38);
  v84._9_6_ = SUB86((unsigned long)v142 >> 8,0);
  v84[8] = (unsigned char)v142;
  v240 = (unsigned long)v150 >> 0x38;
  v239 = (char)((unsigned long)v150 >> 0x30);
  v238 = (unsigned long)v150 >> 0x28;
  v237 = (char)((unsigned long)v150 >> 0x20);
  v130 = (unsigned int)v150;
  v241 = (unsigned long)*(unsigned long *)&(*(char (*)[16])((long)v195 + 0x200))[8] >> 0x20;
  v122 = (unsigned int)*(unsigned long *)&(*(char (*)[16])((long)v195 + 0x200))[8];
  v194 = (char (*)[16])0x1;
  v173 = (char (*)[16])0x1;
  v175 = (char (*)[16])0x1;
  v178 = (char (*)[16])0x1;
  goto label_1055c6dec;
label_1055df548:
  v113._0_7_ = SUB87((unsigned long)v81 >> 8,0);
  v116 = (unsigned char)v81;
  v128 = 0;
  v242 = 0x1056540;
  v110 = 0x1c;
label_1055df558:
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,0x109415b6e,&v116);
  v190 = v154;
label_1055df570:
  memset(&v113,0xff,7);
  v116 = 0xff;
  *(char (**)[16])a2 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v84,&v116);
label_1055df584:
  *(char (*)[8])*v190 = *(char (**)[16])a2;
  (*v190)[8] = '\xff';
label_1055df594:
  return (char (*)[16])*(char (**)[16])a2;
label_1055e4d38:
  if (*(unsigned long *)v81 == 2) {
label_1055e4d44:
    __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v81,a5,1);
    if (*(unsigned long *)v81 == 2) {
      v143 = (char (*)[16])__RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(0x12,a5);
      if (v143)
        return v143;
      v143 = (char (*)[16])__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(0x29,a5);
      return v143;
    }
  }
  v143 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(*(long *)v81,v20);
  return v143;
label_1055e3948:
  if (v137) {
    v131 = (char (*)[16])0x109117967;
    v100 = (void *)0x23;
    v141 = &v131;
    v115 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCselsIFnXOfRf_12delta_remote;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v126,0x1094154cd,v97);
    v145 = &v126;
label_1055e3b44:
    *(unsigned long *)v97 = 0xffffffffffffffff;
    v164 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(v145,v97);
label_1055e38d0:
    *(unsigned long *)*a5 = 0xffffffffffffffff;
    *(char (**)[16])&(*a5)[8] = v164;
  }
  else {
    memcpy(&v9[1],&dat_12,6);
    v9[0] = dat_11;
    v9[7] = dat_18;
    *(unsigned long *)&v9[8] = dat_19;
    v154 = (char (*)[16])CONCAT17(v109,CONCAT61(v257,v256));
    v198 = (char (*)[16])CONCAT71(v258,v108);
label_1055e3958:
    v84._1_7_ = SUB87((unsigned long)v154 >> 8,0);
    v84[0] = (unsigned char)v154;
    if ((int)v196 != 3) { // branch-flip
label_1055e3964:
      v393 = (char)v143;
      v153 = (unsigned int)v196;
      if ((int)v199) { // branch-flip
        *(unsigned int *)&v8[7] = dat_9;
        memcpy(&v8,&dat_2,7);
        *(unsigned int *)&v8[0xb] = dat_d;
        v8[0xf] = dat_11;
label_1055e396c:
label_1055e3970:
        v154 = (char (*)[16])v102;
        *(char (**)[16])a2 = (char (*)[16])v97;
        a3 = (char (*)[16])0x3;
label_1055e3980:
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v154,*(char (**)[16])a2,a3);
        v152 = 1;
label_1055e3988:
        v393 = (char)v143;
        v153 = (unsigned int)v196;
      }
      else {
        v152 = 0;
      }
      __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v97,1,&v125);
      v164 = (char (*)[16])__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtB5_5ErrorEINtB5_7ContextB1a_B2u_E12with_contextNtNtB1f_6string6StringNCINvXs3h_B1J_NtB1J_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0ECselsIFnXOfRf_12delta_remote(&v103,v97);
      v147 = CONCAT13(((char *)&v103)[3],CONCAT21(*(unsigned short *)((char *)&v103 + 1),(char)v103));
      v149 = CONCAT17(((char *)&v103)[7],CONCAT16(((char *)&v103)[6],CONCAT15(((char *)&v103)[5],CONCAT14(((char *)&v103)[4],v147))));
      v142 = CONCAT17(v252,v114);
      if (v149 != -1) {
        v150 = CONCAT17(v105,CONCAT16(v106,CONCAT51(v254,v253)));
        v240 = ((char *)&v103)[7];
        v239 = ((char *)&v103)[6];
        v238 = ((char *)&v103)[5];
        v237 = ((char *)&v103)[4];
        v241 = (unsigned long)v142 >> 0x20;
        v122 = (unsigned int)v114;
        v113._0_7_ = SUB87((unsigned long)v150 >> 8,0);
        v116 = v253;
        if (5 <= v153) {
          v162 = v153 - 4;
          do {
            v146 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECselsIFnXOfRf_12delta_remote(1);
            if (v146) {
              *(unsigned long *)*a5 = 0xffffffffffffffff;
              *(long *)&(*a5)[8] = v146;
              v164 = (char (*)[16])__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&v130);
              if (v149)
                v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,v149 * 0x110,8);
              goto label_1055e3b60;
            }
            v162 -= 1;
            v164 = NULL;
          } while (v162);
        }
        *(unsigned long *)&a5[2][1] = CONCAT17(v248,v121);
        *(unsigned long *)&a5[2][9] = CONCAT17(v250,v249._0_7_);
        *(unsigned long *)a5[3] = CONCAT71(v251,v250);
        *(char **)&a5[3][8] = v192;
        *(char (*)[8])a5[4] = *(unsigned long *)v81;
        *(char (**)[16])&a5[4][8] = v20;
        *(unsigned long *)a5[5] = CONCAT71(v84._1_7_,v84[0]);
        *(char (**)[16])&a5[5][8] = v198;
        *(long *)*a5 = v149;
        *(unsigned long *)&(*a5)[8] = v142;
        *(unsigned long *)a5[1] = v150;
        *(char (*)[8])&a5[1][8] = v195;
        a5[2][0] = v393;
        return v164;
      }
      *(unsigned long *)*a5 = 0xffffffffffffffff;
      *(unsigned long *)&(*a5)[8] = v142;
    }
    else {
      v164 = (char (*)[16])__RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0CselsIFnXOfRf_12delta_remote();
      *(unsigned long *)*a5 = 0xffffffffffffffff;
      *(char (**)[16])&(*a5)[8] = v164;
    }
label_1055e3b60:
    if ((char (*)[16])0x2 <= v198)
      v164 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v192,(long)v198 << 5,8);
  }
  return v164;
label_1055df948:
  v241 = 0;
  v122 = 1;
  v113._0_7_ = SUB87((unsigned long)v154 >> 8,0);
  v116 = (unsigned char)v154;
  *(char (**)[16])a2 = (char (*)[16])v84;
label_1055df950:
  *(char (**)[16])a2 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(*(char (**)[16])a2,&v116);
  dat_d = (unsigned int)((unsigned long)*(char (**)[16])a2 >> 0x20);
  dat_9 = SUB84(*(char (**)[16])a2,0);
label_1055df964:
label_1055df96c:
  return (char (*)[16])*(char (**)[16])a2;
label_1055ded4c:
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v84,0x1094150f5,&v116);
  a5 = (char (*)[16])0xffffffffffffffff;
  memset(&v113,0xff,7);
  v116 = 0xff;
  v190 = v154;
label_1055ded70:
  *(char (**)[16])a2 = (char (*)[16])v84;
label_1055ded74:
  *(char (**)[16])a2 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(*(char (**)[16])a2,&v116);
  *(char (**)[16])*v190 = a5;
  *(char (*)[8])&(*v190)[8] = *(char (**)[16])a2;
label_1055ded84:
  return (char (*)[16])*(char (**)[16])a2;
label_1055e2158:
  *(char (**)[16])a2 = 0x109414000;
label_1055e2160:
  v177 = (void *)CONCAT44(v243,v127);
  v151 = (void *)&(*(char (*)[16])((long)*(char (**)[16])a2 + 0x750))[0xe];
label_1055e1fe8:
  v243 = (unsigned int)((unsigned long)v177 >> 0x20);
  v127 = (unsigned int)v177;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v121,v151,&Stackffffffffffffffa0);
  v143 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECselsIFnXOfRf_12delta_remote(&v121,&Stackffffffffffffffa0);
  *(char (**)[16])*a5 = v143;
  (*a5)[8] = '\xff';
  return v143;
}
