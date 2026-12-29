// Generated c pseudocode; not original source.
// Address: 0x10615bc24; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,long *a2) // return-dupe x6
{
  char v1 [16]; // d0 | q0 | stack - 0x3f8 | stack - 0x400 | stack - 0x8a8 | stack - 0x8b0 | stack - 0x9d0
  char v2 [16]; // q0 | stack - 0x6e4 | stack - 0x6e5 | stack - 0x6e9 | stack - 0x6ea | stack - 0x6eb | stack - 0x6ec | stack - 0x6f0 | stack - 0x790 | stack - 0xa88
  char v3 [16]; // q1 | stack - 0x6e0 | stack - 0x780 | stack - 0xa78
  char v4 [16]; // q0 | q1 | stack - 0x850
  char v5 [16]; // d0 | q0 | stack - 0x3c7 | stack - 0x3c8 | stack - 0x3cf | stack - 0x3d0 | stack - 0x400 | w8
  char v6 [16]; // q0 | stack - 0x120 | stack - 0x3bc | stack - 0x3c0 | stack - 0x3c7 | stack - 0x3c8
  char v7 [16]; // d0 | q0 | stack - 0x3bc | stack - 0x3c0 | stack - 0x3c7 | stack - 0x3c8 | stack - 0x550
  char v8 [16]; // d0 | q1 | stack - 0x3bc | stack - 0x3c0 | stack - 0x3c7 | stack - 0x3c8 | stack - 0x3cf | stack - 0x3d0 | stack - 0x518 | stack - 0x7c0 | x9
  char v9 [16]; // q0 | stack - 0x3b4 | stack - 0x3b8 | stack - 0x518 | stack - 0x700 | stack - 0xa01 | x1:x0
  char v10 [16]; // q0 | stack - 0x2b1 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0 | stack - 0x700
  char v11 [16]; // q0 | stack - 0x107 | stack - 0x108 | stack - 0x10c | stack - 0x110 | stack - 0x200 | stack - 0x2b1 | stack - 0x2b8 | stack - 0x2bf | stack - 0x2c0
  char v12 [16]; // d0 | q0 | stack - 0x117 | stack - 0x118 | stack - 0x11c | stack - 0x11d | stack - 0x11f | stack - 0x120 | stack - 0x3c8 | stack - 0x508 | stack - 0x510 | stack - 0x7b8 | stack - 0x7c0
  char v13 [16]; // q0 | stack - 0x117 | stack - 0x118 | stack - 0x11c | stack - 0x13d | stack - 0x6f8 | w8
  long *v14; // stack - 0x3d8 | stack - 0x510 | stack - 0xa30 | stack - 0xc20 | x21 | x26
  unsigned int v15; // stack - 0xc0c | stack - 0xc18 | w22 | w23 | w9
  unsigned int v16; // stack - 0x6f0
  unsigned int v17; // stack - 0x6f0 | stack - 0x6f8
  char v18; // stack - 0x3d0 | stack - 0xc24 | w28
  undefined7 v19; // stack - 0x117
  char v20; // stack - 0x10c | stack - 0xc70 | w22 | w8
  unsigned char v21; // stack - 0x6ff
  char v22; // stack - 0x10c | stack - 0x6fd | stack - 0x6fe | stack - 0xc88 | w23 | w8
  char v23; // stack - 0x6fd
  unsigned int v24; // stack - 0x3d4 | stack - 0x6fc | w21 | w25 | w9
  unsigned int v25; // stack - 0x6f8
  unsigned int v26; // stack - 0x110 | stack - 0x11c | stack - 0x6f4 | w26 | w8
  unsigned int v27; // stack - 0x110 | stack - 0x6f4 | stack - 0xc38 | w10 | w9
  unsigned long v28; // stack - 0x3d8 | stack - 0x700 | stack - 0xc0c | stack - 0xc10 | stack - 0xc18 | w22 | w23 | w8 | w9 | x19 | x20 | x22 | x8
  char v29 [16]; // stack - 0xa20
  char v30; // stack - 0x151 | stack - 0x2c0 | stack - 0x3d8 | stack - 0x700 | stack - 0xc10 | w8
  long *v31; // d0 | stack - 0x3d4 | stack - 0x3d8 | stack - 0x510 | stack - 0x530 | stack - 0xa90 | stack - 0xc20 | stack - 0xc60 | w12 | w21 | w25 | w26 | w8 | w9 | x0 | x22 | x23 | x26 | x8
  char v32; // stack - 0xa21 | tmpzr | w8 | zr
  unsigned int v33; // stack - 0x408 | w8
  char v34 [16]; // q0 | stack - 0x700 | stack - 0x9f0
  char *v35; // stack - 0x210 | stack - 0x6f8 | x22 | x23
  char v36; // stack - 0x151 | w23
  undefined7 v37; // stack - 0x2bf
  char v38 [16]; // q0 | stack - 0x578 | stack - 0x700
  char v39 [16]; // stack - 0x444
  char v40; // stack - 0x120 | stack - 0x2c0 | stack - 0x3c8 | stack - 0x700 | w8
  char v41; // stack - 0x445 | w8
  char v42 [16]; // stack - 0x429
  long *v43; // stack - 0x3d8 | stack - 0x528 | x22
  char v44; // stack - 0x42a | w21
  char v45 [16]; // stack - 0x418
  char v46; // stack - 0x419 | w8
  char v47 [16]; // q0 | stack - 0x3e8 | stack - 0x700
  char v48; // stack - 0x120 | stack - 0x2c0 | w23
  long *v49; // stack - 0x138 | stack - 0x3d8 | stack - 0x6f8 | w9 | x23 | x8
  char v50 [16]; // q0 | stack - 0x220 | stack - 0x700
  char v51 [16]; // stack - 0x161
  char v52; // stack - 0x162 | w8
  char v53 [16]; // stack - 0x150
  char v54 [16]; // stack - 0x2f0
  char v55; // stack - 0x2f1 | w8
  long *v56; // stack - 0x520 | stack - 0xc78 | x0
  unsigned char v57; // stack - 0x579 | stack - 0x6ec | w9
  char v58 [24]; // stack - 0x568
  char v59 [16]; // stack - 0x7a0
  char v60; // stack - 0x7a1 | w8
  long *v61; // stack - 0x510 | stack - 0xa90 | x19 | x21 | x8
  char v62 [16]; // stack - 0x721
  unsigned int v63; // stack - 0x6f0 | stack - 0x6f8
  unsigned long *v64; // stack - 0xc00 | stack - 0xc38 | x0 | x10 | x11 | x22 | x9
  char v65; // stack - 0x722 | w8
  char v66 [16]; // stack - 0x710
  long *v67; // d0 | stack - 0x6b0 | stack - 0x750 | stack - 0xa48 | x8
  char v68; // stack - 0x711 | w8
  unsigned char v69; // stack - 0x2c1 | stack - 0x6ec | w9
  unsigned long v70; // stack - 0x3c0 | stack - 0x6f8 | stack - 0xa88 | tmp_ldxn | x0 | x21 | x22 | x8
  long v71; // tmp_ldxn | x8
  long *v72; // stack - 0x3c0 | stack - 0x3d8 | stack - 0x520 | stack - 0x631 | stack - 0x6f8 | stack - 0xc08 | stack - 0xc78 | stack - 0xc80 | x0 | x11 | x20 | x21 | x24
  long *v73; // q0 | stack - 0x138 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x3c0 | stack - 0x3d8 | stack - 0x4f0 | stack - 0x520 | stack - 0xbd8 | stack - 0xc30 | stack - 0xc40 | stack - 0xc60 | stack - 0xc78 | stack - 0xc88 | x0 | x1 | x23 | x8
  unsigned long *v74; // stack - 0xc38 | x0 | x10 | x22
  long **v75; // stack - 0xc98 | x0 | x8
  unsigned long v76; // stack - 0x208 | stack - 0x3c0 | stack - 0x510 | stack - 0x6f8 | stack - 0xaf7 | stack - 0xc88 | x0 | x15 | x22 | x8
  unsigned long v77; // x8 | x9
  char v78; // stack - 0x6fe | w9
  unsigned int v79; // stack - 0xc30 | w12 | w8 | w9
  unsigned char v80; // stack - 0x3d8 | stack - 0x6ff | stack - 0xb30 | w12 | w21 | w9
  char v81; // stack - 0x118 | stack - 0x3d0 | stack - 0x3d8 | stack - 0x6f1 | stack - 0x700 | stack - 0xaf8 | stack - 0xc90 | w14 | w26
  unsigned long v82; // x15
  unsigned long v83; // x15
  unsigned long v84; // x15
  unsigned long v85; // x15
  unsigned long v86; // x15
  unsigned long v87; // x15
  unsigned long v88; // x15
  unsigned long v89; // x15
  unsigned long v90; // x15
  unsigned long v91; // x16
  unsigned long v92; // x16
  unsigned long v93; // x16
  unsigned long v94; // x16
  unsigned long v95; // x16
  unsigned long v96; // x16
  unsigned long v97; // x16
  unsigned long v98; // stack - 0xaef | x16 | x25 | x28
  unsigned long v99; // x16
  unsigned long v100; // x16
  long *v101; // d1 | stack - 0x130 | stack - 0x398 | stack - 0x3b0 | stack - 0x3d8 | stack - 0x4e8 | stack - 0x510 | stack - 0x700 | stack - 0xa90 | stack - 0xbd0 | stack - 0xc10 | stack - 0xc50 | x19 | x20 | x21 | x22 | x26 | x27 | x8
  char v102; // stack - 0x3d7 | stack - 0xc14 | w21 | w8
  int v103; // w21 | w23 | w24 | w26
  unsigned int v104; // stack - 0x6fc | w21 | w23 | w27
  long *v105; // stack - 0x3b0 | stack - 0x3d8 | stack - 0x658 | stack - 0x6f8 | stack - 0xa90 | stack - 0xc10 | stack - 0xc30 | stack - 0xc40 | stack - 0xc78 | x0 | x1 | x10 | x19 | x22 | x23 | x8 | x9
  bool v106; // w23
  char *v107; // stack - 0x210 | stack - 0x6f8 | stack - 0x700 | x1 | x22 | x23
  long *v108; // stack - 0x3d8 | stack - 0x631 | stack - 0xc80 | x11 | x8
  long *v109; // stack - 0x520 | stack - 0x658 | stack - 0x6f8 | stack - 0xc78 | x0 | x10 | x8 | x9
  char v110; // stack - 0x10c | stack - 0xae0 | stack - 0xc14 | stack - 0xc70 | w21 | w22 | w8
  char v111; // stack - 0xc64 | w9
  long *v112; // stack - 0x3d8 | stack - 0xc60 | x23 | x8 | x9
  unsigned long v113; // stack - 0xc58 | x8 | x9
  long *v114; // stack - 0x3b0 | stack - 0xc50 | x22 | x8
  unsigned long v115; // stack - 0xc48 | x0 | x10 | x8
  unsigned long *v116; // stack - 0xc38 | x0 | x10 | x11 | x22 | x9
  long *v117; // d0 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x4f8 | stack - 0xc30 | x23 | x8
  long *v118; // stack - 0x3d8 | stack - 0x520 | stack - 0x6f8 | stack - 0xc08 | stack - 0xc78 | x0 | x10 | x20 | x21 | x24
  unsigned long v119; // d0 | stack - 0x7c0 | stack - 0x8e0 | stack - 0xbf8
  unsigned long v120; // q0 | stack - 0x7b8 | stack - 0x8d8 | stack - 0xbf0
  long *v121; // q0 | stack - 0x3b0 | stack - 0x500 | stack - 0x7b0 | stack - 0x8d0 | stack - 0xbe8 | x8 | x9
  long *v122; // d0 | stack - 0x3a8 | stack - 0x3b0 | stack - 0x4f8 | stack - 0xbe0 | stack - 0xc30 | x23 | x8
  long *v123; // q0 | stack - 0x138 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x3c0 | stack - 0x3d8 | stack - 0x4f0 | stack - 0x520 | stack - 0xbd8 | stack - 0xc30 | stack - 0xc40 | stack - 0xc60 | stack - 0xc78 | stack - 0xc88 | x0 | x1 | x23 | x8
  long *v124; // d1 | stack - 0x130 | stack - 0x398 | stack - 0x4e8 | stack - 0xbd0 | x26 | x27
  long *v125; // d0 | d1 | q1 | stack - 0x390 | stack - 0x4e0 | stack - 0x860 | stack - 0x980 | stack - 0xbc8
  long *v126; // d1 | q0 | q1 | stack - 0x388 | stack - 0x4d8 | stack - 0x858 | stack - 0x978 | stack - 0xbc0
  char v127 [16]; // q0 | q1 | stack - 0x850 | stack - 0x970 | stack - 0xbb8
  unsigned long v128; // d0 | d1 | q0 | stack - 0x370 | stack - 0x4c0 | stack - 0x840 | stack - 0x960 | stack - 0xba8
  unsigned long v129; // d0 | q0 | q1 | stack - 0x368 | stack - 0x4b8 | stack - 0x838 | stack - 0x958 | stack - 0xba0
  unsigned long v130; // d0 | d1 | q0 | stack - 0x360 | stack - 0x4b0 | stack - 0x830 | stack - 0x950 | stack - 0xb98
  unsigned long v131; // d1 | q0 | q1 | stack - 0x358 | stack - 0x4a8 | stack - 0x828 | stack - 0x948 | stack - 0xb90
  unsigned long v132; // d0 | d1 | q1 | stack - 0x350 | stack - 0x4a0 | stack - 0x820 | stack - 0x940 | stack - 0xb88
  unsigned long v133; // d1 | q0 | q1 | stack - 0x348 | stack - 0x498 | stack - 0x818 | stack - 0x938 | stack - 0xb80
  unsigned long v134; // d0 | d1 | q1 | stack - 0x340 | stack - 0x490 | stack - 0x810 | stack - 0x930 | stack - 0xb78
  unsigned long v135; // d0 | q0 | q1 | stack - 0x338 | stack - 0x488 | stack - 0x808 | stack - 0x928 | stack - 0xb70
  unsigned long v136; // d0 | d1 | q0 | stack - 0x330 | stack - 0x480 | stack - 0x800 | stack - 0x920 | stack - 0xb68
  unsigned long v137; // d0 | q0 | q1 | stack - 0x328 | stack - 0x478 | stack - 0x7f8 | stack - 0x918 | stack - 0xb60
  unsigned long v138; // d0 | d1 | q0 | stack - 0x320 | stack - 0x470 | stack - 0x7f0 | stack - 0x910 | stack - 0xb58
  unsigned long v139; // d1 | q0 | q1 | stack - 0x318 | stack - 0x468 | stack - 0x7e8 | stack - 0x908 | stack - 0xb50
  unsigned long v140; // d0 | q1 | stack - 0x310 | stack - 0x460 | stack - 0x7e0 | stack - 0x900 | stack - 0xb48
  unsigned long v141; // d0 | q0 | stack - 0x308 | stack - 0x458 | stack - 0x7d8 | stack - 0x8f8 | stack - 0xb40
  unsigned long v142; // q0 | stack - 0x300 | stack - 0x450 | stack - 0x7d0 | stack - 0x8f0 | stack - 0xb38 | x8
  unsigned char v143; // stack - 0x3d8 | stack - 0xb30 | w12 | w21 | w9
  unsigned int v144; // stack - 0x530 | stack - 0x868 | stack - 0x988 | stack - 0xb2f | w8
  undefined3 v145; // stack - 0x52c | stack - 0x864 | stack - 0x984 | stack - 0xb2b
  unsigned long v146; // stack - 0xb28 | stack - 0xc48 | x0 | x10 | x8
  unsigned long v147; // d0 | stack - 0x550 | stack - 0x880 | stack - 0x9a0 | stack - 0xb20
  unsigned long v148; // q0 | stack - 0x548 | stack - 0x878 | stack - 0x998 | stack - 0xb18
  unsigned long v149; // stack - 0x540 | stack - 0x870 | stack - 0x990 | stack - 0xb10 | x8 | x9
  long *v150; // stack - 0x3b0 | stack - 0xb08 | stack - 0xc50 | x22 | x8
  long *v151; // stack - 0x3d8 | stack - 0x631 | stack - 0xb00 | stack - 0xc80 | x11 | x8
  char v152; // stack - 0x3d0 | stack - 0xaf8 | stack - 0xc90 | w14
  unsigned long v153; // stack - 0xaf7 | stack - 0xc88 | x15 | x22
  unsigned long v154; // stack - 0xaef | x16 | x25 | x28
  unsigned int v155; // stack - 0x2c8 | stack - 0x2d8 | stack - 0x888 | stack - 0x9a8 | stack - 0xae7 | w10 | w8
  undefined3 v156; // stack - 0x2c4 | stack - 0x2d4 | stack - 0x884 | stack - 0x9a4 | stack - 0xae3
  char v157; // stack - 0x10c | stack - 0xae0 | stack - 0xc14 | stack - 0xc70 | w21 | w22 | w8
  unsigned int v158; // stack - 0x2d0 | stack - 0x2e0 | stack - 0x890 | stack - 0x9b0 | stack - 0xadf | w10 | w8
  undefined3 v159; // stack - 0x2cc | stack - 0x2dc | stack - 0x88c | stack - 0x9ac | stack - 0xadb
  long *v160; // stack - 0x3d8 | stack - 0xad8 | stack - 0xc60 | x23 | x8 | x9
  char v161 [16]; // q0 | stack - 0x9d0 | stack - 0xad0
  unsigned long v162; // stack - 0x3f0 | stack - 0x8a0 | stack - 0x9c0 | stack - 0xac0 | x8 | x9
  char v163; // stack - 0xab8 | stack - 0xc64 | w9
  unsigned int v164; // stack - 0x408 | stack - 0x8b8 | stack - 0x9d8 | stack - 0xab7 | w10 | w8
  undefined3 v165; // stack - 0x404 | stack - 0x8b4 | stack - 0x9d4 | stack - 0xab3
  unsigned int v166; // stack - 0x434 | stack - 0x8c0 | stack - 0x9e0 | stack - 0xab0 | w8
  undefined3 v167; // stack - 0x430 | stack - 0x8bc | stack - 0x9dc | stack - 0xaac
  unsigned long v168; // stack - 0xaa9 | stack - 0xc58 | x8 | x9
  unsigned int v169; // stack - 0xaa1 | w9
  char v170; // stack - 0xa9d
  unsigned long v171; // stack - 0xa98 | x8
  char v172 [16]; // q0 | stack - 0x3d0 | stack - 0x790 | stack - 0xa88 | w8 | x22
  char v173 [16]; // q1 | stack - 0x3c0 | stack - 0x780 | stack - 0xa78
  long *v174; // d0 | stack - 0x6d0 | stack - 0x770 | stack - 0xa68
  long *v175; // q0 | stack - 0x6c8 | stack - 0x768 | stack - 0xa60
  long *v176; // d1 | stack - 0x6c0 | stack - 0x760 | stack - 0xa58
  long *v177; // q1 | stack - 0x6b8 | stack - 0x758 | stack - 0xa50
  long *v178; // q0 | stack - 0x6a8 | stack - 0x748 | stack - 0xa40
  long *v179; // d1 | stack - 0x6a0 | stack - 0x740 | stack - 0xa38
  long *v180; // q1 | stack - 0x698 | stack - 0x738 | stack - 0xa30 | x21
  unsigned long v181; // d0 | stack - 0xa10
  undefined7 v182; // q0 | stack - 0x3c7 | stack - 0xa08
  char v183; // stack - 0xa01
  undefined7 v184; // stack - 0xa00
  unsigned long v185; // q0 | stack - 0x9f9
  unsigned int v186; // stack - 0x434 | stack - 0x8c0 | stack - 0x9e0 | w8
  undefined3 v187; // stack - 0x430 | stack - 0x8bc | stack - 0x9dc
  unsigned int v188; // stack - 0x408 | stack - 0x8b8 | stack - 0x9d8 | stack - 0xab7 | w10 | w8
  undefined3 v189; // stack - 0x404 | stack - 0x8b4 | stack - 0x9d4
  unsigned long v190; // stack - 0x3f0 | stack - 0x8a0 | stack - 0x9c0 | x8 | x9
  unsigned int v191; // stack - 0x2d0 | stack - 0x2e0 | stack - 0x890 | stack - 0x9b0 | stack - 0xadf | w10 | w8
  undefined3 v192; // stack - 0x2cc | stack - 0x2dc | stack - 0x88c | stack - 0x9ac
  unsigned int v193; // stack - 0x2c8 | stack - 0x2d8 | stack - 0x888 | stack - 0x9a8 | stack - 0xae7 | w10 | w8
  undefined3 v194; // stack - 0x2c4 | stack - 0x2d4 | stack - 0x884 | stack - 0x9a4
  unsigned long v195; // d0 | stack - 0x550 | stack - 0x880 | stack - 0x9a0
  unsigned long v196; // q0 | stack - 0x548 | stack - 0x878 | stack - 0x998
  unsigned long v197; // stack - 0x540 | stack - 0x870 | stack - 0x990 | x8 | x9
  unsigned int v198; // stack - 0x530 | stack - 0x868 | stack - 0x988 | stack - 0xb2f | w8
  undefined3 v199; // stack - 0x52c | stack - 0x864 | stack - 0x984
  long *v200; // d0 | d1 | q1 | stack - 0x390 | stack - 0x4e0 | stack - 0x860 | stack - 0x980
  long *v201; // d1 | q0 | q1 | stack - 0x388 | stack - 0x4d8 | stack - 0x858 | stack - 0x978
  char v202 [16]; // q0 | q1 | stack - 0x850 | stack - 0x970
  unsigned long v203; // d0 | d1 | q0 | stack - 0x370 | stack - 0x4c0 | stack - 0x840 | stack - 0x960
  unsigned long v204; // d0 | q0 | q1 | stack - 0x368 | stack - 0x4b8 | stack - 0x838 | stack - 0x958
  unsigned long v205; // d0 | d1 | q0 | stack - 0x360 | stack - 0x4b0 | stack - 0x830 | stack - 0x950
  unsigned long v206; // d1 | q0 | q1 | stack - 0x358 | stack - 0x4a8 | stack - 0x828 | stack - 0x948
  unsigned long v207; // d0 | d1 | q1 | stack - 0x350 | stack - 0x4a0 | stack - 0x820 | stack - 0x940
  unsigned long v208; // d1 | q0 | q1 | stack - 0x348 | stack - 0x498 | stack - 0x818 | stack - 0x938
  unsigned long v209; // d0 | d1 | q1 | stack - 0x340 | stack - 0x490 | stack - 0x810 | stack - 0x930
  unsigned long v210; // d0 | q0 | q1 | stack - 0x338 | stack - 0x488 | stack - 0x808 | stack - 0x928
  unsigned long v211; // d0 | d1 | q0 | stack - 0x330 | stack - 0x480 | stack - 0x800 | stack - 0x920
  unsigned long v212; // d0 | q0 | q1 | stack - 0x328 | stack - 0x478 | stack - 0x7f8 | stack - 0x918
  unsigned long v213; // d0 | d1 | q0 | stack - 0x320 | stack - 0x470 | stack - 0x7f0 | stack - 0x910
  unsigned long v214; // d1 | q0 | q1 | stack - 0x318 | stack - 0x468 | stack - 0x7e8 | stack - 0x908
  unsigned long v215; // d0 | q1 | stack - 0x310 | stack - 0x460 | stack - 0x7e0 | stack - 0x900
  unsigned long v216; // d0 | q0 | stack - 0x308 | stack - 0x458 | stack - 0x7d8 | stack - 0x8f8
  unsigned long v217; // q0 | stack - 0x300 | stack - 0x450 | stack - 0x7d0 | stack - 0x8f0 | x8
  unsigned long v218; // d0 | stack - 0x7c0 | stack - 0x8e0
  unsigned long v219; // q0 | stack - 0x7b8 | stack - 0x8d8
  long *v220; // q0 | stack - 0x3b0 | stack - 0x500 | stack - 0x7b0 | stack - 0x8d0 | x8 | x9
  unsigned int v221; // stack - 0x434 | stack - 0x8c0 | w8
  undefined3 v222; // stack - 0x430 | stack - 0x8bc
  unsigned int v223; // stack - 0x408 | stack - 0x8b8 | w8
  undefined3 v224; // stack - 0x404 | stack - 0x8b4
  unsigned long v225; // d0 | stack - 0x400 | stack - 0x8b0
  unsigned long v226; // q0 | stack - 0x3f8 | stack - 0x8a8
  unsigned long v227; // stack - 0x3f0 | stack - 0x8a0 | x8
  unsigned int v228; // stack - 0x2d0 | stack - 0x2e0 | stack - 0x890 | w8
  undefined3 v229; // stack - 0x2cc | stack - 0x2dc | stack - 0x88c
  unsigned int v230; // stack - 0x2c8 | stack - 0x2d8 | stack - 0x888 | stack - 0x9a8 | w8
  undefined3 v231; // stack - 0x2c4 | stack - 0x2d4 | stack - 0x884
  unsigned long v232; // d0 | stack - 0x550 | stack - 0x880
  unsigned long v233; // q0 | stack - 0x548 | stack - 0x878
  unsigned long v234; // stack - 0x540 | stack - 0x870 | x8
  unsigned int v235; // stack - 0x530 | stack - 0x868 | stack - 0x988 | w8
  undefined3 v236; // stack - 0x52c | stack - 0x864
  long *v237; // d0 | d1 | q1 | stack - 0x390 | stack - 0x4e0 | stack - 0x860
  long *v238; // d1 | q0 | q1 | stack - 0x388 | stack - 0x4d8 | stack - 0x858
  unsigned long v239; // d0 | d1 | q0 | stack - 0x370 | stack - 0x4c0 | stack - 0x840
  unsigned long v240; // d0 | q0 | q1 | stack - 0x368 | stack - 0x4b8 | stack - 0x838
  unsigned long v241; // d0 | d1 | q0 | stack - 0x360 | stack - 0x4b0 | stack - 0x830
  unsigned long v242; // d1 | q0 | q1 | stack - 0x358 | stack - 0x4a8 | stack - 0x828
  unsigned long v243; // d0 | d1 | q1 | stack - 0x350 | stack - 0x4a0 | stack - 0x820
  unsigned long v244; // d1 | q0 | q1 | stack - 0x348 | stack - 0x498 | stack - 0x818
  unsigned long v245; // d0 | d1 | q1 | stack - 0x340 | stack - 0x490 | stack - 0x810
  unsigned long v246; // d0 | q0 | q1 | stack - 0x338 | stack - 0x488 | stack - 0x808
  unsigned long v247; // d0 | d1 | q0 | stack - 0x330 | stack - 0x480 | stack - 0x800
  unsigned long v248; // d0 | q0 | q1 | stack - 0x328 | stack - 0x478 | stack - 0x7f8
  unsigned long v249; // d0 | d1 | q0 | stack - 0x320 | stack - 0x470 | stack - 0x7f0
  unsigned long v250; // d1 | q0 | q1 | stack - 0x318 | stack - 0x468 | stack - 0x7e8
  unsigned long v251; // d0 | q1 | stack - 0x310 | stack - 0x460 | stack - 0x7e0
  unsigned long v252; // d0 | q0 | stack - 0x308 | stack - 0x458 | stack - 0x7d8
  unsigned long v253; // q0 | stack - 0x300 | stack - 0x450 | stack - 0x7d0 | x8
  long *v254; // q0 | stack - 0x3b0 | stack - 0x500 | stack - 0x7b0 | x8 | x9
  long *v255; // d0 | stack - 0x6d0 | stack - 0x770 | stack - 0xa68
  long *v256; // q0 | stack - 0x6c8 | stack - 0x768 | stack - 0xa60
  long *v257; // d1 | stack - 0x6c0 | stack - 0x760 | stack - 0xa58
  long *v258; // q1 | stack - 0x6b8 | stack - 0x758 | stack - 0xa50
  long *v259; // d0 | stack - 0x6b0 | stack - 0x750 | stack - 0xa48
  long *v260; // q0 | stack - 0x6a8 | stack - 0x748 | stack - 0xa40
  long *v261; // d1 | stack - 0x6a0 | stack - 0x740 | stack - 0xa38
  long *v262; // q1 | stack - 0x698 | stack - 0x738 | stack - 0xa30
  unsigned char v263; // stack - 0x6ff | w8
  char v264; // stack - 0x6fe
  char v265; // stack - 0x3d5 | stack - 0x6fd | stack - 0xc0d | w9
  unsigned int v266; // stack - 0x3d4 | stack - 0x6fc | stack - 0xc0c | stack - 0xc18 | w21 | w22 | w23 | w25 | w27 | w9
  unsigned int v267; // stack - 0x138 | stack - 0x6f0 | stack - 0x6f8 | w9
  unsigned int v268; // stack - 0x11c | stack - 0x13d | stack - 0x6f4 | stack - 0x6fc | w8
  unsigned char v269; // stack - 0x6ec | w9
  unsigned char v270; // stack - 0x6eb | w8
  char v271; // stack - 0x6ea
  unsigned int v272; // stack - 0x110 | stack - 0x6e9 | w26 | w8
  char v273; // stack - 0x10c | stack - 0x11d | stack - 0x6e5 | w23 | w8
  unsigned int v274; // stack - 0x10c | stack - 0x11c | stack - 0x6e4
  unsigned long v275; // q1 | stack - 0x6e0
  long *v276; // d0 | d1 | q1 | stack - 0x100 | stack - 0x1e8 | stack - 0x6d8 | stack - 0xf8
  long *v277; // d0 | q0 | q1 | q3 | stack - 0x108 | stack - 0x1e0 | stack - 0x2a8 | stack - 0x6d0 | stack - 0xf0 | stack - 0xf8
  long *v278; // d0 | d1 | q0 | stack - 0x1d8 | stack - 0x2a0 | stack - 0x6c8 | stack - 0xe8 | stack - 0xf0
  long *v279; // d1 | q0 | q1 | stack - 0x1d0 | stack - 0x298 | stack - 0x6c0 | stack - 0xe0 | stack - 0xe8
  long *v280; // d0 | d1 | d2 | q1 | stack - 0x1c8 | stack - 0x290 | stack - 0x6b8 | stack - 0xd8 | stack - 0xe0 | stack - 0xf0
  long *v281; // d0 | q0 | q1 | q2 | stack - 0x1c0 | stack - 0x288 | stack - 0x6b0 | stack - 0xd0 | stack - 0xd8 | stack - 0xe8
  long *v282; // d0 | d1 | d2 | q0 | stack - 0x1b8 | stack - 0x280 | stack - 0x6a8 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0
  long *v283; // d1 | q0 | q1 | q2 | stack - 0x1b0 | stack - 0x278 | stack - 0x6a0 | stack - 0xc0 | stack - 0xc8 | stack - 0xd8
  long *v284; // d0 | d1 | d3 | q1 | stack - 0x1a8 | stack - 0x270 | stack - 0x698 | stack - 0xb8 | stack - 0xc0 | stack - 0xd0
  long *v285; // d0 | q0 | q1 | q3 | stack - 0x1a0 | stack - 0x268 | stack - 0x690 | stack - 0xb0 | stack - 0xb8 | stack - 0xc8
  long *v286; // d0 | d1 | q0 | stack - 0x198 | stack - 0x260 | stack - 0x688 | stack - 0xa8 | stack - 0xb0
  long *v287; // d1 | q0 | q1 | stack - 0x190 | stack - 0x258 | stack - 0x680 | stack - 0xa0 | stack - 0xa8
  long *v288; // d0 | d1 | d2 | q1 | stack - 0x188 | stack - 0x250 | stack - 0x678 | stack - 0x98 | stack - 0xa0 | stack - 0xb0
  long *v289; // d0 | q0 | q1 | q2 | stack - 0x180 | stack - 0x248 | stack - 0x670 | stack - 0x90 | stack - 0x98 | stack - 0xa8
  long *v290; // d0 | d1 | q0 | stack - 0x178 | stack - 0x240 | stack - 0x668 | stack - 0x88 | stack - 0x90 | stack - 0xa0
  long *v291; // q0 | q1 | stack - 0x170 | stack - 0x238 | stack - 0x660 | stack - 0x80 | stack - 0x88 | stack - 0x98 | x9
  long *v292; // stack - 0x230 | stack - 0x658 | stack - 0x6f8 | stack - 0x80 | stack - 0xc78 | x10 | x8 | x9
  unsigned long v293; // d0 | stack - 0x64f
  undefined7 v294; // stack - 0x2b8 | stack - 0x647
  char v295; // stack - 0x2b1 | stack - 0x640
  undefined7 v296; // stack - 0x2b0 | stack - 0x63f
  unsigned int v297; // stack - 0x140 | stack - 0x638 | w9
  undefined3 v298; // stack - 0x13c | stack - 0x634
  char v299; // stack - 0x10c | stack - 0x625 | stack - 0xc88 | w8
  unsigned long v300; // stack - 0x540 | x8
  unsigned int v301; // stack - 0x3d7 | stack - 0x530 | stack - 0x868 | w8
  undefined3 v302; // stack - 0x52c
  unsigned long v303; // d0 | q0 | stack - 0x508 | stack - 0x7b8
  long *v304; // q0 | stack - 0x3b0 | stack - 0x500 | x8
  long *v305; // d0 | stack - 0x3a8 | stack - 0x4f8 | x8
  long *v306; // q0 | stack - 0x3a0 | stack - 0x4f0 | x23
  long *v307; // d1 | stack - 0x398 | stack - 0x4e8 | x27
  long *v308; // d1 | q1 | stack - 0x390 | stack - 0x4e0
  long *v309; // d1 | q1 | stack - 0x388 | stack - 0x4d8
  long *v310; // q1 | stack - 0x380 | stack - 0x4d0
  long *v311; // d0 | stack - 0x378 | stack - 0x4c8
  unsigned long v312; // d1 | q0 | stack - 0x370 | stack - 0x4c0
  unsigned long v313; // d0 | q1 | stack - 0x368 | stack - 0x4b8
  unsigned long v314; // d0 | q0 | stack - 0x360 | stack - 0x4b0
  unsigned long v315; // d1 | q0 | stack - 0x358 | stack - 0x4a8
  unsigned long v316; // d1 | q1 | stack - 0x350 | stack - 0x4a0
  unsigned long v317; // d1 | q1 | stack - 0x348 | stack - 0x498
  unsigned long v318; // d0 | q1 | stack - 0x340 | stack - 0x490
  unsigned long v319; // d0 | q0 | stack - 0x338 | stack - 0x488
  unsigned long v320; // d1 | q0 | stack - 0x330 | stack - 0x480
  unsigned long v321; // d0 | q1 | stack - 0x328 | stack - 0x478
  unsigned long v322; // d0 | q0 | stack - 0x320 | stack - 0x470
  unsigned long v323; // d1 | q0 | stack - 0x318 | stack - 0x468
  unsigned long v324; // d0 | q1 | stack - 0x310 | stack - 0x460
  unsigned long v325; // d0 | q0 | stack - 0x308 | stack - 0x458
  unsigned long v326; // q0 | stack - 0x300 | stack - 0x450 | x8
  unsigned int v327; // stack - 0x434 | stack - 0x8c0 | w8
  undefined3 v328; // stack - 0x430
  undefined3 v329; // stack - 0x404
  unsigned long v330; // stack - 0x3f0 | x8
  char v331; // stack - 0x3d0 | stack - 0xc24 | w14 | w28
  undefined7 v332; // stack - 0x3cf
  char v333; // stack - 0x3c8
  undefined7 v334; // q0 | stack - 0x3c7 | stack - 0xa08
  unsigned int v335; // stack - 0x3c0
  unsigned int v336; // stack - 0x2d5 | stack - 0x3bc | w9
  unsigned int v337; // stack - 0x3b8
  unsigned int v338; // stack - 0x2dd | stack - 0x3b4 | stack - 0x405 | w8 | w9
  long *v339; // d0 | q1 | stack - 0x3b0 | stack - 0xa68 | stack - 0xc30 | stack - 0xc50 | x22 | x23 | x8
  long *v340; // d0 | q0 | stack - 0x3a8 | stack - 0xa60
  long *v341; // d1 | q0 | stack - 0x3a0 | stack - 0xa58
  long *v342; // d0 | d1 | q1 | stack - 0x398 | stack - 0xa50
  long *v343; // d0 | q0 | q1 | stack - 0x390 | stack - 0xa48
  long *v344; // d1 | q0 | stack - 0x388 | stack - 0xa40
  long *v345; // d1 | q1 | stack - 0x380 | stack - 0xa38
  long *v346; // d0 | q1 | stack - 0x378 | stack - 0xa30 | x8
  unsigned long v347; // q0 | stack - 0x370
  unsigned long v348; // d0 | stack - 0x368
  unsigned long v349; // q0 | stack - 0x360
  unsigned long v350; // d1 | stack - 0x358
  unsigned long v351; // q1 | stack - 0x350
  unsigned long v352; // d1 | stack - 0x348
  unsigned long v353; // q1 | stack - 0x340
  unsigned long v354; // d0 | stack - 0x338
  unsigned long v355; // q0 | stack - 0x330
  unsigned long v356; // d0 | stack - 0x328
  unsigned long v357; // q0 | stack - 0x320
  unsigned long v358; // d1 | stack - 0x318
  unsigned long v359; // q1 | stack - 0x310
  unsigned long v360; // d0 | stack - 0x308
  unsigned long v361; // q0 | stack - 0x300
  unsigned int v362; // stack - 0x2d0 | stack - 0x2e0 | w8
  undefined3 v363; // stack - 0x2dc
  unsigned int v364; // stack - 0x2c8 | stack - 0x2d8 | w8
  undefined3 v365; // stack - 0x2d4
  unsigned int v366; // stack - 0x2d0 | stack - 0x2e0 | stack - 0x890 | w8
  undefined3 v367; // stack - 0x2cc | stack - 0x2dc
  unsigned int v368; // stack - 0x2c8 | stack - 0x2d8 | stack - 0x888 | w8
  undefined3 v369; // stack - 0x2c4 | stack - 0x2d4
  char v370 [7]; // stack - 0x10c | stack - 0x2b8
  char v371; // stack - 0x108 | stack - 0x2b1
  undefined7 v372; // stack - 0x107 | stack - 0x2b0
  char v373; // stack - 0x2a9
  long *v374; // q1 | q3 | stack - 0x108 | stack - 0x2a8 | stack - 0xf8
  long *v375; // d1 | stack - 0x2a0 | stack - 0xf0
  long *v376; // q1 | stack - 0x298 | stack - 0xe8
  long *v377; // d0 | d2 | stack - 0x290 | stack - 0xe0 | stack - 0xf0
  long *v378; // q0 | q2 | stack - 0x288 | stack - 0xd8 | stack - 0xe8
  long *v379; // d2 | stack - 0x280 | stack - 0xd0 | stack - 0xe0
  long *v380; // q2 | stack - 0x278 | stack - 0xc8 | stack - 0xd8
  long *v381; // d1 | d3 | stack - 0x270 | stack - 0xc0 | stack - 0xd0
  long *v382; // q1 | q3 | stack - 0x268 | stack - 0xb8 | stack - 0xc8
  long *v383; // d0 | stack - 0x260 | stack - 0xb0
  long *v384; // q0 | stack - 0x258 | stack - 0xa8
  long *v385; // d0 | d1 | d2 | stack - 0x250 | stack - 0xa0 | stack - 0xb0
  long *v386; // q0 | q1 | q2 | stack - 0x248 | stack - 0x98 | stack - 0xa8
  long *v387; // d0 | d1 | stack - 0x240 | stack - 0x90 | stack - 0xa0
  long *v388; // q0 | q1 | stack - 0x238 | stack - 0x88 | stack - 0x98
  long *v389; // stack - 0x230 | stack - 0x80 | x8
  unsigned long v390; // d0 | stack - 0x120 | stack - 0x208 | stack - 0x6f0 | stack - 0x6f8 | x21 | x8
  long *v391; // d1 | d3 | q1 | stack - 0x100 | stack - 0x108 | stack - 0x1f0 | stack - 0x2b0
  long *v392; // d0 | q1 | q3 | stack - 0x100 | stack - 0x1e8 | stack - 0x2a8 | stack - 0xf8
  long *v393; // d0 | d1 | q0 | stack - 0x1e0 | stack - 0xf0 | stack - 0xf8
  long *v394; // d1 | q0 | q1 | stack - 0x1d8 | stack - 0xe8 | stack - 0xf0
  long *v395; // d0 | d1 | d2 | q1 | stack - 0x1d0 | stack - 0x290 | stack - 0xe0 | stack - 0xe8
  long *v396; // d0 | q0 | q1 | q2 | stack - 0x1c8 | stack - 0x288 | stack - 0xd8 | stack - 0xe0
  long *v397; // d0 | d2 | q0 | stack - 0x1c0 | stack - 0x280 | stack - 0xd0 | stack - 0xd8
  long *v398; // d1 | q0 | q2 | stack - 0x1b8 | stack - 0x278 | stack - 0xc8 | stack - 0xd0
  long *v399; // d1 | d3 | q1 | stack - 0x1b0 | stack - 0x270 | stack - 0xc0 | stack - 0xc8
  long *v400; // d0 | q1 | q3 | stack - 0x1a8 | stack - 0x268 | stack - 0xb8 | stack - 0xc0
  long *v401; // d0 | q0 | stack - 0x1a0 | stack - 0xb0 | stack - 0xb8
  long *v402; // d1 | q0 | stack - 0x198 | stack - 0xa8 | stack - 0xb0
  long *v403; // d1 | d2 | q1 | stack - 0x190 | stack - 0x250 | stack - 0xa0 | stack - 0xa8
  long *v404; // d0 | q1 | q2 | stack - 0x188 | stack - 0x248 | stack - 0x98 | stack - 0xa0
  long *v405; // d0 | d1 | q0 | stack - 0x180 | stack - 0x240 | stack - 0x90 | stack - 0x98
  long *v406; // d1 | q0 | q1 | stack - 0x178 | stack - 0x238 | stack - 0x88 | stack - 0x90
  long *v407; // q1 | stack - 0x170 | stack - 0x230 | stack - 0x80 | stack - 0x88 | x8 | x9
  unsigned int v408; // stack - 0x140 | stack - 0x638 | w9
  undefined3 v409; // stack - 0x13c
  long *v410; // stack - 0x130 | x27
  unsigned short v411; // stack - 0x11f | w9
  char v412; // stack - 0x11d | stack - 0x6fd | w9
  unsigned int v413; // stack - 0x11c | stack - 0x135 | stack - 0x13d | stack - 0x431 | stack - 0x6fc | w21 | w23 | w27 | w8 | w9
  char v414; // stack - 0x118 | stack - 0x6f1 | w21
  undefined7 v415; // stack - 0x117
  unsigned int v416; // stack - 0x110 | stack - 0x3b8 | stack - 0xc38 | stack - 0xc90 | w10 | w26 | w8 | w9
  unsigned int v417; // stack - 0x10c | stack - 0x3b4 | stack - 0xc70 | stack - 0xc88 | w22 | w23 | w8
  char v418; // stack - 0x108
  undefined7 v419; // stack - 0x107
  long *v420; // d0 | d1 | d3 | q1 | stack - 0x100 | stack - 0x1e8 | stack - 0x2a0 | stack - 0x2b0 | stack - 0xf0 | stack - 0xf8
  long *v421; // d0 | q0 | q1 | q3 | stack - 0x1e0 | stack - 0x298 | stack - 0x2a8 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8
  long *v422; // d0 | d1 | d2 | q0 | stack - 0x1d8 | stack - 0x290 | stack - 0xe0 | stack - 0xe8 | stack - 0xf0
  long *v423; // d1 | q0 | q1 | q2 | stack - 0x1d0 | stack - 0x288 | stack - 0xd8 | stack - 0xe0 | stack - 0xe8
  long *v424; // d0 | d1 | d2 | q1 | stack - 0x1c8 | stack - 0x280 | stack - 0x290 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0
  long *v425; // d0 | q0 | q1 | q2 | stack - 0x1c0 | stack - 0x278 | stack - 0x288 | stack - 0xc8 | stack - 0xd0 | stack - 0xd8
  long *v426; // d0 | d1 | d2 | d3 | q0 | stack - 0x1b8 | stack - 0x270 | stack - 0x280 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0
  long *v427; // d1 | q0 | q1 | q2 | q3 | stack - 0x1b0 | stack - 0x268 | stack - 0x278 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8
  long *v428; // d0 | d1 | d3 | q1 | stack - 0x1a8 | stack - 0x260 | stack - 0x270 | stack - 0xb0 | stack - 0xb8 | stack - 0xc0
  long *v429; // d0 | q0 | q1 | q3 | stack - 0x1a0 | stack - 0x258 | stack - 0x268 | stack - 0xa8 | stack - 0xb0 | stack - 0xb8
  long *v430; // d0 | d1 | d2 | q0 | stack - 0x198 | stack - 0x250 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0
  long *v431; // d1 | q0 | q1 | q2 | stack - 0x190 | stack - 0x248 | stack - 0x98 | stack - 0xa0 | stack - 0xa8
  long *v432; // d0 | d1 | d2 | q1 | stack - 0x188 | stack - 0x240 | stack - 0x250 | stack - 0x90 | stack - 0x98 | stack - 0xa0
  long *v433; // d0 | q0 | q1 | q2 | stack - 0x180 | stack - 0x238 | stack - 0x248 | stack - 0x88 | stack - 0x90 | stack - 0x98
  long *v434; // d0 | d1 | q0 | stack - 0x178 | stack - 0x230 | stack - 0x240 | stack - 0x80 | stack - 0x88 | stack - 0x90 | x8
  long *v435; // q0 | q1 | stack - 0x170 | stack - 0x238 | stack - 0x80 | stack - 0x88 | x9
  long *v436; // stack - 0x230 | stack - 0x80 | x8 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v28,a1);
  v15 = ((unsigned int *)&v28)[1];
  if ((char)v28 != '\xff') {
    v264 = (char)((unsigned long)v28 >> 0x10);
    v263 = (unsigned long)v28 >> 8;
    v265 = ((char *)&v28)[3];
    v30 = v28;
    v266 = ((unsigned int *)&v28)[1];
    v268 = (unsigned long)v118 >> 0x20;
    v267 = SUB84(v118,0);
    v76 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v30);
    *a0 = 0xfffffffffffffffe;
    a0[1] = v76;
    return;
  }
  v105 = (long *)(unsigned long)((unsigned int *)&v28)[1];
  v28 = (long *)0xfffffffffffffffe;
  v171 = 0;
  if (!v15) {
    v76 = __RNCINvXs18_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointRegisterNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs4_0Bb_();
    *a0 = 0xfffffffffffffffe;
    a0[1] = v76;
    goto label_10615d698;
  }
  v102 = *(char *)a2;
  if (v102 == '\x01') {
    *(unsigned __int128 *)v9 = *(char (*)[16])((long)a2 + 1);
    v268 = SUB164(*(unsigned __int128 *)v9,0xc);
    v267 = SUB164(*(unsigned __int128 *)v9,8);
    v266 = SUB164(*(unsigned __int128 *)v9,4);
    v265 = SUB161(*(unsigned __int128 *)v9,3);
    v264 = SUB161(*(unsigned __int128 *)v9,2);
    v263 = SUB161(*(unsigned __int128 *)v9,1);
    v30 = SUB161(*(unsigned __int128 *)v9,0);
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v29,&v30,0);
  }
  v32 = v102 == '\x01';
  __RINvXsv_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB6_7InodeIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v31,a1,&v32);
  v18 = v331;
  v14 = v31;
  if (v331 != '\x02') { // branch-flip
    v101 = (long *)&v33;
    v181 = CONCAT17(v333,v332);
    v182 = v334;
    *(unsigned int *)&v9[8] = v337;
    *(unsigned long *)v9 = CONCAT44(v336,v335);
    *(unsigned int *)&v9[0xc] = v338;
    v185 = SUB168(*(unsigned __int128 *)v9,8);
    v184 = (undefined7)(CONCAT44(v336,v335) >> 8);
    v183 = (char)v335;
    if (v15 == 1) {
label_10615bcf8:
      v106 = 0;
      v102 = '\x02';
label_10615d3f0:
      v72 = v118;
      v101 = v28;
      if (v28 == (long *)0xfffffffffffffffe) {
        v76 = __RNCINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs9_0Bb_();
        *a0 = 0xfffffffffffffffe;
        a0[1] = v76;
        if (!v171)
          return;
        __RNvXsz_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&v61);
        return;
      }
      memcpy(&v63,&v64,0x168);
      v266 = (unsigned long)v101 >> 0x20;
      v265 = (char)((unsigned long)v101 >> 0x18);
      v264 = (char)((unsigned long)v101 >> 0x10);
      v263 = (unsigned long)v101 >> 8;
      v30 = (char)v101;
      v268 = (unsigned long)v72 >> 0x20;
      v267 = SUB84(v72,0);
      if (v171 & 1) { // branch-flip
        v339 = v174;
        v340 = v175;
        v341 = v176;
        v342 = v177;
        v343 = v67;
        v344 = v178;
        v345 = v179;
        v346 = v180;
        v334 = SUB167(*(unsigned __int128 *)v172,9);
        v333 = SUB161(*(unsigned __int128 *)v172,8);
        v332 = SUB167(*(unsigned __int128 *)v172,1);
        v331 = SUB161(*(unsigned __int128 *)v172,0);
        v338 = SUB164(*(unsigned __int128 *)v173,0xc);
        v337 = SUB164(*(unsigned __int128 *)v173,8);
        v336 = SUB164(*(unsigned __int128 *)v173,4);
        v335 = SUB164(*(unsigned __int128 *)v173,0);
        v31 = v61;
        if (v106) {
          if (v102 != '\x02') {
            a0[0x32] = CONCAT71(v184,v183);
            a0[0x33] = v185;
            *(unsigned long *)((long)a0 + 0x181) = v181;
            *(unsigned long *)((long)a0 + 0x189) = CONCAT17(v183,v182);
            memcpy(a0,&v30,0x178);
            a0[0x3c] = (unsigned long)v342;
            a0[0x3d] = (unsigned long)v343;
            a0[0x3e] = (unsigned long)v344;
            a0[0x3f] = (unsigned long)v345;
            a0[0x40] = (unsigned long)v346;
            a0[0x34] = (unsigned long)v31;
            a0[0x35] = CONCAT71(v332,v331);
            a0[0x36] = CONCAT71(v334,v333);
            a0[0x37] = CONCAT44(v336,v335);
            a0[0x38] = CONCAT44(v338,v337);
            a0[0x39] = (unsigned long)v339;
            a0[0x3a] = (unsigned long)v340;
            a0[0x3b] = (unsigned long)v341;
            a0[0x2f] = (unsigned long)v14;
            *(char *)&a0[0x30] = v18;
            a0[0x41] = (unsigned long)v105;
            *(char *)&a0[0x42] = v102;
            return;
          }
          v76 = __RNCINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsc_0Bb_();
        }
        else {
          v76 = __RNCINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsb_0Bb_();
        }
        *a0 = 0xfffffffffffffffe;
        a0[1] = v76;
        __RNvXsz_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&v31);
      }
      else {
        v76 = __RNCINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsa_0Bb_();
        *a0 = 0xfffffffffffffffe;
        a0[1] = v76;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint26HistoryCheckpointInodeKindEBF_(&v30);
      return;
    }
    if (v102) {
      *(unsigned __int128 *)v9 = *(char (*)[16])((long)a2 + 1);
      v268 = SUB164(*(unsigned __int128 *)v9,0xc);
      v267 = SUB164(*(unsigned __int128 *)v9,8);
      v266 = SUB164(*(unsigned __int128 *)v9,4);
      v265 = SUB161(*(unsigned __int128 *)v9,3);
      v264 = SUB161(*(unsigned __int128 *)v9,2);
      v263 = SUB161(*(unsigned __int128 *)v9,1);
      v30 = SUB161(*(unsigned __int128 *)v9,0);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v34,&v30,1);
    }
    v72 = (long *)__RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(&v30,a1);
    v27 = v268;
    v25 = v267;
    v24 = v266;
    v22 = v265;
    v78 = v264;
    v80 = v263;
    v81 = v30;
    if (v270 == 2) {
      v72 = (long *)CONCAT44(v266,CONCAT13(v265,CONCAT12(v264,CONCAT11(v263,v30))));
label_10615d588:
      v43 = (long *)0x1091c5aaf;
      v56 = (long *)0x33;
      v266 = (unsigned long)&v43 >> 0x20;
      v265 = (char)((unsigned long)&v43 >> 0x18);
      v264 = (char)((unsigned long)&v43 >> 0x10);
      v263 = (unsigned long)&v43 >> 8;
      v30 = (char)&v43;
      v268 = 1;
      v267 = 0x62ff84c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v31,0x10942f32d,&v30);
      v336 = (unsigned int)((unsigned long)v72 >> 0x20);
      v335 = SUB84(v72,0);
      v75 = (long **)&v31;
      goto label_10615d5d4;
    }
    v57 = v269;
    v73 = a2; // branch-flip
    if (v269) {
      v74 = &v35;
      v30 = SUB161(*(unsigned __int128 *)v34,0);
      v263 = SUB161(*(unsigned __int128 *)v34,1);
      v264 = SUB161(*(unsigned __int128 *)v34,2);
      v265 = SUB161(*(unsigned __int128 *)v34,3);
      v266 = SUB164(*(unsigned __int128 *)v34,4);
      v267 = SUB164(*(unsigned __int128 *)v34,8);
      v268 = SUB164(*(unsigned __int128 *)v34,0xc);
      if (v269 != 1) { // branch-flip
        if ((v269 != 2) || (v270 & 1)) {
label_10615cf64:
          v266 = (unsigned long)&v57 >> 0x20;
          v265 = (char)((unsigned long)&v57 >> 0x18);
          v264 = (char)((unsigned long)&v57 >> 0x10);
          v263 = (unsigned long)&v57 >> 8;
          v30 = (char)&v57;
          v268 = 1;
          v267 = 0x6d37cb4;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v58,0x10935f570,&v30);
          v72 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v58);
          v80 = 0;
          v81 = '\0';
          v105 = (long *)0xfffffffffffffffe;
          goto label_10615d048;
        }
        if (v102) {
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v36,&v30,2);
          v81 = v30;
          v80 = v263;
          v78 = v264;
          v22 = v265;
          v24 = v266;
          v25 = v267;
          v27 = v268;
        }
        v268 = v27;
        v267 = v25;
        v266 = v24;
        v265 = v22;
        v264 = v78;
        v263 = v80;
        v30 = v81;
        __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v31,a1);
        v24 = ((unsigned int *)&v31)[1];
        if ((char)v31 != 0xff) {
          v264 = (char)((unsigned long)v31 >> 0x10);
          v263 = (unsigned long)v31 >> 8;
          v265 = ((char *)&v31)[3];
          v30 = (char)v31;
          v266 = ((unsigned int *)&v31)[1];
          v268 = (unsigned int)((undefined7)v332 >> 0x18);
          v267 = (unsigned int)CONCAT71(v332,v331);
          v70 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v30);
label_10615cd74:
          v43 = (long *)0x1091c59f5;
          v56 = (long *)0x37;
          v266 = (unsigned long)&v43 >> 0x20;
          v265 = (char)((unsigned long)&v43 >> 0x18);
          v264 = (char)((unsigned long)&v43 >> 0x10);
          v263 = (unsigned long)&v43 >> 8;
          v30 = (char)&v43;
          v268 = 1;
          v267 = 0x62ff84c;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v31,0x10942eee4,&v30);
          v336 = (unsigned int)(v70 >> 0x20);
          v335 = (unsigned int)v70;
          goto label_10615d020;
        }
        v49 = NULL;
        if (!((unsigned int *)&v31)[1]) {
          v70 = __RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Bb_();
          if (v49) {
            v71 = *v49;
            *v49 = v71 + -1;
            LORelease();
            if (v71 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetE9drop_slowBK_(&v49);
            }
          }
          goto label_10615cd74; // crossjump-dupe
        }
        if (v102) {
          v268 = SUB154(v53._0_15_,0xb);
          v267 = SUB154(v53._0_15_,7);
          v266 = SUB154(v53._0_15_,3);
          v265 = SUB151(v53._0_15_,2);
          v264 = SUB151(v53._0_15_,1);
          v263 = (unsigned char)v53._0_15_;
          v30 = v36;
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v5[1],&v30,0);
        }
        v5[0] = v102 != '\0';
        __RINvXs13_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB7_21RepositoryFileVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEBb_(&v31,a1,v5);
        v72 = v31;
        memcpy(&v9,&v8,0x10);
        v81 = (char)v31;
        if ((char)v31 == '\x02') {
          memcpy(&v8[9],&v332,7);
          v8[8] = v331;
          v76 = *(unsigned long *)&v8[8];
          *(unsigned long *)&v7[8] = 0x3d;
          *(unsigned long *)v7 = 0x1091c5696;
          v266 = (unsigned long)v7 >> 0x20;
          v265 = (char)((unsigned long)v7 >> 0x18);
          v264 = (char)((unsigned long)v7 >> 0x10);
          v263 = (unsigned long)v7 >> 8;
          v30 = (char)v7;
          v268 = 1;
          v267 = 0x62ff84c;
          memcpy(&v8,&v9,0x10);
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v43,0x10942df64,&v30);
          *(unsigned __int128 *)v8 = CONCAT88(v76,*(unsigned long *)v8);
          v266 = 0xffffffff;
          v265 = 0xff;
          v264 = 0xff;
          v263 = 0xff;
          v30 = '\xff';
          v70 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v43,&v30);
          v105 = a2;
label_10615c8e8:
          if (v49) {
            v71 = *v49;
            *v49 = v71 + -1;
            LORelease();
label_10615c8fc:
            if (v71 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetE9drop_slowBK_(&v49);
            }
          }
label_10615cd4c:
          v73 = v105;
          if ((v81 == '\x01') && ((long *)0x2 <= v105)) {
label_10615cd68:
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,(long)v105 << 5,8);
          }
          goto label_10615cd74;
        }
        v105 = v339;
        memcpy(&v6[1],&v334,7);
        v6[0] = v333;
        *(unsigned int *)&v6[8] = v335;
        *(unsigned int *)&v6[0xc] = v336;
        v415 = SUB167(*(unsigned __int128 *)v6,9);
        v414 = v335;
        v413 = (unsigned int)((undefined7)v334 >> 0x18);
        v412 = (char)((undefined7)v334 >> 0x10);
        v411 = (unsigned short)v334;
        v40 = v333;
        v74 = (unsigned long *)CONCAT71(v332,v331);
        v417 = v338;
        v416 = v337;
        v117 = v339;
        v116 = v74;
        if (v24 != 1) { // branch-flip
          if (v102) {
            v268 = SUB154(v53._0_15_,0xb);
            v267 = SUB154(v53._0_15_,7);
            v266 = SUB154(v53._0_15_,3);
            v265 = SUB151(v53._0_15_,2);
            v264 = SUB151(v53._0_15_,1);
            v263 = (unsigned char)v53._0_15_;
            v30 = v36;
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v37,&v30,1);
          }
          v48 = v102 != '\0';
          __RINvXsx_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetENtB6_9Versioned16decode_versionedRShEB16_(&v30,a1,&v48);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetENtB5_5ErrorEINtB5_7ContextB1a_B2E_E12with_contextNtNtB1f_6string6StringNCINvXs21_NtB1M_18history_checkpointNtB3X_32HistoryCheckpointWorktreeSymlinkNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3X_23CheckpointHashingReaderEEs1_0EB1M_(&v31,&v30);
          v73 = v31;
          if (!v31) {
            v70 = CONCAT71(v332,v331);
            goto label_10615c8e8;
          }
          v101 = (long *)CONCAT71(v332,v331);
          if (v49) {
            v70 = *v49;
            *v49 = v70 + -1;
            LORelease();
            if (v70 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14symlink_target13SymlinkTargetE9drop_slowBK_(&v49);
            }
          }
          v49 = v73;
          v410 = v101;
          if (3 <= v24) {
            v103 = v24 - 2;
            do {
              v70 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
              if (v70) {
                if (!v49) goto label_10615cd4c;
                v71 = *v49;
                *v49 = v71 + -1;
                LORelease();
                v117 = v105;
                goto label_10615c8fc;
              }
              v103 -= 1;
            } while (v103);
            goto label_10615c1f8;
          }
        }
        else {
label_10615c1f8:
          v73 = v49;
          if (!v49) {
            v70 = __RNCINvXs21_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_32HistoryCheckpointWorktreeSymlinkNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs3_0Bb_();
            if ((!v81) || (v105 <= (long *)0x1)) goto label_10615cd74;
            goto label_10615cd68;
          }
        }
        v254 = (long *)CONCAT44(v417,v416);
        *(unsigned short *)&v12[1] = v411;
        v12[0] = v40;
        v12[3] = v412;
        *(unsigned int *)&v12[4] = v413;
        v12[8] = v414;
        memcpy(&v12[9],&v415,7);
        v105 = (long *)0x8000000000000006;
        v101 = v410;
      }
      else {
        if (v270 & 1) goto label_10615cf64;
        if (v102) {
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v38,&v30,1);
          v81 = v30;
          v80 = v263;
          v78 = v264;
          v22 = v265;
          v24 = v266;
          v25 = v267;
          v27 = v268;
        }
        v268 = v27;
        v267 = v25;
        v266 = v24;
        v265 = v22;
        v264 = v78;
        v263 = v80;
        v30 = v81;
        __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v31,a1);
        v24 = ((unsigned int *)&v31)[1];
        if ((char)v31 != 0xff) { // branch-flip
          v264 = (char)((unsigned long)v31 >> 0x10);
          v263 = (unsigned long)v31 >> 8;
          v265 = ((char *)&v31)[3];
          v30 = (char)v31;
          v266 = ((unsigned int *)&v31)[1];
          v268 = (unsigned int)((undefined7)v332 >> 0x18);
          v267 = (unsigned int)CONCAT71(v332,v331);
          v73 = (long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v30);
        }
        else {
          v43 = (long *)0xfffffffffffffffe;
          if (((unsigned int *)&v31)[1]) { // branch-flip
            if (v102) {
              v268 = SUB164(*(unsigned __int128 *)v38,0xc);
              v267 = SUB164(*(unsigned __int128 *)v38,8);
              v266 = SUB164(*(unsigned __int128 *)v38,4);
              v265 = SUB161(*(unsigned __int128 *)v38,3);
              v264 = SUB161(*(unsigned __int128 *)v38,2);
              v263 = SUB161(*(unsigned __int128 *)v38,1);
              v30 = SUB161(*(unsigned __int128 *)v38,0);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v39,&v30,0);
            }
            v41 = v102 != '\0';
            __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v40,a1,&v41);
            if (v40 != '\x01') { // branch-flip
              v27 = v416;
              v328 = (undefined3)(v413 >> 8);
              ((char *)&v327)[3] = (char)v413;
              v327 = CONCAT13(((char *)&v327)[3],CONCAT12(v412,v411));
              if (v24 != 1) { // branch-flip
                v113 = CONCAT71(v415,v414);
                v20 = v417;
                v116 = (unsigned long *)(unsigned long)v416;
                if (v102) {
                  v268 = SUB164(*(unsigned __int128 *)v38,0xc);
                  v267 = SUB164(*(unsigned __int128 *)v38,8);
                  v266 = SUB164(*(unsigned __int128 *)v38,4);
                  v265 = SUB161(*(unsigned __int128 *)v38,3);
                  v264 = SUB161(*(unsigned __int128 *)v38,2);
                  v263 = SUB161(*(unsigned __int128 *)v38,1);
                  v30 = SUB161(*(unsigned __int128 *)v38,0);
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v42,&v30,1);
                }
                v44 = v102 != '\0';
                __RINvXs13_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB7_21RepositoryFileVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEBb_(&v30,a1,&v44);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtNtCs3D23YHuNlAj_7deltadb10repository3dag21RepositoryFileVersionNtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs27_NtB1g_18history_checkpointNtB3O_32HistoryCheckpointWorktreeFileRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3O_23CheckpointHashingReaderEEs1_0EB1g_(&v31,&v30);
                v80 = (unsigned char)v31;
                v79 = (unsigned int)(unsigned char)v31;
                if (v79 != 2) { // branch-flip
                  v101 = v339;
                  v302 = (undefined3)((unsigned long)v31 >> 0x28);
                  memcpy(&v7[1],&v334,7);
                  v7[0] = v333;
                  *(unsigned int *)&v7[8] = v335;
                  *(unsigned int *)&v7[0xc] = v336;
                  v115 = CONCAT71(v332,v331);
                  v300 = CONCAT44(v338,v337);
                  v301 = *(unsigned int *)((char *)&v31 + 1);
                  v110 = v20;
                  if (v24 < 3) {
                    v73 = (long *)__RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0Bb_();
                    if ((v80) && ((long *)0x2 <= v101))
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v115,(long)v101 << 5,8);
                    goto label_10615c5b4;
                  }
                  v114 = v339;
                  v117 = (long *)CONCAT44(((unsigned int *)&v117)[1],v79);
                  if (v102) {
                    v268 = SUB164(*(unsigned __int128 *)v38,0xc);
                    v267 = SUB164(*(unsigned __int128 *)v38,8);
                    v266 = SUB164(*(unsigned __int128 *)v38,4);
                    v265 = SUB161(*(unsigned __int128 *)v38,3);
                    v264 = SUB161(*(unsigned __int128 *)v38,2);
                    v263 = SUB161(*(unsigned __int128 *)v38,1);
                    v30 = SUB161(*(unsigned __int128 *)v38,0);
                    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v45,&v30,2);
                  }
                  v46 = v102 != '\0';
                  __RINvXsB_NtCs3D23YHuNlAj_7deltadb9file_treeINtB6_12ModeRegisterNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v30,a1,&v46);
                  __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb9file_tree12ModeRegisterNtNtB1f_5delta7DeltaIdENtB5_5ErrorEINtB5_7ContextB1a_B2m_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs27_NtB1f_18history_checkpointNtB3V_32HistoryCheckpointWorktreeFileRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3V_23CheckpointHashingReaderEEs3_0EB1f_(&v31,&v30);
                  v112 = v31;
                  v78 = (char)v337;
                  if ((v337 & 0xff) != 2) { // branch-flip
                    memcpy(&v5[1],&v332,7);
                    v5[0] = v331;
                    v5[8] = v333;
                    memcpy(&v5[9],&v334,7);
                    v330 = CONCAT44(v336,v335);
                    v329 = (undefined3)(v338 >> 8);
                    v33._0_3_ = (undefined3)(v337 >> 8);
                    ((char *)&v33)[3] = (char)v338;
                    if (v24 != 3) {
                      if (v102) {
                        v268 = SUB164(*(unsigned __int128 *)v38,0xc);
                        v267 = SUB164(*(unsigned __int128 *)v38,8);
                        v266 = SUB164(*(unsigned __int128 *)v38,4);
                        v265 = SUB161(*(unsigned __int128 *)v38,3);
                        v264 = SUB161(*(unsigned __int128 *)v38,2);
                        v263 = SUB161(*(unsigned __int128 *)v38,1);
                        v30 = SUB161(*(unsigned __int128 *)v38,0);
                        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v47,&v30,3);
                      }
                      __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(&v30,a1);
                      v26 = v268;
                      v25 = v267;
                      v104 = v266;
                      v23 = v265;
                      v22 = v264;
                      v21 = v263;
                      v81 = v30;
                      if (v270 == 2) {
                        v267 = CONCAT13(v265,CONCAT12(v264,CONCAT11(v263,v30)));
                        v268 = v266;
                        v266 = 0xffffffff;
                        v265 = 0xff;
                        v264 = 0xff;
                        v263 = 0xff;
                        v30 = '\xfe';
                        goto label_10615c964;
                      }
                      v69 = v269;
                      v30 = SUB161(*(unsigned __int128 *)v47,0); // branch-flip
                      v263 = SUB161(*(unsigned __int128 *)v47,1);
                      v264 = SUB161(*(unsigned __int128 *)v47,2);
                      v265 = SUB161(*(unsigned __int128 *)v47,3);
                      v266 = SUB164(*(unsigned __int128 *)v47,4);
                      v267 = SUB164(*(unsigned __int128 *)v47,8);
                      v268 = SUB164(*(unsigned __int128 *)v47,0xc);
                      if (2 <= v269) {
                        if (v269 != 2) { // branch-flip
                          if ((v269 != 3) || (v270 & 1)) goto label_10615d8b8;
                          if (v102) {
                            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v48,&v30,3);
                            v81 = v30;
                            v21 = v263;
                            v22 = v264;
                            v23 = v265;
                            v104 = v266;
                            v25 = v267;
                            v26 = v268;
                          }
                          v268 = v26;
                          v267 = v25;
                          v266 = v104;
                          v265 = v23;
                          v264 = v22;
                          v263 = v21;
                          v30 = v81;
                          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v30,a1);
                          if (v30 == '\xff') {
                            v104 = v266;
                            if (v266) { // branch-flip
                              if (v102) {
                                memcpy(&v10[1],&v37,7);
                                v10[0] = v48;
                                memcpy(&v10[8],&v370,7);
                                v10[0xf] = v371;
                                v268 = SUB164(*(unsigned __int128 *)v10,0xc);
                                v267 = SUB74(v370._0_7_,0);
                                v266 = (unsigned int)((undefined7)v37 >> 0x18);
                                v265 = (char)((undefined7)v37 >> 0x10);
                                v264 = (char)((undefined7)v37 >> 8);
                                v263 = (unsigned char)v37;
                                v30 = v48;
                                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v35 + 1,&v30,0);
                              }
                              v35 = (char *)CONCAT71(SUB87(v35,1),v102 != '\0');
                              __RINvXs4m_NtCs3D23YHuNlAj_7deltadb3gitNtB7_7BlobOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v30,a1,&v35);
                              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs24_NtB1e_18history_checkpointNtB3l_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3l_23CheckpointHashingReaderEEse_0EB1e_(&v40,&v30);
                              v19 = v415;
                              v81 = v414;
                              if (v40 != '\x01') {
                                v26 = v416;
                                v49._0_7_ = CONCAT43(v413,CONCAT12(v412,v411));
                                v22 = (char)v417;
                                do {
                                  v104 -= 1;
                                  if (!v104) {
                                    v266 = 0x80000000;
                                    v265 = 0;
                                    v264 = 0;
                                    v263 = 0;
                                    v30 = '\x03';
                                    v271 = (char)((undefined7)v19 >> 0x30);
                                    v270 = (unsigned char)((undefined7)v19 >> 0x28);
                                    v269 = (unsigned char)((undefined7)v19 >> 0x20);
                                    v63 = (unsigned int)v19;
                                    v268 = CONCAT13(v81,(undefined3)((unsigned long)v49 >> 0x20));
                                    v272 = v26;
                                    v273 = v22;
                                    v267 = (unsigned int)v49;
                                    goto label_10615c960;
                                  }
                                  v70 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                                } while (!v70);
                                v268 = v70 >> 0x20;
                                v267 = (unsigned int)v70;
                                v266 = 0xffffffff;
                                v265 = 0xff;
                                v264 = 0xff;
                                v263 = 0xff;
                                v30 = '\xfe';
                                goto label_10615c960;
                              }
                              v268 = (unsigned int)((undefined7)v415 >> 0x18);
                              v267 = (unsigned int)CONCAT71(v415,v414);
                              v266 = 0xffffffff;
                              v265 = 0xff;
                              v264 = 0xff;
                              v263 = 0xff;
                              v30 = '\xfe';
                            }
                            else {
                              v76 = __RNCINvXs24_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsa_0Bb_();
                              v268 = (unsigned long)v76 >> 0x20;
                              v267 = (unsigned int)v76;
                              v266 = 0xffffffff;
                              v265 = 0xff;
                              v264 = 0xff;
                              v263 = 0xff;
                              v30 = '\xfe';
                            }
                            goto label_10615c964;
                          }
                          v411 = CONCAT11(v264,v263);
                          v40 = v30;
label_10615cddc:
                          v412 = v265;
                          v413 = v266;
                          v415 = (undefined7)(CONCAT44(v268,v267) >> 8);
                          v414 = v267;
                          v76 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v40);
                        }
                        else {
                          if (!(v270 & 1)) {
                            if (v102) {
                              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v50,&v30,2);
                              v81 = v30;
                              v21 = v263;
                              v22 = v264;
                              v23 = v265;
                              v104 = v266;
                              v25 = v267;
                              v26 = v268;
                            }
                            v268 = v26;
                            v267 = v25;
                            v266 = v104;
                            v265 = v23;
                            v264 = v22;
                            v263 = v21;
                            v30 = v81;
                            __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v30,a1);
                            if (v30 != '\xff') {
                              v411 = CONCAT11(v264,v263);
label_10615cdcc:
                              v40 = v30;
                              goto label_10615cddc;
                            }
                            v104 = v266;
                            v35 = (char *)0xfffffffffffffffe;
                            if (v266) { // branch-flip
                              if (v102) {
                                v268 = SUB164(*(unsigned __int128 *)v50,0xc);
                                v267 = SUB164(*(unsigned __int128 *)v50,8);
                                v266 = SUB164(*(unsigned __int128 *)v50,4);
                                v265 = SUB161(*(unsigned __int128 *)v50,3);
                                v264 = SUB161(*(unsigned __int128 *)v50,2);
                                v263 = SUB161(*(unsigned __int128 *)v50,1);
                                v30 = SUB161(*(unsigned __int128 *)v50,0);
                                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v51,&v30,0);
                              }
                              v52 = v102 != '\0';
                              __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v30,a1,&v52);
                              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_5ErrorEINtB5_7ContextB1a_B1O_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs24_NtB1e_18history_checkpointNtB3n_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3n_23CheckpointHashingReaderEEs4_0EB1e_(&v40,&v30);
                              v25 = CONCAT13(v412,CONCAT21(v411,v40));
                              v105 = (long *)CONCAT44(v413,v25);
                              if (v414 == '\x02') {
                                v268 = v413;
                                v267 = v25;
label_10615c75c:
                                v266 = 0xffffffff;
                                v265 = 0xff;
                                v264 = 0xff;
                                v263 = 0xff;
                                v30 = '\xfe';
                                goto label_10615c964;
                              }
                              *(unsigned int *)&v370[3] = v417;
                              v370._0_3_ = (undefined3)(v416 >> 8);
                              v37 = CONCAT16((char)v416,(undefined6)((undefined7)v415 >> 8));
                              v48 = (char)v415;
                              v372 = v419;
                              v371 = v418;
                              if (v104 != 1) {
                                if (v102) {
                                  v268 = SUB164(*(unsigned __int128 *)v50,0xc);
                                  v267 = SUB164(*(unsigned __int128 *)v50,8);
                                  v266 = SUB164(*(unsigned __int128 *)v50,4);
                                  v265 = SUB161(*(unsigned __int128 *)v50,3);
                                  v264 = SUB161(*(unsigned __int128 *)v50,2);
                                  v263 = SUB161(*(unsigned __int128 *)v50,1);
                                  v30 = SUB161(*(unsigned __int128 *)v50,0);
                                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v53,&v30,1);
                                }
                                v36 = v102 != '\0';
                                __RINvXs4m_NtCs3D23YHuNlAj_7deltadb3gitNtB7_7BlobOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v30,a1,&v36);
                                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs24_NtB1e_18history_checkpointNtB3l_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3l_23CheckpointHashingReaderEEs6_0EB1e_(&v40,&v30);
                                v109 = v105;
                                if (v40 == '\x01') {
                                  v76 = CONCAT71(v415,v414);
label_10615c94c:
                                  v268 = (unsigned long)v76 >> 0x20;
                                  v267 = (unsigned int)v76;
                                  v266 = 0xffffffff;
                                  v265 = 0xff;
                                  v264 = 0xff;
                                  v263 = 0xff;
                                  v30 = '\xfe';
                                  goto label_10615c960;
                                }
                                v409 = (undefined3)(v413 >> 8);
                                ((char *)&v408)[3] = (char)v413;
                                v408 = CONCAT13(((char *)&v408)[3],CONCAT12(v412,v411));
                                v72 = (long *)CONCAT71(v415,v414);
                                v22 = (char)v417;
                                if (3 <= v104) { // branch-flip
                                  __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(&v30,a1);
                                  v108 = v72;
                                  if (v30 == '\x01') goto label_10615c75c;
                                  if (v263 & 1) // branch-flip
                                    v107 = (char *)0xfffffffffffffffe;
                                  else {
                                    if (v102) {
                                      v268 = SUB164(*(unsigned __int128 *)v50,0xc);
                                      v267 = SUB164(*(unsigned __int128 *)v50,8);
                                      v266 = SUB164(*(unsigned __int128 *)v50,4);
                                      v265 = SUB161(*(unsigned __int128 *)v50,3);
                                      v264 = SUB161(*(unsigned __int128 *)v50,2);
                                      v263 = SUB161(*(unsigned __int128 *)v50,1);
                                      v30 = SUB161(*(unsigned __int128 *)v50,0);
                                      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v49 + 1,&v30,2);
                                    }
                                    v49 = (long *)CONCAT71(SUB87(v49,1),v102 != '\0');
                                    __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtB1b_5delta7DeltaIdEENtB6_9Versioned16decode_versionedRShEB1b_(&v30,a1,&v49);
                                    __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtB1B_5delta7DeltaIdEENtB5_5ErrorEINtB5_7ContextB1a_B2Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs24_NtB1B_18history_checkpointNtB4x_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB4x_23CheckpointHashingReaderEEs8_0EB1B_(&v40,&v30);
                                    v107 = (char *)CONCAT44(v413,CONCAT13(v412,CONCAT21(v411,v40)));
                                    v76 = CONCAT71(v415,v414);
                                    if (v107 == (char *)0xfffffffffffffffe) goto label_10615c94c;
                                    v401 = v430;
                                    v402 = v431;
                                    v403 = v432;
                                    v404 = v433;
                                    v405 = v434;
                                    v406 = v435;
                                    v407 = v436;
                                    v393 = v422;
                                    v394 = v423;
                                    v395 = v424;
                                    v396 = v425;
                                    v397 = v426;
                                    v398 = v427;
                                    v399 = v428;
                                    v400 = v429;
                                    *(unsigned int *)&v11[4] = v417;
                                    *(unsigned int *)v11 = v416;
                                    v11[8] = v418;
                                    memcpy(&v11[9],&v419,7);
                                    v391 = v420;
                                    v392 = v421;
                                    v35 = v107;
                                    v390 = v76;
                                  }
                                  for (v103 = v104 - 3; v103; v103 = v103 + -1) {
                                    v70 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                                    if (v70) {
                                      v268 = v70 >> 0x20;
                                      v267 = (unsigned int)v70;
                                      v266 = 0xffffffff;
                                      v265 = 0xff;
                                      v264 = 0xff;
                                      v263 = 0xff;
                                      v30 = '\xfe';
                                      if (v107 <= (char *)0xfffffffffffffffd)
                                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(&v35);
                                      goto label_10615c964;
                                    }
                                  }
                                  if (v107 != (char *)0xfffffffffffffffe) { // branch-flip
                                    v413 = (unsigned long)v390 >> 0x20;
                                    v412 = (char)((unsigned long)v390 >> 0x18);
                                    v411 = (unsigned short)((unsigned long)v390 >> 8);
                                    v40 = v390;
                                    v415 = SUB167(*(unsigned __int128 *)v11,1);
                                    v414 = SUB161(*(unsigned __int128 *)v11,0);
                                    v417 = SUB164(*(unsigned __int128 *)v11,0xc);
                                    v416 = SUB164(*(unsigned __int128 *)v11,8);
                                    v419 = (undefined7)((unsigned long)v391 >> 8);
                                    v418 = SUB81(v391,0);
                                    v420 = v392;
                                    v421 = v393;
                                    v422 = v394;
                                    v423 = v395;
                                    v424 = v396;
                                    v425 = v397;
                                    v426 = v398;
                                    v427 = v399;
                                    v428 = v400;
                                    v429 = v401;
                                    v430 = v402;
                                    v431 = v403;
                                    v432 = v404;
                                    v433 = v405;
                                    v434 = v406;
                                    v435 = v407;
                                  }
                                  else {
                                    v107 = (char *)0xffffffffffffffff;
                                  }
                                }
                                else {
                                  v107 = (char *)0xffffffffffffffff;
                                }
                                v293 = CONCAT71(v37,v48);
                                memcpy(&v294,&v370,7);
                                v284 = v428;
                                v285 = v429;
                                v286 = v430;
                                v287 = v431;
                                v288 = v432;
                                v289 = v433;
                                v290 = v434;
                                v291 = v435;
                                v278 = v422;
                                v279 = v423;
                                v276 = v420;
                                v277 = v421;
                                v280 = v424;
                                v281 = v425;
                                v282 = v426;
                                v283 = v427;
                                v267 = CONCAT13(v412,CONCAT21(v411,v40));
                                *(unsigned int *)&v13[4] = v413;
                                *(unsigned int *)v13 = v267;
                                v13[8] = v414;
                                memcpy(&v13[9],&v415,7);
                                v275 = CONCAT71(v419,v418);
                                *(char *)&v272 = (char)((undefined7)v415 >> 0x30);
                                v271 = (char)((undefined7)v415 >> 0x28);
                                v270 = (unsigned char)((undefined7)v415 >> 0x20);
                                v269 = (unsigned char)((undefined7)v415 >> 0x18);
                                v63 = SUB164(*(unsigned __int128 *)v13,8);
                                v268 = v413;
                                v299 = v22;
                                v296 = v372;
                                v295 = v371;
                                v298 = v409;
                                v297 = v408;
                                v274 = v417;
                                v273 = (char)(v416 >> 0x18);
                                v272._1_3_ = (undefined3)v416;
                                v266 = (unsigned long)v107 >> 0x20;
                                v265 = (char)((unsigned long)v107 >> 0x18);
                                v264 = (char)((unsigned long)v107 >> 0x10);
                                v263 = (unsigned long)v107 >> 8;
                                v30 = (char)v107;
                                v292 = v105;
                                goto label_10615c960;
                              }
                              v76 = __RNCINvXs24_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsa_0Bb_();
                            }
                            else {
                              v76 = __RNCINvXs24_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs9_0Bb_();
                            }
                            v268 = (unsigned long)v76 >> 0x20;
                            v267 = (unsigned int)v76;
                            v266 = 0xffffffff;
                            v265 = 0xff;
                            v264 = 0xff;
                            v263 = 0xff;
                            v30 = '\xfe';
                            goto label_10615c964;
                          }
label_10615d8b8:
                          v266 = (unsigned long)&v69 >> 0x20;
                          v265 = (char)((unsigned long)&v69 >> 0x18);
                          v264 = (char)((unsigned long)&v69 >> 0x10);
                          v263 = (unsigned long)&v69 >> 8;
                          v30 = (char)&v69;
                          v268 = 1;
                          v267 = 0x6d37cb4;
                          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v40,0x10935f570,&v30);
                          v76 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v40);
                        }
                        v268 = (unsigned long)v76 >> 0x20;
                        v267 = (unsigned int)v76;
                        v266 = 0xffffffff;
                        v265 = 0xff;
                        v264 = 0xff;
                        v263 = 0xff;
                        v30 = '\xfe';
                      }
                      else if (v269) { // branch-flip
                        if ((v269 != 1) || (!(v270 & 1))) goto label_10615d8b8;
                        v266 = 0x80000000;
                        v265 = 0;
                        v264 = 0;
                        v263 = 0;
                        v30 = '\x01';
                        v267 = v25;
                        v268 = v26;
                      }
                      else {
                        if (v270 & 1) goto label_10615d8b8;
                        if (v102) {
                          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v36,&v30,0);
                          v81 = v30;
                          v21 = v263;
                          v22 = v264;
                          v23 = v265;
                          v104 = v266;
                          v25 = v267;
                          v26 = v268;
                        }
                        v268 = v26;
                        v267 = v25;
                        v266 = v104;
                        v265 = v23;
                        v264 = v22;
                        v263 = v21;
                        v30 = v81;
                        __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v30,a1);
                        if (v30 != '\xff') {
                          v411 = CONCAT11(v264,v263);
                          goto label_10615cdcc;
                        }
                        v104 = v266;
                        if (v266) { // branch-flip
                          if (v102) {
                            v268 = SUB154(v53._0_15_,0xb);
                            v267 = SUB154(v53._0_15_,7);
                            v266 = SUB154(v53._0_15_,3);
                            v265 = SUB151(v53._0_15_,2);
                            v264 = SUB151(v53._0_15_,1);
                            v263 = (unsigned char)v53._0_15_;
                            v30 = v36;
                            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v49 + 1,&v30,0);
                          }
                          v49 = (long *)CONCAT71(SUB87(v49,1),v102 != '\0');
                          __RINvXsS_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_21FragmentIndexSnapshotNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v30,a1,&v49);
                          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtB1f_5delta7DeltaIdENtB5_5ErrorEINtB5_7ContextB1a_B2B_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs24_NtB1f_18history_checkpointNtB4a_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB4a_23CheckpointHashingReaderEEs0_0EB1f_(&v40,&v30);
                          v19 = v415;
                          v26 = v413;
                          v16 = v63;
                          v25 = CONCAT13(v412,CONCAT21(v411,v40));
                          v107 = (char *)CONCAT44(v413,v25);
                          v63 = (unsigned int)CONCAT71(v415,v414);
                          v17 = v63;
                          if (v107 != (char *)0xffffffffffffffff) { // branch-flip
                            v383 = v430;
                            v384 = v431;
                            v385 = v432;
                            v386 = v433;
                            v387 = v434;
                            v388 = v435;
                            v389 = v436;
                            v375 = v422;
                            v376 = v423;
                            v377 = v424;
                            v378 = v425;
                            v379 = v426;
                            v380 = v427;
                            v381 = v428;
                            v382 = v429;
                            v37 = (undefined7)(CONCAT44(v417,v416) >> 8);
                            v48 = v416;
                            v371 = (char)((undefined7)v419 >> 0x30);
                            v370._0_7_ = SUB87(CONCAT71(v419,v418),0);
                            v373 = (char)((unsigned long)v420 >> 0x38);
                            v372 = SUB87(v420,0);
                            v374 = v421;
                            v401 = v430;
                            v402 = v431;
                            v403 = v432;
                            v404 = v433;
                            v405 = v434;
                            v406 = v435;
                            v407 = v436;
                            v393 = v422;
                            v394 = v423;
                            v395 = v424;
                            v396 = v425;
                            v397 = v426;
                            v398 = v427;
                            v399 = v428;
                            v400 = v429;
                            memcpy(&v11[1],&v37,7);
                            v11[0] = v48;
                            memcpy(&v11[8],&v370,7);
                            v11[0xf] = v371;
                            v391 = v420;
                            v392 = v421;
                            v63 = v16;
                            v35 = v107;
                            v390 = CONCAT71(v415,v414);
                            do {
                              v104 -= 1;
                              if (!v104) {
                                v428 = v383;
                                v429 = v384;
                                v430 = v385;
                                v431 = v386;
                                v432 = v387;
                                v433 = v388;
                                v434 = v389;
                                v420 = v375;
                                v421 = v376;
                                v422 = v377;
                                v423 = v378;
                                v424 = v379;
                                v425 = v380;
                                v426 = v381;
                                v427 = v382;
                                v413 = (unsigned int)((undefined7)v37 >> 0x18);
                                v412 = (char)((undefined7)v37 >> 0x10);
                                v411 = (unsigned short)v37;
                                v40 = v48;
                                v415 = (undefined7)(CONCAT17(v371,v370._0_7_) >> 8);
                                v414 = SUB71(v370._0_7_,0);
                                v417 = (unsigned int)(CONCAT17(v373,v372) >> 0x20);
                                v416 = (unsigned int)v372;
                                v419 = (undefined7)((unsigned long)v374 >> 8);
                                v418 = SUB81(v374,0);
                                v286 = v383;
                                v287 = v384;
                                v278 = v375;
                                v279 = v376;
                                v288 = v385;
                                v289 = v386;
                                v290 = v387;
                                v291 = v388;
                                v280 = v377;
                                v281 = v378;
                                v282 = v379;
                                v283 = v380;
                                v284 = v381;
                                v285 = v382;
                                v276 = (long *)CONCAT44(v417,v416);
                                v277 = v374;
                                v275 = CONCAT71(v415,v414);
                                v274 = v413;
                                v273 = v412;
                                v266 = 0x80000000;
                                v265 = 0;
                                v264 = 0;
                                v263 = 0;
                                v30 = '\0';
                                v268 = v26;
                                v292 = v389;
                                *(char *)&v272 = (char)((undefined7)v19 >> 0x30);
                                v272 = CONCAT31(CONCAT21(v411,v48),(char)v272);
                                v271 = (char)((undefined7)v19 >> 0x28);
                                v270 = (unsigned char)((undefined7)v19 >> 0x20);
                                v269 = (unsigned char)((undefined7)v19 >> 0x18);
                                v267 = v25;
                                v63 = v17;
                                goto label_10615c960;
                              }
                              v70 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                            } while (!v70);
                            v268 = v70 >> 0x20;
                            v267 = (unsigned int)v70;
                            v266 = 0xffffffff;
                            v265 = 0xff;
                            v264 = 0xff;
                            v263 = 0xff;
                            v30 = '\xfe';
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(&v35);
                          }
                          else {
                            v268 = (unsigned int)((undefined7)v415 >> 0x18);
                            v266 = 0xffffffff;
                            v265 = 0xff;
                            v264 = 0xff;
                            v263 = 0xff;
                            v30 = '\xfe';
                            v267 = v63;
                            v63 = v16;
                          }
                        }
                        else {
                          v76 = __RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs8_0Bb_();
                          v268 = (unsigned long)v76 >> 0x20;
                          v267 = (unsigned int)v76;
                          v266 = 0xffffffff;
                          v265 = 0xff;
                          v264 = 0xff;
                          v263 = 0xff;
                          v30 = '\xfe';
                        }
label_10615c960:
                        ;
                      }
label_10615c964:
                      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint39HistoryCheckpointWorktreeFileRefContentNtB5_5ErrorEINtB5_7ContextB1a_B2z_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs27_B1c_NtB1c_32HistoryCheckpointWorktreeFileRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1c_23CheckpointHashingReaderEEs5_0EB1e_(&v31,&v30);
                      v105 = v31;
                      v72 = (long *)CONCAT71(v332,v331);
                      v73 = v72;
                      v111 = v78;
                      if (v31 == (long *)0xfffffffffffffffe) {
label_10615cd20:
                        goto label_10615cfb8;
                      }
                      v321 = v356;
                      v322 = v357;
                      v323 = v358;
                      v324 = v359;
                      v325 = v360;
                      v326 = v361;
                      v313 = v348;
                      v314 = v349;
                      v315 = v350;
                      v316 = v351;
                      v317 = v352;
                      v318 = v353;
                      v319 = v354;
                      v320 = v355;
                      v305 = v340;
                      v306 = v341;
                      v307 = v342;
                      v308 = v343;
                      v309 = v344;
                      v310 = v345;
                      v311 = v346;
                      v312 = v347;
                      memcpy(&v8[1],&v334,7);
                      v8[0] = v333;
                      *(unsigned int *)&v8[8] = v335;
                      *(unsigned int *)&v8[0xc] = v336;
                      v303 = CONCAT44(v338,v337);
                      v304 = v339;
                      v43 = v31;
                      v56 = v72; // branch-flip
                      v110 = v102;
                      if (5 <= v24) {
                        __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(&v30,a1);
                        v109 = v72;
                        if (v30 == '\x01') {
                          v73 = (long *)CONCAT44(v268,v267);
label_10615cc50:
                          v77 = (unsigned long)v105 ^ 0x8000000000000000;
                          if (4 <= v77)
                            v77 = 2;
                          if (v77 != 2) { // branch-flip
                            if (!v77) {
                              v75 = &v56;
label_10615cfb4:
                              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(v75); // crossjump-dupe
                            }
                          }
                          else if (v105 != (long *)0xffffffffffffffff) {
label_10615cfb0:
                            v75 = &v43;
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(v75);
                          }
label_10615cfb8:
                          goto label_10615cfc0;
                        }
                        if (v263 & 1) { // branch-flip
                          v108 = (long *)(unsigned long)v263;
                          v81 = '\x02';
                        }
                        else {
                          if (v102) {
                            v268 = SUB164(*(unsigned __int128 *)v38,0xc);
                            v267 = SUB164(*(unsigned __int128 *)v38,8);
                            v266 = SUB164(*(unsigned __int128 *)v38,4);
                            v265 = SUB161(*(unsigned __int128 *)v38,3);
                            v264 = SUB161(*(unsigned __int128 *)v38,2);
                            v263 = SUB161(*(unsigned __int128 *)v38,1);
                            v30 = SUB161(*(unsigned __int128 *)v38,0);
                            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v54,&v30,4);
                          }
                          v55 = v102 != '\0';
                          __RINvXs17_NtCs3D23YHuNlAj_7deltadb9file_treeINtB7_18LineEndingRegisterNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v30,a1,&v55);
                          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb9file_tree18LineEndingRegisterNtNtB1f_5delta7DeltaIdENtB5_5ErrorEINtB5_7ContextB1a_B2s_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs27_NtB1f_18history_checkpointNtB41_32HistoryCheckpointWorktreeFileRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB41_23CheckpointHashingReaderEEs7_0EB1f_(&v31,&v30);
                          v73 = v31;
                          if (v331 == '\x02') goto label_10615cc50;
                          v98 = CONCAT17((char)v335,v334);
                          v76 = CONCAT17(v333,v332);
                          v365 = (undefined3)((unsigned int)v336 >> 8);
                          v364._0_3_ = (undefined3)((unsigned int)v335 >> 8);
                          ((char *)&v364)[3] = (char)v336;
                          v110 = v337;
                          v363 = (undefined3)(v338 >> 8);
                          v362._0_3_ = (undefined3)(v337 >> 8);
                          ((char *)&v362)[3] = (char)v338;
                          v108 = v31;
                          v81 = v331;
                        }
                        v103 = v24 - 5;
                        if (v103) { // branch-flip
                          v75 = &v56;
                          do {
                            v73 = (long *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                            if (v73) {
                              v77 = (unsigned long)v105 ^ 0x8000000000000000;
                              if (4 <= v77)
                                v77 = 2;
                              if (!v77) goto label_10615cfb4;
                              if ((v77 != 2) || (v105 == (long *)0xffffffffffffffff)) goto label_10615cd20;
                              goto label_10615cfb0;
                            }
                            v103 -= 1;
                          } while (v103);
                        }
                        else {
                        }
                      }
                      else {
                        v81 = '\x02';
                      }
                      v109 = (long *)(unsigned long)CONCAT14(v20,v27);
                      if (v81 != '\x02') { // branch-flip
                        v369 = v365;
                        v368 = v364;
                        v367 = v363;
                        v366 = v362;
                      }
                      else {
                        v76 = 0;
                        v98 = 0;
                        v108 = NULL;
                        v81 = '\x01';
                        v110 = '\x02';
                      }
                      v222 = v328;
                      v221 = v327;
                      v236 = v302;
                      v235 = v301;
                      v232 = *(unsigned long *)v7;
                      v233 = *(unsigned long *)&v7[8];
                      v234 = v300;
                      v227 = v330;
                      v225 = *(unsigned long *)v5;
                      v226 = *(unsigned long *)&v5[8];
                      v224 = v329;
                      v223 = v33;
                      v254 = v304;
                      *(unsigned long *)&v12[8] = v303;
                      *(unsigned long *)v12 = *(unsigned long *)&v8[8];
                      v116 = (unsigned long *)*(unsigned long *)v8;
                      v117 = v305;
                      v253 = v326;
                      v251 = v324;
                      v252 = v325;
                      v249 = v322;
                      v250 = v323;
                      v247 = v320;
                      v248 = v321;
                      v245 = v318;
                      v246 = v319;
                      v243 = v316;
                      v244 = v317;
                      v241 = v314;
                      v242 = v315;
                      v239 = v312;
                      v240 = v313;
                      *(unsigned long *)&v4[8] = (unsigned long)v311;
                      *(unsigned long *)v4 = (unsigned long)v310;
                      v237 = v308;
                      v238 = v309;
                      v231 = v369;
                      v230 = v368;
                      v229 = v367;
                      v228 = v366;
                      v73 = v306;
                      v101 = v307;
                      goto label_10615d048;
                    }
                    v73 = (long *)__RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Bb_();
                    if (!v79) goto label_10615cfe0;
                  }
                  else {
                    v73 = v31;
label_10615cfc0:
                    v110 = v20;
                    if (v79 != 1) goto label_10615cfe0;
                  }
                  v110 = v20;
                  if ((long *)0x2 <= v101)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v115,(long)v101 << 5,8);
                }
                else {
                  v73 = (long *)CONCAT71(v332,v331);
                }
              }
              else {
                v73 = (long *)__RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Bb_();
label_10615c5b4:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint39HistoryCheckpointWorktreeFileRefContentEEB11_(&v43);
              }
            }
            else {
              v35 = (char *)0x1091c5ed3;
              v390 = 0x15;
              v266 = (unsigned long)&v35 >> 0x20;
              v265 = (char)((unsigned long)&v35 >> 0x18);
              v264 = (char)((unsigned long)&v35 >> 0x10);
              v263 = (unsigned long)&v35 >> 8;
              v30 = (char)&v35;
              v268 = 1;
              v267 = 0x62ff84c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v31,0x10942dccd,&v30);
              v336 = (unsigned int)((undefined7)v415 >> 0x18);
              v335 = (unsigned int)CONCAT71(v415,v414);
              v266 = 0xffffffff;
              v265 = 0xff;
              v264 = 0xff;
              v263 = 0xff;
              v30 = '\xff';
              v76 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v31,&v30);
              v413 = 1;
              v412 = 9;
              v411 = 0x1c57;
              v40 = '\xbc';
              v415 = 0;
              v414 = '=';
              v266 = (unsigned long)&v40 >> 0x20;
              v265 = (char)((unsigned long)&v40 >> 0x18);
              v264 = (char)((unsigned long)&v40 >> 0x10);
              v263 = (unsigned long)&v40 >> 8;
              v30 = (char)&v40;
              v268 = 1;
              v267 = 0x62ff84c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v31,0x10942dd8e,&v30);
              v336 = (unsigned int)((unsigned long)v76 >> 0x20);
              v335 = (unsigned int)v76;
              v266 = 0xffffffff;
              v265 = 0xff;
              v264 = 0xff;
              v263 = 0xff;
              v30 = '\xff';
              v73 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v31,&v30);
            }
          }
          else {
            v73 = (long *)__RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs7_0Bb_();
          }
        }
label_10615cfe0:
        v101 = (long *)&v33;
        v43 = (long *)0x1091c59f5;
        v56 = (long *)0x37;
        v266 = (unsigned long)&v43 >> 0x20;
        v265 = (char)((unsigned long)&v43 >> 0x18);
        v264 = (char)((unsigned long)&v43 >> 0x10);
        v263 = (unsigned long)&v43 >> 8;
        v30 = (char)&v43;
        v268 = 1;
        v267 = 0x62ff84c;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v31,0x10943027f,&v30);
        v336 = (unsigned int)((unsigned long)v73 >> 0x20);
        v335 = SUB84(v73,0);
label_10615d020:
        v266 = 0xffffffff;
        v265 = 0xff;
        v264 = 0xff;
        v263 = 0xff;
        v30 = '\xff';
        v72 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v31,&v30);
        v105 = (long *)0xfffffffffffffffe;
      }
      v81 = '\0';
      v80 = 0;
    }
    else {
      if (!(v270 & 1)) goto label_10615cf64;
      v80 = 0;
      v81 = '\0';
      v105 = (long *)0x8000000000000004;
    }
label_10615d048:
    if (v105 == (long *)0xfffffffffffffffe) goto label_10615d588;
    v218 = *(unsigned long *)v12;
    v219 = *(unsigned long *)&v12[8];
    v220 = v254;
    v211 = v247;
    v212 = v248;
    v213 = v249;
    v214 = v250;
    v215 = v251;
    v216 = v252;
    v217 = v253;
    v203 = v239;
    v204 = v240;
    v205 = v241;
    v206 = v242;
    v207 = v243;
    v208 = v244;
    v209 = v245;
    v210 = v246;
    v200 = v237;
    v201 = v238;
    memcpy(&v202,&v4,0x10);
    v199 = v236;
    v198 = v235;
    v195 = v232;
    v196 = v233;
    v197 = v234;
    v194 = v231;
    v193 = v230;
    v192 = v229;
    v191 = v228;
    *(unsigned long *)&v1[8] = v226;
    *(unsigned long *)v1 = v225;
    v190 = v227;
    v189 = v224;
    v188 = v223;
    v187 = v222;
    v186 = v221;
    if (v28 != (long *)0xfffffffffffffffe)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint26HistoryCheckpointInodeKindEBF_(&v28);
    v119 = v218;
    v120 = v219;
    v136 = v211;
    v137 = v212;
    v138 = v213;
    v139 = v214;
    v140 = v215;
    v141 = v216;
    v128 = v203;
    v129 = v204;
    v130 = v205;
    v131 = v206;
    v132 = v207;
    v133 = v208;
    v134 = v209;
    v135 = v210;
    v125 = v200;
    v126 = v201;
    v64 = v116;
    v121 = v220;
    v122 = v117;
    v142 = v217;
    memcpy(&v127,&v202,0x10);
    v145 = v199;
    v144 = v198;
    v146 = v115;
    v147 = v195;
    v148 = v196;
    v149 = v197;
    v150 = v114;
    v151 = v108;
    v156 = v194;
    v155 = v193;
    v159 = v192;
    v158 = v191;
    v160 = v112;
    memcpy(&v161,&v1,0x10);
    v162 = v190;
    v163 = v111;
    v165 = v189;
    v164 = v188;
    v167 = v187;
    v166 = v186;
    v168 = v113;
    v170 = (char)((unsigned long)v109 >> 0x20);
    v169 = SUB84(v109,0);
    v28 = v105;
    v118 = v72;
    v123 = v73;
    v124 = v101;
    v143 = v80;
    v152 = v81;
    v153 = v76;
    v154 = v98;
    v157 = v110;
    if (v15 < 3) {
      v106 = 0;
      v102 = '\x02';
      goto label_10615d3f0;
    }
    if (v102) {
      *(unsigned __int128 *)v9 = *(char (*)[16])((long)a2 + 1);
      v268 = SUB164(*(unsigned __int128 *)v9,0xc);
      v267 = SUB164(*(unsigned __int128 *)v9,8);
      v266 = SUB164(*(unsigned __int128 *)v9,4);
      v265 = SUB161(*(unsigned __int128 *)v9,3);
      v264 = SUB161(*(unsigned __int128 *)v9,2);
      v263 = SUB161(*(unsigned __int128 *)v9,1);
      v30 = SUB161(*(unsigned __int128 *)v9,0);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v59,&v30,2);
    }
    v60 = v102 != '\0';
    __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v30,a1,&v60);
    v101 = (long *)CONCAT44(v268,v267);
    if (CONCAT44(v266,CONCAT13(v265,CONCAT12(v264,CONCAT11(v263,v30)))) == 1) {
      v413 = 1;
      v412 = 9;
      v411 = 0x1c5a;
      v40 = '\xaf';
      v415 = 0;
      v414 = '3';
      v31 = (long *)&v40;
      v332 = 0x1062ff8;
      v331 = 'L';
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v43,0x1094306a8,&v31);
      *(unsigned long *)&v8[8] = (unsigned long)v101;
      v31 = (long *)0xffffffffffffffff;
      v75 = &v43;
      v107 = (char *)&v31;
      goto label_10615d5d8;
    }
    v255 = v277;
    v256 = v278;
    v257 = v279;
    v258 = v280;
    v259 = v281;
    v260 = v282;
    v261 = v283;
    v262 = v284;
    v2[4] = v269;
    *(unsigned int *)v2 = v63;
    v2[5] = v270;
    v2[6] = v271;
    *(unsigned int *)&v2[7] = v272;
    v2[0xb] = v273;
    *(unsigned int *)&v2[0xc] = v274;
    *(unsigned long *)&v3[8] = (unsigned long)v276;
    *(unsigned long *)v3 = v275;
    if (v171)
      __RNvXsz_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb15file_tree_state13InodeLocationj1_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBM_(&v61);
    v171 = 1;
    v174 = v255;
    v175 = v256;
    v176 = v257;
    v177 = v258;
    v67 = v259;
    v178 = v260;
    v179 = v261;
    v180 = v262;
    memcpy(&v172,&v2,0x10);
    memcpy(&v173,&v3,0x10);
    v61 = v101;
    if (v15 == 3) goto label_10615bcf8;
    if (v102) {
      *(unsigned __int128 *)v9 = *(char (*)[16])((long)a2 + 1);
      v268 = SUB164(*(unsigned __int128 *)v9,0xc);
      v267 = SUB164(*(unsigned __int128 *)v9,8);
      v266 = SUB164(*(unsigned __int128 *)v9,4);
      v265 = SUB161(*(unsigned __int128 *)v9,3);
      v264 = SUB161(*(unsigned __int128 *)v9,2);
      v263 = SUB161(*(unsigned __int128 *)v9,1);
      v30 = SUB161(*(unsigned __int128 *)v9,0);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v62,&v30,3);
    }
    v65 = v102 != '\0';
    *(unsigned __int128 *)v9 = __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(a1,&v65);
    *(unsigned __int128 *)v9 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultjNtB5_5ErrorEINtB5_7ContextjB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB2H_23CheckpointHashingReaderEEs5_0EB2J_(SUB168(*(unsigned __int128 *)v9,0),SUB168(*(unsigned __int128 *)v9,8));
    v105 = SUB168(*(unsigned __int128 *)v9,8);
    if (SUB168(*(unsigned __int128 *)v9,0) & 1) goto label_10615d5e0;
    if (v15 < 5) {
      v102 = '\x02';
      v106 = 1;
      goto label_10615d3f0;
    }
    if (v102) {
      *(unsigned __int128 *)v9 = *(char (*)[16])((long)a2 + 1);
      v268 = SUB164(*(unsigned __int128 *)v9,0xc);
      v267 = SUB164(*(unsigned __int128 *)v9,8);
      v266 = SUB164(*(unsigned __int128 *)v9,4);
      v265 = SUB161(*(unsigned __int128 *)v9,3);
      v264 = SUB161(*(unsigned __int128 *)v9,2);
      v263 = SUB161(*(unsigned __int128 *)v9,1);
      v30 = SUB161(*(unsigned __int128 *)v9,0);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v66,&v30,4);
    }
    v68 = v102 != '\0';
    __RINvXs5_CscrEF41KkH36_9versionedbNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v30,a1,&v68);
    __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultbNtB5_5ErrorEINtB5_7ContextbB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2d_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_22HistoryCheckpointInodeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB2H_23CheckpointHashingReaderEEs7_0EB2J_(&v31,&v30);
    if ((char)v31 != '\x01') {
      v102 = ((char *)&v31)[1];
      v103 = v15 - 5;
      if (v103) { // branch-flip
        do {
          v70 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
          if (v70) {
            *a0 = 0xfffffffffffffffe;
            a0[1] = v70;
            v105 = v61;
            v14 = v180;
            goto label_10615d794;
          }
          v106 = 1;
          v103 -= 1;
        } while (v103);
      }
      else {
        v106 = 1;
      }
      goto label_10615d3f0;
    }
    *a0 = 0xfffffffffffffffe;
    a0[1] = CONCAT71(v332,v331);
    v105 = v61;
    v14 = v180;
  }
  else {
    v413 = 1;
    v412 = 9;
    v411 = 0x1c5a;
    v40 = '\xaf';
    v415 = 0;
    v414 = '3';
    v266 = (unsigned long)&v40 >> 0x20;
    v265 = (char)((unsigned long)&v40 >> 0x18);
    v264 = (char)((unsigned long)&v40 >> 0x10);
    v263 = (unsigned long)&v40 >> 8;
    v30 = (char)&v40;
    v268 = 1;
    v267 = 0x62ff84c;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v43,0x10942e102,&v30);
    *(unsigned long *)&v8[8] = (unsigned long)v14;
    v75 = &v43;
label_10615d5d4:
    v266 = 0xffffffff;
    v265 = 0xff;
    v264 = 0xff;
    v263 = 0xff;
    v30 = '\xff';
    v107 = &v30;
label_10615d5d8:
    v105 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v75,v107);
label_10615d5e0:
    *a0 = 0xfffffffffffffffe;
    a0[1] = (unsigned long)v105;
    v105 = v61;
    v14 = v180;
  }
label_10615d794:
  v61 = v105;
  v180 = v14;
  if (v171) {
    if (2 <= v14) { // branch-flip
      if (*(unsigned long *)v172) {
        v101 = &v105[9];
        v70 = *(unsigned long *)v172;
        do {
          if (*(char *)&v101[-8] != '\x02') {
            v71 = *(long *)*v101;
            *(long *)*v101 = v71 + -1;
            LORelease();
            if (v71 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v101);
            }
          }
          v101 = &v101[0xc];
          v70 -= 1;
        } while (v70);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,(long)v14 * 0x60,8);
    }
    else if ((v14) && (v172[0] != '\x02')) {
      v70 = *v67;
      *v67 = v70 + -1;
      LORelease();
      if (v70 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v67);
      }
    }
  }
label_10615d698:
  if (v28 == (long *)0xfffffffffffffffe)
    return;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint26HistoryCheckpointInodeKindEBF_(&v28);
  return;
}
