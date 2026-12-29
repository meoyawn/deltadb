// Generated c pseudocode; not original source.
// Address: 0x105e99d38; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend33history_nearest_reachable_versionB9_(unsigned int *******a0,unsigned int *******a1,unsigned long a2,unsigned int *******a3,unsigned int *******a4,unsigned int ******a5,unsigned int *******a6,unsigned int *******a7) // return-dupe x3
{
  unsigned int v1; // stack - 0x11c | stack - 0x16c | stack - 0x1dc | stack - 0x27d | w8
  undefined5 v2; // stack - 0x300
  char v3 [16]; // q0 | q1 | ram 0x10993c138 | stack - 0x110 | stack - 0x170 | stack - 0x1e0 | stack - 0x300 | stack - 0x301 | stack - 0x303 | stack - 0x304 | stack - 0x308 | stack - 0x309 | stack - 0x30b | stack - 0x3a0 | stack - 0xc7 | x1:x0
  char v4 [16]; // q0 | stack - 0x100 | stack - 0x2e3 | stack - 0x2e8
  char v5 [16]; // q0 | stack - 0x170 | stack - 0x1d7 | stack - 0x1d8
  char v6 [16]; // q1 | stack - 0x160 | stack - 0x1c3 | stack - 0x1c7 | stack - 0x1c8
  char v7 [16]; // q1 | stack - 0x108 | stack - 0x137 | stack - 0x138 | stack - 0xc7 | stack - 0xc8 | stack - 0xf8
  char v8 [16]; // q0 | stack - 0x127 | stack - 0x128 | stack - 0xb7 | stack - 0xb8 | stack - 0xe8
  char v9 [12]; // tmp
  char v10 [16]; // stack - 0x398
  char v11 [16]; // stack - 0x198 | x1:x0
  unsigned int v12; // stack - 0x120 | stack - 0x170 | stack - 0x1e0
  unsigned int v13; // stack - 0x120 | stack - 0x308 | stack - 0x310 | w8 | w9
  unsigned int *******v14; // stack - 0x330 | stack - 0x370 | stack - 0x3a8 | x23 | x25 | x26 | x8 | x9
  unsigned int *******v15; // stack - 0x210 | stack - 0x350 | x25 | x26 | x28 | x8
  long *v16; // stack - 0x338 | x8 | x9
  char v17; // stack - 0x110 | stack - 0x1d0 | stack - 0xc0
  unsigned int v18; // stack - 0x1e0 | w9
  undefined5 v19; // stack - 0x2f8
  undefined5 v20; // stack - 0x2e0 | stack - 0x2f8
  unsigned long v21 [2]; // stack - 0x2c8
  unsigned long v22 [2]; // stack - 0x2b0
  unsigned long v23 [2]; // stack - 0x298
  unsigned int v24; // stack - 0x117 | stack - 0x1e0 | stack - 0x280 | w10 | w8
  unsigned int v25; // stack - 0x120 | stack - 0x170 | stack - 0x1e0 | stack - 0x310 | w8 | w9
  unsigned int *******v26; // stack - 0x228 | x0 | x8
  char v27 [16]; // q0 | q1 | ram 0x10993c138 | stack - 0x170 | stack - 0x260 | stack - 0x3a0 | x19 | x21 | x23 | x9
  unsigned int *******v28; // stack - 0x1f8 | x0 | x8
  unsigned int v29; // stack - 0x120 | stack - 0x170 | stack - 0x1e0 | w9
  unsigned int v30; // stack - 0x117 | stack - 0x118 | stack - 0x168 | w9
  unsigned int *******v31; // d0 | stack - 0x100 | stack - 0x120 | stack - 0x140 | stack - 0x388 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x10 | x21 | x8
  unsigned int *******v32; // d0 | d1 | stack - 0x100 | stack - 0x130 | stack - 0xc0 | x8 | x9
  long v33; // stack - 0x240 | x0 | x8
  long v34; // stack - 0x280 | stack - 0xb0 | x10 | x8
  unsigned int ******v35; // stack - 0x1b0 | stack - 0x340 | stack - 0x98 | x10 | x20 | x21 | x4 | x8
  unsigned int v36; // stack - 0x117 | stack - 0x118 | stack - 0x170 | stack - 0x308 | w8 | w9
  unsigned int *******v37; // stack - 0x318 | stack - 0x380 | x0 | x8
  unsigned int v38; // stack - 0x117 | stack - 0x140 | w10 | w8
  unsigned int *******v39; // stack - 0x188 | x10 | x8
  char v40 [16]; // q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x1c0 | stack - 0x370 | stack - 0x3e8 | x10 | x14 | x22 | x27 | x8
  undefined7 v41; // stack - 0x137 | stack - 0xc7
  unsigned long v42; // stack - 0x150 | x0 | x9
  long v43; // d0 | stack - 0x118 | stack - 0x138 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x248 | stack - 0x2f8 | stack - 0x300 | stack - 0x3a0 | stack - 0x3f8 | stack - 0xc8 | tmp_ldxn | x0 | x1 | x10 | x12 | x15 | x19 | x20 | x21 | x24 | x25 | x28 | x8 | x9
  int v44; // w0 | w8
  long *v45; // stack - 0x340 | x0 | x11 | x20 | x21
  long *v46; // x0 | x23 | x8
  unsigned long v47; // d0 | x0 | x13 | x14 | x15 | x16 | x20 | x9
  unsigned int ******v48; // stack - 0x190 | stack - 0x3a0 | stack - 0x3c8 | x0 | x1 | x10 | x13 | x24 | x25 | x8 | x9
  unsigned int *******v49; // x1
  unsigned int *******v50; // x1
  unsigned int *******v51; // x1
  unsigned int *******v52; // stack - 0x178 | stack - 0x1e8 | x1
  unsigned int *******v53; // x1
  unsigned int *******v54; // x1
  unsigned int *******v55; // stack - 0x120 | stack - 0x148 | stack - 0x178 | stack - 0x1e0 | stack - 0x1e8 | stack - 0x210 | stack - 0x278 | stack - 0x308 | stack - 0x310 | stack - 0x328 | stack - 0x370 | stack - 0x388 | stack - 0x3b8 | stack - 0xa8 | stack - 0xe0 | stack - 0xf8 | x0 | x1 | x10 | x11 | x14 | x17 | x19 | x21 | x22 | x24 | x25 | x27 | x3 | x8 | x9
  unsigned int *******v56; // stack - 0x178 | stack - 0x340 | stack - 0x370 | stack - 0x3b8 | stack - 0xb8 | x10 | x11 | x2 | x20 | x22 | x23 | x24 | x3 | x8 | x9
  unsigned int ******v57; // stack - 0x120 | stack - 0x1b0 | stack - 0x340 | x10 | x20 | x21 | x22 | x4 | x8
  char v58; // w8
  unsigned char v59; // b0 | b1 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | stack - 0x108 | stack - 0x118 | stack - 0x138 | stack - 0x168 | stack - 0xc8 | w10 | w19 | w21 | w8 | w9
  unsigned int ******v60; // stack - 0x3d0 | stack - 0x3d8 | x11 | x13 | x8
  unsigned int *******v61; // stack - 0x178 | stack - 0x1e8 | stack - 0x368 | stack - 0x380 | stack - 0x388 | stack - 0xc0 | stack - 0xd0 | x0 | x11 | x19 | x23 | x25 | x27 | x8 | x9
  unsigned int *******v62; // x10 | x8
  unsigned long v63; // d0 | x14 | x15 | x16 | x8
  unsigned int *******v64; // stack - 0x1e8 | stack - 0x1f8 | stack - 0x218 | stack - 0x310 | stack - 0x328 | stack - 0x368 | stack - 0x370 | stack - 0x380 | x0 | x10 | x11 | x14 | x19 | x20 | x22 | x23 | x24 | x25 | x27 | x28 | x8 | x9
  unsigned int ******v65; // x10 | x8 | x9
  unsigned int *******v66; // x8
  unsigned int *******v67; // x8
  unsigned int *******v68; // x8
  unsigned int *******v69; // x8
  unsigned int *******v70; // x8
  unsigned int *******v71; // x8
  unsigned int *******v72; // x8
  unsigned long *v73; // x14 | x15 | x16 | x9
  unsigned long *v74; // x9
  long v75; // x0 | x16 | x9
  unsigned int *******v76; // x9
  unsigned int *******v77; // x9
  unsigned int *******v78; // x9
  unsigned int *******v79; // x9
  unsigned int ******v80; // x10 | x8 | x9
  unsigned int *******v81; // x10
  unsigned int ******v82; // x10 | x11
  char (*v83)[16]; // x11 | x19
  unsigned long v84; // x11
  unsigned int ******v85; // stack - 0x3d8 | stack - 0x3e0 | x10 | x12 | x14 | x9
  unsigned int ******v86; // x12
  unsigned int ******v87; // x11 | x12
  long v88; // x12
  unsigned long v89; // d0 | stack - 0x3d0 | x0 | x11 | x13 | x14 | x15 | x20 | x24 | x25 | x7 | x8 | x9
  unsigned int *******v90; // stack - 0x3b0 | x15 | x19 | x8
  unsigned long v91; // x15 | x17
  unsigned long v92; // x15
  long v93; // d0 | stack - 0x1f0 | stack - 0x2d8 | stack - 0xa0 | x13 | x14 | x19 | x20 | x8 | x9
  unsigned int ******v94; // q0 | stack - 0x118 | stack - 0x190 | stack - 0x1b0 | stack - 0x309 | stack - 0x340 | stack - 0x3a0 | stack - 0x3c8 | stack - 0x88 | stack - 0x90 | stack - 0xc0 | x0 | x1 | x10 | x11 | x19 | x20 | x21 | x24 | x4 | x8 | x9
  unsigned int *******v95; // stack - 0x120 | stack - 0x170 | stack - 0x318 | stack - 0x370 | stack - 0x380 | stack - 0x388 | x0 | x19 | x2 | x20 | x23 | x24 | x25 | x8 | x9
  unsigned int *******v96; // stack - 0x120 | stack - 0x180 | stack - 0x188 | stack - 0x208 | stack - 0x218 | stack - 0x348 | stack - 0x368 | stack - 0x370 | stack - 0x3a0 | stack - 0x3a8 | stack - 0x3c0 | x1 | x10 | x11 | x14 | x17 | x19 | x2 | x20 | x22 | x23 | x8 | x9
  unsigned int *******v97; // stack - 0x320 | stack - 0x350 | x21
  unsigned int *******v98; // stack - 0x320 | stack - 0x350 | stack - 0x3c0 | x16 | x21 | x24 | x8 | x9
  unsigned int *******v99; // stack - 0x100 | stack - 0x120 | stack - 0x180 | stack - 0x1b8 | stack - 0x210 | stack - 0x320 | stack - 0x328 | stack - 0x358 | stack - 0xd0 | stack - 0xf8 | x0 | x10 | x12 | x14 | x20 | x21 | x22 | x25 | x26 | x5 | x8 | x9
  unsigned int *******v100; // stack - 0x178 | stack - 0x1e8 | stack - 0x3b8 | stack - 0x3e0 | stack - 0xb8 | x1 | x10 | x11 | x12 | x14 | x16 | x20 | x22 | x23 | x3 | x8
  long *v101; // x23
  unsigned int *******v102; // stack - 0x380 | x12 | x15 | x22 | x23 | x8 | x9
  long v103; // stack - 0xc0 | x10 | x12 | x24 | x8 | x9
  unsigned char *v104; // x25 | x26
  unsigned long *v105; // x25
  unsigned long *v106; // x25
  unsigned long *v107; // x25
  char (*v108)[16]; // x11 | x26
  unsigned int *******v109; // stack - 0x208 | stack - 0x368 | x11 | x28
  char v110 [16]; // b0 | d0 | h0 | q0 | s0
  char v111 [16]; // d0 | q0
  unsigned int *****v112; // d0
  char v113 [16]; // d0 | q0 | q1 | ram 0x10993c148 | stack - 0x160 | stack - 0x1d0 | stack - 0x380
  undefined8 v114; // q0 | stack - 0x118 | stack - 0x258 | x21
  unsigned char v115; // d1 | q0 | q1
  unsigned char v116; // q0 | q1
  unsigned char v117; // q0 | q1
  unsigned char v118; // q0 | q1
  unsigned char v119; // q0 | q1
  unsigned char v120; // q0 | q1
  unsigned char v121; // q0 | q1
  unsigned char v122; // b1 | q1
  unsigned char v123; // b3 | h1
  unsigned char v124; // b1 | h1 | s0
  unsigned char v125; // h3 | s1
  unsigned char v126; // h1 | s0 | s1
  unsigned char v127; // s1 | s3
  unsigned char v128; // d0 | s1
  unsigned char v129; // d1 | s3
  unsigned char v130; // d0 | d1 | s1
  unsigned char v131; // d1 | d3
  unsigned char v132; // d0 | d1
  unsigned char v133; // d1 | d3
  unsigned char v134; // d0 | d1
  unsigned char v135; // d1 | d3
  unsigned char v136; // d1 | q0
  unsigned char v137; // d3 | q1
  unsigned char v138; // q1 | q3
  unsigned char v139; // q1 | q3
  unsigned char v140; // q1 | q3
  unsigned char v141; // q1 | q3
  unsigned char v142; // q1 | q3
  unsigned char v143; // q1 | q3
  unsigned char v144; // q1 | q3
  unsigned char v145; // b2 | b3 | q3
  char v146 [16]; // b2 | d2 | h2 | q2 | s2
  char v147 [16]; // b2 | d2 | h2 | q2 | s2
  unsigned char v148; // b5 | h2 | h3
  unsigned char v149; // h5 | s2 | s3
  unsigned char v150; // s2 | s3 | s5
  unsigned char v151; // d2 | d3 | s5
  unsigned char v152; // d2 | d3 | d5
  unsigned char v153; // d2 | d3 | d5
  unsigned char v154; // d2 | d3 | d5
  unsigned char v155; // d5 | q2 | q3
  unsigned char v156; // q2 | q3 | q5
  unsigned char v157; // q2 | q3 | q5
  unsigned char v158; // q2 | q3 | q5
  unsigned char v159; // q2 | q3 | q5
  unsigned char v160; // q2 | q3 | q5
  unsigned char v161; // q2 | q3 | q5
  unsigned char v162; // q2 | q3 | q5
  unsigned char v163; // b3 | h4 | q5
  unsigned char v164; // b7 | h3 | s4
  unsigned char v165; // h7 | s3 | s4
  unsigned char v166; // d4 | s3 | s7
  unsigned char v167; // d3 | d4 | s7
  unsigned char v168; // d3 | d4 | d7
  unsigned char v169; // d3 | d4 | d7
  unsigned char v170; // d3 | d7 | q4
  unsigned char v171; // d7 | q3 | q4
  unsigned char v172; // q3 | q4 | q7
  unsigned char v173; // q3 | q4 | q7
  unsigned char v174; // q3 | q4 | q7
  unsigned char v175; // q3 | q4 | q7
  unsigned char v176; // q3 | q4 | q7
  unsigned char v177; // q3 | q4 | q7
  unsigned char v178; // b5 | q3 | q7
  unsigned char v179; // h5 | q7
  unsigned char v180; // s5
  unsigned char v181; // s5
  unsigned char v182; // d5
  unsigned char v183; // d5
  unsigned char v184; // d5
  unsigned char v185; // d5
  unsigned char v186; // q5
  unsigned char v187; // q5
  unsigned char v188; // q5
  unsigned char v189; // q5
  unsigned char v190; // q5
  unsigned char v191; // q5
  unsigned char v192; // q5
  unsigned char v193; // q5
  unsigned char v194; // b7
  unsigned char v195; // h7
  unsigned char v196; // s7
  unsigned char v197; // s7
  unsigned char v198; // d7
  unsigned char v199; // d7
  unsigned char v200; // d7
  unsigned char v201; // d7
  unsigned char v202; // q7
  unsigned char v203; // q7
  unsigned char v204; // q7
  unsigned char v205; // q7
  unsigned char v206; // q7
  unsigned char v207; // q7
  unsigned char v208; // q7
  unsigned char v209; // q7
  undefined8 v210; // d0 | d1 | d9 | stack - 0x120 | stack - 0x198 | stack - 0x258 | stack - 0x300 | stack - 0x310 | stack - 0x370 | stack - 0x3e8 | x10 | x11 | x14 | x19 | x22 | x27 | x9
  unsigned int *******v211; // stack - 0x3e0 | x20 | x23 | x8
  unsigned int *******v212; // stack - 0x180 | stack - 0x3c0 | x1 | x11 | x16 | x19 | x2 | x8 | x9
  unsigned int *******v213; // stack - 0x130 | stack - 0x140 | stack - 0x178 | stack - 0x3b8 | x20 | x24 | x3 | x8 | x9
  unsigned int *******v214; // stack - 0x130 | stack - 0x3b0 | x1 | x10 | x15 | x19 | x8 | x9
  unsigned int *******v215; // stack - 0x3a8 | x11 | x23 | x9
  char v216 [16]; // stack - 0x398 | stack - 0x3a0 | x8
  unsigned int *******v217; // stack - 0x328 | stack - 0x370 | stack - 0x388 | x0 | x10 | x11 | x17 | x19 | x22 | x24 | x25 | x8 | x9
  unsigned int *******v218; // stack - 0x160 | stack - 0x318 | stack - 0x380 | x15 | x22 | x23 | x27 | x8
  unsigned int *******v219; // stack - 0x368 | x28
  unsigned int *******v220; // stack - 0x210 | stack - 0x320 | stack - 0x350 | x21 | x28 | x8 | x9
  unsigned int *******v221; // stack - 0x328 | x0 | x10 | x19 | x25 | x8
  unsigned int *******v222; // stack - 0x320 | stack - 0x350 | x20 | x21
  unsigned char v223; // stack - 0x304 | stack - 0x30c | w8
  unsigned short v224; // stack - 0x303 | stack - 0x30b
  char v225; // stack - 0x301 | stack - 0x309 | stack - 0xc0
  unsigned int v226; // stack - 0x118 | stack - 0x1e0 | stack - 0x308 | stack - 0x310 | w9
  unsigned char v227; // stack - 0x114 | stack - 0x1dd | stack - 0x304 | stack - 0x30c
  unsigned short v228; // stack - 0x113 | stack - 0x303 | stack - 0x30b
  char v229; // stack - 0x111 | stack - 0x301
  undefined5 v230; // stack - 0x300
  undefined3 v231; // stack - 0x2fb
  undefined3 v232; // stack - 0x103 | stack - 0x2f3
  undefined5 v233; // stack - 0x2f0
  undefined3 v234; // stack - 0x2eb
  undefined5 v235; // stack - 0x2e8 | stack - 0x2f0
  undefined3 v236; // stack - 0x2e3 | stack - 0x2eb
  undefined3 v237; // stack - 0x2db | stack - 0x2f3
  undefined5 v238; // stack - 0x2d8
  undefined3 v239; // stack - 0x2d3
  unsigned int v240; // stack - 0x2d0
  unsigned int v241; // stack - 0x2cc | w10
  unsigned long v242; // stack - 0x2b8
  unsigned long v243; // stack - 0x2a0
  unsigned long v244; // stack - 0x288
  unsigned int v245; // stack - 0x1dc | stack - 0x27c
  unsigned char v246; // stack - 0x1d8 | stack - 0x278 | w10 | w11 | w8
  undefined7 v247; // stack - 0x1d7 | stack - 0x277
  char v248; // stack - 0x1d0 | stack - 0x270
  undefined7 v249; // stack - 0x1cf | stack - 0x26f
  unsigned char v250; // stack - 0x1c8 | stack - 0x268
  unsigned int v251; // stack - 0x1c7 | stack - 0x267 | w3
  undefined3 v252; // stack - 0x1c3 | stack - 0x263
  char v253 [16]; // q0 | q1 | ram 0x10993c148 | stack - 0x160 | stack - 0x250 | stack - 0x380 | x20 | x8
  long v254; // stack - 0x238 | x1
  long v255; // stack - 0x220 | x8
  unsigned int *******v256; // stack - 0x218 | x1 | x20 | x8
  unsigned int *******v257; // stack - 0x208 | stack - 0x3a0 | x19 | x23 | x28
  unsigned long v258; // stack - 0x200
  long v259; // stack - 0x1f0 | x0 | x20 | x8
  unsigned int *******v260; // stack - 0x1e8 | x1 | x19 | x23 | x27 | x8
  unsigned int v261; // stack - 0x1dc
  unsigned char v262; // stack - 0x1d8
  undefined7 v263; // stack - 0x1d7
  char v264; // stack - 0x1d0
  undefined7 v265; // stack - 0x1cf
  unsigned char v266; // stack - 0x1c8
  unsigned int v267; // stack - 0x1c7 | w10
  undefined3 v268; // stack - 0x1c3
  long v269; // stack - 0x1c0 | stack - 0x3a0 | x21 | x25 | x8
  unsigned int *******v270; // stack - 0x1b8 | x26
  unsigned int ******v271; // stack - 0x1b0 | stack - 0x340 | x10 | x20 | x21 | x4 | x8
  unsigned int ******v272; // stack - 0x190 | stack - 0x1b0 | stack - 0x3a0 | stack - 0x3c8 | x1 | x24 | x8 | x9
  unsigned int *******v273; // stack - 0x180 | stack - 0x3c0 | x0 | x14 | x2 | x20 | x8
  unsigned int *******v274; // stack - 0x178 | stack - 0x3b8 | x1 | x19 | x3 | x8
  unsigned int v275; // stack - 0x11c | stack - 0x16c | stack - 0x1dc
  unsigned int v276; // stack - 0x13d | stack - 0x164 | w8
  unsigned int *******v277; // stack - 0x110 | stack - 0x160 | stack - 0x380 | x8
  unsigned char v278; // stack - 0x111 | stack - 0x158 | stack - 0x1c8
  undefined7 v279; // stack - 0x157
  unsigned int *******v280; // stack - 0x148 | x1 | x8
  unsigned int v281; // stack - 0x13c
  unsigned char v282; // stack - 0x108 | stack - 0x138 | stack - 0xc8 | w8
  undefined7 v283; // stack - 0x137 | stack - 0xc7
  unsigned int *******v284; // d1 | stack - 0x100 | stack - 0x130 | stack - 0x140 | stack - 0x3b8 | stack - 0xc0 | x20 | x8
  unsigned char v285; // stack - 0x128 | stack - 0xb8
  undefined7 v286; // stack - 0x127 | stack - 0xb7
  unsigned int v287; // stack - 0x11c | stack - 0x16c | stack - 0x1dc | w10
  unsigned char v288; // stack - 0x114 | stack - 0x13d | stack - 0x164 | stack - 0x16d | stack - 0x27d | stack - 0x304
  unsigned short v289; // stack - 0x113 | stack - 0x303
  unsigned char v290; // stack - 0x111 | stack - 0x301
  undefined6 v291; // stack - 0x10f
  char v292; // stack - 0x109
  unsigned char v293; // stack - 0x108 | stack - 0x111 | stack - 0x138 | stack - 0x158 | stack - 0x1c8 | stack - 0xb8 | stack - 0xc8
  unsigned int v294; // stack - 0x107 | stack - 0x1c7 | w10
  undefined3 v295; // stack - 0x103 | stack - 0x2f3
  unsigned int *******v296; // q0 | q1 | stack - 0x128 | stack - 0x210 | stack - 0xb8 | stack - 0xf8 | x10 | x12 | x25 | x26
  unsigned int ******v297; // d1 | stack - 0xf0
  unsigned int *******v298; // d1 | q1 | stack - 0x100 | stack - 0x130 | stack - 0x380 | stack - 0x3e0 | stack - 0xc0 | stack - 0xe8 | x15 | x20 | x22 | x23 | x8
  unsigned int *******v299; // stack - 0xe0 | x11 | x8 | x9
  unsigned char v300; // stack - 0x108 | stack - 0x118 | stack - 0x138 | stack - 0xc8 | w19 | w9
  char v301; // stack - 0x309 | stack - 0xc0
  undefined7 v302; // stack - 0xbf
  unsigned char v303; // stack - 0x128 | stack - 0xb8
  undefined7 v304; // stack - 0x127 | stack - 0xb7
  unsigned int *******v305; // stack - 0x278 | stack - 0xa8 | x0 | x1 | x14 | x8
  long v306; // stack - 0x270 | stack - 0xa0 | x19 | x8 | x9
  unsigned int ******v307; // stack - 0x90 | x0 | x9
  unsigned int ******v308; // stack - 0x1b0 | stack - 0x340 | stack - 0x88 | x10 | x20 | x21 | x4 | x8
  
  if (!a5) {
    a0[1] = NULL;
    *(unsigned int *)a0 = 0xffffffff;
    return;
  }
  v55 = a4;
  v57 = a5;
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v13,a1,a2);
  if (v13 != 0xffffffff) {
    a0[2] = (unsigned int ******)CONCAT35(v231,v230);
    a0[3] = (unsigned int ******)CONCAT35(v232,v19);
    a0[4] = (unsigned int ******)CONCAT35(v234,v233);
    a0[5] = (unsigned int ******)CONCAT35(v236,v235);
    a0[6] = (unsigned int ******)CONCAT35(v237,v20);
    a0[7] = (unsigned int ******)CONCAT35(v239,v238);
    a0[8] = (unsigned int ******)CONCAT44(v241,v240);
    *(unsigned int *)a0 = v13;
    ((unsigned int *)a0)[1] = CONCAT13(v225,CONCAT21(v224,v223));
    a0[1] = (unsigned int ******)CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226)));
    return;
  }
  v16 = (long *)CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226)));
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v13,a1,a2);
  if (v13 != 0xffffffff) {
    *(unsigned long *)((long)a0 + 0x15) = CONCAT53(v19,v231);
    *(unsigned long *)((long)a0 + 0x1d) = CONCAT53(v233,v232);
    *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v235,v234);
    *(unsigned long *)((long)a0 + 0x2d) = CONCAT53(v20,v236);
    *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v238,v237);
    *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v241,CONCAT43(v240,v239));
    ((unsigned int *)a0)[0x11] = v241;
    v3[2] = v225;
    *(unsigned short *)v3 = v224;
    *(unsigned int *)&v3[3] = v226;
    v3[7] = v227;
    *(unsigned short *)&v3[8] = v228;
    v3[10] = v229;
    memcpy(&v3[0xb],&v230,5);
    *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v3;
    *(unsigned int *)a0 = v13;
    ((unsigned char *)a0)[4] = v223;
    goto label_105e9a318;
  }
  if (!(v223 & 1)) {
    __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning14encode_version(&v13,&v16[2],a3);
    v237 = v232;
    v20 = v19;
    v2 = CONCAT14(v223,v13);
    v210 = CONCAT17(v225,CONCAT25(v224,v2));
    v43 = CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226))) + CONCAT35(v231,v230) * 0x10;
    v93 = CONCAT35(v234,v233) + CONCAT35(v236,v235) * 0x20;
    v225 = v229;
    v224 = v228;
    v223 = v227;
    v13 = v226;
    v231 = (undefined3)((unsigned long)v210 >> 0x28);
    v232 = (undefined3)((unsigned long)v43 >> 0x28);
    v19 = (undefined5)v43;
    v236 = v234;
    v235 = v233;
    v239 = (undefined3)((unsigned long)v93 >> 0x28);
    v238 = (undefined5)v93;
    v230 = v2;
    __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chain5ChainINtNtB2H_3map3MapINtNtB6_9into_iter8IntoIterNtB15_18StoredDeltaBatchIdENcNtB13_5Known0EIB3v_IB3M_NtNtB19_7history12DeltaBatchIdENcNtB13_7Unknown0EEE9from_iterB19_(&v15,&v13);
    v261 = (unsigned int)((unsigned long)a4 >> 0x20);
    v18 = (unsigned int)a4;
    v263 = (undefined7)((unsigned long)&a4[(long)a5 * 5] >> 8);
    v262 = (unsigned char)&a4[(long)a5 * 5];
    v265 = (undefined7)((unsigned long)&v16 >> 8);
    v264 = SUB81(&v16,0);
    a3 = (unsigned int *******)((long)a5 * 0x18);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,8);
    v99 = a6;
    v64 = a1;
    if (!v43) goto label_105e9c45c;
    v287 = (unsigned int)((unsigned long)a5 >> 0x20);
    v25 = (unsigned int)a5;
    v290 = (unsigned long)v43 >> 0x38;
    v289 = (unsigned short)((unsigned long)v43 >> 0x28);
    v288 = (unsigned long)v43 >> 0x20;
    v36 = v43;
    v292 = 0;
    v291 = 0;
    v17 = 0;
    v229 = 0;
    v228 = 0;
    v227 = 0;
    v226 = 0;
    v231 = (undefined3)((unsigned long)v43 >> 0x28);
    v230 = (undefined5)v43;
    v225 = (char)((unsigned long)&v17 >> 0x38);
    v224 = (unsigned short)((unsigned long)&v17 >> 0x28);
    v223 = (unsigned long)&v17 >> 0x20;
    v13 = (unsigned int)&v17;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENCNvXsd_NtNtB1r_7storage7backendINtB2k_20SqliteStorageBackendNtNtB2m_19rusqlite_connection18RusqliteConnectionENtB2k_14StorageBackend33history_nearest_reachable_versions2_0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB4Z_8for_each4callINtNtCshxvaOLs88l5_5alloc3vec3VecNtB2k_20StoredReachabilityIdENCINvMsj_B65_IB63_B62_E14extend_trustedBN_E0E0EB1r_(&v18,&v13);
    a3 = (unsigned int *******)CONCAT44(v287,v25);
    v217 = (unsigned int *******)CONCAT17(v290,CONCAT25(v289,CONCAT14(v288,v36)));
    v61 = (unsigned int *******)CONCAT17(v292,CONCAT61(v291,v17));
    v98 = (unsigned int *******)((long)v61 * 0x18);
    v55 = &v217[(long)v61 * 3];
    v229 = (char)((unsigned long)v55 >> 0x38);
    v228 = (unsigned short)((unsigned long)v55 >> 0x28);
    v227 = (unsigned long)v55 >> 0x20;
    v226 = (unsigned int)v55;
    v234 = 0;
    v233 = 0;
    v99 = v98;
    v55 = v217;
    do {
      v64 = v55;
      if (!v99) {
        v95 = NULL;
        goto label_105e9a08c;
      }
      v55 = &v64[3];
      v99 = &v99[-3];
    } while (!v64[2]);
    v60 = v64[1];
    v231 = (undefined3)((unsigned long)&v60[4] >> 0x28);
    v230 = SUB85(&v60[4],0);
    v232 = (undefined3)((unsigned long)&v60[(long)v64[2] * 4] >> 0x28);
    v19 = SUB85(&v60[(long)v64[2] * 4],0);
    v225 = (char)((unsigned long)v55 >> 0x38);
    v224 = (unsigned short)((unsigned long)v55 >> 0x28);
    v223 = (unsigned long)v55 >> 0x20;
    v13 = (unsigned int)v55;
    v43 = 0x18;
    if (*(char *)&v60[1] != '\x02')
      v43 = 0;
    v95 = (unsigned int *******)__RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_7flatten7FlattenINtNtNtBc_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdEEENCNvXsd_B2k_INtB2k_20SqliteStorageBackendNtNtB2m_19rusqlite_connection18RusqliteConnectionENtB2k_14StorageBackend33history_nearest_reachable_versions3_0ENtNtNtBa_6traits8iterator8Iterator4foldyNCINvNvB5S_6min_by4foldyNvYyNtNtBc_3cmp3Ord3cmpE0EB2o_(&v13,*(unsigned long *)((long)v60 + v43));
label_105e9a08c:
    v220 = v15;
    v45 = (long *)(*dat_1099fcff8)();
    if (*(char *)&v45[2] != '\x01') { // branch-flip
      *(unsigned __int128 *)v3 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v254 = SUB168(*(unsigned __int128 *)v3,8);
      v33 = SUB168(*(unsigned __int128 *)v3,0);
      v45[1] = v254;
      *(char *)&v45[2] = 1;
    }
    else {
      v33 = *v45;
      v254 = v45[1];
    }
    *v45 = v33 + 1;
    memcpy(&v113,&dat_10993c148,0x10);
    memcpy(&v3,&dat_10993c138,0x10);
    memcpy(&v27,&dat_10993c138,0x10);
    memcpy(&v253,&dat_10993c148,0x10);
    if (v61) { // branch-flip
      v60 = NULL;
      v212 = (unsigned int *******)((long)v90 << 5);
      v85 = (unsigned int ******)0x1;
      v99 = &v217[2];
      v55 = v98;
      do {
        v64 = &v99[3];
        if (!*v99) goto label_105e9a118;
        v60 = (unsigned int ******)((long)v60 + 1);
        v55 = &v55[-3];
        v99 = v64;
      } while (v55);
      v85 = NULL;
label_105e9a118:
      v55 = v217;
      do {
        if (!v98) {
          a0[1] = v85;
          v43 = 0x10;
          goto label_105e9a1f4;
        }
        v99 = &v55[2];
        v55 = &v55[3];
        v98 = &v98[-3];
      } while (!*v99);
      if ((a6 == (unsigned int *******)0x1) && (!a7)) goto label_105e9a140;
      v214 = v90;
      v218 = SUB168(dat_10993c148,0);
      *(unsigned __int128 *)v11 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
      v280 = SUB168(*(unsigned __int128 *)v11,8);
      v42 = SUB168(*(unsigned __int128 *)v11,0);
      v276 = SUB164(*(unsigned __int128 *)v3,0xc);
      v30 = SUB164(*(unsigned __int128 *)v3,8);
      v275 = SUB164(*(unsigned __int128 *)v3,4);
      v29 = SUB164(*(unsigned __int128 *)v3,0);
      v279 = SUB167(*(unsigned __int128 *)v113,9);
      v278 = SUB161(*(unsigned __int128 *)v113,8);
      v55 = (unsigned int *******)0x8;
      v277 = v218;
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(&v13,v61,0,8,8);
      v64 = (unsigned int *******)CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226)));
      if (CONCAT17(v225,CONCAT25(v224,CONCAT14(v223,v13))) == 1) goto label_105e9c420;
      v99 = NULL;
      v213 = (unsigned int *******)((long)v61 + 0x3fU >> 6);
      v259 = CONCAT35(v231,v230);
      v260 = NULL;
      v98 = (unsigned int *******)0x8;
      v96 = a3;
      v56 = v217;
      v28 = v64;
      do {
        v64 = v260;
        v94 = v56[2];
        if (v260 == v28)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v28);
        *(unsigned int *******)(v259 + (long)v64 * 8) = v94;
        v260 = (unsigned int *******)((long)v64 + 1);
        if (v94) {
          v64 = (unsigned int *******)v56[1];
          v96 = &v64[(long)v94 * 4];
          do {
            v94 = v64[1];
            v287 = (unsigned int)((unsigned long)*v64 >> 0x20);
            v25 = (unsigned int)*v64;
            v290 = (unsigned long)v94 >> 0x38;
            v289 = (unsigned short)((unsigned long)v94 >> 0x28);
            v288 = (unsigned long)v94 >> 0x20;
            v36 = (unsigned int)v94;
            *(unsigned __int128 *)v3 = *(char (*)[16])&v64[2];
            v295 = SUB163(*(unsigned __int128 *)v3,0xd);
            v294 = SUB164(*(unsigned __int128 *)v3,9);
            v293 = SUB161(*(unsigned __int128 *)v3,8);
            v292 = SUB161(*(unsigned __int128 *)v3,7);
            v291 = SUB166(*(unsigned __int128 *)v3,1);
            v17 = SUB161(*(unsigned __int128 *)v3,0);
            __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtCshxvaOLs88l5_5alloc3vec3VecjENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB15_(&v13,&v29,&v25);
            if ((char)v226 != '\xff') { // branch-flip
              v261._0_3_ = (undefined3)(CONCAT13(v229,CONCAT21(v228,v227)) >> 8);
              v18 = CONCAT13(v227,SUB43(v226,1));
              v46 = (long *)CONCAT35(v234,v233);
              v45 = (long *)*v46;
              v89 = v46[1];
              v47 = v89 & CONCAT35(v236,v235);
              v43 = *(long *)((long)v45 + v47);
              v63 = CONCAT17(-(v43 < 0),CONCAT16(-((char)((unsigned long)v43 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v43 >> 8) < '\0'),-((char)v43 < '\0'))))))));
              if (!v63) {
                v43 = 8;
                do {
                  v47 = v47 + v43 & v89;
                  v93 = *(long *)((long)v45 + v47);
                  v63 = CONCAT17(-(v93 < 0),CONCAT16(-((char)((unsigned long)v93 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v93 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v93 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v93 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v93 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v93 >> 8) < '\0'),-((char)v93 < '\0'))))))));
                  v43 += 8;
                } while (!v63);
              }
              v63 = (v63 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v63 & 0x5555555555555555) << 1;
              v63 = (v63 & 0xcccccccccccccccc) >> 2 | (v63 & 0x3333333333333333) << 2;
              v63 = (v63 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v63 & 0xf0f0f0f0f0f0f0f) << 4;
              v63 = (v63 & 0xff00ff00ff00ff00) >> 8 | (v63 & 0xff00ff00ff00ff) << 8;
              v63 = (v63 & 0xffff0000ffff0000) >> 0x10 | (v63 & 0xffff0000ffff) << 0x10;
              v63 = v47 + ((unsigned long)LZCOUNT(v63 >> 0x20 | v63 << 0x20) >> 3) & v89;
              v47 = ((char *)v45)[v63];
              if ('\0' <= ((char *)v45)[v63]) {
                v43 = *v45;
                v47 = CONCAT17(-(v43 < 0),CONCAT16(-((char)((unsigned long)v43 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v43 >> 8) < '\0'),-((char)v43 < '\0'))))))));
                v47 = (v47 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v47 & 0x5555555555555555) << 1;
                v47 = (v47 & 0xcccccccccccccccc) >> 2 | (v47 & 0x3333333333333333) << 2;
                v47 = (v47 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v47 & 0xf0f0f0f0f0f0f0f) << 4;
                v47 = (v47 & 0xff00ff00ff00ff00) >> 8 | (v47 & 0xff00ff00ff00ff) << 8;
                v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
                v63 = (unsigned long)LZCOUNT(v47 >> 0x20 | v47 << 0x20) >> 3;
                v47 = ((unsigned char *)v45)[v63];
              }
              v59 = (unsigned char)((undefined3)v236 >> 0x10);
              ((unsigned char *)v45)[v63] = v59 >> 1;
              ((unsigned char *)v45)[(v63 - 8 & v89) + 8] = v59 >> 1;
              v45 = &v45[v63 * -7];
              v45[-7] = CONCAT17(v225,CONCAT25(v224,CONCAT14(v223,v13)));
              *(char *)&v45[-6] = v226;
              *(unsigned int *)((long)v45 + -0x2f) = v18;
              ((unsigned int *)v45)[-0xb] = CONCAT31((undefined3)v261,v227);
              v45[-5] = CONCAT35(v231,v230);
              v45[-4] = CONCAT35(v232,v19);
              v45[-3] = 0;
              v45[-2] = 8;
              v45[-1] = 0;
              *(long *)v113 = v46[2] - (v47 & 1);
              *(long *)&v113[8] = v46[3] + 1;
              *(char (*)[16])&v46[2] = *(unsigned __int128 *)v113;
              v46 = &v45[-3];
              v43 = v45[-1];
              if (v43 == *v46) {
label_105e9a6b0:
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(v46);
              }
            }
            else {
              v45 = (long *)CONCAT35(v231,v230);
              v46 = &v45[-3];
              v43 = v45[-1];
              if (v43 == *v46) goto label_105e9a6b0;
            }
            v64 = &v64[4];
            *(unsigned int ********)(v45[-2] + v43 * 8) = v99;
            v45[-1] = v43 + 1;
          } while (v64 != v96);
        }
        v56 = &v56[3];
        v99 = (unsigned int *******)((long)v99 + 1);
      } while (v56 != &v217[(long)v61 * 3]);
      *(unsigned long *)&v11[8] = 0;
      *(unsigned long *)v11 = *(unsigned long *)&v40[8];
      *(unsigned __int128 *)v40 = *(unsigned __int128 *)v11 << 0x40;
      v272 = NULL;
      v218 = v61;
      if (v90) {
        v64 = (unsigned int *******)((long)v213 << 3);
        v96 = v257;
        v98 = v212;
        while( true ) {
          v98 = &v98[-4];
          v59 = *(unsigned char *)&v96[1];
          v100 = (unsigned int *******)v96[3];
          v56 = v100;
          if (v59 != 2)
            v56 = (unsigned int *******)*v96;
          if (v59 != 0xff && v95 <= v56) {
            v210 = *(unsigned long *)((long)v96 + 9);
            v224 = (unsigned short)((unsigned long)v210 >> 0x28);
            v223 = (unsigned long)v210 >> 0x20;
            v13 = (unsigned int)v210;
            v94 = v96[2];
            v228 = (unsigned short)((unsigned long)v94 >> 0x30);
            v227 = (unsigned long)v94 >> 0x28;
            v226 = (unsigned long)v94 >> 8;
            v225 = SUB81(v94,0);
            v41 = (undefined7)v210;
            v302 = (undefined7)((unsigned long)v94 >> 8);
            v304 = (undefined7)((unsigned long)v100 >> 8);
            v303 = (unsigned char)v100;
            v31 = (unsigned int *******)*v96;
            v300 = v59;
            v301 = v225;
            __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtBb_3vec3VecyEE5entryB1d_(&v25,v40,&v31);
            if ((char)v36 != '\xff') {
              v19 = CONCAT41(v294,v293);
              v225 = (char)((unsigned int)v287 >> 0x18);
              v224 = (unsigned short)((unsigned int)v287 >> 8);
              v223 = v287;
              v13 = v25;
              v229 = v290;
              v228 = v289;
              v227 = v288;
              v226 = v36;
              v231 = (undefined3)(CONCAT17(v292,CONCAT61(v291,v17)) >> 0x28);
              v230 = (undefined5)CONCAT61(v291,v17);
              v232 = v295;
              v236 = (undefined3)((unsigned long)v296 >> 0x28);
              v235 = SUB85(v296,0);
              v234 = (undefined3)((unsigned long)v32 >> 0x28);
              v233 = SUB85(v32,0);
              v239 = (undefined3)((unsigned long)v298 >> 0x28);
              v238 = SUB85(v298,0);
              v237 = (undefined3)((unsigned long)v297 >> 0x28);
              v20 = SUB85(v297,0);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v43 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v64,8);
              if (!v43) goto label_105e9c47c;
              v281 = (unsigned long)((long)v61 + 0x3fU) >> 0x26;
              v38 = SUB84(v213,0);
              v283 = (undefined7)((unsigned long)v43 >> 8);
              v282 = v43;
              v284 = v213;
              __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtBd_3vec3VecyEE12insert_entryB1p_(&v18,&v13,&v38);
            }
          }
          if (!v98) break;
          v96 = &v96[4];
        }
      }
      if (v220)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v257,(long)v220 << 5,8);
      v225 = 0;
      v224 = 0;
      v223 = 0;
      v13 = 0;
      v229 = 0;
      v228 = 0;
      v227 = 0;
      v226 = 8;
      v231 = 0;
      v230 = 0;
      __RINvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_elemINtB5_3VecjENtB3_12SpecFromElem9from_elemNtNtB7_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v39,&v13,v61);
      v55 = (unsigned int *******)0x1;
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(&v13,v61,1,1,1);
      v214 = (unsigned int *******)CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226)));
      if (CONCAT17(v225,CONCAT25(v224,CONCAT14(v223,v13))) == 1) goto label_105e9c434;
      v109 = (unsigned int *******)CONCAT35(v231,v230);
      __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBb_3vec3VecyEE8pop_lastB1b_(&v18,v40);
      if (v269 != -1) {
        v220 = NULL;
        do {
          v57 = v271;
          v99 = v270;
          v43 = v269;
          v98 = (unsigned int *******)0x8;
          v247 = v263;
          v246 = v262;
          v245 = v261;
          v24 = v18;
          v252 = v268;
          v251 = v267;
          v250 = v266;
          v249 = v265;
          v248 = v264;
          if (CONCAT71(v279,v278)) { // branch-flip
            v89 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdEB1L_(&v42,&v18);
            v56 = v274;
            v96 = v273;
            v47 = CONCAT44(v276,v30);
            v93 = CONCAT44(v275,v29);
            v59 = v89 >> 0x39;
            if (v246 == 2) {
              v103 = 0;
              while( true ) {
                v89 &= v47;
                v210 = *(unsigned long *)(v93 + v89);
                v124 = (unsigned long)v210 >> 8;
                v126 = (unsigned long)v210 >> 0x10;
                v128 = (unsigned long)v210 >> 0x18;
                v130 = (unsigned long)v210 >> 0x20;
                v132 = (unsigned long)v210 >> 0x28;
                v134 = (unsigned long)v210 >> 0x30;
                v136 = (unsigned long)v210 >> 0x38;
                for (v63 = CONCAT17(-(v136 == v59),CONCAT16(-(v134 == v59),CONCAT15(-(v132 == v59),CONCAT14(-(v130 == v59),CONCAT13(-(v128 == v59),CONCAT12(-(v126 == v59),CONCAT11(-(v124 == v59),-((unsigned char)v210 == v59)))))))) & 0x8080808080808080; v63; v63 = v63 - 1 & v63) {
                  v91 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
                  v91 = (v91 & 0xffff0000ffff0000) >> 0x10 | (v91 & 0xffff0000ffff) << 0x10;
                  v91 = v89 + ((unsigned long)LZCOUNT(v91 >> 0x20 | v91 << 0x20) >> 3) & v47;
                  v75 = v93 + v91 * -0x38;
                  if (((*(char *)(v75 + -0x30) == '\x02') && (CONCAT71(v249,v248) == *(long *)(v75 + -0x28))) && (CONCAT35(v252,CONCAT41(v251,v250)) == *(long *)(v75 + -0x20))) goto label_105e9b7e0;
                }
                if (NEON_umaxv(CONCAT17(-(v136 == 0xff),CONCAT16(-(v134 == 0xff),CONCAT15(-(v132 == 0xff),CONCAT14(-(v130 == 0xff),CONCAT13(-(v128 == 0xff),CONCAT12(-(v126 == 0xff),CONCAT11(-(v124 == 0xff),-((unsigned char)v210 == 0xff)))))))),1) & 1) break;
                v103 += 8;
                v89 += v103;
              }
              goto label_105e9b700;
            }
            v103 = 0;
            if (v246 & 1) { // branch-flip
              v89 &= v47;
              v104 = (unsigned char *)(v93 + v89);
              v124 = *v104;
              v126 = v104[1];
              v128 = v104[2];
              v130 = v104[3];
              v132 = v104[4];
              v134 = v104[5];
              v136 = v104[6];
              v115 = v104[7];
              v63 = CONCAT17(-(v115 == v59),CONCAT16(-(v136 == v59),CONCAT15(-(v134 == v59),CONCAT14(-(v132 == v59),CONCAT13(-(v130 == v59),CONCAT12(-(v128 == v59),CONCAT11(-(v126 == v59),-(v124 == v59)))))))) & 0x8080808080808080;
label_105e9b5a4:
              if (!v63) {
                if (NEON_umaxv(CONCAT17(-(v115 == 0xff),CONCAT16(-(v136 == 0xff),CONCAT15(-(v134 == 0xff),CONCAT14(-(v132 == 0xff),CONCAT13(-(v130 == 0xff),CONCAT12(-(v128 == 0xff),CONCAT11(-(v126 == 0xff),-(v124 == 0xff)))))))),1) & 1) goto label_105e9b700;
                v103 += 8;
                v89 = v89 + v103 & v47;
                v104 = (unsigned char *)(v93 + v89);
                v124 = *v104;
                v126 = v104[1];
                v128 = v104[2];
                v130 = v104[3];
                v132 = v104[4];
                v134 = v104[5];
                v136 = v104[6];
                v115 = v104[7];
                v63 = CONCAT17(-(v115 == v59),CONCAT16(-(v136 == v59),CONCAT15(-(v134 == v59),CONCAT14(-(v132 == v59),CONCAT13(-(v130 == v59),CONCAT12(-(v128 == v59),CONCAT11(-(v126 == v59),-(v124 == v59)))))))) & 0x8080808080808080;
                goto label_105e9b5a4;
              }
              v91 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
              v91 = (v91 & 0xffff0000ffff0000) >> 0x10 | (v91 & 0xffff0000ffff) << 0x10;
              v91 = v89 + ((unsigned long)LZCOUNT(v91 >> 0x20 | v91 << 0x20) >> 3) & v47;
              v75 = v93 + v91 * -0x38;
              if (((*(unsigned char *)(v75 + -0x30) == 2) || (CONCAT44(v245,v24) != *(long *)(v75 + -0x38))) || ((*(unsigned char *)(v75 + -0x30) != v246 || (!(CONCAT17(v250,v249) == *(long *)(v75 + -0x27) && CONCAT17(v248,v247) == *(long *)(v75 + -0x2f)))))) {
                v63 = v63 - 1 & v63;
                goto label_105e9b5a4;
              }
            }
            else {
              v89 &= v47;
              v104 = (unsigned char *)(v93 + v89);
              v124 = *v104;
              v126 = v104[1];
              v128 = v104[2];
              v130 = v104[3];
              v132 = v104[4];
              v134 = v104[5];
              v136 = v104[6];
              v115 = v104[7];
              v63 = CONCAT17(-(v115 == v59),CONCAT16(-(v136 == v59),CONCAT15(-(v134 == v59),CONCAT14(-(v132 == v59),CONCAT13(-(v130 == v59),CONCAT12(-(v128 == v59),CONCAT11(-(v126 == v59),-(v124 == v59)))))))) & 0x8080808080808080;
label_105e9b654:
              if (!v63) {
                if (NEON_umaxv(CONCAT17(-(v115 == 0xff),CONCAT16(-(v136 == 0xff),CONCAT15(-(v134 == 0xff),CONCAT14(-(v132 == 0xff),CONCAT13(-(v130 == 0xff),CONCAT12(-(v128 == 0xff),CONCAT11(-(v126 == 0xff),-(v124 == 0xff)))))))),1) & 1) goto label_105e9b700;
                v103 += 8;
                v89 = v89 + v103 & v47;
                v104 = (unsigned char *)(v93 + v89);
                v124 = *v104;
                v126 = v104[1];
                v128 = v104[2];
                v130 = v104[3];
                v132 = v104[4];
                v134 = v104[5];
                v136 = v104[6];
                v115 = v104[7];
                v63 = CONCAT17(-(v115 == v59),CONCAT16(-(v136 == v59),CONCAT15(-(v134 == v59),CONCAT14(-(v132 == v59),CONCAT13(-(v130 == v59),CONCAT12(-(v128 == v59),CONCAT11(-(v126 == v59),-(v124 == v59)))))))) & 0x8080808080808080;
                goto label_105e9b654;
              }
              v91 = (v63 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v63 >> 7 & 0xff00ff00ff00ff) << 8;
              v91 = (v91 & 0xffff0000ffff0000) >> 0x10 | (v91 & 0xffff0000ffff) << 0x10;
              v91 = v89 + ((unsigned long)LZCOUNT(v91 >> 0x20 | v91 << 0x20) >> 3) & v47;
              v75 = v93 + v91 * -0x38;
              if (((*(unsigned char *)(v75 + -0x30) == 2) || (!(*(unsigned char *)(v75 + -0x30) == v246 && CONCAT44(v245,v24) == *(long *)(v75 + -0x38)))) || (v55 = (unsigned int *******)(unsigned long)v251, !((CONCAT17(v248,v247) == *(long *)(v75 + -0x2f) && CONCAT17(v250,v249) == *(long *)(v75 + -0x27)) && v55 == (unsigned int *******)(unsigned long)*(unsigned int *)(v75 + -0x1f)))) {
                v63 = v63 - 1 & v63;
                goto label_105e9b654;
              }
            }
label_105e9b7e0:
            v93 += v91 * -0x38;
            if (*(long *)(v93 + -8)) {
              v103 = *(long *)(v93 + -8) << 3;
              v73 = *(unsigned long **)(v93 + -0x10);
              do {
                v74 = &v73[1];
                v94 = (unsigned int ******)(*v73 >> 6);
                if (v57 <= v94) goto label_105e9c44c;
                v99[(long)v94] = (unsigned int ******)((unsigned long)v99[(long)v94] | 1L << (*v73 & 0x3f));
                v103 -= 8;
                v73 = v74;
              } while (v103);
            }
            v34 = 0;
            v305 = (unsigned int *******)0x8;
            v306 = 0;
            v103 = *(long *)(v93 + -8);
            if (v103) {
              v105 = *(unsigned long **)(v93 + -0x10);
              v89 = (long)v57 * 8;
              v212 = v273;
              v213 = v274;
              v106 = v105;
              do {
                v107 = &v106[1];
                v64 = (unsigned int *******)*v106;
                if (v56 <= v64) goto label_105e9c4e0;
                v55 = &v96[(long)v64 * 3];
                v94 = v55[2];
                if (v94) { // branch-flip
                  if (v57 <= v94)
                    v94 = v57;
                  if (v57) {
                    v55 = (unsigned int *******)v55[1];
                    if ((8 <= v94) && (&v99[(long)v94] <= v55 || &v55[(long)v94] <= v99)) {
                      v48 = (unsigned int ******)((unsigned long)v94 & 0xffffffffffffff8);
                      v47 = (unsigned long)v94 & 0xffffffffffffff8;
                      v108 = (char (*)[16])&v55[4];
                      v100 = &v99[4];
                      do {
                        v59 = ((unsigned char *)v100)[-0x1f];
                        v124 = ((unsigned char *)v100)[-0x1e];
                        v126 = ((unsigned char *)v100)[-0x1d];
                        v128 = ((unsigned char *)v100)[-0x1c];
                        v130 = ((unsigned char *)v100)[-0x1b];
                        v132 = ((unsigned char *)v100)[-0x1a];
                        v134 = ((unsigned char *)v100)[-0x19];
                        v136 = *(unsigned char *)&v100[-3];
                        v115 = ((unsigned char *)v100)[-0x17];
                        v116 = ((unsigned char *)v100)[-0x16];
                        v117 = ((unsigned char *)v100)[-0x15];
                        v118 = ((unsigned char *)v100)[-0x14];
                        v119 = ((unsigned char *)v100)[-0x13];
                        v120 = ((unsigned char *)v100)[-0x12];
                        v121 = ((unsigned char *)v100)[-0x11];
                        v122 = *(unsigned char *)&v100[-2];
                        v123 = ((unsigned char *)v100)[-0xf];
                        v125 = ((unsigned char *)v100)[-0xe];
                        v127 = ((unsigned char *)v100)[-0xd];
                        v129 = ((unsigned char *)v100)[-0xc];
                        v131 = ((unsigned char *)v100)[-0xb];
                        v133 = ((unsigned char *)v100)[-10];
                        v135 = ((unsigned char *)v100)[-9];
                        v137 = *(unsigned char *)&v100[-1];
                        v138 = ((unsigned char *)v100)[-7];
                        v139 = ((unsigned char *)v100)[-6];
                        v140 = ((unsigned char *)v100)[-5];
                        v141 = ((unsigned char *)v100)[-4];
                        v142 = ((unsigned char *)v100)[-3];
                        v143 = ((unsigned char *)v100)[-2];
                        v144 = ((unsigned char *)v100)[-1];
                        v102 = &v100[8];
                        v145 = *(unsigned char *)&v100[2];
                        v148 = ((unsigned char *)v100)[0x11];
                        v149 = ((unsigned char *)v100)[0x12];
                        v150 = ((unsigned char *)v100)[0x13];
                        v151 = ((unsigned char *)v100)[0x14];
                        v152 = ((unsigned char *)v100)[0x15];
                        v153 = ((unsigned char *)v100)[0x16];
                        v154 = ((unsigned char *)v100)[0x17];
                        v155 = *(unsigned char *)&v100[3];
                        v156 = ((unsigned char *)v100)[0x19];
                        v157 = ((unsigned char *)v100)[0x1a];
                        v158 = ((unsigned char *)v100)[0x1b];
                        v159 = ((unsigned char *)v100)[0x1c];
                        v160 = ((unsigned char *)v100)[0x1d];
                        v161 = ((unsigned char *)v100)[0x1e];
                        v162 = ((unsigned char *)v100)[0x1f];
                        v163 = ((unsigned char *)v108[-2])[1];
                        v164 = ((unsigned char *)v108[-2])[2];
                        v165 = ((unsigned char *)v108[-2])[3];
                        v166 = ((unsigned char *)v108[-2])[4];
                        v167 = ((unsigned char *)v108[-2])[5];
                        v168 = ((unsigned char *)v108[-2])[6];
                        v169 = ((unsigned char *)v108[-2])[7];
                        v170 = ((unsigned char *)v108[-2])[8];
                        v171 = ((unsigned char *)v108[-2])[9];
                        v172 = ((unsigned char *)v108[-2])[10];
                        v173 = ((unsigned char *)v108[-2])[0xb];
                        v174 = ((unsigned char *)v108[-2])[0xc];
                        v175 = ((unsigned char *)v108[-2])[0xd];
                        v176 = ((unsigned char *)v108[-2])[0xe];
                        v177 = ((unsigned char *)v108[-2])[0xf];
                        v178 = v108[-1][0];
                        v179 = ((unsigned char *)v108[-1])[1];
                        v180 = ((unsigned char *)v108[-1])[2];
                        v181 = ((unsigned char *)v108[-1])[3];
                        v182 = ((unsigned char *)v108[-1])[4];
                        v183 = ((unsigned char *)v108[-1])[5];
                        v184 = ((unsigned char *)v108[-1])[6];
                        v185 = ((unsigned char *)v108[-1])[7];
                        v186 = ((unsigned char *)v108[-1])[8];
                        v187 = ((unsigned char *)v108[-1])[9];
                        v188 = ((unsigned char *)v108[-1])[10];
                        v189 = ((unsigned char *)v108[-1])[0xb];
                        v190 = ((unsigned char *)v108[-1])[0xc];
                        v191 = ((unsigned char *)v108[-1])[0xd];
                        v192 = ((unsigned char *)v108[-1])[0xe];
                        v193 = ((unsigned char *)v108[-1])[0xf];
                        v194 = v108[1][0];
                        v195 = ((unsigned char *)v108[1])[1];
                        v196 = ((unsigned char *)v108[1])[2];
                        v197 = ((unsigned char *)v108[1])[3];
                        v198 = ((unsigned char *)v108[1])[4];
                        v199 = ((unsigned char *)v108[1])[5];
                        v200 = ((unsigned char *)v108[1])[6];
                        v201 = ((unsigned char *)v108[1])[7];
                        v202 = ((unsigned char *)v108[1])[8];
                        v203 = ((unsigned char *)v108[1])[9];
                        v204 = ((unsigned char *)v108[1])[10];
                        v205 = ((unsigned char *)v108[1])[0xb];
                        v206 = ((unsigned char *)v108[1])[0xc];
                        v207 = ((unsigned char *)v108[1])[0xd];
                        v208 = ((unsigned char *)v108[1])[0xe];
                        v209 = ((unsigned char *)v108[1])[0xf];
                        v146[0] = (*v108)[0] & *(unsigned char *)v100;
                        v146[1] = ((unsigned char *)*v108)[1] & ((unsigned char *)v100)[1];
                        v146[2] = ((unsigned char *)*v108)[2] & ((unsigned char *)v100)[2];
                        v146[3] = ((unsigned char *)*v108)[3] & ((unsigned char *)v100)[3];
                        v146[4] = ((unsigned char *)*v108)[4] & ((unsigned char *)v100)[4];
                        v146[5] = ((unsigned char *)*v108)[5] & ((unsigned char *)v100)[5];
                        v146[6] = ((unsigned char *)*v108)[6] & ((unsigned char *)v100)[6];
                        v146[7] = ((unsigned char *)*v108)[7] & ((unsigned char *)v100)[7];
                        v146[8] = ((unsigned char *)*v108)[8] & *(unsigned char *)&v100[1];
                        v146[9] = ((unsigned char *)*v108)[9] & ((unsigned char *)v100)[9];
                        v146[10] = ((unsigned char *)*v108)[10] & ((unsigned char *)v100)[10];
                        v146[0xb] = ((unsigned char *)*v108)[0xb] & ((unsigned char *)v100)[0xb];
                        v146[0xc] = ((unsigned char *)*v108)[0xc] & ((unsigned char *)v100)[0xc];
                        v146[0xd] = ((unsigned char *)*v108)[0xd] & ((unsigned char *)v100)[0xd];
                        v146[0xe] = ((unsigned char *)*v108)[0xe] & ((unsigned char *)v100)[0xe];
                        v146[0xf] = ((unsigned char *)*v108)[0xf] & ((unsigned char *)v100)[0xf];
                        v108[-2][0] = v108[-2][0] & *(unsigned char *)&v100[-4];
                        ((unsigned char *)v108[-2])[1] = v163 & v59;
                        ((unsigned char *)v108[-2])[2] = v164 & v124;
                        ((unsigned char *)v108[-2])[3] = v165 & v126;
                        ((unsigned char *)v108[-2])[4] = v166 & v128;
                        ((unsigned char *)v108[-2])[5] = v167 & v130;
                        ((unsigned char *)v108[-2])[6] = v168 & v132;
                        ((unsigned char *)v108[-2])[7] = v169 & v134;
                        ((unsigned char *)v108[-2])[8] = v170 & v136;
                        ((unsigned char *)v108[-2])[9] = v171 & v115;
                        ((unsigned char *)v108[-2])[10] = v172 & v116;
                        ((unsigned char *)v108[-2])[0xb] = v173 & v117;
                        ((unsigned char *)v108[-2])[0xc] = v174 & v118;
                        ((unsigned char *)v108[-2])[0xd] = v175 & v119;
                        ((unsigned char *)v108[-2])[0xe] = v176 & v120;
                        ((unsigned char *)v108[-2])[0xf] = v177 & v121;
                        v108[-1][0] = v178 & v122;
                        ((unsigned char *)v108[-1])[1] = v179 & v123;
                        ((unsigned char *)v108[-1])[2] = v180 & v125;
                        ((unsigned char *)v108[-1])[3] = v181 & v127;
                        ((unsigned char *)v108[-1])[4] = v182 & v129;
                        ((unsigned char *)v108[-1])[5] = v183 & v131;
                        ((unsigned char *)v108[-1])[6] = v184 & v133;
                        ((unsigned char *)v108[-1])[7] = v185 & v135;
                        ((unsigned char *)v108[-1])[8] = v186 & v137;
                        ((unsigned char *)v108[-1])[9] = v187 & v138;
                        ((unsigned char *)v108[-1])[10] = v188 & v139;
                        ((unsigned char *)v108[-1])[0xb] = v189 & v140;
                        ((unsigned char *)v108[-1])[0xc] = v190 & v141;
                        ((unsigned char *)v108[-1])[0xd] = v191 & v142;
                        ((unsigned char *)v108[-1])[0xe] = v192 & v143;
                        ((unsigned char *)v108[-1])[0xf] = v193 & v144;
                        v83 = &v108[4];
                        *v108 = *(unsigned __int128 *)v146;
                        v108[1][0] = v194 & v145;
                        ((unsigned char *)v108[1])[1] = v195 & v148;
                        ((unsigned char *)v108[1])[2] = v196 & v149;
                        ((unsigned char *)v108[1])[3] = v197 & v150;
                        ((unsigned char *)v108[1])[4] = v198 & v151;
                        ((unsigned char *)v108[1])[5] = v199 & v152;
                        ((unsigned char *)v108[1])[6] = v200 & v153;
                        ((unsigned char *)v108[1])[7] = v201 & v154;
                        ((unsigned char *)v108[1])[8] = v202 & v155;
                        ((unsigned char *)v108[1])[9] = v203 & v156;
                        ((unsigned char *)v108[1])[10] = v204 & v157;
                        ((unsigned char *)v108[1])[0xb] = v205 & v158;
                        ((unsigned char *)v108[1])[0xc] = v206 & v159;
                        ((unsigned char *)v108[1])[0xd] = v207 & v160;
                        ((unsigned char *)v108[1])[0xe] = v208 & v161;
                        ((unsigned char *)v108[1])[0xf] = v209 & v162;
                        v47 -= 8;
                        v108 = v83;
                        v100 = v102;
                      } while (v47);
                      if (v94 == v48) goto label_105e9b9e0;
                    }
                    else {
                      v48 = NULL;
                    }
                    v93 = (long)v94 - (long)v48;
                    v55 = &v55[(long)v48];
                    v100 = &v99[(long)v48];
                    do {
                      v62 = &v100[1];
                      v102 = &v55[1];
                      *v55 = (unsigned int ******)((unsigned long)*v55 & (unsigned long)*v100);
                      v93 -= 1;
                      v55 = v102;
                      v100 = v62;
                    } while (v93);
                  }
                }
                else {
                  v100 = v56;
                  if ((unsigned long)v57 & 0xe000000000000000 || 0x7ffffffffffffff8 < v89) {
                    v98 = NULL;
label_105e9bf2c:
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v98,v89);
                    v56 = v100;
                    goto label_105e9bf38;
                  }
                  if (v89) { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v48 = (unsigned int ******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v89,8);
                    if (!v48) goto label_105e9bf2c;
                    v94 = v57;
                  }
                  else {
                    v48 = (unsigned int ******)0x8;
                    v94 = NULL;
                  }
                  if (v57)
                    memcpy(v48,v99,v89);
                  if (*v55)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55[1],(long)*v55 << 3,8);
                  *v55 = v94;
                  v55[1] = v48;
                  v55[2] = v57;
                }
label_105e9b9e0:
                v93 = v306;
                v55 = v260;
                if (v260 <= v64) goto label_105e9c4f4;
                *(long *)(v259 + (long)v64 * 8) = *(long *)(v259 + (long)v64 * 8) + -1;
                if (v260 <= v64) goto label_105e9c504;
                if (!*(long *)(v259 + (long)v64 * 8)) {
                  if (v61 <= v64) goto label_105e9c53c;
                  *(unsigned char *)((long)v109 + (long)v64) = 1;
                  if (v306 == v34)
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v34);
                  v305[v93] = (unsigned int ******)v64;
                  v306 = v93 + 1;
                }
                v106 = v107;
              } while (v107 != &v105[v103]);
              if (v306) {
                v55 = v305;
label_105e9bccc:
                v64 = &v55[1];
                v55 = (unsigned int *******)*v55;
                if (v55 < v56) {
                  v102 = NULL;
                  v94 = (unsigned int ******)((unsigned long)v55 >> 6);
                  v100 = &v96[2];
                  while( true ) {
                    if (((v55 != v102) && ((unsigned int ******)((unsigned long)v102 >> 6) < v96[(long)v55 * 3 + 2])) && ((unsigned long)v96[(long)v55 * 3 + 1][(long)(unsigned int ******)((unsigned long)v102 >> 6)] >> ((unsigned long)v102 & 0x3f) & 1)) {
                      if (v61 <= v102) goto label_105e9c58c;
                      if (*(unsigned char *)((long)v109 + (long)v102) != 1) goto label_105e9bd60;
                      if (v56 <= v102) goto label_105e9c5a0;
                      if ((*v100 <= v94) || (!((unsigned long)v100[-1][(long)v94] >> ((unsigned long)v55 & 0x3f) & 1))) goto label_105e9bd60;
                    }
                    v102 = (unsigned int *******)((long)v102 + 1);
                    v100 = &v100[3];
                    if (v61 == v102) {
                      v64 = NULL;
                      v95 = v64;
                      if (!v55) goto label_105e9c2a4;
                      v100 = &v96[2];
                      goto label_105e9c014;
                    }
                  }
                }
                if (v55 || (unsigned int *******)((long)v55 + 1) != v61) {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v55,v213,0x10993c480); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v95 = NULL;
                goto label_105e9c2a4;
              }
label_105e9bd68:
              v55 = v56;
              if (v34) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v305,v34 << 3,8);
                v55 = v56;
              }
            }
          }
          else {
label_105e9b700:
            v34 = 0;
            v305 = (unsigned int *******)0x8;
            v306 = 0;
          }
          v220 = (unsigned int *******)((long)v220 + 1);
          if ((unsigned long)a6 & 1) { // branch-flip
            v89 = (long)a7 - (long)v220;
            if (a7 < v220 || !v89) {
              a0[1] = NULL;
              *(unsigned int *)a0 = 0xffffffff;
              goto label_105e9c300;
            }
            if (0x200 <= v89)
              v89 = 0x200;
          }
          else {
            v89 = 0x200;
          }
          v93 = 8;
          v56 = v55;
          if (v246 == 2) {
            v56 = (unsigned int *******)v16[0xe];
            __RINvMs6_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_21HistoryAncestryReader7parentsNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v13,v27,&a1[0x11],v56,CONCAT71(v249,v248),CONCAT35(v252,CONCAT41(v251,v250)),v95,v89);
            if (v13 != 0xffffffff) { // branch-flip
              v287 = (unsigned int)(CONCAT17(v225,CONCAT25(v224,CONCAT14(v223,v13))) >> 0x20);
              v25 = v13;
              v290 = v229;
              v289 = v228;
              v288 = v227;
              v36 = v226;
              v292 = (char)((undefined3)v231 >> 0x10);
              v291 = (undefined6)(CONCAT35(v231,v230) >> 8);
              v17 = (char)v230;
              v295 = v232;
              v294 = (unsigned int)((undefined5)v19 >> 8);
              v293 = (unsigned char)v19;
              v32 = (unsigned int *******)CONCAT35(v234,v233);
              memcpy(&v4[8],&v235,5);
              *(unsigned long *)v4 = (unsigned long)v32;
              memcpy(&v4[0xd],&v236,3);
              v297 = (unsigned int ******)CONCAT35(v237,v20);
              v298 = (unsigned int *******)CONCAT35(v239,v238);
              v296 = SUB168(*(unsigned __int128 *)v4,8);
              v299 = (unsigned int *******)CONCAT44(v241,v240);
              v98 = (unsigned int *******)CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226)));
              v55 = (unsigned int *******)CONCAT17(v292,CONCAT61(v291,v17));
              v94 = (unsigned int ******)CONCAT35(v232,v19);
              if (v13 != 0xffffffff) {
                a0[4] = (unsigned int ******)v32;
                a0[5] = (unsigned int ******)v296;
                a0[6] = v297;
                a0[7] = (unsigned int ******)v298;
                a0[8] = (unsigned int ******)v299;
                *(unsigned int *)a0 = v13;
                ((unsigned int *)a0)[1] = v287;
                a0[1] = (unsigned int ******)v98;
                a0[2] = (unsigned int ******)v55;
                a0[3] = v94;
                goto label_105e9c300;
              }
            }
            else {
              v103 = CONCAT17(v229,CONCAT25(v228,CONCAT14(v227,v226)));
              if (v103 != -1) { // branch-flip
                v31 = (unsigned int *******)CONCAT35(v231,v230);
                v75 = CONCAT35(v232,v19);
              }
              else {
                v75 = 0;
                v103 = 0;
                v31 = (unsigned int *******)0x8;
              }
              v41 = (undefined7)((unsigned long)v31 >> 8);
              v300 = (unsigned char)v31;
              v302 = (undefined7)((unsigned long)v103 >> 8);
              v301 = (char)v103;
              v304 = (undefined7)((unsigned long)&v31[v75 * 2] >> 8);
              v303 = (unsigned char)&v31[v75 * 2];
              __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterNtB15_18StoredDeltaBatchIdENcNtB13_5Known0EE9from_iterB19_(&v36,&v31);
              v98 = (unsigned int *******)CONCAT17(v290,CONCAT25(v289,CONCAT14(v288,v36)));
              v55 = (unsigned int *******)CONCAT17(v292,CONCAT61(v291,v17));
              v94 = (unsigned int ******)CONCAT35(v295,CONCAT41(v294,v293));
            }
            if (v94) {
              v212 = &v55[(long)v94 * 4];
              v213 = (unsigned int *******)((long)v57 * 8);
              v64 = v55;
              do {
                if (*(unsigned char *)&v64[1] == 0xff) break;
                v281 = (unsigned long)*v64 >> 0x20;
                v38 = SUB84(*v64,0);
                v284 = SUB168(*(char (*)[16])((long)v64 + 9),7);
                v283 = SUB167(*(char (*)[16])((long)v64 + 9),0);
                v286 = (undefined7)((unsigned long)v64[3] >> 8);
                v285 = (unsigned char)v64[3];
                v282 = *(unsigned char *)&v64[1];
                __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtBb_3vec3VecyEE5entryB1d_(&v25,v40,&v38);
                if ((char)v36 != '\xff') { // branch-flip
                  v19 = CONCAT41(v294,v293);
                  v225 = (char)((unsigned int)v287 >> 0x18);
                  v224 = (unsigned short)((unsigned int)v287 >> 8);
                  v223 = v287;
                  v13 = v25;
                  v229 = v290;
                  v228 = v289;
                  v227 = v288;
                  v226 = v36;
                  v231 = (undefined3)(CONCAT17(v292,CONCAT61(v291,v17)) >> 0x28);
                  v230 = (undefined5)CONCAT61(v291,v17);
                  v232 = v295;
                  v236 = (undefined3)((unsigned long)v296 >> 0x28);
                  v235 = SUB85(v296,0);
                  v234 = (undefined3)((unsigned long)v32 >> 0x28);
                  v233 = SUB85(v32,0);
                  v239 = (undefined3)((unsigned long)v298 >> 0x28);
                  v238 = SUB85(v298,0);
                  v237 = (undefined3)((unsigned long)v297 >> 0x28);
                  v20 = SUB85(v297,0);
                  if ((unsigned long)v57 & 0xe000000000000000 || (unsigned int *******)0x7ffffffffffffff8 < v213) goto label_105e9bf38;
                  if (v213) { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v94 = (unsigned int ******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v213,8);
                    if (!v94) goto label_105e9bf40;
                    v35 = v57;
                  }
                  else {
                    v35 = NULL;
                    v94 = (unsigned int ******)0x8;
                  }
                  v308 = NULL;
                  v307 = v94;
                  if (v57) {
                    memcpy(v94,v99,(unsigned long)v213);
                    v308 = v57;
                  }
                  __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtBd_3vec3VecyEE12insert_entryB1p_(&v31,&v13,&v35);
                }
                else {
                  v103 = CONCAT17(v292,CONCAT61(v291,v17)) + (long)v32 * 0x18;
                  v48 = *(unsigned int *******)(v103 + 0x178);
                  v94 = v57;
                  if (v48 <= v57)
                    v94 = v48;
                  if (v94) {
                    v96 = *(unsigned int ********)(v103 + 0x170);
                    if ((8 <= v94) && (&v99[(long)v94] <= v96 || &v96[(long)v94] <= v99)) {
                      v48 = (unsigned int ******)((unsigned long)v94 & 0xfffffffffffffff8);
                      v89 = (unsigned long)v94 & 0xfffffffffffffff8;
                      v108 = (char (*)[16])&v96[4];
                      v100 = &v99[4];
                      do {
                        v59 = *(unsigned char *)&v100[-2];
                        v124 = ((unsigned char *)v100)[-0xf];
                        v126 = ((unsigned char *)v100)[-0xe];
                        v128 = ((unsigned char *)v100)[-0xd];
                        v130 = ((unsigned char *)v100)[-0xc];
                        v132 = ((unsigned char *)v100)[-0xb];
                        v134 = ((unsigned char *)v100)[-10];
                        v136 = ((unsigned char *)v100)[-9];
                        v115 = *(unsigned char *)&v100[-1];
                        v116 = ((unsigned char *)v100)[-7];
                        v117 = ((unsigned char *)v100)[-6];
                        v118 = ((unsigned char *)v100)[-5];
                        v119 = ((unsigned char *)v100)[-4];
                        v120 = ((unsigned char *)v100)[-3];
                        v121 = ((unsigned char *)v100)[-2];
                        v122 = ((unsigned char *)v100)[-1];
                        v102 = &v100[8];
                        v123 = *(unsigned char *)&v100[2];
                        v125 = ((unsigned char *)v100)[0x11];
                        v127 = ((unsigned char *)v100)[0x12];
                        v129 = ((unsigned char *)v100)[0x13];
                        v131 = ((unsigned char *)v100)[0x14];
                        v133 = ((unsigned char *)v100)[0x15];
                        v135 = ((unsigned char *)v100)[0x16];
                        v137 = ((unsigned char *)v100)[0x17];
                        v138 = *(unsigned char *)&v100[3];
                        v139 = ((unsigned char *)v100)[0x19];
                        v140 = ((unsigned char *)v100)[0x1a];
                        v141 = ((unsigned char *)v100)[0x1b];
                        v142 = ((unsigned char *)v100)[0x1c];
                        v143 = ((unsigned char *)v100)[0x1d];
                        v144 = ((unsigned char *)v100)[0x1e];
                        v145 = ((unsigned char *)v100)[0x1f];
                        v148 = v108[-1][0];
                        v149 = ((unsigned char *)v108[-1])[1];
                        v150 = ((unsigned char *)v108[-1])[2];
                        v151 = ((unsigned char *)v108[-1])[3];
                        v152 = ((unsigned char *)v108[-1])[4];
                        v153 = ((unsigned char *)v108[-1])[5];
                        v154 = ((unsigned char *)v108[-1])[6];
                        v155 = ((unsigned char *)v108[-1])[7];
                        v156 = ((unsigned char *)v108[-1])[8];
                        v157 = ((unsigned char *)v108[-1])[9];
                        v158 = ((unsigned char *)v108[-1])[10];
                        v159 = ((unsigned char *)v108[-1])[0xb];
                        v160 = ((unsigned char *)v108[-1])[0xc];
                        v161 = ((unsigned char *)v108[-1])[0xd];
                        v162 = ((unsigned char *)v108[-1])[0xe];
                        v163 = ((unsigned char *)v108[-1])[0xf];
                        v164 = v108[1][0];
                        v165 = ((unsigned char *)v108[1])[1];
                        v166 = ((unsigned char *)v108[1])[2];
                        v167 = ((unsigned char *)v108[1])[3];
                        v168 = ((unsigned char *)v108[1])[4];
                        v169 = ((unsigned char *)v108[1])[5];
                        v170 = ((unsigned char *)v108[1])[6];
                        v171 = ((unsigned char *)v108[1])[7];
                        v172 = ((unsigned char *)v108[1])[8];
                        v173 = ((unsigned char *)v108[1])[9];
                        v174 = ((unsigned char *)v108[1])[10];
                        v175 = ((unsigned char *)v108[1])[0xb];
                        v176 = ((unsigned char *)v108[1])[0xc];
                        v177 = ((unsigned char *)v108[1])[0xd];
                        v178 = ((unsigned char *)v108[1])[0xe];
                        v179 = ((unsigned char *)v108[1])[0xf];
                        v110[0] = v108[-2][0] | *(unsigned char *)&v100[-4];
                        v110[1] = ((unsigned char *)v108[-2])[1] | ((unsigned char *)v100)[-0x1f];
                        v110[2] = ((unsigned char *)v108[-2])[2] | ((unsigned char *)v100)[-0x1e];
                        v110[3] = ((unsigned char *)v108[-2])[3] | ((unsigned char *)v100)[-0x1d];
                        v110[4] = ((unsigned char *)v108[-2])[4] | ((unsigned char *)v100)[-0x1c];
                        v110[5] = ((unsigned char *)v108[-2])[5] | ((unsigned char *)v100)[-0x1b];
                        v110[6] = ((unsigned char *)v108[-2])[6] | ((unsigned char *)v100)[-0x1a];
                        v110[7] = ((unsigned char *)v108[-2])[7] | ((unsigned char *)v100)[-0x19];
                        v110[8] = ((unsigned char *)v108[-2])[8] | *(unsigned char *)&v100[-3];
                        v110[9] = ((unsigned char *)v108[-2])[9] | ((unsigned char *)v100)[-0x17];
                        v110[10] = ((unsigned char *)v108[-2])[10] | ((unsigned char *)v100)[-0x16];
                        v110[0xb] = ((unsigned char *)v108[-2])[0xb] | ((unsigned char *)v100)[-0x15];
                        v110[0xc] = ((unsigned char *)v108[-2])[0xc] | ((unsigned char *)v100)[-0x14];
                        v110[0xd] = ((unsigned char *)v108[-2])[0xd] | ((unsigned char *)v100)[-0x13];
                        v110[0xe] = ((unsigned char *)v108[-2])[0xe] | ((unsigned char *)v100)[-0x12];
                        v110[0xf] = ((unsigned char *)v108[-2])[0xf] | ((unsigned char *)v100)[-0x11];
                        v147[0] = (*v108)[0] | *(unsigned char *)v100;
                        v147[1] = ((unsigned char *)*v108)[1] | ((unsigned char *)v100)[1];
                        v147[2] = ((unsigned char *)*v108)[2] | ((unsigned char *)v100)[2];
                        v147[3] = ((unsigned char *)*v108)[3] | ((unsigned char *)v100)[3];
                        v147[4] = ((unsigned char *)*v108)[4] | ((unsigned char *)v100)[4];
                        v147[5] = ((unsigned char *)*v108)[5] | ((unsigned char *)v100)[5];
                        v147[6] = ((unsigned char *)*v108)[6] | ((unsigned char *)v100)[6];
                        v147[7] = ((unsigned char *)*v108)[7] | ((unsigned char *)v100)[7];
                        v147[8] = ((unsigned char *)*v108)[8] | *(unsigned char *)&v100[1];
                        v147[9] = ((unsigned char *)*v108)[9] | ((unsigned char *)v100)[9];
                        v147[10] = ((unsigned char *)*v108)[10] | ((unsigned char *)v100)[10];
                        v147[0xb] = ((unsigned char *)*v108)[0xb] | ((unsigned char *)v100)[0xb];
                        v147[0xc] = ((unsigned char *)*v108)[0xc] | ((unsigned char *)v100)[0xc];
                        v147[0xd] = ((unsigned char *)*v108)[0xd] | ((unsigned char *)v100)[0xd];
                        v147[0xe] = ((unsigned char *)*v108)[0xe] | ((unsigned char *)v100)[0xe];
                        v147[0xf] = ((unsigned char *)*v108)[0xf] | ((unsigned char *)v100)[0xf];
                        v108[-2] = *(unsigned __int128 *)v110;
                        v108[-1][0] = v148 | v59;
                        ((unsigned char *)v108[-1])[1] = v149 | v124;
                        ((unsigned char *)v108[-1])[2] = v150 | v126;
                        ((unsigned char *)v108[-1])[3] = v151 | v128;
                        ((unsigned char *)v108[-1])[4] = v152 | v130;
                        ((unsigned char *)v108[-1])[5] = v153 | v132;
                        ((unsigned char *)v108[-1])[6] = v154 | v134;
                        ((unsigned char *)v108[-1])[7] = v155 | v136;
                        ((unsigned char *)v108[-1])[8] = v156 | v115;
                        ((unsigned char *)v108[-1])[9] = v157 | v116;
                        ((unsigned char *)v108[-1])[10] = v158 | v117;
                        ((unsigned char *)v108[-1])[0xb] = v159 | v118;
                        ((unsigned char *)v108[-1])[0xc] = v160 | v119;
                        ((unsigned char *)v108[-1])[0xd] = v161 | v120;
                        ((unsigned char *)v108[-1])[0xe] = v162 | v121;
                        ((unsigned char *)v108[-1])[0xf] = v163 | v122;
                        v83 = &v108[4];
                        *v108 = *(unsigned __int128 *)v147;
                        v108[1][0] = v164 | v123;
                        ((unsigned char *)v108[1])[1] = v165 | v125;
                        ((unsigned char *)v108[1])[2] = v166 | v127;
                        ((unsigned char *)v108[1])[3] = v167 | v129;
                        ((unsigned char *)v108[1])[4] = v168 | v131;
                        ((unsigned char *)v108[1])[5] = v169 | v133;
                        ((unsigned char *)v108[1])[6] = v170 | v135;
                        ((unsigned char *)v108[1])[7] = v171 | v137;
                        ((unsigned char *)v108[1])[8] = v172 | v138;
                        ((unsigned char *)v108[1])[9] = v173 | v139;
                        ((unsigned char *)v108[1])[10] = v174 | v140;
                        ((unsigned char *)v108[1])[0xb] = v175 | v141;
                        ((unsigned char *)v108[1])[0xc] = v176 | v142;
                        ((unsigned char *)v108[1])[0xd] = v177 | v143;
                        ((unsigned char *)v108[1])[0xe] = v178 | v144;
                        ((unsigned char *)v108[1])[0xf] = v179 | v145;
                        v89 -= 8;
                        v108 = v83;
                        v100 = v102;
                      } while (v89);
                      if (v94 == v48) goto label_105e9bc48;
                    }
                    else {
                      v48 = NULL;
                    }
                    v103 = (long)v94 - (long)v48;
                    v96 = &v96[(long)v48];
                    v100 = &v99[(long)v48];
                    do {
                      v62 = &v100[1];
                      v102 = &v96[1];
                      *v96 = (unsigned int ******)((unsigned long)*v96 | (unsigned long)*v100);
                      v103 -= 1;
                      v96 = v102;
                      v100 = v62;
                    } while (v103);
                  }
                }
label_105e9bc48:
                v64 = &v64[4];
              } while (v64 != v212);
            }
            if (v98)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,(long)v98 << 5,8);
          }
          v55 = v56;
          if (v43) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v43 << 3,8);
            v55 = v56;
          }
          __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBb_3vec3VecyEE8pop_lastB1b_(&v18,v40);
          v98 = (unsigned int *******)0x8;
        } while (v269 != -1);
      }
      v96 = v273;
      v95 = NULL;
      v64 = v109;
      do {
        v100 = (unsigned int *******)((long)v64 + 1);
        if (*(unsigned char *)v64 & 1) {
          v64 = v61;
          v56 = v55;
          if (v95 < v274) {
            v62 = NULL;
            v102 = &v273[2];
            while( true ) {
              if (v95 != v62) {
                if (v61 <= v62) goto label_105e9c488;
                if (((*(unsigned char *)((long)v109 + (long)v62) == 1) && ((unsigned int ******)((unsigned long)v62 >> 6) < v273[(long)v95 * 3 + 2])) && ((unsigned long)v273[(long)v95 * 3 + 1][(long)(unsigned int ******)((unsigned long)v62 >> 6)] >> ((unsigned long)v62 & 0x3f) & 1)) {
                  v52 = v274;
                  if (v274 <= v62) goto label_105e9c4d0;
                  if ((*v102 <= (unsigned int ******)((unsigned long)v95 >> 6)) || (!((unsigned long)v102[-1][(long)(unsigned int ******)((unsigned long)v95 >> 6)] >> ((unsigned long)v95 & 0x3f) & 1))) goto label_105e9be7c;
                }
              }
              v62 = (unsigned int *******)((long)v62 + 1);
              v102 = &v102[3];
              if (v61 == v62) goto label_105e9c228;
            }
          }
          v62 = NULL;
          goto label_105e9c204;
        }
label_105e9be7c:
        v95 = (unsigned int *******)((long)v95 + 1);
        v64 = v100;
      } while (v100 != (unsigned int *******)((long)v109 + (long)v61));
      a0[1] = v85;
      a0[2] = v60;
      *(unsigned int *)a0 = 0xffffffff;
      if (v214)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v214,1);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecIBw_jEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v39);
      if (v39)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96,(long)v39 * 0x18,8);
      __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtB8_3vec3VecyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(v40);
      if (v28)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v259,(long)v28 << 3,8);
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtCshxvaOLs88l5_5alloc3vec3VecjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(&v29);
    }
    else {
label_105e9a140:
      v60 = NULL;
      v43 = 8;
label_105e9a1f4:
      *(unsigned int *******)((long)a0 + v43) = v60;
      *(unsigned int *)a0 = 0xffffffff;
      if (v220)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v257,(long)v220 << 5,8);
    }
    goto label_105e9a214;
  }
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecIBL_NtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2i_5slice4iter4IterNtB10_14HistoryVersionENCNvXsd_NtNtB12_7storage7backendINtB3T_20SqliteStorageBackendNtNtB3V_19rusqlite_connection18RusqliteConnectionENtB3T_14StorageBackend33history_nearest_reachable_version0EE9from_iterB12_(&v14,a4,&a4[(long)a5 * 5]);
  v98 = v222;
  v99 = v221;
  v93 = (long)v222 * 0x18;
  v55 = &v221[(long)v222 * 3];
  v229 = (char)((unsigned long)v55 >> 0x38);
  v228 = (unsigned short)((unsigned long)v55 >> 0x28);
  v227 = (unsigned long)v55 >> 0x20;
  v226 = (unsigned int)v55;
  v234 = 0;
  v233 = 0;
  v43 = v93;
  v55 = v221;
  do {
    v64 = v55;
    if (!v43) {
      v37 = NULL;
      goto label_105e99fd0;
    }
    v55 = &v64[3];
    v43 -= 0x18;
  } while (!v64[2]);
  v60 = v64[1];
  v231 = (undefined3)((unsigned long)&v60[4] >> 0x28);
  v230 = SUB85(&v60[4],0);
  v232 = (undefined3)((unsigned long)&v60[(long)v64[2] * 4] >> 0x28);
  v19 = SUB85(&v60[(long)v64[2] * 4],0);
  v225 = (char)((unsigned long)v55 >> 0x38);
  v224 = (unsigned short)((unsigned long)v55 >> 0x28);
  v223 = (unsigned long)v55 >> 0x20;
  v13 = (unsigned int)v55;
  v37 = (unsigned int *******)__RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_7flatten7FlattenINtNtNtBc_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEEENCNvXsd_NtNtB2m_7storage7backendINtB3f_20SqliteStorageBackendNtNtB3h_19rusqlite_connection18RusqliteConnectionENtB3f_14StorageBackend33history_nearest_reachable_versions_0ENtNtNtBa_6traits8iterator8Iterator4foldyNCINvNvB5T_6min_by4foldyNvYyNtNtBc_3cmp3Ord3cmpE0EB2m_(&v13,*v60);
label_105e99fd0:
  v218 = (unsigned int *******)a3[1];
  v95 = (unsigned int *******)*a3;
  if (a3[4] <= (unsigned int *******)0x1) {
    v218 = (unsigned int *******)a3[4];
    v95 = a3;
  }
  a1 = &a1[0x11];
  v225 = (char)((unsigned long)a1 >> 0x38);
  v224 = (unsigned short)((unsigned long)a1 >> 0x28);
  v223 = (unsigned long)a1 >> 0x20;
  v13 = (unsigned int)a1;
  v229 = 0;
  v228 = 0;
  v227 = 1;
  v226 = 0x993e048;
  v231 = (undefined3)((unsigned long)&v16[2] >> 0x28);
  v230 = SUB85(&v16[2],0);
  v232 = 0;
  v19 = 0;
  v244 = 0;
  v236 = 0;
  v235 = 0;
  v237 = 0;
  v20 = 0;
  v241 = 0;
  v240 = 0;
  v21[0] = 0;
  v242 = 0;
  v22[0] = 0;
  v243 = 0;
  v23[0] = 0;
  if (v98) {
    v60 = NULL;
    v56 = &v99[(long)v98 * 3];
    v85 = (unsigned int ******)0x1;
    v96 = &v95[(long)v218 * 4];
    v55 = &v99[2];
    v43 = v93;
    do {
      v64 = &v55[3];
      if (!*v55) goto label_105e9a054;
      v60 = (unsigned int ******)((long)v60 + 1);
      v43 -= 0x18;
      v55 = v64;
    } while (v43);
    v85 = NULL;
label_105e9a054:
    v55 = v99;
    do {
      if (!v93) {
        a0[1] = v85;
        a0[2] = v60;
        goto label_105e9a164;
      }
      v64 = &v55[2];
      v55 = &v55[3];
      v93 -= 0x18;
    } while (!*v64);
    if ((a6 == (unsigned int *******)0x1) && (!a7)) {
      a0[1] = NULL;
label_105e9a164:
      *(unsigned int *)a0 = 0xffffffff;
      goto label_105e9a16c;
    }
    *(unsigned __int128 *)v3 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
    v254 = SUB168(*(unsigned __int128 *)v3,8);
    v33 = SUB168(*(unsigned __int128 *)v3,0);
    memcpy(&v27,&dat_10993c138,0x10);
    memcpy(&v253,&dat_10993c148,0x10);
    v61 = (unsigned int *******)&v24;
    v55 = (unsigned int *******)0x8;
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(&v25,v98,0,8,8);
    v26 = (unsigned int *******)CONCAT17(v290,CONCAT25(v289,CONCAT14(v288,v36)));
    if (v25 & 1) {
      v64 = (unsigned int *******)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v26,CONCAT17(v292,CONCAT61(v291,v17)));
label_105e9c420:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v64,CONCAT35(v231,v230));
label_105e9c428:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v212,CONCAT17(v292,CONCAT61(v291,v17)));
      v96 = a3;
      v99 = a6;
label_105e9c434:
      a3 = v96;
      *(unsigned __int128 *)v3 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v214,CONCAT35(v231,v230));
      v94 = SUB168(*(unsigned __int128 *)v3,8);
      v48 = SUB168(*(unsigned __int128 *)v3,0);
label_105e9c440:
      v94 = (unsigned int ******)__RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v48,v94,0x10993c2f0);
label_105e9c44c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v94,v57,0x10993c2f0);
      v97 = v98;
      v64 = v61;
label_105e9c45c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a3);
      v62 = v68;
label_105e9c468:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v62,v220,0x10993c438);
      v98 = v97;
label_105e9c47c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v64);
      v56 = v55;
      v62 = v69;
label_105e9c488:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v62,v218,0x10993c438);
label_105e9c49c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v99,v64,0x10993c308);
      v96 = v49;
label_105e9c4b0:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v99,v96,0x10993c320);
      v96 = v50;
label_105e9c4c0:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v99,v96,0x10993c338);
      v52 = v51;
      v62 = v70;
label_105e9c4d0:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v62,v52,0x10993c468);
label_105e9c4e0:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v64,v56,0x10993c308);
      v55 = v53;
label_105e9c4f4:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v64,v55,0x10993c320);
      v55 = v54;
label_105e9c504:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v64,v55,0x10993c338);
label_105e9c514:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v99,v98,0x10993c350);
label_105e9c528:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v98,v98,0x10993c368);
label_105e9c53c:
      v61 = v64;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v61,v218,0x10993c350);
label_105e9c550:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v61,v61,0x10993c368);
      v102 = v76;
      v64 = v61;
label_105e9c564:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v102,v98,0x10993c498);
      v102 = v77;
      v61 = v64;
label_105e9c578:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v102,v61,0x10993c4b0);
      v102 = v78;
label_105e9c58c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v102,v61,0x10993c498);
      v102 = v79;
label_105e9c5a0:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v102,v56,0x10993c4b0);
      v55 = v71;
      v64 = v61;
label_105e9c5b4:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v55,v64,0x10993c480);
      v55 = v72;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v55,v213,0x10993c480);
    }
    a3 = NULL;
    v220 = v98;
    v61 = (unsigned int *******)((long)v98 + 0x3fU >> 6);
    v255 = CONCAT17(v292,CONCAT61(v291,v17));
    v256 = NULL;
    do {
      v64 = v256;
      v94 = v99[2];
      if (v256 == v26)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v26);
      *(unsigned int *******)(v255 + (long)v64 * 8) = v94;
      v256 = (unsigned int *******)((long)v64 + 1);
      if (v94) {
        v108 = (char (*)[16])v99[1];
        v83 = &v108[(long)v94 * 2];
        do {
          *(unsigned __int128 *)v3 = *v108;
          *(unsigned __int128 *)v113 = v108[1];
          v263 = SUB167(*(unsigned __int128 *)v3,9);
          v262 = SUB161(*(unsigned __int128 *)v3,8);
          v261 = SUB164(*(unsigned __int128 *)v3,4);
          v18 = SUB164(*(unsigned __int128 *)v3,0);
          v268 = SUB163(*(unsigned __int128 *)v113,0xd);
          v267 = SUB164(*(unsigned __int128 *)v113,9);
          v266 = SUB161(*(unsigned __int128 *)v113,8);
          v265 = SUB167(*(unsigned __int128 *)v113,1);
          v264 = SUB161(*(unsigned __int128 *)v113,0);
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtCshxvaOLs88l5_5alloc3vec3VecjENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB13_(&v25,v27,&v18);
          if ((char)v36 != '\x02') { // branch-flip
            v275._0_3_ = (undefined3)(CONCAT13(v290,CONCAT21(v289,v288)) >> 8);
            v29 = CONCAT13(v288,SUB43(v36,1));
            v94 = *v32;
            v48 = v32[1];
            v89 = (unsigned long)v48 & (unsigned long)v296;
            v43 = *(long *)((long)v94 + v89);
            v47 = CONCAT17(-(v43 < 0),CONCAT16(-((char)((unsigned long)v43 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v43 >> 8) < '\0'),-((char)v43 < '\0'))))))));
            if (!v47) {
              v43 = 8;
              do {
                v89 = v89 + v43 & (unsigned long)v48;
                v93 = *(long *)((long)v94 + v89);
                v47 = CONCAT17(-(v93 < 0),CONCAT16(-((char)((unsigned long)v93 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v93 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v93 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v93 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v93 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v93 >> 8) < '\0'),-((char)v93 < '\0'))))))));
                v43 += 8;
              } while (!v47);
            }
            v47 = (v47 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v47 & 0x5555555555555555) << 1;
            v47 = (v47 & 0xcccccccccccccccc) >> 2 | (v47 & 0x3333333333333333) << 2;
            v47 = (v47 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v47 & 0xf0f0f0f0f0f0f0f) << 4;
            v47 = (v47 & 0xff00ff00ff00ff00) >> 8 | (v47 & 0xff00ff00ff00ff) << 8;
            v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
            v47 = v89 + ((unsigned long)LZCOUNT(v47 >> 0x20 | v47 << 0x20) >> 3) & (unsigned long)v48;
            v89 = ((char *)v94)[v47];
            if ('\0' <= ((char *)v94)[v47]) {
              v112 = *v94;
              v89 = CONCAT17(-((long)v112 < 0),CONCAT16(-((char)((unsigned long)v112 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v112 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v112 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v112 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v112 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v112 >> 8) < '\0'),-((char)v112 < '\0'))))))));
              v89 = (v89 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v89 & 0x5555555555555555) << 1;
              v89 = (v89 & 0xcccccccccccccccc) >> 2 | (v89 & 0x3333333333333333) << 2;
              v89 = (v89 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v89 & 0xf0f0f0f0f0f0f0f) << 4;
              v89 = (v89 & 0xff00ff00ff00ff00) >> 8 | (v89 & 0xff00ff00ff00ff) << 8;
              v89 = (v89 & 0xffff0000ffff0000) >> 0x10 | (v89 & 0xffff0000ffff) << 0x10;
              v47 = (unsigned long)LZCOUNT(v89 >> 0x20 | v89 << 0x20) >> 3;
              v89 = ((unsigned char *)v94)[v47];
            }
            v59 = (unsigned long)v296 >> 0x38;
            ((unsigned char *)v94)[v47] = v59 >> 1;
            ((unsigned char *)v94)[(v47 - 8 & (unsigned long)v48) + 8] = v59 >> 1;
            v94 = &v94[v47 * -7];
            v94[-7] = (unsigned int *****)CONCAT44(v287,v25);
            *(char *)&v94[-6] = v36;
            *(unsigned int *)((long)v94 + -0x2f) = v29;
            ((unsigned int *)v94)[-0xb] = CONCAT31((undefined3)v275,v288);
            v94[-5] = (unsigned int *****)CONCAT17(v292,CONCAT61(v291,v17));
            v94[-4] = (unsigned int *****)CONCAT35(v295,CONCAT41(v294,v293));
            v94[-3] = NULL;
            v94[-2] = (unsigned int *****)0x8;
            v94[-1] = NULL;
            *(long *)v111 = (long)v32[2] - (v89 & 1);
            *(long *)&v111[8] = (long)v32[3] + 1;
            *(char (*)[16])&v32[2] = *(unsigned __int128 *)v111;
            v48 = &v94[-3];
            v109 = (unsigned int *******)v94[-1];
            if (v109 == (unsigned int *******)*v48) {
label_105e9a438:
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(v48);
            }
          }
          else {
            v94 = (unsigned int ******)CONCAT17(v292,CONCAT61(v291,v17));
            v48 = &v94[-3];
            v109 = (unsigned int *******)v94[-1];
            if (v109 == (unsigned int *******)*v48) goto label_105e9a438;
          }
          v108 = &v108[2];
          v94[-2][(long)v109] = (unsigned int ****)a3;
          v94[-1] = (unsigned int *****)((long)v109 + 1);
        } while (v108 != v83);
      }
      v64 = (unsigned int *******)&v24;
      v99 = &v99[3];
      a3 = (unsigned int *******)((long)a3 + 1);
    } while (v99 != v56);
    v15 = NULL;
    v258 = 0;
    if (v218) {
      a3 = (unsigned int *******)((long)v61 << 3);
label_105e9a844:
      v56 = v95;
      while( true ) {
        v99 = &v95[4];
        v95 = (unsigned int *******)*v95;
        if (v37 <= v95) {
          v59 = *(unsigned char *)&v56[1];
          v97 = (unsigned int *******)(unsigned long)v59;
          if (v59 != 2) goto label_105e9a874;
        }
        v95 = v99;
        v56 = v99;
        if (v99 == v96) break;
      }
    }
label_105e9aa1c:
    v287 = 0;
    v25 = 0;
    v290 = 0;
    v289 = 0;
    v288 = 0;
    v36 = 8;
    v292 = 0;
    v291 = 0;
    v17 = 0;
    __RINvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_elemINtB5_3VecjENtB3_12SpecFromElem9from_elemNtNtB7_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v28,&v25,v98);
    v96 = (unsigned int *******)&v25;
    v56 = (unsigned int *******)0x1;
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs3D23YHuNlAj_7deltadb(&v25,v98,1,1,1);
    v212 = (unsigned int *******)CONCAT17(v290,CONCAT25(v289,CONCAT14(v288,v36)));
    v55 = v56;
    v61 = v64;
    if (CONCAT44(v287,v25) == 1) goto label_105e9c428;
    v95 = v37;
    v217 = (unsigned int *******)CONCAT17(v292,CONCAT61(v291,v17));
    v218 = v37;
    v218 = v37;
    v218 = v37;
    v218 = v37;
    v218 = v37;
    v218 = v37;
    v218 = v37;
    __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBb_3vec3VecyEE8pop_lastB1b_(&v18,&v15);
    if (v269 != -1) {
      v219 = NULL;
      v213 = (unsigned int *******)0x8;
label_105e9aaac:
      v61 = (unsigned int *******)&v24;
      *(unsigned long *)&v40[8] = (unsigned long)v270;
      *(unsigned long *)v40 = v269;
      v272 = v271;
      if (*(unsigned long *)&v253[8]) {
        v47 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEB1J_(&v33,&v18);
        v43 = 0;
        a3 = (unsigned int *******)*(unsigned long *)v27;
        v114 = *(unsigned long *)&v27[8];
        v59 = v47 >> 0x39;
        v47 &= *(unsigned long *)&v27[8];
        v210 = *(unsigned long *)(*(unsigned long *)v27 + v47);
        v89 = CONCAT17(-((unsigned char)((unsigned long)v210 >> 0x38) == v59),CONCAT16(-((unsigned char)((unsigned long)v210 >> 0x30) == v59),CONCAT15(-((unsigned char)((unsigned long)v210 >> 0x28) == v59),CONCAT14(-((unsigned char)((unsigned long)v210 >> 0x20) == v59),CONCAT13(-((unsigned char)((unsigned long)v210 >> 0x18) == v59),CONCAT12(-((unsigned char)((unsigned long)v210 >> 0x10) == v59),CONCAT11(-((unsigned char)((unsigned long)v210 >> 8) == v59),-((unsigned char)v210 == v59)))))))) & 0x8080808080808080;
label_105e9aafc:
        if (!v89) {
          if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v210 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v210 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v210 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v210 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v210 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v210 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v210 >> 8) == '\xff'),-((char)v210 == '\xff')))))))),1) & 1) goto label_105e9ab70;
          v43 += 8;
          v47 = v47 + v43 & v114;
          v210 = *(unsigned long *)((long)a3 + v47);
          v89 = CONCAT17(-((unsigned char)((unsigned long)v210 >> 0x38) == v59),CONCAT16(-((unsigned char)((unsigned long)v210 >> 0x30) == v59),CONCAT15(-((unsigned char)((unsigned long)v210 >> 0x28) == v59),CONCAT14(-((unsigned char)((unsigned long)v210 >> 0x20) == v59),CONCAT13(-((unsigned char)((unsigned long)v210 >> 0x18) == v59),CONCAT12(-((unsigned char)((unsigned long)v210 >> 0x10) == v59),CONCAT11(-((unsigned char)((unsigned long)v210 >> 8) == v59),-((unsigned char)v210 == v59)))))))) & 0x8080808080808080;
          goto label_105e9aafc;
        }
        v63 = (v89 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v89 >> 7 & 0xff00ff00ff00ff) << 8;
        v63 = (v63 & 0xffff0000ffff0000) >> 0x10 | (v63 & 0xffff0000ffff) << 0x10;
        v63 = v47 + ((unsigned long)LZCOUNT(v63 >> 0x20 | v63 << 0x20) >> 3) & v114;
        if (!(__RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB2_10EquivalentBq_E10equivalentBu_(&v18,(unsigned int *******)&((undefined8)a3)[v63 * -7 + -7]) & 1)) {
          v89 = v89 - 1 & v89;
          goto label_105e9aafc;
        }
        v94 = v272;
        v64 = v260;
        v93 = v259;
        v210 = *(unsigned long *)&v40[8];
        if (*(unsigned int *******)&((undefined8)a3)[v63 * -7 + -1]) {
          v43 = (long)*(unsigned int *******)&((undefined8)a3)[v63 * -7 + -1] << 3;
          v65 = *(unsigned int *******)&((undefined8)a3)[v63 * -7 + -2];
          while( true ) {
            v80 = &v65[1];
            v48 = (unsigned int ******)((unsigned long)*v65 >> 6);
            v55 = v56;
            v99 = a6;
            if (v272 <= v48) break;
            *(unsigned int ******)(*(unsigned long *)&v40[8] + v48 * 8) = (unsigned int *****)((unsigned long)*(unsigned int ******)(*(unsigned long *)&v40[8] + v48 * 8) | 1L << ((unsigned long)*v65 & 0x3f));
            v43 -= 8;
            v65 = v80;
            if (!v43) goto label_105e9abec;
          }
          goto label_105e9c440;
        }
label_105e9abec:
        v39 = NULL;
        v273 = (unsigned int *******)0x8;
        v274 = NULL;
        v55 = NULL;
        if (!*(unsigned int *******)&((undefined8)a3)[v63 * -7 + -1]) goto label_105e9ab84;
        v55 = (unsigned int *******)&((undefined8)a3)[v63 * -7 + -2];
        v109 = (unsigned int *******)&(*v55)[(long)*(unsigned int *******)&((undefined8)a3)[v63 * -7 + -1]];
        a3 = (unsigned int *******)((long)v272 * 8);
        v89 = (unsigned long)v272 & 0xe000000000000000;
        v99 = (unsigned int *******)*v55;
        do {
          v55 = &v99[1];
          v99 = (unsigned int *******)*v99;
          if (v64 <= v99) goto label_105e9c49c;
          v96 = (unsigned int *******)(v93 + (long)v99 * 0x18);
          v48 = v96[2];
          if (!v48) {
            if (!(v89 || (unsigned int *******)0x7ffffffffffffff8 < a3)) {
              if (a3) { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v48 = (unsigned int ******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,8);
                if (!v48) goto label_105e9bd8c;
                *(unsigned long *)v216 = (unsigned long)v94;
              }
              else {
                *(unsigned long *)&v10[8] = 0;
                *(unsigned long *)v10 = *(unsigned long *)&v216[8];
                *(unsigned __int128 *)v216 = *(unsigned __int128 *)v10 << 0x40;
                v48 = (unsigned int ******)0x8;
              }
              if (v94)
                memcpy(v48,(void *)v210,(unsigned long)a3);
              if (*v96)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v96[1],(long)*v96 << 3,8);
              *v96 = (unsigned int ******)*(unsigned long *)v216;
              v96[1] = v48;
              v96[2] = v94;
              goto label_105e9af44;
            }
            v213 = NULL;
label_105e9bd8c:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v213,a3);
            a6 = v99;
            goto label_105e9bd98;
          }
          if (v94 <= v48)
            v48 = v94;
          if (v94) {
            v65 = v96[1];
            if ((8 <= v48) && ((unsigned int ******)(v210 + v48 * 8) <= v65 || &v65[(long)v48] <= (unsigned long)v210)) {
              v80 = (unsigned int ******)((unsigned long)v48 & 0xffffffffffffff8);
              v47 = (unsigned long)v48 & 0xffffffffffffff8;
              v82 = &v65[4];
              v87 = (unsigned int ******)(v210 + 0x20);
              do {
                v59 = ((unsigned char *)v87)[-0x1f];
                v124 = ((unsigned char *)v87)[-0x1e];
                v126 = ((unsigned char *)v87)[-0x1d];
                v128 = ((unsigned char *)v87)[-0x1c];
                v130 = ((unsigned char *)v87)[-0x1b];
                v132 = ((unsigned char *)v87)[-0x1a];
                v134 = ((unsigned char *)v87)[-0x19];
                v136 = *(unsigned char *)&v87[-3];
                v115 = ((unsigned char *)v87)[-0x17];
                v116 = ((unsigned char *)v87)[-0x16];
                v117 = ((unsigned char *)v87)[-0x15];
                v118 = ((unsigned char *)v87)[-0x14];
                v119 = ((unsigned char *)v87)[-0x13];
                v120 = ((unsigned char *)v87)[-0x12];
                v121 = ((unsigned char *)v87)[-0x11];
                v122 = *(unsigned char *)&v87[-2];
                v123 = ((unsigned char *)v87)[-0xf];
                v125 = ((unsigned char *)v87)[-0xe];
                v127 = ((unsigned char *)v87)[-0xd];
                v129 = ((unsigned char *)v87)[-0xc];
                v131 = ((unsigned char *)v87)[-0xb];
                v133 = ((unsigned char *)v87)[-10];
                v135 = ((unsigned char *)v87)[-9];
                v137 = *(unsigned char *)&v87[-1];
                v138 = ((unsigned char *)v87)[-7];
                v139 = ((unsigned char *)v87)[-6];
                v140 = ((unsigned char *)v87)[-5];
                v141 = ((unsigned char *)v87)[-4];
                v142 = ((unsigned char *)v87)[-3];
                v143 = ((unsigned char *)v87)[-2];
                v144 = ((unsigned char *)v87)[-1];
                v86 = &v87[8];
                v145 = *(unsigned char *)v87;
                v148 = ((unsigned char *)v87)[1];
                v149 = ((unsigned char *)v87)[2];
                v150 = ((unsigned char *)v87)[3];
                v151 = ((unsigned char *)v87)[4];
                v152 = ((unsigned char *)v87)[5];
                v153 = ((unsigned char *)v87)[6];
                v154 = ((unsigned char *)v87)[7];
                v155 = *(unsigned char *)&v87[1];
                v156 = ((unsigned char *)v87)[9];
                v157 = ((unsigned char *)v87)[10];
                v158 = ((unsigned char *)v87)[0xb];
                v159 = ((unsigned char *)v87)[0xc];
                v160 = ((unsigned char *)v87)[0xd];
                v161 = ((unsigned char *)v87)[0xe];
                v162 = ((unsigned char *)v87)[0xf];
                v163 = *(unsigned char *)&v87[2];
                v164 = ((unsigned char *)v87)[0x11];
                v165 = ((unsigned char *)v87)[0x12];
                v166 = ((unsigned char *)v87)[0x13];
                v167 = ((unsigned char *)v87)[0x14];
                v168 = ((unsigned char *)v87)[0x15];
                v169 = ((unsigned char *)v87)[0x16];
                v170 = ((unsigned char *)v87)[0x17];
                v171 = *(unsigned char *)&v87[3];
                v172 = ((unsigned char *)v87)[0x19];
                v173 = ((unsigned char *)v87)[0x1a];
                v174 = ((unsigned char *)v87)[0x1b];
                v175 = ((unsigned char *)v87)[0x1c];
                v176 = ((unsigned char *)v87)[0x1d];
                v177 = ((unsigned char *)v87)[0x1e];
                v178 = ((unsigned char *)v87)[0x1f];
                *(unsigned char *)&v82[-4] = *(unsigned char *)&v82[-4] & *(unsigned char *)&v87[-4];
                ((unsigned char *)v82)[-0x1f] = ((unsigned char *)v82)[-0x1f] & v59;
                ((unsigned char *)v82)[-0x1e] = ((unsigned char *)v82)[-0x1e] & v124;
                ((unsigned char *)v82)[-0x1d] = ((unsigned char *)v82)[-0x1d] & v126;
                ((unsigned char *)v82)[-0x1c] = ((unsigned char *)v82)[-0x1c] & v128;
                ((unsigned char *)v82)[-0x1b] = ((unsigned char *)v82)[-0x1b] & v130;
                ((unsigned char *)v82)[-0x1a] = ((unsigned char *)v82)[-0x1a] & v132;
                ((unsigned char *)v82)[-0x19] = ((unsigned char *)v82)[-0x19] & v134;
                *(unsigned char *)&v82[-3] = *(unsigned char *)&v82[-3] & v136;
                ((unsigned char *)v82)[-0x17] = ((unsigned char *)v82)[-0x17] & v115;
                ((unsigned char *)v82)[-0x16] = ((unsigned char *)v82)[-0x16] & v116;
                ((unsigned char *)v82)[-0x15] = ((unsigned char *)v82)[-0x15] & v117;
                ((unsigned char *)v82)[-0x14] = ((unsigned char *)v82)[-0x14] & v118;
                ((unsigned char *)v82)[-0x13] = ((unsigned char *)v82)[-0x13] & v119;
                ((unsigned char *)v82)[-0x12] = ((unsigned char *)v82)[-0x12] & v120;
                ((unsigned char *)v82)[-0x11] = ((unsigned char *)v82)[-0x11] & v121;
                *(unsigned char *)&v82[-2] = *(unsigned char *)&v82[-2] & v122;
                ((unsigned char *)v82)[-0xf] = ((unsigned char *)v82)[-0xf] & v123;
                ((unsigned char *)v82)[-0xe] = ((unsigned char *)v82)[-0xe] & v125;
                ((unsigned char *)v82)[-0xd] = ((unsigned char *)v82)[-0xd] & v127;
                ((unsigned char *)v82)[-0xc] = ((unsigned char *)v82)[-0xc] & v129;
                ((unsigned char *)v82)[-0xb] = ((unsigned char *)v82)[-0xb] & v131;
                ((unsigned char *)v82)[-10] = ((unsigned char *)v82)[-10] & v133;
                ((unsigned char *)v82)[-9] = ((unsigned char *)v82)[-9] & v135;
                *(unsigned char *)&v82[-1] = *(unsigned char *)&v82[-1] & v137;
                ((unsigned char *)v82)[-7] = ((unsigned char *)v82)[-7] & v138;
                ((unsigned char *)v82)[-6] = ((unsigned char *)v82)[-6] & v139;
                ((unsigned char *)v82)[-5] = ((unsigned char *)v82)[-5] & v140;
                ((unsigned char *)v82)[-4] = ((unsigned char *)v82)[-4] & v141;
                ((unsigned char *)v82)[-3] = ((unsigned char *)v82)[-3] & v142;
                ((unsigned char *)v82)[-2] = ((unsigned char *)v82)[-2] & v143;
                ((unsigned char *)v82)[-1] = ((unsigned char *)v82)[-1] & v144;
                v87 = &v82[8];
                *(unsigned char *)v82 = *(unsigned char *)v82 & v145;
                ((unsigned char *)v82)[1] = ((unsigned char *)v82)[1] & v148;
                ((unsigned char *)v82)[2] = ((unsigned char *)v82)[2] & v149;
                ((unsigned char *)v82)[3] = ((unsigned char *)v82)[3] & v150;
                ((unsigned char *)v82)[4] = ((unsigned char *)v82)[4] & v151;
                ((unsigned char *)v82)[5] = ((unsigned char *)v82)[5] & v152;
                ((unsigned char *)v82)[6] = ((unsigned char *)v82)[6] & v153;
                ((unsigned char *)v82)[7] = ((unsigned char *)v82)[7] & v154;
                *(unsigned char *)&v82[1] = *(unsigned char *)&v82[1] & v155;
                ((unsigned char *)v82)[9] = ((unsigned char *)v82)[9] & v156;
                ((unsigned char *)v82)[10] = ((unsigned char *)v82)[10] & v157;
                ((unsigned char *)v82)[0xb] = ((unsigned char *)v82)[0xb] & v158;
                ((unsigned char *)v82)[0xc] = ((unsigned char *)v82)[0xc] & v159;
                ((unsigned char *)v82)[0xd] = ((unsigned char *)v82)[0xd] & v160;
                ((unsigned char *)v82)[0xe] = ((unsigned char *)v82)[0xe] & v161;
                ((unsigned char *)v82)[0xf] = ((unsigned char *)v82)[0xf] & v162;
                *(unsigned char *)&v82[2] = *(unsigned char *)&v82[2] & v163;
                ((unsigned char *)v82)[0x11] = ((unsigned char *)v82)[0x11] & v164;
                ((unsigned char *)v82)[0x12] = ((unsigned char *)v82)[0x12] & v165;
                ((unsigned char *)v82)[0x13] = ((unsigned char *)v82)[0x13] & v166;
                ((unsigned char *)v82)[0x14] = ((unsigned char *)v82)[0x14] & v167;
                ((unsigned char *)v82)[0x15] = ((unsigned char *)v82)[0x15] & v168;
                ((unsigned char *)v82)[0x16] = ((unsigned char *)v82)[0x16] & v169;
                ((unsigned char *)v82)[0x17] = ((unsigned char *)v82)[0x17] & v170;
                *(unsigned char *)&v82[3] = *(unsigned char *)&v82[3] & v171;
                ((unsigned char *)v82)[0x19] = ((unsigned char *)v82)[0x19] & v172;
                ((unsigned char *)v82)[0x1a] = ((unsigned char *)v82)[0x1a] & v173;
                ((unsigned char *)v82)[0x1b] = ((unsigned char *)v82)[0x1b] & v174;
                ((unsigned char *)v82)[0x1c] = ((unsigned char *)v82)[0x1c] & v175;
                ((unsigned char *)v82)[0x1d] = ((unsigned char *)v82)[0x1d] & v176;
                ((unsigned char *)v82)[0x1e] = ((unsigned char *)v82)[0x1e] & v177;
                ((unsigned char *)v82)[0x1f] = ((unsigned char *)v82)[0x1f] & v178;
                v47 -= 8;
                v82 = v87;
                v87 = v86;
              } while (v47);
              if (v48 == v80) goto label_105e9af44;
            }
            else {
              v80 = NULL;
            }
            v43 = (long)v48 - (long)v80;
            v48 = &v65[(long)v80];
            v65 = (unsigned int ******)(v210 + v80 * 8);
            do {
              v82 = &v65[1];
              v80 = &v48[1];
              *v48 = (unsigned int *****)((unsigned long)*v48 & (unsigned long)*v65);
              v43 -= 1;
              v48 = v80;
              v65 = v82;
            } while (v43);
          }
label_105e9af44:
          v61 = v274;
          v96 = v256;
          if (v256 <= v99) goto label_105e9c4b0;
          *(long *)(v255 + (long)v99 * 8) = *(long *)(v255 + (long)v99 * 8) + -1;
          if (v256 <= v99) goto label_105e9c4c0;
          if (!*(long *)(v255 + (long)v99 * 8)) {
            if (v98 > v99) {
              *(unsigned char *)((long)v217 + (long)v99) = 1;
              if (v274 == v39)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v39);
              v273[(long)v61] = (unsigned int ******)v99;
              v274 = (unsigned int *******)((long)v61 + 1);
              goto label_105e9adfc;
            }
            goto label_105e9c514;
          }
label_105e9adfc:
          v99 = v55;
        } while (v55 != v109);
        v55 = NULL;
        if (!v274) goto label_105e9b304;
        v99 = v273;
label_105e9b260:
        v100 = &v99[1];
        v55 = (unsigned int *******)*v99;
        v99 = v273;
        v96 = v39;
        if (v55 < v64) {
          v102 = NULL;
          v89 = (unsigned long)v55 >> 6;
          v47 = (unsigned long)v55 & 0x3f;
          v43 = v93 + (long)v55 * 0x18;
          v73 = (unsigned long *)(v93 + 0x10);
          while( true ) {
            if (((v55 != v102) && ((unsigned long)v102 >> 6 < *(unsigned long *)(v43 + 0x10))) && (*(unsigned long *)(*(long *)(v43 + 8) + ((unsigned long)v102 >> 6) * 8) >> ((unsigned long)v102 & 0x3f) & 1)) {
              if (v98 <= v102) goto label_105e9c564;
              if (*(unsigned char *)((long)v217 + (long)v102) != 1) goto label_105e9b2fc;
              v61 = v64;
              if (v64 <= v102) goto label_105e9c578;
              if ((*v73 <= v89) || (!(*(unsigned long *)(v73[-1] + v89 * 8) >> v47 & 1))) goto label_105e9b2fc;
            }
            v102 = (unsigned int *******)((long)v102 + 1);
            v73 = &v73[3];
            if (v98 == v102) goto label_105e9bf4c;
          }
        }
        if (v55 || (unsigned int *******)((long)v55 + 1) != v98) goto label_105e9c5b4;
        goto label_105e9c394;
      }
label_105e9ab70:
      v39 = NULL;
      v55 = (unsigned int *******)0x8;
      v273 = (unsigned int *******)0x8;
      v274 = NULL;
      goto label_105e9ab84;
    }
label_105e9bd98:
    v43 = v259;
    v95 = NULL;
    v55 = v217;
    do {
      v61 = (unsigned int *******)((long)v55 + 1);
      if (*(unsigned char *)v55 & 1) {
        v99 = a6;
        v55 = v56;
        v97 = v98;
        if (v95 < v260) {
          v62 = NULL;
          v93 = v259 + (long)v95 * 0x18;
          v73 = (unsigned long *)(v259 + 0x10);
          while( true ) {
            if (v95 != v62) {
              if (v98 <= v62) goto label_105e9c468;
              if (((*(unsigned char *)((long)v217 + (long)v62) == 1) && ((unsigned long)v62 >> 6 < *(unsigned long *)(v93 + 0x10))) && (*(unsigned long *)(*(long *)(v93 + 8) + ((unsigned long)v62 >> 6) * 8) >> ((unsigned long)v62 & 0x3f) & 1)) {
                v52 = v260;
                if (v260 <= v62) goto label_105e9c4d0;
                if ((*v73 <= (unsigned long)v95 >> 6) || (!(*(unsigned long *)(v73[-1] + ((unsigned long)v95 >> 6) * 8) >> ((unsigned long)v95 & 0x3f) & 1))) goto label_105e9bdb8;
              }
            }
            v62 = (unsigned int *******)((long)v62 + 1);
            v73 = &v73[3];
            if (v98 == v62) goto label_105e9c178;
          }
        }
        v62 = NULL;
        goto label_105e9c15c;
      }
label_105e9bdb8:
      v95 = (unsigned int *******)((long)v95 + 1);
      v55 = v61;
    } while (v61 != (unsigned int *******)((long)v217 + (long)v98));
    a0[1] = v85;
    a0[2] = v60;
    *(unsigned int *)a0 = 0xffffffff;
    if (v212)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v217,v212,1);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecIBw_jEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v28);
    if (v28) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,(long)v28 * 0x18,8); // crossjump-dupe
    }
    goto label_105e9c1c4;
  }
  a0[1] = NULL;
  *(unsigned int *)a0 = 0xffffffff;
  goto label_105e9a16c;
label_105e9bd60:
  v55 = v64;
  if (v64 == &v305[v306]) goto label_105e9bd68;
  goto label_105e9bccc;
  while( true ) {
    v64 = (unsigned int *******)((long)v64 + 1);
    v100 = &v100[3];
    v95 = v55;
    if (v55 == v64) break;
label_105e9c014:
    if (v61 == v64) goto label_105e9c550;
    if (((*(unsigned char *)((long)v109 + (long)v64) == 1) && ((unsigned int ******)((unsigned long)v64 >> 6) < v96[(long)v55 * 3 + 2])) && (((unsigned long)v96[(long)v55 * 3 + 1][(long)(unsigned int ******)((unsigned long)v64 >> 6)] >> ((unsigned long)v64 & 0x3f) & 1 && ((v94 < *v100 && (v95 = v64, (unsigned long)v100[-1][(long)v94] & 1L << ((unsigned long)v55 & 0x3f))))))) break;
  }
label_105e9c2a4:
  a0[1] = (unsigned int ******)0x1;
  a0[2] = (unsigned int ******)v95;
  *(unsigned int *)a0 = 0xffffffff;
  if (v34)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v305,v34 << 3,8);
label_105e9c300:
  if (v43)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v43 << 3,8);
  goto label_105e9c23c;
label_105e9bf38:
  v93 = 0;
label_105e9bf40:
  v99 = (unsigned int *******)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v93,v213);
  v55 = v67;
  v96 = v81;
  v89 = v84;
  v43 = v88;
  v47 = v92;
  v217 = v95;
label_105e9bf4c:
  if (v55) { // branch-flip
    v61 = NULL;
    v73 = (unsigned long *)(v93 + 0x10);
    do {
      if (v98 == v61) goto label_105e9c528;
      if (((*(unsigned char *)((long)v217 + (long)v61) == 1) && ((unsigned long)v61 >> 6 < *(unsigned long *)(v43 + 0x10))) && ((*(unsigned long *)(*(long *)(v43 + 8) + ((unsigned long)v61 >> 6) * 8) >> ((unsigned long)v61 & 0x3f) & 1 && ((v89 < *v73 && (*(unsigned long *)(v73[-1] + v89 * 8) & 1L << (v47 & 0x3f))))))) goto label_105e9c3a0;
      v61 = (unsigned int *******)((long)v61 + 1);
      v73 = &v73[3];
    } while (v55 != v61);
    v61 = v55;
  }
  else {
label_105e9c394:
    v61 = NULL;
  }
label_105e9c3a0:
  a0[1] = (unsigned int ******)0x1;
  a0[2] = (unsigned int ******)v61;
  *(unsigned int *)a0 = 0xffffffff;
  if (v96)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,(long)v96 << 3,8);
label_105e9c3cc:
  if (*(unsigned long *)v40)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v40[8],*(unsigned long *)v40 << 3,8);
  goto label_105e9c190;
label_105e9c204:
  do {
    if (v95 != v62) {
      if (v61 <= v62) goto label_105e9c488;
      v100 = v274;
      v96 = a0;
      if (*(unsigned char *)((long)v109 + (long)v62) & 1) goto label_105e9c21c;
    }
    v62 = (unsigned int *******)((long)v62 + 1);
  } while (v61 != v62);
label_105e9c228:
  a0[1] = (unsigned int ******)0x1;
  a0[2] = (unsigned int ******)v95;
  *(unsigned int *)a0 = 0xffffffff;
label_105e9c23c:
  if (v214)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v214,1);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecIBw_jEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v39);
  if (v39)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v273,(long)v39 * 0x18,8);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtB8_3vec3VecyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(v40);
  if (v28)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v259,(long)v28 << 3,8);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend20StoredReachabilityIdINtNtCshxvaOLs88l5_5alloc3vec3VecjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(&v29);
label_105e9a214:
  v210 = *(unsigned long *)&v27[8];
  if (*(unsigned long *)&v27[8]) {
    if (*(unsigned long *)&v253[8]) {
      v46 = (long *)(*(unsigned long *)v27 + 8);
      v43 = *(long *)*(unsigned long *)v27;
      v89 = CONCAT17(-(0 <= v43),CONCAT16(-('\0' <= (char)((unsigned long)v43 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v43 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v43 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v43 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v43 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v43 >> 8)),-('\0' <= (char)v43)))))))) & 0x8080808080808080;
      v45 = (long *)*(unsigned long *)v27;
      v43 = *(unsigned long *)&v253[8];
      do {
        while (!v89) {
          v101 = &v46[1];
          v93 = *v46;
          v45 = &v45[-0x28];
          v89 = CONCAT17(-(0 <= v93),CONCAT16(-('\0' <= (char)((unsigned long)v93 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v93 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v93 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v93 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v93 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v93 >> 8)),-('\0' <= (char)v93)))))))) & 0x8080808080808080;
          v46 = v101;
        }
        v47 = (v89 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v89 >> 7 & 0xff00ff00ff00ff) << 8;
        v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
        v44 = (unsigned long)LZCOUNT(v47 >> 0x20 | v47 << 0x20) >> 3;
        if (v45[-v44 * 5L + -3])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-v44 * 5L + -2],v45[-v44 * 5L + -3] << 4,8);
        v89 = v89 - 1 & v89;
        v43 -= 1;
      } while (v43);
    }
    v43 = v210 * 0x29 + 0x31;
    if (v43)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v27 + v210 * -0x28 + -0x28,v43,8);
  }
  if (v61) {
    v55 = &v217[1];
    do {
      if (v55[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v55,(long)v55[-1] << 5,8);
      v55 = &v55[3];
      v61 = (unsigned int *******)((long)v61 + -1);
    } while (v61);
  }
  if (!a3) goto label_105e9a318;
  v14 = a3;
  goto label_105e9a310;
label_105e9a874:
  v210 = *(unsigned long *)*(char (*)[12])((long)v56 + 9);
  v114 = *(unsigned long *)((long)v56 + 0x11);
  v9 = *(char (*)[12])((long)v56 + 9);
  v291 = (undefined6)((unsigned long)v56[3] >> 0x10);
  v17 = (char)((unsigned long)v56[3] >> 8);
  v287 = (unsigned int)((unsigned long)v210 >> 0x20);
  v25 = (unsigned int)v210;
  v290 = (unsigned long)v114 >> 0x38;
  v289 = (unsigned short)((unsigned long)v114 >> 0x28);
  v288 = (unsigned long)v114 >> 0x20;
  v36 = (unsigned int)v114;
  v277 = (unsigned int *******)CONCAT26(v289,CONCAT15(v288,SUB125(v9,7)));
  v276 = SUB124(v9,3);
  v279 = (undefined7)(CONCAT62(v291,CONCAT11(v17,v290)) >> 8);
  v278 = v290;
  v275 = (unsigned int)((unsigned long)v95 >> 0x20);
  v1 = v275;
  v29 = (unsigned int)v95;
  v12 = v29;
  v30 = CONCAT31(SUB123(v9,0),v59);
  v99 = v15;
  if (v15) {
    v89 = 0x10;
    v109 = v257;
    if (!(v59 & 1))
      v89 = 0x14;
    while( true ) {
      v102 = (unsigned int *******)(unsigned long)((unsigned short *)v99)[0x139];
      v104 = &((unsigned char *)v99)[9];
      v43 = (long)v102 << 5;
      v100 = (unsigned int *******)0xffffffffffffffff;
      do {
        if (!v43) goto label_105e9a954;
        v62 = *(unsigned int ********)&v104[-9];
        v58 = v62 < v95;
        if (v95 < v62)
          v58 = '\xff';
        if ((v95 == v62) && (v58 = v59 - v104[-1], !v58)) {
          v44 = memcmp((void *)((long)&v30 + 1),v104,v89);
          v58 = 0 < v44;
          if (v44 <= -1)
            v58 = '\xff';
        }
        v104 = &v104[0x20];
        v100 = (unsigned int *******)((long)v100 + 1);
        v43 -= 0x20;
      } while (v58 == '\x01');
      v102 = v100;
      if (v58 != '\xff') goto label_105e9aa10;
label_105e9a954:
      if (!v109) goto label_105e9a974;
      v109 = (unsigned int *******)((long)v109 + -1);
      v99 = (unsigned int *******)v99[(long)&((unsigned char *)v102)[0x4f]];
    }
  }
label_105e9a97c:
  v281._0_3_ = (undefined3)((unsigned int)v276 >> 8);
  v38 = CONCAT13((unsigned char)v276,SUB43(v30,1));
  v36 = CONCAT31(SUB43(v30,1),v59);
  v290 = (unsigned int)v276 >> 0x18;
  v289 = (unsigned short)((unsigned int)v276 >> 8);
  v288 = v276;
  v292 = (char)((unsigned long)v277 >> 0x38);
  v291 = (undefined6)((unsigned long)v277 >> 8);
  v17 = SUB81(v277,0);
  v295 = (undefined3)((undefined7)v279 >> 0x20);
  v294 = (unsigned int)v279;
  v293 = v278;
  v32 = (unsigned int *******)&v15;
  v297 = NULL;
  v298 = v218;
  v25 = v12;
  v287 = v1;
  v296 = v99;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v43 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(a3,8);
  if (!v43) goto label_105e9c45c;
  v41 = (undefined7)((unsigned long)v43 >> 8);
  v300 = v43;
  v302 = (undefined7)((unsigned long)((long)v98 + 0x3fU) >> 0xe);
  v301 = SUB81(v61,0);
  v31 = v61;
  __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBd_3vec3VecyEE12insert_entryB1n_(&v18,&v25,&v31);
label_105e9aa10:
  v95 = &v56[4];
  if (v95 == v96) goto label_105e9aa1c;
  goto label_105e9a844;
label_105e9a974:
  v218 = v102;
  goto label_105e9a97c;
label_105e9b2fc:
  v99 = v100;
  if (v100 == &v273[(long)v274]) goto label_105e9b304;
  goto label_105e9b260;
label_105e9b304:
  if (v39)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v273,(long)v39 << 3,8);
label_105e9ab84:
  v1 = v261;
  v12 = v18;
  v219 = (unsigned int *******)((long)v219 + 1);
  if ((unsigned long)a6 & 1) { // branch-flip
    v55 = (unsigned int *******)((long)a7 - (long)v219);
    if (a7 < v219 || !v55) {
      a0[1] = NULL;
      *(unsigned int *)a0 = 0xffffffff;
      goto label_105e9c3cc;
    }
    v42 = 1;
  }
  else {
    v42 = 0;
  }
  v96 = (unsigned int *******)CONCAT44(v261,v18);
  v5[8] = v262;
  *(unsigned long *)v5 = (unsigned long)v96;
  memcpy(&v5[9],&v263,7);
  v277 = (unsigned int *******)CONCAT71(v265,v264);
  v6[8] = v266;
  *(unsigned long *)v6 = (unsigned long)v277;
  *(unsigned int *)&v6[9] = v267;
  memcpy(&v6[0xd],&v268,3);
  v276 = (unsigned int)((undefined7)v263 >> 0x18);
  v30 = SUB164(*(unsigned __int128 *)v5,8);
  v275 = v261;
  v29 = v18;
  v279 = SUB167(*(unsigned __int128 *)v6,9);
  v278 = v266;
  v280 = v55;
  v109 = v219;
  if (v96 >= v95) {
    v94 = (unsigned int ******)CONCAT35(v231,v230);
    *(unsigned __int128 *)v3 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader11batch_entry(&v13,&v29);
    v55 = SUB168(*(unsigned __int128 *)v3,8);
    if (SUB168(*(unsigned __int128 *)v3,0) & 1) goto label_105e9c328;
    if ((v55) && ((unsigned int *******)v55[6] == v96)) {
      v35 = v55[1];
      v307 = &v35[(long)v55[2] * 2];
      v308 = v94;
      __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtB6_5slice4iter4IterNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend13StoredDeltaIdENCNvNtB1A_10delta_runs14decode_version0ENtNtB1C_7history12DeltaBatchIdINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B3F_IB3D_INtNtCshxvaOLs88l5_5alloc3vec3VecB38_EB4p_EINtNtNtB4_6traits7collect12FromIteratorIB3D_B38_B4p_EE9from_iterBQ_E0B5b_EB1C_(&v34,&v35);
      v55 = v305;
      if (v34 == -1) {
label_105e9c328:
        *(unsigned int *)a0 = 10;
        a0[1] = (unsigned int ******)v55;
        a0[2] = (unsigned int ******)v215;
        a0[3] = (unsigned int ******)v214;
        goto label_105e9c3cc;
      }
      v245 = (unsigned int)((unsigned long)v34 >> 0x20);
      v24 = v34;
      v247 = (undefined7)((unsigned long)v305 >> 8);
      v246 = (unsigned char)v305;
      v249 = (undefined7)((unsigned long)v306 >> 8);
      v248 = (char)v306;
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtNtCshxvaOLs88l5_5alloc3vec3VecNtB6_12DeltaBatchIdEEB8_(&v36,&v24);
      v59 = v293;
      v99 = (unsigned int *******)CONCAT17(v290,CONCAT25(v289,CONCAT14(v288,v36)));
      v31 = (unsigned int *******)CONCAT17(v292,CONCAT61(v291,v17));
      v41 = (undefined7)(CONCAT35(v295,CONCAT41(v294,v293)) >> 8);
      v300 = v293;
      v302 = (undefined7)((unsigned long)v32 >> 8);
      v301 = SUB81(v32,0);
      v304 = (undefined7)((unsigned long)v296 >> 8);
      v303 = (unsigned char)v296;
      v55 = v96;
      if ((v30 & 0xff) == 2) goto label_105e9c328;
      v284 = v32;
      v281 = (unsigned long)v31 >> 0x20;
      v38 = (unsigned int)CONCAT61(v291,v17);
      v283 = v41;
      v282 = v293;
      v285 = v303;
      v286 = v304;
      if ((v30 & 0xff) == 0xff) goto label_105e9c328;
      v17 = v264;
      v290 = (unsigned char)((undefined7)v263 >> 0x30);
      v289 = (unsigned short)((undefined7)v263 >> 0x20);
      v288 = (unsigned char)((undefined7)v263 >> 0x18);
      v36._1_3_ = (undefined3)v263;
      v293 = v266;
      v292 = (char)((undefined7)v265 >> 0x30);
      v291 = (undefined6)v265;
      v296 = (unsigned int *******)CONCAT44(v281,v38);
      v7[8] = v59;
      *(unsigned long *)v7 = (unsigned long)v296;
      memcpy(&v7[9],&v41,7);
      v8[8] = v303;
      *(unsigned long *)v8 = (unsigned long)v32;
      memcpy(&v8[9],&v304,7);
      v299 = SUB168(*(unsigned __int128 *)v8,8);
      v298 = v32;
      v294 = v267;
      v297 = SUB168(*(unsigned __int128 *)v7,8);
      v287 = v1;
      v25 = v12;
      v36 = CONCAT31(SUB43(v36,1),(char)v30);
      v55 = v296;
      v31 = v99;
      if (v299 <= (unsigned int *******)0x1) {
        v55 = v299;
        v31 = (unsigned int *******)&v32;
      }
      v41 = (undefined7)((unsigned long)&v31[(long)v55 * 4] >> 8);
      v300 = (unsigned char)&v31[(long)v55 * 4];
      v302 = (undefined7)((unsigned long)&v37 >> 8);
      v301 = SUB81(&v37,0);
      v32 = v99;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB29_6copied6CopiedINtNtNtB2d_5slice4iter4IterBU_EENCNCNCNvXsd_NtNtBY_7storage7backendINtB43_20SqliteStorageBackendNtNtB45_19rusqlite_connection18RusqliteConnectionENtB43_14StorageBackend33history_nearest_reachable_versions1_000EE9from_iterBY_(&v38,&v31);
      if ((unsigned int *******)0x2 <= v299)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,(long)v299 << 5,8);
      v94 = v272;
      v43 = CONCAT44(v281,v38);
      v215 = (unsigned int *******)CONCAT71(v283,v282);
      v214 = v284;
      if (v284) {
        v93 = (long)v284 * 4;
        *(unsigned long *)v216 = (unsigned long)&v215[v93];
        v210 = *(unsigned long *)&v40[8];
        a3 = v215;
        do {
          v59 = *(unsigned char *)&a3[1];
          v96 = (unsigned int *******)(unsigned long)v59;
          if (v59 == 2) break;
          v99 = (unsigned int *******)*a3;
          *(unsigned __int128 *)v3 = *(char (*)[16])((long)a3 + 9);
          v302 = SUB167(*(unsigned __int128 *)v3,8);
          v301 = SUB161(*(unsigned __int128 *)v3,7);
          v41 = SUB167(*(unsigned __int128 *)v3,0);
          v304 = (undefined7)((unsigned long)a3[3] >> 8);
          v303 = (unsigned char)a3[3];
          v55 = v15; // branch-flip
          v31 = v99;
          v300 = v59;
          if (v15) {
            v89 = 0x10;
            v109 = v257;
            if (!(v59 & 1))
              v89 = 0x14;
label_105e9b0a4:
            v100 = (unsigned int *******)(unsigned long)((unsigned short *)v55)[0x139];
            v104 = &((unsigned char *)v55)[9];
            v103 = (long)v100 << 5;
            v61 = (unsigned int *******)0xffffffffffffffff;
            v64 = &v55[0x2c];
            do {
              v102 = v64;
              if (!v103) goto label_105e9b140;
              v64 = *(unsigned int ********)&v104[-9];
              v58 = v64 < v99;
              if (v99 < v64)
                v58 = '\xff';
              if ((v99 == v64) && (v58 = v59 - v104[-1], !v58)) {
                v44 = memcmp(&v41,v104,v89);
                v58 = 0 < v44;
                if (v44 <= -1)
                  v58 = '\xff';
              }
              v104 = &v104[0x20];
              v64 = &v102[3];
              v61 = (unsigned int *******)((long)v61 + 1);
              v103 -= 0x20;
            } while (v58 == '\x01');
            v100 = v61;
            if (v58) {
label_105e9b140:
              if (v109) goto label_105e9b144;
              v211 = v100;
              goto label_105e9afc8;
            }
            v65 = *v64;
            v48 = v94;
            if (v65 <= v94)
              v48 = v65;
            if (!v48) goto label_105e9b044;
            v65 = v102[2];
            if ((v48 <= (unsigned int ******)0x7) || (v65 < (unsigned int ******)(v210 + v48 * 8) && (unsigned long)v210 < &v65[(long)v48])) {
              v80 = NULL;
              goto label_105e9b1ec;
            }
            v80 = (unsigned int ******)((unsigned long)v48 & 0xfffffffffffffff8);
            v89 = (unsigned long)v48 & 0xfffffffffffffff8;
            v82 = &v65[4];
            v87 = (unsigned int ******)(v210 + 0x20);
            do {
              v59 = ((unsigned char *)v87)[-0x1f];
              v124 = ((unsigned char *)v87)[-0x1e];
              v126 = ((unsigned char *)v87)[-0x1d];
              v128 = ((unsigned char *)v87)[-0x1c];
              v130 = ((unsigned char *)v87)[-0x1b];
              v132 = ((unsigned char *)v87)[-0x1a];
              v134 = ((unsigned char *)v87)[-0x19];
              v136 = *(unsigned char *)&v87[-3];
              v115 = ((unsigned char *)v87)[-0x17];
              v116 = ((unsigned char *)v87)[-0x16];
              v117 = ((unsigned char *)v87)[-0x15];
              v118 = ((unsigned char *)v87)[-0x14];
              v119 = ((unsigned char *)v87)[-0x13];
              v120 = ((unsigned char *)v87)[-0x12];
              v121 = ((unsigned char *)v87)[-0x11];
              v122 = *(unsigned char *)&v87[-2];
              v123 = ((unsigned char *)v87)[-0xf];
              v125 = ((unsigned char *)v87)[-0xe];
              v127 = ((unsigned char *)v87)[-0xd];
              v129 = ((unsigned char *)v87)[-0xc];
              v131 = ((unsigned char *)v87)[-0xb];
              v133 = ((unsigned char *)v87)[-10];
              v135 = ((unsigned char *)v87)[-9];
              v137 = *(unsigned char *)&v87[-1];
              v138 = ((unsigned char *)v87)[-7];
              v139 = ((unsigned char *)v87)[-6];
              v140 = ((unsigned char *)v87)[-5];
              v141 = ((unsigned char *)v87)[-4];
              v142 = ((unsigned char *)v87)[-3];
              v143 = ((unsigned char *)v87)[-2];
              v144 = ((unsigned char *)v87)[-1];
              v86 = &v87[8];
              v145 = *(unsigned char *)v87;
              v148 = ((unsigned char *)v87)[1];
              v149 = ((unsigned char *)v87)[2];
              v150 = ((unsigned char *)v87)[3];
              v151 = ((unsigned char *)v87)[4];
              v152 = ((unsigned char *)v87)[5];
              v153 = ((unsigned char *)v87)[6];
              v154 = ((unsigned char *)v87)[7];
              v155 = *(unsigned char *)&v87[1];
              v156 = ((unsigned char *)v87)[9];
              v157 = ((unsigned char *)v87)[10];
              v158 = ((unsigned char *)v87)[0xb];
              v159 = ((unsigned char *)v87)[0xc];
              v160 = ((unsigned char *)v87)[0xd];
              v161 = ((unsigned char *)v87)[0xe];
              v162 = ((unsigned char *)v87)[0xf];
              v163 = *(unsigned char *)&v87[2];
              v164 = ((unsigned char *)v87)[0x11];
              v165 = ((unsigned char *)v87)[0x12];
              v166 = ((unsigned char *)v87)[0x13];
              v167 = ((unsigned char *)v87)[0x14];
              v168 = ((unsigned char *)v87)[0x15];
              v169 = ((unsigned char *)v87)[0x16];
              v170 = ((unsigned char *)v87)[0x17];
              v171 = *(unsigned char *)&v87[3];
              v172 = ((unsigned char *)v87)[0x19];
              v173 = ((unsigned char *)v87)[0x1a];
              v174 = ((unsigned char *)v87)[0x1b];
              v175 = ((unsigned char *)v87)[0x1c];
              v176 = ((unsigned char *)v87)[0x1d];
              v177 = ((unsigned char *)v87)[0x1e];
              v178 = ((unsigned char *)v87)[0x1f];
              *(unsigned char *)&v82[-4] = *(unsigned char *)&v82[-4] | *(unsigned char *)&v87[-4];
              ((unsigned char *)v82)[-0x1f] = ((unsigned char *)v82)[-0x1f] | v59;
              ((unsigned char *)v82)[-0x1e] = ((unsigned char *)v82)[-0x1e] | v124;
              ((unsigned char *)v82)[-0x1d] = ((unsigned char *)v82)[-0x1d] | v126;
              ((unsigned char *)v82)[-0x1c] = ((unsigned char *)v82)[-0x1c] | v128;
              ((unsigned char *)v82)[-0x1b] = ((unsigned char *)v82)[-0x1b] | v130;
              ((unsigned char *)v82)[-0x1a] = ((unsigned char *)v82)[-0x1a] | v132;
              ((unsigned char *)v82)[-0x19] = ((unsigned char *)v82)[-0x19] | v134;
              *(unsigned char *)&v82[-3] = *(unsigned char *)&v82[-3] | v136;
              ((unsigned char *)v82)[-0x17] = ((unsigned char *)v82)[-0x17] | v115;
              ((unsigned char *)v82)[-0x16] = ((unsigned char *)v82)[-0x16] | v116;
              ((unsigned char *)v82)[-0x15] = ((unsigned char *)v82)[-0x15] | v117;
              ((unsigned char *)v82)[-0x14] = ((unsigned char *)v82)[-0x14] | v118;
              ((unsigned char *)v82)[-0x13] = ((unsigned char *)v82)[-0x13] | v119;
              ((unsigned char *)v82)[-0x12] = ((unsigned char *)v82)[-0x12] | v120;
              ((unsigned char *)v82)[-0x11] = ((unsigned char *)v82)[-0x11] | v121;
              *(unsigned char *)&v82[-2] = *(unsigned char *)&v82[-2] | v122;
              ((unsigned char *)v82)[-0xf] = ((unsigned char *)v82)[-0xf] | v123;
              ((unsigned char *)v82)[-0xe] = ((unsigned char *)v82)[-0xe] | v125;
              ((unsigned char *)v82)[-0xd] = ((unsigned char *)v82)[-0xd] | v127;
              ((unsigned char *)v82)[-0xc] = ((unsigned char *)v82)[-0xc] | v129;
              ((unsigned char *)v82)[-0xb] = ((unsigned char *)v82)[-0xb] | v131;
              ((unsigned char *)v82)[-10] = ((unsigned char *)v82)[-10] | v133;
              ((unsigned char *)v82)[-9] = ((unsigned char *)v82)[-9] | v135;
              *(unsigned char *)&v82[-1] = *(unsigned char *)&v82[-1] | v137;
              ((unsigned char *)v82)[-7] = ((unsigned char *)v82)[-7] | v138;
              ((unsigned char *)v82)[-6] = ((unsigned char *)v82)[-6] | v139;
              ((unsigned char *)v82)[-5] = ((unsigned char *)v82)[-5] | v140;
              ((unsigned char *)v82)[-4] = ((unsigned char *)v82)[-4] | v141;
              ((unsigned char *)v82)[-3] = ((unsigned char *)v82)[-3] | v142;
              ((unsigned char *)v82)[-2] = ((unsigned char *)v82)[-2] | v143;
              ((unsigned char *)v82)[-1] = ((unsigned char *)v82)[-1] | v144;
              v87 = &v82[8];
              *(unsigned char *)v82 = *(unsigned char *)v82 | v145;
              ((unsigned char *)v82)[1] = ((unsigned char *)v82)[1] | v148;
              ((unsigned char *)v82)[2] = ((unsigned char *)v82)[2] | v149;
              ((unsigned char *)v82)[3] = ((unsigned char *)v82)[3] | v150;
              ((unsigned char *)v82)[4] = ((unsigned char *)v82)[4] | v151;
              ((unsigned char *)v82)[5] = ((unsigned char *)v82)[5] | v152;
              ((unsigned char *)v82)[6] = ((unsigned char *)v82)[6] | v153;
              ((unsigned char *)v82)[7] = ((unsigned char *)v82)[7] | v154;
              *(unsigned char *)&v82[1] = *(unsigned char *)&v82[1] | v155;
              ((unsigned char *)v82)[9] = ((unsigned char *)v82)[9] | v156;
              ((unsigned char *)v82)[10] = ((unsigned char *)v82)[10] | v157;
              ((unsigned char *)v82)[0xb] = ((unsigned char *)v82)[0xb] | v158;
              ((unsigned char *)v82)[0xc] = ((unsigned char *)v82)[0xc] | v159;
              ((unsigned char *)v82)[0xd] = ((unsigned char *)v82)[0xd] | v160;
              ((unsigned char *)v82)[0xe] = ((unsigned char *)v82)[0xe] | v161;
              ((unsigned char *)v82)[0xf] = ((unsigned char *)v82)[0xf] | v162;
              *(unsigned char *)&v82[2] = *(unsigned char *)&v82[2] | v163;
              ((unsigned char *)v82)[0x11] = ((unsigned char *)v82)[0x11] | v164;
              ((unsigned char *)v82)[0x12] = ((unsigned char *)v82)[0x12] | v165;
              ((unsigned char *)v82)[0x13] = ((unsigned char *)v82)[0x13] | v166;
              ((unsigned char *)v82)[0x14] = ((unsigned char *)v82)[0x14] | v167;
              ((unsigned char *)v82)[0x15] = ((unsigned char *)v82)[0x15] | v168;
              ((unsigned char *)v82)[0x16] = ((unsigned char *)v82)[0x16] | v169;
              ((unsigned char *)v82)[0x17] = ((unsigned char *)v82)[0x17] | v170;
              *(unsigned char *)&v82[3] = *(unsigned char *)&v82[3] | v171;
              ((unsigned char *)v82)[0x19] = ((unsigned char *)v82)[0x19] | v172;
              ((unsigned char *)v82)[0x1a] = ((unsigned char *)v82)[0x1a] | v173;
              ((unsigned char *)v82)[0x1b] = ((unsigned char *)v82)[0x1b] | v174;
              ((unsigned char *)v82)[0x1c] = ((unsigned char *)v82)[0x1c] | v175;
              ((unsigned char *)v82)[0x1d] = ((unsigned char *)v82)[0x1d] | v176;
              ((unsigned char *)v82)[0x1e] = ((unsigned char *)v82)[0x1e] | v177;
              ((unsigned char *)v82)[0x1f] = ((unsigned char *)v82)[0x1f] | v178;
              v89 -= 8;
              v82 = v87;
              v87 = v86;
            } while (v89);
            if (v48 != v80) {
label_105e9b1ec:
              v103 = (long)v48 - (long)v80;
              v48 = &v65[(long)v80];
              v65 = (unsigned int ******)(v210 + v80 * 8);
              do {
                v82 = &v65[1];
                v80 = &v48[1];
                *v48 = (unsigned int *****)((unsigned long)*v48 | (unsigned long)*v65);
                v103 -= 1;
                v48 = v80;
                v65 = v82;
              } while (v103);
              goto label_105e9b044;
            }
          }
          else {
label_105e9afc8:
            v1 = ((unsigned int *)a3)[3];
            v245._0_3_ = (undefined3)((unsigned int)v1 >> 8);
            v24 = *(unsigned int *)((long)a3 + 9);
            v287 = (unsigned int)((unsigned long)v99 >> 0x20);
            v25 = (unsigned int)v99;
            v36._1_3_ = (undefined3)v24;
            v36 = CONCAT31(SUB43(v36,1),v59);
            ((unsigned char *)&v24)[3] = (unsigned char)(v24 >> 0x18);
            v290 = (unsigned int)v1 >> 0x18;
            v289 = (unsigned short)((unsigned int)v1 >> 8);
            v288 = ((unsigned char *)&v24)[3];
            v292 = (char)(v302 >> 0x30);
            v291 = (undefined6)v302;
            v17 = v301;
            v295 = (undefined3)((undefined7)v304 >> 0x20);
            v294 = (unsigned int)v304;
            v293 = v303;
            v32 = (unsigned int *******)&v15;
            v297 = NULL;
            v298 = v211;
            v296 = v55;
            __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecjENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs3D23YHuNlAj_7deltadb(&v38,v40);
            __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBd_3vec3VecyEE12insert_entryB1n_(&v29,&v25,&v38);
          }
label_105e9b044:
          a3 = &a3[4];
        } while (a3 != &v215[v93]);
      }
      if (v43)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v215,v43 << 5,8);
      goto label_105e9adb8;
    }
  }
  v214 = NULL;
  v215 = (unsigned int *******)0x8;
label_105e9adb8:
  v64 = (unsigned int *******)&v24;
  if (*(unsigned long *)v40)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v40[8],*(unsigned long *)v40 << 3,8);
  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBb_3vec3VecyEE8pop_lastB1b_(&v18,&v15);
  if (v269 == -1) goto label_105e9bd98;
  goto label_105e9aaac;
label_105e9b144:
  v109 = (unsigned int *******)((long)v109 + -1);
  v55 = (unsigned int *******)v55[(long)&((unsigned char *)v100)[0x4f]];
  goto label_105e9b0a4;
label_105e9c21c:
  v95 = (unsigned int *******)__RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v95,v100,0x10993c450);
  a0 = v96;
  v61 = v64;
  goto label_105e9c228;
  while (v62 = (unsigned int *******)((long)v62 + 1), v98 != v62) {
label_105e9c15c:
    if (v95 != v62) {
      if (v98 <= v62) goto label_105e9c468;
      v100 = v260;
      if (*(unsigned char *)((long)v217 + (long)v62) & 1) goto label_105e9c21c;
    }
  }
label_105e9c178:
  a0[1] = (unsigned int ******)0x1;
  a0[2] = (unsigned int ******)v95;
  *(unsigned int *)a0 = 0xffffffff;
label_105e9c190:
  if (v212)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v217,v212,1);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecIBw_jEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v28);
  if (v28) {
    v43 = v259;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,(long)v28 * 0x18,8);
  }
label_105e9c1c4:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtB8_3vec3VecyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&v15);
  if (v26)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v255,(long)v26 << 3,8);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtCshxvaOLs88l5_5alloc3vec3VecjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v27);
label_105e9a16c:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs9StoredRunENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v19);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs10RunSummaryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v20);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecNtNtNtB19_7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(v21);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(v22);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEENtNtB26_4drop4Drop4dropB19_(v23);
  if (v222) {
    v55 = &v221[1];
    v99 = v222;
    do {
      if (v55[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v55,(long)v55[-1] << 5,8);
      v55 = &v55[3];
      v99 = (unsigned int *******)((long)v99 + -1);
    } while (v99);
  }
  if (v14) {
    v217 = v221;
label_105e9a310:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v217,(long)v14 * 0x18,8);
  }
label_105e9a318:
  v43 = *v16;
  *v16 = v43 + -1;
  LORelease();
  if (v43 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v16);
    return;
  }
  return;
}
