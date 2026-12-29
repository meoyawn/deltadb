// Generated c pseudocode; not original source.
// Address: 0x106185378; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsh_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_17HistoryCheckpoint11to_snapshot(unsigned long *a0,void *a1,unsigned long *a2,long *a3) // return-dupe
{
  unsigned long *v1; // stack - 0x1808 | x24 | x9
  unsigned int v2; // s0 | stack - 0x141b | w21 | w27 | w8 | w9
  unsigned int v3; // stack - 0x10d0 | stack - 0xe41 | w8
  unsigned char v4; // stack - 0x1428 | stack - 0x1768 | stack - 0xe48 | w14 | w21
  undefined5 v5; // x8
  char v6 [16]; // q0 | stack - 0x1767 | stack - 0x1768 | stack - 0x176f | stack - 0x1770
  char v7 [16]; // q0 | stack - 0x1767 | stack - 0x1768 | stack - 0x176f | stack - 0x1770 | stack - 0x88 | stack - 0x90 | stack - 0xea0 | x19 | x22 | x26 | x8
  char v8 [16]; // q1 | stack - 0x1757 | stack - 0x1758 | stack - 0xecc
  undefined3 v9; // stack - 0x1413
  char v10 [16]; // q0 | q1 | stack - 0x10d0 | stack - 0x10e0 | stack - 0x1420 | stack - 0x1423 | stack - 0x1427 | stack - 0x1428 | stack - 0x1430 | stack - 0x1760 | stack - 0xe40 | stack - 0xe48 | stack - 0xee0 | x1:x0
  long v11; // x11
  char v12 [16]; // q1 | stack - 0x1420 | stack - 0x1758 | stack - 0x1760 | stack - 0xe41 | stack - 0xe47 | stack - 0xe48
  char v13 [16]; // q0 | q1 | stack - 0x1750 | stack - 0xe37 | stack - 0xe38 | stack - 0xe3c | stack - 0xe3d | stack - 0xe3f | stack - 0xe40 | x25 | x26 | x8
  char v14 [16]; // stack - 0xe08
  char v15 [16]; // stack - 0xe08
  char v16 [16]; // stack - 0x1748
  unsigned int *v17; // x24 | x9
  char v18 [16]; // q0 | stack - 0x1784 | stack - 0xe18 | stack - 0xe20 | stack - 0xe30 | stack - 0xe40 | stack - 0xe50 | x25
  char v19 [16]; // q1 | stack - 0x1774 | stack - 0x1778 | stack - 0x1780 | stack - 0x1818 | stack - 0xe08 | stack - 0xe10 | w8 | x24 | x8
  undefined7 v20; // stack - 0x1767 | stack - 0x176f
  char v21; // stack - 0x1420
  unsigned int v22; // stack - 0x141f
  undefined3 v23; // stack - 0x141b
  char v24; // stack - 0x1418
  int v25; // stack - 0x1417
  undefined3 v26; // stack - 0x1413
  char (*v27)[16]; // x23
  unsigned char v28; // stack - 0x1418 | stack - 0x1430 | stack - 0x1770 | stack - 0xe50 | w20 | w8
  long *v29; // d0 | d1 | stack - 0x17a0 | stack - 0x17f0 | stack - 0x1810 | stack - 0x80 | stack - 0xe30 | x10 | x21 | x26 | x28 | x8
  unsigned char v30; // stack - 0x1430 | stack - 0xe48 | stack - 0xe50 | stack - 0xf20 | w20 | w8
  long v31; // stack - 0x17b8 | stack - 0xe48 | x0 | x24 | x26
  unsigned char v32; // stack - 0x1418 | stack - 0x1770 | w8
  char *v33; // d0 | d1 | stack - 0xf1c | stack - 0xf20 | w8 | w9
  unsigned long v34; // d0 | d1 | stack - 0xf00 | x8
  unsigned long v35; // d0 | stack - 0x17b0 | stack - 0x1800 | stack - 0xe40 | x0 | x25
  char v36 [5]; // stack - 0x1427 | stack - 0x1428 | stack - 0xe40 | stack - 0xe48 | w25 | w8 | w9
  unsigned long v37; // d0 | stack - 0x1410 | x24 | x8 | x9
  unsigned char v38; // stack - 0x1418 | stack - 0x1768 | w21
  unsigned char *v39; // d0 | stack - 0xe47 | stack - 0xe80 | stack - 0xeb0 | x0 | x19 | x21 | x9
  unsigned int v40; // stack - 0x1418 | stack - 0x141b | w9
  char v41 [5]; // stack - 0x10d7 | stack - 0x10d8 | w28 | w8 | w9
  long v42; // stack - 0x17c0 | stack - 0xe50 | x0 | x23 | x8
  unsigned char v43; // stack - 0x1758 | stack - 0xe48
  char v44 [544]; // stack - 0x1650
  unsigned int v45; // stack - 0x10e0 | stack - 0xe50 | w11 | w9
  unsigned char v46; // stack - 0x1428 | stack - 0x1430 | stack - 0x1758 | stack - 0x1768 | stack - 0xe48 | w21
  long v47; // stack - 0x98 | x26
  unsigned char *v48; // d0 | stack - 0xe70 | stack - 0xe80 | x20 | x21 | x8
  char *v49; // stack - 0xe68
  void *v50; // stack - 0xc90 | x0 | x24 | x28
  unsigned char v51; // stack - 0x1420 | stack - 0x1428 | stack - 0xe40
  unsigned int v52; // stack - 0x1420 | stack - 0x1423 | stack - 0xe38 | w9
  char v53 [5]; // stack - 0x10d7 | stack - 0x10d8 | stack - 0x1818 | stack - 0xea7 | stack - 0xea8 | w9
  unsigned long *v54; // q0 | stack - 0x17a8 | stack - 0x17f8 | stack - 0xe38 | x0
  unsigned int v55; // s0 | stack - 0xe50 | stack - 0xee0 | w11 | w20 | w23
  long v56; // q0 | stack - 0x17c0 | stack - 0x1808 | stack - 0xe78 | stack - 0xea8 | tmp_ldxn | x0 | x19 | x20 | x21 | x23 | x25 | x26 | x8 | x9
  long v57; // d1 | stack - 0x10e0 | stack - 0x1418 | stack - 0x1430 | stack - 0x1770 | stack - 0x17b8 | stack - 0x1808 | stack - 0x1818 | stack - 0x1878 | stack - 0x88 | stack - 0x98 | stack - 0xe48 | stack - 0xea0 | tmp_ldxn | x0 | x10 | x19 | x20 | x22 | x24 | x26 | x27 | x28 | x8 | x9
  undefined8 v58; // d0 | q0 | stack - 0x10d8 | stack - 0x1418 | stack - 0x1430 | stack - 0x17b0 | stack - 0x1810 | stack - 0x88 | stack - 0xe18 | stack - 0xe49 | stack - 0xe50 | x0 | x10 | x19 | x20 | x21 | x22 | x24 | x25 | x26
  unsigned long *v59; // stack - 0x1418 | stack - 0x17a8 | stack - 0xe28 | stack - 0xe48 | stack - 0xe50 | x0 | x20 | x23 | x24 | x26 | x8
  long v60; // q1 | stack - 0x1418 | stack - 0x1768 | stack - 0x1808 | stack - 0x1848 | stack - 0x1870 | stack - 0x88 | stack - 0xe50 | stack - 0xe98 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x23 | x26 | x27 | x28 | x8 | x9
  long *v61; // stack - 0x1418 | stack - 0x1760 | stack - 0x1808 | stack - 0x1838 | stack - 0xe20 | x0 | x12 | x21 | x23 | x24 | x25 | x26 | x8 | x9
  long v62; // stack - 0xe50 | x0 | x11 | x12 | x20 | x23 | x8 | x9
  void *v63; // stack - 0xe50 | x0 | x25
  unsigned long v64; // d0 | q0 | stack - 0x1428 | stack - 0x1430 | stack - 0x1750 | stack - 0xe38 | stack - 0xe48 | stack - 0xea1 | x1 | x25 | x8
  unsigned long v65; // x1
  unsigned int v66; // s0 | stack - 0x141f | stack - 0x1423 | stack - 0xee0 | w10 | w20 | w23 | w8
  unsigned int v67; // stack - 0x10d0 | stack - 0x142c | stack - 0xe4c | w10 | w15 | w19 | w20 | w21 | w22 | w28 | w8 | w9
  long *v68; // stack - 0x1268 | stack - 0xc88 | x25 | x8
  unsigned long *v69; // stack - 0x1860 | x1 | x11 | x13 | x14 | x19 | x2 | x20 | x23 | x25 | x8 | x9
  unsigned char *v70; // stack - 0x1880 | stack - 0xe50 | x0 | x27 | x8
  unsigned int v71; // s0 | stack - 0x141b | stack - 0x1423 | w20 | w23 | w24 | w26 | w27 | w9
  unsigned int *v72; // x25 | x8 | x9
  unsigned long *v73; // x0 | x20 | x23 | x8 | x9
  long *v74; // x10 | x9
  unsigned char **v75; // stack - 0xe40 | x9
  unsigned long v76; // d0 | stack - 0x1410 | stack - 0x1768 | stack - 0x1780 | stack - 0xee0 | x10 | x11 | x12 | x19 | x20 | x21 | x23 | x24 | x8 | x9
  unsigned int *v77; // x10 | x24 | x27 | x9
  unsigned long v78; // stack - 0x1410 | stack - 0x1428 | stack - 0x1768 | stack - 0xe48 | x10 | x11 | x19 | x20 | x21 | x24 | x8 | x9
  long v79; // stack - 0x10d1 | stack - 0x1420 | x11 | x12 | x19 | x8 | x9
  unsigned long *v80; // stack - 0x1888 | x13 | x14 | x19 | x2 | x20 | x25 | x28 | x8
  unsigned long *v81; // x13 | x14 | x20 | x28
  int v82; // stack - 0x1417 | w14 | w20 | w22 | w25 | w27
  unsigned long v83; // x15
  unsigned long v84; // stack - 0x1410 | x16 | x20 | x21 | x24 | x25 | x8 | x9
  long v85; // stack - 0x1808 | x10 | x11 | x12 | x19 | x20 | x23 | x8 | x9
  unsigned long *v86; // stack - 0x1808 | x0 | x19 | x20 | x23 | x24 | x8 | x9
  unsigned long *v87; // x19
  unsigned char v88; // stack - 0x10d8 | stack - 0x1418 | stack - 0x1428 | stack - 0x1430 | stack - 0x1768 | stack - 0x1770 | stack - 0x1818 | stack - 0xe50 | stack - 0xea8 | w20 | w25 | w28 | w9
  long *v89; // stack - 0x1760 | stack - 0x1810 | stack - 0xe30 | x0 | x10 | x20 | x28 | x8 | x9
  long *v90; // stack - 0x1418 | stack - 0x1810 | stack - 0x1838 | stack - 0x1840 | x10 | x20 | x21 | x8
  unsigned char *v91; // stack - 0xe70 | stack - 0xe80 | stack - 0xeb0 | x19 | x20 | x21
  unsigned int v92; // w21 | w23 | w8
  char (*v93)[16]; // x23
  unsigned int *v94; // stack - 0x1418 | x10 | x23 | x25 | x27 | x8 | x9
  unsigned long *v95; // stack - 0x1810 | stack - 0x1840 | stack - 0x1850 | x11 | x19 | x24 | x8
  void *v96; // stack - 0x1270 | stack - 0x1770 | stack - 0xc90 | x0 | x24 | x25 | x26 | x28
  unsigned int *v97; // stack - 0x1418 | stack - 0xe40 | stack - 0xe50 | x0 | x10 | x25 | x27 | x8 | x9
  long *v98; // stack - 0x1408 | stack - 0x1418 | stack - 0x1760 | stack - 0x1810 | stack - 0x1838 | stack - 0x80 | stack - 0xc70 | stack - 0xc88 | stack - 0xe30 | x0 | x10 | x11 | x13 | x20 | x21 | x23 | x24 | x25 | x26 | x8 | x9
  unsigned char *v99; // stack - 0x1770 | stack - 0xe50 | stack - 0xe70 | stack - 0xe80 | x0 | x20 | x21 | x27
  long *v100; // stack - 0x1250 | stack - 0x1810 | stack - 0xc70 | stack - 0xe30 | x0 | x10 | x19 | x20 | x21 | x24 | x25 | x27 | x28 | x8 | x9
  char v101; // h0 | stack - 0x1818 | w14 | w15 | w21 | w23
  char v102; // h0 | s0
  char v103; // s0
  char v104; // s0
  undefined8 v105; // q0 | stack - 0x1428 | stack - 0x1748 | x26
  unsigned long *v106; // stack - 0x18c0 | x8
  unsigned long v107; // stack - 0x18b0 | x8
  unsigned long v108; // stack - 0x18a8 | x8
  unsigned long v109; // stack - 0x18a0 | x9
  unsigned short *v110; // stack - 0x1898 | x11 | x23 | x8
  long v111; // stack - 0x1878 | x8
  long v112; // stack - 0x1870 | x1 | x8 | x9
  unsigned long *v113; // stack - 0x1850 | x19 | x8
  long v114; // stack - 0x1818 | stack - 0xe08 | x24 | x8
  unsigned long v115; // stack - 0x1768 | stack - 0x1810 | x0 | x20 | x9
  long *v116; // d0 | d1 | stack - 0x17a0 | stack - 0x17f0 | stack - 0xe30
  unsigned long *v117; // q0 | q1 | stack - 0x1798 | stack - 0x17e8 | stack - 0xe28
  unsigned long v118; // d1 | stack - 0x1790
  unsigned int v119; // stack - 0x1788
  unsigned int v120; // stack - 0x1784
  unsigned int v121; // stack - 0x1780
  unsigned int v122; // stack - 0x177c
  unsigned int v123; // stack - 0x1778 | w8
  unsigned int v124; // stack - 0x1774
  undefined7 v125; // stack - 0x176f
  undefined7 v126; // stack - 0x1767
  long *v127; // d0 | d1 | stack - 0x1760 | stack - 0xe20 | x20 | x24 | x8
  undefined7 v128; // stack - 0x1757
  unsigned long v129; // d1 | stack - 0x1740
  unsigned long v130; // q1 | stack - 0x1738
  unsigned long v131; // d0 | stack - 0x1730
  unsigned long v132; // q0 | stack - 0x1728
  unsigned long v133; // d1 | stack - 0x1720
  unsigned long v134; // q1 | stack - 0x1718
  unsigned long v135; // d0 | stack - 0x1710
  unsigned long v136; // q0 | stack - 0x1708
  unsigned long v137; // stack - 0x1700 | x8
  char v138; // stack - 0x142f | w8
  char v139; // stack - 0x142e
  char v140; // stack - 0x142d | stack - 0xf1d | w9
  unsigned int v141; // stack - 0x142c | stack - 0xe4c | stack - 0xf1c | w19 | w22 | w8 | w9
  unsigned int v142; // stack - 0x141f | w9
  int v143; // stack - 0x1417 | w1
  undefined3 v144; // stack - 0x1413
  long *v145; // q0 | stack - 0x1408 | x26
  unsigned long v146; // d0 | d1 | stack - 0x1400
  unsigned long v147; // q0 | q1 | stack - 0x13f8
  unsigned long v148; // d2 | stack - 0x13f0
  unsigned long v149; // q2 | stack - 0x13e8
  unsigned long v150; // d3 | stack - 0x13e0
  unsigned long v151; // q3 | stack - 0x13d8
  unsigned long v152; // d0 | stack - 0x13d0
  unsigned long v153; // q0 | stack - 0x13c8
  unsigned long v154; // d1 | stack - 0x13c0
  unsigned long v155; // q1 | stack - 0x13b8
  unsigned long v156; // d2 | stack - 0x13b0
  unsigned long v157; // q2 | stack - 0x13a8
  unsigned long v158; // d3 | stack - 0x13a0
  unsigned long v159; // q3 | stack - 0x1398
  void *v160; // stack - 0x1270 | stack - 0xc90 | x24
  long *v161; // stack - 0x1268 | stack - 0xc88 | x25
  char v162 [16]; // q0 | stack - 0x10f0 | stack - 0x1260
  long *v163; // stack - 0x1250 | stack - 0x1810 | stack - 0xc70 | stack - 0xe30 | x10 | x21 | x28 | x8
  char v164 [16]; // q0 | stack - 0x10f0 | stack - 0xc80 | stack - 0xe37 | stack - 0xe38 | stack - 0xe3c | stack - 0xe3d | stack - 0xe3f | stack - 0xe40
  unsigned int v165; // stack - 0x10dc | w8
  unsigned short v166; // stack - 0x10d3 | stack - 0xea3
  unsigned char v167; // stack - 0x10d1 | stack - 0x1758 | stack - 0xe38 | stack - 0xea1
  char v168; // stack - 0x10d0
  unsigned short v169; // stack - 0x10cf
  char v170; // stack - 0x10cd | w9
  char v171; // stack - 0x10cc
  unsigned short v172; // stack - 0x10cb
  char v173; // stack - 0x10c9
  char v174; // stack - 0x10c8
  int v175; // stack - 0x10c7 | w1
  undefined3 v176; // stack - 0x10c3
  unsigned long v177; // stack - 0x1060
  long v178; // d0 | stack - 0xf30
  long v179; // q0 | stack - 0xf28
  long v180; // q0 | q1 | stack - 0x1428 | stack - 0xf18 | x10
  long v181; // d0 | d1 | stack - 0xf10
  long v182; // q0 | q1 | stack - 0xf08
  unsigned long v183; // q0 | q1 | stack - 0xef8 | x9
  long v184; // d0 | d1 | stack - 0xef0
  long v185; // q0 | q1 | stack - 0xee8
  unsigned int v186; // stack - 0xedc
  unsigned int v187; // stack - 0xed8
  unsigned int v188; // stack - 0xed4
  unsigned int v189; // stack - 0xed0 | w13 | w15 | w8 | w9
  unsigned int v190; // stack - 0xecc
  unsigned long v191; // q1 | stack - 0xd8c | stack - 0xec8
  unsigned int v192; // stack - 0xec0 | w8
  unsigned short v193; // stack - 0x10d3 | stack - 0xea3
  unsigned char v194; // stack - 0x10d1 | stack - 0x1758 | stack - 0xe38 | stack - 0xea1
  char v195; // stack - 0x10d0 | stack - 0xea0
  undefined6 v196; // stack - 0xe9f
  char v197; // stack - 0xe99
  char v198; // stack - 0xe98
  int v199; // stack - 0xe97 | w15
  undefined3 v200; // stack - 0xe93
  unsigned int v201; // stack - 0x80 | stack - 0xe90 | w8
  long v202; // q0 | stack - 0xe78 | stack - 0xea8 | x0 | x25
  unsigned char *v203; // stack - 0xe70 | stack - 0xe80 | x20 | x21
  long v204; // stack - 0x88 | stack - 0xe60 | x19 | x22 | x26
  long *v205; // stack - 0x80 | stack - 0xe58 | x21 | x9
  unsigned short v206; // stack - 0xe4f
  unsigned int v207; // stack - 0x10dd | stack - 0xe4d | stack - 0xedd | w11
  char v208; // stack - 0xe49
  undefined6 v209; // stack - 0xe47
  char v210; // stack - 0xe41
  unsigned short v211; // stack - 0xe3f
  char v212; // stack - 0x10cd | stack - 0xe3d | stack - 0xecd | w9
  unsigned int v213; // stack - 0xe3c | w9
  unsigned char v214; // stack - 0x10d1 | stack - 0x1420 | stack - 0x1758 | stack - 0xe38 | stack - 0xea1
  undefined7 v215; // stack - 0xe37
  unsigned long *v216; // q0 | q1 | stack - 0x1798 | stack - 0x17e8 | stack - 0x1828 | stack - 0x18c0 | stack - 0xe28 | x23 | x8 | x9
  unsigned long v217; // stack - 0x18a0 | stack - 0xe00 | x9
  unsigned long v218; // stack - 0x18a8 | stack - 0xdf8 | x8
  long v219; // stack - 0x1870 | stack - 0xdf0 | x1 | x8 | x9
  unsigned short *v220; // stack - 0x1898 | stack - 0xde8 | x11 | x23 | x8
  unsigned long v221; // stack - 0x18b0 | stack - 0xde0 | x8
  unsigned long *v222; // stack - 0x1850 | stack - 0xdd8 | x19 | x8
  long v223; // stack - 0x1878 | stack - 0xdd0 | x8
  unsigned char *v224; // d0 | stack - 0xdc8 | stack - 0xeb0
  unsigned long v225; // q0 | stack - 0xdc0
  unsigned long v226; // d1 | stack - 0xdb8
  unsigned long v227; // q1 | stack - 0xdb0
  unsigned int v228; // stack - 0xda8 | stack - 0xe90 | w8
  unsigned long v229; // d0 | stack - 0xda4
  unsigned long v230; // q0 | stack - 0xd9c
  unsigned long v231; // d1 | stack - 0xd94
  unsigned int v232; // stack - 0xd8c
  unsigned int v233; // stack - 0xd88
  unsigned int v234; // stack - 0xd84 | stack - 0xec0 | w8
  unsigned long v235; // d1 | stack - 0xd80 | stack - 0xf00
  unsigned long v236; // q1 | stack - 0xd78 | stack - 0xef8
  long v237; // d0 | stack - 0xd70 | stack - 0xef0
  long v238; // q0 | stack - 0xd68 | stack - 0xee8
  char *v239; // d1 | stack - 0xd60 | stack - 0xf20
  long v240; // q1 | stack - 0xd58 | stack - 0xf18
  long v241; // d0 | stack - 0xd50 | stack - 0xf10
  long v242; // q0 | stack - 0xd48 | stack - 0xf08
  unsigned long v243; // d1 | stack - 0xd40
  unsigned long v244; // q1 | stack - 0xd38
  unsigned long v245; // d0 | stack - 0xd30
  unsigned long v246; // q0 | stack - 0xd28
  unsigned long v247; // d0 | stack - 0x1410 | stack - 0xd20
  long *v248; // q0 | stack - 0x1408 | stack - 0xd18
  unsigned long v249; // d1 | stack - 0x1400 | stack - 0xd10
  unsigned long v250; // q1 | stack - 0x13f8 | stack - 0xd08
  unsigned long v251; // d2 | stack - 0x13f0 | stack - 0xd00
  unsigned long v252; // q2 | stack - 0x13e8 | stack - 0xcf8
  unsigned long v253; // d3 | stack - 0x13e0 | stack - 0xcf0
  unsigned long v254; // q3 | stack - 0x13d8 | stack - 0xce8
  unsigned long v255; // d0 | stack - 0x13d0 | stack - 0xce0
  unsigned long v256; // q0 | stack - 0x13c8 | stack - 0xcd8
  unsigned long v257; // d1 | stack - 0x13c0 | stack - 0xcd0
  unsigned long v258; // q1 | stack - 0x13b8 | stack - 0xcc8
  unsigned long v259; // d2 | stack - 0x13b0 | stack - 0xcc0
  unsigned long v260; // q2 | stack - 0x13a8 | stack - 0xcb8
  unsigned long v261; // d3 | stack - 0x13a0 | stack - 0xcb0
  unsigned long v262; // q3 | stack - 0x1398 | stack - 0xca8
  long v263; // d0 | stack - 0xca0 | stack - 0xf30
  long v264; // q0 | stack - 0xc98 | stack - 0xf28
  long *v265; // stack - 0xc88 | x25
  char v266 [16]; // q0 | stack - 0xc80
  long *v267; // stack - 0xc70 | x11 | x21 | x9
  unsigned char *v268; // d0 | stack - 0xc68 | stack - 0xeb0
  unsigned long v269; // q0 | stack - 0xc60
  unsigned long v270; // d1 | stack - 0xc58
  unsigned long v271; // q1 | stack - 0xc50
  unsigned long v272; // d0 | stack - 0xb10
  unsigned long v273; // q0 | stack - 0xb08
  unsigned long v274; // d1 | stack - 0xb00
  unsigned long v275; // q1 | stack - 0xaf8
  unsigned long v276; // stack - 0x608
  unsigned long v277; // stack - 0xa8
  long *v278; // stack - 0x1760 | stack - 0x80 | w8 | x21 | x8 | x9
  
  v177 = 0;
  v106 = NULL;
  v277 = 0;
  v208 = 0;
  v207 = 0;
  v206 = 0;
  v28 = 1;
  v56 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdNtNtB7_18history_checkpoint23CheckpointScratchBufferNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
  v262 = 0;
  v208 = 0;
  v207 = 0;
  v206 = 0;
  v28 = 1;
  v57 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10RegisterIdNtB22_13RegisterEntryNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
  v234 = 0;
  v233 = 0;
  v208 = 0;
  v207 = 0;
  v206 = 0;
  v28 = 1;
  v58 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history5MapIdINtBX_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB22_9MapValuesNtB5_16StorageAllocatorEB3t_EEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
  v276 = 0;
  v208 = 0;
  v207 = 0;
  v206 = 0;
  v28 = 1;
  v59 = (unsigned long *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIdINtB22_16WorktreeSnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileEB2Q_EEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
  v42 = v56;
  v31 = v57;
  v35 = v58;
  v54 = v59;
  v116 = NULL;
  v117 = NULL;
  v118 = 0;
  v119 = 0;
  v121 = 0;
  v120 = 0;
  v123 = 0;
  v122 = 0;
  if (((long *)a1)[2]) {
    v85 = ((long *)a1)[2] * 0x60;
    v60 = ((long *)a1)[1] + 0x58;
    do {
      v125 = (undefined7)((unsigned long)*(unsigned long *)(v60 + -0x38) >> 8);
      v32 = (unsigned char)*(unsigned long *)(v60 + -0x38);
      v126 = (undefined7)((unsigned long)*(unsigned long *)(v60 + -0x30) >> 8);
      v38 = (unsigned char)*(unsigned long *)(v60 + -0x30);
      *(unsigned __int128 *)v10 = *(char (*)[16])(v60 + -0x28);
      v128 = SUB167(*(unsigned __int128 *)v10,9);
      v43 = SUB161(*(unsigned __int128 *)v10,8);
      v127 = SUB168(*(unsigned __int128 *)v10,0);
      (*(void *)**(unsigned long **)(v60 + -0x18))(&v29,v60,*(unsigned long *)(v60 + -0x10),*(unsigned long *)(v60 + -8));
      v58 = *(unsigned long *)(v60 + -0x58);
      v64 = *(unsigned long *)(v60 + -0x50);
      v208 = (char)((unsigned long)v58 >> 0x38);
      v207 = (unsigned int)((unsigned long)v58 >> 0x18);
      v206 = (unsigned short)((unsigned long)v58 >> 8);
      v28 = (unsigned char)v58;
      v210 = (char)((unsigned long)v64 >> 0x38);
      v209 = (undefined6)((unsigned long)v64 >> 8);
      v46 = v64;
      *(unsigned __int128 *)v10 = *(char (*)[16])(v60 + -0x48);
      v215 = SUB167(*(unsigned __int128 *)v10,9);
      v214 = SUB161(*(unsigned __int128 *)v10,8);
      v213 = SUB164(*(unsigned __int128 *)v10,4);
      v212 = SUB161(*(unsigned __int128 *)v10,3);
      v211 = SUB162(*(unsigned __int128 *)v10,1);
      v51 = SUB161(*(unsigned __int128 *)v10,0);
      v59 = (unsigned long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1c_13RegisterEntryNtNtB1e_7storage16StorageAllocatorE6insertB1e_(&v30,&v31,&v32,&v28);
      if (v36[0] != 0xff)
        v59 = (unsigned long *)(**(void **)(v37 + 0x20))(v147,v145,v146);
      v60 += 0x60;
      v85 -= 0x60;
    } while (v85);
  }
  if (((long *)a1)[0x11]) { // branch-flip
    v86 = ((unsigned long **)a1)[0x10];
    v56 = *a3;
    if (v56) {
      v95 = &v86[((long *)a1)[0x11] * 7];
      v57 = a3[1];
label_10618552c:
      *(unsigned __int128 *)v10 = *(char (*)[16])&v86[4];
      v188 = SUB164(*(unsigned __int128 *)v10,0xc);
      v187 = SUB164(*(unsigned __int128 *)v10,8);
      v186 = SUB164(*(unsigned __int128 *)v10,4);
      v55 = SUB164(*(unsigned __int128 *)v10,0);
      v189 = *(unsigned int *)&v86[6];
      v49 = (char *)0x1092163d8;
      v204 = 8;
      v60 = v57;
      v85 = v56;
      while( true ) {
        v78 = *(unsigned short *)(v85 + 0x246);
        v79 = v78 * 0x14;
        v76 = 0xffffffffffffffff;
        v69 = (unsigned long *)(v85 + 0x168);
        v27 = (char (*)[16])(v85 + -0x18);
        do {
          v93 = v27;
          if (!v79) goto label_106185608;
          v80 = (unsigned long *)((long)v69 + 0x14);
          v84 = (SUB168(*(unsigned __int128 *)v10,0) & 0xff00ff00ff00ff00) >> 8 | (SUB168(*(unsigned __int128 *)v10,0) & 0xff00ff00ff00ff) << 8;
          v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
          v83 = v84 >> 0x20 | v84 << 0x20;
          v84 = (*v69 & 0xff00ff00ff00ff00) >> 8 | (*v69 & 0xff00ff00ff00ff) << 8;
          v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
          v84 = v84 >> 0x20 | v84 << 0x20;
          if (v83 != v84) { // branch-flip
label_1061855c8:
            v82 = 1;
            if (v83 < v84)
              v82 = -1;
          }
          else {
            v84 = (SUB168(*(unsigned __int128 *)v10,8) & 0xff00ff00ff00ff00) >> 8 | (SUB168(*(unsigned __int128 *)v10,8) & 0xff00ff00ff00ff) << 8;
            v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
            v83 = v84 >> 0x20 | v84 << 0x20;
            v84 = (v69[1] & 0xff00ff00ff00ff00) >> 8 | (v69[1] & 0xff00ff00ff00ff) << 8;
            v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
            v84 = v84 >> 0x20 | v84 << 0x20;
            if (v83 != v84) goto label_1061855c8;
            v67 = (v189 & 0xff00ff00) >> 8 | (v189 & 0xff00ff) << 8;
            v83 = v67 >> 0x10 | v67 << 0x10;
            v67 = (*(unsigned int *)&v69[2] & 0xff00ff00) >> 8 | (*(unsigned int *)&v69[2] & 0xff00ff) << 8;
            v84 = v67 >> 0x10 | v67 << 0x10;
            if (v83 != v84) goto label_1061855c8;
            v82 = 0;
          }
          v101 = 0 < v82;
          if (v82 <= -1)
            v101 = '\xff';
          v27 = &v93[2];
          v76 += 1;
          v79 -= 0x14;
          v69 = v80;
        } while (v101 == '\x01');
        v78 = v76;
        if (!v101) goto label_106185600;
label_106185608:
        if (!v60) goto label_1061879f4;
        v85 = *(long *)(v85 + v78 * 8 + 0x248);
        v60 -= 1;
      }
    }
    *(unsigned __int128 *)v10 = *(char (*)[16])&v86[4];
    v188 = SUB164(*(unsigned __int128 *)v10,0xc);
    v187 = SUB164(*(unsigned __int128 *)v10,8);
    v186 = SUB164(*(unsigned __int128 *)v10,4);
    v55 = SUB164(*(unsigned __int128 *)v10,0);
    v189 = *(unsigned int *)&v86[6];
label_1061879f4:
    v204 = 8;
    v49 = (char *)0x1092163d8;
    v3 = CONCAT31((undefined3)v189,((char *)&v188)[3]);
    v58 = CONCAT35((undefined3)v188,CONCAT41(v187,((char *)&v186)[3]));
    *(char *)&v207 = (char)(v55 >> 0x18);
    v206 = (unsigned short)(v55 >> 8);
    v28 = v55;
    v207 = CONCAT31((undefined3)v186,(char)v207);
    v212 = ((char *)&v189)[3];
  }
  else {
label_1061857cc:
    if (((long *)a1)[0xe]) {
      v86 = ((unsigned long **)a1)[0xd];
      v56 = ((long *)a1)[0xe] << 5;
      do {
        v58 = *v86;
        v64 = v86[1];
        v141 = (unsigned long)v58 >> 0x20;
        v140 = (char)((unsigned long)v58 >> 0x18);
        v139 = (char)((unsigned long)v58 >> 0x10);
        v138 = (char)((unsigned long)v58 >> 8);
        v30 = (unsigned char)v58;
        v52._0_3_ = (undefined3)((unsigned long)v64 >> 0x28);
        *(unsigned int *)&v36[1] = SUB84((unsigned long)v64 >> 8,0);
        v36[0] = (unsigned char)v64;
        *(unsigned __int128 *)v10 = *(char (*)[16])&v86[2];
        v144 = SUB163(*(unsigned __int128 *)v10,0xd);
        v143 = SUB164(*(unsigned __int128 *)v10,9);
        v40 = SUB164(*(unsigned __int128 *)v10,5);
        v142 = SUB164(*(unsigned __int128 *)v10,1);
        ((char *)&v52)[3] = SUB161(*(unsigned __int128 *)v10,0);
        v265 = NULL;
        v208 = 0;
        v207 = 0;
        v206 = 0;
        v28 = 1;
        v59 = (unsigned long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBT_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1c_9MapValuesNtNtB1e_7storage16StorageAllocatorEB2I_E6insertB1e_(&v35,&v30,__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtB7_7history9MapValuesNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28));
        v208 = (char)((unsigned long)v59 >> 0x38);
        v207 = (unsigned int)((unsigned long)v59 >> 0x18);
        v206 = (unsigned short)((unsigned long)v59 >> 8);
        v28 = (unsigned char)v59;
        if (v59) {
          v59 = (unsigned long *)__RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtB7_7history9MapValuesNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v28);
          v98 = (long *)CONCAT17(v208,CONCAT43(v207,CONCAT21(v206,v28)));
          v57 = *v98;
          *v98 = v57 + -1;
          LORelease();
          if (v57 == 1) {
            DataMemoryBarrier(2,1);
            v59 = (unsigned long *)__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v28);
          }
        }
        v86 = &v86[4];
        v56 -= 0x20;
      } while (v56);
    }
    v56 = ((long *)a1)[5];
    if (v56) {
      v95 = ((unsigned long **)a1)[4];
      v86 = v95;
label_1061858a0:
      *(unsigned __int128 *)v10 = *(char (*)[16])&v86[4];
      *(unsigned __int128 *)v12 = *(char (*)[16])&v86[6];
      v52._0_3_ = SUB163(*(unsigned __int128 *)v10,0xd);
      *(unsigned int *)&v36[1] = SUB164(*(unsigned __int128 *)v10,9);
      v36[0] = SUB161(*(unsigned __int128 *)v10,8);
      v88 = v36[0];
      v141 = SUB164(*(unsigned __int128 *)v10,4);
      v140 = SUB161(*(unsigned __int128 *)v10,3);
      v139 = SUB161(*(unsigned __int128 *)v10,2);
      v138 = SUB161(*(unsigned __int128 *)v10,1);
      v30 = SUB161(*(unsigned __int128 *)v10,0);
      v144 = SUB163(*(unsigned __int128 *)v12,0xd);
      v143 = SUB164(*(unsigned __int128 *)v12,9);
      v40 = SUB164(*(unsigned __int128 *)v12,5);
      v142 = SUB164(*(unsigned __int128 *)v12,1);
      ((char *)&v52)[3] = SUB161(*(unsigned __int128 *)v12,0);
      v97 = (unsigned int *)(unsigned long)v36[0];
      if (v36[0] != 2) { // branch-flip
        v67 = v141 ^ ((unsigned int)(SUB164(*(unsigned __int128 *)v10,0) * 0x27220a95) >> 0x1b | SUB164(*(unsigned __int128 *)v10,0) * -0x1bbead60);
        v67 = (unsigned int)v36[0] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
        v67 = v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60;
        if (v36[0] & 1) { // branch-flip
          v67 = *(unsigned int *)&v36[1] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v85 = 5;
          v60 = 9;
          v57 = 0xd;
        }
        else {
          v67 = (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60) ^ 0x14;
          v67 = v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60;
          v67 = *(unsigned int *)&v36[1] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v67 = v52 ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v85 = 9;
          v60 = 0xd;
          v57 = 0x11;
        }
        v67 = *(unsigned int *)&v36[v85] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
        v67 = *(unsigned int *)&v36[v60] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
        v71 = *(unsigned int *)&v36[v57];
      }
      else {
        v67 = v52 ^ ((*(unsigned int *)&v36[1] ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (*(unsigned int *)&v36[1] ^ 0xab13c2e7) * -0x1bbead60);
        v67 = v142 ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
        v71 = v40;
      }
      v66 = v67 * 0x27220a95;
      v1 = &v86[0x10];
      v71 = (v71 ^ (v66 >> 0x1b | v67 * -0x1bbead60)) * 0x27220a95;
      v98 = (long *)(unsigned long)v71;
      v61 = (long *)__RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&v35);
      v67 = 0;
      v57 = *v61;
      v66 = v52;
      while (v52 = v66, !v57) {
        v92 = 1 << (unsigned long)(v71 >> (unsigned long)(v67 & 0x1f) & 0x1f);
        v2 = *(unsigned int *)&v61[0x22];
        v99 = (unsigned char *)(unsigned long)v2;
        if (!(v2 & v92)) goto label_106185c5c;
        v57 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
        if (!v57) goto label_106188054;
        v2 &= v92 - 1;
        v101 = POPCOUNT((char)(v2 >> 8));
        v102 = POPCOUNT((char)(v2 >> 0x10));
        v103 = POPCOUNT((char)(v2 >> 0x18));
        v5 = CONCAT41(CONCAT13(v103,CONCAT12(v102,CONCAT11(v101,POPCOUNT((char)v2)))) >> 8,POPCOUNT((char)v2) + v101 + v102 + v103);
        v57 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v57,&v61[(unsigned long)v5 + 2]);
        if (v57) {
          v125 = (undefined7)((unsigned long)v57 >> 8);
          v32 = v57;
          v57 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v32,0x10994d4c0,0x10994d320);
          goto label_106187a3c;
        }
        v57 = v61[(unsigned long)v5 + 2];
        v76 = *(unsigned long *)(v57 + 0x10);
        if (0x7fffffffffffffff <= v76) goto label_106187890;
        *(unsigned long *)(v57 + 0x10) = v76 + 1;
        v61 = *(long **)(v57 + 0x28);
        if (!v61) goto label_10618789c;
        *(unsigned long *)(v57 + 0x10) = v76;
        v67 += 5;
        v57 = *v61;
        v66 = v52;
      }
      if (v57 != 1) { // branch-flip
        if (v61[3]) {
          v57 = v61[3] * 0x30;
          v60 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
          v98 = (long *)(v61[2] + 9);
          if (v88 & 1) { // branch-flip
            do {
              v4 = ((unsigned char *)v98)[-1];
              if ((((v88 == 2) == (v4 == 2)) && ((v4 == 2 || (v4 == (v88 & 1) && *(long *)((long)v98 + -9) == v60)))) && (v98[1] == CONCAT44(v40,v142) && *v98 == CONCAT44(v66,*(unsigned int *)&v36[1]))) goto label_106185c54;
              v98 = &v98[6];
              v57 -= 0x30;
            } while (v57);
          }
          else {
            do {
              v4 = ((unsigned char *)v98)[-1];
              if ((v88 == 2) == (v4 == 2)) {
                if (v4 != 2) { // branch-flip
                  if ((v4 == (v88 & 1) && *(long *)((long)v98 + -9) == v60) && ((*v98 == CONCAT44(v66,*(unsigned int *)&v36[1]) && v98[1] == CONCAT44(v40,v142)) && *(int *)&v98[2] == v143)) goto label_106185c54;
                }
                else if (v98[1] == CONCAT44(v40,v142) && *v98 == CONCAT44(v66,*(unsigned int *)&v36[1])) goto label_106185c54;
              }
              v98 = &v98[6];
              v57 -= 0x30;
            } while (v57);
          }
        }
      }
      else {
        v76 = v61[2];
        v98 = (long *)v61[1];
        if ((unsigned long)v61[0x19] <= 4) {
          v76 = v61[0x19];
          v98 = &v61[1];
        }
        if (v76) {
          v57 = v76 * 0x30;
          v60 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
          v98 = (long *)((long)v98 + 9);
          if (v88 & 1) { // branch-flip
            do {
              v4 = ((unsigned char *)v98)[-1];
              if (((v88 == 2) == (v4 == 2)) && (((v4 == 2 || (v4 == (v88 & 1) && *(long *)((long)v98 + -9) == v60)) && (v98[1] == CONCAT44(v40,v142) && *v98 == CONCAT44(v66,*(unsigned int *)&v36[1]))))) goto label_106185c54;
              v98 = &v98[6];
              v57 -= 0x30;
            } while (v57);
          }
          else {
            do {
              v4 = ((unsigned char *)v98)[-1];
              if ((v88 == 2) == (v4 == 2)) {
                if (v4 != 2) { // branch-flip
                  if ((v4 == (v88 & 1) && *(long *)((long)v98 + -9) == v60) && ((*v98 == CONCAT44(v66,*(unsigned int *)&v36[1]) && v98[1] == CONCAT44(v40,v142)) && *(int *)&v98[2] == v143)) goto label_106185c54;
                }
                else if (v98[1] == CONCAT44(v40,v142) && *v98 == CONCAT44(v66,*(unsigned int *)&v36[1])) goto label_106185c54;
              }
              v98 = &v98[6];
              v57 -= 0x30;
            } while (v57);
          }
        }
      }
label_106185c5c:
      v28 = 1;
      goto label_106185c60;
    }
label_106185f8c:
    v56 = ((long *)a1)[0x14];
    if (!v56) {
label_106186708:
      if (((long *)a1)[8]) {
        v56 = ((long *)a1)[7];
        v57 = v56 + ((long *)a1)[8] * 0xe0;
label_106186778:
        v58 = *(unsigned long *)(v56 + 0xb0);
        *(unsigned __int128 *)v10 = *(char (*)[16])(v56 + 0xb8);
        v165 = (unsigned long)*(unsigned long *)(v56 + 0xa8) >> 0x20;
        v45 = (unsigned int)*(unsigned long *)(v56 + 0xa8);
        v167 = (unsigned long)v58 >> 0x38;
        v166 = (unsigned short)((unsigned long)v58 >> 0x28);
        *(unsigned int *)&v41[1] = SUB84((unsigned long)v58 >> 8,0);
        v41[0] = (unsigned char)v58;
        v176 = SUB163(*(unsigned __int128 *)v10,0xd);
        v175 = SUB164(*(unsigned __int128 *)v10,9);
        v174 = SUB161(*(unsigned __int128 *)v10,8);
        v173 = SUB161(*(unsigned __int128 *)v10,7);
        v172 = SUB162(*(unsigned __int128 *)v10,5);
        v171 = SUB161(*(unsigned __int128 *)v10,4);
        v170 = SUB161(*(unsigned __int128 *)v10,3);
        v169 = SUB162(*(unsigned __int128 *)v10,1);
        v168 = SUB161(*(unsigned __int128 *)v10,0);
        *(char (*)[16])((unsigned long)&v30 | 2) = *(char (*)[16])(v56 + 200);
        *(unsigned int *)((char (*)[16])((unsigned long)&v30 | 2))[1] = *(unsigned int *)(v56 + 0xd8);
        __RINvMs1_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_21FragmentIndexSnapshotNtNtB8_5delta7DeltaIdE17to_fragment_indexNtNtB8_7storage16StorageAllocatorEB8_((long)&v40 + 3,v56);
        v88 = v41[0];
        v138 = *(char *)(v56 + 0xdc);
        v30 = 0;
        if (v41[0] != 2) { // branch-flip
          v67 = v165 ^ (v45 * 0x27220a95 >> 0x1b | v45 * -0x1bbead60);
          v67 = (unsigned int)v41[0] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v67 = v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60;
          if (v41[0] & 1) { // branch-flip
            v67 = *(unsigned int *)&v41[1] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
            v79 = 5;
            v85 = 9;
            v60 = 0xd;
          }
          else {
            v67 = (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60) ^ 0x14;
            v67 = v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60;
            v67 = *(unsigned int *)&v41[1] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
            v67 = CONCAT13(v168,CONCAT12(v167,v166)) ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
            v79 = 9;
            v85 = 0xd;
            v60 = 0x11;
          }
          v67 = *(unsigned int *)&v41[v79] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v67 = *(unsigned int *)&v41[v85] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v71 = *(unsigned int *)&v41[v60];
        }
        else {
          v67 = CONCAT13(v168,CONCAT12(v167,v166)) ^ ((*(unsigned int *)&v41[1] ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (*(unsigned int *)&v41[1] ^ 0xab13c2e7) * -0x1bbead60);
          v67 = CONCAT13(v171,CONCAT12(v170,v169)) ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
          v71 = CONCAT13(v174,CONCAT12(v173,v172));
        }
        v66 = v67 * 0x27220a95;
        v56 += 0xe0;
        v71 = (v71 ^ (v66 >> 0x1b | v67 * -0x1bbead60)) * 0x27220a95;
        v97 = (unsigned int *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdNtNtB7_18history_checkpoint23CheckpointScratchBufferNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(&v42);
        v67 = 0;
        v60 = 0;
        while (!*(long *)v97) {
          v92 = 1 << (unsigned long)(v71 >> (unsigned long)(v67 & 0x1f) & 0x1f);
          v2 = v97[0x44];
          v66 = v2 & v92 - 1;
          v101 = POPCOUNT((char)(v66 >> 8));
          v102 = POPCOUNT((char)(v66 >> 0x10));
          v103 = POPCOUNT((char)(v66 >> 0x18));
          v5 = CONCAT41(CONCAT13(v103,CONCAT12(v102,CONCAT11(v101,POPCOUNT((char)v66)))) >> 8,POPCOUNT((char)v66) + v101 + v102 + v103);
          v76 = v5;
          v66 = (unsigned int)v5;
          if (!(v2 & v92)) {
            v97[0x44] = v2 | v92;
            v277 = 0;
            v208 = 0;
            v207 = 0;
            v206 = 0;
            v28 = 1;
            v99 = (unsigned char *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdNtNtB7_18history_checkpoint23CheckpointScratchBufferNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
            v186 = 0;
            v2 = v97[2];
            v91 = (unsigned char *)(unsigned long)v2;
            v55 = v66;
            if (v2 < v66) goto label_106187d1c;
            if (v2 == 0x20) goto label_10618806c;
            memmove(&v97[v76 * 2 + 6],&v97[v76 * 2 + 4],((long)v91 - v76) * 8);
            *(unsigned char **)&v97[v76 * 2 + 4] = v99;
            v97[2] = v2 + 1;
          }
          v97 = (unsigned int *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history15ScratchBufferIdNtNtB7_18history_checkpoint23CheckpointScratchBufferNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(&v97[v76 * 2 + 4]);
          v60 += 1;
          v67 += 5;
        }
        if (*(long *)v97 != 1) { // branch-flip
          v60 = *(long *)&v97[4];
          v85 = *(long *)&v97[6];
          if (v85) {
            v79 = v85 * 0x368;
            v11 = CONCAT17(v174,CONCAT16(v173,CONCAT24(v172,CONCAT13(v171,CONCAT12(v170,v169)))));
            v62 = CONCAT17(v168,CONCAT16(v167,CONCAT24(v166,*(unsigned int *)&v41[1])));
            v98 = (long *)(v60 + 0x349);
            if (v88 & 1) { // branch-flip
              do {
                v4 = ((unsigned char *)v98)[-1];
                if (((v88 == 2) == (v4 == 2)) && (((v4 == 2 || (v4 == (v88 & 1) && *(long *)((long)v98 + -9) == CONCAT44(v165,v45))) && (v98[1] == v11 && *v98 == v62)))) goto label_106186b9c;
                v98 = &v98[0x6d];
                v79 -= 0x368;
              } while (v79);
            }
            else {
              do {
                v4 = ((unsigned char *)v98)[-1];
                if ((v88 == 2) == (v4 == 2)) {
                  if (v4 != 2) { // branch-flip
                    if ((v4 == (v88 & 1) && *(long *)((long)v98 + -9) == CONCAT44(v165,v45)) && ((*v98 == CONCAT17(v168,CONCAT16(v167,CONCAT24(v166,*(unsigned int *)&v41[1]))) && v98[1] == CONCAT17(v174,CONCAT16(v173,CONCAT24(v172,CONCAT13(v171,CONCAT12(v170,v169)))))) && *(int *)&v98[2] == v175)) goto label_106186b9c;
                  }
                  else if (v98[1] == v11 && *v98 == v62) goto label_106186b9c;
                }
                v98 = &v98[0x6d];
                v79 -= 0x368;
              } while (v79);
            }
          }
          v272 = CONCAT44(v165,v45);
          v273 = CONCAT17(v167,CONCAT25(v166,CONCAT41(*(unsigned int *)&v41[1],v41[0])));
          v274 = CONCAT17(v173,CONCAT25(v172,CONCAT14(v171,CONCAT13(v170,CONCAT21(v169,v168)))));
          v275 = CONCAT35(v176,CONCAT41(v175,v174));
          memcpy(&v28,&v30,0x340);
          if (v85 == *(long *)&v97[2]) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdNtNtB1U_18history_checkpoint23CheckpointScratchBufferEE8grow_oneB1U_(&v97[2]);
            v60 = *(long *)&v97[4];
          }
          v96 = (void *)(v60 + v85 * 0x368);
          v59 = memcpy(v96,&v28,0x360);
          ((unsigned int *)v96)[0xd8] = v71;
          *(long *)&v97[6] = v85 + 1;
        }
        else {
          v77 = &v97[2];
          v76 = *(unsigned long *)&v97[0x36a];
          v69 = (unsigned long *)&v97[4];
          v94 = v77;
          if (5 <= v76)
            v94 = *(unsigned int **)v77;
          v85 = 0xda8;
          v80 = (unsigned long *)&v97[0x36a];
          if (5 <= v76) {
            v85 = 0x10;
            v80 = v69;
          }
          if (*(long *)((long)v97 + v85)) {
            v85 = *(long *)((long)v97 + v85) * 0x368;
            v62 = CONCAT17(v174,CONCAT16(v173,CONCAT24(v172,CONCAT13(v171,CONCAT12(v170,v169)))));
            v79 = CONCAT17(v168,CONCAT16(v167,CONCAT24(v166,*(unsigned int *)&v41[1])));
            v98 = (long *)((long)v94 + 0x349);
            if (v88 & 1) { // branch-flip
              do {
                v4 = ((unsigned char *)v98)[-1];
                if (((v88 == 2) == (v4 == 2)) && (((v4 == 2 || (v4 == (v88 & 1) && *(long *)((long)v98 + -9) == CONCAT44(v165,v45))) && (v98[1] == v62 && *v98 == v79)))) goto label_106186b9c;
                v98 = &v98[0x6d];
                v85 -= 0x368;
              } while (v85);
            }
            else {
              do {
                v4 = ((unsigned char *)v98)[-1];
                if ((v88 == 2) == (v4 == 2)) {
                  if (v4 != 2) { // branch-flip
                    if ((v4 == (v88 & 1) && *(long *)((long)v98 + -9) == CONCAT44(v165,v45)) && ((*v98 == CONCAT17(v168,CONCAT16(v167,CONCAT24(v166,*(unsigned int *)&v41[1]))) && v98[1] == CONCAT17(v174,CONCAT16(v173,CONCAT24(v172,CONCAT13(v171,CONCAT12(v170,v169)))))) && *(int *)&v98[2] == v175)) goto label_106186b9c;
                  }
                  else if (v98[1] == v62 && *v98 == v79) goto label_106186b9c;
                }
                v98 = &v98[0x6d];
                v85 -= 0x368;
              } while (v85);
            }
          }
          v78 = *v69;
          if ((5 <= v76) && (0x20 <= v78))
            v59 = (unsigned long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdNtNtB1e_18history_checkpoint23CheckpointScratchBufferNtNtB1e_7storage16StorageAllocatorE15split_leaf_nodeB1e_(v97,&v45,&v30,v71,v60);
          else {
            v272 = CONCAT44(v165,v45);
            v273 = CONCAT17(v167,CONCAT25(v166,CONCAT41(*(unsigned int *)&v41[1],v41[0])));
            v274 = CONCAT17(v173,CONCAT25(v172,CONCAT14(v171,CONCAT13(v170,CONCAT21(v169,v168)))));
            v275 = CONCAT35(v176,CONCAT41(v175,v174));
            memcpy(&v28,&v30,0x340);
            if (5 <= v76) // branch-flip
              v84 = v76;
            else {
              v84 = 4;
              v78 = v76;
            }
            if (v78 != v84) // branch-flip
              v69 = v80;
            else {
              __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdNtNtB1Q_18history_checkpoint23CheckpointScratchBufferEj4_E21reserve_one_uncheckedB1Q_(v77);
              v94 = *(unsigned int **)v77;
              v78 = *v69;
            }
            v59 = memcpy(&v94[v78 * 0xda],&v28,0x360);
            (&v94[v78 * 0xda])[0xd8] = v71;
            *v69 = *v69 + 1;
          }
        }
        goto label_10618676c;
      }
label_106186d20:
      if (((long *)a1)[0xb]) {
        v61 = ((long **)a1)[10];
        v90 = &v61[((long *)a1)[0xb] * 0x33];
        v89 = (long *)a2[1];
        v69 = (unsigned long *)*a2;
        if ((long *)a2[4] <= (long *)0x1) {
          v89 = (long *)a2[4];
          v69 = a2;
        }
        v70 = (unsigned char *)((long)v89 << 5);
label_106186d98:
        v58 = 8;
        v178 = v61[0x2c];
        v179 = v61[0x2d];
        *(unsigned __int128 *)v10 = *(char (*)[16])&v61[0x1e];
        v125 = (undefined7)((unsigned long)v61[0x1c] >> 8);
        v32 = v61[0x1c];
        v126 = (undefined7)((unsigned long)v61[0x1d] >> 8);
        v38 = v61[0x1d];
        v128 = SUB167(*(unsigned __int128 *)v10,9);
        v43 = SUB161(*(unsigned __int128 *)v10,8);
        v127 = SUB168(*(unsigned __int128 *)v10,0);
        v114 = v61[0xf];
        if (v114 != -2) {
          *(unsigned __int128 *)v7 = *(char (*)[16])&v61[0x19];
          v278 = (long *)CONCAT44(((unsigned int *)&v278)[1],*(unsigned int *)&v61[0x1b]);
          if (v114 != -1) { // branch-flip
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v30,&v61[0xf]);
            v114 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
            v109 = CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0]));
            v108 = CONCAT35((undefined3)v40,CONCAT41(v142,((char *)&v52)[3]));
            v112 = v61[0x12];
            if (v112 != -1) {
label_106186e08:
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v30,&v61[0x12]);
              v112 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
              v110 = (unsigned short *)CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0]));
              v107 = CONCAT35((undefined3)v40,CONCAT41(v142,((char *)&v52)[3]));
            }
          }
          else {
            v112 = v61[0x12];
            if (v112 != -1) goto label_106186e08;
          }
          v76 = v61[0x17];
          v98 = (long *)v61[0x16];
          if ((unsigned long)v61[0x15] <= 1) {
            v76 = v61[0x15];
            v98 = &v61[0x16];
          }
          v141 = 0;
          v140 = 0;
          v139 = 0;
          v138 = 0;
          v30 = 0;
          v59 = (unsigned long *)__RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb3git9CommitOidj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&v30,v98,(long)v98 + v76 * 0x14);
          v113 = (unsigned long *)CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
          v111 = CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0]));
          v48 = (unsigned char *)CONCAT35((undefined3)v40,CONCAT41(v142,((char *)&v52)[3]));
          v202 = CONCAT35(v144,CONCAT41(v143,((char *)&v40)[3]));
        }
        v34 = v61[0x20];
        v183 = v61[0x21];
        v184 = v61[0x22];
        v185 = v61[0x23];
        v33 = (char *)v61[0x24];
        v180 = v61[0x25];
        v181 = v61[0x26];
        v182 = v61[0x27];
        v8[8] = v43;
        *(unsigned long *)v8 = (unsigned long)v127;
        memcpy(&v8[9],&v128,7);
        v187 = (unsigned int)((undefined7)v125 >> 0x18);
        v186 = (unsigned int)CONCAT71(v125,v32);
        v189 = (unsigned int)((undefined7)v126 >> 0x18);
        v188 = (unsigned int)CONCAT71(v126,v38);
        v192 = (unsigned int)((undefined7)v128 >> 0x18);
        v191 = SUB168(*(unsigned __int128 *)v8,4);
        v190 = SUB84(v127,0);
        v201 = *(unsigned int *)&v278;
        v99 = (unsigned char *)v61[8];
        v39 = v48;
        v194 = (unsigned long)v202 >> 0x38;
        v193 = (unsigned short)((unsigned long)v202 >> 0x28);
        *(unsigned int *)&v53[1] = SUB84((unsigned long)v202 >> 8,0);
        v53[0] = (unsigned char)v202;
        v98 = (long *)((long)v99 * 0x78);
        v200 = SUB163(*(unsigned __int128 *)v7,0xd);
        v199 = SUB164(*(unsigned __int128 *)v7,9);
        v198 = SUB161(*(unsigned __int128 *)v7,8);
        v197 = SUB161(*(unsigned __int128 *)v7,7);
        v196 = SUB166(*(unsigned __int128 *)v7,1);
        v195 = SUB161(*(unsigned __int128 *)v7,0);
        if (v99 <= (unsigned char *)0x111111111111111) {
          if (v98) { // branch-flip
            v57 = v61[7];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v59);
            *(unsigned __int128 *)v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v98,8);
            v64 = SUB168(*(unsigned __int128 *)v10,8);
            v56 = SUB168(*(unsigned __int128 *)v10,0);
            if (!v56) goto label_1061878ac;
            if (v99) {
              v100 = NULL;
              v91 = v99;
              do {
                if (v98 == v100) goto label_106186f7c;
                v91 = &v91[-1];
                v60 = v57 + 0x78;
                v59 = (unsigned long *)(v56 + (long)v100);
                __RNvXsi_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&v32,v57,v64);
                v59[8] = v131;
                v59[9] = v132;
                v59[10] = v133;
                v59[0xb] = v134;
                v59[0xc] = v135;
                v59[0xd] = v136;
                v59[0xe] = v137;
                *v59 = CONCAT71(v125,v32);
                v59[1] = CONCAT71(v126,v38);
                v59[2] = (unsigned long)v127;
                v59[3] = CONCAT71(v128,v43);
                v100 = &v100[0xf];
                *(char (*)[16])&v59[4] = *(unsigned __int128 *)v13;
                v59[6] = v129;
                v59[7] = v130;
                v64 = v65;
                v57 = v60;
              } while (v91);
            }
          }
          else {
            v56 = 8;
          }
label_106186f7c:
          v91 = &v28;
          v57 = v61[10];
          v60 = v57 + v61[0xb] * 0x218;
          v47 = 0;
          v125 = (undefined7)((unsigned long)v57 >> 8);
          v32 = v57;
          v126 = (undefined7)((unsigned long)v60 >> 8);
          v38 = v60;
          v127 = &v47;
          v48 = v99;
          v202 = v56;
          v203 = v99;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtBZ_18history_checkpoint22CheckpointWorktreeFileEEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB2Z_3map3MapINtNtNtB33_5slice4iter4IterNtB1K_22HistoryCheckpointInodeENvMsg_B1K_B4w_19to_checkpoint_inodeEINtNtB33_6result6ResultNtNtB33_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterBZ_(v7,&v32);
          v57 = v47;
          v58 = *(unsigned long *)&v7[8]; // branch-flip
          if (v47) {
            if (v278) {
              v98 = v278;
              v60 = *(unsigned long *)&v7[8];
              do {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtBG_18history_checkpoint22CheckpointWorktreeFileEEBG_(v60);
                v60 += 0x460;
                v98 = (long *)((long)v98 - 1);
              } while (v98);
            }
            if (*(unsigned long *)v7)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,*(unsigned long *)v7 * 0x460,8);
          }
          else {
            v57 = *(unsigned long *)&v7[8];
            if ((char *)*(unsigned long *)v7 != (char *)0xffffffffffffffff) {
              v49 = (char *)*(unsigned long *)v7;
              v204 = *(unsigned long *)&v7[8];
              v205 = v278;
              __RINvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB6_8FileTreeNtNtB8_7storage16StorageAllocatorNtNtB8_18history_checkpoint22CheckpointWorktreeFileE3newINtNtCshxvaOLs88l5_5alloc3vec3VecINtB6_5InodeB1x_EEEB8_(&v30,&v48,&v49);
              if (*v61 == 1) {
                v76 = v61[3];
                v98 = (long *)v61[2];
                if ((unsigned long)v61[1] <= 1) {
                  v76 = v61[1];
                  v98 = &v61[2];
                }
                v78 = v76;
                if (v76 <= 1) {
                  memcpy(&v32,v98,v76 * 0x14);
label_1061870f0:
                  memcpy(&v7[1],&v125,7);
                  v7[0] = v32;
                  v7[8] = v38;
                  memcpy(&v7[9],&v126,7);
                  v278 = v127;
                  v88 = 1;
                  goto label_106187104;
                }
                v58 = 0;
                v84 = v76 * 0x14;
                if ((!SUB168(ZEXT816(v76) * ZEXT816(0x14),8)) && (!((v76 * 5 & 0x3fffffffffffffff) >> 0x3d))) {
                  if (v84) { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
                    v96 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v84,1);
                    v58 = 1;
                    if (!v96) goto label_106187d14;
                  }
                  else {
                    v78 = 0;
                    v96 = (void *)0x1;
                  }
                  memcpy(v96,v98,v84);
                  v125 = (undefined7)((unsigned long)v96 >> 8);
                  v32 = (unsigned char)v96;
                  v126 = (undefined7)(v76 >> 8);
                  v38 = v76;
                  goto label_1061870f0;
                }
label_106187d14:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v58,v84);
label_106187d1c:
                v208 = (char)((unsigned long)&v55 >> 0x38);
                v207 = (unsigned int)((unsigned long)&v55 >> 0x18);
                v206 = (unsigned short)((unsigned long)&v55 >> 8);
                v28 = (unsigned char)&v55;
                v75 = &v39;
                v39 = v91;
                goto label_106187d38;
              }
              v76 = v61[2];
              v98 = (long *)v61[1];
              if ((unsigned long)v61[5] <= 1) {
                v76 = v61[5];
                v98 = &v61[1];
              }
              *(unsigned long *)&v16[8] = 0;
              *(unsigned long *)v16 = *(unsigned long *)&v13[8];
              *(unsigned __int128 *)v13 = *(unsigned __int128 *)v16 << 0x40;
              __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&v32,v98,&v98[v76 * 4]);
              v88 = 0;
              memcpy(&v7[1],&v126,7);
              v7[0] = v38;
              *(unsigned long *)&v7[8] = (unsigned long)v127;
              v278 = (long *)CONCAT71(v128,v43);
              v78 = CONCAT71(v125,v32);
              v106 = (unsigned long *)*(unsigned long *)v13;
label_106187104:
              v58 = __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBJ_(v18,&v61[0xc]);
              v98 = (long *)v61[0x2f];
              v100 = (long *)v61[0x2e];
              if ((long *)v61[0x32] <= (long *)0x1) {
                v98 = (long *)v61[0x32];
                v100 = &v61[0x2e];
              }
              v97 = (unsigned int *)((long)v98 << 5);
              if (2 <= v98) { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v58);
                v96 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v97,8);
                v99 = &v28;
                if (!v96) {
                  v70 = v99; // return-dupe
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v97);
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                memcpy(v96,v100,(unsigned long)v97);
                v50 = v96;
                v56 = 8;
                v267 = v98;
              }
              else {
                memcpy(&v50,v100,(unsigned long)v97);
                v56 = 0x20;
              }
              *(long **)((long)&v50 + v56) = v98;
              v263 = v178;
              v264 = v179;
              v217 = v109;
              v218 = v108;
              v219 = v112;
              v220 = v110;
              v221 = v107;
              v222 = v113;
              v223 = v111;
              v225 = CONCAT17(v194,CONCAT25(v193,CONCAT41(*(unsigned int *)&v53[1],v53[0])));
              v226 = CONCAT17(v197,CONCAT61(v196,v195));
              v227 = CONCAT35(v200,CONCAT41(v199,v198));
              v224 = v39;
              v228 = v201;
              v229 = CONCAT44(v186,v55);
              v230 = CONCAT44(v188,v187);
              v231 = CONCAT44(v190,v189);
              v234 = v192;
              v233 = (unsigned int)((unsigned long)v191 >> 0x20);
              v232 = (unsigned int)v191;
              v235 = v34;
              v236 = v183;
              v237 = v184;
              v238 = v185;
              v239 = v33;
              v240 = v180;
              v241 = v181;
              v242 = v182;
              v245 = CONCAT35((undefined3)v40,CONCAT41(v142,((char *)&v52)[3]));
              v246 = CONCAT35(v144,CONCAT41(v143,((char *)&v40)[3]));
              v243 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
              v244 = CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0]));
              v251 = v148;
              v252 = v149;
              v253 = v150;
              v254 = v151;
              v247 = v37;
              v248 = v145;
              v249 = v146;
              v250 = v147;
              v259 = v156;
              v260 = v157;
              v261 = v158;
              v262 = v159;
              v255 = v152;
              v256 = v153;
              v257 = v154;
              v258 = v155;
              v208 = 0;
              v207 = 0;
              v206 = 0;
              v210 = (char)(v78 >> 0x38);
              v209 = (undefined6)(v78 >> 8);
              v46 = v78;
              v4 = v46;
              v213 = SUB164(*(unsigned __int128 *)v7,4);
              v212 = SUB161(*(unsigned __int128 *)v7,3);
              v211 = SUB162(*(unsigned __int128 *)v7,1);
              v51 = SUB161(*(unsigned __int128 *)v7,0);
              v215 = SUB167(*(unsigned __int128 *)v7,9);
              v214 = SUB161(*(unsigned __int128 *)v7,8);
              v29 = v278;
              *(unsigned long *)&v19[8] = v114;
              v216 = v106;
              v28 = v88;
              v63 = memcpy(&v45,&v51,0x1b0);
              v100 = v267;
              v96 = v50;
              memcpy(&v164,&v266,0x10);
              v98 = v265;
              if (v267 <= (long *)0x1)
                v98 = v267;
              v68 = v265;
              if (!v98) {
                if (2 <= v89) { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v63);
                  v63 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v70,8);
                  if (!v63) {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
                  }
                  memcpy(v63,v69,(unsigned long)v70);
                  v208 = (char)((unsigned long)v63 >> 0x38);
                  v207 = (unsigned int)((unsigned long)v63 >> 0x18);
                  v206 = (unsigned short)((unsigned long)v63 >> 8);
                  v28 = (unsigned char)v63;
                  v80 = (unsigned long *)&v46;
                  v29 = v89;
                }
                else {
                  memcpy(&v28,v69,(unsigned long)v70);
                  v80 = &v29;
                }
                *v80 = (unsigned long)v89;
                if ((long *)0x2 <= v100)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96,(long)v100 << 5,8);
                v96 = (void *)CONCAT17(v208,CONCAT43(v207,CONCAT21(v206,v28)));
                v68 = (long *)CONCAT17(v210,CONCAT61(v209,v46));
                *(unsigned short *)&v164[1] = v211;
                v164[0] = v51;
                v164[3] = v212;
                *(unsigned int *)&v164[4] = v213;
                memcpy(&v164[9],&v215,7);
                v164[8] = v214;
                v100 = v29;
              }
              v39 = (unsigned char *)v61[0x28];
              v56 = v61[0x29];
              v57 = v61[0x2a];
              v60 = v61[0x2b];
              v194 = (unsigned long)v56 >> 0x38;
              v193 = (unsigned short)((unsigned long)v56 >> 0x28);
              *(unsigned int *)&v53[1] = SUB84((unsigned long)v56 >> 8,0);
              v53[0] = (unsigned char)v56;
              v197 = (char)((unsigned long)v57 >> 0x38);
              v196 = (undefined6)((unsigned long)v57 >> 8);
              v195 = (char)v57;
              v200 = (undefined3)((unsigned long)v60 >> 0x28);
              v199 = (unsigned long)v60 >> 8;
              v198 = (char)v60;
              v141 = 0;
              v140 = 0;
              v139 = 0;
              v138 = 0;
              v52._0_3_ = (undefined3)(v78 >> 0x28);
              *(unsigned int *)&v36[1] = SUB84(v78 >> 8,0);
              v30 = v88;
              v36[0] = v4;
              memcpy((void *)((long)&v52 + 3),&v45,0x1b0);
              v88 = v53[0];
              v91 = v39;
              memcpy(&v162,&v164,0x10);
              v67 = (unsigned int)((unsigned long)v39 >> 0x20) ^ ((unsigned int)((int)v39 * 0x27220a95) >> 0x1b | (int)v39 * -0x1bbead60);
              v67 = (unsigned int)v53[0] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
              v67 = v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60;
              if (v53[0] != 1) { // branch-flip
                v67 = (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60) ^ 0x14;
                v67 = v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60;
                v67 = *(unsigned int *)&v53[1] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
                v67 = CONCAT13(v195,CONCAT12(v194,v193)) ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
                v60 = 9;
                v57 = 0xd;
                v56 = 0x11;
              }
              else {
                v67 = *(unsigned int *)&v53[1] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
                v60 = 5;
                v57 = 9;
                v56 = 0xd;
              }
              v61 = &v61[0x33];
              v67 = *(unsigned int *)&v53[v60] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
              v67 = *(unsigned int *)&v53[v57] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60);
              v71 = (*(unsigned int *)&v53[v56] ^ (v67 * 0x27220a95 >> 0x1b | v67 * -0x1bbead60)) * 0x27220a95;
              v160 = v96;
              v161 = v68;
              v163 = v100;
              v98 = (long *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIdINtB22_16WorktreeSnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileEB2Q_EEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(&v54);
              v67 = 0;
              v56 = 0;
              while (!*v98) {
                v92 = 1 << (unsigned long)(v71 >> (unsigned long)(v67 & 0x1f) & 0x1f);
                v2 = *(unsigned int *)&v98[0x22];
                v66 = v2 & v92 - 1;
                v101 = POPCOUNT((char)(v66 >> 8));
                v102 = POPCOUNT((char)(v66 >> 0x10));
                v103 = POPCOUNT((char)(v66 >> 0x18));
                v5 = CONCAT41(CONCAT13(v103,CONCAT12(v102,CONCAT11(v101,POPCOUNT((char)v66)))) >> 8,POPCOUNT((char)v66) + v101 + v102 + v103);
                v76 = v5;
                v66 = (unsigned int)v5;
                if (!(v2 & v92)) {
                  *(unsigned int *)&v98[0x22] = v2 | v92;
                  v276 = 0;
                  v208 = 0;
                  v207 = 0;
                  v206 = 0;
                  v28 = 1;
                  v97 = (unsigned int *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIdINtB22_16WorktreeSnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileEB2Q_EEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
                  v186 = 0;
                  v2 = *(unsigned int *)&v98[1];
                  v99 = (unsigned char *)(unsigned long)v2;
                  v55 = v66;
                  if (v2 < v66) goto label_106188034;
                  if (v2 == 0x20) {
                    v99 = (unsigned char *)0x20;
                    goto label_106188094;
                  }
                  memmove(&v98[v76 + 3],&v98[v76 + 2],((long)v99 - v76) * 8);
                  v98[v76 + 2] = (long)v97;
                  *(unsigned int *)&v98[1] = v2 + 1;
                }
                v98 = (long *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB7_7history10WorktreeIdINtB22_16WorktreeSnapshotNtB5_16StorageAllocatorNtNtB7_18history_checkpoint22CheckpointWorktreeFileEB2Q_EEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(&v98[v76 + 2]);
                v56 += 1;
                v67 += 5;
              }
              if (*v98 != 1) { // branch-flip
                v56 = v98[2];
                v57 = v98[3];
                if (v57) {
                  v60 = v57 * 0x210;
                  if (v88 & 1) { // branch-flip
                    v100 = (long *)(v56 + 0x1f1);
                    do {
                      if (((*(unsigned char **)((long)v100 + -9) == v91) && (((char *)v100)[-1])) && (v100[1] == CONCAT17(v198,CONCAT16(v197,v196)) && *v100 == CONCAT17(v195,CONCAT16(v194,CONCAT24(v193,*(unsigned int *)&v53[1]))))) goto label_106187778;
                      v100 = &v100[0x42];
                      v60 -= 0x210;
                    } while (v60);
                  }
                  else {
                    v100 = (long *)(v56 + 0x1f1);
                    do {
                      if (((*(unsigned char **)((long)v100 + -9) == v91) && (!(((unsigned char *)v100)[-1] & 1))) && ((*v100 == CONCAT17(v195,CONCAT16(v194,CONCAT24(v193,*(unsigned int *)&v53[1]))) && v100[1] == CONCAT17(v198,CONCAT16(v197,v196))) && *(int *)&v100[2] == v199)) goto label_106187778;
                      v100 = &v100[0x42];
                      v60 -= 0x210;
                    } while (v60);
                  }
                }
                v269 = CONCAT17(v194,CONCAT25(v193,CONCAT41(*(unsigned int *)&v53[1],v53[0])));
                v270 = CONCAT17(v197,CONCAT61(v196,v195));
                v271 = CONCAT35(v200,CONCAT41(v199,v198));
                v268 = v39;
                memcpy(&v28,&v30,0x1e8);
                if (v57 == v98[1]) {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1S_16WorktreeSnapshotNtNtB1U_7storage16StorageAllocatorNtB1S_19DurableWorktreeFileEEE8grow_oneB1U_(&v98[1]);
                  v56 = v98[2];
                }
                v96 = (void *)(v56 + v57 * 0x210);
                v59 = memcpy(v96,&v28,0x208);
                ((unsigned int *)v96)[0x82] = v71;
                v98[3] = v57 + 1;
              }
              else {
                v68 = &v98[1];
                v76 = v98[0x109];
                v80 = (unsigned long *)&v98[2];
                v100 = v68;
                if (5 <= v76)
                  v100 = (long *)*v68;
                v57 = 0x848;
                v81 = (unsigned long *)&v98[0x109];
                if (5 <= v76) {
                  v57 = 0x10;
                  v81 = v80;
                }
                if (*(long *)((long)v98 + v57)) {
                  v57 = *(long *)((long)v98 + v57) * 0x210;
                  if (v88 & 1) { // branch-flip
                    v74 = (long *)((long)v100 + 0x1f1);
                    do {
                      if (((*(unsigned char **)((long)v74 + -9) == v91) && (((char *)v74)[-1])) && (v74[1] == CONCAT17(v198,CONCAT16(v197,v196)) && *v74 == CONCAT17(v195,CONCAT16(v194,CONCAT24(v193,*(unsigned int *)&v53[1]))))) goto label_106187648;
                      v74 = &v74[0x42];
                      v57 -= 0x210;
                    } while (v57);
                  }
                  else {
                    v74 = (long *)((long)v100 + 0x1f1);
                    do {
                      if (((*(unsigned char **)((long)v74 + -9) == v91) && (!(((unsigned char *)v74)[-1] & 1))) && ((*v74 == CONCAT17(v195,CONCAT16(v194,CONCAT24(v193,*(unsigned int *)&v53[1]))) && v74[1] == CONCAT17(v198,CONCAT16(v197,v196))) && *(int *)&v74[2] == v199)) goto label_106187648;
                      v74 = &v74[0x42];
                      v57 -= 0x210;
                    } while (v57);
                  }
                }
                v78 = *v80;
                if ((5 <= v76) && (0x20 <= v78))
                  v59 = (unsigned long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1c_16WorktreeSnapshotNtNtB1e_7storage16StorageAllocatorNtNtB1e_18history_checkpoint22CheckpointWorktreeFileEB2j_E15split_leaf_nodeB1e_(v98,&v39,&v30,v71,v56);
                else {
                  v269 = CONCAT17(v194,CONCAT25(v193,CONCAT41(*(unsigned int *)&v53[1],v53[0])));
                  v270 = CONCAT17(v197,CONCAT61(v196,v195));
                  v271 = CONCAT35(v200,CONCAT41(v199,v198));
                  v268 = v39;
                  memcpy(&v28,&v30,0x1e8);
                  if (5 <= v76) // branch-flip
                    v84 = v76;
                  else {
                    v84 = 4;
                    v78 = v76;
                  }
                  if (v78 != v84) // branch-flip
                    v80 = v81;
                  else {
                    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1O_16WorktreeSnapshotNtNtB1Q_7storage16StorageAllocatorNtNtB1Q_18history_checkpoint22CheckpointWorktreeFileEEj4_E21reserve_one_uncheckedB1Q_(v68);
                    v100 = *v68;
                    v78 = *v80;
                  }
                  v96 = &((char *)v100)[v78 * 0x210];
                  v59 = memcpy(v96,&v28,0x208);
                  ((unsigned int *)v96)[0x82] = v71;
                  *v80 = *v80 + 1;
                }
              }
              goto label_106187840;
            }
          }
          if (v99) {
            v69 = (unsigned long *)(v56 + 0x18);
            do {
              v56 = *(long *)v69[-2];
              *(long *)v69[-2] = v56 + -1;
              LORelease();
              if (v56 != 1) // branch-flip
                v76 = *v69;
              else {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v69[-2]);
                v76 = *v69;
              }
              if (2 <= v76)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69[1],v76 * 0x58,8);
              v69 = &v69[0xf];
              v99 = &v99[-1];
            } while (v99);
            if (v48)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v202,(long)v48 * 0x78,8);
          }
          if (2 <= v114 + 1UL) { // branch-flip
            if (v114 != -2) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v114,1);
              goto label_106187ea4;
            }
          }
          else {
label_106187ea4:
            if ((unsigned long)(v112 - 1U) <= 0xfffffffffffffffd)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110,v112,1);
            if ((unsigned long *)0x2 <= v113)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,(long)v113 * 0x14,1);
          }
          goto label_106187cc0;
        }
        goto label_1061878a8;
      }
      goto label_1061878b8;
    }
    v86 = ((unsigned long **)a1)[0x13];
    v112 = *a3;
    if (v112) {
      v110 = (unsigned short *)((unsigned long)&v28 | 1);
      v111 = a3[1];
      v95 = v86;
label_106185fe8:
      *(unsigned __int128 *)v10 = *(char (*)[16])&v95[4];
      v167 = SUB161(*(unsigned __int128 *)v10,0xf);
      v166 = SUB162(*(unsigned __int128 *)v10,0xd);
      *(unsigned int *)&v41[1] = SUB164(*(unsigned __int128 *)v10,9);
      v41[0] = SUB161(*(unsigned __int128 *)v10,8);
      v165 = SUB164(*(unsigned __int128 *)v10,4);
      v45 = SUB164(*(unsigned __int128 *)v10,0);
      v67 = *(unsigned int *)&v95[6];
      v170 = (char)(v67 >> 0x18);
      v169 = (unsigned short)(v67 >> 8);
      v168 = (char)v67;
      v33 = "mapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen";
      v180 = 3;
      v57 = v111;
      v60 = v112;
      while( true ) {
        v78 = *(unsigned short *)(v60 + 0x246);
        v85 = v78 * 0x14;
        v76 = 0xffffffffffffffff;
        v80 = (unsigned long *)(v60 + 0x168);
        v69 = (unsigned long *)(v60 + -0x18);
        do {
          v87 = v69;
          if (!v85) goto label_1061860c4;
          v81 = (unsigned long *)((long)v80 + 0x14);
          v84 = (SUB168(*(unsigned __int128 *)v10,0) & 0xff00ff00ff00ff00) >> 8 | (SUB168(*(unsigned __int128 *)v10,0) & 0xff00ff00ff00ff) << 8;
          v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
          v83 = v84 >> 0x20 | v84 << 0x20;
          v84 = (*v80 & 0xff00ff00ff00ff00) >> 8 | (*v80 & 0xff00ff00ff00ff) << 8;
          v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
          v84 = v84 >> 0x20 | v84 << 0x20;
          if (v83 != v84) { // branch-flip
label_106186084:
            v82 = 1;
            if (v83 < v84)
              v82 = -1;
          }
          else {
            v84 = (SUB168(*(unsigned __int128 *)v10,8) & 0xff00ff00ff00ff00) >> 8 | (SUB168(*(unsigned __int128 *)v10,8) & 0xff00ff00ff00ff) << 8;
            v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
            v83 = v84 >> 0x20 | v84 << 0x20;
            v84 = (v80[1] & 0xff00ff00ff00ff00) >> 8 | (v80[1] & 0xff00ff00ff00ff) << 8;
            v84 = (v84 & 0xffff0000ffff0000) >> 0x10 | (v84 & 0xffff0000ffff) << 0x10;
            v84 = v84 >> 0x20 | v84 << 0x20;
            if (v83 != v84) goto label_106186084;
            v71 = (v67 & 0xff00ff00) >> 8 | (v67 & 0xff00ff) << 8;
            v83 = v71 >> 0x10 | v71 << 0x10;
            v71 = (*(unsigned int *)&v80[2] & 0xff00ff00) >> 8 | (*(unsigned int *)&v80[2] & 0xff00ff) << 8;
            v84 = v71 >> 0x10 | v71 << 0x10;
            if (v83 != v84) goto label_106186084;
            v82 = 0;
          }
          v101 = 0 < v82;
          if (v82 <= -1)
            v101 = '\xff';
          v69 = &v87[4];
          v76 += 1;
          v85 -= 0x14;
          v80 = v81;
        } while (v101 == '\x01');
        v78 = v76;
        if (!v101) goto label_1061860bc;
label_1061860c4:
        if (!v57) goto label_106187aa0;
        v60 = *(long *)(v60 + v78 * 8 + 0x248);
        v57 -= 1;
      }
    }
    *(unsigned __int128 *)v10 = *(char (*)[16])&v86[4];
    v167 = SUB161(*(unsigned __int128 *)v10,0xf);
    v166 = SUB162(*(unsigned __int128 *)v10,0xd);
    *(unsigned int *)&v41[1] = SUB164(*(unsigned __int128 *)v10,9);
    v41[0] = SUB161(*(unsigned __int128 *)v10,8);
    v165 = SUB164(*(unsigned __int128 *)v10,4);
    v45 = SUB164(*(unsigned __int128 *)v10,0);
    v3 = *(unsigned int *)&v86[6];
    v170 = (char)((unsigned int)v3 >> 0x18);
    v169 = (unsigned short)((unsigned int)v3 >> 8);
    v168 = (char)v3;
label_106187aa0:
    v180 = 3;
    v33 = "mapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen";
    v3 = CONCAT22(v169,CONCAT11(v168,v167));
    v58 = CONCAT26(v166,CONCAT42(*(unsigned int *)&v41[1],CONCAT11(v41[0],((char *)&v165)[3])));
    *(char *)&v207 = (char)(v45 >> 0x18);
    v206 = (unsigned short)(v45 >> 8);
    v28 = v45;
    v207 = CONCAT31((undefined3)v165,(char)v207);
    v212 = v170;
  }
  v209 = (undefined6)((unsigned long)v58 >> 0x10);
  v46 = (unsigned long)v58 >> 8;
  v208 = (char)v58;
  v211 = (unsigned short)((unsigned int)v3 >> 0x10);
  v51 = (unsigned int)v3 >> 8;
  v210 = (char)v3;
  v57 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint23MissingCheckpointObjectE4fromB1n_(&v28);
  goto label_106187cc0;
label_106185600:
  __RNvMsw_NtCs3D23YHuNlAj_7deltadb3gitNtB5_7BlobOid12digest_bytes(&v28,*(unsigned long *)*v27,*(unsigned long *)&v93[2][8]);
  if ((CONCAT17(v208,CONCAT43(v207,CONCAT21(v206,v28))) != CONCAT44(v186,v55) || CONCAT17(v210,CONCAT61(v209,v46)) != CONCAT44(v188,v187)) || CONCAT13(v212,CONCAT21(v211,v51)) != v189) goto label_106187d58;
  *(unsigned __int128 *)v7 = *v27;
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v30,v7);
  if (v30 != 0xff) { // branch-flip
    *(unsigned short *)((unsigned long)&v28 | 1) = *(unsigned short *)((unsigned long)&v30 | 1);
    *(char *)&((unsigned short *)((unsigned long)&v28 | 1))[1] = *(char *)&((unsigned short *)((unsigned long)&v30 | 1))[1];
    v28 = v30;
    v208 = (char)(v141 >> 0x18);
    v207._1_3_ = (undefined3)v141;
    v210 = (char)(v52 >> 0x10);
    v209 = (undefined6)(CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0])) >> 8);
    v46 = v36[0];
    v60 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v28);
  }
  else {
    v67 = v141;
    if (v141) { // branch-flip
      __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v33,v7);
      if ((unsigned char)v33 != 0xff) { // branch-flip
        v139 = (char)((unsigned long)v33 >> 0x10);
        v138 = (char)((unsigned long)v33 >> 8);
        v140 = ((char *)&v33)[3];
        v30 = (unsigned char)v33;
        v141 = ((unsigned int *)&v33)[1];
        v52._0_3_ = (undefined3)((unsigned long)v180 >> 0x28);
        *(unsigned int *)&v36[1] = SUB84((unsigned long)v180 >> 8,0);
        v36[0] = (unsigned char)v180;
        v59 = (unsigned long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v30);
      }
      else {
        __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v30,v7,((unsigned int *)&v33)[1]);
        v9 = CONCAT12(v139,CONCAT11(v138,v30));
        v60 = CONCAT44(v141,CONCAT13(v140,v9));
        v59 = (unsigned long *)CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0]));
        if (v60 != -1) {
          v208 = (char)(v141 >> 0x18);
          v207 = (unsigned int)((unsigned long)v60 >> 0x18);
          v206 = (unsigned short)((undefined3)v9 >> 8);
          v28 = v30;
          v210 = (char)(v52 >> 0x10);
          v209 = (undefined6)((unsigned long)v59 >> 8);
          v46 = v36[0];
          v213 = (unsigned int)(CONCAT35((undefined3)v40,CONCAT41(v142,((unsigned char *)&v52)[3])) >> 0x20);
          v212 = (char)(v142 >> 0x10);
          v211 = (unsigned short)v142;
          v51 = ((unsigned char *)&v52)[3];
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v32,&v28);
          v98 = (long *)CONCAT71(v125,v32);
          v59 = (unsigned long *)CONCAT71(v126,v38);
          if (v98) {
            v61 = v127;
            v58 = CONCAT71(v128,v43);
            if (v67 != 1) { // branch-flip
              v34 &= 0xffffffffffffff00;
              __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v32,v7,&v34);
              v4 = v38;
              v20 = v125;
              v88 = v32;
              if (v38 != 2) {
                v166 = (unsigned short)((unsigned long)v127 >> 0x30);
                *(unsigned int *)&v41[1] = (unsigned int)((unsigned long)v127 >> 0x10);
                v41[0] = (unsigned char)((unsigned long)v127 >> 8);
                v165 = CONCAT13((char)v127,(undefined3)((undefined7)v126 >> 0x20));
                v45 = (unsigned int)v126;
                v172 = (unsigned short)((undefined7)v128 >> 0x28);
                v171 = (char)((undefined7)v128 >> 0x20);
                v170 = (char)((undefined7)v128 >> 0x18);
                v169 = (unsigned short)((undefined7)v128 >> 8);
                v168 = (char)v128;
                v167 = v43;
                if (3 <= v67) {
                  v82 = v67 - 2;
                  do {
                    v60 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(v7);
                    if (v60) goto label_106187c08;
                    v82 -= 1;
                  } while (v82);
                }
                v39 = (unsigned char *)CONCAT44(v165,v45);
                v193 = v166;
                *(unsigned int *)&v53[1] = *(unsigned int *)&v41[1];
                v53[0] = v41[0];
                v64 = CONCAT26(v172,CONCAT15(v171,CONCAT14(v170,CONCAT22(v169,CONCAT11(v168,v167)))));
                v196 = (undefined6)((unsigned long)v64 >> 0x10);
                v195 = v168;
                v194 = v167;
                v51 = v165 >> 0x18;
                v210 = (char)(v165 >> 0x10);
                v209 = SUB86(v39,0);
                v213 = (unsigned int)(CONCAT25(v166,CONCAT41(*(unsigned int *)&v41[1],v41[0])) >> 0x18);
                v212 = SUB41(*(unsigned int *)&v41[1],1);
                v211 = (unsigned short)CONCAT41(*(unsigned int *)&v41[1],v41[0]);
                v215 = (undefined7)((unsigned long)v64 >> 8);
                *(unsigned long *)&v18[8] = v58;
                *(unsigned long *)v18 = (unsigned long)v61;
                v125 = (undefined7)((unsigned long)*v86 >> 8);
                v32 = (unsigned char)*v86;
                v126 = (undefined7)((unsigned long)v86[1] >> 8);
                v38 = (unsigned char)v86[1];
                *(unsigned __int128 *)v10 = *(char (*)[16])&v86[2];
                v128 = SUB167(*(unsigned __int128 *)v10,9);
                v43 = SUB161(*(unsigned __int128 *)v10,8);
                v127 = SUB168(*(unsigned __int128 *)v10,0);
                v208 = (char)((undefined7)v20 >> 0x30);
                v207 = (unsigned int)((undefined7)v20 >> 0x10);
                v206 = (unsigned short)v20;
                v28 = v88;
                v46 = v4;
                v214 = v194;
                v29 = v98;
                v216 = v59;
                v59 = (unsigned long *)__RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1c_13RegisterEntryNtNtB1e_7storage16StorageAllocatorE6insertB1e_(&v30,&v31,&v32,&v28);
                if (v36[0] != 0xff)
                  v59 = (unsigned long *)(**(void **)(v37 + 0x20))(v147,v145,v146);
                v86 = &v86[7];
                if (v86 == v95) goto label_1061857cc;
                goto label_10618552c;
              }
              v33 = "deltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
              v180 = 0x3c;
              v208 = (char)((unsigned long)&v33 >> 0x38);
              v207 = (unsigned int)((unsigned long)&v33 >> 0x18);
              v206 = (unsigned short)((unsigned long)&v33 >> 8);
              v28 = (unsigned char)&v33;
              v210 = 0;
              v209 = 0x1062ff8;
              v46 = 0x4c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x10942fc12,&v28);
              v144 = (undefined3)((undefined7)v20 >> 0x20);
              v143 = (int)v20;
              v40 = CONCAT13(v88,(undefined3)v40);
              v208 = 0xff;
              v207 = 0xffffffff;
              v206 = 0xffff;
              v28 = 0xff;
              v60 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v30,&v28);
            }
            else {
              v60 = __RNCINvXs18_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointRegisterNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs6_0Bb_();
            }
label_106187c08:
            (*(void *)v98[4])(v58,v59,v61);
            goto label_106187c20;
          }
        }
      }
      v33 = "deltadb::history_checkpoint::HistoryCheckpointRegisterObjectdeltadb::git::GitHeaddeltadb::file_tree::CreateSymlinkDeltadeltadb::history::dag::HistoryDeltaSummarydeltadb::file_tree_state::FileTreeEntryOwner<deltadb::delta::DeltaId>deltadb::storage::backend::LegacyHistoryDeltadeltadb::history_checkpoint::HistoryCheckpointWorktreeSymlinkdeltadb::history::TimelineForkMetadatadeltadb::fragment_index::AliasKey<deltadb::delta::LocalDeltaId>deltadb::fragment_index::AliasKey<deltadb::delta::DeltaId>deltadb::history_checkpoint::HistoryCheckpointWorktreeFileRefContent";
      v180 = 0x3c;
      v208 = (char)((unsigned long)&v33 >> 0x38);
      v207 = (unsigned int)((unsigned long)&v33 >> 0x18);
      v206 = (unsigned short)((unsigned long)&v33 >> 8);
      v28 = (unsigned char)&v33;
      v210 = 0;
      v209 = 0x1062ff8;
      v46 = 0x4c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x10942fc4b,&v28);
      v144 = (undefined3)((unsigned long)v59 >> 0x28);
      v143 = (unsigned long)v59 >> 8;
      ((char *)&v40)[3] = SUB81(v59,0);
      v208 = 0xff;
      v207 = 0xffffffff;
      v206 = 0xffff;
      v28 = 0xff;
      v60 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v30,&v28);
    }
    else {
      v60 = __RNCINvXs9_NtCs2EvyNBZUBuT_17delta_collections13cow_btree_mapINtB8_16CowBTreeMapEntryuNtNtBa_5btree11BTreeNodeIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs3D23YHuNlAj_7deltadb();
    }
  }
label_106187c20:
  v125 = 0x1091c55;
  v32 = 0x83;
  v126 = 0;
  v38 = 0x3c;
  v208 = (char)((unsigned long)&v32 >> 0x38);
  v207 = (unsigned int)((unsigned long)&v32 >> 0x18);
  v206 = (unsigned short)((unsigned long)&v32 >> 8);
  v28 = (unsigned char)&v32;
  v210 = 0;
  v209 = 0x1062ff8;
  v46 = 0x4c;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x109434de3,&v28);
  v144 = (undefined3)((unsigned long)v60 >> 0x28);
  v143 = (unsigned long)v60 >> 8;
  ((char *)&v40)[3] = (char)v60;
  v208 = 0xff;
  v207 = 0xffffffff;
  v206 = 0xffff;
  v28 = 0xff;
  v58 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v30,&v28);
  v208 = (char)((unsigned long)&v49 >> 0x38);
  v207 = (unsigned int)((unsigned long)&v49 >> 0x18);
  v206 = (unsigned short)((unsigned long)&v49 >> 8);
  v28 = (unsigned char)&v49;
  v210 = 0;
  v209 = 0x1062ff8;
  v46 = 0x4c;
  v213 = (unsigned long)&v55 >> 0x20;
  v212 = (char)((unsigned long)&v55 >> 0x18);
  v211 = (unsigned short)((unsigned long)&v55 >> 8);
  v51 = (unsigned char)&v55;
  v215 = 0x105ecca;
  v214 = 0x30;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x10942db1f,&v28);
  v144 = (undefined3)((unsigned long)v58 >> 0x28);
  v143 = (unsigned long)v58 >> 8;
  ((char *)&v40)[3] = (char)v58;
  goto label_106187cb0;
label_106185c54:
  v28 = 0;
label_106185c60:
  v58 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
  v10[8] = v36[0];
  *(unsigned long *)v10 = v58;
  *(unsigned int *)&v10[9] = *(unsigned int *)&v36[1];
  v52._0_3_ = (undefined3)v66;
  memcpy(&v10[0xd],&(undefined3)v52,3);
  ((unsigned char *)&v52)[3] = (unsigned char)(v66 >> 0x18);
  v213 = SUB164(*(unsigned __int128 *)v10,0xc);
  v212 = (char)(*(unsigned int *)&v36[1] >> 0x10);
  v211 = (unsigned short)*(unsigned int *)&v36[1];
  v210 = (char)(v141 >> 0x18);
  v209 = (undefined6)((unsigned long)v58 >> 8);
  v29 = (long *)CONCAT35(v144,(undefined5)(CONCAT44(v143,v40) >> 0x18));
  v215 = CONCAT34((undefined3)v40,v142);
  v214 = ((unsigned char *)&v52)[3];
  v208 = 0;
  v207 = 0;
  v206 = 0;
  v46 = v30;
  v51 = v36[0];
  v216 = &v35;
  v58 = __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_5EntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB17_9MapValuesNtNtB19_7storage16StorageAllocatorEB2R_E14or_insert_withNvMsk_B6_B1J_3newEB19_(&v28);
  (**(void **)v86[0xc])(&v37,&v86[0xf],v86[0xd],v86[0xe]);
  v64 = *v86;
  v105 = v86[1];
  v141 = (unsigned long)v64 >> 0x20;
  v140 = (char)((unsigned long)v64 >> 0x18);
  v139 = (char)((unsigned long)v64 >> 0x10);
  v138 = (char)((unsigned long)v64 >> 8);
  v30 = v64;
  v52._0_3_ = (undefined3)((unsigned long)v105 >> 0x28);
  *(unsigned int *)&v36[1] = SUB84((unsigned long)v105 >> 8,0);
  v36[0] = (unsigned char)v105;
  *(unsigned __int128 *)v10 = *(char (*)[16])&v86[2];
  v144 = SUB163(*(unsigned __int128 *)v10,0xd);
  v143 = SUB164(*(unsigned __int128 *)v10,9);
  v40 = SUB164(*(unsigned __int128 *)v10,5);
  v142 = SUB164(*(unsigned __int128 *)v10,1);
  ((char *)&v52)[3] = SUB161(*(unsigned __int128 *)v10,0);
  (**(void **)v86[8])(&v28,&v86[0xb],v86[9],v86[10]);
  v77 = (unsigned int *)CONCAT17(v210,CONCAT61(v209,v46));
  v82 = CONCAT13(v212,CONCAT21(v211,v51));
  v67 = v213 ^ ((unsigned int)(v82 * 0x27220a95) >> 0x1b | v82 * -0x1bbead60);
  v97 = (unsigned int *)CONCAT44(v213,v82);
  v17 = v77;
  v94 = v97;
  while (v71 = v67 * 0x27220a95, (unsigned int *)0x4 <= v94) {
    v72 = &v17[1];
    v67 = *v17 ^ (v71 >> 0x1b | v67 * -0x1bbead60);
    v94 = &v94[-1];
    v17 = v72;
  }
  v72 = v94;
  while (v99 = (unsigned char *)(unsigned long)v71, v72) {
    v72 = (unsigned int *)((long)v17 + 1);
    v71 = ((unsigned int)*(unsigned char *)v17 ^ (v71 >> 0x1b | v71 << 5)) * 0x27220a95;
    v94 = (unsigned int *)((long)v94 + -1);
    v17 = v72;
    v72 = v94;
  }
  v115 = v58;
  v98 = (long *)__RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v58);
  v67 = 0;
  v57 = *v98;
  while (!v57) {
    v2 = 1 << (unsigned long)(v71 >> (unsigned long)(v67 & 0x1f) & 0x1f);
    v66 = *(unsigned int *)&v98[0x22];
    v115 = v58;
    if (!(v66 & v2)) goto label_106185ebc;
    v57 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!v57) goto label_106188054;
    v66 &= v2 - 1;
    v101 = POPCOUNT((char)(v66 >> 8));
    v102 = POPCOUNT((char)(v66 >> 0x10));
    v103 = POPCOUNT((char)(v66 >> 0x18));
    v5 = CONCAT41(CONCAT13(v103,CONCAT12(v102,CONCAT11(v101,POPCOUNT((char)v66)))) >> 8,POPCOUNT((char)v66) + v101 + v102 + v103);
    v57 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v57,&v98[(unsigned long)v5 + 2]);
    if (v57) goto label_106187a3c;
    v57 = v98[(unsigned long)v5 + 2];
    v76 = *(unsigned long *)(v57 + 0x10);
    if (0x7fffffffffffffff <= v76) goto label_106187890;
    *(unsigned long *)(v57 + 0x10) = v76 + 1;
    v98 = *(long **)(v57 + 0x28);
    if (!v98) goto label_10618789c;
    *(unsigned long *)(v57 + 0x10) = v76;
    v67 += 5;
    v57 = *v98;
  }
  if (v57 != 1) { // branch-flip
    if (v98[3]) {
      v57 = v98[3] * 0x70;
      v59 = (unsigned long *)(v98[2] + 0x10);
      do {
        if (((unsigned int *)*v59 == v97) && (v96 = (void *)v59[-1], !memcmp(v96,v77,(unsigned long)v97))) goto label_106185e70;
        v59 = &v59[0xe];
        v57 -= 0x70;
      } while (v57);
    }
  }
  else {
    v76 = v98[0x39];
    if (5 <= v76) { // branch-flip
      v61 = (long *)v98[1];
      v76 = v98[2];
    }
    else {
      v61 = &v98[1];
    }
    if (v76) {
      v57 = v76 * 0x70;
      v61 = &v61[2];
      do {
        if (((unsigned int *)*v61 == v97) && (v96 = (void *)v61[-1], !memcmp(v96,v77,(unsigned long)v97))) goto label_106185e70;
        v61 = &v61[0xe];
        v57 -= 0x70;
      } while (v57);
    }
  }
label_106185ebc:
  v127 = (long *)CONCAT17(v208,CONCAT43(v207,CONCAT21(v206,v28)));
  *(unsigned short *)&v13[1] = v211;
  v13[0] = v51;
  v13[3] = v212;
  *(unsigned int *)&v13[4] = v213;
  v13[8] = v214;
  memcpy(&v13[9],&v215,7);
  v128 = (undefined7)(CONCAT17(v210,CONCAT61(v209,v46)) >> 8);
  v43 = v46;
  v125 = 0;
  v32 = 1;
  v126 = (undefined7)((unsigned long)v115 >> 8);
  v38 = v115;
  *(unsigned long *)&v14[8] = 0;
  *(unsigned long *)v14 = *(unsigned long *)&v19[8];
  *(unsigned __int128 *)v19 = *(unsigned __int128 *)v14 << 0x40;
  *(unsigned __int128 *)v18 = ZEXT816(0);
  v216 = NULL;
  v29 = NULL;
  v215 = 0;
  v214 = 0;
  v213 = 0;
  v212 = 0;
  v206 = 0;
  v28 = 0;
  v210 = 0;
  v209 = 0;
  v46 = 0;
  v208 = 0;
  v207 = 0;
  v51 = v28;
  v211 = v206;
  v86 = (unsigned long *)__RNvMss_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_11VacantEntryNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB1P_7storage16StorageAllocatorE6insertB1P_(&v38,&v28);
  goto label_106185ef8;
label_106187a3c:
  v165 = (unsigned long)v57 >> 0x20;
  v45 = v57;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v45,0x10994d4c0,0x10994d320);
  __RNvMsi_NtCs3D23YHuNlAj_7deltadb18history_checkpointINtNtB7_7history15HistorySnapshotNtNtB7_7storage16StorageAllocatorNtB5_22CheckpointWorktreeFileNtB5_23CheckpointScratchBufferE19to_durable_snapshot(a0,&v28); // return-dupe
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtNtBG_18history_checkpoint22CheckpointWorktreeFileNtB20_23CheckpointScratchBufferEEBG_(&v28);
  return;
label_106185e70:
  v64 = CONCAT44(v213,CONCAT13(v212,CONCAT21(v211,v51)));
  v13[8] = v214;
  *(unsigned long *)v13 = v64;
  memcpy(&v13[9],&v215,7);
  v98 = (long *)CONCAT17(v208,CONCAT43(v207,CONCAT21(v206,v28)));
  v12[8] = v46;
  *(unsigned long *)v12 = (unsigned long)v98;
  memcpy(&v12[9],&v209,6);
  v12[0xf] = v210;
  v128 = SUB167(*(unsigned __int128 *)v12,9);
  v43 = v46;
  v58 = CONCAT71(v128,v46);
  v105 = *(unsigned long *)&v13[8];
  v127 = v98;
  v86 = (unsigned long *)__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB1P_7storage16StorageAllocatorE7get_mutB1b_EB1P_(v115,v58,v64);
  if (!v86) goto label_106188028;
  (*(void *)v98[4])(v105,v58,v64);
label_106185ef8:
  v76 = v86[8];
  v73 = (unsigned long *)*v86;
  if (v76 <= 1)
    v73 = v86;
  v57 = 8;
  v69 = &v86[1];
  if (v76 <= 1) {
    v57 = 0x40;
    v76 = 1;
    v69 = &v86[8];
  }
  v78 = *(unsigned long *)((long)v86 + v57);
  v59 = v86;
  if (v78 == v76) {
    v59 = (unsigned long *)__RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E21reserve_one_uncheckedBM_(v86);
    v73 = (unsigned long *)*v86;
    v78 = v86[1];
    v69 = &v86[1];
  }
  v73 = &v73[v78 * 8];
  *v73 = CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
  v73[1] = CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0]));
  v73[2] = CONCAT35((undefined3)v40,CONCAT41(v142,((char *)&v52)[3]));
  v73[3] = CONCAT35(v144,CONCAT41(v143,((char *)&v40)[3]));
  v73[4] = v37;
  v73[5] = (unsigned long)v145;
  v73[6] = v146;
  v73[7] = v147;
  *v69 = *v69 + 1;
  v86 = v1;
  if (v1 == &v95[v56 * 0x10]) goto label_106185f8c;
  goto label_1061858a0;
label_1061860bc:
  __RNvMsw_NtCs3D23YHuNlAj_7deltadb3gitNtB5_7BlobOid12digest_bytes(&v28,*v69,v87[5]);
  if ((CONCAT17(v208,CONCAT43(v207,CONCAT21(v206,v28))) != CONCAT44(v165,v45) || CONCAT17(v210,CONCAT61(v209,v46)) != CONCAT17(v167,CONCAT25(v166,CONCAT41(*(unsigned int *)&v41[1],v41[0])))) || CONCAT13(v212,CONCAT21(v211,v51)) != CONCAT13(v170,CONCAT21(v169,v168))) {
    v208 = (char)((unsigned long)&v33 >> 0x38);
    v207 = (unsigned int)((unsigned long)&v33 >> 0x18);
    v206 = (unsigned short)((unsigned long)&v33 >> 8);
    v28 = (unsigned char)&v33;
    v97 = &v45;
    goto label_106187d70;
  }
  v34 = *v69;
  v183 = v87[5];
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v30,&v34);
  if (v30 == 0xff) {
    v67 = v141;
    if (!v141) {
      v57 = __RNCINvXs1J_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_26HistoryCheckpointMapObjectNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
      goto label_106187f78;
    }
    v39 = (unsigned char *)((unsigned long)v39 & 0xffffffffffffff00);
    __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint31HistoryCheckpointMapObjectEntryENtB6_9Versioned16decode_versionedRShEB15_(&v32,&v34,&v39);
    v20 = v126;
    v88 = v38;
    v60 = CONCAT71(v125,v32);
    v61 = (long *)CONCAT71(v126,v38);
    if (v60 == -1) {
      v186 = 1;
      v55 = 0x91c4ea0;
      v188 = 0;
      v187 = 0x37;
      v208 = (char)((unsigned long)&v55 >> 0x38);
      v207 = (unsigned int)((unsigned long)&v55 >> 0x18);
      v206 = (unsigned short)((unsigned long)&v55 >> 8);
      v28 = (unsigned char)&v55;
      v210 = 0;
      v209 = 0x1062ff8;
      v46 = 0x4c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x10942e9d9,&v28);
      v144 = (undefined3)((undefined7)v20 >> 0x20);
      v143 = (int)v20;
      v40 = CONCAT13(v88,(undefined3)v40);
      v208 = 0xff;
      v207 = 0xffffffff;
      v206 = 0xffff;
      v28 = 0xff;
      v57 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v30,&v28);
      goto label_106187f78;
    }
    v89 = v127;
    v113 = &v95[7];
    while (v67 = v67 - 1, v67) {
      v57 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&v34);
      if (v57) goto label_106187974;
    }
    v265 = NULL;
    v208 = 0;
    v207 = 0;
    v206 = 0;
    v28 = 1;
    v39 = (unsigned char *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtB7_7history9MapValuesNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&v28);
    v57 = (long)v89 * 0xc;
    v90 = v61;
    if (!v89) {
label_10618663c:
      v76 = (long)&v61[v57] - (long)v90;
      if (v76) {
        v76 /= 0x60;
        v90 = &v90[6];
        do {
          (**(void **)(v90[-2] + 0x20))(v90[1],v90[-1],*v90);
          (**(void **)(v90[2] + 0x20))(v90[5],v90[3],v90[4]);
          v90 = &v90[0xc];
          v76 -= 1;
        } while (v76);
      }
label_106186688:
      if (v60)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v60 * 0x60,8);
      v58 = *v95;
      v64 = v95[1];
      v208 = (char)((unsigned long)v58 >> 0x38);
      v207 = (unsigned int)((unsigned long)v58 >> 0x18);
      v206 = (unsigned short)((unsigned long)v58 >> 8);
      v28 = (unsigned char)v58;
      v210 = (char)((unsigned long)v64 >> 0x38);
      v209 = (undefined6)((unsigned long)v64 >> 8);
      v46 = v64;
      *(unsigned __int128 *)v10 = *(char (*)[16])&v95[2];
      v215 = SUB167(*(unsigned __int128 *)v10,9);
      v214 = SUB161(*(unsigned __int128 *)v10,8);
      v213 = SUB164(*(unsigned __int128 *)v10,4);
      v212 = SUB161(*(unsigned __int128 *)v10,3);
      v211 = SUB162(*(unsigned __int128 *)v10,1);
      v51 = SUB161(*(unsigned __int128 *)v10,0);
      v57 = __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBT_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1c_9MapValuesNtNtB1e_7storage16StorageAllocatorEB2I_E6insertB1e_(&v35,&v28,v39);
      v141 = (unsigned long)v57 >> 0x20;
      v140 = (char)((unsigned long)v57 >> 0x18);
      v139 = (char)((unsigned long)v57 >> 0x10);
      v138 = (char)((unsigned long)v57 >> 8);
      v30 = v57;
      v59 = NULL;
      if (v57) {
        v59 = (unsigned long *)__RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtB7_7history9MapValuesNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB7_(&v30);
        v98 = (long *)CONCAT44(v141,CONCAT13(v140,CONCAT12(v139,CONCAT11(v138,v30))));
        v57 = *v98;
        *v98 = v57 + -1;
        LORelease();
        if (v57 == 1) {
          DataMemoryBarrier(2,1);
          v59 = (unsigned long *)__RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v30);
        }
      }
      v95 = v113;
      if (v113 == &v86[v56 * 7]) goto label_106186708;
      goto label_106185fe8;
    }
    v98 = v61;
label_1061861b4:
    v90 = &v98[0xc];
    v101 = *(char *)&v98[1];
    if (v101 == '\x02') goto label_10618663c;
    v85 = *v98;
    *(unsigned __int128 *)v10 = *(char (*)[16])&v98[10];
    v125 = (undefined7)((unsigned long)v98[8] >> 8);
    v32 = v98[8];
    v126 = (undefined7)((unsigned long)v98[9] >> 8);
    v38 = v98[9];
    v128 = SUB167(*(unsigned __int128 *)v10,9);
    v43 = SUB161(*(unsigned __int128 *)v10,8);
    v127 = SUB168(*(unsigned __int128 *)v10,0);
    *(unsigned __int128 *)v10 = *(char (*)[16])((long)v98 + 9);
    v166 = SUB162(*(unsigned __int128 *)v10,0xd);
    *(unsigned int *)&v41[1] = SUB164(*(unsigned __int128 *)v10,9);
    v41[0] = SUB161(*(unsigned __int128 *)v10,8);
    v165 = SUB164(*(unsigned __int128 *)v10,4);
    v45 = SUB164(*(unsigned __int128 *)v10,0);
    v97 = (unsigned int *)v98[5];
    v76 = v98[6];
    v100 = (long *)(unsigned long)(((unsigned int)(v76 >> 0x20) ^ ((unsigned int)((int)v76 * 0x27220a95) >> 0x1b | (int)v76 * -0x1bbead60)) * 0x27220a95);
    v79 = v98[3];
    v172 = (unsigned short)((unsigned long)v79 >> 0x30);
    v171 = (char)((unsigned long)v79 >> 0x28);
    v170 = (char)((unsigned long)v79 >> 0x20);
    v169 = (unsigned short)((unsigned long)v79 >> 0x10);
    v168 = (char)((unsigned long)v79 >> 8);
    v167 = v79;
    v94 = v97;
    v78 = v76;
    v89 = v100;
    while (4 <= v78) {
      v77 = &v94[1];
      v89 = (long *)(unsigned long)((*v94 ^ ((unsigned int)v89 >> 0x1b | (unsigned int)v89 << 5)) * 0x27220a95);
      v78 -= 4;
      v94 = v77;
    }
    v84 = v78;
    while (v67 = (unsigned int)v89, v84) {
      v77 = (unsigned int *)((long)v94 + 1);
      v89 = (long *)(unsigned long)(((unsigned int)*(unsigned char *)v94 ^ (v67 >> 0x1b | v67 << 5)) * 0x27220a95);
      v78 -= 1;
      v94 = v77;
      v84 = v78;
    }
    v79 = v98[4];
    v98 = (long *)v98[7];
    v99 = (unsigned char *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!*(long *)v99) goto label_106188054;
    v62 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*(long *)v99,&v39);
    v9 = v144;
    v82 = v143;
    v2 = v40;
    v66 = v142;
    v71 = v52;
    if (v62) {
label_10618794c:
      v208 = (char)((unsigned long)v62 >> 0x38);
      v207 = (unsigned int)((unsigned long)v62 >> 0x18);
      v206 = (unsigned short)((unsigned long)v62 >> 8);
      v28 = v62;
      v57 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,&v28,0x10994d4c0,0x10994d320);
label_106187974:
      if (v89) {
        v98 = &v61[6];
        do {
          (**(void **)(v98[-2] + 0x20))(v98[1],v98[-1],*v98);
          (**(void **)(v98[2] + 0x20))(v98[5],v98[3],v98[4]);
          v98 = &v98[0xc];
          v89 = (long *)((long)v89 - 1);
        } while (v89);
      }
      if (v60)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v60 * 0x60,8);
      goto label_106187f78;
    }
    v78 = *(unsigned long *)&v39[0x10];
    if (0x7fffffffffffffff <= v78) { // branch-flip
label_106187890:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
    }
    else {
      *(unsigned long *)&v39[0x10] = v78 + 1;
      v68 = *(long **)&v39[0x28];
      if (v68) {
        v92 = 0;
        *(unsigned long *)&v39[0x10] = v78;
        v62 = *v68;
        ((char *)&v52)[3] = (char)v79;
        v21 = ((char *)&v52)[3];
        v40._0_3_ = (undefined3)((unsigned long)v79 >> 0x28);
        v23 = (undefined3)v40;
        v142 = (unsigned long)v79 >> 8;
        v22 = v142;
        ((char *)&v40)[3] = SUB81(v97,0);
        v24 = ((char *)&v40)[3];
        v144 = (undefined3)((unsigned long)v97 >> 0x28);
        v26 = v144;
        v143 = (unsigned long)v97 >> 8;
        v25 = v143;
        v52 = v71;
        v142 = v66;
        v40 = v2;
        v143 = v82;
        v144 = v9;
        while (!v62) {
          v71 = 1 << (unsigned long)(v67 >> (unsigned long)(v92 & 0x1f) & 0x1f);
          if (!(*(unsigned int *)&v68[0x22] & v71)) goto label_1061864f4;
          if (!*(long *)v99) goto label_106188054;
          v71 = *(unsigned int *)&v68[0x22] & v71 - 1;
          v102 = POPCOUNT((char)(v71 >> 8));
          v103 = POPCOUNT((char)(v71 >> 0x10));
          v104 = POPCOUNT((char)(v71 >> 0x18));
          v5 = CONCAT41(CONCAT13(v104,CONCAT12(v103,CONCAT11(v102,POPCOUNT((char)v71)))) >> 8,POPCOUNT((char)v71) + v102 + v103 + v104);
          v62 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(*(long *)v99,&v68[(unsigned long)v5 + 2]);
          if (v62) goto label_10618794c;
          v62 = v68[(unsigned long)v5 + 2];
          v78 = *(unsigned long *)(v62 + 0x10);
          if (0x7fffffffffffffff <= v78) goto label_106187890;
          *(unsigned long *)(v62 + 0x10) = v78 + 1;
          v68 = *(long **)(v62 + 0x28);
          if (!v68) goto label_10618789c;
          *(unsigned long *)(v62 + 0x10) = v78;
          v92 += 5;
          v62 = *v68;
        }
        if (v62 != 1) { // branch-flip
          if (v68[3]) {
            v62 = v68[3] * 0x70;
            v69 = (unsigned long *)(v68[2] + 0x10);
            do {
              if ((*v69 == v76) && (v96 = (void *)v69[-1], !memcmp(v96,v97,v76))) goto label_1061863d0;
              v69 = &v69[0xe];
              v62 -= 0x70;
            } while (v62);
          }
        }
        else {
          v78 = v68[0x39];
          if (5 <= v78) { // branch-flip
            v89 = (long *)v68[1];
            v78 = v68[2];
          }
          else {
            v89 = &v68[1];
          }
          if (v78) {
            v62 = v78 * 0x70;
            v69 = (unsigned long *)&v89[2];
            do {
              if ((*v69 == v76) && (v96 = (void *)v69[-1], !memcmp(v96,v97,v76))) goto label_1061863d0;
              v69 = &v69[0xe];
              v62 -= 0x70;
            } while (v62);
          }
        }
label_1061864f4:
        v40 = CONCAT13(v24,v23);
        v52._0_3_ = (undefined3)((unsigned long)&v39 >> 0x28);
        v52 = CONCAT13(v21,(undefined3)v52);
        *(unsigned int *)&v36[1] = SUB84((unsigned long)&v39 >> 8,0);
        v36[0] = (unsigned char)&v39;
        v141 = 0;
        v140 = 0;
        v139 = 0;
        v138 = 0;
        v30 = 1;
        *(unsigned long *)&v15[8] = 0;
        *(unsigned long *)v15 = *(unsigned long *)&v19[8];
        *(unsigned __int128 *)v19 = *(unsigned __int128 *)v15 << 0x40;
        *(unsigned __int128 *)v18 = ZEXT816(0);
        v216 = NULL;
        v29 = NULL;
        v215 = 0;
        v214 = 0;
        v213 = 0;
        v212 = 0;
        v206 = 0;
        v28 = 0;
        v210 = 0;
        v209 = 0;
        v46 = 0;
        v208 = 0;
        v207 = 0;
        v142 = v22;
        v143 = v25;
        v144 = v26;
        v37 = v76;
        v145 = v98;
        v51 = v28;
        v211 = v206;
        v100 = (long *)__RNvMss_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_11VacantEntryNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB1P_7storage16StorageAllocatorE6insertB1P_(v36,&v28);
        goto label_10618653c;
      }
    }
label_10618789c:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10994d338);
label_1061878a8:
    v58 = 0;
label_1061878ac:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v58,v98);
label_1061878b8:
    if (2 <= CONCAT44(v122,v121))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v116,CONCAT44(v122,v121) << 5,8);
    v116 = (long *)*a2;
    v117 = (unsigned long *)a2[1];
    v118 = *(unsigned long *)*(char (*)[12])&a2[2];
    v120 = (unsigned int)(a2[3] >> 0x20);
    v119 = (unsigned int)a2[3];
    v76 = a2[4];
    v122 = (unsigned int)(v76 >> 0x20);
    v121 = (unsigned int)v76;
    v123 = ((unsigned int *)a1)[0x2a];
    *(unsigned int *)&v18[0xc] = v120;
    v18._0_12_ = *(char (*)[12])&a2[2];
    *(unsigned int *)&v19[8] = v123;
    *(unsigned long *)v19 = v76;
    *(unsigned int *)&v19[0xc] = v124;
    v57 = v31;
    if (v42) {
      v213 = (unsigned long)v35 >> 0x20;
      v212 = (char)((unsigned long)v35 >> 0x18);
      v211 = (unsigned short)((unsigned long)v35 >> 8);
      v51 = v35;
      v215 = (undefined7)((unsigned long)v54 >> 8);
      v214 = (unsigned char)v54;
      v208 = (char)((unsigned long)v42 >> 0x38);
      v207 = (unsigned int)((unsigned long)v42 >> 0x18);
      v206 = (unsigned short)((unsigned long)v42 >> 8);
      v28 = v42;
      v210 = (char)((unsigned long)v31 >> 0x38);
      v209 = (undefined6)((unsigned long)v31 >> 8);
      v46 = v31;
      v29 = v116;
      v216 = v117;
      v56 = __RNvMsi_NtCs3D23YHuNlAj_7deltadb18history_checkpointINtNtB7_7history15HistorySnapshotNtNtB7_7storage16StorageAllocatorNtB5_22CheckpointWorktreeFileNtB5_23CheckpointScratchBufferE26install_checkpoint_objects(&v28,a3);
      if (v56) { // branch-flip
        *a0 = 0;
        a0[1] = v56;
      }
      else {
        __RNvMsi_NtCs3D23YHuNlAj_7deltadb18history_checkpointINtNtB7_7history15HistorySnapshotNtNtB7_7storage16StorageAllocatorNtB5_22CheckpointWorktreeFileNtB5_23CheckpointScratchBufferE19to_durable_snapshot(a0,&v28);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtNtBG_18history_checkpoint22CheckpointWorktreeFileNtB20_23CheckpointScratchBufferEEBG_(&v28);
      return;
    }
    goto label_106187ce8;
  }
  *v110 = *(unsigned short *)((unsigned long)&v30 | 1);
  *(char *)&v110[1] = *(char *)&((unsigned short *)((unsigned long)&v30 | 1))[1];
  v28 = v30;
  v208 = (char)(v141 >> 0x18);
  v207._1_3_ = (undefined3)v141;
  v210 = (char)(v52 >> 0x10);
  v209 = (undefined6)(CONCAT35((undefined3)v52,CONCAT41(*(unsigned int *)&v36[1],v36[0])) >> 8);
  v46 = v36[0];
  v57 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v28);
label_106187f78:
  v125 = 0x1091c4e;
  v32 = 0xa0;
  v126 = 0;
  v38 = 0x37;
  v208 = (char)((unsigned long)&v32 >> 0x38);
  v207 = (unsigned int)((unsigned long)&v32 >> 0x18);
  v206 = (unsigned short)((unsigned long)&v32 >> 8);
  v28 = (unsigned char)&v32;
  v210 = 0;
  v209 = 0x1062ff8;
  v46 = 0x4c;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x109434de3,&v28);
  v144 = (undefined3)((unsigned long)v57 >> 0x28);
  v143 = (unsigned long)v57 >> 8;
  ((char *)&v40)[3] = (char)v57;
  v208 = 0xff;
  v207 = 0xffffffff;
  v206 = 0xffff;
  v28 = 0xff;
  v58 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v30,&v28);
  v208 = (char)((unsigned long)&v33 >> 0x38);
  v207 = (unsigned int)((unsigned long)&v33 >> 0x18);
  v206 = (unsigned short)((unsigned long)&v33 >> 8);
  v28 = (unsigned char)&v33;
  v210 = 0;
  v209 = 0x1062ff8;
  v46 = 0x4c;
  v213 = (unsigned long)&v45 >> 0x20;
  v212 = (char)((unsigned long)&v45 >> 0x18);
  v211 = (unsigned short)((unsigned long)&v45 >> 8);
  v51 = (unsigned char)&v45;
  v215 = 0x105ecca;
  v214 = 0x30;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x10942db1f,&v28);
  v144 = (undefined3)((unsigned long)v58 >> 0x28);
  v143 = (unsigned long)v58 >> 8;
  ((char *)&v40)[3] = (char)v58;
label_106187cb0:
  v208 = 0xff;
  v207 = 0xffffffff;
  v206 = 0xffff;
  v28 = 0xff;
  v57 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v30,&v28);
  goto label_106187cc0;
label_1061863d0:
  v40 = CONCAT13(v24,v23);
  v52._0_3_ = (undefined3)((unsigned long)&v39 >> 0x28);
  v52 = CONCAT13(v21,(undefined3)v52);
  *(unsigned int *)&v36[1] = SUB84((unsigned long)&v39 >> 8,0);
  v36[0] = (unsigned char)&v39;
  v141 = 0;
  v140 = 0;
  v139 = 0;
  v138 = 0;
  v30 = 0;
  v94 = v97;
  v78 = v76;
  while (v67 = (unsigned int)v100, 4 <= v78) {
    v77 = &v94[1];
    v100 = (long *)(unsigned long)((*v94 ^ (v67 >> 0x1b | v67 << 5)) * 0x27220a95);
    v78 -= 4;
    v94 = v77;
  }
  v84 = v78;
  while (v84) {
    v77 = (unsigned int *)((long)v94 + 1);
    v67 = ((unsigned int)*(unsigned char *)v94 ^ ((unsigned int)v100 >> 0x1b | (unsigned int)v100 << 5)) * 0x27220a95;
    v100 = (long *)(unsigned long)v67;
    v78 -= 1;
    v94 = v77;
    v84 = v78;
  }
  v142 = v22;
  v143 = v25;
  v144 = v26;
  v37 = v76;
  v145 = v98;
  v89 = (long *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtB7_7history9MapValuesNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(&v39);
  v71 = 0;
  v62 = *v89;
  while (!v62) {
    v66 = 1 << (unsigned long)(v67 >> (unsigned long)(v71 & 0x1f) & 0x1f);
    if (!(*(unsigned int *)&v89[0x22] & v66)) goto label_106188028;
    v66 = *(unsigned int *)&v89[0x22] & v66 - 1;
    v102 = POPCOUNT((char)(v66 >> 8));
    v103 = POPCOUNT((char)(v66 >> 0x10));
    v104 = POPCOUNT((char)(v66 >> 0x18));
    v89 = (long *)__RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtB7_7history9MapValuesNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutB7_(&v89[(unsigned long)CONCAT41(CONCAT13(v104,CONCAT12(v103,CONCAT11(v102,POPCOUNT((char)v66)))) >> 8,POPCOUNT((char)v66) + v102 + v103 + v104) + 2]);
    v71 += 5;
    v62 = *v89;
  }
  if (v62 != 1) { // branch-flip
    if (!v89[3]) goto label_106188028;
    v100 = (long *)v89[2];
    v62 = v89[3] * 0x70;
    while ((v100[2] != v76 || (v96 = (void *)v100[1], memcmp(v96,v97,v76)))) {
      v100 = &v100[0xe];
      v62 -= 0x70;
      if (!v62) goto label_106188028;
    }
  }
  else {
    v100 = (long *)v89[1];
    if ((unsigned long)v89[0x39] <= 4)
      v100 = &v89[1];
    v62 = 0x10;
    if ((unsigned long)v89[0x39] <= 4)
      v62 = 0x1c8;
    if (!*(long *)((long)v89 + v62)) goto label_106188028;
    v62 = *(long *)((long)v89 + v62) * 0x70;
    while ((v100[2] != v76 || (v96 = (void *)v100[1], memcmp(v96,v97,v76)))) {
      v100 = &v100[0xe];
      v62 -= 0x70;
      if (!v62) goto label_106188028;
    }
  }
  v100 = &v100[4];
  (**(void **)(v79 + 0x20))(v98,v97,v76);
label_10618653c:
  v76 = v100[8];
  v98 = (long *)*v100;
  if (v76 <= 1)
    v98 = v100;
  v79 = 8;
  v69 = (unsigned long *)&v100[1];
  if (v76 <= 1) {
    v79 = 0x40;
    v76 = 1;
    v69 = (unsigned long *)&v100[8];
  }
  v78 = *(unsigned long *)((long)v100 + v79);
  if (v78 == v76) {
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E21reserve_one_uncheckedBM_(v100);
    v98 = (long *)*v100;
    v78 = v100[1];
    v69 = (unsigned long *)&v100[1];
  }
  v98 = &v98[v78 * 8];
  *v98 = v85;
  *(char *)&v98[1] = v101;
  v98[3] = CONCAT26(v172,CONCAT15(v171,CONCAT14(v170,CONCAT22(v169,CONCAT11(v168,v167)))));
  *(unsigned long *)((long)v98 + 9) = CONCAT44(v165,v45);
  *(unsigned long *)((long)v98 + 0x11) = CONCAT17(v167,CONCAT25(v166,CONCAT41(*(unsigned int *)&v41[1],v41[0])));
  memcpy(&v6[1],&v125,7);
  v6[0] = v32;
  v6[8] = v38;
  memcpy(&v6[9],&v126,7);
  *(char (*)[16])&v98[4] = *(unsigned __int128 *)v6;
  v98[6] = (long)v127;
  v98[7] = CONCAT71(v128,v43);
  *v69 = *v69 + 1;
  v98 = v90;
  if (v90 == &v61[v57]) goto label_106186688;
  goto label_1061861b4;
label_106186b9c:
  memcpy(&v28,(void *)((long)v98 + -0x349),0x340);
  memcpy((void *)((long)v98 + -0x349),&v30,0x340);
  v59 = memcpy(&v32,&v28,0x340);
  if (v32) { // branch-flip
    if (v32 != 1) { // branch-flip
      if (v32 != 0xff)
        v59 = (unsigned long *)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v43);
    }
    else {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v38);
      v59 = (unsigned long *)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(v44);
    }
  }
  else {
    v59 = (unsigned long *)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v43);
  }
label_10618676c:
  if (v56 == v57) goto label_106186d20;
  goto label_106186778;
label_106187648:
  memcpy(&v28,(void *)((long)v74 + -0x1f1),0x1e8);
  memcpy((void *)((long)v74 + -0x1f1),&v30,0x1e8);
  v59 = memcpy(&v32,&v28,0x1e8);
  goto label_1061877b4;
label_106187778:
  memcpy(&v28,(void *)((long)v100 + -0x1f1),0x1e8);
  memcpy((void *)((long)v100 + -0x1f1),&v30,0x1e8);
  v59 = memcpy(&v32,&v28,0x1e8);
label_1061877b4:
  if (CONCAT71(v125,v32) != 2)
    v59 = (unsigned long *)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history16WorktreeSnapshotNtNtBG_7storage16StorageAllocatorNtNtBG_18history_checkpoint22CheckpointWorktreeFileEEBG_(&v32);
label_106187840:
  if (v61 == v90) goto label_1061878b8;
  goto label_106186d98;
label_106188054:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994f468);
label_10618806c:
  v208 = (char)((unsigned long)v99 >> 0x38);
  v207 = (unsigned int)((unsigned long)v99 >> 0x18);
  v206 = (unsigned short)((unsigned long)v99 >> 8);
  v28 = (unsigned char)v99;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable codecheckpoint scratch buffer text length overflowedseal range could not be resolvedseal range is not on UTF-8 boundariescheckpoint text length overflowedinternal nodes are nonemptynon-root leaves are nonemptyscratch buffer checkpoint text is not valid UTF-8internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x2b,&v28,0x109947840,0x109947a38);
label_106188094:
  v208 = (char)((unsigned long)v97 >> 0x38);
  v207 = (unsigned int)((unsigned long)v97 >> 0x18);
  v206 = (unsigned short)((unsigned long)v97 >> 8);
  v28 = (unsigned char)v97;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable codecheckpoint scratch buffer text length overflowedseal range could not be resolvedseal range is not on UTF-8 boundariescheckpoint text length overflowedinternal nodes are nonemptynon-root leaves are nonemptyscratch buffer checkpoint text is not valid UTF-8internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x2b,&v28,0x1099477e0,0x109947a38);
  v70 = v99;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v97);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
label_106188028:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109947b58);
label_106188034:
  v125 = (undefined7)((unsigned long)v99 >> 8);
  v32 = (unsigned char)v99;
  v208 = (char)((unsigned long)&v55 >> 0x38);
  v207 = (unsigned int)((unsigned long)&v55 >> 0x18);
  v206 = (unsigned short)((unsigned long)&v55 >> 8);
  v28 = (unsigned char)&v55;
  v75 = (unsigned char **)&v32;
label_106187d38:
  v210 = 0;
  v209 = 0x106d3c2;
  v46 = 0x74;
  v213 = (unsigned long)v75 >> 0x20;
  v212 = (char)((unsigned long)v75 >> 0x18);
  v211 = (unsigned short)((unsigned long)v75 >> 8);
  v51 = (unsigned char)v75;
  v215 = 0x106d3c2;
  v214 = 0x74;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10943603c,&v28,s_10993bc78);
label_106187d58:
  v208 = (char)((unsigned long)&v49 >> 0x38);
  v207 = (unsigned int)((unsigned long)&v49 >> 0x18);
  v206 = (unsigned short)((unsigned long)&v49 >> 8);
  v28 = (unsigned char)&v49;
  v97 = &v55;
label_106187d70:
  v210 = 0;
  v209 = 0x1062ff8;
  v46 = 0x4c;
  v213 = (unsigned long)v97 >> 0x20;
  v212 = (char)((unsigned long)v97 >> 0x18);
  v211 = (unsigned short)((unsigned long)v97 >> 8);
  v51 = (unsigned char)v97;
  v215 = 0x105ecca;
  v214 = 0x30;
  v57 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943a084,&v28);
label_106187cc0:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb7history15HistorySnapshotNtNtBG_7storage16StorageAllocatorNtNtBG_18history_checkpoint22CheckpointWorktreeFileNtB20_23CheckpointScratchBufferEEBG_(&v42);
  if (2 <= a2[4])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*a2,a2[4] << 5,8);
label_106187ce8:
  *a0 = 0;
  a0[1] = v57;
  return;
}
